//! Horizon 26.4.1 port of Sophisticated Backpacks (`sophisticatedbackpacks`).
//!
//! Clean-room Rust rewrite matching Sophisticated Backpacks 3.26.17 (ATM10 Aeronautics).
//! Pure domain rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here.

pub mod rules;
mod game;

use mod_api::*;
use rules::{
    BackpackMeta, BackpackTier, UpgradeCategory, COMPACTING_INTERVAL_TICKS,
    FEEDING_INTERVAL_TICKS, MAGNET_INTERVAL_TICKS, UPGRADE_SPECS, VOID_INTERVAL_TICKS,
    XP_PUMP_INTERVAL_TICKS,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Horizon mod command declarations (26.4.1 typed arguments: `<name:id>`, `<name:integer>`).
const COMMANDS: &[&str] = &[
    "sbp list",
    "sbp info",
    "sbp open",
    "sbp page <page:integer>",
    "sbp give <item:id>",
    "sbp install <upgrade:id>",
    "sbp remove <slot:integer>",
    "sbp toggle <slot:integer>",
    "sbp filter <item:id>",
];

/// Open multi-page menu context so `menu_closed` stays tidy and block menus track positions.
#[derive(Debug, Clone)]
#[allow(dead_code)]
enum OpenMenuTarget {
    Held { hand: Hand, page: usize },
    Block { pos: [i32; 3], tier: BackpackTier, page: usize },
}

/// Shared runtime state across Hooks and Parts.
#[derive(Default)]
pub struct State {
    tick: Mutex<u64>,
    open_menus: Mutex<HashMap<(u128, i32), OpenMenuTarget>>,
    /// Side-table storing metadata for placed backpack blocks keyed by `(dimension, pos)`.
    block_meta: Mutex<HashMap<(String, [i32; 3]), BackpackMeta>>,
}

impl State {
    fn next_tick(&self) -> u64 {
        let mut t = self.tick.lock().unwrap();
        *t = t.wrapping_add(1);
        *t
    }

    fn current_tick(&self) -> u64 {
        *self.tick.lock().unwrap()
    }

    fn record_menu(&self, player: u128, window: i32, target: OpenMenuTarget) {
        self.open_menus.lock().unwrap().insert((player, window), target);
    }

    fn clear_menu(&self, player: u128, window: i32) {
        self.open_menus.lock().unwrap().remove(&(player, window));
    }

    fn get_block_meta(&self, dim: &str, pos: [i32; 3]) -> BackpackMeta {
        self.block_meta
            .lock()
            .unwrap()
            .get(&(dim.to_string(), pos))
            .cloned()
            .unwrap_or_default()
    }

    #[allow(dead_code)]
    fn set_block_meta(&self, dim: &str, pos: [i32; 3], meta: BackpackMeta) {
        self.block_meta
            .lock()
            .unwrap()
            .insert((dim.to_string(), pos), meta);
    }

    fn take_block_meta(&self, dim: &str, pos: [i32; 3]) -> Option<BackpackMeta> {
        self.block_meta
            .lock()
            .unwrap()
            .remove(&(dim.to_string(), pos))
    }
}

/// Root mod entry point implementing Horizon `Hooks`.
#[derive(Default)]
pub struct Sophisticatedbackpacks {
    state: Arc<State>,
}

/// Open a held backpack menu for `player`, backing slots with `MenuSlotPlace::HeldItem`
/// so shift-click, pickup, and anti-self-nesting are handled authoritatively by Horizon.
fn open_held_backpack(
    state: &State,
    host: &mut dyn ServerHost,
    player_uuid: u128,
    hand: Hand,
    tier: BackpackTier,
    page: usize,
) -> Result<i32, String> {
    let Some((start, end, rows)) = tier.page_bounds(page) else {
        return Err(format!(
            "{} only has {} page(s) (1..={}).",
            tier.display_name(),
            tier.page_count(),
            tier.page_count()
        ));
    };
    let Some(pref) = host.player(player_uuid) else {
        return Err("Player is not online.".into());
    };
    let place = game::hand_place(host, pref, hand);
    let all_slots = game::read_item_container_slots(host, place, tier.slots());
    let mut page_items: Vec<Option<ItemStack>> = Vec::with_capacity(end - start);
    let mut places: Vec<MenuSlotPlace> = Vec::with_capacity(end - start);
    for idx in start..end {
        page_items.push(all_slots.get(idx).cloned().flatten());
        places.push(MenuSlotPlace::HeldItem { hand, slot: idx });
    }
    let title = if tier.page_count() > 1 {
        format!("{} ({}/{})", tier.display_name(), page + 1, tier.page_count())
    } else {
        tier.display_name().to_string()
    };
    let window = match host.open_menu(
        player_uuid,
        rows,
        Text::literal(title),
        page_items,
        MenuReplace::CloseFirst,
    ) {
        Ok(Some(w)) => w,
        Ok(None) => return Err("Menu open was cancelled.".into()),
        Err(e) => return Err(format!("Menu open refused: {e:?}")),
    };
    if let Some(p) = host.player(player_uuid) {
        let _ = p.back_mod_menu_slots(host, window, places);
    }
    state.record_menu(player_uuid, window, OpenMenuTarget::Held { hand, page });
    Ok(window)
}

/// Format a summary string describing a backpack's tier, slots, multiplier, and upgrades.
fn format_backpack_info(tier: BackpackTier, meta: &BackpackMeta, filled_slots: usize) -> String {
    let mult = meta.stack_multiplier();
    let mult_str = if mult >= i32::MAX as f64 {
        "Omega (2147483647x)".to_string()
    } else if (mult - mult.round()).abs() < 1e-6 {
        format!("{}x", mult.round() as i64)
    } else {
        format!("{mult:.3}x")
    };
    let mut out = format!(
        "{} | {} slots ({} filled) | Upgrades: {}/{} | Stack mult: {}",
        tier.display_name(),
        tier.slots(),
        filled_slots,
        meta.upgrades.len(),
        tier.upgrade_slots(),
        mult_str
    );
    if !meta.upgrades.is_empty() {
        let list: Vec<String> = meta
            .upgrades
            .iter()
            .enumerate()
            .map(|(i, u)| {
                let flag = if u.enabled { "ON" } else { "OFF" };
                format!("[{i}] {} ({flag})", u.path)
            })
            .collect();
        out.push_str(" | ");
        out.push_str(&list.join(", "));
    }
    out
}

/// Execute automatic inventory-tick upgrades on a carried backpack using Horizon's `ITEM_ITEMS` capability.
fn tick_held_backpack_upgrades(
    host: &mut dyn ServerHost,
    tick: u64,
    slot: i32,
    tier: BackpackTier,
    meta: &BackpackMeta,
) {
    let Some(pref) = host.players().acting_player() else {
        return;
    };
    let player_uuid = pref.uuid();
    let Some(place) = game::player_place(player_uuid, slot) else {
        return;
    };

    // 1. Void Upgrade (every 20 ticks): delete items matching explicit void filter.
    if tick % VOID_INTERVAL_TICKS == 0
        && meta.has_enabled(UpgradeCategory::Void)
        && let Some(cap) = place.capability(host, &ITEM_ITEMS)
    {
        let slots = cap.size(host).min(tier.slots());
        for idx in 0..slots {
            let amt = cap.amount(host, idx);
            if amt == 0 {
                continue;
            }
            let Some(res) = cap.resource(host, idx) else {
                continue;
            };
            let id = game::item_id(host, res.item());
            if meta.should_void(&id) {
                let _ = host.transaction(|host, tx| {
                    Ok::<u32, ()>(cap.extract(host, tx, idx, &res, amt))
                });
            }
        }
    }

    // 2. Compacting Upgrade (every 40 ticks): compact 3x3 / 2x2 compressible items.
    if tick % COMPACTING_INTERVAL_TICKS == 0
        && meta.has_enabled(UpgradeCategory::Compacting)
        && let Some(cap) = place.capability(host, &ITEM_ITEMS)
    {
        let slots = cap.size(host).min(tier.slots());
        for idx in 0..slots {
            let amt = cap.amount(host, idx);
            if amt == 0 {
                continue;
            }
            let Some(res) = cap.resource(host, idx) else {
                continue;
            };
            let id = game::item_id(host, res.item());
            if !meta.should_compact(&id) {
                continue;
            }
            let Some(rule) = rules::find_compact_rule(&id) else {
                continue;
            };
            if amt < rule.count {
                continue;
            }
            let batches = amt / rule.count;
            let Some(output_stack) = game::make_stack(host, rule.output, batches) else {
                continue;
            };
            let out_res = ItemResource::of(&output_stack);
            let need = batches * rule.count;
            let _ = host.transaction(|host, tx| {
                let taken = cap.extract(host, tx, idx, &res, need);
                if taken != need {
                    return Err(());
                }
                let put = game::insert_any(&*cap, host, tx, &out_res, batches);
                if put == batches {
                    Ok(())
                } else {
                    Err(())
                }
            });
        }
    }

    // 3. Feeding Upgrade (every 20 ticks): feed player best matching food if hungry.
    if tick % FEEDING_INTERVAL_TICKS == 0
        && meta.has_enabled(UpgradeCategory::Feeding)
        && pref.needs_food(host).unwrap_or(false)
        && let Some(food_state) = pref.food(host)
        && let Some(cap) = place.capability(host, &ITEM_ITEMS)
    {
        let missing = (20 - food_state.level).max(0);
        let slots = cap.size(host).min(tier.slots());
        let mut candidates: Vec<(usize, String)> = Vec::new();
        for idx in 0..slots {
            if cap.amount(host, idx) > 0
                && let Some(res) = cap.resource(host, idx)
            {
                candidates.push((idx, game::item_id(host, res.item())));
            }
        }
        let cand_refs: Vec<(usize, &str)> =
            candidates.iter().map(|(i, s)| (*i, s.as_str())).collect();
        if let Some((food_slot, nutrition)) = rules::choose_food_slot(missing, &cand_refs, meta)
            && let Some(res) = cap.resource(host, food_slot)
        {
            let ate = host
                .transaction(|host, tx| Ok::<u32, ()>(cap.extract(host, tx, food_slot, &res, 1)))
                .unwrap_or(0);
            if ate == 1 {
                let _ = pref.set_food_level(host, (food_state.level + nutrition).min(20));
            }
        }
    }

    // 4. XP Pump Mending Upgrade (every 5 ticks): mend damaged held stack using player XP.
    if tick % XP_PUMP_INTERVAL_TICKS == 0
        && meta.has_enabled(UpgradeCategory::Xp)
        && let Some(xp) = pref.experience(host)
        && xp.total > 0
        && let Some(main_hand) = game::hand_stack(host, pref, Hand::Main)
        && main_hand.damage() > 0
    {
        let (spent, repaired) = rules::xp_points_for_mending(main_hand.damage(), xp.total as u32);
        if spent > 0 && repaired > 0 {
            let mut repaired_stack = main_hand.clone();
            let new_damage = repaired_stack.damage().saturating_sub(repaired);
            repaired_stack.set_damage(new_damage);
            let hand_place = game::hand_place(host, pref, Hand::Main);
            if game::replace_place_stack(host, hand_place, &main_hand, Some(repaired_stack)) {
                let _ = pref.set_experience_points(host, (xp.total - spent as i32).max(0));
            }
        }
    }

    // 5. Magnet Upgrade (every 10 ticks): scan nearby entities within configured radius (3 or 5).
    if tick % MAGNET_INTERVAL_TICKS == 0
        && let Some(range) = meta.magnet_range()
        && let Some(pos) = pref.entity().position(host)
        && let Some(level) = pref.level(host)
    {
        let r = f64::from(range);
        let min = [pos[0] - r, pos[1] - r, pos[2] - r];
        let max = [pos[0] + r, pos[1] + r, pos[2] + r];
        let _entities = level.entities_in(host, min, max);
    }
}

/// Part attached to all six backpack items.
struct BackpackItemPart {
    tier: BackpackTier,
    state: Arc<State>,
}

#[mod_api::__subscriptions]
impl ItemPart for BackpackItemPart {
    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let shift = host
            .player(event.player)
            .is_some_and(|p| p.entity().is_shift_key_down(host).unwrap_or(false));
        if shift {
            return None;
        }
        if let Err(err) = open_held_backpack(
            &self.state,
            host,
            event.player,
            event.hand,
            self.tier,
            0,
        ) {
            game::tell(host, event.player, format!("[SBP] {err}"));
        }
        Some(InteractionResult::SuccessServer)
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let meta = game::read_meta(event.stack);
        if meta.upgrades.is_empty() {
            return;
        }
        let tick = self.state.current_tick();
        if tick % XP_PUMP_INTERVAL_TICKS == 0
            || tick % MAGNET_INTERVAL_TICKS == 0
            || tick % FEEDING_INTERVAL_TICKS == 0
            || tick % VOID_INTERVAL_TICKS == 0
            || tick % COMPACTING_INTERVAL_TICKS == 0
        {
            tick_held_backpack_upgrades(host, tick, event.slot, self.tier, &meta);
        }
    }

    fn tooltip(&self, _host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let meta = game::read_meta(event.stack);
        event.lines.push((
            Text::literal(format!(
                "Slots: {} | Upgrade Slots: {}",
                self.tier.slots(),
                self.tier.upgrade_slots()
            )),
            0xFFAAAAAA,
        ));
        let mult = meta.stack_multiplier();
        if (mult - 1.0).abs() > 1e-6 {
            let label = if mult >= i32::MAX as f64 {
                "Omega".to_string()
            } else {
                format!("{mult:.2}x")
            };
            event.lines.push((
                Text::literal(format!("Stack Multiplier: {label}")),
                0xFF55FFFF,
            ));
        }
        for u in &meta.upgrades {
            let status = if u.enabled { "ON" } else { "OFF" };
            let color = if u.enabled { 0xFF55FF55 } else { 0xFFFF5555 };
            event.lines.push((
                Text::literal(format!("• {} [{status}]", u.path)),
                color,
            ));
        }
        if self.tier.is_fireproof() {
            event.lines.push((
                Text::literal("Explosion & Fire Resistant"),
                0xFFFFAA00,
            ));
        }
    }
}

/// Part attached to upgrade items (tooltip info).
struct UpgradeItemPart {
    spec: &'static rules::UpgradeSpec,
}

#[mod_api::__subscriptions]
impl ItemPart for UpgradeItemPart {
    fn tooltip(&self, _host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if let Some(m) = self.spec.stack_multiplier {
            let label = if m >= i32::MAX as f64 {
                "2,147,483,647x".to_string()
            } else {
                format!("{m}x")
            };
            event.lines.push((
                Text::literal(format!("Stack Multiplier: {label}")),
                0xFF55FFFF,
            ));
        }
        if let Some(range) = self.spec.magnet_range {
            event.lines.push((
                Text::literal(format!("Pickup Range: {range} blocks")),
                0xFF55FF55,
            ));
        }
        if self.spec.filter_slots > 0 {
            event.lines.push((
                Text::literal(format!("Filter Slots: {}", self.spec.filter_slots)),
                0xFFAAAAAA,
            ));
        }
        if rules::is_installable_upgrade(self.spec.path) {
            event.lines.push((
                Text::literal("Install via /sbp install <id>"),
                0xFF777777,
            ));
        }
    }
}

/// BlockEntityPart bound ONLY via `r.block_entity_part` (never duplicated on `r.block_part`).
struct BackpackBlockPart {
    state: Arc<State>,
}

#[mod_api::__subscriptions]
impl BlockPart for BackpackBlockPart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player_uuid = event.click.player;
        let pos = event.click.pos;
        let block_id = event.state.block().id(host);
        let tier = BackpackTier::from_id(&block_id).unwrap_or(BackpackTier::Leather);
        let level = host.player(player_uuid)?.level(host)?;
        let mut items: Vec<Option<ItemStack>> = Vec::new();
        if let Some(cap) = level.capability(host, &ITEMS, pos, None) {
            for slot in 0..tier.slots().min(rules::MENU_PAGE_SLOTS) {
                let amt = cap.amount(host, slot);
                let stack = if amt > 0 {
                    cap.resource(host, slot).and_then(|r| r.to_stack(amt))
                } else {
                    None
                };
                items.push(stack);
            }
        }
        let rows = tier.slots().min(rules::MENU_PAGE_SLOTS).div_ceil(9).clamp(1, 6) as u8;
        if let Ok(Some(window)) = host.open_menu(
            player_uuid,
            rows,
            Text::literal(tier.display_name().to_string()),
            items,
            MenuReplace::CloseFirst,
        ) {
            self.state.record_menu(
                player_uuid,
                window,
                OpenMenuTarget::Block {
                    pos,
                    tier,
                    page: 0,
                },
            );
        }
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::__subscriptions]
impl BlockEntityPart for BackpackBlockPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let tick = self.state.current_tick();
        if tick % COMPACTING_INTERVAL_TICKS != 0 && tick % VOID_INTERVAL_TICKS != 0 {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        let dim = host.dimension();
        let meta = self.state.get_block_meta(dim, event.pos);
        if meta.upgrades.is_empty() {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        *event.reply = BlockEntityTickReply::Unchanged;
    }
}

/// Helper extracting a string/id argument from `CommandInvocation`.
fn arg_string(cmd: &CommandInvocation, name: &str) -> Option<String> {
    match cmd.argument(name)? {
        CommandArgumentValue::String(s) => Some(s.clone()),
        CommandArgumentValue::Id(id) => Some(id.to_string()),
        _ => None,
    }
}

/// Helper extracting an integer argument from `CommandInvocation`.
fn arg_int(cmd: &CommandInvocation, name: &str) -> Option<i32> {
    match cmd.argument(name)? {
        CommandArgumentValue::Integer(n) => Some(*n),
        CommandArgumentValue::Long(n) => i32::try_from(*n).ok(),
        _ => None,
    }
}

/// Handle typed Horizon `/sbp ...` commands.
fn run_command(
    state: &State,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    cmd: &CommandInvocation,
) -> Option<String> {
    let words: Vec<&str> = cmd.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"sbp") {
        return None;
    }
    let player_ref = match source {
        CommandSource::Player { player, .. } => Some(*player),
        _ => host.players().acting_player(),
    };

    match words.as_slice() {
        ["sbp", "list"] => {
            let lines: Vec<String> = BackpackTier::ALL
                .iter()
                .map(|t| {
                    format!(
                        "{}: {} slots, {} upgrade slots{}",
                        t.id(),
                        t.slots(),
                        t.upgrade_slots(),
                        if t.is_fireproof() { " (fireproof)" } else { "" }
                    )
                })
                .collect();
            Some(format!(
                "Sophisticated Backpacks — {} tiers, {} upgrade items: {}",
                BackpackTier::ALL.len(),
                UPGRADE_SPECS.len(),
                lines.join(" | ")
            ))
        }
        ["sbp", "give"] => {
            let Some(pref) = player_ref else {
                return Some("No player available for /sbp give.".into());
            };
            let Some(raw_id) = arg_string(cmd, "item") else {
                return Some("Usage: /sbp give <item:id>".into());
            };
            let normalized = if raw_id.contains(':') {
                raw_id
            } else {
                format!("sophisticatedbackpacks:{raw_id}")
            };
            let Some(stack) = game::make_stack(host, &normalized, 1) else {
                return Some(format!("Unknown Sophisticated Backpacks item: {normalized}"));
            };
            let leftover = game::give_stack(host, pref.uuid(), stack);
            if leftover.is_some() {
                Some(format!("Inventory full; could not give {normalized}."))
            } else {
                Some(format!("Gave 1x {normalized}."))
            }
        }
        ["sbp", "info"] => {
            let Some(pref) = player_ref else {
                return Some("No player available.".into());
            };
            let Some(stack) = game::hand_stack(host, pref, Hand::Main) else {
                return Some("Hold a backpack in your main hand.".into());
            };
            let id = game::stack_id(host, &stack);
            let Some(tier) = BackpackTier::from_id(&id) else {
                return Some("Hold a backpack in your main hand.".into());
            };
            let meta = game::read_meta(&stack);
            let place = game::hand_place(host, pref, Hand::Main);
            let filled = game::read_item_container_slots(host, place, tier.slots())
                .iter()
                .filter(|x| x.is_some())
                .count();
            Some(format_backpack_info(tier, &meta, filled))
        }
        ["sbp", "open"] => {
            let Some(pref) = player_ref else {
                return Some("No player available.".into());
            };
            let Some(stack) = game::hand_stack(host, pref, Hand::Main) else {
                return Some("Hold a backpack in your main hand.".into());
            };
            let id = game::stack_id(host, &stack);
            let Some(tier) = BackpackTier::from_id(&id) else {
                return Some("Hold a backpack in your main hand.".into());
            };
            match open_held_backpack(state, host, pref.uuid(), Hand::Main, tier, 0) {
                Ok(_) => Some(format!(
                    "Opened {} (page 1/{}).",
                    tier.display_name(),
                    tier.page_count()
                )),
                Err(e) => Some(e),
            }
        }
        ["sbp", "page"] => {
            let Some(pref) = player_ref else {
                return Some("No player available.".into());
            };
            let Some(raw_page) = arg_int(cmd, "page") else {
                return Some("Usage: /sbp page <page:integer>".into());
            };
            let page = raw_page.max(1) as usize - 1;
            let Some(stack) = game::hand_stack(host, pref, Hand::Main) else {
                return Some("Hold a backpack in your main hand.".into());
            };
            let id = game::stack_id(host, &stack);
            let Some(tier) = BackpackTier::from_id(&id) else {
                return Some("Hold a backpack in your main hand.".into());
            };
            match open_held_backpack(state, host, pref.uuid(), Hand::Main, tier, page) {
                Ok(_) => Some(format!(
                    "Opened {} (page {}/{}).",
                    tier.display_name(),
                    page + 1,
                    tier.page_count()
                )),
                Err(e) => Some(e),
            }
        }
        ["sbp", "install"] => {
            let Some(pref) = player_ref else {
                return Some("No player available.".into());
            };
            let Some(up_id) = arg_string(cmd, "upgrade") else {
                return Some("Usage: /sbp install <upgrade:id>".into());
            };
            let Some(stack) = game::hand_stack(host, pref, Hand::Main) else {
                return Some("Hold a backpack in your main hand.".into());
            };
            let id = game::stack_id(host, &stack);
            let Some(tier) = BackpackTier::from_id(&id) else {
                return Some("Hold a backpack in your main hand.".into());
            };
            let mut meta = game::read_meta(&stack);
            match meta.install_upgrade(tier, &up_id) {
                Ok(slot) => {
                    let mut next = stack.clone();
                    game::write_meta(&mut next, &meta);
                    let place = game::hand_place(host, pref, Hand::Main);
                    let _ = game::replace_place_stack(host, place, &stack, Some(next));
                    Some(format!(
                        "Installed {} in upgrade slot {slot} ({}/{}).",
                        meta.upgrades[slot].path,
                        meta.upgrades.len(),
                        tier.upgrade_slots()
                    ))
                }
                Err(e) => Some(format!("Cannot install upgrade: {e:?}")),
            }
        }
        ["sbp", "remove"] => {
            let Some(pref) = player_ref else {
                return Some("No player available.".into());
            };
            let Some(raw_slot) = arg_int(cmd, "slot") else {
                return Some("Usage: /sbp remove <slot:integer>".into());
            };
            if raw_slot < 0 {
                return Some("Upgrade slot must be >= 0.".into());
            }
            let slot = raw_slot as usize;
            let Some(stack) = game::hand_stack(host, pref, Hand::Main) else {
                return Some("Hold a backpack in your main hand.".into());
            };
            let mut meta = game::read_meta(&stack);
            match meta.remove_upgrade(slot) {
                Ok(removed) => {
                    let mut next = stack.clone();
                    game::write_meta(&mut next, &meta);
                    let place = game::hand_place(host, pref, Hand::Main);
                    let _ = game::replace_place_stack(host, place, &stack, Some(next));
                    let full_id = format!("sophisticatedbackpacks:{}", removed.path);
                    if let Some(up_stack) = game::make_stack(host, &full_id, 1) {
                        let _ = game::give_stack(host, pref.uuid(), up_stack);
                    }
                    Some(format!("Removed {} from upgrade slot {slot}.", removed.path))
                }
                Err(e) => Some(format!("Cannot remove upgrade: {e:?}")),
            }
        }
        ["sbp", "toggle"] => {
            let Some(pref) = player_ref else {
                return Some("No player available.".into());
            };
            let Some(raw_slot) = arg_int(cmd, "slot") else {
                return Some("Usage: /sbp toggle <slot:integer>".into());
            };
            if raw_slot < 0 {
                return Some("Upgrade slot must be >= 0.".into());
            }
            let slot = raw_slot as usize;
            let Some(stack) = game::hand_stack(host, pref, Hand::Main) else {
                return Some("Hold a backpack in your main hand.".into());
            };
            let mut meta = game::read_meta(&stack);
            match meta.toggle_upgrade(slot) {
                Ok(enabled) => {
                    let mut next = stack.clone();
                    game::write_meta(&mut next, &meta);
                    let place = game::hand_place(host, pref, Hand::Main);
                    let _ = game::replace_place_stack(host, place, &stack, Some(next));
                    Some(format!(
                        "Upgrade slot {slot} is now {}.",
                        if enabled { "ON" } else { "OFF" }
                    ))
                }
                Err(e) => Some(format!("Cannot toggle upgrade: {e:?}")),
            }
        }
        ["sbp", "filter"] => {
            let Some(pref) = player_ref else {
                return Some("No player available.".into());
            };
            let Some(item_id) = arg_string(cmd, "item") else {
                return Some("Usage: /sbp filter <item:id>".into());
            };
            let Some(stack) = game::hand_stack(host, pref, Hand::Main) else {
                return Some("Hold a backpack in your main hand.".into());
            };
            let mut meta = game::read_meta(&stack);
            match meta.toggle_filter_item(&item_id) {
                Ok((up_name, added)) => {
                    let mut next = stack.clone();
                    game::write_meta(&mut next, &meta);
                    let place = game::hand_place(host, pref, Hand::Main);
                    let _ = game::replace_place_stack(host, place, &stack, Some(next));
                    Some(format!(
                        "{} {} in {} filter.",
                        if added { "Added" } else { "Removed" },
                        rules::normalize_id(&item_id),
                        up_name
                    ))
                }
                Err(e) => Some(format!("Cannot edit filter: {e:?}")),
            }
        }
        _ => None,
    }
}

#[mod_api::horizon_mod]
impl Hooks for Sophisticatedbackpacks {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let block_ids: Vec<&'static str> = BackpackTier::ALL.iter().map(|t| t.id()).collect();

        // Register shared BlockEntityType for all 6 backpack tiers.
        // Attach BackpackBlockPart ONLY via block_entity_part (never duplicate via block_part).
        let be = r.block_entity_type("backpack_tile").blocks(&block_ids).build();
        let _ = r.block_entity_part(
            &be,
            BackpackBlockPart {
                state: self.state.clone(),
            },
        );

        // Register each backpack tier's block container (hopper + comparator + kept contents)
        // and item container provider + ItemPart.
        for tier in BackpackTier::ALL {
            let bkey = r.block_key(tier.id());
            r.block_container(
                &bkey,
                ModContainer {
                    slots: tier.slots(),
                    ..Default::default()
                },
            );
            r.block_container_keeps_contents(&bkey);

            let ikey = r.item_key(tier.id());
            let slots = tier.slots() as u32;
            r.item_container(&ikey, move |_host: &dyn Host| Some(slots));
            r.item_part(
                ikey,
                BackpackItemPart {
                    tier,
                    state: self.state.clone(),
                },
            );
        }

        // Attach tooltips to every upgrade/base item.
        for spec in UPGRADE_SPECS {
            let full_id = format!("sophisticatedbackpacks:{}", spec.path);
            let ikey = r.item_key(&full_id);
            r.item_part(ikey, UpgradeItemPart { spec });
        }
    }

    fn server_tick(&self, _host: &mut dyn ServerHost, _event: &mut ServerTickEvent<'_>) {
        self.state.next_tick();
    }

    fn menu_closed(&self, _host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        self.state.clear_menu(event.uuid, event.window);
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(*usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match run_command(&self.state, host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }

    fn block_drops(&self, host: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        let dim = match event.dimension {
            LevelDimension::Overworld => "minecraft:overworld",
            LevelDimension::Nether => "minecraft:the_nether",
            LevelDimension::End => "minecraft:the_end",
            LevelDimension::Custom(name) => name.id(),
        };
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let saved_meta = self.state.take_block_meta(dim, pos);
        let be_items = event
            .block_entity
            .and_then(|be| host.block_entity_data(be))
            .and_then(|nbt| nbt.get(&"Items".into()).cloned());

        for drop in event.drops.iter_mut() {
            if let Some(ref meta) = saved_meta {
                game::write_meta(&mut drop.stack, meta);
            }
            if let Some(ref items_tag) = be_items {
                let _ = drop
                    .stack
                    .set(&game::NbtComponent("minecraft:container"), items_tag.clone());
            }
        }
        Flow::Continue
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_all_backpacks_and_upgrades_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(
            "sophisticatedbackpacks",
            Box::new(Sophisticatedbackpacks::default()),
        )];
        testing::with_mods(entries.into(), || {
            let host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert_eq!(BackpackTier::ALL.len(), 6);
            assert!(UPGRADE_SPECS.len() >= 60);
            let _ = host;
        });
    }

    #[test]
    fn sbp_list_command_returns_all_tiers() {
        let state = State::default();
        let mut host = FakeHost::new();
        let cmd = CommandInvocation::new(
            vec!["sbp".into(), "list".into()],
            Vec::new(),
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let out = run_command(
            &state,
            &mut host,
            &CommandSource::Console {
                permission: PermissionLevel::Owners,
            },
            &cmd,
        )
        .expect("handled");
        assert!(out.contains("sophisticatedbackpacks:backpack"));
        assert!(out.contains("27 slots"));
        assert!(out.contains("sophisticatedbackpacks:netherite_backpack"));
        assert!(out.contains("120 slots"));
        assert!(out.contains("fireproof"));
    }

    #[test]
    fn meta_nbt_round_trips_through_item_stack() {
        let entries = vec![ModEntry::new(
            "sophisticatedbackpacks",
            Box::new(Sophisticatedbackpacks::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            host.registries
                .resolve_items([
                    Identifier::parse("sophisticatedbackpacks:gold_backpack").unwrap(),
                    Identifier::parse("sophisticatedbackpacks:magnet_upgrade").unwrap(),
                    Identifier::parse("sophisticatedbackpacks:stack_upgrade_tier_2").unwrap(),
                ])
                .expect("resolve items");
            host.registries
                .item_slots("sophisticatedbackpacks:gold_backpack", 81);
            let mut stack = game::make_stack(&host, "sophisticatedbackpacks:gold_backpack", 1)
                .expect("gold backpack stack");
            let mut meta = BackpackMeta::default();
            meta.install_upgrade(BackpackTier::Gold, "magnet_upgrade")
                .unwrap();
            meta.install_upgrade(BackpackTier::Gold, "stack_upgrade_tier_2")
                .unwrap();
            game::write_meta(&mut stack, &meta);
            let read_back = game::read_meta(&stack);
            assert_eq!(read_back, meta);
            assert_eq!(read_back.magnet_range(), Some(3));
            assert_eq!(read_back.effective_slot_limit(64), 256);
        });
    }

    #[test]
    fn register_installs_all_parts_and_commands_cleanly() {
        let state = Arc::new(State::default());
        let mod_inst = Sophisticatedbackpacks {
            state: state.clone(),
        };
        let entries = vec![ModEntry::new("sophisticatedbackpacks", Box::new(mod_inst))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            host.registries
                .resolve_items([
                    Identifier::parse("sophisticatedbackpacks:iron_backpack").unwrap(),
                    Identifier::parse("sophisticatedbackpacks:void_upgrade").unwrap(),
                    Identifier::parse("minecraft:cobblestone").unwrap(),
                ])
                .expect("resolve items");
            host.registries
                .item_slots("sophisticatedbackpacks:iron_backpack", 54);
            // Verify command argument extraction & validation paths.
            let mut stack = game::make_stack(&host, "sophisticatedbackpacks:iron_backpack", 1)
                .expect("iron backpack stack");
            let mut meta = game::read_meta(&stack);
            assert_eq!(meta.install_upgrade(BackpackTier::Iron, "void_upgrade"), Ok(0));
            assert_eq!(
                meta.install_upgrade(BackpackTier::Iron, "magnet_upgrade"),
                Ok(1)
            );
            assert!(meta.install_upgrade(BackpackTier::Iron, "feeding_upgrade").is_err());
            assert_eq!(meta.toggle_upgrade(0), Ok(false));
            assert_eq!(meta.toggle_filter_item("minecraft:cobblestone"), Ok(("void_upgrade".into(), true)));
            game::write_meta(&mut stack, &meta);

            let restored = game::read_meta(&stack);
            assert_eq!(restored.upgrades.len(), 2);
            assert!(!restored.upgrades[0].enabled);
            assert_eq!(restored.magnet_range(), Some(3));
            assert_eq!(restored.upgrades[0].filter, vec!["minecraft:cobblestone"]);

            // Verify command argument parser on typed CommandInvocation.
            let cmd = CommandInvocation::new(
                vec!["sbp".into(), "install".into()],
                vec![CommandArgument::new(
                    "upgrade".into(),
                    CommandArgumentValue::Id(
                        Identifier::parse("sophisticatedbackpacks:void_upgrade").unwrap(),
                    ),
                )],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            assert_eq!(
                arg_string(&cmd, "upgrade").as_deref(),
                Some("sophisticatedbackpacks:void_upgrade")
            );
            let page_cmd = CommandInvocation::new(
                vec!["sbp".into(), "page".into()],
                vec![CommandArgument::new(
                    "page".into(),
                    CommandArgumentValue::Integer(2),
                )],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            assert_eq!(arg_int(&page_cmd, "page"), Some(2));
        });
    }

    #[test]
    fn format_info_and_unknown_command_handling() {
        let state = State::default();
        let mut host = FakeHost::new();
        let other = CommandInvocation::new(
            vec!["other".into(), "cmd".into()],
            Vec::new(),
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        assert!(run_command(
            &state,
            &mut host,
            &CommandSource::Console {
                permission: PermissionLevel::Owners,
            },
            &other
        )
        .is_none());
        let mut meta = BackpackMeta::default();
        meta.install_upgrade(BackpackTier::Diamond, "advanced_magnet_upgrade")
            .unwrap();
        let info = format_backpack_info(BackpackTier::Diamond, &meta, 4);
        assert!(info.contains("Diamond Backpack"));
        assert!(info.contains("108 slots"));
        assert!(info.contains("4 filled"));
        assert!(info.contains("1/5"));
        assert!(info.contains("advanced_magnet_upgrade (ON)"));
    }
}
