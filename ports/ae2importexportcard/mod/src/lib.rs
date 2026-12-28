//! Horizon port of AE2 Import Export Card (`ae2importexportcard`, MIT).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here and in `game.rs`.

pub mod rules;
mod game;

use mod_api::*;
use rules::{
    ALL_CARD_IDS, AUTO_TICK_INTERVAL, BlockPickDecision, CardConfig, CardKind, FuzzyMode,
    NetworkBuffer, SELECTED_INVENTORY_SLOT_COUNT, ServerConfig, UpgradeKind, UpgradeType,
};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};

const COMMANDS: [&str; 17] = [
    "ae2iec status",
    "ae2iec run",
    "ae2iec buffer",
    "ae2iec import slot <slot:integer(0,39)> <enabled:boolean>",
    "ae2iec import filter add <item:word>",
    "ae2iec import filter remove <item:word>",
    "ae2iec import filter clear",
    "ae2iec import mode <mode:word>",
    "ae2iec export slot <slot:integer(0,39)> <count:integer(0,64)>",
    "ae2iec export filter add <item:word>",
    "ae2iec export filter remove <item:word>",
    "ae2iec export filter clear",
    "ae2iec picker amount <count:integer(1,64)>",
    "ae2iec upgrade <kind:word> <count:integer(0,3)>",
    "ae2iec fuzzy <mode:word>",
    "ae2iec config allow_energy <enabled:boolean>",
    "ae2iec config show",
];

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Shared mod state across hooks and item parts.
#[derive(Default)]
pub struct State {
    config: Mutex<ServerConfig>,
    buffers: Mutex<BTreeMap<u128, NetworkBuffer>>,
    tick_counters: Mutex<BTreeMap<u128, u64>>,
}

impl State {
    fn run_player_cards(&self, host: &mut dyn ServerHost, player_uuid: u128) -> (u64, u64) {
        let Some(player) = host.player(player_uuid) else {
            return (0, 0);
        };
        let Some(initial_slots) = player.inventory_slots(&*host) else {
            return (0, 0);
        };

        let mut import_cards = Vec::new();
        let mut export_cards = Vec::new();
        for (_slot, stack) in &initial_slots {
            match CardKind::from_item_id(&game::stack_item_id(&*host, stack)) {
                Some(CardKind::Import) => import_cards.push(game::read_card_config(stack)),
                Some(CardKind::Export) => export_cards.push(game::read_card_config(stack)),
                _ => {}
            }
        }
        if import_cards.is_empty() && export_cards.is_empty() {
            return (0, 0);
        }

        let server_cfg = lock(&self.config).clone();
        let mut imported_total = 0u64;
        let mut exported_total = 0u64;

        // 1. Import pass: move matching items from selected slots into the player's conserved buffer.
        for card in &import_cards {
            let Some(slots) = player.inventory_slots(&*host) else {
                break;
            };
            for (slot_idx, stack) in slots {
                let card_idx = slot_idx as usize;
                if card_idx >= SELECTED_INVENTORY_SLOT_COUNT {
                    continue;
                }
                let sel = card.selected_inventory_slots[card_idx];
                if sel <= 0 {
                    continue;
                }
                let key = game::stack_filter_key(&*host, &stack);
                let move_count = rules::plan_import_slot(sel, &key, stack.count(), card);
                if move_count == 0 {
                    continue;
                }
                let item_id = key.item_id.clone();
                if move_count >= stack.count() {
                    if player.set_inventory_slot(host, slot_idx, None).is_ok() {
                        lock(&self.buffers)
                            .entry(player_uuid)
                            .or_default()
                            .insert(&item_id, u64::from(move_count));
                        imported_total += u64::from(move_count);
                    }
                } else {
                    let mut updated = stack.clone();
                    if updated.set_count(stack.count() - move_count).is_ok()
                        && player.set_inventory_slot(host, slot_idx, Some(updated)).is_ok()
                    {
                        lock(&self.buffers)
                            .entry(player_uuid)
                            .or_default()
                            .insert(&item_id, u64::from(move_count));
                        imported_total += u64::from(move_count);
                    }
                }
            }
        }

        // 2. Export pass: pull only items actually present in the conserved buffer into selected slots.
        for card in &export_cards {
            for card_idx in 0..SELECTED_INVENTORY_SLOT_COUNT {
                let target = card.selected_inventory_slots[card_idx];
                if target <= 0 {
                    continue;
                }
                let slot_idx = card_idx as u32;
                let slots = match player.inventory_slots(&*host) {
                    Some(s) => s,
                    None => break,
                };
                let existing = slots.iter().find(|(idx, _)| *idx == slot_idx).map(|(_, st)| st);
                let existing_id = existing.map(|st| game::stack_item_id(&*host, st));
                let existing_count = existing.map(|st| st.count()).unwrap_or(0);
                let max_stack = existing
                    .and_then(|st| host.max_stack_size(st.item()))
                    .unwrap_or(rules::MAX_ITEM_EXPORT_STACK);

                let plan = {
                    let buffers = lock(&self.buffers);
                    let buf = buffers.get(&player_uuid);
                    rules::plan_export_slot(
                        target,
                        existing_id.as_deref(),
                        existing_count,
                        max_stack,
                        card,
                        &server_cfg,
                        |id| buf.map(|b| b.amount(id)).unwrap_or(0),
                    )
                };

                let Some((item_id, wanted)) = plan else {
                    continue;
                };
                let Some(mut new_stack) = existing
                    .cloned()
                    .or_else(|| game::make_stack(&*host, &item_id, 1))
                else {
                    continue;
                };
                let item_max = host
                    .max_stack_size(new_stack.item())
                    .unwrap_or(rules::MAX_ITEM_EXPORT_STACK);
                let room = item_max.saturating_sub(existing_count);
                let actual_move = wanted.min(room);
                if actual_move == 0 {
                    continue;
                }

                let taken = lock(&self.buffers)
                    .entry(player_uuid)
                    .or_default()
                    .extract(&item_id, u64::from(actual_move)) as u32;
                if taken == 0 {
                    continue;
                }
                if new_stack.set_count(existing_count + taken).is_ok()
                    && player.set_inventory_slot(host, slot_idx, Some(new_stack)).is_ok()
                {
                    exported_total += u64::from(taken);
                } else {
                    // Refund on write failure to strictly conserve items.
                    lock(&self.buffers)
                        .entry(player_uuid)
                        .or_default()
                        .insert(&item_id, u64::from(taken));
                }
            }
        }

        (imported_total, exported_total)
    }

    fn execute_command(
        &self,
        host: &mut dyn ServerHost,
        source: &CommandSource,
        command: &CommandInvocation,
    ) -> Option<String> {
        let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
        if words.first() != Some(&"ae2iec") {
            return None;
        }
        let CommandSource::Player { player, .. } = source else {
            return Some("ae2iec commands must be run by a player.".to_string());
        };
        let uuid = player.uuid();

        let msg = match words.as_slice() {
            ["ae2iec", "status"] => self.cmd_status(&*host, *player),
            ["ae2iec", "run"] => {
                let (imp, exp) = self.run_player_cards(host, uuid);
                format!("[ae2iec] sweep complete: imported={imp}, exported={exp}")
            }
            ["ae2iec", "buffer"] => self.cmd_buffer(uuid),
            ["ae2iec", "import", "slot"] => {
                let Some(CommandArgumentValue::Integer(slot)) = command.argument("slot") else {
                    return Some("[ae2iec] missing slot argument".into());
                };
                let Some(CommandArgumentValue::Boolean(enabled)) = command.argument("enabled") else {
                    return Some("[ae2iec] missing enabled argument".into());
                };
                self.update_card(host, *player, CardKind::Import, |cfg| {
                    cfg.set_import_slot(*slot as usize, *enabled)?;
                    Ok(format!(
                        "[ae2iec] import slot {slot} = {}",
                        if *enabled { "on" } else { "off" }
                    ))
                })
            }
            ["ae2iec", "import", "filter", "add"] => {
                let Some(CommandArgumentValue::String(item)) = command.argument("item") else {
                    return Some("[ae2iec] missing item argument".into());
                };
                self.update_card(host, *player, CardKind::Import, |cfg| {
                    let added = cfg.add_filter(item)?;
                    Ok(format!(
                        "[ae2iec] import filter {}: {item} ({}/{})",
                        if added { "added" } else { "already present" },
                        cfg.active_filters().len(),
                        cfg.upgrades.active_filter_slots()
                    ))
                })
            }
            ["ae2iec", "import", "filter", "remove"] => {
                let Some(CommandArgumentValue::String(item)) = command.argument("item") else {
                    return Some("[ae2iec] missing item argument".into());
                };
                self.update_card(host, *player, CardKind::Import, |cfg| {
                    let removed = cfg.remove_filter(item);
                    Ok(format!(
                        "[ae2iec] import filter {}: {item}",
                        if removed { "removed" } else { "not found" }
                    ))
                })
            }
            ["ae2iec", "import", "filter", "clear"] => {
                self.update_card(host, *player, CardKind::Import, |cfg| {
                    cfg.clear_filters();
                    Ok("[ae2iec] import filters cleared".into())
                })
            }
            ["ae2iec", "import", "mode"] => {
                let Some(CommandArgumentValue::String(mode)) = command.argument("mode") else {
                    return Some("[ae2iec] missing mode argument".into());
                };
                let is_black = match mode.to_ascii_lowercase().as_str() {
                    "whitelist" | "white" => false,
                    "blacklist" | "black" => true,
                    _ => return Some("[ae2iec] mode must be whitelist or blacklist".into()),
                };
                self.update_card(host, *player, CardKind::Import, |cfg| {
                    cfg.upgrades.inverter = is_black;
                    Ok(format!(
                        "[ae2iec] import mode = {}",
                        if is_black { "Blacklist" } else { "Whitelist" }
                    ))
                })
            }
            ["ae2iec", "export", "slot"] => {
                let Some(CommandArgumentValue::Integer(slot)) = command.argument("slot") else {
                    return Some("[ae2iec] missing slot argument".into());
                };
                let Some(CommandArgumentValue::Integer(count)) = command.argument("count") else {
                    return Some("[ae2iec] missing count argument".into());
                };
                self.update_card(host, *player, CardKind::Export, |cfg| {
                    let clamped = cfg.set_export_slot(*slot as usize, *count)?;
                    Ok(format!("[ae2iec] export slot {slot} target = {clamped}"))
                })
            }
            ["ae2iec", "export", "filter", "add"] => {
                let Some(CommandArgumentValue::String(item)) = command.argument("item") else {
                    return Some("[ae2iec] missing item argument".into());
                };
                self.update_card(host, *player, CardKind::Export, |cfg| {
                    let added = cfg.add_filter(item)?;
                    Ok(format!(
                        "[ae2iec] export filter {}: {item} ({}/{})",
                        if added { "added" } else { "already present" },
                        cfg.active_filters().len(),
                        cfg.upgrades.active_filter_slots()
                    ))
                })
            }
            ["ae2iec", "export", "filter", "remove"] => {
                let Some(CommandArgumentValue::String(item)) = command.argument("item") else {
                    return Some("[ae2iec] missing item argument".into());
                };
                self.update_card(host, *player, CardKind::Export, |cfg| {
                    let removed = cfg.remove_filter(item);
                    Ok(format!(
                        "[ae2iec] export filter {}: {item}",
                        if removed { "removed" } else { "not found" }
                    ))
                })
            }
            ["ae2iec", "export", "filter", "clear"] => {
                self.update_card(host, *player, CardKind::Export, |cfg| {
                    cfg.clear_filters();
                    Ok("[ae2iec] export filters cleared".into())
                })
            }
            ["ae2iec", "picker", "amount"] => {
                let Some(CommandArgumentValue::Integer(count)) = command.argument("count") else {
                    return Some("[ae2iec] missing count argument".into());
                };
                self.update_card(host, *player, CardKind::BlockPicker, |cfg| {
                    let clamped = cfg.set_block_picker_amount(*count);
                    Ok(format!("[ae2iec] Block Picker amount: {clamped}"))
                })
            }
            ["ae2iec", "upgrade"] => {
                let Some(CommandArgumentValue::String(kind_str)) = command.argument("kind") else {
                    return Some("[ae2iec] missing upgrade kind".into());
                };
                let Some(CommandArgumentValue::Integer(count)) = command.argument("count") else {
                    return Some("[ae2iec] missing upgrade count".into());
                };
                let Some(kind) = UpgradeKind::parse(kind_str) else {
                    return Some("[ae2iec] unknown upgrade (capacity|fuzzy|inverter|crafting|speed)".into());
                };
                let Some((slot_idx, card_kind, mut stack)) = game::find_card_slot(&*host, *player, None) else {
                    return Some("[ae2iec] carry an Import or Export Card first".into());
                };
                let upgrade_type = match card_kind {
                    CardKind::Import => UpgradeType::Import,
                    CardKind::Export => UpgradeType::Export,
                    CardKind::BlockPicker => {
                        return Some("[ae2iec] Block Picker Card does not accept upgrades".into());
                    }
                };
                let mut cfg = game::read_card_config(&stack);
                match cfg.upgrades.set(upgrade_type, kind, (*count).max(0) as u8) {
                    Ok(applied) => {
                        game::write_card_config(&mut stack, &cfg);
                        let _ = player.set_inventory_slot(host, slot_idx, Some(stack));
                        format!(
                            "[ae2iec] {} upgrade {} = {applied} (filter slots={})",
                            card_kind.display_name(),
                            kind.as_str(),
                            cfg.upgrades.active_filter_slots()
                        )
                    }
                    Err(e) => format!("[ae2iec] {e}"),
                }
            }
            ["ae2iec", "fuzzy"] => {
                let Some(CommandArgumentValue::String(mode_str)) = command.argument("mode") else {
                    return Some("[ae2iec] missing fuzzy mode".into());
                };
                let Some(mode) = FuzzyMode::parse(mode_str) else {
                    return Some("[ae2iec] unknown fuzzy mode (ignore_all|percent_99|percent_75|percent_50|percent_25)".into());
                };
                let Some((slot_idx, card_kind, mut stack)) = game::find_card_slot(&*host, *player, None) else {
                    return Some("[ae2iec] carry an Import or Export Card first".into());
                };
                let mut cfg = game::read_card_config(&stack);
                cfg.fuzzy_mode = mode;
                game::write_card_config(&mut stack, &cfg);
                let _ = player.set_inventory_slot(host, slot_idx, Some(stack));
                format!("[ae2iec] {} fuzzy mode = {}", card_kind.display_name(), mode.as_str())
            }
            ["ae2iec", "config", "allow_energy"] => {
                let Some(CommandArgumentValue::Boolean(enabled)) = command.argument("enabled") else {
                    return Some("[ae2iec] missing enabled argument".into());
                };
                lock(&self.config).allow_energy_export = *enabled;
                format!("[ae2iec] config allow_energy_export = {enabled}")
            }
            ["ae2iec", "config", "show"] => {
                let cfg = lock(&self.config);
                format!(
                    "[ae2iec] config: allow_energy_export={}, blocked_items={:?}, blocked_fluids={:?}",
                    cfg.allow_energy_export, cfg.blocked_items, cfg.blocked_fluids
                )
            }
            _ => return None,
        };

        Some(msg)
    }

    fn cmd_status(&self, host: &dyn Host, player: PlayerRef) -> String {
        let Some(slots) = player.inventory_slots(host) else {
            return "[ae2iec] no player inventory".into();
        };
        let mut lines = Vec::new();
        for (idx, st) in slots {
            if let Some(kind) = CardKind::from_item_id(&game::stack_item_id(host, &st)) {
                let cfg = game::read_card_config(&st);
                lines.push(format!("[slot {idx}] {}", cfg.summarize(kind)));
            }
        }
        if lines.is_empty() {
            "[ae2iec] no AE2 Import/Export/Block Picker cards in inventory".into()
        } else {
            format!("[ae2iec] {}", lines.join(" ; "))
        }
    }

    fn cmd_buffer(&self, player_uuid: u128) -> String {
        let buffers = lock(&self.buffers);
        let Some(buf) = buffers.get(&player_uuid) else {
            return "[ae2iec] network buffer empty (0 items)".into();
        };
        if buf.is_empty() {
            return "[ae2iec] network buffer empty (0 items)".into();
        }
        let summary: Vec<String> = buf
            .entries()
            .take(12)
            .map(|(k, v)| format!("{k}x{v}"))
            .collect();
        format!(
            "[ae2iec] network buffer ({} total): {}",
            buf.total_items(),
            summary.join(", ")
        )
    }

    fn update_card(
        &self,
        host: &mut dyn ServerHost,
        player: PlayerRef,
        wanted: CardKind,
        f: impl FnOnce(&mut CardConfig) -> Result<String, String>,
    ) -> String {
        let Some((slot_idx, _, mut stack)) = game::find_card_slot(&*host, player, Some(wanted)) else {
            return format!("[ae2iec] no {} found in inventory", wanted.display_name());
        };
        let mut cfg = game::read_card_config(&stack);
        match f(&mut cfg) {
            Ok(msg) => {
                game::write_card_config(&mut stack, &cfg);
                let _ = player.set_inventory_slot(host, slot_idx, Some(stack));
                msg
            }
            Err(err) => format!("[ae2iec] {err}"),
        }
    }
}

/// Item part shared by Import Card, Export Card, and Block Picker Card.
struct CardPart;

#[mod_api::horizon_part]
impl ItemPart for CardPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(server) = host else {
            return None;
        };
        let id = game::stack_item_id(&*server, event.stack);
        let kind = CardKind::from_item_id(&id)?;
        let cfg = game::read_card_config(event.stack);
        game::tell(server, event.player, format!("[ae2iec] {}", cfg.summarize(kind)));
        Some(InteractionResult::SuccessServer)
    }
}

#[derive(Default)]
pub struct Ae2importexportcard {
    state: Arc<State>,
}

#[mod_api::horizon_mod]
impl Hooks for Ae2importexportcard {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let part = Arc::new(CardPart);
        for id in ALL_CARD_IDS {
            let key = r.item_key(id);
            r.attach_item_part(key, "ae2importexportcard:card", part.clone());
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match self.state.execute_command(host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }

    fn player_tick_post(&self, host: HostSide, event: &mut PlayerTickPostEvent) {
        let HostSide::Server(server) = host else {
            return;
        };
        let uuid = event.player.uuid();
        let should_run = {
            let mut counters = lock(&self.state.tick_counters);
            let tick = counters.entry(uuid).or_insert(0);
            *tick = tick.wrapping_add(1);
            *tick % AUTO_TICK_INTERVAL == 0
        };
        if should_run {
            let _ = self.state.run_player_cards(server, uuid);
        }
    }

    fn player_pick_item(&self, host: &mut dyn ServerHost, event: &mut PlayerPickItemEvent<'_>) -> Flow {
        if event.from_entity {
            return Flow::Continue;
        }
        let Some(player) = host.player(event.player) else {
            return Flow::Continue;
        };
        let is_survival = player.game_mode(&*host) == Some(GameMode::Survival);
        let Some((_, _, card_stack)) = game::find_card_slot(&*host, player, Some(CardKind::BlockPicker)) else {
            return Flow::Continue;
        };
        let Some(slots) = player.inventory_slots(&*host) else {
            return Flow::Continue;
        };

        let dim = host.dimension();
        let Some(level) = host.level(dim) else {
            return Flow::Continue;
        };
        let Some(cloned) = player.clone_item_stack(host, level, event.pos, false) else {
            return Flow::Continue;
        };
        let target_id = game::stack_item_id(&*host, &cloned);
        let max_stack = host
            .max_stack_size(cloned.item())
            .unwrap_or(rules::MAX_ITEM_EXPORT_STACK);
        let already = game::inventory_contains_item(&*host, &slots, &target_id);
        let free_slot = game::find_free_main_slot(&slots);
        let card_cfg = game::read_card_config(&card_stack);
        let server_cfg = lock(&self.state.config).clone();
        let avail = lock(&self.state.buffers)
            .get(&event.player)
            .map(|b| b.amount(&target_id))
            .unwrap_or(0);

        match rules::plan_block_pick(
            is_survival,
            &target_id,
            already,
            free_slot.is_some(),
            card_cfg.block_picker_amount,
            max_stack,
            &server_cfg,
            avail,
        ) {
            BlockPickDecision::Ignore => Flow::Continue,
            BlockPickDecision::Extract { item_id, count } => {
                let Some(slot_idx) = free_slot else {
                    return Flow::Continue;
                };
                let taken = lock(&self.state.buffers)
                    .entry(event.player)
                    .or_default()
                    .extract(&item_id, u64::from(count)) as u32;
                if taken == 0 {
                    return Flow::Continue;
                }
                let mut stack = cloned;
                if stack.set_count(taken).is_ok()
                    && player.set_inventory_slot(host, slot_idx, Some(stack)).is_ok()
                {
                    let _ = player.set_selected_slot(host, (slot_idx as usize).min(8));
                    Flow::Cancel
                } else {
                    lock(&self.state.buffers)
                        .entry(event.player)
                        .or_default()
                        .insert(&item_id, u64::from(taken));
                    Flow::Continue
                }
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
        let entries = vec![ModEntry::new(
            "ae2importexportcard",
            Box::new(Ae2importexportcard::default()),
        )];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert_eq!(ALL_CARD_IDS.len(), 3);
            assert_eq!(COMMANDS.len(), 17);
        });
    }

    #[test]
    fn commands_register_expected_usages() {
        let mod_impl = Ae2importexportcard::default();
        let mut host = FakeHost::new();
        let mut cmds = Vec::new();
        let mut event = RegisterCommandsEvent { commands: &mut cmds };
        mod_impl.register_commands(&mut host, &mut event);
        assert_eq!(cmds.len(), COMMANDS.len());
    }

    #[test]
    fn network_buffer_state_conserves_items_across_calls() {
        let state = State::default();
        let p = 42u128;
        lock(&state.buffers)
            .entry(p)
            .or_default()
            .insert("minecraft:stone", 100);
        assert_eq!(
            state.cmd_buffer(p),
            "[ae2iec] network buffer (100 total): minecraft:stonex100"
        );
        let taken = lock(&state.buffers)
            .entry(p)
            .or_default()
            .extract("minecraft:stone", 64);
        assert_eq!(taken, 64);
        assert_eq!(
            state.cmd_buffer(p),
            "[ae2iec] network buffer (36 total): minecraft:stonex36"
        );
        let empty = state.cmd_buffer(99u128);
        assert_eq!(empty, "[ae2iec] network buffer empty (0 items)");
    }

    #[test]
    fn card_config_roundtrips_through_item_components() {
        let mut cfg = CardConfig::default();
        cfg.upgrades.set(UpgradeType::Export, UpgradeKind::Capacity, 2).unwrap();
        cfg.upgrades.set(UpgradeType::Export, UpgradeKind::Speed, 1).unwrap();
        cfg.fuzzy_mode = FuzzyMode::Percent75;
        cfg.add_filter("minecraft:cobblestone").unwrap();
        cfg.add_filter("minecraft:torch").unwrap();
        cfg.set_export_slot(0, 32).unwrap();
        cfg.set_curio_slot("curio:0", 12);
        cfg.set_block_picker_amount(16);

        let entries = vec![ModEntry::new(
            "ae2importexportcard",
            Box::new(Ae2importexportcard::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let card_id = Identifier::parse(rules::EXPORT_CARD_ID).unwrap();
            host.registries.resolve_items([card_id.clone()]).unwrap();
            let key = host.item_key(&card_id).unwrap();
            let mut stack = ItemStack::new(key, 1).unwrap();
            game::write_card_config(&mut stack, &cfg);
            let decoded = game::read_card_config(&stack);
            assert_eq!(decoded, cfg);
        });
    }

    #[test]
    fn console_command_is_politely_rejected() {
        let state = State::default();
        let mut host = FakeHost::new();
        let src = CommandSource::Console {
            permission: PermissionLevel::Owners,
        };
        let inv = CommandInvocation::new(
            vec!["ae2iec".into(), "status".into()],
            Vec::new(),
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let out = state.execute_command(&mut host, &src, &inv);
        assert_eq!(out.as_deref(), Some("ae2iec commands must be run by a player."));
    }
}
