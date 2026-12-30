//! Horizon port of Tree Tap (`treetap`) — clean-room Rust rewrite matching `treetap-1.21.1-0.4.6`.
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, unit-tested in `tests/logic`).
//! Horizon host glue lives here and in `game.rs`.

pub mod rules;
mod game;

use game::{lock, nbt_i32, nbt_str};
use mod_api::*;
use rules::{
    CollectorKind, Facing, TapRecipe, COLLECTOR_CAPACITY_MB, COLORED_DRIP_PARTICLE_ID,
    DEFAULT_DRIP_RGB, DEFAULT_TAP_MODIFIER, DRIP_MAX_DROP, DRIP_SPAWN_CHANCE, LOGS_TAG,
    MAX_LOG_SEARCH, MAX_TRUNK_DESCENT, RECIPE_TYPE, SAP_COLLECTOR_ID, SUPPORT_CHECK_DELAY_TICKS,
    TAPPABLE_TAG, TAP_ID, WATER_TINT_RGB,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

// NBT keys stored on Tap and SapCollector block entities.
const KEY_COUNTER: &str = "counter";
const KEY_SEARCHED: &str = "searched";
const KEY_RECIPE: &str = "recipe";
const KEY_COLOR: &str = "color";
const KEY_FLUID_COLOR: &str = "fluid_color";
const KEY_PROGRESS: &str = "progress";
const KEY_PROCESSING_TIME: &str = "processing_time";
const KEY_BREAK_TIMER: &str = "break_timer";

/// Cached client-side drip particle key (`treetap:colored_drip_particle`).
static DRIP_PARTICLE: OnceLock<ParticleKey> = OnceLock::new();

/// Shared mod state across hooks and Parts.
#[derive(Default)]
pub struct State {
    /// Cached `treetap:tap_extract` recipes keyed by recipe table pointer identity.
    recipes: Mutex<(Vec<usize>, Arc<[TapRecipe]>)>,
    /// Client-side cache of `(dimension, pos) -> drip RGB` updated on `block_entity_data_received`.
    client_colors: Mutex<HashMap<[i32; 3], u32>>,
}

impl State {
    /// Load active `treetap:tap_extract` recipes from the server recipe manager,
    /// falling back to the built-in default (`water_from_crying_obsidian`) if none are registered.
    fn recipes(&self, host: &dyn Host) -> Arc<[TapRecipe]> {
        let table = host.recipes_of_type(RECIPE_TYPE);
        let key: Vec<usize> = table.iter().map(|r| Arc::as_ptr(&r.json) as usize).collect();
        let mut cache = lock(&self.recipes);
        if cache.0 != key || cache.1.is_empty() {
            let mut parsed: Vec<TapRecipe> = table
                .iter()
                .filter_map(|r| rules::parse_recipe_json(&r.id, &r.json.to_string()))
                .collect();
            if parsed.is_empty() {
                parsed = rules::default_recipes();
            }
            *cache = (key, parsed.into());
        }
        cache.1.clone()
    }

    fn find_recipe_by_id(&self, host: &dyn Host, id: &str) -> Option<TapRecipe> {
        if id.is_empty() {
            return None;
        }
        self.recipes(host).iter().find(|r| r.id == id).cloned()
    }

    fn find_recipe_for_block(&self, host: &dyn Host, block: BlockKey) -> Option<TapRecipe> {
        if !game::block_in_tag(host, block, TAPPABLE_TAG) {
            return None;
        }
        let bid = game::block_name(host, block);
        let recipes = self.recipes(host);
        rules::find_recipe(&recipes, bid, |tag| game::block_in_tag(host, block, tag)).cloned()
    }
}

/// Primary mod entry struct.
#[derive(Default)]
pub struct Treetap {
    s: Arc<State>,
}

/// Part attached ONLY via `r.block_entity_part` for `treetap:tap`.
struct TapPart(Arc<State>);

/// Part attached ONLY via `r.block_entity_part` for all sap collector variants.
struct CollectorPart(Arc<State>);

/// Client-side provider for `treetap:colored_drip_particle`.
struct ColoredDripProvider;

impl ParticleProvider for ColoredDripProvider {
    fn tick(&self, particle: &mut ModParticle) {
        if rules::step_drip_particle(
            &mut particle.position,
            &mut particle.velocity,
            &mut particle.rgba,
            particle.state,
            particle.age,
        ) {
            particle.removed = true;
        }
    }
}

/// Drain-only `IFluidHandler` capability mirroring upstream `ProgressFluidTank`.
struct CollectorFluidTank {
    state: Arc<State>,
    level: LevelRef,
    pos: [i32; 3],
}

impl CollectorFluidTank {
    fn active_state(&self, host: &dyn ServerHost) -> Option<(BlockEntityRef, TapRecipe, i32)> {
        let be = host.block_entity(self.level, self.pos)?;
        let data = be.data(host).unwrap_or_default();
        let recipe_id = nbt_str(&data, KEY_RECIPE);
        let progress = nbt_i32(&data, KEY_PROGRESS);
        let recipe = self.state.find_recipe_by_id(host, &recipe_id)?;
        Some((be, recipe, progress))
    }
}

impl ResourceHandler<FluidResource> for CollectorFluidTank {
    fn size(&self, _host: &mut dyn ServerHost) -> usize {
        1
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<FluidResource> {
        if index != 0 {
            return None;
        }
        let (_, recipe, progress) = self.active_state(&*host)?;
        if recipe.fluid_level_mb(progress) <= 0 {
            return None;
        }
        let fluid_key = host.fluid_key(&recipe.display_fluid)?;
        Some(FluidResource::of(&FluidStack::new(fluid_key, 1)))
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        if index != 0 {
            return 0;
        }
        self.active_state(&*host)
            .map_or(0, |(_, recipe, progress)| recipe.fluid_level_mb(progress).max(0) as u32)
    }

    fn capacity(&self, host: &mut dyn ServerHost, index: usize, resource: &FluidResource) -> u32 {
        if index != 0 {
            return 0;
        }
        let Some((_, recipe, _)) = self.active_state(&*host) else {
            return 0;
        };
        let Some(fluid_key) = host.fluid_key(&recipe.display_fluid) else {
            return 0;
        };
        if resource.matches(&FluidStack::new(fluid_key, 1)) {
            COLLECTOR_CAPACITY_MB as u32
        } else {
            0
        }
    }

    fn is_valid(&self, _host: &mut dyn ServerHost, _index: usize, _resource: &FluidResource) -> bool {
        // Collectors are filled solely by the tap mounted above them.
        false
    }

    fn insert(
        &self,
        _host: &mut dyn ServerHost,
        _tx: &Transaction,
        _index: usize,
        _resource: &FluidResource,
        _amount: u32,
    ) -> u32 {
        0
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        _tx: &Transaction,
        index: usize,
        resource: &FluidResource,
        amount: u32,
    ) -> u32 {
        if index != 0 || amount == 0 {
            return 0;
        }
        let Some((col_be, recipe, progress)) = self.active_state(&*host) else {
            return 0;
        };
        let Some(fluid_key) = host.fluid_key(&recipe.display_fluid) else {
            return 0;
        };
        if !resource.matches(&FluidStack::new(fluid_key, 1)) {
            return 0;
        }
        let req = amount.min(i32::MAX as u32) as i32;
        let (drained, new_progress) = rules::try_drain_fluid(progress, recipe.processing_time, req);
        if drained <= 0 {
            return 0;
        }
        let mut patch = Compound::new();
        patch.insert(KEY_PROGRESS.into(), Tag::Int(new_progress));
        if col_be.merge_data(host, patch).is_ok_and(|changed| changed) {
            drained as u32
        } else {
            0
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Treetap {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        r.register_recipe_type(RECIPE_TYPE);
        r.register_raw_recipe_serializer(RECIPE_TYPE, RECIPE_TYPE);

        let _ = DRIP_PARTICLE.set(r.particle_key(COLORED_DRIP_PARTICLE_ID));

        let tap_be = r.block_entity_type("tap").blocks(&[TAP_ID]).build();
        let _ = r.block_entity_part(&tap_be, TapPart(self.s.clone()));

        let collector_be = r
            .block_entity_type("sap_collector")
            .blocks(&[
                SAP_COLLECTOR_ID,
                rules::WOODEN_SAP_COLLECTOR_ID,
                rules::CERAMIC_SAP_COLLECTOR_ID,
            ])
            .build();
        let _ = r.block_entity_part(&collector_be, CollectorPart(self.s.clone()));

        let cap_state = self.s.clone();
        r.block_entity_capability_offer(&FLUIDS, &collector_be, move |_, _, _, offer| {
            let state = cap_state.clone();
            offer.offer(move |_, at| {
                Box::new(CollectorFluidTank { state: state.clone(), level: at.level, pos: at.pos })
            });
        });
    }

    fn register_particle_providers(
        &self,
        _ctx: &RegistrationContext,
        event: &mut RegisterParticleProvidersEvent<'_>,
    ) {
        event
            .providers
            .register(COLORED_DRIP_PARTICLE_ID.into(), Arc::new(ColoredDripProvider));
    }

    fn build_creative_mode_tab_contents(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BuildCreativeModeTabContentsEvent<'_>,
    ) {
        if event.tab == "minecraft:tools_and_utilities"
            && let Some(stack) = game::make_stack(&*host, TAP_ID, 1)
        {
            event.items.push(stack);
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new("treetap"));
        event.commands.push(Command::new("treetap info"));
        event.commands.push(Command::new("treetap recipes"));
        event.commands.push(Command::new("treetap inspect <x:integer> <y:integer> <z:integer>"));
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        let lits = &event.command.literals;
        if lits.first().map(String::as_str) != Some("treetap") {
            return Flow::Continue;
        }
        let reply = match lits.get(1).map(String::as_str) {
            None | Some("info") => {
                let count = self.s.recipes(&*host).len();
                format!(
                    "Tree Tap (treetap) 0.1.0-alpha.1 — 4 blocks, 1 item, {count} active tap_extract recipe(s)"
                )
            }
            Some("recipes") => {
                let list = self.s.recipes(&*host);
                if list.is_empty() {
                    "No active treetap:tap_extract recipes loaded.".to_string()
                } else {
                    let mut out = format!("Tree Tap recipes ({}):", list.len());
                    for r in list.iter() {
                        out.push_str("\n- ");
                        out.push_str(&rules::format_recipe_line(r));
                    }
                    out
                }
            }
            Some("inspect") => {
                let coord = |name: &str| {
                    event.command.arguments.iter().find_map(|a| {
                        if a.name == name
                            && let CommandArgumentValue::Integer(v) = a.value
                        {
                            Some(v)
                        } else {
                            None
                        }
                    })
                };
                if let (Some(x), Some(y), Some(z)) = (coord("x"), coord("y"), coord("z")) {
                    inspect_block(&self.s, &*host, [x, y, z])
                } else {
                    "Usage: /treetap inspect <x> <y> <z>".to_string()
                }
            }
            Some(other) => format!("Unknown subcommand '{other}'. Try: /treetap info | recipes | inspect <x> <y> <z>"),
        };
        let _ = host.commands().feedback(Text::literal(reply));
        Flow::Cancel
    }

    fn block_animate_tick(&self, host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
        if game::block_name(&*host, event.state.block()) != TAP_ID {
            return;
        }
        if game::state_prop(&*host, event.state, "attached").as_deref() != Some("true") {
            return;
        }
        if event.random.next_float() < (1.0 - DRIP_SPAWN_CHANCE) {
            return;
        }
        let facing = game::state_prop(&*host, event.state, "facing")
            .and_then(|s| Facing::parse(&s))
            .unwrap_or(Facing::North);
        let offset = facing.drip_offset();
        let at = [
            f64::from(event.pos[0]) + offset[0],
            f64::from(event.pos[1]) + offset[1],
            f64::from(event.pos[2]) + offset[2],
        ];
        let Some(&particle_key) = DRIP_PARTICLE.get() else {
            return;
        };
        let rgb = lock(&self.s.client_colors)
            .get(&event.pos)
            .copied()
            .map(rules::rgb_from_u32)
            .unwrap_or(DEFAULT_DRIP_RGB);
        let opts = ParticleOptions::simple(particle_key);
        let _ = host.add_particle_data(&opts, [rgb[0], rgb[1], rgb[2], DRIP_MAX_DROP as f32], at, [0.0, 0.0, 0.0]);
    }

    fn tags_updated(&self, _host: HostSide<'_>, _event: &mut TagsUpdatedEvent) {
        // Clear recipe cache on datapack reload so new tap_extract recipes take effect.
        lock(&self.s.recipes).0.clear();
    }
}

fn inspect_block(state: &State, host: &dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(level) = host.level(host.dimension()) else {
        return "No active level.".to_string();
    };
    let Some(bs) = game::block_state_at(host, level, pos) else {
        return format!("No loaded block at {}, {}, {}.", pos[0], pos[1], pos[2]);
    };
    let bid = game::block_name(host, bs.block());
    let data = host
        .block_entity(level, pos)
        .and_then(|be| be.data(host))
        .unwrap_or_default();
    if bid == TAP_ID {
        let facing = game::state_prop(host, bs, "facing").unwrap_or_else(|| "north".to_string());
        let attached = game::state_prop(host, bs, "attached").unwrap_or_else(|| "false".to_string());
        let recipe = nbt_str(&data, KEY_RECIPE);
        format!(
            "{TAP_ID}[facing={facing},attached={attached}] recipe='{}' counter={}",
            if recipe.is_empty() { "none" } else { &recipe },
            nbt_i32(&data, KEY_COUNTER)
        )
    } else if CollectorKind::from_block_id(bid).is_some() {
        let recipe_id = nbt_str(&data, KEY_RECIPE);
        let progress = nbt_i32(&data, KEY_PROGRESS);
        let recipe = state.find_recipe_by_id(host, &recipe_id);
        rules::format_collector_status(bid, recipe.as_ref(), &recipe_id, progress)
    } else {
        format!("Block at {}, {}, {} is {bid} (not a Tree Tap block).", pos[0], pos[1], pos[2])
    }
}

fn is_tap_surviving(
    state: &State,
    host: &dyn Host,
    read_block: impl Fn([i32; 3]) -> Option<BlockKey>,
    pos: [i32; 3],
    facing: Facing,
) -> bool {
    let behind_pos = facing.opposite().offset(pos);
    let Some(behind_block) = read_block(behind_pos) else {
        return false;
    };
    if !game::block_in_tag(host, behind_block, TAPPABLE_TAG) {
        return false;
    }
    let Some(recipe) = state.find_recipe_for_block(host, behind_block) else {
        return true;
    };
    if recipe.required_block_count <= 1 {
        return true;
    }
    let logs = rules::find_connected_logs(behind_pos, MAX_LOG_SEARCH, |p| {
        read_block(p).is_some_and(|b| game::block_in_tag(host, b, LOGS_TAG))
    });
    rules::can_tap_survive(true, recipe.required_block_count, logs.len())
}

fn compute_tree_attached_taps(
    host: &dyn ServerHost,
    level: LevelRef,
    behind_pos: [i32; 3],
) -> usize {
    let base = rules::find_trunk_base(behind_pos, MAX_TRUNK_DESCENT, |p| {
        game::block_state_at(host, level, p)
            .is_some_and(|bs| game::block_in_tag(host, bs.block(), TAPPABLE_TAG))
    });
    let logs = rules::find_connected_logs(base, MAX_LOG_SEARCH, |p| {
        game::block_state_at(host, level, p)
            .is_some_and(|bs| game::block_in_tag(host, bs.block(), LOGS_TAG))
    });
    rules::count_attached_taps(&logs, |p| {
        let Some(bs) = game::block_state_at(host, level, p) else {
            return false;
        };
        game::block_name(host, bs.block()) == TAP_ID
            && game::state_prop(host, bs, "attached").as_deref() == Some("true")
    })
}

#[mod_api::horizon_part]
impl BlockPart for TapPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let face_str = match event.context.face {
            Direction::North => "north",
            Direction::South => "south",
            Direction::East => "east",
            Direction::West => "west",
            _ => "up",
        };
        let facing = Facing::for_tap_placement(face_str);
        let s = level
            .state_with_property(event.state, "facing", facing.as_str())
            .and_then(|st| level.state_with_property(st, "attached", "false"))
            .unwrap_or(event.state);
        Some(Some(s))
    }

    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        let face = level
            .state_property(event.state, "facing")
            .and_then(Facing::parse)
            .unwrap_or(Facing::North);
        let behind_pos = face.opposite().offset([event.pos.x, event.pos.y, event.pos.z]);
        let Some(behind) = level.block_state(behind_pos) else {
            return Some(false);
        };
        let tappable = level.block_in_tag(behind.block(), TAPPABLE_TAG).unwrap_or(false);
        if !tappable {
            return Some(false);
        }
        Some(true)
    }

    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let below = [pos[0], pos[1] - 1, pos[2]];
        let has_collector = level
            .block_state(below)
            .and_then(|bs| level.state_block(bs))
            .is_some_and(|name| CollectorKind::from_block_id(name).is_some());
        if !has_collector {
            let _ = level.set_block_property(pos, "attached", "false", 3);
        }
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let level = host.level(host.dimension())?;
        let pos = event.click.pos;
        let below = [pos[0], pos[1] - 1, pos[2]];
        let below_state = game::block_state_at(&*host, level, below)?;
        let below_id = game::block_name(&*host, below_state.block());
        if below_id != "minecraft:air" && below_id != "minecraft:cave_air" && below_id != "minecraft:void_air" {
            return None;
        }
        let stack = event.click.stack?;
        let item = stack.item();
        let item_id = game::item_name(&*host, item);
        let kind = CollectorKind::from_bucket(item_id, |tag| game::item_in_tag(&*host, item, tag))?;
        let facing = game::state_prop(&*host, event.state, "facing").unwrap_or_else(|| "north".to_string());
        let place_state = format!("{}[facing={facing}]", kind.block_id());
        if game::set_block(host, level, below, &place_state) {
            let _ = game::consume_one_held(host, event.click.player, event.click.hand);
            let _ = level.play_sound(
                host,
                "minecraft:block.copper.place",
                [f64::from(below[0]) + 0.5, f64::from(below[1]) + 0.5, f64::from(below[2]) + 0.5],
                SoundSource::Blocks,
                0.8,
                1.0,
            );
            return Some(InteractionResult::Success);
        }
        None
    }
}

fn initial_tap_nbt() -> Compound {
    let mut tag = Compound::new();
    tag.insert(KEY_COUNTER.into(), Tag::Int(0));
    tag.insert(KEY_SEARCHED.into(), Tag::Byte(0));
    tag.insert(KEY_RECIPE.into(), Tag::String("".into()));
    tag.insert(KEY_COLOR.into(), Tag::Int(WATER_TINT_RGB as i32));
    tag.insert(KEY_BREAK_TIMER.into(), Tag::Int(0));
    tag
}

fn initial_collector_nbt() -> Compound {
    let mut tag = Compound::new();
    tag.insert(KEY_PROGRESS.into(), Tag::Int(0));
    tag.insert(KEY_PROCESSING_TIME.into(), Tag::Int(0));
    tag.insert(KEY_RECIPE.into(), Tag::String("".into()));
    tag.insert(KEY_FLUID_COLOR.into(), Tag::Int(WATER_TINT_RGB as i32));
    tag.insert(KEY_BREAK_TIMER.into(), Tag::Int(0));
    tag
}

#[mod_api::horizon_part]
impl BlockEntityPart for TapPart {
    fn block_entity(&self, _level: LevelSide, _event: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(initial_tap_nbt())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(level) = host.level(host.dimension()) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let pos = event.pos;
        let Some(tap_state) = game::block_state_at(&*host, level, pos) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let facing = game::state_prop(&*host, tap_state, "facing")
            .and_then(|s| Facing::parse(&s))
            .unwrap_or(Facing::North);

        // 1. Support check with 4-tick countdown (matches upstream `scheduleTick(..., 4)`).
        let surviving = is_tap_surviving(
            &self.0,
            &*host,
            |p| game::block_state_at(&*host, level, p).map(|s| s.block()),
            pos,
            facing,
        );
        if !surviving {
            let timer = nbt_i32(&event.entity.nbt, KEY_BREAK_TIMER) + 1;
            if timer >= SUPPORT_CHECK_DELAY_TICKS {
                if let Some(drop) = game::make_stack(&*host, TAP_ID, 1) {
                    let _ = game::pop_item(host, pos, drop);
                }
                let _ = game::set_block(host, level, pos, "minecraft:air");
            } else {
                event.entity.nbt.insert(KEY_BREAK_TIMER.into(), Tag::Int(timer));
            }
            return;
        }
        if nbt_i32(&event.entity.nbt, KEY_BREAK_TIMER) != 0 {
            event.entity.nbt.insert(KEY_BREAK_TIMER.into(), Tag::Int(0));
        }

        // 2. Check collector directly below.
        let below = [pos[0], pos[1] - 1, pos[2]];
        let Some(below_state) = game::block_state_at(&*host, level, below) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let is_collector = CollectorKind::from_block_id(game::block_name(&*host, below_state.block())).is_some();
        if !is_collector {
            let searched = nbt_i32(&event.entity.nbt, KEY_SEARCHED) != 0;
            let recipe_str = nbt_str(&event.entity.nbt, KEY_RECIPE);
            let attached = game::state_prop(&*host, tap_state, "attached").as_deref() == Some("true");
            if searched || !recipe_str.is_empty() || attached {
                event.entity.nbt.insert(KEY_RECIPE.into(), Tag::String("".into()));
                event.entity.nbt.insert(KEY_SEARCHED.into(), Tag::Byte(0));
                event.entity.nbt.insert(KEY_COUNTER.into(), Tag::Int(0));
                if attached {
                    let _ = host.set_block_property(pos, "attached", "false");
                }
                return;
            }
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }

        let recipe_id = nbt_str(&event.entity.nbt, KEY_RECIPE);
        let searched = nbt_i32(&event.entity.nbt, KEY_SEARCHED) != 0;

        // 3. First recipe search when a collector is attached.
        if recipe_id.is_empty() && !searched {
            let behind_pos = facing.opposite().offset(pos);
            let found = game::block_state_at(&*host, level, behind_pos)
                .and_then(|bs| self.0.find_recipe_for_block(&*host, bs.block()));
            if let Some(recipe) = found {
                let drip = recipe.drip_color_u32();
                let fluid = recipe.fluid_tint_u32();
                event.entity.nbt.insert(KEY_RECIPE.into(), Tag::String(recipe.id.as_str().into()));
                event.entity.nbt.insert(KEY_COLOR.into(), Tag::Int(drip as i32));
                event.entity.nbt.insert(KEY_SEARCHED.into(), Tag::Byte(1));
                let _ = host.set_block_property(pos, "attached", "true");
                if let Some(col_be) = host.block_entity(level, below) {
                    let mut patch = Compound::new();
                    patch.insert(KEY_RECIPE.into(), Tag::String(recipe.id.as_str().into()));
                    patch.insert(KEY_FLUID_COLOR.into(), Tag::Int(fluid as i32));
                    patch.insert(KEY_PROCESSING_TIME.into(), Tag::Int(recipe.processing_time));
                    let _ = col_be.merge_data(host, patch);
                }
            } else {
                event.entity.nbt.insert(KEY_SEARCHED.into(), Tag::Byte(1));
                let _ = host.set_block_property(pos, "attached", "false");
            }
            return;
        }

        // 4. Advance processing progress every `recipe.tick_rate()` ticks.
        if let Some(recipe) = self.0.find_recipe_by_id(&*host, &recipe_id) {
            let tick_rate = recipe.tick_rate();
            let counter = nbt_i32(&event.entity.nbt, KEY_COUNTER) + 1;
            event.entity.nbt.insert(KEY_COUNTER.into(), Tag::Int(counter));
            if counter % tick_rate == 0 {
                if let Some(col_be) = host.block_entity(level, below) {
                    let col_data = col_be.data(&*host).unwrap_or_default();
                    let cur_progress = nbt_i32(&col_data, KEY_PROGRESS);
                    let behind_pos = facing.opposite().offset(pos);
                    let attached_taps = compute_tree_attached_taps(&*host, level, behind_pos);
                    let delta = rules::progress_delta(tick_rate, DEFAULT_TAP_MODIFIER, attached_taps);
                    let next_progress = rules::next_collector_progress(cur_progress, recipe.processing_time, delta);
                    if next_progress != cur_progress {
                        let mut patch = Compound::new();
                        patch.insert(KEY_PROGRESS.into(), Tag::Int(next_progress));
                        patch.insert(KEY_PROCESSING_TIME.into(), Tag::Int(recipe.processing_time));
                        patch.insert(KEY_FLUID_COLOR.into(), Tag::Int(recipe.fluid_tint_u32() as i32));
                        let _ = col_be.merge_data(host, patch);
                    }
                }
            }
            if game::state_prop(&*host, tap_state, "attached").as_deref() != Some("true") {
                let _ = host.set_block_property(pos, "attached", "true");
            }
            return;
        }

        *event.reply = BlockEntityTickReply::Unchanged;
    }

    fn block_entity_update_tag(&self, event: &mut BlockEntityUpdateTagEvent<'_>) -> Option<Compound> {
        let mut out = Compound::new();
        out.insert(KEY_RECIPE.into(), Tag::String(nbt_str(&event.entity.nbt, KEY_RECIPE).as_str().into()));
        out.insert(KEY_COLOR.into(), Tag::Int(nbt_i32(&event.entity.nbt, KEY_COLOR)));
        Some(out)
    }

    fn block_entity_data_received(
        &self,
        host: &dyn ClientHost,
        event: &mut BlockEntityDataReceivedEvent<'_>,
    ) {
        if let Some(pos) = event.entity.position(host) {
            let recipe = nbt_str(event.tag, KEY_RECIPE);
            let color = nbt_i32(event.tag, KEY_COLOR) as u32 & 0x00FF_FFFF;
            let mut map = lock(&self.0.client_colors);
            if recipe.is_empty() && color == 0 {
                map.remove(&pos);
            } else if color != 0 {
                map.insert(pos, color);
            }
        }
    }
}

fn try_harvest_collector(
    state: &State,
    host: &mut dyn ServerHost,
    block_state: BlockState,
    click: &BlockClick<'_>,
) -> Option<InteractionResult> {
    let level = host.level(host.dimension())?;
    let pos = click.pos;
    let kind = CollectorKind::from_block_id(game::block_name(&*host, block_state.block()))?;
    let col_be = host.block_entity(level, pos)?;
    let data = col_be.data(&*host).unwrap_or_default();
    let recipe_id = nbt_str(&data, KEY_RECIPE);
    let progress = nbt_i32(&data, KEY_PROGRESS);
    let recipe = state.find_recipe_by_id(&*host, &recipe_id)?;
    if progress < recipe.processing_time {
        return None;
    }
    let held_id = click.stack.map(|s| game::stack_id(&*host, s));
    if !rules::harvest_item_matches(recipe.harvest_item.as_deref(), held_id) {
        return None;
    }
    let result_id = recipe.result_for(kind)?;
    let result_stack = game::make_stack(&*host, result_id, recipe.result_count)?;
    let sound_pos = [f64::from(pos[0]) + 0.5, f64::from(pos[1]) + 0.5, f64::from(pos[2]) + 0.5];

    if recipe.collect_bucket {
        let _ = game::set_hand_item(host, click.player, click.hand, Some(result_stack));
        let _ = level.play_sound(host, "minecraft:item.bucket.fill", sound_pos, SoundSource::Blocks, 1.0, 1.0);
        let _ = game::set_block(host, level, pos, "minecraft:air");
    } else {
        if recipe.harvest_item.is_some() {
            let _ = game::consume_one_held(host, click.player, click.hand);
        }
        let _ = game::pop_item(host, pos, result_stack);
        let _ = level.play_sound(host, "minecraft:entity.item.pickup", sound_pos, SoundSource::Blocks, 0.7, 1.0);
        let mut patch = Compound::new();
        patch.insert(KEY_PROGRESS.into(), Tag::Int(0));
        let _ = col_be.merge_data(host, patch);
    }
    Some(InteractionResult::Success)
}

#[mod_api::horizon_part]
impl BlockPart for CollectorPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let face_str = match event.context.face {
            Direction::North => "north",
            Direction::South => "south",
            Direction::East => "east",
            Direction::West => "west",
            _ => "south",
        };
        let facing = Facing::parse(face_str).unwrap_or(Facing::North).opposite();
        let s = level
            .state_with_property(event.state, "facing", facing.as_str())
            .unwrap_or(event.state);
        Some(Some(s))
    }

    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        let above = [event.pos.x, event.pos.y + 1, event.pos.z];
        let Some(bs) = level.block_state(above) else {
            return Some(false);
        };
        let Some(name) = level.state_block(bs) else {
            return Some(false);
        };
        Some(rules::can_collector_survive(name))
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        try_harvest_collector(&self.0, host, event.state, event.click)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        try_harvest_collector(&self.0, host, event.state, event.click)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for CollectorPart {
    fn block_entity(&self, _level: LevelSide, _event: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(initial_collector_nbt())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(level) = host.level(host.dimension()) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let pos = event.pos;
        let above = [pos[0], pos[1] + 1, pos[2]];
        let above_id = game::block_state_at(&*host, level, above)
            .map(|bs| game::block_name(&*host, bs.block()))
            .unwrap_or("");
        if !rules::can_collector_survive(above_id) {
            let timer = nbt_i32(&event.entity.nbt, KEY_BREAK_TIMER) + 1;
            if timer >= SUPPORT_CHECK_DELAY_TICKS {
                if let Some(bs) = game::block_state_at(&*host, level, pos)
                    && let Some(kind) = CollectorKind::from_block_id(game::block_name(&*host, bs.block()))
                    && let Some(drop_id) = kind.drop_item()
                    && let Some(drop) = game::make_stack(&*host, drop_id, 1)
                {
                    let _ = game::pop_item(host, pos, drop);
                }
                let _ = game::set_block(host, level, pos, "minecraft:air");
            } else {
                event.entity.nbt.insert(KEY_BREAK_TIMER.into(), Tag::Int(timer));
            }
            return;
        }
        if nbt_i32(&event.entity.nbt, KEY_BREAK_TIMER) != 0 {
            event.entity.nbt.insert(KEY_BREAK_TIMER.into(), Tag::Int(0));
            return;
        }
        *event.reply = BlockEntityTickReply::Unchanged;
    }

    fn block_entity_update_tag(&self, event: &mut BlockEntityUpdateTagEvent<'_>) -> Option<Compound> {
        let mut out = Compound::new();
        out.insert(KEY_PROGRESS.into(), Tag::Int(nbt_i32(&event.entity.nbt, KEY_PROGRESS)));
        out.insert(
            KEY_PROCESSING_TIME.into(),
            Tag::Int(nbt_i32(&event.entity.nbt, KEY_PROCESSING_TIME)),
        );
        out.insert(KEY_RECIPE.into(), Tag::String(nbt_str(&event.entity.nbt, KEY_RECIPE).as_str().into()));
        out.insert(
            KEY_FLUID_COLOR.into(),
            Tag::Int(nbt_i32(&event.entity.nbt, KEY_FLUID_COLOR)),
        );
        Some(out)
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let progress = nbt_i32(&event.entity.nbt, KEY_PROGRESS);
        let total = nbt_i32(&event.entity.nbt, KEY_PROCESSING_TIME);
        if progress <= 0 || total <= 0 {
            return;
        }
        let frac = (progress as f32 / total as f32).clamp(0.0, 1.0);
        // Liquid surface rises inside the open-top bucket from y=5/16 to y=13.5/16.
        let y = 5.0 / 16.0 + frac * (8.5 / 16.0);
        let tint = nbt_i32(&event.entity.nbt, KEY_FLUID_COLOR) as u32 & 0x00FF_FFFF;
        let facing = game::state_prop(host, event.state, "facing")
            .and_then(|s| Facing::parse(&s))
            .unwrap_or(Facing::North);
        let (x0, z0, x1, z1) = facing.collector_basin_bounds();
        let corners = [[x0, y, z0], [x0, y, z1], [x1, y, z1], [x1, y, z0]];
        let _ = event.draw.quad("block/water_still", corners, [0.0, 0.0, 9.0, 9.0], tint);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};
    use rules::{COLLECTOR_BE_TYPE, MOD_ID, TAP_BE_TYPE};

    fn invoke(literals: &[&str], arguments: Vec<CommandArgument>) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_string()).collect(),
            arguments,
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        )
    }

    #[test]
    fn block_entities_initialize_expected_nbt_and_tick() {
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Treetap::default()))];
        testing::with_mods(entries.into(), || {
            let host = FakeHost::new();
            let state = Arc::new(State::default());
            let tap = TapPart(state.clone());
            let collector = CollectorPart(state);

            let mut tap_tick_ev = BlockEntityTicksEvent { block: TAP_ID, ticks: false };
            tap.block_entity_ticks(&host, &mut tap_tick_ev);
            assert!(tap_tick_ev.ticks);

            let mut col_tick_ev = BlockEntityTicksEvent { block: SAP_COLLECTOR_ID, ticks: false };
            collector.block_entity_ticks(&host, &mut col_tick_ev);
            assert!(col_tick_ev.ticks);

            let tap_nbt = initial_tap_nbt();
            assert_eq!(nbt_i32(&tap_nbt, KEY_COUNTER), 0);
            assert_eq!(nbt_i32(&tap_nbt, KEY_SEARCHED), 0);
            assert_eq!(nbt_str(&tap_nbt, KEY_RECIPE), "");
            assert_eq!(nbt_i32(&tap_nbt, KEY_COLOR), WATER_TINT_RGB as i32);

            let col_nbt = initial_collector_nbt();
            assert_eq!(nbt_i32(&col_nbt, KEY_PROGRESS), 0);
            assert_eq!(nbt_i32(&col_nbt, KEY_PROCESSING_TIME), 0);
            assert_eq!(nbt_i32(&col_nbt, KEY_FLUID_COLOR), WATER_TINT_RGB as i32);
        });
    }

    #[test]
    fn registers_block_entities_and_commands_on_fake_host() {
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Treetap::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let treetap = Treetap::default();

            let mut cmds = Vec::new();
            let mut cmd_ev = RegisterCommandsEvent { commands: &mut cmds };
            treetap.register_commands(&mut host, &mut cmd_ev);
            assert_eq!(cmds.len(), 4);

            // Command routing ignores foreign commands cleanly.
            let src = CommandSource::Console { permission: PermissionLevel::Owners };
            let foreign = invoke(&["other_mod", "ping"], Vec::new());
            let mut ev = RunModCommandEvent { source: &src, command: &foreign, cancelled: false };
            assert!(matches!(treetap.run_mod_command(&mut host, &mut ev), Flow::Continue));

            // tags_updated invalidates recipe cache cleanly.
            let mut tags_ev = TagsUpdatedEvent {
                cause: TagsUpdateCause::ServerDataLoad { reload: true },
            };
            treetap.tags_updated(HostSide::Server(&mut host), &mut tags_ev);
        });
    }

    #[test]
    fn inspect_command_and_default_recipes_work_on_fake_host() {
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Treetap::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let treetap = Treetap::default();
            let src = CommandSource::Console { permission: PermissionLevel::Owners };

            // `treetap inspect` without coords exercises usage branch + command feedback path.
            let i_cmd = invoke(&["treetap", "inspect"], Vec::new());
            let mut i_ev = RunModCommandEvent { source: &src, command: &i_cmd, cancelled: false };
            assert!(matches!(treetap.run_mod_command(&mut host, &mut i_ev), Flow::Cancel));

            let recipes = rules::default_recipes();
            assert_eq!(recipes.len(), 1);
            assert_eq!(recipes[0].id, "treetap:water_from_crying_obsidian");
            assert_eq!(recipes[0].processing_time, 1200);
            assert_eq!(recipes[0].result, "minecraft:water_bucket");
            assert!(recipes[0].collect_bucket);

            // `treetap bogus` exercises unknown-subcommand feedback + Flow::Cancel path.
            let bad_cmd = invoke(&["treetap", "bogus"], Vec::new());
            let mut bad_ev = RunModCommandEvent { source: &src, command: &bad_cmd, cancelled: false };
            assert!(matches!(treetap.run_mod_command(&mut host, &mut bad_ev), Flow::Cancel));

            // Confirm recipe type + raw serializer id are valid for Horizon registration.
            testing::with_recipe_types(&[RECIPE_TYPE], || {
                assert!(rules::is_valid_id(RECIPE_TYPE));
            });
        });
    }

    #[test]
    fn particle_provider_creative_tab_and_fluid_tank_contracts() {
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Treetap::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let treetap = Treetap::default();

            // Particle provider tints on age 1 and expires after falling past max_drop.
            let provider = ColoredDripProvider;
            let mut p = ModParticle {
                position: [0.5, 100.1875, 0.59],
                previous: [0.5, 100.1875, 0.59],
                velocity: [0.0, 0.0, 0.0],
                age: 1,
                lifetime: 20,
                size: 0.06,
                rgba: [1.0, 1.0, 1.0, 1.0],
                frame: 0,
                removed: false,
                state: [0.25, 0.5, 0.9, 0.75],
            };
            provider.tick(&mut p);
            assert_eq!(p.rgba, [0.25, 0.5, 0.9, 1.0]);
            assert!(!p.removed);

            // Creative tab hook ignores non-matching tabs without panicking.
            let mut items = Vec::new();
            let mut tab_ev = BuildCreativeModeTabContentsEvent {
                tab: "minecraft:building_blocks",
                has_permissions: false,
                items: &mut items,
            };
            treetap.build_creative_mode_tab_contents(&mut host, &mut tab_ev);
            assert!(items.is_empty());

            // Drain-only CollectorFluidTank contract.
            let level = host.level.level();
            let tank = CollectorFluidTank { state: treetap.s.clone(), level, pos: [0, 99, -1] };
            assert_eq!(tank.size(&mut host), 1);
            assert_eq!(tank.amount(&mut host, 0), 0);
            assert!(tank.resource(&mut host, 0).is_none());
        });
    }

    #[test]
    fn constants_match_declared_registry_ids() {
        assert_eq!(TAP_ID, "treetap:tap");
        assert_eq!(TAP_BE_TYPE, "treetap:tap");
        assert_eq!(COLLECTOR_BE_TYPE, "treetap:sap_collector");
        assert_eq!(SAP_COLLECTOR_ID, "treetap:sap_collector");
        assert!(rules::is_valid_id(TAP_ID));
        assert!(rules::is_valid_id(COLLECTOR_BE_TYPE));
    }
}
