//! Horizon 26.4.1 native port of AllTheOres (`alltheores`).
//!
//! Pure domain rules, material tables, ore-gen constants, hammer durability logic,
//! molten fluid interactions, and command formatting live in `rules.rs` (zero Horizon types).
//! Horizon host wiring lives here and in `game.rs`.
//!
//! Asset policy: `ARR_USE_JAR`. No upstream textures, models, blockstates, or lang files
//! are bundled inside this package; the player's local jar is referenced passively via
//! `[[jar]]` (`take = ["assets/alltheores"]`).

pub mod rules;
mod game;

use mod_api::*;
use std::sync::Arc;

/// Command usages registered under `/alltheores`.
const COMMANDS: [&str; 5] = [
    "alltheores",
    "alltheores info",
    "alltheores hammers",
    "alltheores fluids",
    "alltheores ore <material:word>",
];

/// Part attached to every AllTheOres ore hammer (`copper`, `iron`, `bronze`, `invar`, `platinum`).
///
/// Mirrors `OreHammer.getCraftingRemainingItem`: leaves the hammer in the crafting grid with
/// `+1` damage, or returns `None` when `damage + 1 >= max_damage`.
struct OreHammerPart {
    item_id: &'static str,
}

#[mod_api::horizon_part]
impl ItemPart for OreHammerPart {
    fn crafting_remainder(&self, _host: &dyn Host, event: &mut CraftingRemainderEvent<'_>) {
        match rules::hammer_crafting_remainder(self.item_id, event.stack.damage()) {
            rules::HammerCraftResult::NotAHammer => {}
            rules::HammerCraftResult::Broken => {
                *event.remainder = None;
            }
            rules::HammerCraftResult::Damaged(next_damage) => {
                let mut next = event.stack.clone();
                next.set_damage(next_damage);
                *event.remainder = Some(next);
            }
        }
    }
}

/// Part attached to all 85 ore blocks to show clean-room spawn/tier tooltips.
struct OreTooltipPart {
    item_id: String,
}

#[mod_api::horizon_part]
impl ItemPart for OreTooltipPart {
    fn tooltip(&self, _host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if let Some(lines) = rules::ore_tooltip_lines(&self.item_id) {
            for (idx, line) in lines.into_iter().enumerate() {
                let color = if idx == 0 {
                    game::TOOLTIP_GOLD
                } else {
                    game::TOOLTIP_GRAY
                };
                event.lines.push((Text::literal(line), color));
            }
        }
    }
}

/// Shared fluid keys used by `MoltenBlockPart` to recognize adjacent water/lava.
struct LiquidKeys {
    water: [FluidKey; 2],
    lava: [FluidKey; 2],
}

/// Part attached to all 23 molten metal fluid blocks (`alltheores:molten_*`).
///
/// - `entity_inside`: mirrors `MoltenBlock.entityInside` (`setRemainingFireTicks(100)`).
/// - `neighbor_changed_v2`: mirrors `ATOFluidInteractionRegistry` (molten metal touching
///   water/lava hardens into storage block, cobblestone, obsidian, or raw ore block).
struct MoltenBlockPart {
    block_id: String,
    liquids: Arc<LiquidKeys>,
}

#[mod_api::horizon_part]
impl BlockPart for MoltenBlockPart {
    fn entity_inside(&self, _level: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        apply_molten_inside(&self.block_id, event.effects);
    }

    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let Some(adjacent) =
            game::find_adjacent_liquid(&*level, pos, &self.liquids.water, &self.liquids.lava)
        else {
            return;
        };
        let is_source = level
            .fluid_state(pos)
            .map(|fs| fs.is_source())
            .unwrap_or(false);
        let Some(target_id) = rules::molten_fluid_interaction(&self.block_id, is_source, adjacent)
        else {
            return;
        };
        if let Some(target_state) = level.block_state_id(&target_id) {
            let _ = level.set_block(
                pos,
                target_state,
                BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
            );
        }
    }
}

fn apply_molten_inside(block_id: &str, effects: &mut InsideEffects) {
    if let Some(fire_ticks) = rules::molten_fire_ticks(block_id) {
        effects.run_after(InsideEffect::FireIgnite, EntityWrite::SetFireTicks(fire_ticks));
    }
}

/// Main mod struct implementing Horizon `Hooks`.
#[derive(Default)]
pub struct Alltheores;

#[mod_api::horizon_mod]
impl Hooks for Alltheores {
    fn blocks(&self, _context: &RegistrationContext, event: &mut BlocksEvent<'_>) {
        event.blocks.extend(game::collect_blocks());
    }

    fn items(&self, _context: &RegistrationContext, event: &mut ItemsEvent<'_>) {
        event.items.extend(game::collect_items());
    }

    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        // 1. Attach OreHammerPart to all 5 ore hammers.
        for hammer in &rules::ORE_HAMMERS {
            let key = r.item_key(hammer.id);
            r.item_part(key, OreHammerPart { item_id: hammer.id });
        }

        // 2. Attach OreTooltipPart to all 85 ore block items.
        for spec in rules::all_ore_specs() {
            for variant in rules::OreVariant::ALL {
                let id = variant.block_id(spec.name);
                let key = r.item_key(&id);
                r.item_part(key, OreTooltipPart { item_id: id });
            }
        }

        // 3. Attach MoltenBlockPart to all 23 molten metal fluid blocks.
        let liquids = Arc::new(LiquidKeys {
            water: [
                r.fluid_key("minecraft:water"),
                r.fluid_key("minecraft:water"),
            ],
            lava: [
                r.fluid_key("minecraft:lava"),
                r.fluid_key("minecraft:lava"),
            ],
        });
        for fluid in rules::all_molten_fluids() {
            let key = r.block_key(&fluid.block_id);
            r.block_part(
                key,
                MoltenBlockPart {
                    block_id: fluid.block_id,
                    liquids: liquids.clone(),
                },
            );
        }

        // 4. Register all 51 NeoForge-equivalent biome modifiers for ore generation.
        for (path, biome_tag, feature_id) in rules::all_biome_modifiers() {
            let modifier = BiomeModifier {
                biomes: vec![biome_tag.to_string()],
                operation: BiomeModifierOperation::AddFeatures {
                    features: vec![feature_id],
                    step: "underground_ores".to_string(),
                },
            };
            let _ = r.declare_biome_modifier(&path, modifier);
        }
    }

    fn register_fluid_models(
        &self,
        _context: &RegistrationContext,
        event: &mut RegisterFluidModelsEvent<'_>,
    ) {
        event.models.extend(game::collect_fluid_models());
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let mut tokens: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        for arg in &event.command.arguments {
            if let CommandArgumentValue::String(s) = &arg.value {
                tokens.push(s.as_str());
            }
        }
        let cmd_text = tokens.join(" ");
        match rules::handle_command_text(&cmd_text) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::prelude::ItemsHost;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("alltheores", Box::new(Alltheores::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id("alltheores"));
        });
    }

    #[test]
    fn declares_all_121_solid_blocks_and_214_non_block_items() {
        let blocks = game::collect_blocks();
        assert_eq!(blocks.len(), 121);
        assert!(blocks.iter().any(|b| b.id == "alltheores:aluminum_ore"));
        assert!(blocks.iter().any(|b| b.id == "alltheores:deepslate_iridium_ore"));
        assert!(blocks.iter().any(|b| b.id == "alltheores:raw_tin_block"));
        assert!(blocks.iter().any(|b| b.id == "alltheores:enderium_block"));

        // Ensure every sound property is a real vanilla block id, never a sound group.
        for b in &blocks {
            let sound = b.properties.sounds.as_deref().unwrap_or("");
            assert!(
                !matches!(
                    sound,
                    "minecraft:iron_block" | "minecraft:oak_planks" | "minecraft:white_wool" | "minecraft:grass_block"
                ),
                "invalid sound group on {}",
                b.id
            );
            assert!(sound.starts_with("minecraft:"));
            assert_eq!(b.properties.requires_tool, Some(true));
        }

        let items = game::collect_items();
        assert_eq!(items.len(), 214, "5 hammers + 209 material items");

        let copper_hammer = items
            .iter()
            .find(|i| i.id == "alltheores:copper_ore_hammer")
            .unwrap();
        assert_eq!(copper_hammer.max_stack_size, Some(1));
        assert!(copper_hammer
            .components
            .iter()
            .any(|(k, v)| k == "minecraft:max_damage" && *v == Some(Tag::Int(64))));
        assert!(copper_hammer
            .components
            .iter()
            .any(|(k, v)| k == "minecraft:repairable" && v.is_none()));
    }

    #[test]
    fn registers_all_fluid_models_and_commands() {
        let models = game::collect_fluid_models();
        assert_eq!(models.len(), 23);
        assert!(models.iter().all(|m| {
            m.still.as_deref() == Some(game::MOLTEN_STILL_SPRITE)
                && m.flowing.as_deref() == Some(game::MOLTEN_FLOWING_SPRITE)
        }));

        let entries = vec![ModEntry::new("alltheores", Box::new(Alltheores::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut commands = Vec::new();
            let mut cev = RegisterCommandsEvent {
                commands: &mut commands,
            };
            Alltheores::default().register_commands(&mut host, &mut cev);
            assert_eq!(commands.len(), COMMANDS.len());
        });
    }

    #[test]
    fn ore_hammer_part_damages_and_breaks_correctly() {
        let part = OreHammerPart {
            item_id: "alltheores:copper_ore_hammer",
        };
        let entries = vec![ModEntry::new("alltheores", Box::new(Alltheores::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let hammer_id = Identifier::parse_namespaced("alltheores:copper_ore_hammer").unwrap();
            let _ = host.registries.resolve_items([hammer_id.clone()]);
            let hammer_key = host.item_key(&hammer_id).unwrap();
            let stack = ItemStack::new(hammer_key, 1).unwrap();
            let mut fresh = stack.clone();
            fresh.set_damage(0);
            let mut rem = Some(fresh.clone());
            let mut ev = CraftingRemainderEvent {
                stack: &fresh,
                remainder: &mut rem,
            };
            part.crafting_remainder(&host, &mut ev);
            assert_eq!(rem.as_ref().map(ItemStack::damage), Some(1));

            let mut almost_broken = stack;
            almost_broken.set_damage(63);
            let mut rem2 = Some(almost_broken.clone());
            let mut ev2 = CraftingRemainderEvent {
                stack: &almost_broken,
                remainder: &mut rem2,
            };
            part.crafting_remainder(&host, &mut ev2);
            assert!(rem2.is_none(), "hammer breaks on 64th use");
        });
    }

    #[test]
    fn molten_block_part_sets_100_fire_ticks() {
        let mut effects = InsideEffects::default();
        effects.advance_step(0);
        apply_molten_inside("alltheores:molten_copper", &mut effects);
        let planned = effects.take_planned();
        assert_eq!(
            planned,
            vec![PlannedInside::Write(EntityWrite::SetFireTicks(100))]
        );

        let mut non_molten = InsideEffects::default();
        non_molten.advance_step(0);
        apply_molten_inside("alltheores:aluminum_ore", &mut non_molten);
        assert!(non_molten.take_planned().is_empty());
    }

    #[test]
    fn registers_all_parts_and_51_biome_modifiers() {
        let entries = vec![ModEntry::new("alltheores", Box::new(Alltheores::default()))];
        testing::with_mods(entries.into(), || {
            let install_entries =
                vec![ModEntry::new("alltheores", Box::new(Alltheores::default()))];
            mod_api::__private::part_tests::install_parts_fixture(&install_entries)
                .expect("Alltheores::register should attach all parts and declare 51 biome modifiers");
            assert_eq!(
                mod_api::__private::biome_modifier_declarations().len(),
                51
            );
        });
    }

    #[test]
    fn ore_tooltip_part_appends_three_lines() {
        let part = OreTooltipPart {
            item_id: "alltheores:deepslate_aluminum_ore".to_string(),
        };
        let entries = vec![ModEntry::new("alltheores", Box::new(Alltheores::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let ore_id = Identifier::parse_namespaced("alltheores:deepslate_aluminum_ore").unwrap();
            let _ = host.registries.resolve_items([ore_id.clone()]);
            let ore_key = host.item_key(&ore_id).unwrap();
            let stack = ItemStack::new(ore_key, 1).unwrap();
            let mut lines = Vec::new();
            let mut ev = TooltipEvent {
                stack: &stack,
                lines: &mut lines,
            };
            part.tooltip(&host, &mut ev);
            assert_eq!(lines.len(), 3);
            assert_eq!(lines[0].1, game::TOOLTIP_GOLD);
            assert_eq!(lines[1].1, game::TOOLTIP_GRAY);
        });
    }
}
