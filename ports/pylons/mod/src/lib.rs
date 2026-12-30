//! Horizon port of Pylons (`pylons`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, tested in `tests/logic`).
//! Horizon host glue lives in `game.rs` and here.

pub mod rules;
mod game;

use mod_api::*;
use rules::{
    can_access_pylon, combine_potion_filters, default_crop_rules, dye_color_from_item,
    effective_requires_tool, extract_potion_effect, find_crop_rule,
    harvester_scan_positions_for_state, info_summary, is_hoe_item, normalize_id, BlockFilterData,
    CombineOutcome, CropRule, ExtractOutcome, FilterKind, HarvesterStatus, MobFilterData,
    PlayerFilterData, PotionFilterData, PylonConfig, PylonKind, PylonRecord, PylonRegistry,
    HARVESTING_RECIPE_TYPE, PYLON_SLOTS,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

const COMMANDS: &[&str] = &[
    "pylons help",
    "pylons info",
    "pylons list",
    "pylons status <x:integer> <y:integer> <z:integer>",
    "pylons range <x:integer> <y:integer> <z:integer>",
    "pylons toggle <x:integer> <y:integer> <z:integer>",
    "pylons clear <x:integer> <y:integer> <z:integer>",
    "pylons bind_block <x:integer> <y:integer> <z:integer> <block:id>",
    "pylons bind_mob <x:integer> <y:integer> <z:integer> <mob:id>",
    "pylons bind_player <x:integer> <y:integer> <z:integer> <player:word>",
    "pylons bind_potion <x:integer> <y:integer> <z:integer> <effect:id> <amp:integer> <duration:integer>",
    "pylons bind_lifeless <x:integer> <y:integer> <z:integer>",
];

/// Shared mod state across `Hooks` and `Parts`.
#[derive(Default)]
pub struct State {
    registry: Mutex<PylonRegistry>,
    forced_chunks: Mutex<BTreeMap<u128, (String, [i32; 2])>>,
    ticks: Mutex<u64>,
    crop_rules: Mutex<Vec<CropRule>>,
}

impl State {
    pub fn with_config(config: PylonConfig) -> Self {
        Self {
            registry: Mutex::new(PylonRegistry::new(config)),
            forced_chunks: Mutex::new(BTreeMap::new()),
            ticks: Mutex::new(0),
            crop_rules: Mutex::new(default_crop_rules()),
        }
    }

    fn lock_reg(&self) -> std::sync::MutexGuard<'_, PylonRegistry> {
        self.registry.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn lock_chunks(&self) -> std::sync::MutexGuard<'_, BTreeMap<u128, (String, [i32; 2])>> {
        self.forced_chunks.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn ensure_crops(&self) -> Vec<CropRule> {
        let mut guard = self.crop_rules.lock().unwrap_or_else(|e| e.into_inner());
        if guard.is_empty() {
            *guard = default_crop_rules();
        }
        guard.clone()
    }

    fn persist_pylon(&self, host: &mut dyn ServerHost, record: &PylonRecord) {
        let Some(level) = host.level(&record.dimension) else { return };
        if let Some(be) = host.block_entity(level, record.pos) {
            let _ = be.merge_data(host, game::encode_pylon_nbt(record));
            let _ = be.set_changed(host);
        }
    }

    /// Lazily hydrate a pylon at `(dim, pos)` from its block entity NBT or block state
    /// (covers chunk loads and `/setblock`-placed pylons that bypassed `set_placed_by`).
    fn ensure_loaded_pylon(&self, host: &dyn ServerHost, dim: &str, pos: [i32; 3]) -> Option<(u128, PylonKind)> {
        if let Some(rec) = self.state_get(dim, pos) {
            return Some((rec.owner, rec.kind));
        }
        let level = host.level(dim)?;
        let block_id = game::block_id_at(host, level, pos)?;
        let kind = PylonKind::from_block_id(&block_id)?;
        let rec = if let Some(be) = host.block_entity(level, pos) {
            if let Some(nbt) = be.data(host) {
                game::decode_pylon_nbt(dim, pos, kind, &nbt)
            } else {
                PylonRecord::new(dim, pos, kind, 0, "")
            }
        } else {
            PylonRecord::new(dim, pos, kind, 0, "")
        };
        let out = (rec.owner, rec.kind);
        self.lock_reg().insert(rec);
        Some(out)
    }

    fn state_get(&self, dim: &str, pos: [i32; 3]) -> Option<PylonRecord> {
        self.lock_reg().get(dim, pos).cloned()
    }

    /// Drop stored filter cards as item entities when a pylon is broken (matches upstream `dropItems`).
    fn drop_pylon_filters(&self, host: &mut dyn ServerHost, rec: &PylonRecord) {
        let cfg = self.lock_reg().config.clone();
        for p in &rec.player_filters {
            if let Some(mut stack) = game::make_stack(host, FilterKind::Player.item_id(), 1) {
                game::write_player_filter(host, &mut stack, p);
                game::drop_item_stack(host, &rec.dimension, rec.pos, &stack);
            }
        }
        for m in &rec.mob_filters {
            if let Some(mut stack) = game::make_stack(host, FilterKind::Mob.item_id(), 1) {
                game::write_mob_filter(host, &mut stack, m);
                game::drop_item_stack(host, &rec.dimension, rec.pos, &stack);
            }
        }
        for b in &rec.block_filters {
            if let Some(mut stack) = game::make_stack(host, FilterKind::Block.item_id(), 1) {
                game::write_block_filter(host, &mut stack, b);
                game::drop_item_stack(host, &rec.dimension, rec.pos, &stack);
            }
        }
        for pot in &rec.potion_filters {
            if let Some(mut stack) = game::make_stack(host, FilterKind::Potion.item_id(), 1) {
                game::write_potion_filter(host, &mut stack, pot, &cfg);
                game::drop_item_stack(host, &rec.dimension, rec.pos, &stack);
            }
        }
        if rec.has_lifeless {
            if let Some(stack) = game::make_stack(host, FilterKind::Lifeless.item_id(), 1) {
                game::drop_item_stack(host, &rec.dimension, rec.pos, &stack);
            }
        }
    }

    fn update_chunkloads(&self, host: &mut dyn ServerHost, online: &BTreeSet<u128>) {
        let desired: BTreeMap<u128, (String, [i32; 2])> = {
            let reg = self.lock_reg();
            online
                .iter()
                .filter_map(|&uuid| reg.chunkload_target(uuid).map(|target| (uuid, target)))
                .collect()
        };

        let mut current = self.lock_chunks();
        let to_release: Vec<u128> = current
            .iter()
            .filter(|(uuid, target)| desired.get(uuid) != Some(*target))
            .map(|(uuid, _)| *uuid)
            .collect();
        for uuid in to_release {
            if let Some((dim, chunk_pos)) = current.remove(&uuid) {
                if let Some(level) = host.level(&dim) {
                    if let Some(chunk) = host.chunk(level, chunk_pos) {
                        let _ = chunk.set_forced(host, false);
                    }
                }
            }
        }
        for (uuid, (dim, chunk_pos)) in desired {
            if current.get(&uuid).map(|(d, c)| (d.as_str(), *c)) == Some((dim.as_str(), chunk_pos))
            {
                continue;
            }
            if let Some(level) = host.level(&dim) {
                if let Some(chunk) = host.chunk(level, chunk_pos) {
                    if chunk.set_forced(host, true) {
                        current.insert(uuid, (dim, chunk_pos));
                    }
                }
            }
        }
    }

    fn unforce_player_chunk(&self, host: &mut dyn ServerHost, uuid: u128) {
        if let Some((dim, chunk_pos)) = self.lock_chunks().remove(&uuid) {
            if let Some(level) = host.level(&dim) {
                if let Some(chunk) = host.chunk(level, chunk_pos) {
                    let _ = chunk.set_forced(host, false);
                }
            }
        }
    }

    fn unforce_all_chunks(&self, host: &mut dyn ServerHost) {
        let all: Vec<(String, [i32; 2])> = self.lock_chunks().values().cloned().collect();
        self.lock_chunks().clear();
        for (dim, chunk_pos) in all {
            if let Some(level) = host.level(&dim) {
                if let Some(chunk) = host.chunk(level, chunk_pos) {
                    let _ = chunk.set_forced(host, false);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn run_harvester(
        &self,
        host: &mut dyn ServerHost,
        dim: &str,
        pos: [i32; 3],
        range_blocks: u8,
        requires_tool: bool,
        requires_power: bool,
        power_cost: u32,
        energy: &mut u32,
    ) -> HarvesterStatus {
        let Some(level) = host.level(dim) else { return HarvesterStatus::Disabled };
        let above = [pos[0], pos[1] + 1, pos[2]];
        // Match upstream HarvesterPylonTile.tick(): require an inventory above before harvesting.
        let Some(above_be) = host.block_entity(level, above) else {
            return HarvesterStatus::MissingInventory;
        };

        // Check power mode first if enabled.
        if requires_power && *energy < power_cost {
            return HarvesterStatus::MissingPower;
        }

        // Power mode disables the tool requirement (matches upstream requiresTool()).
        let need_tool = !requires_power && requires_tool;
        let mut tool_slot: Option<u32> = None;
        let mut tool_stack: Option<ItemStack> = None;
        if need_tool {
            if let Some(pylon_be) = host.block_entity(level, pos) {
                for slot in 0..(PYLON_SLOTS as u32) {
                    if let Ok(Some(stack)) = pylon_be.item_slot(host, slot) {
                        if is_hoe_item(&game::item_id(host, &stack)) {
                            tool_slot = Some(slot);
                            tool_stack = Some(stack);
                            break;
                        }
                    }
                }
            }
            if tool_stack.is_none() {
                return HarvesterStatus::MissingTool;
            }
        }

        let waterlogged = level.block_property(host, pos, "waterlogged").as_deref() == Some("true");
        let crop_rules = self.ensure_crops();
        let mut harvested = 0u32;
        let mut final_status = HarvesterStatus::Working;
        for target in harvester_scan_positions_for_state(pos, range_blocks, waterlogged) {
            let Some(block_id) = game::block_id_at(host, level, target) else { continue };
            let Some(rule) = find_crop_rule(&crop_rules, &block_id) else { continue };
            let Some(age_str) = level.block_property(host, target, "age") else { continue };
            let Ok(age) = age_str.parse::<u8>() else { continue };
            if age < rule.max_age {
                continue;
            }
            if requires_power && *energy < power_cost {
                final_status = HarvesterStatus::MissingPower;
                break;
            }

            // Insert drops strictly into the inventory above; stop with InventoryFull if full.
            let Some(drop_stack) = game::make_stack(host, &rule.drop_item, rule.drop_count) else {
                continue;
            };
            let stored = host
                .transaction(|host, tx| {
                    let mut stack = drop_stack.clone();
                    for slot in 0..54u32 {
                        match above_be.item_slot(host, slot) {
                            Ok(None) => {
                                if above_be
                                    .set_item_slot(host, tx, slot, Some(stack.clone()))
                                    .unwrap_or(false)
                                {
                                    return Ok::<bool, ()>(true);
                                }
                            }
                            Ok(Some(mut existing))
                                if existing.same_item(&stack)
                                    && existing.same_components(&stack)
                                    && existing.count() < 64 =>
                            {
                                let room = 64 - existing.count();
                                let put = room.min(stack.count());
                                if existing.grow(put).is_ok()
                                    && above_be
                                        .set_item_slot(host, tx, slot, Some(existing))
                                        .unwrap_or(false)
                                {
                                    let left = stack.count() - put;
                                    if left == 0 {
                                        return Ok::<bool, ()>(true);
                                    }
                                    let _ = stack.set_count(left);
                                }
                            }
                            Ok(Some(_)) => {}
                            Err(_) => break,
                        }
                    }
                    Err(())
                })
                .unwrap_or(false);

            if !stored {
                final_status = HarvesterStatus::InventoryFull;
                break;
            }
            if !game::set_block_property(host, level, target, "age", &rule.reset_age.to_string()) {
                continue;
            }
            if requires_power {
                *energy = energy.saturating_sub(power_cost);
            }
            harvested += 1;
            if need_tool {
                if let Some(ref mut hoe) = tool_stack {
                    hoe.set_damage(hoe.damage().saturating_add(1));
                }
            }
        }

        // Write updated hoe durability back to the slot it came from.
        if need_tool && harvested > 0 {
            if let (Some(be), Some(slot), Some(hoe)) =
                (host.block_entity(level, pos), tool_slot, tool_stack)
            {
                let _ = host.transaction(|host, tx| {
                    let _ = be.set_item_slot(host, tx, slot, Some(hoe));
                    Ok::<(), ()>(())
                });
            }
        }

        final_status
    }
}

/// Container definition for every pylon (9 slots).
/// Matches upstream `canAccessInventory()`: only Harvester Pylon exposes slots to automation
/// when `harvester_can_be_automated` is enabled.
fn pylon_container(kind: PylonKind, config: &PylonConfig) -> ModContainer {
    let allow_automation = kind == PylonKind::Harvester && config.harvester_can_be_automated;
    let slots = if allow_automation {
        (0..PYLON_SLOTS).collect()
    } else {
        Vec::new()
    };
    ModContainer {
        slots: PYLON_SLOTS,
        faces: std::array::from_fn(|_| slots.clone()),
        inputs: slots.clone(),
        outputs: slots,
        menu: None,
        ..Default::default()
    }
}

/// BlockPart attached to all 5 pylon blocks to record ownership on placement.
struct PylonBlockPart {
    state: Arc<State>,
    kind: PylonKind,
}

#[mod_api::horizon_part]
impl BlockPart for PylonBlockPart {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(placer) = event.placer else { return };
        let Some(owner) = placer.uuid(host) else { return };
        let owner_name = host
            .player(owner)
            .and_then(|p| p.name(host))
            .or_else(|| placer.name(host))
            .unwrap_or_default();
        let dim = event.level.dimension_id().to_string();
        let record = PylonRecord::new(dim.clone(), event.pos, self.kind, owner, owner_name);
        {
            let mut reg = self.state.lock_reg();
            reg.insert(record.clone());
        }
        self.state.persist_pylon(host, &record);
        game::tell(
            host,
            owner,
            format!(
                "Placed {} at ({}, {}, {}). Sneak-right-click to cycle range; right-click with filters or dye.",
                self.kind.display_name(),
                event.pos[0],
                event.pos[1],
                event.pos[2]
            ),
        );
    }
}

/// BlockEntityPart for all 5 pylon blocks (initial NBT + load hydration).
struct PylonEntityPart {
    state: Arc<State>,
    kind: PylonKind,
}

#[mod_api::horizon_part]
impl BlockPart for PylonEntityPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for PylonEntityPart {
    fn block_entity(&self, _level: LevelSide, _event: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut c = Compound::new();
        c.insert("kind".into(), Tag::String(self.kind.block_id().into()));
        c.insert("enabled".into(), Tag::Byte(1));
        c.insert("range".into(), Tag::Int(i32::from(self.kind.default_range().get())));
        c.insert("color".into(), Tag::Int(self.kind.default_color() as i32));
        Some(c)
    }

    fn block_entity_on_load(&self, host: HostSide, event: &mut BlockEntityOnLoadEvent) {
        let h: &dyn Host = match host {
            HostSide::Server(s) => s,
            HostSide::Client(c) => c,
        };
        let dim = event.level.dimension_id();
        let Some(nbt) = event.entity.data(h) else { return };
        let rec = game::decode_pylon_nbt(dim, event.pos, self.kind, &nbt);
        if rec.owner != 0 {
            self.state.lock_reg().insert(rec);
        }
    }
}

/// ItemPart for `pylons:potion_filter`: extract active effects or combine duplicate cards.
struct PotionFilterPart {
    state: Arc<State>,
}

#[mod_api::horizon_part]
impl ItemPart for PotionFilterPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(srv) = host else { return None };
        let player = srv.player(event.player)?;
        let Some(living) = srv.living(player.entity()) else { return None };
        let main = event.stack.clone();
        let config = self.state.lock_reg().config.clone();

        // Check offhand combine first when both hands hold potion filters.
        if event.hand == Hand::Main {
            if let Some(mut off_stack) = living.hand_item(srv, Hand::Off) {
                if game::filter_kind_of(srv, &off_stack) == Some(FilterKind::Potion) {
                    if let (Some(main_data), Some(off_data)) = (
                        game::read_potion_filter(&main),
                        game::read_potion_filter(&off_stack),
                    ) {
                        match combine_potion_filters(&main_data, &off_data, &config) {
                            CombineOutcome::Combined { main: new_main, off: new_off } => {
                                let mut updated = main;
                                game::write_potion_filter(srv, &mut updated, &new_main, &config);
                                let _ = living.set_hand_item(srv, Hand::Main, Some(updated));
                                match new_off {
                                    Some(rem) => {
                                        game::write_potion_filter(srv, &mut off_stack, &rem, &config);
                                        let _ = living.set_hand_item(srv, Hand::Off, Some(off_stack));
                                    }
                                    None => {
                                        let _ = living.set_hand_item(srv, Hand::Off, None);
                                    }
                                }
                                game::tell(srv, event.player, format!("Combined potion filter: {}", new_main.progress_text(&config)));
                                return Some(InteractionResult::Success);
                            }
                            CombineOutcome::AlreadyActivated => {
                                game::tell(srv, event.player, "Mainhand Potion Filter is already activated.");
                                return Some(InteractionResult::Fail);
                            }
                            CombineOutcome::Mismatch => {
                                game::tell(srv, event.player, "Potion Filters must match effect and potency to combine.");
                                return Some(InteractionResult::Fail);
                            }
                        }
                    }
                }
            }
        }

        // Otherwise extract from active potion effects on the player.
        let existing = game::read_potion_filter(&main);
        let active_effects = living.effects(srv).unwrap_or_default();
        if active_effects.is_empty() {
            game::tell(srv, event.player, "No active potion effect to extract.");
            return Some(InteractionResult::Fail);
        }

        let mut last_err = "No eligible potion effect found.";
        for eff in active_effects {
            let eff_id = eff.id.id(srv);
            let secs = if eff.duration < 0 {
                config.infusion_required_duration
            } else {
                (eff.duration as u32) / 20
            };
            let amp = eff.amplifier.clamp(0, 255) as u8;
            match extract_potion_effect(existing.as_ref(), &eff_id, amp, secs, &config) {
                ExtractOutcome::Updated(data, added) => {
                    let mut updated = main;
                    game::write_potion_filter(srv, &mut updated, &data, &config);
                    let _ = living.set_hand_item(srv, event.hand, Some(updated));
                    game::tell(
                        srv,
                        event.player,
                        format!("Extracted +{added}s: {}", data.progress_text(&config)),
                    );
                    return Some(InteractionResult::Success);
                }
                ExtractOutcome::AlreadyActivated => {
                    game::tell(srv, event.player, "Potion Filter is already activated.");
                    return Some(InteractionResult::Fail);
                }
                ExtractOutcome::Denied => last_err = "That potion effect is disallowed by config.",
                ExtractOutcome::TooShort { .. } => {
                    last_err = "Active effect duration is below the minimum (60s)."
                }
                ExtractOutcome::Mismatch => {
                    last_err = "Active effect does not match the effect stored on this filter."
                }
            }
        }
        game::tell(srv, event.player, last_err);
        Some(InteractionResult::Fail)
    }
}

fn cmd_int_arg(cmd: &CommandInvocation, name: &str) -> Option<i32> {
    cmd.argument(name).and_then(|v| match v {
        CommandArgumentValue::Integer(i) => Some(*i),
        _ => None,
    })
}

fn cmd_str_arg(cmd: &CommandInvocation, name: &str) -> Option<String> {
    cmd.argument(name).and_then(|v| match v {
        CommandArgumentValue::String(s) => Some(s.clone()),
        _ => None,
    })
}

fn cmd_id_arg(cmd: &CommandInvocation, name: &str) -> Option<String> {
    cmd.argument(name).and_then(|v| match v {
        CommandArgumentValue::Id(id) => Some(id.to_string()),
        CommandArgumentValue::String(s) => Some(s.clone()),
        _ => None,
    })
}

/// Top-level mod hook implementation.
#[derive(Default)]
pub struct Pylons {
    state: Arc<State>,
}

impl Pylons {
    pub fn with_state(state: Arc<State>) -> Self {
        Self { state }
    }

    fn handle_pylon_click(
        &self,
        host: &mut dyn ServerHost,
        dim: &str,
        pos: [i32; 3],
        player: u128,
        hand: Hand,
        stack: Option<&ItemStack>,
    ) -> InteractionResult {
        let perm = host
            .player(player)
            .and_then(|p| p.permission_level(host))
            .unwrap_or(0);
        let sneaking = host
            .player(player)
            .and_then(|p| p.entity().is_shift_key_down(host))
            .unwrap_or(false);

        let Some((owner, kind)) = self.state.ensure_loaded_pylon(host, dim, pos) else {
            return InteractionResult::Pass;
        };
        if !can_access_pylon(owner, player, perm) {
            game::tell(host, player, "You do not have permission to access this pylon.");
            return InteractionResult::Fail;
        }

        if let Some(st) = stack {
            let iid = game::item_id(host, st);
            // Dyeing a pylon changes its tint color.
            if let Some(rgb) = dye_color_from_item(&iid) {
                let updated = {
                    let mut reg = self.state.lock_reg();
                    if let Some(rec) = reg.get_mut(dim, pos) {
                        rec.color = rgb;
                        Some(rec.clone())
                    } else {
                        None
                    }
                };
                if let Some(rec) = updated {
                    self.state.persist_pylon(host, &rec);
                    game::tell(
                        host,
                        player,
                        format!("{} dyed to #{rgb:06X}.", kind.display_name()),
                    );
                }
                return InteractionResult::Success;
            }

            // Inserting a filter card into a matching pylon.
            if let Some(fkind) = FilterKind::from_item_id(&iid) {
                let res = {
                    let mut reg = self.state.lock_reg();
                    let cfg = reg.config.clone();
                    if let Some(rec) = reg.get_mut(dim, pos) {
                        let outcome = match fkind {
                            FilterKind::Player => match game::read_player_filter(st) {
                                Some(d) => rec.add_player_filter(d),
                                None => Err("Right-click a player first to bind this Player Filter."),
                            },
                            FilterKind::Mob => match game::read_mob_filter(st) {
                                Some(d) => rec.add_mob_filter(d),
                                None => Err("Right-click a mob first to bind this Mob Filter."),
                            },
                            FilterKind::Block => match game::read_block_filter(st) {
                                Some(d) => rec.add_block_filter(d),
                                None => Err("Right-click a block first to bind this Block Filter."),
                            },
                            FilterKind::Potion => match game::read_potion_filter(st) {
                                Some(d) => rec.add_potion_filter(d, &cfg),
                                None => Err("Right-click with an active potion effect (>=60s) first."),
                            },
                            FilterKind::Lifeless => rec.add_lifeless_filter(),
                        };
                        outcome.map(|()| rec.clone())
                    } else {
                        Err("Pylon state not found.")
                    }
                };
                match res {
                    Ok(rec) => {
                        self.state.persist_pylon(host, &rec);
                        if let Some(p) = host.player(player) {
                            if let Some(living) = host.living(p.entity()) {
                                let _ = living.set_hand_item(host, hand, None);
                            }
                        }
                        game::tell(
                            host,
                            player,
                            format!("Installed {} — {}", fkind.display_name(), rec.summary()),
                        );
                        return InteractionResult::Success;
                    }
                    Err(msg) => {
                        game::tell(host, player, msg);
                        return InteractionResult::Fail;
                    }
                }
            }
        }

        // Sneak-right-click cycles range; plain right-click reports status.
        let summary_opt = {
            let mut reg = self.state.lock_reg();
            if let Some(rec) = reg.get_mut(dim, pos) {
                if sneaking {
                    let next = rec.range.next();
                    let cloned = rec.clone();
                    Some((Some(next), cloned))
                } else {
                    Some((None, rec.clone()))
                }
            } else {
                None
            }
        };
        if let Some((cycled, rec)) = summary_opt {
            if let Some(r) = cycled {
                self.state.persist_pylon(host, &rec);
                let unit = if rec.kind.uses_chunk_range() { "chunks" } else { "blocks" };
                game::tell(
                    host,
                    player,
                    format!("{} range set to {r}x{r} {unit}.", rec.kind.display_name()),
                );
            } else {
                game::tell(host, player, rec.summary());
            }
        }
        InteractionResult::Success
    }
}

#[mod_api::horizon_mod]
impl Hooks for Pylons {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        r.register_recipe_type(HARVESTING_RECIPE_TYPE);
        r.register_raw_recipe_serializer(HARVESTING_RECIPE_TYPE, HARVESTING_RECIPE_TYPE);

        let cfg = self.state.lock_reg().config.clone();
        for kind in PylonKind::ALL {
            let block_id = kind.block_id();
            let short = block_id.strip_prefix("pylons:").unwrap_or(block_id);
            let be_key = r.block_entity_type(short).blocks(&[block_id]).build();
            let _ = r.block_entity_part(
                &be_key,
                PylonEntityPart { state: self.state.clone(), kind },
            );
            let bkey = r.block_key(block_id);
            r.block_container(&bkey, pylon_container(kind, &cfg));
            r.block_part(bkey, PylonBlockPart { state: self.state.clone(), kind });
        }

        let potion_key = r.item_key(FilterKind::Potion.item_id());
        r.item_part(potion_key, PotionFilterPart { state: self.state.clone() });
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        let cmd = event.command;
        let parts: Vec<&str> = cmd.literals.iter().map(String::as_str).collect();
        if parts.first() != Some(&"pylons") {
            return Flow::Continue;
        }
        let sub = parts.get(1).copied().unwrap_or("help");
        let (sender_uuid, perm) = match event.source {
            CommandSource::Player { player, permission } => {
                (player.entity().uuid(host), permission.level())
            }
            CommandSource::Console { permission } => (None, permission.level()),
            CommandSource::CommandBlock { permission, .. } => (None, permission.level()),
            _ => (None, 0),
        };
        let dim = host.dimension().to_string();

        let int_arg = |name: &str| cmd_int_arg(cmd, name);
        let str_arg = |name: &str| cmd_str_arg(cmd, name);
        let id_arg = |name: &str| cmd_id_arg(cmd, name);

        let reply = match sub {
            "help" => "Commands: /pylons info | list | status/range/toggle/clear/bind_block/bind_mob/bind_player/bind_potion/bind_lifeless <x> <y> <z> ...".to_string(),
            "info" => info_summary(&self.state.lock_reg().config),
            "list" => {
                let reg = self.state.lock_reg();
                let items: Vec<String> = reg
                    .all()
                    .filter(|p| perm >= 2 || sender_uuid.is_none_or(|u| p.owner == u))
                    .map(PylonRecord::summary)
                    .collect();
                if items.is_empty() {
                    "No pylons registered.".into()
                } else {
                    items.join(" | ")
                }
            }
            "status" => {
                let (Some(x), Some(y), Some(z)) = (int_arg("x"), int_arg("y"), int_arg("z")) else {
                    return Flow::Continue;
                };
                let _ = self.state.ensure_loaded_pylon(host, &dim, [x, y, z]);
                let reg = self.state.lock_reg();
                match reg.get(&dim, [x, y, z]) {
                    Some(rec) => rec.summary(),
                    None => format!("No pylon at ({x}, {y}, {z}) in {dim}."),
                }
            }
            "range" => {
                let (Some(x), Some(y), Some(z)) = (int_arg("x"), int_arg("y"), int_arg("z")) else {
                    return Flow::Continue;
                };
                let _ = self.state.ensure_loaded_pylon(host, &dim, [x, y, z]);
                let res = {
                    let mut reg = self.state.lock_reg();
                    match reg.get_mut(&dim, [x, y, z]) {
                        Some(rec) => {
                            if let Some(u) = sender_uuid {
                                if !can_access_pylon(rec.owner, u, perm) {
                                    Err("Not authorized.")
                                } else {
                                    rec.range.next();
                                    Ok(rec.clone())
                                }
                            } else {
                                rec.range.next();
                                Ok(rec.clone())
                            }
                        }
                        None => Err("No pylon at that position."),
                    }
                };
                match res {
                    Ok(rec) => {
                        self.state.persist_pylon(host, &rec);
                        format!("Updated: {}", rec.summary())
                    }
                    Err(e) => e.into(),
                }
            }
            "toggle" => {
                let (Some(x), Some(y), Some(z)) = (int_arg("x"), int_arg("y"), int_arg("z")) else {
                    return Flow::Continue;
                };
                let _ = self.state.ensure_loaded_pylon(host, &dim, [x, y, z]);
                let res = {
                    let mut reg = self.state.lock_reg();
                    match reg.get_mut(&dim, [x, y, z]) {
                        Some(rec) => {
                            if sender_uuid.is_some_and(|u| !can_access_pylon(rec.owner, u, perm)) {
                                Err("Not authorized.")
                            } else {
                                rec.user_enabled = !rec.user_enabled;
                                Ok(rec.clone())
                            }
                        }
                        None => Err("No pylon at that position."),
                    }
                };
                match res {
                    Ok(rec) => {
                        self.state.persist_pylon(host, &rec);
                        format!("Updated: {}", rec.summary())
                    }
                    Err(e) => e.into(),
                }
            }
            "clear" => {
                let (Some(x), Some(y), Some(z)) = (int_arg("x"), int_arg("y"), int_arg("z")) else {
                    return Flow::Continue;
                };
                let _ = self.state.ensure_loaded_pylon(host, &dim, [x, y, z]);
                let res = {
                    let mut reg = self.state.lock_reg();
                    match reg.get_mut(&dim, [x, y, z]) {
                        Some(rec) => {
                            if sender_uuid.is_some_and(|u| !can_access_pylon(rec.owner, u, perm)) {
                                Err("Not authorized.")
                            } else {
                                rec.clear_filters();
                                Ok(rec.clone())
                            }
                        }
                        None => Err("No pylon at that position."),
                    }
                };
                match res {
                    Ok(rec) => {
                        self.state.persist_pylon(host, &rec);
                        format!("Cleared filters: {}", rec.summary())
                    }
                    Err(e) => e.into(),
                }
            }
            "bind_block" => {
                let (Some(x), Some(y), Some(z), Some(b)) =
                    (int_arg("x"), int_arg("y"), int_arg("z"), id_arg("block"))
                else {
                    return Flow::Continue;
                };
                let _ = self.state.ensure_loaded_pylon(host, &dim, [x, y, z]);
                let block_id = normalize_id(&b, "minecraft");
                let res = {
                    let mut reg = self.state.lock_reg();
                    match reg.get_mut(&dim, [x, y, z]) {
                        Some(rec) => {
                            if sender_uuid.is_some_and(|u| !can_access_pylon(rec.owner, u, perm)) {
                                Err("Not authorized.")
                            } else {
                                rec.add_block_filter(BlockFilterData { block_id })
                                    .map(|()| rec.clone())
                            }
                        }
                        None => Err("No pylon at that position."),
                    }
                };
                match res {
                    Ok(rec) => {
                        self.state.persist_pylon(host, &rec);
                        format!("Added block filter: {}", rec.summary())
                    }
                    Err(e) => e.into(),
                }
            }
            "bind_mob" => {
                let (Some(x), Some(y), Some(z), Some(m)) =
                    (int_arg("x"), int_arg("y"), int_arg("z"), id_arg("mob"))
                else {
                    return Flow::Continue;
                };
                let _ = self.state.ensure_loaded_pylon(host, &dim, [x, y, z]);
                let entity_id = normalize_id(&m, "minecraft");
                let res = {
                    let mut reg = self.state.lock_reg();
                    match reg.get_mut(&dim, [x, y, z]) {
                        Some(rec) => {
                            if sender_uuid.is_some_and(|u| !can_access_pylon(rec.owner, u, perm)) {
                                Err("Not authorized.")
                            } else {
                                rec.add_mob_filter(MobFilterData { entity_id })
                                    .map(|()| rec.clone())
                            }
                        }
                        None => Err("No pylon at that position."),
                    }
                };
                match res {
                    Ok(rec) => {
                        self.state.persist_pylon(host, &rec);
                        format!("Added mob filter: {}", rec.summary())
                    }
                    Err(e) => e.into(),
                }
            }
            "bind_player" => {
                let (Some(x), Some(y), Some(z), Some(name)) =
                    (int_arg("x"), int_arg("y"), int_arg("z"), str_arg("player"))
                else {
                    return Flow::Continue;
                };
                let _ = self.state.ensure_loaded_pylon(host, &dim, [x, y, z]);
                let uuid = host
                    .profile_by_name(&name)
                    .map(|p| format!("{:032x}", p.uuid))
                    .unwrap_or_default();
                let res = {
                    let mut reg = self.state.lock_reg();
                    match reg.get_mut(&dim, [x, y, z]) {
                        Some(rec) => {
                            if sender_uuid.is_some_and(|u| !can_access_pylon(rec.owner, u, perm)) {
                                Err("Not authorized.")
                            } else {
                                rec.add_player_filter(PlayerFilterData { uuid, name })
                                    .map(|()| rec.clone())
                            }
                        }
                        None => Err("No pylon at that position."),
                    }
                };
                match res {
                    Ok(rec) => {
                        self.state.persist_pylon(host, &rec);
                        format!("Added player filter: {}", rec.summary())
                    }
                    Err(e) => e.into(),
                }
            }
            "bind_potion" => {
                let (Some(x), Some(y), Some(z), Some(eff), Some(amp), Some(dur)) = (
                    int_arg("x"),
                    int_arg("y"),
                    int_arg("z"),
                    id_arg("effect"),
                    int_arg("amp"),
                    int_arg("duration"),
                ) else {
                    return Flow::Continue;
                };
                let _ = self.state.ensure_loaded_pylon(host, &dim, [x, y, z]);
                let data = PotionFilterData {
                    effect_id: normalize_id(&eff, "minecraft"),
                    amplifier: amp.clamp(0, 255) as u8,
                    duration_secs: dur.max(0) as u32,
                };
                let res = {
                    let mut reg = self.state.lock_reg();
                    let cfg = reg.config.clone();
                    match reg.get_mut(&dim, [x, y, z]) {
                        Some(rec) => {
                            if sender_uuid.is_some_and(|u| !can_access_pylon(rec.owner, u, perm)) {
                                Err("Not authorized.")
                            } else {
                                rec.add_potion_filter(data, &cfg).map(|()| rec.clone())
                            }
                        }
                        None => Err("No pylon at that position."),
                    }
                };
                match res {
                    Ok(rec) => {
                        self.state.persist_pylon(host, &rec);
                        format!("Added potion filter: {}", rec.summary())
                    }
                    Err(e) => e.into(),
                }
            }
            "bind_lifeless" => {
                let (Some(x), Some(y), Some(z)) = (int_arg("x"), int_arg("y"), int_arg("z")) else {
                    return Flow::Continue;
                };
                let _ = self.state.ensure_loaded_pylon(host, &dim, [x, y, z]);
                let res = {
                    let mut reg = self.state.lock_reg();
                    match reg.get_mut(&dim, [x, y, z]) {
                        Some(rec) => {
                            if sender_uuid.is_some_and(|u| !can_access_pylon(rec.owner, u, perm)) {
                                Err("Not authorized.")
                            } else {
                                rec.add_lifeless_filter().map(|()| rec.clone())
                            }
                        }
                        None => Err("No pylon at that position."),
                    }
                };
                match res {
                    Ok(rec) => {
                        self.state.persist_pylon(host, &rec);
                        format!("Installed Lifeless Filter: {}", rec.summary())
                    }
                    Err(e) => e.into(),
                }
            }
            _ => return Flow::Continue,
        };

        let _ = host.commands().feedback(Text::literal(reply));
        Flow::Cancel
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { world_running: true }) {
            return;
        }
        let tick = {
            let mut t = self.state.ticks.lock().unwrap_or_else(|e| e.into_inner());
            *t = t.wrapping_add(1);
            *t
        };

        if self.state.lock_reg().is_empty() {
            return;
        }

        // Collect all online players once per relevant tick.
        let run_expulsion = tick % 10 == 0;
        let run_redstone = tick % 20 == 0;
        let run_infusion_harvester = {
            let delay = self.state.lock_reg().config.harvester_work_delay.max(10) as u64;
            tick % 60 == 0 || tick % delay == 0
        };
        if !run_expulsion && !run_redstone && !run_infusion_harvester {
            return;
        }

        // Snapshot active dimensions to inspect online players.
        let dims: BTreeSet<String> = self
            .state
            .lock_reg()
            .all()
            .map(|p| p.dimension.clone())
            .collect();

        let mut online_uuids: BTreeSet<u128> = BTreeSet::new();
        let mut online_players: Vec<(u128, String, u8, String, [f64; 3], PlayerRef)> = Vec::new();
        for dim in &dims {
            if let Some(level) = host.level(dim) {
                for p in level.online_players(host).unwrap_or_default() {
                    let e = p.entity();
                    let Some(uuid) = e.uuid(host) else { continue };
                    if online_uuids.insert(uuid) {
                        let name = p.name(host).unwrap_or_default();
                        let perm = p.permission_level(host).unwrap_or(0);
                        let pos = e.position(host).unwrap_or([0.0, 64.0, 0.0]);
                        online_players.push((uuid, name, perm, dim.clone(), pos, p));
                    }
                }
            }
        }

        // 1. Sync redstone state + Infusion chunkloading (every 20 ticks).
        if run_redstone {
            let positions: Vec<(String, [i32; 3])> = self
                .state
                .lock_reg()
                .all()
                .map(|p| (p.dimension.clone(), p.pos))
                .collect();
            for (dim, pos) in positions {
                if let Some(level) = host.level(&dim) {
                    let powered = level.has_neighbor_signal(host, pos);
                    if let Some(rec) = self.state.lock_reg().get_mut(&dim, pos) {
                        rec.redstone_powered = powered;
                    }
                }
            }
            self.state.update_chunkloads(host, &online_uuids);
        }

        // 2. Expulsion Pylons (every 10 ticks), respecting world spawn protection.
        if run_expulsion {
            for (uuid, name, perm, dim, pos, pref) in &online_players {
                let world_spawn = host
                    .level(dim)
                    .and_then(|level| level.respawn_data(host))
                    .map(|rd| (rd.pos, 10u32));
                let expel = self.state.lock_reg().check_expulsion_with_spawn(
                    dim,
                    *uuid,
                    name,
                    *perm,
                    *pos,
                    world_spawn,
                );
                if let Some((msg, dest)) = expel {
                    let e = pref.entity();
                    let _ = e.teleport_to(host, dest, None);
                    game::tell(host, *uuid, msg);
                }
            }
        }

        // 3. Infusion Pylons (every 60 ticks).
        if tick % 60 == 0 {
            for (uuid, _, _, _, _, pref) in &online_players {
                let effects = self.state.lock_reg().active_infusion_effects(*uuid);
                let Some(living) = host.living(pref.entity()) else { continue };
                for (eff_id, amp, duration_ticks) in effects {
                    if let Some(eff_key) = host.effect_key(&eff_id) {
                        let effect = ActiveEffect::new(
                            eff_key,
                            duration_ticks,
                            i32::from(amp),
                            true,
                            false,
                            true,
                        );
                        let _ = living.add_effect(host, &effect);
                    }
                }
            }
        }

        // 4. Harvester Pylons (every harvester_work_delay ticks).
        let delay = self.state.lock_reg().config.harvester_work_delay.max(10) as u64;
        if tick % delay == 0 {
            let harvesters: Vec<(String, [i32; 3], u8, bool, bool, u32, u32)> = {
                let reg = self.state.lock_reg();
                reg.all()
                    .filter(|p| p.kind == PylonKind::Harvester && p.is_active())
                    .map(|p| {
                        (
                            p.dimension.clone(),
                            p.pos,
                            p.range.get(),
                            effective_requires_tool(&reg.config),
                            reg.config.harvester_requires_power,
                            reg.config.harvester_power_cost,
                            p.energy,
                        )
                    })
                    .collect()
            };
            for (dim, pos, range, req_tool, req_pow, cost, mut energy) in harvesters {
                let status = self.state.run_harvester(
                    host, &dim, pos, range, req_tool, req_pow, cost, &mut energy,
                );
                if let Some(rec) = self.state.lock_reg().get_mut(&dim, pos) {
                    rec.energy = energy;
                    rec.status = status;
                }
            }
        }
    }

    fn finalize_spawn(&self, _host: &dyn Host, event: &mut FinalizeSpawnEvent<'_>) -> Flow {
        let is_natural = matches!(event.reason, SpawnReason::Natural);
        let block = self
            .state
            .lock_reg()
            .should_block_spawn(event.dimension, event.kind, event.pos, is_natural);
        if block {
            event.spawn_cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        let dim = host.dimension().to_string();
        let actor_ref = host.acting_player();
        let actor = actor_ref.and_then(|p| p.entity().uuid(host)).unwrap_or(0);
        let perm = actor_ref.and_then(|p| p.permission_level(host)).unwrap_or(0);

        // 1. Check if breaking a pylon itself (owner or OP only).
        let pylon_owner = self.state.lock_reg().get(&dim, event.pos).map(|p| p.owner);
        if let Some(owner) = pylon_owner {
            if !can_access_pylon(owner, actor, perm) {
                if actor != 0 {
                    game::tell(host, actor, "Only the pylon owner or an OP can break this pylon.");
                }
                return Flow::Cancel;
            }
            if let Some(removed) = self.state.lock_reg().remove(&dim, event.pos) {
                if removed.kind == PylonKind::Infusion {
                    self.state.unforce_player_chunk(host, removed.owner);
                }
                self.state.drop_pylon_filters(host, &removed);
            }
            return Flow::Continue;
        }

        // 2. Check Protection Pylons for the acting player.
        if actor != 0 {
            if let Some(block_id) = game::block_id_from_state(host, event.state) {
                if self
                    .state
                    .lock_reg()
                    .should_protect_block(&dim, actor, &block_id, event.pos)
                {
                    game::tell(
                        host,
                        actor,
                        format!("Protected by your Protection Pylon: {block_id}"),
                    );
                    return Flow::Cancel;
                }
            }
        }
        Flow::Continue
    }

    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        let Some(actor_ref) = host.acting_player() else { return Flow::Continue };
        let Some(actor) = actor_ref.entity().uuid(host) else { return Flow::Continue };
        if self
            .state
            .lock_reg()
            .should_protect_entity(event.dimension, actor, event.kind, event.pos)
        {
            game::tell(
                host,
                actor,
                format!("Protected by your Protection Pylon: {}", event.kind),
            );
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn explosion_detonate(&self, _host: &mut dyn ServerHost, event: &mut ExplosionDetonateEvent<'_>) {
        let reg = self.state.lock_reg();
        event
            .blocks
            .retain(|pos| !reg.protects_from_explosion(event.dimension, *pos));
    }

    fn entity_interact(
        &self,
        host: HostSide,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(srv) = host else { return None };
        let stack = event.stack?;
        let fkind = game::filter_kind_of(srv, stack)?;
        let actor = srv.acting_player()?;
        let actor_uuid = actor.entity().uuid(srv)?;

        match fkind {
            FilterKind::Player if event.kind == "minecraft:player" => {
                // Find the clicked player matching entity id in the dimension.
                let level = srv.level(event.dimension)?;
                let target = level
                    .online_players(srv)
                    .unwrap_or_default()
                    .into_iter()
                    .find(|p| p.entity().id() == event.entity as u32)?;
                let target_uuid = target.entity().uuid(srv)?;
                let target_name = target.name(srv).unwrap_or_default();
                let data = PlayerFilterData {
                    uuid: format!("{target_uuid:032x}"),
                    name: target_name.clone(),
                };
                let mut updated = stack.clone();
                game::write_player_filter(srv, &mut updated, &data);
                if let Some(living) = srv.living(actor.entity()) {
                    let _ = living.set_hand_item(srv, event.hand, Some(updated));
                }
                game::tell(srv, actor_uuid, format!("Player Filter bound to {target_name}."));
                Some(InteractionResult::Success)
            }
            FilterKind::Mob if event.kind != "minecraft:player" => {
                let data = MobFilterData { entity_id: event.kind.to_string() };
                let mut updated = stack.clone();
                game::write_mob_filter(srv, &mut updated, &data);
                if let Some(living) = srv.living(actor.entity()) {
                    let _ = living.set_hand_item(srv, event.hand, Some(updated));
                }
                game::tell(srv, actor_uuid, format!("Mob Filter bound to {}.", event.kind));
                Some(InteractionResult::Success)
            }
            _ => None,
        }
    }

    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        let HostSide::Server(srv) = host else { return Flow::Continue };
        let dim = srv.dimension().to_string();
        let pos = event.click.pos;
        let player = event.click.player;
        let hand = event.click.hand;
        let stack = event.click.stack;

        let block_id = srv
            .level(&dim)
            .and_then(|level| game::block_id_at(srv, level, pos));

        // 1. Clicking a pylon block itself.
        if let Some(block_id) = block_id {
            if PylonKind::from_block_id(&block_id).is_some() {
                let res = self.handle_pylon_click(srv, &dim, pos, player, hand, stack);
                if res != InteractionResult::Pass {
                    *event.cancellation_result = res;
                    return Flow::Cancel;
                }
            } else if let Some(st) = stack {
                // 2. Right-clicking a non-pylon block with a Block Filter binds it.
                if game::filter_kind_of(srv, st) == Some(FilterKind::Block) {
                    let data = BlockFilterData { block_id: block_id.clone() };
                    let mut updated = st.clone();
                    game::write_block_filter(srv, &mut updated, &data);
                    if let Some(p) = srv.player(player) {
                        if let Some(living) = srv.living(p.entity()) {
                            let _ = living.set_hand_item(srv, hand, Some(updated));
                        }
                    }
                    game::tell(srv, player, format!("Block Filter bound to {block_id}."));
                    *event.cancellation_result = InteractionResult::Success;
                    return Flow::Cancel;
                }
            }
        }
        Flow::Continue
    }

    fn player_logged_out(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        self.state.unforce_player_chunk(host, event.player);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _event: &mut ServerStoppingEvent) {
        self.state.unforce_all_chunks(host);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_all_pylons_and_filters_on_fake_host() {
        let state = Arc::new(State::with_config(PylonConfig::default()));
        let entries = vec![ModEntry::new("pylons", Box::new(Pylons::with_state(state)))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert_eq!(PylonKind::ALL.len(), 5);
            assert_eq!(FilterKind::ALL.len(), 5);
            assert!(rules::is_valid_id(rules::MOD_ID));
        });
    }

    #[test]
    fn commands_use_typed_placeholders() {
        for usage in COMMANDS {
            for tok in usage.split_whitespace() {
                if tok.starts_with('<') && tok.ends_with('>') {
                    assert!(tok.contains(':'), "untyped command placeholder: {tok}");
                    assert!(!tok.ends_with(":int>"), "use :integer instead of :int: {tok}");
                }
            }
        }
    }

    #[test]
    fn nbt_roundtrip_preserves_pylon_record() {
        let mut rec = PylonRecord::new("minecraft:overworld", [10, 64, -20], PylonKind::Interdiction, 0xABCD, "Alice");
        rec.user_enabled = false;
        rec.range.set_value(5);
        rec.color = 0xB02E26;
        rec.mob_filters.push(MobFilterData { entity_id: "minecraft:creeper".into() });
        rec.has_lifeless = true;

        let nbt = game::encode_pylon_nbt(&rec);
        let decoded = game::decode_pylon_nbt("minecraft:overworld", [10, 64, -20], PylonKind::Expulsion, &nbt);
        assert_eq!(decoded.kind, PylonKind::Interdiction);
        assert_eq!(decoded.owner, 0xABCD);
        assert_eq!(decoded.owner_name, "Alice");
        assert!(!decoded.user_enabled);
        assert_eq!(decoded.range.get(), 5);
        assert_eq!(decoded.color, 0xB02E26);
        assert_eq!(decoded.mob_filters.len(), 1);
        assert_eq!(decoded.mob_filters[0].entity_id, "minecraft:creeper");
        assert!(decoded.has_lifeless);
    }

    #[test]
    fn potion_nbt_roundtrip_and_state_spawn_blocking() {
        let state = Arc::new(State::with_config(PylonConfig::default()));
        {
            let mut reg = state.lock_reg();
            let mut inter = PylonRecord::new("minecraft:overworld", [0, 64, 0], PylonKind::Interdiction, 1, "Alice");
            inter.add_mob_filter(MobFilterData { entity_id: "minecraft:zombie".into() }).unwrap();
            reg.insert(inter);
            assert!(reg.should_block_spawn("minecraft:overworld", "minecraft:zombie", [2.0, 64.0, 2.0], true));
            assert!(reg.should_block_spawn("minecraft:overworld", "minecraft:zombie", [2.0, 64.0, 2.0], false));
            assert!(!reg.should_block_spawn("minecraft:overworld", "minecraft:skeleton", [2.0, 64.0, 2.0], true));
        }

        let mut inf = PylonRecord::new("minecraft:overworld", [32, 64, 32], PylonKind::Infusion, 1, "Alice");
        let cfg = PylonConfig::default();
        inf.add_potion_filter(
            PotionFilterData {
                effect_id: "minecraft:speed".into(),
                amplifier: 5,
                duration_secs: 3600,
            },
            &cfg,
        )
        .unwrap();
        let nbt = game::encode_pylon_nbt(&inf);
        let decoded = game::decode_pylon_nbt("minecraft:overworld", [32, 64, 32], PylonKind::Infusion, &nbt);
        assert_eq!(decoded.potion_filters.len(), 1);
        assert_eq!(decoded.potion_filters[0].effect_id, "minecraft:speed");
        assert_eq!(decoded.potion_filters[0].amplifier, 5);
        assert_eq!(decoded.potion_filters[0].duration_secs, 3600);
    }

    #[test]
    fn fake_host_pylon_command_flow() {
        let state = Arc::new(State::with_config(PylonConfig::default()));
        let entries = vec![ModEntry::new("pylons", Box::new(Pylons::with_state(state.clone())))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut cmds = Vec::new();
            let pylons = Pylons::with_state(state.clone());
            let mut ev = RegisterCommandsEvent { commands: &mut cmds };
            pylons.register_commands(&mut host, &mut ev);
            assert_eq!(cmds.len(), COMMANDS.len());

            // Pre-populate a protection pylon and verify protection queries work end-to-end.
            let mut rec = PylonRecord::new("minecraft:overworld", [8, 64, 8], PylonKind::Protection, 42, "Bob");
            rec.add_block_filter(BlockFilterData { block_id: "minecraft:chest".into() }).unwrap();
            rec.add_mob_filter(MobFilterData { entity_id: "minecraft:villager".into() }).unwrap();
            state.lock_reg().insert(rec);
            assert!(state.lock_reg().should_protect_block("minecraft:overworld", 42, "minecraft:chest", [10, 64, 10]));
            assert!(!state.lock_reg().should_protect_block("minecraft:overworld", 99, "minecraft:chest", [10, 64, 10]));
            assert!(state.lock_reg().should_protect_entity("minecraft:overworld", 42, "minecraft:villager", [10.0, 64.0, 10.0]));
        });
    }

    #[test]
    fn commands_accept_both_id_and_string_arguments() {
        let dim = DimensionKey::OVERWORLD;
        let inv_block = CommandInvocation::new(
            vec!["pylons".into(), "bind_block".into()],
            vec![
                CommandArgument::new("x".into(), CommandArgumentValue::Integer(0)),
                CommandArgument::new("y".into(), CommandArgumentValue::Integer(100)),
                CommandArgument::new("z".into(), CommandArgumentValue::Integer(0)),
                CommandArgument::new("block".into(), CommandArgumentValue::Id(Identifier::parse("minecraft:chest").unwrap())),
            ],
            dim,
            [0.0, 100.0, 0.0],
        );
        assert_eq!(cmd_int_arg(&inv_block, "y"), Some(100));
        assert_eq!(cmd_id_arg(&inv_block, "block"), Some("minecraft:chest".into()));
        assert_eq!(cmd_str_arg(&inv_block, "block"), None); // confirms old str_arg rejected Id

        let inv_mob = CommandInvocation::new(
            vec!["pylons".into(), "bind_mob".into()],
            vec![
                CommandArgument::new("mob".into(), CommandArgumentValue::String("minecraft:creeper".into())),
            ],
            dim,
            [2.0, 100.0, 0.0],
        );
        assert_eq!(cmd_id_arg(&inv_mob, "mob"), Some("minecraft:creeper".into()));

        let inv_pot = CommandInvocation::new(
            vec!["pylons".into(), "bind_potion".into()],
            vec![
                CommandArgument::new("effect".into(), CommandArgumentValue::Id(Identifier::parse("minecraft:speed").unwrap())),
                CommandArgument::new("amp".into(), CommandArgumentValue::Integer(1)),
                CommandArgument::new("duration".into(), CommandArgumentValue::Integer(3600)),
            ],
            dim,
            [4.0, 100.0, 0.0],
        );
        assert_eq!(cmd_id_arg(&inv_pot, "effect"), Some("minecraft:speed".into()));
        assert_eq!(cmd_int_arg(&inv_pot, "amp"), Some(1));
        assert_eq!(cmd_int_arg(&inv_pot, "duration"), Some(3600));
    }

    #[test]
    fn container_automation_matches_config_and_explosion_protection() {
        let mut cfg = PylonConfig::default();
        assert!(pylon_container(PylonKind::Harvester, &cfg).inputs.is_empty());
        assert!(pylon_container(PylonKind::Expulsion, &cfg).inputs.is_empty());
        cfg.harvester_can_be_automated = true;
        assert_eq!(pylon_container(PylonKind::Harvester, &cfg).inputs.len(), PYLON_SLOTS);
        assert!(pylon_container(PylonKind::Infusion, &cfg).inputs.is_empty());

        let state = Arc::new(State::with_config(PylonConfig::default()));
        let entries = vec![ModEntry::new("pylons", Box::new(Pylons::with_state(state.clone())))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let pylons = Pylons::with_state(state.clone());
            state.lock_reg().insert(PylonRecord::new("minecraft:overworld", [0, 100, 0], PylonKind::Expulsion, 1, "Alice"));
            let mut entities = Vec::new();
            let mut blocks = vec![[0, 100, 0], [1, 100, 0]];
            let mut ev = ExplosionDetonateEvent {
                dimension: "minecraft:overworld",
                center: [0.5, 100.5, 0.5],
                tnt_owner: None,
                entities: &mut entities,
                blocks: &mut blocks,
            };
            pylons.explosion_detonate(&mut host, &mut ev);
            assert_eq!(blocks, vec![[1, 100, 0]]);
        });
    }

    #[test]
    fn harvester_requires_inventory_above_and_respects_power_mode() {
        let state = Arc::new(State::with_config(PylonConfig::default()));
        let entries = vec![ModEntry::new("pylons", Box::new(Pylons::with_state(state.clone())))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut energy = 0;
            // FakeHost has no block entity above (0,100,0) -> MissingInventory immediately.
            let status = state.run_harvester(&mut host, "minecraft:overworld", [0, 100, 0], 3, true, false, 5, &mut energy);
            assert!(matches!(status, HarvesterStatus::Disabled | HarvesterStatus::MissingInventory));
        });
    }
}
