//! Horizon port of Create: Dragons Plus (`create_dragons_plus`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, unit-tested in `tests/logic/`).
//! Horizon host glue, declarations, Parts, capabilities, fluids, cauldrons, and `/cdp` live here.

pub mod optional_data;
pub mod rules;
mod game;

use mod_api::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const COMMANDS: &[&str] = &[
    "cdp",
    "cdp info",
    "cdp config",
    "cdp dyes",
    "cdp recipes",
    "cdp recipes <filter:word>",
    "cdp process <kind:word> <item:id>",
    "cdp color <dye:word> <item:id>",
    "create_dragons_plus info",
];

/// Mod-wide state shared between hooks and Parts.
#[derive(Default)]
pub struct State {
    config: rules::CdpConfig,
    /// Cached cauldron block/fluid keys and dye fluid -> concrete map resolved in `register`.
    keys: Mutex<ResolvedKeys>,
}

#[derive(Default)]
struct ResolvedKeys {
    dragon_breath_cauldron: Option<BlockKey>,
    dragon_breath_fluid: Option<FluidKey>,
    water_fluid: Option<FluidKey>,
    has_create: bool,
    has_aeronautics: bool,
    /// Maps still & flowing dye `FluidKey` to matching concrete block id (`minecraft:<color>_concrete`).
    dye_concrete_by_fluid: HashMap<FluidKey, &'static str>,
}

#[derive(Default)]
pub struct CreateDragonsPlus {
    s: Arc<State>,
}

// ---------------------------------------------------------------------------
// Block Parts
// ---------------------------------------------------------------------------

/// Interactions on `minecraft:cauldron` for Dragon's Breath bottles & buckets.
struct EmptyCauldronDragonBreathPart;

#[mod_api::horizon_part]
impl BlockPart for EmptyCauldronDragonBreathPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let stack = event.click.stack?;
        let held_id = game::item_id(host, stack);
        let level = host.level(event.click.dimension.key().id())?;
        let pos = event.click.pos;
        match held_id.as_str() {
            "minecraft:dragon_breath" => {
                let Some(rules::CauldronOutcome::SetLevel(lvl)) = rules::cauldron_fill_bottle(0)
                else {
                    return None;
                };
                let state_str = format!("{}[level={lvl}]", rules::BLOCK_DRAGON_BREATH_CAULDRON);
                if game::set_block(host, level, pos, &state_str)
                    && let Some(bottle) = game::stack(host, "minecraft:glass_bottle", 1)
                {
                    let _ = game::exchange_one(
                        host,
                        event.click.player,
                        event.click.hand,
                        stack,
                        bottle,
                    );
                    return Some(InteractionResult::Success);
                }
                None
            }
            rules::ITEM_DRAGON_BREATH_BUCKET => {
                let Some(rules::CauldronOutcome::SetLevel(lvl)) = rules::cauldron_fill_bucket(0)
                else {
                    return None;
                };
                let state_str = format!("{}[level={lvl}]", rules::BLOCK_DRAGON_BREATH_CAULDRON);
                if game::set_block(host, level, pos, &state_str)
                    && let Some(empty_bucket) = game::stack(host, "minecraft:bucket", 1)
                {
                    let _ = game::exchange_one(
                        host,
                        event.click.player,
                        event.click.hand,
                        stack,
                        empty_bucket,
                    );
                    return Some(InteractionResult::Success);
                }
                None
            }
            _ => None,
        }
    }
}

/// Interactions on `create_dragons_plus:dragon_breath_cauldron` (levels 1..=4, 250 mB/level).
struct DragonBreathCauldronPart;

#[mod_api::horizon_part]
impl BlockPart for DragonBreathCauldronPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let stack = event.click.stack?;
        let held_id = game::item_id(host, stack);
        let level = host.level(event.click.dimension.key().id())?;
        let pos = event.click.pos;
        let current_level: u8 = level
            .block_property(host, pos, "level")
            .and_then(|v| v.parse::<u8>().ok())
            .unwrap_or(rules::CAULDRON_MIN_LEVEL);

        match held_id.as_str() {
            "minecraft:dragon_breath" => {
                let rules::CauldronOutcome::SetLevel(next) =
                    rules::cauldron_fill_bottle(current_level)?
                else {
                    return None;
                };
                let state_str = format!("{}[level={next}]", rules::BLOCK_DRAGON_BREATH_CAULDRON);
                if game::set_block(host, level, pos, &state_str)
                    && let Some(bottle) = game::stack(host, "minecraft:glass_bottle", 1)
                {
                    let _ = game::exchange_one(
                        host,
                        event.click.player,
                        event.click.hand,
                        stack,
                        bottle,
                    );
                    return Some(InteractionResult::Success);
                }
                None
            }
            "minecraft:glass_bottle" => {
                let outcome = rules::cauldron_drain_bottle(current_level)?;
                let state_str = match outcome {
                    rules::CauldronOutcome::Empty => "minecraft:cauldron".to_owned(),
                    rules::CauldronOutcome::SetLevel(next) => {
                        format!("{}[level={next}]", rules::BLOCK_DRAGON_BREATH_CAULDRON)
                    }
                };
                if game::set_block(host, level, pos, &state_str)
                    && let Some(filled) = game::stack(host, "minecraft:dragon_breath", 1)
                {
                    let _ = game::exchange_one(
                        host,
                        event.click.player,
                        event.click.hand,
                        stack,
                        filled,
                    );
                    return Some(InteractionResult::Success);
                }
                None
            }
            "minecraft:bucket" => {
                let rules::CauldronOutcome::Empty = rules::cauldron_drain_bucket(current_level)?
                else {
                    return None;
                };
                if game::set_block(host, level, pos, "minecraft:cauldron")
                    && let Some(filled) = game::stack(host, rules::ITEM_DRAGON_BREATH_BUCKET, 1)
                {
                    let _ = game::exchange_one(
                        host,
                        event.click.player,
                        event.click.hand,
                        stack,
                        filled,
                    );
                    return Some(InteractionResult::Success);
                }
                None
            }
            _ => None,
        }
    }

    fn has_analog_output(&self, _level: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        event.output = true;
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut AnalogOutputEvent) {
        let lvl = level
            .state_property(event.state, "level")
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or(i32::from(rules::CAULDRON_MIN_LEVEL));
        event.output = lvl.clamp(
            i32::from(rules::CAULDRON_MIN_LEVEL),
            i32::from(rules::CAULDRON_MAX_LEVEL),
        );
    }
}

/// Sneak-aware fluid container interaction and placement orientation on `create_dragons_plus:fluid_hatch`.
struct FluidHatchPart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for FluidHatchPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let face_name = match event.context.face {
            Direction::North => "north",
            Direction::South => "south",
            Direction::West => "west",
            Direction::East => "east",
            Direction::Up => "up",
            Direction::Down => "down",
        };
        let Some(facing) = rules::hatch_placement_facing(face_name) else {
            return Some(None);
        };
        let facing_val = match facing {
            rules::HorizontalFacing::North => "north",
            rules::HorizontalFacing::South => "south",
            rules::HorizontalFacing::West => "west",
            rules::HorizontalFacing::East => "east",
        };
        let mut next = level.state_with_property(event.state, "facing", facing_val)?;
        let waterlogged = self
            .0
            .keys
            .lock()
            .ok()
            .and_then(|k| k.water_fluid)
            .is_some_and(|wk| wk == event.fluid.fluid && event.fluid.source);
        if let Some(updated) =
            level.state_with_property(next, "waterlogged", if waterlogged { "true" } else { "false" })
        {
            next = updated;
        }
        Some(Some(next))
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let level = host.level(event.click.dimension.key().id())?;
        let pos = event.click.pos;
        let facing_str = level
            .block_property(host, pos, "facing")
            .unwrap_or_else(|| "north".to_owned());
        let facing = rules::HorizontalFacing::parse(&facing_str)?;
        let target_pos = rules::hatch_target_pos(pos, facing);
        let target_side = game::parse_direction(facing.opposite_name());
        let player = host.player(event.click.player)?;
        let sneaking = game::is_sneaking(host, event.click.player);
        if game::interact_hatch_with_tank(
            host,
            player,
            event.click.hand,
            level,
            target_pos,
            target_side,
            sneaking,
        ) {
            Some(InteractionResult::Success)
        } else {
            None
        }
    }
}

/// Direct fluid handler interaction, comparator output, and live break effects on Fragile Fluid Tanks (`1000 mB` single tank).
struct FragileFluidTankPart;

#[mod_api::horizon_part]
impl BlockPart for FragileFluidTankPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let level = host.level(event.click.dimension.key().id())?;
        let player = host.player(event.click.player)?;
        let side = game::face_to_direction(event.click.hit.face);
        if fluid_util::interact_with_fluid_handler(
            host,
            player,
            event.click.hand,
            level,
            event.click.pos,
            side,
        ) {
            Some(InteractionResult::Success)
        } else {
            None
        }
    }

    fn has_analog_output(&self, _level: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        event.output = true;
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut AnalogOutputEvent) {
        let amount_mb = level
            .block_entity_data_at([event.pos.x, event.pos.y, event.pos.z])
            .and_then(|nbt| {
                let tag = nbt
                    .iter()
                    .find(|(k, _)| {
                        matches!(k.to_string().ok().as_deref(), Some("FluidAmount" | "Amount"))
                    })
                    .map(|(_, v)| v)?;
                match tag {
                    Tag::Int(n) => Some((*n).max(0) as u32),
                    _ => None,
                }
            })
            .unwrap_or(0);
        event.output = rules::comparator_signal_for_tank(amount_mb, rules::FRAGILE_TANK_CAPACITY_MB);
    }

    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        let level = host.level("minecraft:overworld")?;
        let held = level
            .capability(host, &FLUIDS, event.pos, None)
            .and_then(|tank| {
                let amount = tank.amount(host, 0);
                if amount == 0 {
                    return None;
                }
                let res = tank.resource(host, 0)?;
                let fluid_id = match *res.fluid() {
                    FluidIdentity::Resolved(k) => k.id(host),
                    FluidIdentity::Unresolved(u) => u.id(host),
                    _ => return None,
                };
                Some((fluid_id, amount))
            });
        let Some((fluid_id, amount_mb)) = held else {
            return None;
        };
        let effect = rules::classify_fragile_break_effect(&fluid_id, amount_mb);
        if matches!(effect, rules::FragileBreakEffect::None) {
            return None;
        }
        if !level.remove_block(host, event.pos, false) {
            return Some(false);
        }
        match effect {
            rules::FragileBreakEffect::PlaceWater => {
                let _ = game::set_block(host, level, event.pos, "minecraft:water");
            }
            rules::FragileBreakEffect::PlaceLava => {
                let _ = game::set_block(host, level, event.pos, "minecraft:lava");
            }
            rules::FragileBreakEffect::DragonBreathBurst { .. } => {
                let _ = game::set_block(host, level, event.pos, rules::FLUID_DRAGON_BREATH);
            }
            rules::FragileBreakEffect::Explosion { power } => {
                let center = [
                    f64::from(event.pos[0]) + 0.5,
                    f64::from(event.pos[1]) + 0.5,
                    f64::from(event.pos[2]) + 0.5,
                ];
                let _ = level.explode(
                    host,
                    None,
                    center,
                    power,
                    rules::FRAGILE_TANK_EXPLOSION_CAUSES_FIRE,
                    ExplosionInteraction::Tnt,
                    ExplosionSettings::default(),
                );
            }
            rules::FragileBreakEffect::None => {}
        }
        Some(true)
    }
}

// ---------------------------------------------------------------------------
// Content Declarations & Hook Implementations
// ---------------------------------------------------------------------------

fn build_fluid_hatch_block() -> Block {
    let mut b = Block::new(rules::BLOCK_FLUID_HATCH, "minecraft:stone");
    b.properties = BlockProperties {
        hardness: Some(2.0),
        explosion_resistance: Some(6.0),
        occludes: Some(false),
        sounds: Some("minecraft:copper_block".into()),
        ..BlockProperties::default()
    };
    b.state_properties.insert(
        "facing".into(),
        BlockStateProperty::Enum {
            values: vec!["north".into(), "south".into(), "west".into(), "east".into()],
        },
    );
    b.state_properties
        .insert("waterlogged".into(), BlockStateProperty::Boolean);
    b.default_state.insert("facing".into(), "north".into());
    b.default_state.insert("waterlogged".into(), "false".into());
    b
}

fn build_dragon_breath_cauldron_block() -> Block {
    let mut b = Block::new(rules::BLOCK_DRAGON_BREATH_CAULDRON, "minecraft:cauldron");
    b.properties = BlockProperties {
        hardness: Some(2.0),
        explosion_resistance: Some(2.0),
        occludes: Some(false),
        requires_tool: Some(true),
        sounds: Some("minecraft:cauldron".into()),
        ..BlockProperties::default()
    };
    b.state_properties.insert(
        "level".into(),
        BlockStateProperty::Enum {
            values: vec!["1".into(), "2".into(), "3".into(), "4".into()],
        },
    );
    b.default_state.insert("level".into(), "1".into());
    b.item = false;
    b.pick_item = Some("minecraft:cauldron".into());
    b
}

fn build_fragile_tank_block(id: &str) -> Block {
    let mut b = Block::new(id, "minecraft:glass");
    b.properties = BlockProperties {
        hardness: Some(0.3),
        explosion_resistance: Some(0.3),
        occludes: Some(false),
        sounds: Some("minecraft:glass".into()),
        ..BlockProperties::default()
    };
    b
}

fn build_fragile_tank_cap() -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![rules::FRAGILE_TANK_CAPACITY_MB as i32];
    tanks.faces = [vec![0], vec![0], vec![0], vec![0], vec![0], vec![0]];
    tanks.inputs = vec![0];
    tanks.outputs = vec![0];
    tanks
}

fn make_world_fluid_settings() -> WorldFluid {
    let mut f = WorldFluid::default();
    f.tick_delay = 5;
    f.drop_off = 1;
    f.slope_find_distance = 4;
    f.source_conversion = false;
    f.bucket = true;
    f
}

fn declare_blocks() -> Vec<Block> {
    vec![
        build_fluid_hatch_block(),
        build_dragon_breath_cauldron_block(),
        build_fragile_tank_block(rules::BLOCK_FRAGILE_FLUID_TANK),
        build_fragile_tank_block(rules::BLOCK_LEVITITE_FRAGILE_FLUID_TANK),
    ]
}

fn declare_items() -> Vec<Item> {
    let smithing = Item::new(
        rules::ITEM_BLAZE_UPGRADE_SMITHING_TEMPLATE,
        "minecraft:netherite_upgrade_smithing_template",
    );
    let mut blaze_pkg = Item::new(rules::ITEM_RARE_BLAZE_PACKAGE, "minecraft:paper");
    blaze_pkg.max_stack_size = Some(1);
    blaze_pkg.rarity = Some(Rarity::Rare);

    let mut gate_pkg = Item::new(rules::ITEM_RARE_MARBLE_GATE_PACKAGE, "minecraft:paper");
    gate_pkg.max_stack_size = Some(1);
    gate_pkg.rarity = Some(Rarity::Rare);

    vec![smithing, blaze_pkg, gate_pkg]
}

fn build_fluid_models() -> Vec<FluidModel> {
    let mut models = Vec::with_capacity(1 + rules::VANILLA_DYES.len());
    let mut db_model = FluidModel::default();
    db_model.fluid = rules::FLUID_DRAGON_BREATH.into();
    db_model.still = Some("create_dragons_plus:fluid/dragon_breath_still".into());
    db_model.flowing = Some("create_dragons_plus:fluid/dragon_breath_flow".into());
    models.push(db_model);

    for dye in rules::VANILLA_DYES {
        let mut m = FluidModel::default();
        m.fluid = dye.fluid_id.into();
        m.still = Some("create_dragons_plus:fluid/dye_still".into());
        m.flowing = Some("create_dragons_plus:fluid/dye_flow".into());
        models.push(m);
    }
    models
}

/// Extract a string from either `CommandArgumentValue::String` or `CommandArgumentValue::Id`.
fn arg_as_string(val: Option<&CommandArgumentValue>) -> Option<String> {
    match val {
        Some(CommandArgumentValue::String(s)) => Some(s.clone()),
        Some(CommandArgumentValue::Id(id)) => Some(id.to_string()),
        _ => None,
    }
}

/// Append inline gated cross-mod recipes & advancements according to loaded companion mods.
fn push_optional_data_files(
    files: &mut Vec<(String, Vec<u8>)>,
    has_create: bool,
    has_aeronautics: bool,
) {
    if has_create {
        for (path, json) in optional_data::CREATE_DATA_FILES {
            files.push(((*path).to_owned(), (*json).as_bytes().to_vec()));
        }
    }
    if has_aeronautics {
        for (path, json) in optional_data::AERONAUTICS_DATA_FILES {
            files.push(((*path).to_owned(), (*json).as_bytes().to_vec()));
        }
    }
}

/// Convert a Horizon-parsed `CommandInvocation` back into a pure `rules::CdpCommand`.
fn invocation_to_cdp_command(inv: &CommandInvocation) -> Option<rules::CdpCommand> {
    let lits: Vec<&str> = inv.literals.iter().map(String::as_str).collect();
    let root = *lits.first()?;
    if root != "cdp" && root != rules::MOD_ID {
        return None;
    }
    let cmd = match lits.get(1).copied() {
        None | Some("info") => rules::CdpCommand::Info,
        Some("config") => rules::CdpCommand::Config,
        Some("dyes") => rules::CdpCommand::Dyes,
        Some("recipes") => {
            let filter = arg_as_string(inv.argument("filter"));
            rules::CdpCommand::Recipes { filter }
        }
        Some("process") => {
            let (Some(kind), Some(item)) = (
                arg_as_string(inv.argument("kind")),
                arg_as_string(inv.argument("item")),
            ) else {
                return Some(rules::CdpCommand::Help);
            };
            rules::CdpCommand::Process {
                kind: kind.to_ascii_lowercase(),
                item: rules::normalize_item_id(&item),
            }
        }
        Some("color") => {
            let (Some(dye), Some(item)) = (
                arg_as_string(inv.argument("dye")),
                arg_as_string(inv.argument("item")),
            ) else {
                return Some(rules::CdpCommand::Help);
            };
            rules::CdpCommand::Color {
                dye: dye.to_ascii_lowercase(),
                item: rules::normalize_item_id(&item),
            }
        }
        Some(_) => rules::CdpCommand::Help,
    };
    Some(cmd)
}

#[mod_api::horizon_mod]
impl Hooks for CreateDragonsPlus {
    fn blocks(&self, _context: &RegistrationContext, event: &mut BlocksEvent<'_>) {
        event.blocks.extend(declare_blocks());
    }

    fn items(&self, _context: &RegistrationContext, event: &mut ItemsEvent<'_>) {
        event.items.extend(declare_items());
    }

    fn register(&self, r: &mut dyn Registrar, ctx: &RegistrationContext) {
        // Custom fan processing recipe types & raw serializers (zero warnings on load).
        for kind in [rules::RECIPE_TYPE_FREEZING, rules::RECIPE_TYPE_ENDING] {
            r.register_recipe_type(kind);
            r.register_raw_recipe_serializer(kind, kind);
        }

        // World fluids: Dragon's Breath + 16 vanilla dyes (auto-creates flowing_* & *_bucket).
        let db_fluid = r.declare_world_fluid("dragon_breath", make_world_fluid_settings());
        let mut dye_map = HashMap::new();
        for dye in rules::VANILLA_DYES {
            let still_key = r.declare_world_fluid(dye.fluid_path, make_world_fluid_settings());
            dye_map.insert(still_key, dye.concrete_block_id);
            let flowing_key = r.fluid_key(dye.flowing_fluid_id);
            dye_map.insert(flowing_key, dye.concrete_block_id);
        }

        // Cauldron & dye keys cached for register_cauldron_fluid_content, placement, and fluid_place_block.
        let db_cauldron = r.block_key(rules::BLOCK_DRAGON_BREATH_CAULDRON);
        let water_fluid = r.fluid_key("minecraft:water");
        let mods = ctx.mods();
        let has_create = mods.get("create").is_some();
        let has_aeronautics = mods.get("aeronautics").is_some();
        if let Ok(mut keys) = self.s.keys.lock() {
            keys.dragon_breath_cauldron = Some(db_cauldron);
            keys.dragon_breath_fluid = Some(db_fluid);
            keys.water_fluid = Some(water_fluid);
            keys.has_create = has_create;
            keys.has_aeronautics = has_aeronautics;
            keys.dye_concrete_by_fluid = dye_map;
        }

        // Block entity type & 1000 mB fluid tank capability for Fragile Fluid Tanks.
        let _tank_be = r
            .block_entity_type("fragile_fluid_tank")
            .blocks(&[
                rules::BLOCK_FRAGILE_FLUID_TANK,
                rules::BLOCK_LEVITITE_FRAGILE_FLUID_TANK,
            ])
            .build();
        let tank_key = r.block_key(rules::BLOCK_FRAGILE_FLUID_TANK);
        let levitite_key = r.block_key(rules::BLOCK_LEVITITE_FRAGILE_FLUID_TANK);
        r.block_fluids(&tank_key, build_fragile_tank_cap());
        r.block_fluids(&levitite_key, build_fragile_tank_cap());

        // Block interaction Parts.
        let empty_cauldron = r.block_key("minecraft:cauldron");
        r.block_part(empty_cauldron, EmptyCauldronDragonBreathPart);
        r.block_part(db_cauldron, DragonBreathCauldronPart);

        let fluid_hatch = r.block_key(rules::BLOCK_FLUID_HATCH);
        r.block_part(fluid_hatch, FluidHatchPart(Arc::clone(&self.s)));

        r.block_part(tank_key, FragileFluidTankPart);
        r.block_part(levitite_key, FragileFluidTankPart);
    }

    fn register_cauldron_fluid_content(
        &self,
        _context: &RegistrationContext,
        event: &mut RegisterCauldronFluidContentEvent<'_>,
    ) {
        if let Ok(keys) = self.s.keys.lock()
            && let (Some(block), Some(fluid)) =
                (keys.dragon_breath_cauldron, keys.dragon_breath_fluid)
        {
            event
                .contents
                .register(block, fluid, rules::BUCKET_MB, Some("level"));
        }
    }

    fn register_fluid_models(
        &self,
        _context: &RegistrationContext,
        event: &mut RegisterFluidModelsEvent<'_>,
    ) {
        event.models.extend(build_fluid_models());
    }

    fn fluid_place_block(
        &self,
        level: &dyn LevelHost,
        event: &mut FluidPlaceBlockEvent<'_>,
    ) -> Flow {
        if !self.s.config.dye_fluids_lava_concrete {
            return Flow::Continue;
        }
        let target_name = level.state_block(event.state).unwrap_or("");
        if !matches!(
            target_name,
            "minecraft:stone" | "minecraft:cobblestone" | "minecraft:obsidian"
        ) {
            return Flow::Continue;
        }
        let neighbors = [
            [event.liquid_pos.x, event.liquid_pos.y, event.liquid_pos.z],
            [event.pos.x + 1, event.pos.y, event.pos.z],
            [event.pos.x - 1, event.pos.y, event.pos.z],
            [event.pos.x, event.pos.y, event.pos.z + 1],
            [event.pos.x, event.pos.y, event.pos.z - 1],
            [event.pos.x, event.pos.y + 1, event.pos.z],
        ];
        let concrete_id = {
            let Ok(keys) = self.s.keys.lock() else {
                return Flow::Continue;
            };
            let mut found = None;
            for p in neighbors {
                if let Some(fs) = level.fluid_state(p)
                    && let Some(cid) = keys.dye_concrete_by_fluid.get(&fs.fluid).copied()
                {
                    found = Some(cid);
                    break;
                }
            }
            found
        };
        if let Some(cid) = concrete_id
            && let Some(concrete_state) = level.block_state_id(cid)
        {
            *event.new_state = concrete_state;
        }
        Flow::Continue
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

    fn data_pack_files(&self, _host: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        let (has_create, has_aeronautics) = self
            .s
            .keys
            .lock()
            .map(|k| (k.has_create, k.has_aeronautics))
            .unwrap_or((false, false));
        push_optional_data_files(event.files, has_create, has_aeronautics);
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let Some(cmd) = invocation_to_cdp_command(event.command) else {
            return Flow::Continue;
        };
        let reply = rules::format_cdp_command(&cmd, &self.s.config);
        let _ = host.commands().feedback(Text::literal(reply));
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn declares_expected_blocks_and_items() {
        let blocks = declare_blocks();
        let items = declare_items();

        let block_ids: Vec<&str> = blocks.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(block_ids, rules::CORE_BLOCKS);
        let cauldron = blocks
            .iter()
            .find(|b| b.id == rules::BLOCK_DRAGON_BREATH_CAULDRON)
            .unwrap();
        assert!(!cauldron.item);
        assert_eq!(cauldron.pick_item.as_deref(), Some("minecraft:cauldron"));
        assert_eq!(
            cauldron.state_properties.get("level"),
            Some(&BlockStateProperty::Enum {
                values: vec!["1".into(), "2".into(), "3".into(), "4".into()],
            })
        );

        let hatch = blocks
            .iter()
            .find(|b| b.id == rules::BLOCK_FLUID_HATCH)
            .unwrap();
        assert!(hatch.state_properties.contains_key("facing"));
        assert!(hatch.state_properties.contains_key("waterlogged"));

        let item_ids: Vec<&str> = items.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(item_ids, rules::CORE_ITEMS);

        let tank_cap = build_fragile_tank_cap();
        assert_eq!(tank_cap.tanks, vec![1000]);
        assert_eq!(tank_cap.inputs, vec![0]);
        assert_eq!(tank_cap.outputs, vec![0]);

        let fluid_cfg = make_world_fluid_settings();
        assert!(fluid_cfg.check().is_ok());
    }

    #[test]
    fn registers_fluid_models_for_all_17_world_fluids() {
        let models = build_fluid_models();
        assert_eq!(models.len(), 17);
        assert_eq!(models[0].fluid, rules::FLUID_DRAGON_BREATH);
        assert!(
            models
                .iter()
                .any(|fm| fm.fluid == "create_dragons_plus:red_dye")
        );
    }

    #[test]
    fn registers_commands_on_fake_host_and_parses_rules() {
        let entries = vec![ModEntry::new(
            "create_dragons_plus",
            Box::new(CreateDragonsPlus::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut cmds = Vec::new();
            let m = CreateDragonsPlus::default();
            m.register_commands(
                &mut host,
                &mut RegisterCommandsEvent {
                    commands: &mut cmds,
                },
            );
            assert_eq!(cmds.len(), COMMANDS.len());

            let parsed = rules::parse_cdp_command("cdp process freezing minecraft:blaze_rod")
                .expect("should parse");
            let reply = rules::format_cdp_command(&parsed, &m.s.config);
            assert_eq!(reply, "freezing: minecraft:blaze_rod -> minecraft:breeze_rod");
            assert!(rules::is_valid_id(rules::MOD_ID));
        });
    }

    #[test]
    fn command_arg_accepts_both_id_and_string() {
        let ident = Identifier::parse_namespaced("minecraft:blaze_rod").unwrap();
        assert_eq!(
            arg_as_string(Some(&CommandArgumentValue::Id(ident))),
            Some("minecraft:blaze_rod".to_owned())
        );
        assert_eq!(
            arg_as_string(Some(&CommandArgumentValue::String(
                "minecraft:apple".to_owned()
            ))),
            Some("minecraft:apple".to_owned())
        );
        assert_eq!(arg_as_string(Some(&CommandArgumentValue::Integer(7))), None);
    }

    #[test]
    fn data_pack_files_gates_create_and_aeronautics() {
        let mut files = Vec::new();
        push_optional_data_files(&mut files, false, false);
        assert!(files.is_empty(), "standalone should emit 0 gated files");

        files.clear();
        push_optional_data_files(&mut files, true, false);
        assert_eq!(files.len(), optional_data::CREATE_DATA_FILES.len());
        assert!(files
            .iter()
            .any(|(k, _)| k == "recipe/create_dragons_plus:crafting/fluid_hatch"));
        assert!(files
            .iter()
            .any(|(k, _)| k == "recipe/create_dragons_plus:mixing/red_dye_from_item"));

        files.clear();
        push_optional_data_files(&mut files, false, true);
        assert_eq!(files.len(), optional_data::AERONAUTICS_DATA_FILES.len());
        assert!(files.iter().any(|(k, _)| {
            k == "recipe/create_dragons_plus:crafting/levitite_fragile_fluid_tank"
        }));

        // Also exercise Hooks::data_pack_files directly on FakeHost (phase-safe).
        let mut host = FakeHost::new();
        let m = CreateDragonsPlus::default();
        files.clear();
        m.data_pack_files(&mut host, &mut DataPackFilesEvent { files: &mut files });
        assert!(files.is_empty());
    }

    #[test]
    fn optional_data_entries_are_valid_json_keys() {
        assert_eq!(optional_data::CREATE_DATA_FILES.len(), 38);
        assert_eq!(optional_data::AERONAUTICS_DATA_FILES.len(), 2);
        for (key, body) in optional_data::CREATE_DATA_FILES
            .iter()
            .chain(optional_data::AERONAUTICS_DATA_FILES.iter())
        {
            assert!(
                key.starts_with("recipe/create_dragons_plus:")
                    || key.starts_with("advancement/create_dragons_plus:"),
                "unexpected key: {key}"
            );
            assert!(body.starts_with('{') && body.ends_with('}'), "bad json for {key}");
        }
    }

    #[test]
    fn hatch_and_tank_rules_wire_cleanly() {
        assert_eq!(rules::comparator_signal_for_tank(0, 1000), 0);
        assert_eq!(rules::comparator_signal_for_tank(500, 1000), 8);
        assert_eq!(rules::comparator_signal_for_tank(1000, 1000), 15);
        assert_eq!(rules::hatch_placement_facing("up"), None);
        assert_eq!(rules::hatch_placement_facing("down"), None);
        assert_eq!(
            rules::hatch_placement_facing("north"),
            Some(rules::HorizontalFacing::South)
        );
        let m = CreateDragonsPlus::default();
        assert_eq!(
            rules::classify_fragile_break_effect("c:crude_oil", 1000),
            rules::FragileBreakEffect::Explosion { power: 4.0 }
        );
        assert!(m.s.config.dye_fluids_lava_concrete);
    }
}
