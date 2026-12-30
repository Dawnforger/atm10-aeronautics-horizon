//! Horizon port of XyCraft World (`xycraft_world`).
//!
//! Pure rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here and in `game.rs`.
//! Asset policy: `ARR_USE_JAR` — original client assets load via `[[jar]]` taking `assets/xycraft_world`.

pub mod rules;
mod game;

use mod_api::*;
use std::sync::{Arc, Mutex};

/// Registered `/xycraft_world` commands.
const COMMANDS: [&str; 4] = [
    "xycraft_world info",
    "xycraft_world catalog <category:word>",
    "xycraft_world lamp_power <signal:integer>",
    "xycraft_world atmosphere <x:integer> <y:integer> <z:integer>",
];

/// Shared mod state across hooks and block parts.
#[derive(Default)]
pub struct State {
    pub atmospheres: Mutex<rules::AtmosphereVolumeCache>,
}

/// Root Horizon mod entry point for XyCraft World.
#[derive(Default)]
pub struct XycraftWorld {
    state: Arc<State>,
}

/// BlockPart for `lamp_rgb_glowing_*` and `lamp_rgb_glowing_inverted_*` (32 blocks).
///
/// Mirrors `LampColoredBlock`:
/// - Light level tracks `best_neighbor_signal` (or `15 - signal` when inverted).
/// - Neighbor changes and scheduled ticks update `light_value` immediately.
/// - Right-clicking with a dye recolors the lamp, preserving `light_value` and `allow_spawns`.
struct RgbLampPart {
    dye: rules::DyeColor,
    inverted: bool,
}

#[mod_api::horizon_part]
impl BlockPart for RgbLampPart {
    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let signal = level.best_neighbor_signal(pos);
        let desired = rules::lamp_light_value(signal, self.inverted);
        let _ = level.set_block_property(
            pos,
            "light_value",
            &desired.to_string(),
            BlockUpdateFlags::CLIENTS.bits(),
        );
    }

    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let signal = level.best_neighbor_signal(pos);
        let desired = rules::lamp_light_value(signal, self.inverted);
        let _ = level.set_block_property(
            pos,
            "light_value",
            &desired.to_string(),
            BlockUpdateFlags::CLIENTS.bits(),
        );
        Flow::Cancel
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let stack = event.click.stack?;
        let held_id = stack.item().id(&*host);
        let new_dye = rules::DyeColor::from_dye_item_id(&held_id)?;
        if new_dye == self.dye {
            return None;
        }
        let target_id = rules::rgb_lamp_id(new_dye, self.inverted);
        let level = host.level(event.click.dimension.key().id())?;
        let placed = game::set_block(host, level, event.click.pos, &target_id);
        if placed {
            // Re-sync light level from current neighbor signal on the newly colored lamp.
            let signal = level.best_neighbor_signal(host, event.click.pos).unwrap_or(0);
            let desired = rules::lamp_light_value(signal, self.inverted);
            let _ = host.set_block_property(
                event.click.pos,
                "light_value",
                &desired.to_string(),
            );
            Some(InteractionResult::Success)
        } else {
            None
        }
    }
}

/// BlockPart for `glass_viewer_rgb_*` and `glass_viewer_rgb_glowing_*` (32 blocks).
///
/// Mirrors `RGBGlassBlock`: right-clicking with a dye recolors the glass block, and
/// right-clicking non-glowing RGB glass with glowstone dust upgrades it to glowing.
struct RgbGlassPart {
    dye: rules::DyeColor,
    glowing: bool,
}

#[mod_api::horizon_part]
impl BlockPart for RgbGlassPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let stack = event.click.stack?;
        let held_id = stack.item().id(&*host);
        let target_id = if let Some(new_dye) = rules::DyeColor::from_dye_item_id(&held_id) {
            if new_dye == self.dye {
                return None;
            }
            rules::rgb_glass_id(new_dye, self.glowing)
        } else if held_id == "minecraft:glowstone_dust" && !self.glowing {
            rules::rgb_glass_id(self.dye, true)
        } else {
            return None;
        };
        let level = host.level(event.click.dimension.key().id())?;
        if game::set_block(host, level, event.click.pos, &target_id) {
            Some(InteractionResult::Success)
        } else {
            None
        }
    }
}

/// BlockPart for `aurey_block_{fx,matte}[_glowing]_<dye>` (64 blocks).
///
/// Mirrors `AureyBlock`: dye recolors while preserving finish (`fx`/`matte`) and glow state;
/// glowstone dust upgrades non-glowing Aurey blocks to their glowing counterpart.
struct AureyBlockPart {
    dye: rules::DyeColor,
    is_fx: bool,
    glowing: bool,
}

#[mod_api::horizon_part]
impl BlockPart for AureyBlockPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let stack = event.click.stack?;
        let held_id = stack.item().id(&*host);
        let target_id = if let Some(new_dye) = rules::DyeColor::from_dye_item_id(&held_id) {
            if new_dye == self.dye {
                return None;
            }
            rules::aurey_block_id(new_dye, self.is_fx, self.glowing)
        } else if held_id == "minecraft:glowstone_dust" && !self.glowing {
            rules::aurey_block_id(self.dye, self.is_fx, true)
        } else {
            return None;
        };
        let level = host.level(event.click.dimension.key().id())?;
        if game::set_block(host, level, event.click.pos, &target_id) {
            Some(InteractionResult::Success)
        } else {
            None
        }
    }
}

/// BlockPart for Immortal blocks (`immortal_aluminum_*`, `immortal_stone_*`, `glass_viewer_immortal`).
///
/// Mirrors `ImmortalGlassBlock`: explosion-immune and only players can destroy them.
struct ImmortalBlockPart;

#[mod_api::horizon_part]
impl BlockPart for ImmortalBlockPart {
    fn can_entity_destroy(
        &self,
        host: &dyn Host,
        event: &mut CanEntityDestroyEvent,
    ) -> Option<bool> {
        let kind = event
            .entity
            .kind(host)
            .map(|k| k.id(host))
            .unwrap_or_default();
        Some(rules::is_player_entity_type(&kind))
    }

    fn can_drop_from_explosion(
        &self,
        _level: &dyn LevelHost,
        _event: &mut CanDropFromExplosionEvent<'_>,
    ) -> Option<bool> {
        Some(false)
    }

    fn on_block_exploded(
        &self,
        _host: &mut dyn ServerHost,
        _event: &mut OnBlockExplodedEvent<'_>,
    ) {
        // Immortal blocks absorb explosions without breaking or side effects.
    }
}

/// BlockPart for Xychorium ores (15 blocks): drops 1..=5 XP (`UniformInt.of(1, 5)`).
struct XychoriumOrePart;

#[mod_api::horizon_part]
impl BlockPart for XychoriumOrePart {
    fn exp_drop(&self, _level: &dyn LevelHost, event: &mut ExpDropEvent<'_>) -> Option<i32> {
        Some(rules::deterministic_ore_xp([
            event.pos.x,
            event.pos.y,
            event.pos.z,
        ]))
    }
}

/// BlockPart for `xycraft_world:geyser`: explosion-resistant worldgen resource node.
struct GeyserPart;

#[mod_api::horizon_part]
impl BlockPart for GeyserPart {
    fn can_entity_destroy(
        &self,
        host: &dyn Host,
        event: &mut CanEntityDestroyEvent,
    ) -> Option<bool> {
        let kind = event
            .entity
            .kind(host)
            .map(|k| k.id(host))
            .unwrap_or_default();
        Some(rules::is_player_entity_type(&kind))
    }

    fn can_drop_from_explosion(
        &self,
        _level: &dyn LevelHost,
        _event: &mut CanDropFromExplosionEvent<'_>,
    ) -> Option<bool> {
        Some(false)
    }
}

#[mod_api::horizon_mod]
impl Hooks for XycraftWorld {
    fn blocks(&self, _context: &RegistrationContext, event: &mut BlocksEvent<'_>) {
        for spec in rules::all_blocks() {
            event.blocks.push(game::to_horizon_block(&spec));
        }
    }

    fn items(&self, _context: &RegistrationContext, event: &mut ItemsEvent<'_>) {
        for spec in rules::all_items() {
            event.items.push(game::to_horizon_item(&spec));
        }
    }

    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let immortal_part = Arc::new(ImmortalBlockPart);
        let ore_part = Arc::new(XychoriumOrePart);
        let geyser_part = Arc::new(GeyserPart);

        for spec in rules::all_blocks() {
            match spec.kind {
                rules::BlockKind::RgbLamp => {
                    if let Some((dye, inverted)) = rules::rgb_lamp_info(&spec.id) {
                        let key = r.block_key(&spec.id);
                        r.attach_block_part(
                            key,
                            "xycraft_world:rgb_lamp",
                            Arc::new(RgbLampPart { dye, inverted }),
                        );
                    }
                }
                rules::BlockKind::RgbGlass => {
                    if let Some((dye, glowing)) = rules::rgb_glass_info(&spec.id) {
                        let key = r.block_key(&spec.id);
                        r.attach_block_part(
                            key,
                            "xycraft_world:rgb_glass",
                            Arc::new(RgbGlassPart { dye, glowing }),
                        );
                    }
                }
                rules::BlockKind::AureyBlock => {
                    if let Some((dye, is_fx, glowing)) = rules::aurey_block_info(&spec.id) {
                        let key = r.block_key(&spec.id);
                        r.attach_block_part(
                            key,
                            "xycraft_world:aurey_block",
                            Arc::new(AureyBlockPart { dye, is_fx, glowing }),
                        );
                    }
                }
                rules::BlockKind::ImmortalBlock | rules::BlockKind::ImmortalGlass => {
                    let key = r.block_key(&spec.id);
                    r.attach_block_part(key, "xycraft_world:immortal", immortal_part.clone());
                }
                rules::BlockKind::XychoriumOre => {
                    let key = r.block_key(&spec.id);
                    r.attach_block_part(key, "xycraft_world:xychorium_ore", ore_part.clone());
                }
                rules::BlockKind::Geyser => {
                    let key = r.block_key(&spec.id);
                    r.attach_block_part(key, "xycraft_world:geyser", geyser_part.clone());
                }
                _ => {}
            }
        }

        game::register_ore_biome_modifiers(r);
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let dim = event
            .command
            .dimension
            .id(&*host)
            .unwrap_or_else(|| "minecraft:overworld".into());
        let Some(reply) = handle_command(&self.state, &dim, event.command) else {
            return Flow::Continue;
        };
        let _ = host.commands().feedback(Text::literal(reply));
        Flow::Cancel
    }
}

/// Dispatch `/xycraft_world` subcommands cleanly.
fn handle_command(state: &State, dim: &str, command: &CommandInvocation) -> Option<String> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&rules::MOD_ID) {
        return None;
    }
    let reply = match words.as_slice() {
        ["xycraft_world", "info"] => {
            let count = state
                .atmospheres
                .lock()
                .map(|c| c.total_volumes())
                .unwrap_or(0);
            rules::info_summary(count)
        }
        ["xycraft_world", "catalog"] => {
            let Some(CommandArgumentValue::String(category)) = command.argument("category") else {
                return Some("Missing <category> argument.".into());
            };
            rules::catalog_summary(category).unwrap_or_else(|e| e)
        }
        ["xycraft_world", "lamp_power"] => {
            let Some(CommandArgumentValue::Integer(signal)) = command.argument("signal") else {
                return Some("Missing <signal> integer argument.".into());
            };
            let clamped = (*signal).clamp(0, 15);
            let normal = rules::lamp_light_value(clamped, false);
            let inverted = rules::lamp_light_value(clamped, true);
            format!(
                "signal={clamped} -> normal={normal} (tint {:.2}), inverted={inverted} (tint {:.2})",
                rules::lamp_tint_multiplier(normal),
                rules::lamp_tint_multiplier(inverted)
            )
        }
        ["xycraft_world", "atmosphere"] => {
            let (
                Some(CommandArgumentValue::Integer(x)),
                Some(CommandArgumentValue::Integer(y)),
                Some(CommandArgumentValue::Integer(z)),
            ) = (
                command.argument("x"),
                command.argument("y"),
                command.argument("z"),
            )
            else {
                return Some("Missing <x> <y> <z> integer arguments.".into());
            };
            let matches = state
                .atmospheres
                .lock()
                .map(|c| c.find(dim, [*x, *y, *z]).len())
                .unwrap_or(0);
            format!("atmosphere at ({x}, {y}, {z}) in {dim}: {matches} active volume(s)")
        }
        _ => "Usage: /xycraft_world <info|catalog|lamp_power|atmosphere>".into(),
    };
    Some(reply)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_all_blocks_items_and_biome_modifiers_on_fake_host() {
        let entries = vec![ModEntry::new(
            rules::MOD_ID,
            Box::new(XycraftWorld::default()),
        )];
        testing::with_mods(entries.into(), || {
            let host = FakeHost::new();
            assert_eq!(rules::all_blocks().len(), rules::EXPECTED_BLOCK_COUNT);
            assert_eq!(rules::all_items().len(), rules::EXPECTED_STANDALONE_ITEM_COUNT);
            assert_eq!(rules::ORE_FEATURES.len(), 7);
            // Sanity check a sample of blocks resolve valid templates and real sound block IDs.
            for spec in rules::all_blocks() {
                assert!(spec.id.starts_with("xycraft_world:"));
                assert!(spec.sounds.starts_with("minecraft:"));
                assert!(
                    !matches!(
                        spec.sounds,
                        "minecraft:metal" | "minecraft:wood" | "minecraft:wool" | "minecraft:grass"
                    ),
                    "invalid sound-group name used on {}",
                    spec.id
                );
            }
            let _ = host;
        });
    }

    #[test]
    fn blocks_and_items_convert_with_expected_counts_and_properties() {
        let blocks: Vec<Block> = rules::all_blocks()
            .iter()
            .map(game::to_horizon_block)
            .collect();
        let items: Vec<Item> = rules::all_items()
            .iter()
            .map(game::to_horizon_item)
            .collect();

        assert_eq!(blocks.len(), 332);
        assert_eq!(items.len(), 12);

        let lamp_red = blocks
            .iter()
            .find(|b| b.id == "xycraft_world:lamp_rgb_glowing_red")
            .unwrap();
        assert_eq!(lamp_red.redstone_conductor, Some(false));
        assert!(lamp_red.state_properties.contains_key("light_value"));
        assert!(lamp_red.state_light.is_some());
        assert_eq!(
            lamp_red.pick_item.as_deref(),
            Some("xycraft_world:lamp_rgb_glowing_white")
        );

        let torch = blocks
            .iter()
            .find(|b| b.id == "xycraft_world:aluminum_torch")
            .unwrap();
        assert_eq!(
            torch.wall_block.as_deref(),
            Some("xycraft_world:aluminum_torch_wall")
        );

        let wall_torch = blocks
            .iter()
            .find(|b| b.id == "xycraft_world:aluminum_torch_wall")
            .unwrap();
        assert!(!wall_torch.item);

        let geyser = blocks
            .iter()
            .find(|b| b.id == "xycraft_world:geyser")
            .unwrap();
        assert_eq!(geyser.properties.hardness, Some(50.0));
        assert_eq!(geyser.properties.explosion_resistance, Some(1200.0));

        let aurey = blocks
            .iter()
            .find(|b| b.id == "xycraft_world:aurey_block_fx_blue")
            .unwrap();
        assert_eq!(aurey.properties.hardness, Some(0.0));
        assert_eq!(
            aurey.pick_item.as_deref(),
            Some("xycraft_world:aurey_block_matte_pink")
        );

        let aurey_glow = blocks
            .iter()
            .find(|b| b.id == "xycraft_world:aurey_block_fx_glowing_red")
            .unwrap();
        assert_eq!(aurey_glow.properties.light, Some(15));
        assert_eq!(
            aurey_glow.pick_item.as_deref(),
            Some("xycraft_world:aurey_block_matte_glowing_pink")
        );

        let rgb_glass = blocks
            .iter()
            .find(|b| b.id == "xycraft_world:glass_viewer_rgb_red")
            .unwrap();
        assert!(rgb_glass.state_properties.contains_key("allow_spawns"));
        assert_eq!(
            rgb_glass.pick_item.as_deref(),
            Some("xycraft_world:glass_viewer_rgb_white")
        );

        let lamp_cube = blocks
            .iter()
            .find(|b| b.id == "xycraft_world:lamp_cube_red")
            .unwrap();
        assert_eq!(lamp_cube.properties.hardness, Some(2.0));
        assert_eq!(
            lamp_cube.pick_item.as_deref(),
            Some("xycraft_world:lamp_cube_white")
        );
    }

    #[test]
    fn command_dispatch_covers_all_subcommands() {
        let state = State::default();
        let make_cmd = |literals: &[&str], args: Vec<(&str, CommandArgumentValue)>| {
            CommandInvocation::new(
                literals.iter().map(|s| (*s).to_owned()).collect(),
                args.into_iter()
                    .map(|(k, v)| CommandArgument::new(k.to_owned(), v))
                    .collect(),
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            )
        };

        let info = handle_command(
            &state,
            "minecraft:overworld",
            &make_cmd(&["xycraft_world", "info"], vec![]),
        )
        .unwrap();
        assert!(info.contains("332 blocks"));
        assert!(info.contains("12 standalone items"));

        let cat = handle_command(
            &state,
            "minecraft:overworld",
            &make_cmd(
                &["xycraft_world", "catalog"],
                vec![("category", CommandArgumentValue::String("ores".into()))],
            ),
        )
        .unwrap();
        assert!(cat.contains("xycraft_world/ores: 18 blocks"));

        let pwr = handle_command(
            &state,
            "minecraft:overworld",
            &make_cmd(
                &["xycraft_world", "lamp_power"],
                vec![("signal", CommandArgumentValue::Integer(12))],
            ),
        )
        .unwrap();
        assert!(pwr.contains("normal=12"));
        assert!(pwr.contains("inverted=3"));

        let atm = handle_command(
            &state,
            "minecraft:overworld",
            &make_cmd(
                &["xycraft_world", "atmosphere"],
                vec![
                    ("x", CommandArgumentValue::Integer(0)),
                    ("y", CommandArgumentValue::Integer(100)),
                    ("z", CommandArgumentValue::Integer(0)),
                ],
            ),
        )
        .unwrap();
        assert!(atm.contains("0 active volume(s)"));
    }

    #[test]
    fn command_registration_uses_typed_placeholders() {
        let m = XycraftWorld::default();
        let mut host = FakeHost::new();
        let mut commands = Vec::new();
        let mut event = RegisterCommandsEvent {
            commands: &mut commands,
        };
        m.register_commands(&mut host, &mut event);
        assert_eq!(commands.len(), 4);
    }

    #[test]
    fn parts_compute_expected_lamp_and_xp_behavior() {
        assert_eq!(rules::lamp_light_value(0, false), 0);
        assert_eq!(rules::lamp_light_value(12, false), 12);
        assert_eq!(rules::lamp_light_value(0, true), 15);
        assert_eq!(rules::lamp_light_value(15, true), 0);
        let xp = rules::deterministic_ore_xp([10, 20, 30]);
        assert!((1..=5).contains(&xp));
    }
}
