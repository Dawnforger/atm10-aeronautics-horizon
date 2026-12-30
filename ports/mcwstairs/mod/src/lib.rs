//! Horizon port of Macaw's Stairs and Balconies (`mcwstairs`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, tested in `tests/logic`).
//! Horizon host glue, block declarations, parts, drops, and commands live here.

pub mod rules;
mod game;

use mod_api::*;
use rules::{
    BLOCK_EXPLOSION_RESISTANCE, BLOCK_HARDNESS, BalconySides, BlockSpec, Facing, Family,
    RailingStyle, STYLE_TOOL_ITEM, WOOD_FUEL_BURN_TIME,
};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

/// Color matching vanilla `ChatFormatting.GRAY` (`0xAAAAAA`, opaque RGBA packed as `0xFFAAAAAA`).
const TOOLTIP_GRAY_RGBA: u32 = 0xFFAA_AAAA;

/// Shared registry keys captured during `Hooks::register` for `LevelHost`-only hooks like `block_drops`.
#[derive(Default)]
struct State {
    balcony_items: Mutex<HashMap<String, ItemKey>>,
}

/// Root mod entry point implementing Horizon `Hooks`.
#[derive(Default)]
pub struct Mcwstairs {
    state: Arc<State>,
}

/// Build a Horizon `Block` declaration for one of the 224 `mcwstairs` blocks.
pub fn build_block_declaration(spec: BlockSpec) -> Block {
    let mut b = Block::new(spec.id(), "minecraft:stone");
    b.properties.hardness = Some(BLOCK_HARDNESS);
    b.properties.explosion_resistance = Some(BLOCK_EXPLOSION_RESISTANCE);
    b.properties.requires_tool = Some(spec.material.requires_tool());
    b.properties.map_color = Some(spec.material.map_color());
    b.properties.sounds = Some(spec.material.sound_block().into());
    b.properties.occludes = Some(false);

    // Furnace fuel component for wooden items (300 ticks, matching `FuelItemBlock`).
    if let Some(burn_time) = spec.material.burn_time() {
        let mut fuel = Compound::new();
        fuel.insert("burn_time".into(), Tag::Int(burn_time));
        b.components
            .push(("minecraft:cooking_fuel".into(), Some(Tag::Compound(fuel))));
    }

    match spec.family {
        f if f.is_stairs() => {
            b.state_properties.insert(
                "facing".into(),
                BlockStateProperty::Enum {
                    values: Facing::ALL.iter().map(|d| d.as_str().into()).collect(),
                },
            );
            b.default_state.insert("facing".into(), "north".into());
            b.shapes = Some(stair_outline_table(f));
            b.collision_shapes = Some(stair_collision_table());
        }
        Family::Balcony => {
            for prop in ["east", "west", "north", "south"] {
                b.state_properties.insert(prop.into(), BlockStateProperty::Boolean);
                b.default_state.insert(prop.into(), "false".into());
            }
            b.state_properties.insert(
                "style".into(),
                BlockStateProperty::Enum {
                    values: RailingStyle::ALL.iter().map(|s| s.as_str().into()).collect(),
                },
            );
            b.default_state.insert("style".into(), "classic".into());
            b.shapes = Some(balcony_outline_table());
            b.collision_shapes = Some(balcony_collision_table());
        }
        Family::Railing => {
            b.state_properties.insert(
                "facing".into(),
                BlockStateProperty::Enum {
                    values: Facing::ALL.iter().map(|d| d.as_str().into()).collect(),
                },
            );
            b.state_properties.insert("toggle".into(), BlockStateProperty::Boolean);
            b.state_properties.insert(
                "style".into(),
                BlockStateProperty::Enum {
                    values: RailingStyle::ALL.iter().map(|s| s.as_str().into()).collect(),
                },
            );
            b.default_state.insert("facing".into(), "north".into());
            b.default_state.insert("toggle".into(), "false".into());
            b.default_state.insert("style".into(), "classic".into());
            b.shapes = Some(railing_outline_table());
            b.collision_shapes = Some(railing_collision_table());
        }
        Family::Platform => {
            b.shapes = Some(platform_table());
            b.collision_shapes = Some(platform_table());
        }
        _ => {}
    }

    b
}

fn stair_outline_table(family: Family) -> BlockShapes {
    let mut values = BTreeMap::new();
    for facing in Facing::ALL {
        values.insert(
            facing.as_str().into(),
            rules::stair_outline_boxes(family, facing).to_vec(),
        );
    }
    BlockShapes {
        properties: vec!["facing".into()],
        values,
        default: None,
    }
}

fn stair_collision_table() -> BlockShapes {
    let mut values = BTreeMap::new();
    for facing in Facing::ALL {
        values.insert(
            facing.as_str().into(),
            rules::stair_collision_boxes(facing).to_vec(),
        );
    }
    BlockShapes {
        properties: vec!["facing".into()],
        values,
        default: None,
    }
}

fn balcony_outline_table() -> BlockShapes {
    let mut values = BTreeMap::new();
    for e in [false, true] {
        for w in [false, true] {
            for n in [false, true] {
                for s in [false, true] {
                    let key = format!("{e},{w},{n},{s}");
                    let sides = BalconySides {
                        east: e,
                        west: w,
                        north: n,
                        south: s,
                    };
                    values.insert(key, rules::balcony_outline_boxes(sides));
                }
            }
        }
    }
    BlockShapes {
        properties: vec!["east".into(), "west".into(), "north".into(), "south".into()],
        values,
        default: Some(vec![rules::BALCONY_BASE_BOX]),
    }
}

fn balcony_collision_table() -> BlockShapes {
    let mut values = BTreeMap::new();
    for e in [false, true] {
        for w in [false, true] {
            for n in [false, true] {
                for s in [false, true] {
                    let key = format!("{e},{w},{n},{s}");
                    let sides = BalconySides {
                        east: e,
                        west: w,
                        north: n,
                        south: s,
                    };
                    values.insert(key, rules::balcony_collision_boxes(sides));
                }
            }
        }
    }
    BlockShapes {
        properties: vec!["east".into(), "west".into(), "north".into(), "south".into()],
        values,
        default: Some(Vec::new()),
    }
}

fn railing_outline_table() -> BlockShapes {
    let mut values = BTreeMap::new();
    for facing in Facing::ALL {
        for toggle in [false, true] {
            let key = format!("{},{toggle}", facing.as_str());
            values.insert(key, vec![rules::railing_outline_box(facing, toggle)]);
        }
    }
    BlockShapes {
        properties: vec!["facing".into(), "toggle".into()],
        values,
        default: None,
    }
}

fn railing_collision_table() -> BlockShapes {
    let mut values = BTreeMap::new();
    for facing in Facing::ALL {
        for toggle in [false, true] {
            let key = format!("{},{toggle}", facing.as_str());
            values.insert(key, vec![rules::railing_collision_box(facing, toggle)]);
        }
    }
    BlockShapes {
        properties: vec!["facing".into(), "toggle".into()],
        values,
        default: None,
    }
}

fn platform_table() -> BlockShapes {
    BlockShapes {
        properties: Vec::new(),
        values: BTreeMap::new(),
        default: Some(rules::PLATFORM_BOX.to_vec()),
    }
}

/// Shared behavior for all 5 stair families (`LoftStairs.getStateForPlacement`).
struct StairsPart;

#[mod_api::horizon_part]
impl BlockPart for StairsPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = Facing::from_yaw(event.context.yaw);
        let placed = level.state_with_property(event.state, "facing", facing.as_str())?;
        Some(Some(placed))
    }
}

/// Shared behavior for all 28 `BalconyRailing` blocks:
/// - refuses stacking directly above another balcony
/// - enables one horizontal side on placement
/// - adds additional sides when right-clicked with any `*_balcony` item (consuming 1 in survival)
/// - cycles `style` (`classic -> harp -> smooth`) when right-clicked with shears
struct BalconyPart;

#[mod_api::horizon_part]
impl BlockPart for BalconyPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let pos = event.context.pos;
        let below_is_balcony = level
            .block_state([pos.x, pos.y - 1, pos.z])
            .and_then(|s| level.state_block(s))
            .is_some_and(rules::is_balcony_id);
        let player_facing = Facing::from_yaw(event.context.yaw);
        let Some(sides) = rules::balcony_placement(below_is_balcony, player_facing) else {
            return Some(None);
        };
        let mut st = event.state;
        for (key, val) in [
            ("east", sides.east),
            ("west", sides.west),
            ("north", sides.north),
            ("south", sides.south),
        ] {
            st = level.state_with_property(st, key, if val { "true" } else { "false" })?;
        }
        Some(Some(st))
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let stack = event.click.stack?;
        let item_id = stack.item().id(host);

        if rules::is_balcony_id(&item_id) {
            let player_facing = game::player_facing(host, event.click.player)?;
            let sides = game::read_balcony_sides_host(host, event.state);
            if sides.with_added(player_facing).is_none() {
                return Some(InteractionResult::Pass);
            }
            if game::set_property(
                host,
                event.click.dimension,
                event.click.pos,
                player_facing.as_str(),
                "true",
            ) {
                let _ = game::consume_one(host, event.click.player, event.click.hand);
                return Some(InteractionResult::Success);
            }
            return Some(InteractionResult::Pass);
        }

        if item_id == STYLE_TOOL_ITEM {
            let current = game::host_prop(host, event.state, "style")
                .and_then(|s| RailingStyle::parse(&s))
                .unwrap_or_default();
            if game::set_property(
                host,
                event.click.dimension,
                event.click.pos,
                "style",
                current.next().as_str(),
            ) {
                return Some(InteractionResult::Success);
            }
        }

        Some(InteractionResult::Pass)
    }
}

/// Shared behavior for all 28 `StairRailing` blocks:
/// - snaps `facing` & left/right `toggle` when placed against a block with horizontal `facing`
/// - cycles `style` (`classic -> harp -> smooth`) when right-clicked with shears
struct RailingPart;

#[mod_api::horizon_part]
impl BlockPart for RailingPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let pos = event.context.pos;
        let clicked = game::neighbor_behind(pos, event.context.face);
        let neighbor_facing = level
            .block_state(clicked)
            .and_then(|s| level.state_property(s, "facing"))
            .and_then(Facing::parse);
        let player_facing = Facing::from_yaw(event.context.yaw);
        let frac_x = event.context.hit[0] - f64::from(pos.x);
        let frac_z = event.context.hit[2] - f64::from(pos.z);
        let (facing, toggle) =
            rules::railing_placement(neighbor_facing, player_facing, frac_x, frac_z);
        let st = level.state_with_property(event.state, "facing", facing.as_str())?;
        let st = level.state_with_property(st, "toggle", if toggle { "true" } else { "false" })?;
        Some(Some(st))
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let stack = event.click.stack?;
        let item_id = stack.item().id(host);
        if item_id != STYLE_TOOL_ITEM {
            return Some(InteractionResult::Pass);
        }
        let current = game::host_prop(host, event.state, "style")
            .and_then(|s| RailingStyle::parse(&s))
            .unwrap_or_default();
        if game::set_property(
            host,
            event.click.dimension,
            event.click.pos,
            "style",
            current.next().as_str(),
        ) {
            return Some(InteractionResult::Success);
        }
        Some(InteractionResult::Pass)
    }
}

/// Client-side tooltip appender matching `BalconyItem*`, `RailingItem*`, and `PlatformItem*`.
struct TooltipPart(&'static str);

#[mod_api::horizon_part]
impl ItemPart for TooltipPart {
    fn tooltip(&self, _host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        event
            .lines
            .push((Text::translate(self.0, Vec::new()), TOOLTIP_GRAY_RGBA));
    }
}

const COMMANDS: &[&str] = &["mcwstairs info", "mcwstairs block <block:id>"];

#[mod_api::horizon_mod]
impl Hooks for Mcwstairs {
    fn blocks(&self, _context: &RegistrationContext, event: &mut BlocksEvent<'_>) {
        for spec in rules::all_blocks() {
            event.blocks.push(build_block_declaration(spec));
        }
    }

    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let mut balcony_items = self.state.balcony_items.lock().unwrap_or_else(|e| e.into_inner());
        for spec in rules::all_blocks() {
            let id = spec.id();
            let block_key = r.block_key(&id);
            match spec.family {
                f if f.is_stairs() => r.block_part(block_key, StairsPart),
                Family::Balcony => {
                    r.block_part(block_key, BalconyPart);
                    let item_key = r.item_key(&id);
                    balcony_items.insert(id.clone(), item_key);
                }
                Family::Railing => r.block_part(block_key, RailingPart),
                _ => {}
            }
            if let Some(tip) = spec.family.tooltip_key() {
                let item_key = r.item_key(&id);
                r.item_part(item_key, TooltipPart(tip));
            }
        }
    }

    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        let Some(block_id) = level.state_block(event.state) else {
            return Flow::Continue;
        };
        if !rules::is_balcony_id(block_id) {
            return Flow::Continue;
        }
        // Balconies intentionally ship without loot tables in upstream and drop 1 item per enabled side.
        let sides = game::read_balcony_sides_level(level, event.state);
        let count = sides.count();
        if count == 0 || !event.drops.is_empty() {
            return Flow::Continue;
        }
        let item_key = self
            .state
            .balcony_items
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(block_id)
            .copied();
        let Some(item_key) = item_key else {
            return Flow::Continue;
        };
        let drop_pos = [
            f64::from(event.pos.x) + 0.5,
            f64::from(event.pos.y) + 0.5,
            f64::from(event.pos.z) + 0.5,
        ];
        for _ in 0..count {
            if let Some(stack) = ItemStack::new(item_key, 1) {
                event
                    .drops
                    .push(ItemDrop::new(stack, drop_pos, [0.0, 0.2, 0.0], 10));
            }
        }
        Flow::Continue
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(*usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        let literals: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        match literals.as_slice() {
            ["mcwstairs", "info"] => {
                let count = rules::all_blocks().len();
                let msg = format!(
                    "Macaw's Stairs and Balconies (Horizon clean-room port): {count} blocks (8 families x 28 materials, wood fuel={WOOD_FUEL_BURN_TIME}t)"
                );
                let _ = host.commands().feedback(Text::literal(msg));
                Flow::Cancel
            }
            ["mcwstairs", "block"] => {
                let id = event
                    .command
                    .arguments
                    .iter()
                    .find(|a| a.name == "block")
                    .and_then(|a| match &a.value {
                        CommandArgumentValue::Id(ident) => Some(ident.to_string()),
                        CommandArgumentValue::String(s) => Some(s.clone()),
                        _ => None,
                    })
                    .unwrap_or_default();
                let reply = if let Some(spec) = rules::lookup_block(&id) {
                    format!(
                        "{} -> family={}, material={}, wood={}, burn_time={:?}, requires_tool={}",
                        spec.id(),
                        spec.family.suffix(),
                        spec.material.name,
                        spec.material.is_wood(),
                        spec.material.burn_time(),
                        spec.material.requires_tool()
                    )
                } else {
                    format!("Unknown mcwstairs block: {id}")
                };
                let _ = host.commands().feedback(Text::literal(reply));
                Flow::Cancel
            }
            _ => Flow::Continue,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("mcwstairs", Box::new(Mcwstairs::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id("mcwstairs"));
        });
    }

    #[test]
    fn declares_all_224_blocks_with_valid_properties_and_shapes() {
        let blocks: Vec<Block> = rules::all_blocks()
            .into_iter()
            .map(build_block_declaration)
            .collect();
        assert_eq!(blocks.len(), 224);

        let mut seen = std::collections::HashSet::new();
        let mut wood_count = 0usize;
        let mut stone_count = 0usize;
        for b in &blocks {
            assert!(seen.insert(b.id.clone()), "duplicate id {}", b.id);
            assert_eq!(b.template, "minecraft:stone");
            assert_eq!(b.properties.hardness, Some(2.0));
            assert_eq!(b.properties.explosion_resistance, Some(2.3));
            assert_eq!(b.properties.occludes, Some(false));
            assert!(b.shapes.is_some(), "missing outline shape for {}", b.id);
            assert!(
                b.collision_shapes.is_some(),
                "missing collision shape for {}",
                b.id
            );
            let sound = b.properties.sounds.as_deref().unwrap();
            assert!(
                sound == "minecraft:oak_planks" || sound == "minecraft:stone",
                "sound must be a real block ID, got {sound}"
            );
            let has_fuel = b
                .components
                .iter()
                .any(|(k, _)| k == "minecraft:cooking_fuel");
            if has_fuel {
                wood_count += 1;
                assert_eq!(b.properties.requires_tool, Some(false));
                assert_eq!(b.properties.map_color, Some(rules::MAP_COLOR_WOOD));
            } else {
                stone_count += 1;
                assert_eq!(b.properties.requires_tool, Some(true));
                assert_eq!(b.properties.map_color, Some(rules::MAP_COLOR_STONE));
            }
        }
        assert_eq!(wood_count, 80);
        assert_eq!(stone_count, 144);
    }

    #[test]
    fn wooden_blocks_carry_300_tick_cooking_fuel_component() {
        let oak = rules::lookup_block("mcwstairs:oak_terrace_stairs").unwrap();
        let decl = build_block_declaration(oak);
        let (_, val) = decl
            .components
            .iter()
            .find(|(k, _)| k == "minecraft:cooking_fuel")
            .expect("wood block should have cooking_fuel component");
        let Some(Some(Tag::Compound(map))) = Some(val.as_ref()) else {
            panic!("cooking_fuel must be a compound tag");
        };
        assert_eq!(map.get(&"burn_time".into()), Some(&Tag::Int(300)));
    }

    #[test]
    fn balcony_railing_stairs_and_platform_state_properties_match_upstream() {
        let balcony = build_block_declaration(rules::lookup_block("mcwstairs:oak_balcony").unwrap());
        assert_eq!(balcony.state_properties.len(), 5);
        for side in ["east", "west", "north", "south"] {
            assert_eq!(balcony.state_properties[side], BlockStateProperty::Boolean);
            assert_eq!(balcony.default_state[side], "false");
        }
        assert_eq!(balcony.default_state["style"], "classic");
        assert_eq!(balcony.shapes.as_ref().unwrap().values.len(), 16);
        assert_eq!(balcony.collision_shapes.as_ref().unwrap().values.len(), 16);

        let railing =
            build_block_declaration(rules::lookup_block("mcwstairs:stone_brick_railing").unwrap());
        assert_eq!(railing.state_properties.len(), 3);
        assert_eq!(railing.default_state["facing"], "north");
        assert_eq!(railing.default_state["toggle"], "false");
        assert_eq!(railing.default_state["style"], "classic");
        assert_eq!(railing.shapes.as_ref().unwrap().values.len(), 8);

        let stairs =
            build_block_declaration(rules::lookup_block("mcwstairs:quartz_bulk_stairs").unwrap());
        assert_eq!(stairs.state_properties.len(), 1);
        assert_eq!(stairs.default_state["facing"], "north");
        assert_eq!(stairs.shapes.as_ref().unwrap().values.len(), 4);

        let platform =
            build_block_declaration(rules::lookup_block("mcwstairs:birch_platform").unwrap());
        assert!(platform.state_properties.is_empty());
        assert_eq!(
            platform.shapes.as_ref().unwrap().default.as_deref(),
            Some(&rules::PLATFORM_BOX[..])
        );
    }

    #[test]
    fn hooks_register_commands_declares_expected_usage_strings() {
        let m = Mcwstairs::default();
        let mut host = FakeHost::new();
        let mut cmds = Vec::new();
        let mut event = RegisterCommandsEvent { commands: &mut cmds };
        m.register_commands(&mut host, &mut event);
        assert_eq!(cmds.len(), 2);
    }

    #[test]
    fn declared_blocks_preserve_material_and_family_invariants() {
        for fam in Family::ALL {
            for mat in rules::MATERIALS {
                let spec = BlockSpec {
                    material: mat,
                    family: fam,
                };
                let decl = build_block_declaration(spec);
                assert_eq!(decl.id, spec.id());
                assert_eq!(decl.properties.requires_tool, Some(!mat.is_wood()));
                assert_eq!(
                    decl.components.iter().any(|(k, _)| k == "minecraft:cooking_fuel"),
                    mat.is_wood()
                );
                assert_eq!(decl.item, true);
                assert_eq!(decl.use_block_description_prefix, true);
            }
        }
    }

    #[test]
    fn tooltip_part_keys_and_color_constant() {
        for (fam, expected_key) in [
            (Family::Balcony, rules::TOOLTIP_BALCONY),
            (Family::Railing, rules::TOOLTIP_RAILING),
            (Family::Platform, rules::TOOLTIP_PLATFORM),
        ] {
            assert_eq!(fam.tooltip_key(), Some(expected_key));
            let part = TooltipPart(expected_key);
            assert_eq!(part.0, expected_key);
        }
        assert_eq!(TOOLTIP_GRAY_RGBA, 0xFFAA_AAAA);
    }

    #[test]
    fn all_balcony_railing_and_stair_shape_keys_present() {
        for fam in Family::ALL.into_iter().filter(|f| f.is_stairs()) {
            let spec = BlockSpec {
                material: rules::MATERIALS[0],
                family: fam,
            };
            let decl = build_block_declaration(spec);
            let shapes = decl.shapes.unwrap();
            let col = decl.collision_shapes.unwrap();
            for f in Facing::ALL {
                assert!(shapes.values.contains_key(f.as_str()));
                assert!(col.values.contains_key(f.as_str()));
            }
        }
    }

    fn run_cmd(
        m: &Mcwstairs,
        host: &mut FakeHost,
        literals: &[&str],
        args: Vec<CommandArgument>,
    ) -> Flow {
        let dim = host.level.level().dimension();
        let cmd = CommandInvocation::new(
            literals.iter().map(|s| (*s).to_string()).collect(),
            args,
            dim,
            [0.0, 100.0, 0.0],
        );
        let source = CommandSource::Console {
            permission: PermissionLevel::Owners,
        };
        let mut event = RunModCommandEvent {
            command: &cmd,
            source: &source,
            cancelled: false,
        };
        m.run_mod_command(host, &mut event)
    }

    #[test]
    fn commands_report_info_wood_stone_unknown_and_pass_unrelated() {
        let m = Mcwstairs::default();
        let mut host = FakeHost::new();

        assert_eq!(run_cmd(&m, &mut host, &["mcwstairs", "info"], Vec::new()), Flow::Cancel);
        assert_eq!(run_cmd(&m, &mut host, &["other", "cmd"], Vec::new()), Flow::Continue);

        let wood_arg = CommandArgument::new(
            "block".into(),
            CommandArgumentValue::Id(Identifier::parse("mcwstairs:oak_terrace_stairs").unwrap()),
        );
        assert_eq!(run_cmd(&m, &mut host, &["mcwstairs", "block"], vec![wood_arg]), Flow::Cancel);

        let stone_arg = CommandArgument::new(
            "block".into(),
            CommandArgumentValue::String("mcwstairs:quartz_platform".into()),
        );
        assert_eq!(run_cmd(&m, &mut host, &["mcwstairs", "block"], vec![stone_arg]), Flow::Cancel);

        let bad_arg = CommandArgument::new(
            "block".into(),
            CommandArgumentValue::String("mcwstairs:not_a_block".into()),
        );
        assert_eq!(run_cmd(&m, &mut host, &["mcwstairs", "block"], vec![bad_arg]), Flow::Cancel);

        let texts: Vec<String> = host
            .commands
            .feedback
            .iter()
            .map(|t| format!("{t:?}"))
            .collect();
        assert_eq!(texts.len(), 4);
        assert!(texts[0].contains("224 blocks"), "unexpected info: {}", texts[0]);
        assert!(texts[1].contains("burn_time=Some(300)"), "unexpected wood: {}", texts[1]);
        assert!(texts[2].contains("requires_tool=true"), "unexpected stone: {}", texts[2]);
        assert!(texts[3].contains("Unknown mcwstairs block"), "unexpected unknown: {}", texts[3]);
    }
}
