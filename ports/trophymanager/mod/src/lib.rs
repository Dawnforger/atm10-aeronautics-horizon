//! Horizon 26.4.1 port of Jonn's Trophies (`trophymanager`).
//!
//! Clean-room Rust implementation matching `trophymanager-1.21.1-3.0.0`:
//! - Pure domain rules/math/data tables live in [`rules`] (zero Horizon types).
//! - Host glue and NBT encoding/decoding live in `game`.
//! - Horizon `Hooks`, `BlockPart`, `BlockEntityPart`, `ItemPart`, crafting
//!   recipe serializer, and commands live here.

pub mod rules;
mod game;

use game::lock_or_recover;
use mod_api::*;
use rules::{
    TrophyConfig, TrophyData, TrophyType, CREATIVE_ENTITY_TROPHIES,
    ITEM_TROPHY_RECIPE_ID, MOD_ID, TROPHY_BLOCK_ID,
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// Commands registered by `trophymanager`.
const COMMANDS: &[&str] = &[
    "trophymanager info",
    "trophymanager list",
    "trophymanager config",
    "trophymanager config set <key:word> <value:text>",
    "trophymanager droprate <entity:id>",
    "trophymanager give entity <entity:id>",
    "trophymanager give item <item:id>",
    "trophymanager give player <name:word>",
    "trophymanager inspect <pos:block_pos>",
    "trophymanager set <field:word> <value:text>",
    "trophymanager setblock <pos:block_pos> <field:word> <value:text>",
];

/// Shared mod state held across hooks and parts.
pub struct State {
    config: Mutex<TrophyConfig>,
    /// Cache of placed trophies by `(dimension, pos)` for redstone signal sound lookups.
    placed: Mutex<HashMap<(String, [i32; 3]), TrophyData>>,
    rng_state: AtomicU64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            config: Mutex::new(TrophyConfig::default()),
            placed: Mutex::new(HashMap::new()),
            rng_state: AtomicU64::new(0xA5A5_5A5A_1234_5678),
        }
    }
}

impl State {
    fn next_unit_f64(&self) -> f64 {
        let mut cur = self.rng_state.load(Ordering::Relaxed);
        loop {
            let mut next = if cur == 0 { 0x9E37_79B9_7F4A_7C15 } else { cur };
            next ^= next << 13;
            next ^= next >> 7;
            next ^= next << 17;
            match self.rng_state.compare_exchange_weak(
                cur,
                next,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => return ((next >> 11) as f64) / ((1u64 << 53) as f64),
                Err(actual) => cur = actual,
            }
        }
    }

    fn config_snapshot(&self) -> TrophyConfig {
        lock_or_recover(&self.config).clone()
    }

    fn cache_placed(&self, dimension: &str, pos: [i32; 3], data: TrophyData) {
        lock_or_recover(&self.placed).insert((dimension.to_owned(), pos), data);
    }

    fn get_placed(&self, dimension: &str, pos: [i32; 3]) -> Option<TrophyData> {
        lock_or_recover(&self.placed).get(&(dimension.to_owned(), pos)).cloned()
    }

    fn remove_placed(&self, dimension: &str, pos: [i32; 3]) {
        lock_or_recover(&self.placed).remove(&(dimension.to_owned(), pos));
    }
}

#[derive(Default)]
pub struct Trophymanager {
    s: Arc<State>,
}

/// Read current `TrophyData` from a placed block entity (falling back to the cache).
fn read_trophy_be(host: &dyn ServerHost, state: &State, dimension: &str, level: LevelRef, pos: [i32; 3]) -> TrophyData {
    if let Some(be) = host.block_entity(level, pos) {
        if let Some(nbt) = be.data(host) {
            return game::decode_block_entity_nbt(&nbt);
        }
    }
    state.get_placed(dimension, pos).unwrap_or_else(TrophyData::default_item)
}

/// Persist `TrophyData` into a placed block entity and mirror it in the cache.
fn write_trophy_be(
    host: &mut dyn ServerHost,
    state: &State,
    dimension: &str,
    level: LevelRef,
    pos: [i32; 3],
    data: &TrophyData,
) {
    state.cache_placed(dimension, pos, data.clone());
    if let Some(be) = host.block_entity(level, pos) {
        let _ = be.replace_data(host, game::encode_block_entity_nbt(data));
        let _ = be.set_changed(host);
        host.block_entity_sync(pos);
    }
}

/// Resolve a `BlockEntity` reference's trophy data from `ModBlockEntity` view.
fn trophy_from_mod_be(entity: &ModBlockEntity) -> TrophyData {
    game::decode_block_entity_nbt(entity.data_view().nbt())
}

/// Check if a player entity ID corresponds to a real online player (not a fake player).
fn find_player_by_entity_id(host: &dyn ServerHost, entity_id: u32) -> Option<PlayerRef> {
    let target = host.entity(entity_id)?;
    host.players()
        .server_players()
        .into_iter()
        .find(|p| p.entity() == target)
}

/// Check if a `BlockKey` is a valid trophy base (slab or `#trophymanager:trophy_base`).
fn is_trophy_base_block(host: &dyn Host, block: BlockKey) -> bool {
    if host.block_in_tag(block, "trophymanager:trophy_base") == Some(true)
        || host.block_in_tag(block, "minecraft:slabs") == Some(true)
    {
        return true;
    }
    rules::is_slab_id(&game::block_id(host, block))
}

#[mod_api::horizon_mod]
impl Hooks for Trophymanager {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let be_key = r
            .block_entity_type("trophy")
            .blocks(&[TROPHY_BLOCK_ID])
            .build();
        let _ = r.block_entity_part(&be_key, TrophyBlockEntityPart);

        let block_key = r.block_key(TROPHY_BLOCK_ID);
        r.block_part(block_key, TrophyBlockPart(self.s.clone()));

        let item_key = r.item_key(TROPHY_BLOCK_ID);
        r.item_part(item_key, TrophyItemPart);

        let recipe_kind = ItemTrophyRecipeKind::new(r, self.s.clone());
        r.register_crafting_recipe_serializer(ITEM_TROPHY_RECIPE_ID, recipe_kind);
    }

    fn living_death(&self, host: &mut dyn ServerHost, event: &mut LivingDeathEvent<'_>) -> Flow {
        if event.cancelled {
            return Flow::Continue;
        }
        let cfg = self.s.config_snapshot();
        let killer_id = event.source.causing;
        if killer_id <= 0 {
            return Flow::Continue;
        }
        let Some(killer_player) = find_player_by_entity_id(host, killer_id as u32) else {
            return Flow::Continue;
        };
        let killer_name = killer_player.name(host).unwrap_or_default();
        let killer_is_fake = killer_name.starts_with('[') && killer_name.ends_with(']');
        if killer_is_fake && !cfg.allow_fake_player {
            return Flow::Continue;
        }

        let Some(victim_ref) = host.entity(event.entity) else {
            return Flow::Continue;
        };
        let Some(victim_pos) = victim_ref.position(&*host) else {
            return Flow::Continue;
        };
        let dimension = host.dimension().to_owned();

        // Player-vs-player trophy drop.
        if event.kind == "minecraft:player" {
            if rules::should_drop_from_player_kill(&cfg, true, killer_is_fake, || {
                self.s.next_unit_f64()
            }) {
                let victim_name = host
                    .players()
                    .server_players()
                    .into_iter()
                    .find(|p| p.entity() == victim_ref)
                    .and_then(|p| p.name(host))
                    .unwrap_or_else(|| "Player".to_owned());
                let data = TrophyData::for_player(&victim_name, &cfg);
                if let Some(stack) = game::make_trophy_stack(host, &data) {
                    game::drop_item_at(host, &dimension, victim_pos, stack);
                }
            }
            return Flow::Continue;
        }

        // Mob trophy drop.
        if !cfg.drop_from_mobs {
            return Flow::Continue;
        }
        let is_boss = rules::is_vanilla_boss(event.kind)
            || host.entity_type_in_tag(event.kind, "c:bosses");
        let rate = rules::drop_chance_for_entity(event.kind, is_boss, &cfg);
        let looting = if cfg.apply_looting {
            game::looting_level(event.weapon)
        } else {
            0
        };
        if !rules::roll_mob_drop(rate, cfg.apply_looting, looting, || self.s.next_unit_f64()) {
            return Flow::Continue;
        }

        let custom_name = victim_ref
            .custom_name(&*host)
            .ok()
            .flatten()
            .map(|t| t.plain());
        let entity_nbt = victim_ref.nbt(host).unwrap_or_else(Compound::new);
        let (kept_nbt, baby, suffocating, screaming) =
            game::extract_preserved_nbt(&entity_nbt, event.kind);

        let mut data = TrophyData::for_entity(
            event.kind,
            None,
            &cfg,
            baby,
            suffocating,
            custom_name,
        );
        data.screaming = screaming;
        data.preserved_nbt = kept_nbt;

        if let Some(stack) = game::make_trophy_stack(host, &data) {
            game::drop_item_at(host, &dimension, victim_pos, stack);
        }
        Flow::Continue
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            if usage.starts_with("trophymanager config set ") {
                event.commands.push(Command::op(usage, 2));
            } else {
                event.commands.push(Command::new(usage));
            }
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match run_command(&self.s, host, event.source, event.command) {
            None => Flow::Continue,
            Some(lines) => {
                for line in lines {
                    let _ = host.commands().feedback(Text::literal(line));
                }
                Flow::Cancel
            }
        }
    }
}

/// Block entity lifecycle hooks for `trophymanager:trophy`.
pub struct TrophyBlockEntityPart;

#[mod_api::horizon_part]
impl BlockPart for TrophyBlockEntityPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for TrophyBlockEntityPart {
    fn block_entity(&self, _level: LevelSide, _event: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(game::encode_block_entity_nbt(&TrophyData::default_item()))
    }

    fn block_entity_update_tag(&self, event: &mut BlockEntityUpdateTagEvent<'_>) -> Option<Compound> {
        let data = trophy_from_mod_be(event.entity);
        Some(game::encode_block_entity_nbt(&data))
    }

    fn block_entity_collect_components(
        &self,
        event: &mut BlockEntityCollectComponentsEvent<'_>,
    ) -> Option<Compound> {
        let data = trophy_from_mod_be(event.entity);
        Some(game::trophy_component_patch(&data))
    }
}

/// Convert a `LevelDimension` into a canonical dimension string ID.
fn dimension_id(dimension: &LevelDimension) -> &'static str {
    match dimension {
        LevelDimension::Overworld => "minecraft:overworld",
        LevelDimension::Nether => "minecraft:the_nether",
        LevelDimension::End => "minecraft:the_end",
        LevelDimension::Custom(k) => k.id(),
    }
}

/// Block behavior hooks for `trophymanager:trophy`.
pub struct TrophyBlockPart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for TrophyBlockPart {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let dimension = host.dimension().to_owned();
        let data = event
            .stack
            .and_then(game::read_trophy_from_stack)
            .unwrap_or_else(TrophyData::default_item);
        write_trophy_be(host, &self.0, &dimension, event.level, event.pos, &data);
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let stack = event.click.stack?;
        let held_id = game::stack_item_id(host, stack);
        let dimension = host.dimension().to_owned();
        let level = host.level(&dimension)?;
        let pos = event.click.pos;
        let player = event.click.player;

        // 1. Base block swap using any slab (`#trophymanager:trophy_base` / `#minecraft:slabs`).
        if let Some(block_key) = game::find_block_key(host, &held_id) {
            if is_trophy_base_block(host, block_key) {
                let mut data = read_trophy_be(host, &self.0, &dimension, level, pos);
                data.base_block = held_id.clone();
                write_trophy_be(host, &self.0, &dimension, level, pos, &data);
                game::tell(
                    host,
                    player,
                    format!("[Trophy] Base set to {held_id}"),
                );
                return Some(InteractionResult::Consume);
            }
        }

        // 2. Equip armor item on entity trophy.
        if let Some(slot_idx) = rules::armor_slot_for_item(&held_id) {
            let mut data = read_trophy_be(host, &self.0, &dimension, level, pos);
            if data.trophy_type == TrophyType::Entity {
                if let Ok(prev) = data.equip_armor_slot(slot_idx, &held_id) {
                    write_trophy_be(host, &self.0, &dimension, level, pos, &data);
                    let _ = game::consume_one(host, player, event.click.hand);
                    if let Some(old_id) = prev {
                        if let Some(old_stack) = game::make_stack(host, &old_id, 1) {
                            let drop_at = [
                                f64::from(pos[0]) + 0.5,
                                f64::from(pos[1]) + 0.8,
                                f64::from(pos[2]) + 0.5,
                            ];
                            game::give_or_drop(host, player, &dimension, drop_at, old_stack);
                        }
                    }
                    game::tell(host, player, format!("[Trophy] Equipped {held_id}"));
                    return Some(InteractionResult::Consume);
                }
            }
        }

        // 3. Equip tool (mainhand) or shield (offhand) on entity trophy.
        let is_shield = rules::is_shield_id(&held_id);
        if is_shield || rules::is_tool_id(&held_id) {
            let mut data = read_trophy_be(host, &self.0, &dimension, level, pos);
            if data.trophy_type == TrophyType::Entity {
                if let Ok(prev) = data.equip_hand_slot(is_shield, &held_id) {
                    write_trophy_be(host, &self.0, &dimension, level, pos, &data);
                    let _ = game::consume_one(host, player, event.click.hand);
                    if let Some(old_id) = prev {
                        if let Some(old_stack) = game::make_stack(host, &old_id, 1) {
                            let drop_at = [
                                f64::from(pos[0]) + 0.5,
                                f64::from(pos[1]) + 0.8,
                                f64::from(pos[2]) + 0.5,
                            ];
                            game::give_or_drop(host, player, &dimension, drop_at, old_stack);
                        }
                    }
                    game::tell(host, player, format!("[Trophy] Equipped {held_id}"));
                    return Some(InteractionResult::Consume);
                }
            }
        }

        None
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let cfg = self.0.config_snapshot();
        let player_uuid = event.click.player;
        let perm = host
            .player(player_uuid)
            .and_then(|p| p.permission_level(host))
            .unwrap_or(0);
        if !TrophyData::can_edit(&cfg, perm) {
            return None;
        }
        let dimension = host.dimension().to_owned();
        let level = host.level(&dimension)?;
        let pos = event.click.pos;
        let sneaking = host
            .player(player_uuid)
            .and_then(|p| p.entity().is_shift_key_down(&*host))
            .unwrap_or(false);

        let mut data = read_trophy_be(host, &self.0, &dimension, level, pos);
        if sneaking && data.trophy_type == TrophyType::Entity {
            data.pose = data.pose.next();
            write_trophy_be(host, &self.0, &dimension, level, pos, &data);
            game::tell(
                host,
                player_uuid,
                format!("[Trophy] Pose -> {}", data.pose.display_name()),
            );
        } else if sneaking && data.trophy_type == TrophyType::Item {
            // Clean-room replacement for TrophyScreen's spin toggle on item trophies.
            data.spin = !data.spin;
            write_trophy_be(host, &self.0, &dimension, level, pos, &data);
            game::tell(
                host,
                player_uuid,
                format!("[Trophy] Spin -> {}", data.spin),
            );
        } else {
            let mut lines = data.summary_lines();
            lines.push(format!(
                "Edit: /trophymanager setblock {} {} {} <scale|offsetY|rotX|rotY|rotZ|pose|spin|base> <val>",
                pos[0], pos[1], pos[2]
            ));
            game::tell_lines(host, player_uuid, lines);
        }
        Some(InteractionResult::Success)
    }

    fn neighbor_changed_v2(&self, level: &mut dyn LevelWriteHost, event: &mut NeighborChangedV2Event) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        if !level.has_neighbor_signal(pos) {
            return;
        }
        let dim = dimension_id(&event.dimension);
        let Some(data) = self.0.get_placed(dim, pos) else {
            return;
        };
        if data.trophy_type != TrophyType::Entity {
            return;
        }
        let Some(ref et) = data.entity_type else {
            return;
        };
        let alt = self.0.next_unit_f64() < 0.5;
        if let Some(sound) = rules::redstone_sound_for_entity(et, data.screaming, alt) {
            let at = [
                f64::from(pos[0]) + 0.5,
                f64::from(pos[1]) + 0.5,
                f64::from(pos[2]) + 0.5,
            ];
            let source = match rules::redstone_sound_source_for_entity(et) {
                rules::RedstoneSoundSource::Neutral => SoundSource::Neutral,
                rules::RedstoneSoundSource::Hostile => SoundSource::Hostile,
            };
            let _ = level.play_sound(sound, at, source as usize, 1.0, 1.0);
        }
    }

    fn clone_item_stack(
        &self,
        host: &dyn Host,
        event: &mut CloneItemStackEvent<'_>,
    ) -> Option<ItemStack> {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let dim = dimension_id(&event.dimension);
        let data = self.0.get_placed(dim, pos).unwrap_or_else(TrophyData::default_item);
        game::make_trophy_stack(host, &data)
    }

    fn affect_neighbors_after_removal(
        &self,
        _level: &dyn LevelHost,
        event: &mut AffectNeighborsAfterRemovalEvent<'_>,
    ) {
        let dim = dimension_id(&event.dimension);
        self.0.remove_placed(dim, [event.pos.x, event.pos.y, event.pos.z]);
    }
}

/// Item behavior hooks for `trophymanager:trophy`.
pub struct TrophyItemPart;

#[mod_api::horizon_part]
impl ItemPart for TrophyItemPart {
    fn can_equip(&self, _host: &dyn Host, event: &mut CanEquipEvent<'_>) {
        if event.slot == "head" {
            event.can_equip = true;
        }
    }

    fn item_name(&self, _host: &dyn Host, event: &mut ItemNameEvent<'_>) {
        if let Some(data) = game::read_trophy_from_stack(event.stack) {
            *event.name = Some(Text::literal(data.display_name()));
        }
    }

    fn tooltip(&self, _host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let Some(data) = game::read_trophy_from_stack(event.stack) else {
            return;
        };
        event
            .lines
            .push((Text::literal(format!("Scale: {:.2}", data.scale)), 0xFFAAAAAA));
        match data.trophy_type {
            TrophyType::Entity => {
                if let Some(ref et) = data.entity_type {
                    event.lines.push((
                        Text::literal(format!("Entity: {et} ({})", data.pose.display_name())),
                        0xFF888888,
                    ));
                }
            }
            TrophyType::Item => {
                if let Some(ref item_id) = data.item_id {
                    let spin_tag = if data.spin { " [Spinning]" } else { "" };
                    event
                        .lines
                        .push((Text::literal(format!("Item: {item_id}{spin_tag}")), 0xFF888888));
                }
            }
        }
    }
}

/// Clean-room recipe representation for `trophymanager:item_trophy`.
#[derive(Clone, Debug, PartialEq, Eq, mod_api::Wire)]
pub struct ItemTrophyRecipeValueData {
    pub has_side: bool,
    pub has_spin: bool,
}

/// Crafting recipe serializer for `trophymanager:item_trophy`.
pub struct ItemTrophyRecipeKind {
    trophy_item: ItemKey,
    iron_nugget: ItemKey,
    redstone: ItemKey,
    slab_items: Vec<(ItemKey, String)>,
    state: Arc<State>,
}

impl ItemTrophyRecipeKind {
    fn new(r: &mut dyn Registrar, state: Arc<State>) -> Self {
        let trophy_item = r.item_key(TROPHY_BLOCK_ID);
        let iron_nugget = r.item_key("minecraft:iron_nugget");
        let redstone = r.item_key("minecraft:redstone");
        // All vanilla 1.21.1 slabs accepted directly in clean-room matching.
        let slab_items = rules::VANILLA_SLAB_IDS
            .iter()
            .map(|id| (r.item_key(id), (*id).to_owned()))
            .collect();
        Self {
            trophy_item,
            iron_nugget,
            redstone,
            slab_items,
            state,
        }
    }

    fn base_block_id(&self, stack: &ItemStack) -> Option<String> {
        let k = stack.item();
        self.slab_items
            .iter()
            .find(|(key, _)| *key == k)
            .map(|(_, id)| id.clone())
    }

    fn match_grid(&self, val: &ItemTrophyRecipeValueData, grid: &CraftingGrid) -> Option<(ItemStack, String, bool)> {
        let w = grid.width as usize;
        let h = grid.height as usize;
        let (min_x, min_y, trim_w, trim_h) = rules::trim_grid_bounds(w, h, &grid.cells)?;
        let expected_w = if val.has_side { 3 } else { 1 };
        if trim_w != expected_w || !(trim_h == 2 || (trim_h == 3 && val.has_spin)) {
            return None;
        }
        let spin = trim_h == 3;
        let expected_non_empty = if expected_w == 3 { 4 } else { 2 } + usize::from(spin);
        if grid.cells.iter().filter(|c| c.is_some()).count() != expected_non_empty {
            return None;
        }
        let at = |x: usize, y: usize| grid.cells.get((min_y + y) * w + (min_x + x)).and_then(Option::as_ref);
        let center = expected_w / 2;
        if expected_w == 3 && (at(0, 0).is_some() || at(2, 0).is_some()) {
            return None;
        }
        let subject = at(center, 0)?;
        if subject.item() == self.trophy_item {
            return None;
        }
        if val.has_side && (at(0, 1)?.item() != self.iron_nugget || at(2, 1)?.item() != self.iron_nugget) {
            return None;
        }
        let base_id = self.base_block_id(at(center, 1)?)?;
        if spin {
            if expected_w == 3 && (at(0, 2).is_some() || at(2, 2).is_some()) {
                return None;
            }
            if at(center, 2)?.item() != self.redstone {
                return None;
            }
        }
        Some((subject.clone(), base_id, spin))
    }
}

fn decode_item_trophy_recipe(json: &str) -> ItemTrophyRecipeValueData {
    ItemTrophyRecipeValueData {
        has_side: rules::json_has_non_null_key(json, "side"),
        has_spin: rules::json_has_non_null_key(json, "spin"),
    }
}

fn write_item_trophy_recipe(value: &ItemTrophyRecipeValueData) -> String {
    let mut fields = vec!["\"base\":{\"tag\":\"trophymanager:trophy_base\"}".to_owned()];
    if value.has_side {
        fields.push("\"side\":{\"item\":\"minecraft:iron_nugget\"}".to_owned());
    }
    if value.has_spin {
        fields.push("\"spin\":{\"item\":\"minecraft:redstone\"}".to_owned());
    }
    format!("{{{}}}", fields.join(","))
}

impl CraftingRecipeKind for ItemTrophyRecipeKind {
    type Value = ItemTrophyRecipeValueData;

    fn codec(&self) -> Option<CraftingRecipeCodec<Self::Value>> {
        Some(CraftingRecipeCodec::wire())
    }

    fn decode(&self, json: &str) -> Result<Self::Value, String> {
        Ok(decode_item_trophy_recipe(json))
    }

    fn write(&self, value: &Self::Value) -> Result<String, String> {
        Ok(write_item_trophy_recipe(value))
    }

    fn matches(&self, value: &Self::Value, grid: CraftingGrid) -> bool {
        self.match_grid(value, &grid).is_some()
    }

    fn assemble(&self, value: &Self::Value, grid: CraftingGrid) -> Option<ItemStack> {
        let (_subject, base_id, spin) = self.match_grid(value, &grid)?;
        let cfg = self.state.config_snapshot();
        // CraftingRecipeKind::assemble has no Host handle to resolve ItemKey -> registry ID,
        // so keep item_id unset rather than storing a bogus debug string like "ItemKey(123)".
        let mut out = ItemStack::new(self.trophy_item, 1)?;
        let mut data = TrophyData::for_item(
            "",
            Some("Item"),
            Some(&base_id),
            spin,
            &cfg,
        );
        data.item_id = None;
        game::write_trophy_to_stack(&mut out, &data);
        Some(out)
    }
}

/// Dispatch `/trophymanager ...` commands.
fn run_command(
    s: &State,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    command: &CommandInvocation,
) -> Option<Vec<String>> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&MOD_ID) {
        return None;
    }

    let (player_uuid, perm_level) = match source {
        CommandSource::Player { player, .. } => {
            let uuid = player.uuid();
            let lvl = player.permission_level(host).unwrap_or(0);
            (Some(uuid), lvl)
        }
        CommandSource::Console { permission } => (
            None,
            match permission {
                PermissionLevel::All => 0,
                PermissionLevel::Moderators => 1,
                PermissionLevel::Gamemasters => 2,
                PermissionLevel::Admins => 3,
                PermissionLevel::Owners => 4,
                _ => 0,
            },
        ),
        _ => (None, 4),
    };

    let arg_str = |name: &str| -> Option<String> {
        match command.argument(name)? {
            CommandArgumentValue::String(v) => Some(v.clone()),
            CommandArgumentValue::Id(id) => Some(id.to_string()),
            CommandArgumentValue::Integer(v) => Some(v.to_string()),
            CommandArgumentValue::Long(v) => Some(v.to_string()),
            CommandArgumentValue::Number(v) => Some(v.to_string()),
            CommandArgumentValue::Boolean(v) => Some(v.to_string()),
            _ => None,
        }
    };

    let out = match words.as_slice() {
        ["trophymanager", "info"] => {
            let cfg = s.config_snapshot();
            let cached = lock_or_recover(&s.placed).len();
            let mut lines = vec![format!(
                "Jonn's Trophies (Horizon port) | {} vanilla trophies | {} cached placed",
                CREATIVE_ENTITY_TROPHIES.len(),
                cached
            )];
            lines.extend(cfg.summary_lines());
            lines
        }
        ["trophymanager", "list"] => {
            let sample = CREATIVE_ENTITY_TROPHIES.join(", ");
            vec![format!(
                "Entity trophies ({}): {sample}",
                CREATIVE_ENTITY_TROPHIES.len()
            )]
        }
        ["trophymanager", "config"] => s.config_snapshot().summary_lines(),
        ["trophymanager", "config", "set"] => {
            let (Some(k), Some(v)) = (arg_str("key"), arg_str("value")) else {
                return Some(vec!["Usage: /trophymanager config set <key> <value>".into()]);
            };
            if perm_level < 2 {
                return Some(vec!["Permission denied (requires operator level 2).".into()]);
            }
            match lock_or_recover(&s.config).set_field(&k, &v) {
                Ok(msg) => vec![format!("[TrophyManager] {msg}")],
                Err(err) => vec![format!("[TrophyManager] Error: {err}")],
            }
        }
        ["trophymanager", "droprate"] => {
            let Some(entity) = arg_str("entity") else {
                return Some(vec!["Usage: /trophymanager droprate <entity:id>".into()]);
            };
            let norm = rules::normalize_id(&entity);
            let cfg = s.config_snapshot();
            let is_boss = rules::entity_drop_rate_override(&norm).is_none()
                && (rules::is_vanilla_boss(&norm) || host.entity_type_in_tag(&norm, "c:bosses"));
            let base = rules::drop_chance_for_entity(&norm, is_boss, &cfg);
            let p0 = rules::effective_drop_probability(base, cfg.apply_looting, 0) * 100.0;
            let p1 = rules::effective_drop_probability(base, cfg.apply_looting, 1) * 100.0;
            let p2 = rules::effective_drop_probability(base, cfg.apply_looting, 2) * 100.0;
            let p3 = rules::effective_drop_probability(base, cfg.apply_looting, 3) * 100.0;
            vec![format!(
                "{norm}: base={:.2}% | effective (looting={}): L0={p0:.2}%, L1={p1:.2}%, L2={p2:.2}%, L3={p3:.2}%",
                base * 100.0,
                cfg.apply_looting
            )]
        }
        ["trophymanager", "give", "entity"] => {
            let Some(uuid) = player_uuid else {
                return Some(vec!["Player source required.".into()]);
            };
            let Some(entity) = arg_str("entity") else {
                return Some(vec!["Usage: /trophymanager give entity <entity:id>".into()]);
            };
            let cfg = s.config_snapshot();
            let data = TrophyData::for_entity(&entity, None, &cfg, false, false, None);
            match game::make_trophy_stack(host, &data) {
                Some(stack) => {
                    let dim = host.dimension().to_owned();
                    let pos = host
                        .player(uuid)
                        .and_then(|p| p.entity().position(&*host))
                        .unwrap_or([0.0, 64.0, 0.0]);
                    game::give_or_drop(host, uuid, &dim, pos, stack);
                    vec![format!(
                        "Gave {} (scale={:.2}, yOffset={:.2})",
                        data.display_name(),
                        data.scale,
                        data.offset_y
                    )]
                }
                None => vec![format!("Failed to build item `{TROPHY_BLOCK_ID}`.")],
            }
        }
        ["trophymanager", "give", "item"] => {
            let Some(uuid) = player_uuid else {
                return Some(vec!["Player source required.".into()]);
            };
            let Some(item_id) = arg_str("item") else {
                return Some(vec!["Usage: /trophymanager give item <item:id>".into()]);
            };
            let cfg = s.config_snapshot();
            let data = TrophyData::for_item(&item_id, None, None, false, &cfg);
            match game::make_trophy_stack(host, &data) {
                Some(stack) => {
                    let dim = host.dimension().to_owned();
                    let pos = host
                        .player(uuid)
                        .and_then(|p| p.entity().position(&*host))
                        .unwrap_or([0.0, 64.0, 0.0]);
                    game::give_or_drop(host, uuid, &dim, pos, stack);
                    vec![format!("Gave {}", data.display_name())]
                }
                None => vec![format!("Failed to build item `{TROPHY_BLOCK_ID}`.")],
            }
        }
        ["trophymanager", "give", "player"] => {
            let Some(uuid) = player_uuid else {
                return Some(vec!["Player source required.".into()]);
            };
            let Some(name) = arg_str("name") else {
                return Some(vec!["Usage: /trophymanager give player <name>".into()]);
            };
            let cfg = s.config_snapshot();
            let data = TrophyData::for_player(&name, &cfg);
            match game::make_trophy_stack(host, &data) {
                Some(stack) => {
                    let dim = host.dimension().to_owned();
                    let pos = host
                        .player(uuid)
                        .and_then(|p| p.entity().position(&*host))
                        .unwrap_or([0.0, 64.0, 0.0]);
                    game::give_or_drop(host, uuid, &dim, pos, stack);
                    vec![format!("Gave {}", data.display_name())]
                }
                None => vec![format!("Failed to build item `{TROPHY_BLOCK_ID}`.")],
            }
        }
        ["trophymanager", "set"] => {
            let Some(uuid) = player_uuid else {
                return Some(vec!["Player source required.".into()]);
            };
            let cfg = s.config_snapshot();
            if !TrophyData::can_edit(&cfg, perm_level) {
                return Some(vec!["Editing trophies requires operator level 2.".into()]);
            }
            let (Some(field), Some(value)) = (arg_str("field"), arg_str("value")) else {
                return Some(vec!["Usage: /trophymanager set <field> <value>".into()]);
            };
            let Some(living) = host.player(uuid).and_then(|p| host.living(p.entity())) else {
                return Some(vec!["Player entity unavailable.".into()]);
            };
            let Some(mut held) = living.hand_item(host, Hand::Main) else {
                return Some(vec!["Hold a trophy in your main hand.".into()]);
            };
            if game::stack_item_id(host, &held) != TROPHY_BLOCK_ID {
                return Some(vec!["Hold a trophymanager:trophy in your main hand.".into()]);
            }
            let mut data = game::read_trophy_from_stack(&held).unwrap_or_else(TrophyData::default_item);
            match data.apply_edit(&field, &value, &cfg) {
                Ok(msg) => {
                    game::write_trophy_to_stack(&mut held, &data);
                    let _ = living.set_hand_item(host, Hand::Main, Some(held));
                    vec![format!("[Trophy] {msg}")]
                }
                Err(err) => vec![format!("[Trophy] Error: {err}")],
            }
        }
        ["trophymanager", "inspect"] => {
            let Some(CommandArgumentValue::BlockPos(pos)) = command.argument("pos") else {
                return Some(vec!["Missing block position.".into()]);
            };
            let dim = host.dimension().to_owned();
            let Some(level) = host.level(&dim) else {
                return Some(vec!["Level unavailable.".into()]);
            };
            if let Some(st) = level.block_state(host, *pos) {
                let actual = st.block().id(host);
                if actual != TROPHY_BLOCK_ID {
                    return Some(vec![format!(
                        "No {TROPHY_BLOCK_ID} block at {},{},{} (found {actual}).",
                        pos[0], pos[1], pos[2]
                    )]);
                }
            }
            let data = read_trophy_be(host, s, &dim, level, *pos);
            data.summary_lines()
        }
        ["trophymanager", "setblock"] => {
            let cfg = s.config_snapshot();
            if !TrophyData::can_edit(&cfg, perm_level) {
                return Some(vec!["Editing trophies requires operator level 2.".into()]);
            }
            let Some(CommandArgumentValue::BlockPos(pos)) = command.argument("pos") else {
                return Some(vec!["Missing block position.".into()]);
            };
            let (Some(field), Some(value)) = (arg_str("field"), arg_str("value")) else {
                return Some(vec!["Usage: /trophymanager setblock <pos> <field> <value>".into()]);
            };
            let dim = host.dimension().to_owned();
            let Some(level) = host.level(&dim) else {
                return Some(vec!["Level unavailable.".into()]);
            };
            if let Some(st) = level.block_state(host, *pos) {
                let actual = st.block().id(host);
                if actual != TROPHY_BLOCK_ID {
                    return Some(vec![format!(
                        "No {TROPHY_BLOCK_ID} block at {},{},{} (found {actual}).",
                        pos[0], pos[1], pos[2]
                    )]);
                }
            }
            let mut data = read_trophy_be(host, s, &dim, level, *pos);
            match data.apply_edit(&field, &value, &cfg) {
                Ok(msg) => {
                    write_trophy_be(host, s, &dim, level, *pos, &data);
                    vec![format!("[Trophy @ {},{},{}] {msg}", pos[0], pos[1], pos[2])]
                }
                Err(err) => vec![format!("[Trophy] Error: {err}")],
            }
        }
        _ => return None,
    };
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Trophymanager::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(MOD_ID));
            assert_eq!(rules::TROPHY_BE_ID, "trophymanager:trophy");
        });
    }

    #[test]
    fn trophy_nbt_roundtrip_entity_and_item() {
        let cfg = TrophyConfig::default();
        let mut ent = TrophyData::for_entity("minecraft:ender_dragon", None, &cfg, false, true, Some("Jean".into()));
        ent.pose = rules::TrophyPose::Flying;
        ent.rot_y = 90.0;
        ent.screaming = true;
        ent.preserved_nbt.insert("Color".into(), "14".into());
        ent.equip_armor_slot(3, "minecraft:diamond_helmet").unwrap();
        ent.equip_hand_slot(false, "minecraft:netherite_sword").unwrap();
        ent.equip_hand_slot(true, "minecraft:shield").unwrap();

        let wrapped = game::encode_block_entity_nbt(&ent);
        let decoded = game::decode_block_entity_nbt(&wrapped);
        assert_eq!(decoded.trophy_type, TrophyType::Entity);
        assert_eq!(decoded.entity_type.as_deref(), Some("minecraft:ender_dragon"));
        assert_eq!(decoded.scale, 0.1);
        assert_eq!(decoded.rot_x, 180.0);
        assert_eq!(decoded.rot_y, 90.0);
        assert_eq!(decoded.offset_y, 0.8);
        assert_eq!(decoded.pose, rules::TrophyPose::Flying);
        assert!(decoded.suffocating);
        assert!(decoded.screaming);
        assert_eq!(decoded.custom_name.as_deref(), Some("Jean"));
        assert_eq!(decoded.armor_items[3].as_deref(), Some("minecraft:diamond_helmet"));
        assert_eq!(decoded.hand_items[0].as_deref(), Some("minecraft:netherite_sword"));
        assert_eq!(decoded.hand_items[1].as_deref(), Some("minecraft:shield"));

        let item = TrophyData::for_item("minecraft:diamond_sword", None, Some("minecraft:oak_slab"), true, &cfg);
        let decoded_item = game::decode_trophy(&game::encode_trophy(&item));
        assert_eq!(decoded_item.trophy_type, TrophyType::Item);
        assert_eq!(decoded_item.item_id.as_deref(), Some("minecraft:diamond_sword"));
        assert_eq!(decoded_item.base_block, "minecraft:oak_slab");
        assert!(decoded_item.spin);
    }

    #[test]
    fn command_registration_and_execution_on_fake_host() {
        let tm = Trophymanager::default();
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Trophymanager::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut cmds = Vec::new();
            let mut reg_ev = RegisterCommandsEvent { commands: &mut cmds };
            tm.register_commands(&mut host, &mut reg_ev);
            assert!(cmds.len() >= 10);
            assert!(cmds.iter().any(|c| c.usage == "trophymanager give entity <entity:id>"));
            assert!(cmds.iter().any(|c| c.usage == "trophymanager config set <key:word> <value:text>" && c.level == 2));

            let console = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };
            let inv = CommandInvocation::new(
                vec!["trophymanager".into(), "info".into()],
                Vec::new(),
                DimensionKey::OVERWORLD,
                [0.0; 3],
            );
            let res = run_command(&tm.s, &mut host, &console, &inv).unwrap();
            assert!(res[0].contains("78 vanilla trophies"));

            let drop_inv = CommandInvocation::new(
                vec!["trophymanager".into(), "droprate".into()],
                vec![CommandArgument::new(
                    "entity".into(),
                    CommandArgumentValue::String("minecraft:ender_dragon".into()),
                )],
                DimensionKey::OVERWORLD,
                [0.0; 3],
            );
            let res = run_command(&tm.s, &mut host, &console, &drop_inv).unwrap();
            assert!(res[0].contains("100.00%"));

            let list_inv = CommandInvocation::new(
                vec!["trophymanager".into(), "list".into()],
                Vec::new(),
                DimensionKey::OVERWORLD,
                [0.0; 3],
            );
            let res = run_command(&tm.s, &mut host, &console, &list_inv).unwrap();
            assert!(res[0].contains("breeze"));

            let cfg_set_inv = CommandInvocation::new(
                vec!["trophymanager".into(), "config".into(), "set".into()],
                vec![
                    CommandArgument::new("key".into(), CommandArgumentValue::String("dropChanceMobs".into())),
                    CommandArgument::new("value".into(), CommandArgumentValue::String("0.5".into())),
                ],
                DimensionKey::OVERWORLD,
                [0.0; 3],
            );
            let res = run_command(&tm.s, &mut host, &console, &cfg_set_inv).unwrap();
            assert!(res[0].contains("0.5000"));
            assert_eq!(tm.s.config_snapshot().drop_chance_mobs, 0.5);

            // Non-op player cannot change config.
            let denied = CommandSource::Console {
                permission: PermissionLevel::All,
            };
            let res = run_command(&tm.s, &mut host, &denied, &cfg_set_inv).unwrap();
            assert!(res[0].contains("Permission denied"));

            // `<entity:id>` delivered as CommandArgumentValue::Id must also work.
            let id_drop_inv = CommandInvocation::new(
                vec!["trophymanager".into(), "droprate".into()],
                vec![CommandArgument::new(
                    "entity".into(),
                    CommandArgumentValue::Id(Identifier::parse("minecraft:wither").unwrap()),
                )],
                DimensionKey::OVERWORLD,
                [0.0; 3],
            );
            let res = run_command(&tm.s, &mut host, &console, &id_drop_inv).unwrap();
            assert!(res[0].contains("base=20.00%"));

            // Command placeholders use <name:kind> only and include inspect.
            assert!(cmds.iter().any(|c| c.usage == "trophymanager inspect <pos:block_pos>"));
            for c in &cmds {
                assert!(!c.usage.contains(":greedy"), "unsupported greedy arg in {}", c.usage);
            }

            // Invalid config key returns error cleanly.
            let bad_cfg_inv = CommandInvocation::new(
                vec!["trophymanager".into(), "config".into(), "set".into()],
                vec![
                    CommandArgument::new("key".into(), CommandArgumentValue::String("bogusKey".into())),
                    CommandArgument::new("value".into(), CommandArgumentValue::String("1".into())),
                ],
                DimensionKey::OVERWORLD,
                [0.0; 3],
            );
            let res = run_command(&tm.s, &mut host, &console, &bad_cfg_inv).unwrap();
            assert!(res[0].contains("Error:"));

            // `trophymanager config` reports updated value.
            let cfg_show_inv = CommandInvocation::new(
                vec!["trophymanager".into(), "config".into()],
                Vec::new(),
                DimensionKey::OVERWORLD,
                [0.0; 3],
            );
            let res = run_command(&tm.s, &mut host, &console, &cfg_show_inv).unwrap();
            assert!(res[0].contains("50.0%"));
        });
    }

    #[test]
    fn recipe_decode_write_avoids_c_tags_and_handles_null() {
        assert!(rules::json_has_non_null_key(r#"{"base":{},"side":{"item":"minecraft:iron_nugget"}}"#, "side"));
        assert!(!rules::json_has_non_null_key(r#"{"base":{},"side":null}"#, "side"));
        assert!(!rules::json_has_non_null_key(r#"{"base":{"item":"side"}}"#, "side"));
        assert!(rules::json_has_non_null_key("{\n  \"spin\" : { \"item\": \"minecraft:redstone\" }\n}", "spin"));

        let parsed = decode_item_trophy_recipe(
            r#"{"category":"misc","base":{"tag":"trophymanager:trophy_base"},"side":{"item":"minecraft:iron_nugget"},"spin":{"item":"minecraft:redstone"}}"#,
        );
        assert!(parsed.has_side && parsed.has_spin);
        let written = write_item_trophy_recipe(&parsed);
        assert!(!written.contains("c:"), "write() must not emit unresolved #c: tags: {written}");
        assert!(written.contains("minecraft:iron_nugget"));
        assert!(written.contains("minecraft:redstone"));

        let no_spin = decode_item_trophy_recipe(
            r#"{"base":{"tag":"trophymanager:trophy_base"},"side":{"item":"minecraft:iron_nugget"},"spin":null}"#,
        );
        assert!(no_spin.has_side && !no_spin.has_spin);
    }

    #[test]
    fn state_cache_and_rng_behave_correctly() {
        let state = State::default();
        let cfg = TrophyConfig::default();
        let data = TrophyData::for_entity("minecraft:creeper", None, &cfg, false, false, None);
        state.cache_placed("minecraft:overworld", [1, 64, 2], data.clone());
        assert_eq!(state.get_placed("minecraft:overworld", [1, 64, 2]), Some(data));
        state.remove_placed("minecraft:overworld", [1, 64, 2]);
        assert_eq!(state.get_placed("minecraft:overworld", [1, 64, 2]), None);
        for _ in 0..50 {
            let r = state.next_unit_f64();
            assert!((0.0..1.0).contains(&r));
        }
    }

    #[test]
    fn block_entity_defaults_to_item_trophy_nbt() {
        let data = TrophyData::default_item();
        let wrapped = game::encode_block_entity_nbt(&data);
        let decoded = game::decode_block_entity_nbt(&wrapped);
        assert_eq!(decoded.trophy_type, TrophyType::Item);
        assert_eq!(decoded.base_block, rules::DEFAULT_BASE_BLOCK);
        assert_eq!(decoded.scale, 1.0);
        let patch = game::trophy_component_patch(&data);
        assert!(patch.get(&"minecraft:custom_data".into()).is_some());
    }
}
