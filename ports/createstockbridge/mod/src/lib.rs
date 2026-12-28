//! Horizon port of Create Stock Bridge (`createstockbridge`).
//!
//! Pure domain rules, constants, inventory routing, package batching, and stock network
//! aggregation live in [`rules`] (zero Horizon types, unit-tested in `tests/logic`).
//! Horizon `Hooks`, `Parts`, `Registrar`, NBT persistence, and `/stockbridge` commands
//! live here and in `game.rs`.

pub mod rules;
mod game;

use game::lock;
use mod_api::*;
use rules::{
    AE_BRIDGE_BLOCK, BridgeNetwork, BridgePos, BridgeState, DEFAULT_MAX_STACK_SIZE,
    EXTRACT_SLOTS, INSERT_SLOTS, REQUEST_PATTERN_ITEM, TOTAL_SLOTS,
};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// Shared runtime state across global hooks and block-entity parts.
#[derive(Default)]
pub struct BridgeRuntime {
    network: Mutex<BridgeNetwork>,
    /// Last observed server tick counter (used when block-entity ticks stagger syncs).
    tick: Mutex<i64>,
    /// Pending redstone power updates detected in `neighbor_changed`, applied on next BE tick.
    pending_redstone: Mutex<BTreeMap<BridgePos, u8>>,
    /// Pending command edits (`address`, `priority`, `freq`, `request`, `stock`) applied on next BE tick.
    pending_ops: Mutex<BTreeMap<BridgePos, Vec<PendingOp>>>,
}

#[derive(Clone, Debug)]
enum PendingOp {
    SetAddress(String),
    SetPriority(i32),
    SetFreq(u128),
    PushRequest(String, i64),
    AddStock(String, i64),
}

impl BridgeRuntime {
    fn queue_op(&self, pos: BridgePos, op: PendingOp) {
        lock(&self.pending_ops).entry(pos).or_default().push(op);
    }

    fn take_ops(&self, pos: &BridgePos) -> Vec<PendingOp> {
        lock(&self.pending_ops).remove(pos).unwrap_or_default()
    }

    fn apply_ops(&self, pos: &BridgePos, state: &mut BridgeState) -> bool {
        let mut changed = false;
        if let Some(power) = lock(&self.pending_redstone).remove(pos)
            && state.redstone_power != power
        {
            state.set_redstone_power(power);
            changed = true;
        }
        for op in self.take_ops(pos) {
            match op {
                PendingOp::SetAddress(addr) => {
                    let clean = rules::sanitize_address(&addr);
                    if state.recipe_address != clean {
                        state.recipe_address = clean;
                        changed = true;
                    }
                }
                PendingOp::SetPriority(prio) => {
                    if state.priority != prio {
                        state.set_priority(prio);
                        changed = true;
                    }
                }
                PendingOp::SetFreq(freq) => {
                    if state.freq_id != freq {
                        state.freq_id = freq;
                        changed = true;
                    }
                }
                PendingOp::PushRequest(item, count) => {
                    if state.push_pattern(&item, &[count]) {
                        changed = true;
                    }
                }
                PendingOp::AddStock(item, count) => {
                    if count > 0 && rules::is_valid_id(&item) {
                        state.ingest_local_stock(&item, count);
                        changed = true;
                    }
                }
            }
        }
        changed
    }
}

/// Build the 18-slot `ModContainer` matching `StockBridgeInventory` (0..9 insert, 9..18 extract).
fn bridge_container() -> ModContainer {
    let all_slots: Vec<usize> = (0..TOTAL_SLOTS).collect();
    ModContainer {
        slots: TOTAL_SLOTS,
        faces: [
            all_slots.clone(),
            all_slots.clone(),
            all_slots.clone(),
            all_slots.clone(),
            all_slots.clone(),
            all_slots,
        ],
        inputs: (0..INSERT_SLOTS).collect(),
        outputs: (INSERT_SLOTS..TOTAL_SLOTS).collect(),
        menu: None,
    }
}

/// Commands exposed by the mod (since AE2's `csb_bridge.json` screen runtime is not present standalone).
const COMMANDS: &[&str] = &[
    "stockbridge status",
    "stockbridge links",
    "stockbridge info <pos:block_pos>",
    "stockbridge address <pos:block_pos> <address:text>",
    "stockbridge priority <pos:block_pos> <priority:integer>",
    "stockbridge bind <pos:block_pos> <freq:word>",
    "stockbridge request <pos:block_pos> <item:id> <count:integer(1,576)>",
    "stockbridge stock <pos:block_pos> <item:id> <count:integer(1,4096)>",
];

#[derive(Default)]
pub struct Createstockbridge {
    runtime: Arc<BridgeRuntime>,
}

#[mod_api::horizon_mod]
impl Hooks for Createstockbridge {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let be_key = r
            .block_entity_type("ae_bridge")
            .blocks(&[AE_BRIDGE_BLOCK])
            .build();
        let part = BridgeBlockEntityPart(self.runtime.clone());
        let _ = r.block_entity_part(&be_key, part);

        let block_key = r.block_key(AE_BRIDGE_BLOCK);
        r.block_container(&block_key, bridge_container());

        let pattern_key = r.item_key(REQUEST_PATTERN_ITEM);
        r.item_part(pattern_key, RequestPatternPart);
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match handle_command(&self.runtime, host, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }

    fn server_tick(&self, _host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            let mut t = lock(&self.runtime.tick);
            *t = t.saturating_add(1);
        }
    }
}

fn handle_command(rt: &BridgeRuntime, _host: &mut dyn ServerHost, cmd: &CommandInvocation) -> Option<String> {
    let lits: Vec<&str> = cmd.literals.iter().map(String::as_str).collect();
    let dim = game::dim_string(cmd.dimension);
    match lits.as_slice() {
        ["stockbridge", "status"] => {
            let net = lock(&rt.network);
            let freqs = net.active_frequencies();
            Some(format!(
                "Create Stock Bridge: {} bridge(s) registered, {} active frequency(s), tick={}",
                net.bridge_count(),
                freqs.len(),
                *lock(&rt.tick),
            ))
        }
        ["stockbridge", "links"] => {
            let net = lock(&rt.network);
            let freqs = net.active_frequencies();
            if freqs.is_empty() {
                return Some("Create Stock Bridge: no bound stock network frequencies.".to_owned());
            }
            let list: Vec<String> = freqs.iter().map(|&f| rules::format_uuid(f)).collect();
            Some(format!("Active frequencies ({}): {}", list.len(), list.join(", ")))
        }
        ["stockbridge", "info", ..] => {
            let pos = arg_block_pos(&cmd.arguments, 0)?;
            let bpos = BridgePos::new(dim, pos);
            let state = lock(&rt.network).get(&bpos).cloned();
            match state {
                Some(s) => Some(game::format_bridge_summary(pos, &s)),
                None => Some(format!(
                    "No active AE Stock Bridge tracked at {},{},{} (place createstockbridge:ae_bridge and let it tick).",
                    pos[0], pos[1], pos[2]
                )),
            }
        }
        ["stockbridge", "address", ..] => {
            let pos = arg_block_pos(&cmd.arguments, 0)?;
            let raw = arg_string(&cmd.arguments, 1)?;
            let clean = rules::sanitize_address(&raw);
            let bpos = BridgePos::new(dim, pos);
            if let Some(st) = lock(&rt.network).get_mut(&bpos) {
                st.set_address(&clean);
            }
            rt.queue_op(bpos, PendingOp::SetAddress(clean.clone()));
            Some(format!(
                "Set AE Stock Bridge address at {},{},{} to '{}'.",
                pos[0], pos[1], pos[2], clean
            ))
        }
        ["stockbridge", "priority", ..] => {
            let pos = arg_block_pos(&cmd.arguments, 0)?;
            let prio = arg_i32(&cmd.arguments, 1)?;
            let bpos = BridgePos::new(dim, pos);
            if let Some(st) = lock(&rt.network).get_mut(&bpos) {
                st.set_priority(prio);
            }
            rt.queue_op(bpos, PendingOp::SetPriority(prio));
            Some(format!(
                "Set AE Stock Bridge priority at {},{},{} to {}.",
                pos[0], pos[1], pos[2], prio
            ))
        }
        ["stockbridge", "bind", ..] => {
            let pos = arg_block_pos(&cmd.arguments, 0)?;
            let raw = arg_string(&cmd.arguments, 1)?;
            let freq = if raw.eq_ignore_ascii_case("new") {
                rules::derive_freq_id(&dim, pos)
            } else if raw.eq_ignore_ascii_case("clear") || raw.eq_ignore_ascii_case("none") {
                0
            } else {
                match rules::parse_freq_id(&raw) {
                    Some(f) => f,
                    None => {
                        return Some(format!(
                            "Invalid frequency '{raw}'. Use a UUID, integer, 'new', or 'clear'."
                        ));
                    }
                }
            };
            let bpos = BridgePos::new(dim, pos);
            if let Some(st) = lock(&rt.network).get_mut(&bpos) {
                st.freq_id = freq;
            }
            rt.queue_op(bpos, PendingOp::SetFreq(freq));
            Some(format!(
                "Bound AE Stock Bridge at {},{},{} to frequency {}.",
                pos[0],
                pos[1],
                pos[2],
                if freq == 0 {
                    "<unbound>".to_owned()
                } else {
                    rules::format_uuid(freq)
                }
            ))
        }
        ["stockbridge", "request", ..] => {
            let pos = arg_block_pos(&cmd.arguments, 0)?;
            let item = arg_string(&cmd.arguments, 1)?;
            let count = arg_i32(&cmd.arguments, 2)?;
            if !rules::is_valid_id(&item) || count <= 0 {
                return Some(format!("Invalid request: item='{item}' count={count}"));
            }
            let bpos = BridgePos::new(dim, pos);
            if let Some(st) = lock(&rt.network).get_mut(&bpos) {
                st.push_pattern(&item, &[i64::from(count)]);
            }
            rt.queue_op(bpos, PendingOp::PushRequest(item.clone(), i64::from(count)));
            Some(format!(
                "Queued virtual pattern request for {count}x {item} at {},{},{}.",
                pos[0], pos[1], pos[2]
            ))
        }
        ["stockbridge", "stock", ..] => {
            let pos = arg_block_pos(&cmd.arguments, 0)?;
            let item = arg_string(&cmd.arguments, 1)?;
            let count = arg_i32(&cmd.arguments, 2)?;
            if !rules::is_valid_id(&item) || count <= 0 {
                return Some(format!("Invalid stock entry: item='{item}' count={count}"));
            }
            let bpos = BridgePos::new(dim, pos);
            if let Some(st) = lock(&rt.network).get_mut(&bpos) {
                st.ingest_local_stock(&item, i64::from(count));
            }
            rt.queue_op(bpos, PendingOp::AddStock(item.clone(), i64::from(count)));
            Some(format!(
                "Added {count}x {item} to bridge stock buffer at {},{},{}.",
                pos[0], pos[1], pos[2]
            ))
        }
        _ => None,
    }
}

fn arg_block_pos(args: &[CommandArgument], index: usize) -> Option<[i32; 3]> {
    match args.get(index)?.value {
        CommandArgumentValue::BlockPos(p) => Some(p),
        _ => None,
    }
}

fn arg_string(args: &[CommandArgument], index: usize) -> Option<String> {
    match &args.get(index)?.value {
        CommandArgumentValue::String(s) => Some(s.clone()),
        _ => None,
    }
}

fn arg_i32(args: &[CommandArgument], index: usize) -> Option<i32> {
    match args.get(index)?.value {
        CommandArgumentValue::Integer(v) => Some(v),
        _ => None,
    }
}

/// Block + block-entity part attached to `createstockbridge:ae_bridge`.
pub struct BridgeBlockEntityPart(pub Arc<BridgeRuntime>);

#[mod_api::horizon_part]
impl BlockPart for BridgeBlockEntityPart {
    fn neighbor_changed(&self, level: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let signal = level.best_neighbor_signal(pos).clamp(0, 15) as u8;
        let bpos = BridgePos::new(game::level_dim_string(event.dimension), pos);
        lock(&self.0.pending_redstone).insert(bpos, signal);
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let bpos = BridgePos::new(game::level_dim_string(event.click.dimension), event.click.pos);
        let msg = match lock(&self.0.network).get(&bpos) {
            Some(state) => game::format_bridge_summary(event.click.pos, state),
            None => format!(
                "[AE Stock Bridge @ {},{},{}] initializing — use /stockbridge info|address|priority|bind.",
                event.click.pos[0], event.click.pos[1], event.click.pos[2]
            ),
        };
        game::tell(host, event.click.player, msg);
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for BridgeBlockEntityPart {
    fn block_entity(&self, _level: LevelSide, _event: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(game::initial_bridge_nbt())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let dim = host.dimension().to_owned();
        let bpos = BridgePos::new(dim, event.pos);
        let mut state = game::read_bridge_nbt(&event.entity.nbt);
        let mut changed = self.0.apply_ops(&bpos, &mut state);

        // 1. Drain insert slots (0..9) into local stock buffer (mirrors AEStockBridgeBlockEntity.tick()).
        for slot in 0..INSERT_SLOTS {
            if let Some(stack) = event.entity.items.get(slot).and_then(Option::as_ref) {
                let count = stack.count() as i64;
                if count > 0 {
                    let item_id = game::stack_item_id(&*host, stack);
                    if !item_id.is_empty() {
                        state.ingest_local_stock(&item_id, count);
                        event.entity.items[slot] = None;
                        changed = true;
                    }
                }
            }
        }

        // 2. Keep network registry up to date.
        let now = *lock(&self.0.tick);
        let is_sync = rules::should_sync_tick(now, event.pos);
        let fulfilled = {
            let mut net = lock(&self.0.network);
            let is_new = net.get(&bpos).is_none();
            net.upsert(bpos.clone(), state.clone());
            if is_new {
                changed = true;
            }
            if is_sync && state.freq_id != 0 {
                let summary = net.aggregate_summary(state.freq_id, &bpos);
                let dispatched = state.process_sync_tick(&summary.items, |_| DEFAULT_MAX_STACK_SIZE);
                if !dispatched.is_empty() {
                    let got = net.fulfill_requests(&bpos, state.freq_id, &dispatched);
                    net.upsert(bpos.clone(), state.clone());
                    changed = true;
                    got
                } else {
                    Vec::new()
                }
            } else {
                Vec::new()
            }
        };

        // 3. Place fulfilled items into extract buffer (9..18); any overflow stays in local stock.
        for (item_id, count) in fulfilled {
            let mut rem = count.clamp(0, i64::from(i32::MAX)) as u32;
            for slot in INSERT_SLOTS..(INSERT_SLOTS + EXTRACT_SLOTS) {
                if rem == 0 {
                    break;
                }
                if event.entity.items.get(slot).is_some_and(Option::is_none) {
                    let take = rem.min(DEFAULT_MAX_STACK_SIZE as u32);
                    if let Some(stack) = game::make_stack(&*host, &item_id, take) {
                        event.entity.items[slot] = Some(stack);
                        rem -= take;
                        changed = true;
                    } else {
                        break;
                    }
                }
            }
            if rem > 0 {
                state.ingest_local_stock(&item_id, i64::from(rem));
                lock(&self.0.network).upsert(bpos.clone(), state.clone());
                changed = true;
            }
        }

        if changed {
            game::write_bridge_nbt(&mut event.entity.nbt, &state);
            *event.reply = BlockEntityTickReply::Changed;
        } else {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }

    fn block_entity_update_tag(&self, event: &mut BlockEntityUpdateTagEvent<'_>) -> Option<Compound> {
        Some(game::bridge_update_tag(&event.entity.nbt))
    }
}

/// Item part for `createstockbridge:request_pattern` (virtual AE request pattern placeholder).
pub struct RequestPatternPart;

#[mod_api::horizon_part]
impl ItemPart for RequestPatternPart {
    fn tooltip(&self, _host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        event.lines.push((Text::literal("Item in Remote System"), 0xFFAAAAAA));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(
            "createstockbridge",
            Box::new(Createstockbridge::default()),
        )];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(AE_BRIDGE_BLOCK));
            assert!(rules::is_valid_id(REQUEST_PATTERN_ITEM));
            assert_eq!(bridge_container().slots, TOTAL_SLOTS);
            assert_eq!(bridge_container().inputs.len(), INSERT_SLOTS);
            assert_eq!(bridge_container().outputs.len(), EXTRACT_SLOTS);
        });
    }

    #[test]
    fn nbt_round_trip_preserves_bridge_state() {
        let mut state = BridgeState::new(rules::derive_freq_id("minecraft:overworld", [10, 64, -4]));
        state.set_address("frogport_main");
        state.set_priority(250);
        state.set_redstone_power(15);
        state.push_pattern("minecraft:iron_ingot", &[16, 32]);
        state.ingest_local_stock("minecraft:copper_ingot", 128);

        let mut nbt = Compound::new();
        game::write_bridge_nbt(&mut nbt, &state);
        let decoded = game::read_bridge_nbt(&nbt);

        assert_eq!(decoded.freq_id, state.freq_id);
        assert_eq!(decoded.recipe_address, "frogport_main");
        assert_eq!(decoded.priority, 250);
        assert_eq!(decoded.redstone_power, 15);
        assert!(!decoded.is_packager_enabled());
        assert_eq!(decoded.item_requests.get("minecraft:iron_ingot"), Some(&48));
        assert_eq!(decoded.local_stock.get("minecraft:copper_ingot"), Some(&128));
    }

    #[test]
    fn commands_register_and_execute_on_fake_host() {
        let mod_inst = Createstockbridge::default();
        let mut host = FakeHost::new();
        let mut cmds = Vec::new();
        let mut reg_ev = RegisterCommandsEvent { commands: &mut cmds };
        mod_inst.register_commands(&mut host, &mut reg_ev);
        assert!(cmds.len() >= 8);

        let src = CommandSource::Console { permission: PermissionLevel::Admins };
        let status_inv = CommandInvocation::new(
            vec!["stockbridge".into(), "status".into()],
            vec![],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let mut ev = RunModCommandEvent {
            source: &src,
            command: &status_inv,
            cancelled: false,
        };
        assert_eq!(mod_inst.run_mod_command(&mut host, &mut ev), Flow::Cancel);

        let addr_inv = CommandInvocation::new(
            vec!["stockbridge".into(), "address".into()],
            vec![
                CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos([1, 64, 2])),
                CommandArgument::new("address".into(), CommandArgumentValue::String("warehouse_north".into())),
            ],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let mut ev2 = RunModCommandEvent {
            source: &src,
            command: &addr_inv,
            cancelled: false,
        };
        assert_eq!(mod_inst.run_mod_command(&mut host, &mut ev2), Flow::Cancel);
        assert_eq!(
            lock(&mod_inst.runtime.pending_ops).len(),
            1,
            "address command should queue pending op for BE at 1,64,2"
        );
    }
}
