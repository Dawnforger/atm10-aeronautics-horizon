//! Horizon port of Cobblegen Galore (`cobblegengalore`).
//!
//! Clean-room Rust implementation matching Cobblegen Galore 1.21.1-0.2.9 behavior:
//! - Pure domain rules live in [`rules`] (zero Horizon types, unit-tested in `tests/logic`).
//! - Horizon host glue lives in [`game`].
//! - All 7 generator tiers share one ticking block entity type (`cobblegengalore:blockgen`)
//!   with a 1-slot output container so hoppers/pipes can extract from any side.

pub mod rules;
mod game;

use mod_api::*;
use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

const COMMANDS: &[&str] = &[
    "cobblegen",
    "cobblegen info",
    "cobblegen recipes",
    "cobblegen tickrate",
    "cobblegen tickrate <ticks:integer>",
    "cobblegen inspect <x:integer> <y:integer> <z:integer>",
];

/// Shared mod state across hooks and Parts.
pub struct State {
    tick_rate: AtomicU64,
    /// Positions whose adjacent recipe should be re-resolved on their next tick.
    dirty: Mutex<HashSet<[i32; 3]>>,
    /// Cached merged recipe list keyed by datapack recipe table pointers.
    recipes: Mutex<(Vec<usize>, Arc<[rules::BlockGenRecipe]>)>,
    /// Per-instance registry ID cache (isolated across tests and safe on dynamic hosts).
    names: Mutex<game::RegistryCache>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            tick_rate: AtomicU64::new(rules::DEFAULT_TICK_RATE),
            dirty: Mutex::new(HashSet::new()),
            recipes: Mutex::new((Vec::new(), Arc::from(rules::builtin_recipes()))),
            names: Mutex::new(game::RegistryCache::default()),
        }
    }
}

impl State {
    fn mark_dirty(&self, pos: [i32; 3]) {
        game::lock(&self.dirty).insert(pos);
    }

    fn take_dirty(&self, pos: [i32; 3]) -> bool {
        game::lock(&self.dirty).remove(&pos)
    }

    fn current_tick_rate(&self) -> u64 {
        self.tick_rate.load(Ordering::Relaxed)
    }

    fn set_tick_rate(&self, rate: u64) {
        self.tick_rate.store(rate.min(rules::MAX_TICK_RATE), Ordering::Relaxed);
    }

    fn item_key(&self, host: &dyn Host, item_id: &str) -> Option<ItemKey> {
        game::lock(&self.names).item_key(host, item_id)
    }

    fn item_name(&self, host: &dyn Host, item: ItemKey) -> String {
        game::lock(&self.names).item_name(host, item)
    }

    fn block_name(&self, host: &dyn Host, block: BlockKey) -> String {
        game::lock(&self.names).block_name(host, block)
    }

    fn item_max_stack(&self, host: &dyn ServerHost, item_id: &str) -> u32 {
        self.item_key(host, item_id)
            .and_then(|key| host.max_stack_size(key))
            .unwrap_or(rules::MAX_BUFFER_STACK)
    }

    fn read_buffer(&self, host: &dyn Host, stack: &Option<ItemStack>) -> rules::BufferState {
        match stack {
            Some(s) if s.count() > 0 => rules::BufferState {
                item: Some(self.item_name(host, s.item())),
                count: s.count(),
            },
            _ => rules::BufferState::default(),
        }
    }

    fn recipes(&self, host: &dyn Host) -> Arc<[rules::BlockGenRecipe]> {
        let table = host.recipes_of_type(rules::RECIPE_TYPE_ID);
        let key: Vec<usize> = table.iter().map(|r| Arc::as_ptr(&r.json) as usize).collect();
        let mut cache = game::lock(&self.recipes);
        if cache.0 != key || cache.1.is_empty() {
            let mut custom = Vec::new();
            for r in table.iter() {
                let raw = r.json.to_string();
                if let Some(parsed) = rules::parse_blockgen_recipe_json(&r.id, &raw) {
                    custom.push(parsed);
                }
            }
            let merged = rules::merge_recipes(rules::builtin_recipes(), custom);
            *cache = (key, Arc::from(merged));
        }
        cache.1.clone()
    }

    fn refresh_recipe(
        &self,
        host: &mut dyn ServerHost,
        level: LevelRef,
        pos: [i32; 3],
    ) -> Option<(rules::BlockGenRecipe, rules::HorizontalAxis, bool)> {
        let north = game::state_id_at(host, &self.names, level, [pos[0], pos[1], pos[2] - 1], Direction::South);
        let south = game::state_id_at(host, &self.names, level, [pos[0], pos[1], pos[2] + 1], Direction::North);
        let east = game::state_id_at(host, &self.names, level, [pos[0] + 1, pos[1], pos[2]], Direction::West);
        let west = game::state_id_at(host, &self.names, level, [pos[0] - 1, pos[1], pos[2]], Direction::East);
        let down = game::state_id_at(host, &self.names, level, [pos[0], pos[1] - 1, pos[2]], Direction::Up);
        let recipes = self.recipes(&*host);
        let matched = rules::select_neighbor_recipe(&recipes, &north, &south, &east, &west, &down)?;
        // Skip cross-mod recipes whose result item isn't registered in this Horizon instance.
        if self.item_key(&*host, &matched.recipe.result_item).is_none() {
            return None;
        }
        Some((matched.recipe.clone(), matched.axis, matched.first_is_left))
    }

    fn tick_generator(
        &self,
        host: &mut dyn ServerHost,
        pos: [i32; 3],
        entity: &mut ModBlockEntityView<'_>,
        tier_modifier: u32,
    ) {
        if entity.items.is_empty() {
            entity.items.push(None);
        }

        let Some(level) = host.level(host.dimension()) else {
            return;
        };

        let tick_count = game::nbt_long(&entity.nbt, "ticks").unwrap_or(0).max(0) as u64 + 1;
        entity.nbt.insert("ticks".into(), Tag::Long(tick_count as i64));

        // Ensure cached recipe ID is synced if neighbors changed, entity just loaded, or idle recheck fires.
        let tick_rate = self.current_tick_rate();
        let active_recipe_id = game::nbt_string(&entity.nbt, "recipe");
        let dirty = self.take_dirty(pos) || tick_count == 1;
        let idle_recheck = active_recipe_id.is_none() && tick_count % rules::RECHECK_INTERVAL_TICKS == 0;

        let mut did_refresh = false;
        let mut matched_now = None;
        if dirty || idle_recheck {
            did_refresh = true;
            matched_now = self.refresh_recipe(host, level, pos);
            let new_id = matched_now.as_ref().map(|(r, _, _)| r.id.clone());
            if new_id != active_recipe_id {
                match new_id {
                    Some(id) => {
                        entity.nbt.insert("recipe".into(), Tag::String(id.as_str().into()));
                    }
                    None => {
                        entity.nbt.remove(&"recipe".into());
                    }
                }
            }
        }

        let has_recipe = if did_refresh {
            matched_now.is_some()
        } else {
            active_recipe_id.is_some()
        };
        let decision = rules::decide_tick(tick_count, tick_rate, has_recipe);

        // Produce items on cycle ticks when a recipe is active and the buffer has room.
        if decision.produce {
            let resolved = matched_now.or_else(|| {
                if did_refresh {
                    None
                } else {
                    self.refresh_recipe(host, level, pos)
                }
            });
            if let Some((recipe, axis, first_is_left)) = resolved {
                let mut buf = self.read_buffer(&*host, &entity.items[0]);
                let max_stack = self.item_max_stack(&*host, &recipe.result_item);

                if buf.has_room(max_stack) {
                    let mut produce_count = recipe.output_count(tier_modifier, max_stack);
                    if produce_count > 0 && (recipe.consume_left || recipe.consume_right) {
                        let (off_a, off_b) = axis.offsets();
                        let (left_off, right_off) = if first_is_left {
                            (off_a, off_b)
                        } else {
                            (off_b, off_a)
                        };
                        let left_pos = [pos[0] + left_off[0], pos[1] + left_off[1], pos[2] + left_off[2]];
                        let right_pos = [pos[0] + right_off[0], pos[1] + right_off[1], pos[2] + right_off[2]];
                        let left_face = game::opposite_direction(left_off);
                        let right_face = game::opposite_direction(right_off);

                        let left_avail = if recipe.consume_left {
                            game::available_to_consume(host, level, left_pos, left_face, produce_count)
                        } else {
                            produce_count
                        };
                        let right_avail = if recipe.consume_right {
                            game::available_to_consume(host, level, right_pos, right_face, produce_count)
                        } else {
                            produce_count
                        };
                        produce_count = rules::consume_available(
                            produce_count,
                            recipe.consume_left,
                            left_avail,
                            recipe.consume_right,
                            right_avail,
                        );
                        if produce_count > 0 {
                            if recipe.consume_left {
                                game::consume_at(host, level, left_pos, left_face, produce_count);
                            }
                            if recipe.consume_right {
                                game::consume_at(host, level, right_pos, right_face, produce_count);
                            }
                        }
                    }

                    if produce_count > 0 && buf.push(&recipe.result_item, produce_count, max_stack) {
                        entity.items[0] = buf
                            .item
                            .as_deref()
                            .and_then(|id| game::make_stack(&*host, &self.names, id, buf.count));
                    }
                }
                entity.nbt.insert("recipe".into(), Tag::String(recipe.id.as_str().into()));
            } else {
                entity.nbt.remove(&"recipe".into());
            }
        }

        // Push internal buffer upward into any container sitting directly on top.
        if decision.push_up {
            if let Some(stack) = entity.items[0].take() {
                entity.items[0] = game::push_up(host, level, pos, stack);
            }
        }

        // Keep readable mirror fields in NBT for `/cobblegen inspect` and diagnostics.
        let mirror = entity.items[0]
            .as_ref()
            .filter(|s| s.count() > 0)
            .map(|s| (self.item_name(&*host, s.item()), s.count()));
        match mirror {
            Some((id, count)) => {
                entity.nbt.insert("buffer_item".into(), Tag::String(id.as_str().into()));
                entity.nbt.insert("buffer_count".into(), Tag::Int(count as i32));
            }
            None => {
                entity.nbt.remove(&"buffer_item".into());
                entity.nbt.insert("buffer_count".into(), Tag::Int(0));
            }
        }
    }

    fn interact(
        &self,
        host: &mut dyn ServerHost,
        state: BlockState,
        click: &BlockClick<'_>,
        with_item: bool,
    ) -> Option<InteractionResult> {
        let level = host.level(click.dimension.key().id())?;
        let pos = click.pos;
        let player_uuid = click.player;
        let be = host.block_entity(level, pos)?;

        let player_ref = host.player(player_uuid)?;
        let living = host.living(player_ref.entity())?;
        let sneaking = player_ref.entity().is_crouching(&*host).unwrap_or(false);

        let slot0 = be.item_slot(&*host, 0).ok().flatten();
        let mut buf = self.read_buffer(&*host, &slot0);

        let hand_stack = living.hand_item(&*host, Hand::Main);
        let hand_id = hand_stack.as_ref().map(|s| self.item_name(&*host, s.item()));
        let hand_count = hand_stack.as_ref().map_or(0, ItemStack::count);
        let hand_max = buf
            .item
            .as_deref()
            .map_or(rules::MAX_BUFFER_STACK, |id| self.item_max_stack(&*host, id));

        // When sneaking with an item in hand, let vanilla block placement proceed (e.g. hopper/chest on top).
        if with_item && sneaking && hand_stack.is_some() {
            return None;
        }

        let outcome = buf.extract_for_hand(hand_id.as_deref(), hand_count, hand_max);
        match outcome {
            rules::ExtractOutcome::Moved {
                item,
                moved,
                new_hand_count,
            } => {
                let Some(new_hand) = game::make_stack(&*host, &self.names, &item, new_hand_count) else {
                    return Some(InteractionResult::SuccessServer);
                };
                let new_buf = buf
                    .item
                    .as_deref()
                    .and_then(|id| game::make_stack(&*host, &self.names, id, buf.count));
                let stored = host
                    .transaction(|host, tx| be.set_item_slot(host, tx, 0, new_buf))
                    .unwrap_or(false);
                if stored {
                    let _ = living.set_hand_item(host, Hand::Main, Some(new_hand));
                    let _ = be.set_changed(host);
                    let _ = moved;
                }
                Some(InteractionResult::SuccessServer)
            }
            rules::ExtractOutcome::Nothing => {
                if with_item {
                    // Pass through so buckets/blocks/tools can interact normally with or against the generator.
                    return None;
                }
                if sneaking && hand_stack.is_none() {
                    let tier_id = self.block_name(&*host, state.block());
                    let tier = rules::modifier_for_block(&tier_id);
                    let data = be.data(&*host).unwrap_or_default();
                    let recipe = game::nbt_string(&data, "recipe").unwrap_or_else(|| "none".into());
                    let buf_label = match (&buf.item, buf.count) {
                        (Some(id), c) if c > 0 => format!("{c}x {id}"),
                        _ => "empty".into(),
                    };
                    game::tell(
                        host,
                        player_uuid,
                        format!(
                            "[Cobblegen Galore] {tier_id} ({tier}x) | recipe: {recipe} | buffer: {buf_label}"
                        ),
                    );
                }
                Some(InteractionResult::SuccessServer)
            }
        }
    }
}

/// Output-only 1-slot container exposed to hoppers/pipes on all 6 faces.
fn generator_container() -> ModContainer {
    ModContainer {
        slots: 1,
        faces: std::array::from_fn(|_| vec![0]),
        inputs: Vec::new(),
        outputs: vec![0],
        menu: None,
        ..Default::default()
    }
}

/// Shared block + block-entity Part for all 7 generator tiers.
/// `BlockEntityPart: BlockPart`, so attaching once via `r.block_entity_part` covers both block and BE hooks.
pub struct BlockGenPart(pub Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for BlockGenPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        self.0.interact(host, event.state, event.click, true)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        self.0.interact(host, event.state, event.click, false)
    }

    fn neighbor_changed(&self, _level: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        self.0.mark_dirty([event.pos.x, event.pos.y, event.pos.z]);
    }

    fn set_placed_by(&self, _host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        self.0.mark_dirty(event.pos);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for BlockGenPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let tier_modifier = host
            .level(host.dimension())
            .and_then(|l| l.block_state(&*host, event.pos))
            .map_or(1, |st| rules::modifier_for_block(&self.0.block_name(&*host, st.block())));
        self.0.tick_generator(host, event.pos, &mut event.entity, tier_modifier);
    }
}

/// Item Part adding the gold modifier tooltip to every generator tier.
pub struct BlockGenItemPart {
    modifier: u32,
}

#[mod_api::horizon_part]
impl ItemPart for BlockGenItemPart {
    fn tooltip(&self, _host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let line = rules::format_rate_tooltip(self.modifier);
        let _ = event.lines.push((Text::literal(line), 0xFFFF_AA00));
    }
}

/// Root mod entry point registered with Horizon.
#[derive(Default)]
pub struct Cobblegengalore {
    s: Arc<State>,
}

#[mod_api::horizon_mod]
impl Hooks for Cobblegengalore {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        r.register_recipe_type(rules::RECIPE_TYPE_ID);
        r.register_raw_recipe_serializer(rules::RECIPE_TYPE_ID, rules::RECIPE_TYPE_ID);

        let block_ids: Vec<&str> = rules::TIERS.iter().map(|t| t.id).collect();
        let be_key = r
            .block_entity_type("blockgen")
            .blocks(&block_ids)
            .build();
        // BlockEntityPart is a subtrait of BlockPart, so this single attachment covers both block and BE hooks.
        let _ = r.block_entity_part(&be_key, BlockGenPart(self.s.clone()));

        for tier in rules::TIERS {
            let bkey = r.block_key(tier.id);
            r.block_container(&bkey, generator_container());
            let ikey = r.item_key(tier.id);
            r.item_part(ikey, BlockGenItemPart { modifier: tier.modifier });
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(*usage));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let Some(reply) = handle_command(&self.s, host, event.command) else {
            return Flow::Continue;
        };
        let _ = host.commands().feedback(Text::literal(reply));
        Flow::Cancel
    }
}

fn handle_command(
    s: &State,
    host: &mut dyn ServerHost,
    cmd: &CommandInvocation,
) -> Option<String> {
    let words: Vec<&str> = cmd.literals.iter().map(String::as_str).collect();
    let ticks_arg = cmd.argument("ticks").and_then(|v| match v {
        CommandArgumentValue::Integer(n) => Some(i64::from(*n)),
        _ => None,
    });
    let coord = |name| {
        cmd.argument(name).and_then(|v| match v {
            CommandArgumentValue::Integer(n) => Some(*n),
            _ => None,
        })
    };
    handle_command_parts(s, host, &words, ticks_arg, (coord("x"), coord("y"), coord("z")))
}

fn handle_command_parts(
    s: &State,
    host: &mut dyn ServerHost,
    words: &[&str],
    ticks_arg: Option<i64>,
    coords: (Option<i32>, Option<i32>, Option<i32>),
) -> Option<String> {
    if words.first() != Some(&"cobblegen") {
        return None;
    }
    match words {
        ["cobblegen"] | ["cobblegen", "info"] => {
            let recipes = s.recipes(&*host);
            let active = recipes
                .iter()
                .filter(|r| s.item_key(&*host, &r.result_item).is_some())
                .count();
            Some(format!(
                "Cobblegen Galore (Horizon clean-room port): {} tiers, {}/{} recipes active, tickRate={}",
                rules::TIERS.len(),
                active,
                recipes.len(),
                s.current_tick_rate()
            ))
        }
        ["cobblegen", "recipes"] => {
            let recipes = s.recipes(&*host);
            let names: Vec<String> = recipes
                .iter()
                .filter(|r| s.item_key(&*host, &r.result_item).is_some())
                .map(|r| {
                    let short = r.id.rsplit('/').next().unwrap_or(&r.id);
                    if r.consume_left || r.consume_right {
                        format!("{short}({}x,consume)", r.speed)
                    } else {
                        format!("{short}({}x)", r.speed)
                    }
                })
                .collect();
            Some(format!("Cobblegen recipes ({}): {}", names.len(), names.join(", ")))
        }
        ["cobblegen", "tickrate", ..] if ticks_arg.is_some() => match ticks_arg.and_then(rules::parse_tick_rate_arg) {
            Some(n) => {
                s.set_tick_rate(n);
                Some(format!("Cobblegen tickRate set to {n} ticks"))
            }
            None => Some(format!(
                "Invalid tickRate (expected 0..={})",
                rules::MAX_TICK_RATE
            )),
        },
        ["cobblegen", "tickrate"] => Some(format!(
            "Cobblegen tickRate = {} ticks",
            s.current_tick_rate()
        )),
        ["cobblegen", "inspect", ..] => {
            let (Some(x), Some(y), Some(z)) = coords else {
                return Some("Usage: /cobblegen inspect <x> <y> <z>".into());
            };
            let Some(level) = host.level(host.dimension()) else {
                return Some("No active level".into());
            };
            let pos = [x, y, z];
            let block = level
                .block_state(&*host, pos)
                .map(|st| s.block_name(&*host, st.block()))
                .filter(|id| !id.is_empty())
                .unwrap_or_else(|| "unknown".to_string());
            let Some(be) = host.block_entity(level, pos) else {
                return Some(format!("Block at ({x}, {y}, {z}) is {block} (no generator block entity)"));
            };
            let data = be.data(&*host).unwrap_or_default();
            let recipe = game::nbt_string(&data, "recipe").unwrap_or_else(|| "none".into());
            let slot0 = be.item_slot(&*host, 0).ok().flatten();
            let buf = s.read_buffer(&*host, &slot0);
            let buf_label = match (&buf.item, buf.count) {
                (Some(id), c) if c > 0 => format!("{c}x {id}"),
                _ => "empty".into(),
            };
            let tier = rules::modifier_for_block(&block);
            Some(format!(
                "Generator at ({x}, {y}, {z}): {block} ({tier}x) | recipe: {recipe} | buffer: {buf_label}"
            ))
        }
        _ => Some("Usage: /cobblegen <info|recipes|tickrate [ticks]|inspect <x> <y> <z>>".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn resolve_vanilla_items(host: &mut FakeHost) {
        host.registries
            .resolve_items([
                Identifier::parse("minecraft:cobblestone").unwrap(),
                Identifier::parse("minecraft:stone").unwrap(),
                Identifier::parse("minecraft:andesite").unwrap(),
                Identifier::parse("minecraft:obsidian").unwrap(),
                Identifier::parse("minecraft:granite").unwrap(),
                Identifier::parse("minecraft:diorite").unwrap(),
                Identifier::parse("minecraft:tuff").unwrap(),
                Identifier::parse("minecraft:calcite").unwrap(),
                Identifier::parse("minecraft:end_stone").unwrap(),
                Identifier::parse("minecraft:basalt").unwrap(),
                Identifier::parse("minecraft:cobbled_deepslate").unwrap(),
                Identifier::parse("minecraft:blackstone").unwrap(),
                Identifier::parse("minecraft:netherrack").unwrap(),
                Identifier::parse("minecraft:mud").unwrap(),
            ])
            .unwrap();
    }

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(
            "cobblegengalore",
            Box::new(Cobblegengalore::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            resolve_vanilla_items(&mut host);
            let s = State::default();
            assert_eq!(rules::TIERS.len(), 7);
            assert_eq!(rules::builtin_recipes().len(), 23);
            assert!(rules::is_valid_id(rules::BLOCK_ENTITY_ID));
            assert!(rules::is_valid_id(rules::RECIPE_TYPE_ID));
            assert_eq!(s.current_tick_rate(), 20);
        });
    }

    #[test]
    fn command_tickrate_and_fallback_work_on_fake_host() {
        let entries = vec![ModEntry::new(
            "cobblegengalore",
            Box::new(Cobblegengalore::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            resolve_vanilla_items(&mut host);
            let s = State::default();

            let cur = handle_command_parts(&s, &mut host, &["cobblegen", "tickrate"], None, (None, None, None))
                .expect("handled");
            assert!(cur.contains("20 ticks"), "unexpected output: {cur}");

            let set_out = handle_command_parts(&s, &mut host, &["cobblegen", "tickrate", "ticks"], Some(10), (None, None, None))
                .expect("handled");
            assert!(set_out.contains("10"), "unexpected output: {set_out}");
            assert_eq!(s.current_tick_rate(), 10);

            let neg_out = handle_command_parts(&s, &mut host, &["cobblegen", "tickrate", "ticks"], Some(-1), (None, None, None))
                .expect("handled");
            assert!(neg_out.contains("Invalid tickRate"), "unexpected negative output: {neg_out}");
            assert_eq!(s.current_tick_rate(), 10);

            let bad_out = handle_command_parts(&s, &mut host, &["cobblegen", "tickrate", "ticks"], Some(99_999), (None, None, None))
                .expect("handled");
            assert!(bad_out.contains("Invalid tickRate"), "unexpected output: {bad_out}");
            assert_eq!(s.current_tick_rate(), 10);

            let usage = handle_command_parts(&s, &mut host, &["cobblegen", "unknown"], None, (None, None, None))
                .expect("handled");
            assert!(usage.contains("Usage:"), "unexpected usage: {usage}");

            let other = handle_command_parts(&s, &mut host, &["other", "cmd"], None, (None, None, None));
            assert!(other.is_none());
        });
    }

    #[test]
    fn fluid_tanks_resolve_recipe_and_push_up_end_to_end() {
        use mod_api::prelude::{BlockStatesHost, ItemsHost};
        let mut host = FakeHost::new();
        resolve_vanilla_items(&mut host);
        host.registries
            .resolve_fluids(["minecraft:water", "minecraft:lava"])
            .unwrap();
        let water_key = host.fluid_key("minecraft:water").unwrap();
        let lava_key = host.fluid_key("minecraft:lava").unwrap();
        let cobble_id = Identifier::parse("minecraft:cobblestone").unwrap();
        let cobble_key = host.item_key(&cobble_id).unwrap();

        let mut north_tank = testing::FakeTank::new(4000);
        north_tank.held = Some(FluidStack::new(water_key, 2000));
        let mut south_tank = testing::FakeTank::new(4000);
        south_tank.held = Some(FluidStack::new(lava_key, 2000));
        host.level.block_entity([2, 105, -1]).tanks = vec![north_tank];
        host.level.block_entity([2, 105, 1]).tanks = vec![south_tank];
        host.level.block_entity([2, 106, 0]).with_items(1);

        let s = State::default();
        let level = host.level.level();
        // Verify both tanks expose 2 buckets (2000 mB) and draining 1 bucket leaves 1000 mB.
        assert_eq!(game::available_to_consume(&mut host, level, [2, 105, -1], Direction::South, 4), 2);
        assert_eq!(game::available_to_consume(&mut host, level, [2, 105, 1], Direction::North, 4), 2);
        assert_eq!(game::consume_at(&mut host, level, [2, 105, -1], Direction::South, 1), 1);
        assert_eq!(
            host.level.block_entity_at([2, 105, -1]).unwrap().tanks[0].held.as_ref().unwrap().amount,
            1000
        );

        let recipes = rules::builtin_recipes();
        let matched = rules::select_neighbor_recipe(
            &recipes,
            "minecraft:water",
            "minecraft:lava",
            "minecraft:air",
            "minecraft:air",
            "minecraft:air",
        )
        .expect("expected cobblestone recipe");
        assert_eq!(matched.axis, rules::HorizontalAxis::NorthSouth);
        assert_eq!(matched.recipe.result_item, "minecraft:cobblestone");
        let _ = &s;

        // Iron tier (4x) * cobblestone speed (2.0) = 8 items pushed upward into container.
        let count = matched.recipe.output_count(4, 64);
        assert_eq!(count, 8);
        let stack = ItemStack::new(cobble_key, count).unwrap();
        let leftover = game::push_up(&mut host, level, [2, 105, 0], stack);
        assert!(leftover.is_none());
        let chest = host.level.block_entity_at([2, 106, 0]).unwrap().items.as_ref().unwrap();
        assert_eq!(chest.count("minecraft:cobblestone"), 8);
    }

    #[test]
    fn empty_fluid_tank_reports_air_not_tank_block() {
        let mut host = FakeHost::new();
        resolve_vanilla_items(&mut host);
        let level = host.level.level();
        let s = State::default();
        host.level.set_block([4, 105, 0], "minecraft:stone");
        let empty_tank = testing::FakeTank::new(4000);
        host.level.block_entity([4, 105, 0]).tanks = vec![empty_tank];

        let state_id = game::state_id_at(&mut host, &s.names, level, [4, 105, 0], Direction::West);
        assert_eq!(state_id, "minecraft:air");
    }

    #[test]
    fn push_up_moves_generated_stack_into_container_above() {
        use mod_api::prelude::ItemsHost;
        let mut host = FakeHost::new();
        let level = host.level.level();
        let cobble_id = Identifier::parse("minecraft:cobblestone").unwrap();
        host.registries.resolve_items([cobble_id.clone()]).unwrap();
        let cobble_key = host.item_key(&cobble_id).unwrap();
        host.level.block_entity([0, 65, 0]).with_items(1);

        let stack = ItemStack::new(cobble_key, 12).unwrap();
        let leftover = game::push_up(&mut host, level, [0, 64, 0], stack);
        assert!(leftover.is_none(), "expected full insertion into container above");
        let chest = host.level.block_entity_at([0, 65, 0]).unwrap().items.as_ref().unwrap();
        assert_eq!(chest.count("minecraft:cobblestone"), 12);
    }

    #[test]
    fn fluid_tank_availability_and_drain_work() {
        use mod_api::prelude::BlockStatesHost;
        let mut host = FakeHost::new();
        let level = host.level.level();
        host.registries.resolve_fluids(["minecraft:water"]).unwrap();
        let water_key = host.fluid_key("minecraft:water").unwrap();
        let tank_stack = FluidStack::new(water_key, 3500);
        let mut tank = testing::FakeTank::new(4000);
        tank.held = Some(tank_stack);
        host.level.block_entity([1, 64, 0]).tanks = vec![tank];

        assert_eq!(
            game::available_to_consume(&mut host, level, [1, 64, 0], Direction::West, 5),
            3
        );
        let drained = game::consume_at(&mut host, level, [1, 64, 0], Direction::West, 2);
        assert_eq!(drained, 2);
        let rem = host.level.block_entity_at([1, 64, 0]).unwrap().tanks[0]
            .held
            .as_ref()
            .unwrap();
        assert_eq!(rem.amount, 1500);
    }

    #[test]
    fn registry_cache_is_isolated_per_state() {
        let s1 = State::default();
        let s2 = State::default();
        s1.set_tick_rate(7);
        assert_eq!(s1.current_tick_rate(), 7);
        assert_eq!(s2.current_tick_rate(), rules::DEFAULT_TICK_RATE);
        s1.mark_dirty([0, 100, 0]);
        assert!(!s2.take_dirty([0, 100, 0]));
        assert!(s1.take_dirty([0, 100, 0]));
    }

    #[test]
    fn state_dirty_flag_and_tick_rate_bounds() {
        let s = State::default();
        assert_eq!(s.current_tick_rate(), 20);
        s.set_tick_rate(99_999);
        assert_eq!(s.current_tick_rate(), rules::MAX_TICK_RATE);
        s.mark_dirty([1, 64, -3]);
        assert!(s.take_dirty([1, 64, -3]));
        assert!(!s.take_dirty([1, 64, -3]));
    }
}
