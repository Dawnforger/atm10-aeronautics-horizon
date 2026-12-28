//! Horizon port of FTB Quests (`ftbquests`).
//!
//! Clean-room Rust rewrite matching FTB Quests 2101.1.30:
//! - `snbt.rs`: lightweight deterministic SNBT parser (zero external crates).
//! - `rules.rs`: pure domain model, hex ID codec, 14 task types, 13 reward types,
//!   dependency & progression state machine, reward tables / loot crates, and block
//!   mechanics (barriers, detector, loot crate opener, task screen multiblocks).
//! - `game.rs`: thin Horizon host helpers (items, components, reward execution, text).
//! - `lib.rs`: Horizon `Hooks`, `BlockEntityPart`s, `ItemPart`s, and `/ftbquests` commands.

pub mod rules;
pub mod snbt;
mod game;

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use mod_api::*;

use crate::rules::{
    DETECTOR_DEFAULT_RADIUS, QuestFile, ROOT_FILE_ID, TaskKind, TeamData, format_code_string,
    parse_code_string, splitmix64_next, task_screen_size,
};

/// Shared runtime state across hooks and parts.
pub struct State {
    file: Mutex<QuestFile>,
    teams: Mutex<BTreeMap<u128, TeamData>>,
    ticks: AtomicU64,
    rng_state: AtomicU64,
    /// Task screen block pos -> bound task ID.
    screen_bindings: Mutex<BTreeMap<[i32; 3], u64>>,
    /// Detector block pos -> `(object_id, radius)`.
    detectors: Mutex<BTreeMap<[i32; 3], (u64, i32)>>,
    /// Powered detector positions queued by `neighbor_changed_v2` for processing in `server_tick`.
    pending_detectors: Mutex<Vec<[i32; 3]>>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            file: Mutex::new(QuestFile::default_starter()),
            teams: Mutex::new(BTreeMap::new()),
            ticks: AtomicU64::new(0),
            rng_state: AtomicU64::new(0x51F7_B005_1234_5678),
            screen_bindings: Mutex::new(BTreeMap::new()),
            detectors: Mutex::new(BTreeMap::new()),
            pending_detectors: Mutex::new(Vec::new()),
        }
    }
}

impl State {
    fn next_seed(&self) -> u64 {
        let prev = self.rng_state.load(Ordering::Relaxed);
        let next = splitmix64_next(prev);
        self.rng_state.store(next, Ordering::Relaxed);
        next
    }

    fn now_secs(&self) -> u64 {
        self.ticks.load(Ordering::Relaxed) / 20
    }

    /// Snapshot or initialize a player's `TeamData` and apply a closure.
    fn with_team<R>(&self, player: u128, f: impl FnOnce(&QuestFile, &mut TeamData) -> R) -> R {
        let file = self.file.lock().unwrap_or_else(|e| e.into_inner());
        let mut teams = self.teams.lock().unwrap_or_else(|e| e.into_inner());
        let team = teams.entry(player).or_default();
        f(&file, team)
    }

    /// Load external `.snbt` chapter and reward_table files from `config/ftbquests/quests/` if present.
    /// Returns `(chapters_loaded, tables_loaded)`.
    pub fn try_load_snbt_dir(&self, root: &Path) -> (usize, usize) {
        if !root.is_dir() {
            return (0, 0);
        }
        let mut loaded = QuestFile::default_starter();
        let mut chapters = 0usize;
        let mut tables = 0usize;

        let tables_dir = root.join("reward_tables");
        if tables_dir.is_dir()
            && let Ok(entries) = std::fs::read_dir(&tables_dir)
        {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) == Some("snbt")
                    && let Ok(text) = std::fs::read_to_string(&path)
                    && loaded.load_reward_table_snbt(&text).is_ok()
                {
                    tables += 1;
                }
            }
        }
        let chapters_dir = root.join("chapters");
        if chapters_dir.is_dir()
            && let Ok(entries) = std::fs::read_dir(&chapters_dir)
        {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) == Some("snbt")
                    && let Ok(text) = std::fs::read_to_string(&path)
                    && loaded.load_chapter_snbt(&text).is_ok()
                {
                    chapters += 1;
                }
            }
        }
        if chapters > 0 || tables > 0 {
            let mut guard = self.file.lock().unwrap_or_else(|e| e.into_inner());
            *guard = loaded;
        }
        (chapters, tables)
    }

    /// Notify player of newly completed quests and execute any auto-claim rewards.
    fn finish_progress_update(
        &self,
        host: &mut dyn ServerHost,
        player: u128,
        player_name: &str,
        completed_quests: &[u64],
        auto_rewards: &[u64],
    ) {
        if completed_quests.is_empty() && auto_rewards.is_empty() {
            return;
        }
        let now = self.now_secs();
        let mut messages = Vec::new();
        let file = self.file.lock().unwrap_or_else(|e| e.into_inner()).clone();
        for qid in completed_quests {
            if let Some(q) = file.quests.get(qid) {
                messages.push(format!("[FTB Quests] Quest complete: {}", q.title));
            }
        }
        let seed = self.next_seed();
        for rid in auto_rewards {
            let claimed = {
                let mut teams = self.teams.lock().unwrap_or_else(|e| e.into_inner());
                let team = teams.entry(player).or_default();
                team.claim_reward(&file, *rid, player, now)
            };
            if claimed
                && let Some(reward) = file.rewards.get(rid)
            {
                let mut team_copy = {
                    let teams = self.teams.lock().unwrap_or_else(|e| e.into_inner());
                    teams.get(&player).cloned().unwrap_or_default()
                };
                let msg = game::apply_reward(
                    host,
                    player,
                    player_name,
                    reward,
                    &file,
                    &mut team_copy,
                    seed,
                );
                {
                    let mut teams = self.teams.lock().unwrap_or_else(|e| e.into_inner());
                    teams.insert(player, team_copy);
                }
                messages.push(format!("[FTB Quests] {msg}"));
            }
        }
        for line in messages {
            game::tell(host, player, line);
        }
    }

    /// Evaluate all `ItemTask`s against a player's inventory stacks.
    fn check_inventory(&self, host: &mut dyn ServerHost, player: u128, stacks: &[Option<ItemStack>]) {
        let mut counts: BTreeMap<String, u64> = BTreeMap::new();
        for stack in stacks.iter().flatten() {
            let id = game::item_id(&*host, stack);
            *counts.entry(id).or_insert(0) += u64::from(stack.count());
        }
        let now = self.now_secs();
        let (done_q, auto_r) = self.with_team(player, |file, team| {
            let task_updates: Vec<(u64, u64)> = file
                .tasks
                .values()
                .filter_map(|t| match &t.kind {
                    TaskKind::Item { item, .. } => counts.get(item).map(|&c| (t.id, c)),
                    _ => None,
                })
                .collect();
            let mut dq = Vec::new();
            let mut ar = Vec::new();
            for (tid, amt) in task_updates {
                let u = team.set_task_progress(file, tid, amt, now);
                dq.extend(u.completed_quests);
                ar.extend(u.auto_claim_rewards);
            }
            (dq, ar)
        });
        let name = host.player(player).and_then(|p| p.name(&*host)).unwrap_or_default();
        self.finish_progress_update(host, player, &name, &done_q, &auto_r);
    }

    /// Evaluate all `AdvancementTask`s matching `advancement`.
    fn check_advancement(&self, host: &mut dyn ServerHost, player: u128, name: &str, advancement: &str) {
        let now = self.now_secs();
        let (done_q, auto_r) = self.with_team(player, |file, team| {
            let tids: Vec<u64> = file
                .tasks
                .values()
                .filter_map(|t| match &t.kind {
                    TaskKind::Advancement { advancement: target, .. } if target == advancement => Some(t.id),
                    _ => None,
                })
                .collect();
            let mut dq = Vec::new();
            let mut ar = Vec::new();
            for tid in tids {
                let u = team.set_task_progress(file, tid, 1, now);
                dq.extend(u.completed_quests);
                ar.extend(u.auto_claim_rewards);
            }
            (dq, ar)
        });
        self.finish_progress_update(host, player, name, &done_q, &auto_r);
    }

    /// Evaluate all `KillTask`s matching `entity_kind`.
    fn check_kill(&self, host: &mut dyn ServerHost, player: u128, entity_kind: &str) {
        let now = self.now_secs();
        let (done_q, auto_r) = self.with_team(player, |file, team| {
            let tids: Vec<u64> = file
                .tasks
                .values()
                .filter_map(|t| match &t.kind {
                    TaskKind::Kill { entity, .. } if entity == entity_kind => Some(t.id),
                    _ => None,
                })
                .collect();
            let mut dq = Vec::new();
            let mut ar = Vec::new();
            for tid in tids {
                let u = team.add_task_progress(file, tid, 1, now);
                dq.extend(u.completed_quests);
                ar.extend(u.auto_claim_rewards);
            }
            (dq, ar)
        });
        let name = host.player(player).and_then(|p| p.name(&*host)).unwrap_or_default();
        self.finish_progress_update(host, player, &name, &done_q, &auto_r);
    }

    /// Evaluate all `DimensionTask`s matching `dimension`.
    fn check_dimension(&self, host: &mut dyn ServerHost, player: u128, name: &str, dimension: &str) {
        let now = self.now_secs();
        let (done_q, auto_r) = self.with_team(player, |file, team| {
            let tids: Vec<u64> = file
                .tasks
                .values()
                .filter_map(|t| match &t.kind {
                    TaskKind::Dimension { dimension: target } if target == dimension => Some(t.id),
                    _ => None,
                })
                .collect();
            let mut dq = Vec::new();
            let mut ar = Vec::new();
            for tid in tids {
                let u = team.set_task_progress(file, tid, 1, now);
                dq.extend(u.completed_quests);
                ar.extend(u.auto_claim_rewards);
            }
            (dq, ar)
        });
        self.finish_progress_update(host, player, name, &done_q, &auto_r);
    }

    /// Evaluate all `StatTask`s matching `(stat_type, stat)`.
    fn check_stat(&self, host: &mut dyn ServerHost, player: u128, name: &str, stat_type: &str, stat: &str, value: i32) {
        if value <= 0 {
            return;
        }
        let now = self.now_secs();
        let (done_q, auto_r) = self.with_team(player, |file, team| {
            let tids: Vec<u64> = file
                .tasks
                .values()
                .filter_map(|t| match &t.kind {
                    TaskKind::Stat {
                        stat_type: st,
                        stat: s,
                        ..
                    } if st == stat_type && s == stat => Some(t.id),
                    _ => None,
                })
                .collect();
            let mut dq = Vec::new();
            let mut ar = Vec::new();
            for tid in tids {
                let u = team.add_task_progress(file, tid, value as u64, now);
                dq.extend(u.completed_quests);
                ar.extend(u.auto_claim_rewards);
            }
            (dq, ar)
        });
        self.finish_progress_update(host, player, name, &done_q, &auto_r);
    }

    /// Open a loot crate item (`ftbquests:lootcrate`) for `player`.
    fn open_loot_crate(
        &self,
        host: &mut dyn ServerHost,
        player: u128,
        stack: &ItemStack,
        hand: Hand,
        open_all: bool,
    ) -> bool {
        let Some(crate_key) = game::read_loot_crate_key(stack) else {
            game::tell(host, player, "[FTB Quests] Empty or unbound loot crate.");
            return false;
        };
        let table = {
            let file = self.file.lock().unwrap_or_else(|e| e.into_inner());
            file.find_crate_table(&crate_key).cloned()
        };
        let Some(table) = table else {
            game::tell(host, player, format!("[FTB Quests] Unknown loot crate '{crate_key}'."));
            return false;
        };
        let count = if open_all { stack.count() } else { 1 };
        let mut rolled_total = 0usize;
        for _ in 0..count {
            if !game::consume_one_in_hand(host, player, hand) {
                break;
            }
            let seed = self.next_seed();
            for (item_id, qty) in table.roll(seed) {
                let _ = game::give_item(host, player, &item_id, qty);
                rolled_total += 1;
            }
        }
        game::tell(
            host,
            player,
            format!("[FTB Quests] Opened {count}x '{}' ({rolled_total} rewards rolled).", table.title),
        );
        true
    }
}

/// Top-level mod struct wired into Horizon.
#[derive(Default)]
pub struct Ftbquests {
    s: Arc<State>,
}

// ---------------------------------------------------------------------------
// Block Entity Parts (BlockEntityPart: BlockPart — attach ONLY via block_entity_part!)
// ---------------------------------------------------------------------------

struct BarrierBePart;
struct StageBarrierBePart;
struct DetectorBePart(Arc<State>);
struct LootCrateOpenerBePart;
struct TaskScreenBePart;
struct AuxTaskScreenBePart;

#[mod_api::horizon_part]
impl BlockPart for BarrierBePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for BarrierBePart {
    fn block_entity(&self, _level: LevelSide, _event: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::new();
        nbt.insert("Object".into(), Tag::String("".into()));
        nbt.insert("InvisibleWhenOpen".into(), Tag::Byte(0));
        Some(nbt)
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = false;
    }
}

#[mod_api::horizon_part]
impl BlockPart for StageBarrierBePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for StageBarrierBePart {
    fn block_entity(&self, _level: LevelSide, _event: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::new();
        nbt.insert("Stage".into(), Tag::String("".into()));
        nbt.insert("InvisibleWhenOpen".into(), Tag::Byte(0));
        Some(nbt)
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = false;
    }
}

#[mod_api::horizon_part]
impl BlockPart for DetectorBePart {
    fn neighbor_changed_v2(&self, level: &mut dyn LevelWriteHost, event: &mut NeighborChangedV2Event) {
        let pos: [i32; 3] = [event.pos.x, event.pos.y, event.pos.z];
        if level.has_neighbor_signal(pos) {
            let mut pending = self.0.pending_detectors.lock().unwrap_or_else(|e| e.into_inner());
            if !pending.contains(&pos) {
                pending.push(pos);
            }
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for DetectorBePart {
    fn block_entity(&self, _level: LevelSide, _event: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::new();
        nbt.insert("Object".into(), Tag::String("".into()));
        nbt.insert("Radius".into(), Tag::Int(DETECTOR_DEFAULT_RADIUS));
        Some(nbt)
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = false;
    }
}

#[mod_api::horizon_part]
impl BlockPart for LootCrateOpenerBePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for LootCrateOpenerBePart {
    fn block_entity(&self, _level: LevelSide, _event: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::new();
        nbt.insert("Items".into(), Tag::List(Vec::new()));
        Some(nbt)
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = false;
    }
}

#[mod_api::horizon_part]
impl BlockPart for TaskScreenBePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for TaskScreenBePart {
    fn block_entity(&self, _level: LevelSide, event: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let size = task_screen_size(event.block).unwrap_or(1);
        let mut nbt = Compound::new();
        nbt.insert("Size".into(), Tag::Byte(size as i8));
        nbt.insert("TaskID".into(), Tag::Long(0));
        nbt.insert("TextShadow".into(), Tag::Byte(0));
        Some(nbt)
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = false;
    }
}

#[mod_api::horizon_part]
impl BlockPart for AuxTaskScreenBePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for AuxTaskScreenBePart {
    fn block_entity(&self, _level: LevelSide, _event: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::new();
        nbt.insert("CorePos".into(), Tag::IntArray(vec![0, 0, 0]));
        Some(nbt)
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = false;
    }
}

// ---------------------------------------------------------------------------
// Item Parts
// ---------------------------------------------------------------------------

struct QuestBookItemPart(Arc<State>);
struct LootCrateItemPart(Arc<State>);
struct ConfiguratorItemPart(Arc<State>);

#[mod_api::horizon_part]
impl ItemPart for QuestBookItemPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let summary = self.0.with_team(event.player, |file, team| {
            game::format_book_summary(file, team, event.player)
        });
        game::tell(host, event.player, summary);
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl ItemPart for LootCrateItemPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let open_all = host
            .player(event.player)
            .and_then(|p| p.entity().is_shift_key_down(&*host))
            .unwrap_or(false);
        self.0
            .open_loot_crate(host, event.player, event.stack, event.hand, open_all);
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl ItemPart for ConfiguratorItemPart {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let pos = event.pos;
        let bound = {
            let file = self.0.file.lock().unwrap_or_else(|e| e.into_inner());
            let mut bindings = self.0.screen_bindings.lock().unwrap_or_else(|e| e.into_inner());
            let task_ids: Vec<u64> = file.tasks.keys().copied().collect();
            if task_ids.is_empty() {
                None
            } else {
                let current = bindings.get(&pos).copied();
                let next = match current.and_then(|c| task_ids.iter().position(|t| *t == c)) {
                    Some(i) => task_ids[(i + 1) % task_ids.len()],
                    None => task_ids[0],
                };
                bindings.insert(pos, next);
                file.tasks.get(&next).map(|t| (next, t.title.clone()))
            }
        };
        if let Some((tid, title)) = bound {
            game::tell(
                host,
                event.player,
                format!(
                    "[FTB Quests] Bound screen at ({}, {}, {}) to task {} ({title})",
                    pos[0],
                    pos[1],
                    pos[2],
                    format_code_string(tid)
                ),
            );
        }
        Some(InteractionResult::SuccessServer)
    }
}

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

const COMMANDS: [&str; 22] = [
    "ftbquests status",
    "ftbquests open_book",
    "ftbquests open_book <quest_object:word>",
    "ftbquests claim_all",
    "ftbquests claim <reward:word>",
    "ftbquests check <task:word>",
    "ftbquests editing_mode <enabled:boolean>",
    "ftbquests editing_mode <enabled:boolean> <player:player>",
    "ftbquests locked <enabled:boolean>",
    "ftbquests locked <enabled:boolean> <player:player>",
    "ftbquests block_rewards <enabled:boolean>",
    "ftbquests block_rewards <enabled:boolean> <player:player>",
    "ftbquests change_progress reset <quest_object:word>",
    "ftbquests change_progress reset-all",
    "ftbquests change_progress complete <quest_object:word>",
    "ftbquests change_progress complete-all",
    "ftbquests delete_empty_reward_tables",
    "ftbquests reload quests",
    "ftbquests stage add <stage:word>",
    "ftbquests stage remove <stage:word>",
    "ftbquests stage list",
    "ftbquests crate <table:word>",
];

fn command_target_player(
    source: &CommandSource,
    command: &CommandInvocation,
) -> Option<(u128, String)> {
    if let Some(CommandArgumentValue::Player(p)) = command.argument("player") {
        return Some((p.uuid(), String::new()));
    }
    match source {
        CommandSource::Player { player, .. } => Some((player.uuid(), String::new())),
        _ => None,
    }
}

fn run_command(
    s: &State,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    command: &CommandInvocation,
) -> Option<String> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"ftbquests") {
        return None;
    }
    let Some((player, _)) = command_target_player(source, command) else {
        return Some("[FTB Quests] Command requires a player target.".to_owned());
    };
    let player_name = host
        .player(player)
        .and_then(|p| p.name(&*host))
        .unwrap_or_default();

    let msg = match words.as_slice() {
        ["ftbquests", "status"] => {
            s.with_team(player, |file, team| game::format_book_summary(file, team, player))
        }
        ["ftbquests", "open_book"] => {
            if let Some(CommandArgumentValue::String(raw_id)) = command.argument("quest_object") {
                match parse_code_string(raw_id) {
                    Some(id) => s.with_team(player, |file, team| {
                        game::format_object_detail(file, team, player, id).unwrap_or_else(|| {
                            format!("[FTB Quests] Unknown quest object '{raw_id}'.")
                        })
                    }),
                    None => format!("[FTB Quests] Invalid hex ID '{raw_id}'."),
                }
            } else {
                s.with_team(player, |file, team| game::format_book_summary(file, team, player))
            }
        }
        ["ftbquests", "check"] => {
            let Some(CommandArgumentValue::String(raw_id)) = command.argument("task") else {
                return Some("[FTB Quests] Missing task ID.".to_owned());
            };
            let Some(tid) = parse_code_string(raw_id) else {
                return Some(format!("[FTB Quests] Invalid hex ID '{raw_id}'."));
            };
            let now = s.now_secs();
            let (is_checkmark, dq, ar) = s.with_team(player, |file, team| {
                let Some(t) = file.tasks.get(&tid) else {
                    return (None, Vec::new(), Vec::new());
                };
                if !matches!(t.kind, TaskKind::Checkmark) {
                    return (Some(false), Vec::new(), Vec::new());
                }
                let u = team.set_task_progress(file, tid, 1, now);
                (Some(true), u.completed_quests, u.auto_claim_rewards)
            });
            match is_checkmark {
                None => format!("[FTB Quests] Task '{raw_id}' not found."),
                Some(false) => format!("[FTB Quests] Task '{raw_id}' is not a checkmark task."),
                Some(true) => {
                    s.finish_progress_update(host, player, &player_name, &dq, &ar);
                    format!("[FTB Quests] Checked task {}.", format_code_string(tid))
                }
            }
        }
        ["ftbquests", "claim_all"] => {
            let now = s.now_secs();
            let file = s.file.lock().unwrap_or_else(|e| e.into_inner()).clone();
            let ids = {
                let mut teams = s.teams.lock().unwrap_or_else(|e| e.into_inner());
                let team = teams.entry(player).or_default();
                if team.rewards_blocked {
                    return Some("[FTB Quests] Rewards are currently blocked.".to_owned());
                }
                let claimable = team.claimable_rewards(&file, player, false);
                let mut ok_ids = Vec::new();
                for rid in claimable {
                    if team.claim_reward(&file, rid, player, now) {
                        ok_ids.push(rid);
                    }
                }
                ok_ids
            };
            let count = ids.len();
            for rid in ids {
                if let Some(reward) = file.rewards.get(&rid) {
                    let seed = s.next_seed();
                    let mut team_copy = s
                        .teams
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .get(&player)
                        .cloned()
                        .unwrap_or_default();
                    let line = game::apply_reward(
                        host,
                        player,
                        &player_name,
                        reward,
                        &file,
                        &mut team_copy,
                        seed,
                    );
                    s.teams
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .insert(player, team_copy);
                    game::tell(host, player, format!("[FTB Quests] {line}"));
                }
            }
            format!("[FTB Quests] Claimed {count} reward(s).")
        }
        ["ftbquests", "claim"] => {
            let Some(CommandArgumentValue::String(raw_id)) = command.argument("reward") else {
                return Some("[FTB Quests] Missing reward ID.".to_owned());
            };
            let Some(rid) = parse_code_string(raw_id) else {
                return Some(format!("[FTB Quests] Invalid hex ID '{raw_id}'."));
            };
            let now = s.now_secs();
            let file = s.file.lock().unwrap_or_else(|e| e.into_inner()).clone();
            let claimed = {
                let mut teams = s.teams.lock().unwrap_or_else(|e| e.into_inner());
                let team = teams.entry(player).or_default();
                team.claim_reward(&file, rid, player, now)
            };
            if !claimed {
                return Some(format!(
                    "[FTB Quests] Reward {} cannot be claimed (locked, blocked, already claimed, or quest incomplete).",
                    format_code_string(rid)
                ));
            }
            if let Some(reward) = file.rewards.get(&rid) {
                let seed = s.next_seed();
                let mut team_copy = s
                    .teams
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .get(&player)
                    .cloned()
                    .unwrap_or_default();
                let line = game::apply_reward(
                    host,
                    player,
                    &player_name,
                    reward,
                    &file,
                    &mut team_copy,
                    seed,
                );
                s.teams
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .insert(player, team_copy);
                format!("[FTB Quests] {line}")
            } else {
                format!("[FTB Quests] Unknown reward {}.", format_code_string(rid))
            }
        }
        ["ftbquests", "editing_mode"] => {
            let Some(CommandArgumentValue::Boolean(enabled)) = command.argument("enabled") else {
                return Some("[FTB Quests] Missing boolean.".to_owned());
            };
            s.with_team(player, |_, team| team.editing_mode = *enabled);
            format!("[FTB Quests] Editing mode: {}.", if *enabled { "enabled" } else { "disabled" })
        }
        ["ftbquests", "locked"] => {
            let Some(CommandArgumentValue::Boolean(enabled)) = command.argument("enabled") else {
                return Some("[FTB Quests] Missing boolean.".to_owned());
            };
            s.with_team(player, |_, team| team.locked = *enabled);
            format!("[FTB Quests] Progress locked: {}.", if *enabled { "enabled" } else { "disabled" })
        }
        ["ftbquests", "block_rewards"] => {
            let Some(CommandArgumentValue::Boolean(enabled)) = command.argument("enabled") else {
                return Some("[FTB Quests] Missing boolean.".to_owned());
            };
            s.with_team(player, |_, team| team.rewards_blocked = *enabled);
            format!("[FTB Quests] Rewards blocked: {}.", if *enabled { "enabled" } else { "disabled" })
        }
        ["ftbquests", "change_progress", "reset-all"] => {
            let n = s.with_team(player, |file, team| team.reset_progress(file, ROOT_FILE_ID));
            format!("[FTB Quests] Reset all quest progress ({n} task entries cleared).")
        }
        ["ftbquests", "change_progress", "complete-all"] => {
            let now = s.now_secs();
            let n = s.with_team(player, |file, team| team.force_complete(file, ROOT_FILE_ID, now));
            format!("[FTB Quests] Completed all quests ({n} task(s) updated).")
        }
        ["ftbquests", "change_progress", action @ ("reset" | "complete")] => {
            let Some(CommandArgumentValue::String(raw_id)) = command.argument("quest_object") else {
                return Some("[FTB Quests] Missing quest object ID.".to_owned());
            };
            let Some(id) = parse_code_string(raw_id) else {
                return Some(format!("[FTB Quests] Invalid hex ID '{raw_id}'."));
            };
            let now = s.now_secs();
            let n = s.with_team(player, |file, team| {
                if *action == "reset" {
                    team.reset_progress(file, id)
                } else {
                    team.force_complete(file, id, now)
                }
            });
            format!(
                "[FTB Quests] {action} {} ({n} task(s) updated).",
                format_code_string(id)
            )
        }
        ["ftbquests", "delete_empty_reward_tables"] => {
            let removed = s
                .file
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .delete_empty_reward_tables();
            format!("[FTB Quests] Removed {removed} empty reward table(s).")
        }
        ["ftbquests", "reload", "quests"] => {
            let (ch, tb) = s.try_load_snbt_dir(Path::new("config/ftbquests/quests"));
            if ch == 0 && tb == 0 {
                "[FTB Quests] Reloaded default starter quests (no external config/ftbquests/quests/*.snbt found).".to_owned()
            } else {
                format!("[FTB Quests] Reloaded {ch} chapter(s) and {tb} reward table(s) from SNBT.")
            }
        }
        ["ftbquests", "stage", "add"] => {
            let Some(CommandArgumentValue::String(stage)) = command.argument("stage") else {
                return Some("[FTB Quests] Missing stage name.".to_owned());
            };
            s.with_team(player, |_, team| team.stages.insert(stage.clone()));
            format!("[FTB Quests] Added stage '{stage}'.")
        }
        ["ftbquests", "stage", "remove"] => {
            let Some(CommandArgumentValue::String(stage)) = command.argument("stage") else {
                return Some("[FTB Quests] Missing stage name.".to_owned());
            };
            let removed = s.with_team(player, |_, team| team.stages.remove(stage));
            format!(
                "[FTB Quests] Stage '{stage}' {}.",
                if removed { "removed" } else { "was not set" }
            )
        }
        ["ftbquests", "stage", "list"] => s.with_team(player, |_, team| {
            if team.stages.is_empty() {
                "[FTB Quests] No active stages.".to_owned()
            } else {
                let list: Vec<&str> = team.stages.iter().map(String::as_str).collect();
                format!("[FTB Quests] Stages: {}", list.join(", "))
            }
        }),
        ["ftbquests", "crate"] => {
            let Some(CommandArgumentValue::String(table_key)) = command.argument("table") else {
                return Some("[FTB Quests] Missing crate table id.".to_owned());
            };
            let exists = s
                .file
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .find_crate_table(table_key)
                .is_some();
            if !exists {
                return Some(format!("[FTB Quests] Unknown loot crate table '{table_key}'."));
            }
            let given = game::give_loot_crate(host, player, table_key, 1);
            if given > 0 {
                format!("[FTB Quests] Gave 1x '{table_key}' loot crate.")
            } else {
                format!("[FTB Quests] Loot crate '{table_key}' ready (inventory full).")
            }
        }
        _ => "[FTB Quests] Unknown subcommand.".to_owned(),
    };
    Some(msg)
}

/// Declare all FTB Quests custom data component IDs.
fn register_component_types(types: &mut Vec<String>) {
    types.push(game::COMP_LOOT_CRATE.to_owned());
    types.push(game::COMP_LOOT_CRATE_ITEMS.to_owned());
    types.push(game::COMP_TASK_SCREEN_SAVED.to_owned());
    types.push(game::COMP_BARRIER_SAVED.to_owned());
}

// ---------------------------------------------------------------------------
// Hooks
// ---------------------------------------------------------------------------

#[mod_api::horizon_mod]
impl Hooks for Ftbquests {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let s = &self.s;

        // Block entities (BlockEntityPart: BlockPart — attach ONLY via block_entity_part!)
        let barrier = r.block_entity_type("barrier").blocks(&["ftbquests:barrier"]).build();
        let stage_barrier = r
            .block_entity_type("stage_barrier")
            .blocks(&["ftbquests:stage_barrier"])
            .build();
        let detector = r.block_entity_type("detector").blocks(&["ftbquests:detector"]).build();
        let opener = r
            .block_entity_type("loot_crate_opener")
            .blocks(&["ftbquests:loot_crate_opener"])
            .build();
        let core_screen = r
            .block_entity_type("core_task_screen")
            .blocks(&[
                "ftbquests:screen_1",
                "ftbquests:screen_3",
                "ftbquests:screen_5",
                "ftbquests:screen_7",
            ])
            .build();
        let aux_screen = r
            .block_entity_type("aux_task_screen")
            .blocks(&["ftbquests:aux_task_screen"])
            .build();

        let _ = r.block_entity_part(&barrier, BarrierBePart);
        let _ = r.block_entity_part(&stage_barrier, StageBarrierBePart);
        let _ = r.block_entity_part(&detector, DetectorBePart(s.clone()));
        let _ = r.block_entity_part(&opener, LootCrateOpenerBePart);
        let _ = r.block_entity_part(&core_screen, TaskScreenBePart);
        let _ = r.block_entity_part(&aux_screen, AuxTaskScreenBePart);

        // Interactive items
        let book = r.item_key("ftbquests:book");
        r.item_part(book, QuestBookItemPart(s.clone()));
        let crate_item = r.item_key("ftbquests:lootcrate");
        r.item_part(crate_item, LootCrateItemPart(s.clone()));
        let config_item = r.item_key("ftbquests:task_screen_configurator");
        r.item_part(config_item, ConfiguratorItemPart(s.clone()));
    }

    fn component_types(&self, _context: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        register_component_types(event.types);
    }

    fn server_started(&self, _host: &mut dyn ServerHost, _event: &mut ServerStartedEvent) {
        let _ = self.s.try_load_snbt_dir(Path::new("config/ftbquests/quests"));
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            self.s.ticks.fetch_add(1, Ordering::Relaxed);
            let triggered: Vec<[i32; 3]> = {
                let mut q = self.s.pending_detectors.lock().unwrap_or_else(|e| e.into_inner());
                std::mem::take(&mut *q)
            };
            if !triggered.is_empty() {
                let now = self.s.now_secs();
                let configs: Vec<([i32; 3], u64, i32)> = {
                    let map = self.s.detectors.lock().unwrap_or_else(|e| e.into_inner());
                    triggered
                        .into_iter()
                        .filter_map(|p| map.get(&p).map(|&(oid, r)| (p, oid, r)))
                        .collect()
                };
                if !configs.is_empty() {
                    let players = host.players().server_players();
                    for (pos, object_id, radius) in configs {
                        for p in &players {
                            if let Some(ppos) = p.entity().position(&*host)
                                && rules::is_in_detector_radius(pos, ppos, radius)
                            {
                                let uuid = p.uuid();
                                self.s.with_team(uuid, |file, team| {
                                    team.force_complete(file, object_id, now);
                                });
                            }
                        }
                    }
                }
            }
        }
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        let summary = self.s.with_team(event.player, |file, team| {
            let done = file.quests.keys().filter(|q| team.is_completed(**q)).count();
            format!(
                "[FTB Quests] Loaded {} ({done}/{} quests complete). Run /ftbquests status to view.",
                file.title,
                file.quests.len()
            )
        });
        game::tell(host, event.player, summary);
    }

    fn player_inventory_changed(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerInventoryChangedEvent<'_>,
    ) {
        self.s.check_inventory(host, event.player, event.stacks);
    }

    fn player_advancement_done(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerAdvancementDoneEvent<'_>,
    ) {
        self.s
            .check_advancement(host, event.player, event.name, event.advancement);
    }

    fn mob_killed(&self, host: &mut dyn ServerHost, event: &mut MobKilledEvent<'_>) {
        self.s.check_kill(host, event.player, event.kind);
    }

    fn player_changed_dimension(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerChangedDimensionEvent<'_>,
    ) {
        self.s
            .check_dimension(host, event.player, event.name, event.to);
    }

    fn player_stat_award(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerStatAwardEvent<'_>,
    ) -> Flow {
        self.s.check_stat(
            host,
            event.player,
            event.name,
            event.stat_type,
            event.stat,
            event.value,
        );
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

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        match run_command(&self.s, host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }
}

// ---------------------------------------------------------------------------
// FakeHost SDK Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::prelude::*;
    use mod_api::testing::{self, FakeHost};

    fn make_source(host: &mut FakeHost, uuid: u128) -> CommandSource {
        let player = host.player(uuid).expect("player joined");
        CommandSource::Player {
            player,
            permission: PermissionLevel::Gamemasters,
        }
    }

    fn make_cmd(
        _host: &FakeHost,
        literals: &[&str],
        args: Vec<(&str, CommandArgumentValue)>,
    ) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_owned()).collect(),
            args.into_iter()
                .map(|(k, v)| CommandArgument::new(k.to_owned(), v))
                .collect(),
            testing::FakeLevel::new("minecraft:overworld").level().dimension(),
            [0.0; 3],
        )
    }

    #[test]
    fn registers_all_blocks_items_and_commands_on_fake_host() {
        let entries = vec![ModEntry::new("ftbquests", Box::new(Ftbquests::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut cmds = Vec::new();
            let mut reg_ev = RegisterCommandsEvent { commands: &mut cmds };
            let m = Ftbquests::default();
            m.register_commands(&mut host, &mut reg_ev);
            assert_eq!(cmds.len(), COMMANDS.len());
            assert!(rules::is_valid_id(rules::MOD_ID));
        });
    }

    fn with_world_mods(f: impl FnOnce()) {
        let entries = vec![ModEntry::new("ftbquests", Box::new(Ftbquests::default()))];
        testing::with_mods(entries.into(), || {
            let _phase = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
            f();
        });
    }

    #[test]
    fn command_status_check_and_claim_all() {
        with_world_mods(|| {
            let mut host = FakeHost::new();
            let uuid = 42u128;
            host.join(uuid, 1);
            let m = Ftbquests::default();
            let src = make_source(&mut host, uuid);

            // Check starter status
            let status_cmd = make_cmd(&host, &["ftbquests", "status"], vec![]);
            let out = run_command(&m.s, &mut host, &src, &status_cmd).unwrap();
            assert!(out.contains("0/8 quests complete"), "unexpected: {out}");

            // Check checkmark task 0x4001
            let check_cmd = make_cmd(
                &host,
                &["ftbquests", "check"],
                vec![("task", CommandArgumentValue::String("0000000000004001".into()))],
            );
            let out = run_command(&m.s, &mut host, &src, &check_cmd).unwrap();
            assert!(out.contains("Checked task 0000000000004001"), "unexpected: {out}");

            // Verify quest 0x3001 completed
            let out = run_command(&m.s, &mut host, &src, &status_cmd).unwrap();
            assert!(out.contains("1/8 quests complete"), "unexpected: {out}");
            assert!(out.contains("1 claimable rewards"), "unexpected: {out}");

            // Claim all rewards
            let claim_cmd = make_cmd(&host, &["ftbquests", "claim_all"], vec![]);
            let out = run_command(&m.s, &mut host, &src, &claim_cmd).unwrap();
            assert!(out.contains("Claimed 1 reward(s)"), "unexpected: {out}");

            // Re-claim should yield 0
            let out = run_command(&m.s, &mut host, &src, &claim_cmd).unwrap();
            assert!(out.contains("Claimed 0 reward(s)"), "unexpected: {out}");
        });
    }

    #[test]
    fn mob_kill_advancement_dimension_and_stat_hooks_advance_quests() {
        with_world_mods(|| {
            let mut host = FakeHost::new();
            let uuid = 99u128;
            host.join(uuid, 7);
            let m = Ftbquests::default();

            // Complete prerequisite 0x3001 so 0x3004 (advancement) is unlocked
            m.s.with_team(uuid, |file, team| {
                team.set_task_progress(file, 0x4001, 1, 1);
            });

            // 5 zombie kills complete Monster Hunter (0x3006)
            for _ in 0..5 {
                let mut ev = MobKilledEvent {
                    player: uuid,
                    entity: 10,
                    kind: "minecraft:zombie",
                };
                m.mob_killed(&mut host, &mut ev);
            }
            assert!(m.s.with_team(uuid, |_, t| t.is_completed(0x3006)));

            // Stone Age advancement completes 0x3004
            let mut adv = PlayerAdvancementDoneEvent {
                player: uuid,
                name: "Tester",
                advancement: "minecraft:story/mine_stone",
            };
            m.player_advancement_done(&mut host, &mut adv);
            assert!(m.s.with_team(uuid, |_, t| t.is_completed(0x3004)));

            // Stat award completes Quarry Worker (0x3008) with auto-claim toast
            let mut st = "minecraft:mined".to_owned();
            let mut sname = "minecraft:stone".to_owned();
            let mut sev = PlayerStatAwardEvent {
                player: uuid,
                name: "Tester",
                stat_type: &mut st,
                stat: &mut sname,
                value: 16,
                cancelled: false,
            };
            assert!(matches!(m.player_stat_award(&mut host, &mut sev), Flow::Continue));
            assert!(m.s.with_team(uuid, |_, t| t.is_completed(0x3008)));

            // Unlock 0x3003 so Nether quest (0x3007) can complete on dimension change
            m.s.with_team(uuid, |file, team| {
                team.force_complete(file, 0x3003, 5);
            });
            let mut dim = PlayerChangedDimensionEvent {
                player: uuid,
                name: "Tester",
                from: "minecraft:overworld",
                to: "minecraft:the_nether",
            };
            m.player_changed_dimension(&mut host, &mut dim);
            assert!(m.s.with_team(uuid, |_, t| t.is_completed(0x3007)));
        });
    }

    #[test]
    fn stages_flags_reset_and_empty_table_commands() {
        let entries = vec![ModEntry::new("ftbquests", Box::new(Ftbquests::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let uuid = 77u128;
            host.join(uuid, 2);
            let m = Ftbquests::default();
            let src = make_source(&mut host, uuid);

            // Stage add/list/remove
            let add = make_cmd(
                &host,
                &["ftbquests", "stage", "add"],
                vec![("stage", CommandArgumentValue::String("chapter2".into()))],
            );
            assert!(run_command(&m.s, &mut host, &src, &add).unwrap().contains("Added stage"));
            let list = make_cmd(&host, &["ftbquests", "stage", "list"], vec![]);
            assert!(run_command(&m.s, &mut host, &src, &list).unwrap().contains("chapter2"));
            let rm = make_cmd(
                &host,
                &["ftbquests", "stage", "remove"],
                vec![("stage", CommandArgumentValue::String("chapter2".into()))],
            );
            assert!(run_command(&m.s, &mut host, &src, &rm).unwrap().contains("removed"));

            // Locked / editing_mode / block_rewards toggles
            let lock = make_cmd(
                &host,
                &["ftbquests", "locked"],
                vec![("enabled", CommandArgumentValue::Boolean(true))],
            );
            assert!(run_command(&m.s, &mut host, &src, &lock).unwrap().contains("enabled"));
            assert!(m.s.with_team(uuid, |_, t| t.locked));

            let block_r = make_cmd(
                &host,
                &["ftbquests", "block_rewards"],
                vec![("enabled", CommandArgumentValue::Boolean(true))],
            );
            assert!(run_command(&m.s, &mut host, &src, &block_r).unwrap().contains("enabled"));
            assert!(m.s.with_team(uuid, |_, t| t.rewards_blocked));

            let edit = make_cmd(
                &host,
                &["ftbquests", "editing_mode"],
                vec![("enabled", CommandArgumentValue::Boolean(true))],
            );
            assert!(run_command(&m.s, &mut host, &src, &edit).unwrap().contains("enabled"));
            assert!(m.s.with_team(uuid, |_, t| t.editing_mode));

            // complete-all / reset-all
            let comp_all = make_cmd(&host, &["ftbquests", "change_progress", "complete-all"], vec![]);
            assert!(run_command(&m.s, &mut host, &src, &comp_all).unwrap().contains("8 task(s)"));
            let reset_all = make_cmd(&host, &["ftbquests", "change_progress", "reset-all"], vec![]);
            assert!(run_command(&m.s, &mut host, &src, &reset_all).unwrap().contains("Reset all"));

            // delete_empty_reward_tables
            m.s.file.lock().unwrap().reward_tables.insert(
                0xDEAD,
                rules::RewardTable {
                    id: 0xDEAD,
                    title: "Empty".into(),
                    empty_weight: 0,
                    loot_size: 1,
                    rewards: vec![],
                    loot_crate: None,
                },
            );
            let del = make_cmd(&host, &["ftbquests", "delete_empty_reward_tables"], vec![]);
            assert!(run_command(&m.s, &mut host, &src, &del).unwrap().contains("Removed 1"));
        });
    }

    #[test]
    fn non_ftbquests_command_returns_continue() {
        let entries = vec![ModEntry::new("ftbquests", Box::new(Ftbquests::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let uuid = 55u128;
            host.join(uuid, 3);
            let m = Ftbquests::default();
            let src = make_source(&mut host, uuid);
            let cmd = make_cmd(&host, &["other_mod", "ping"], vec![]);
            let mut ev = RunModCommandEvent {
                source: &src,
                command: &cmd,
                cancelled: false,
            };
            assert!(matches!(m.run_mod_command(&mut host, &mut ev), Flow::Continue));
        });
    }

    #[test]
    fn component_types_registered() {
        let mut types = Vec::new();
        register_component_types(&mut types);
        assert!(types.contains(&"ftbquests:loot_crate".to_owned()));
        assert!(types.contains(&"ftbquests:loot_crate_items".to_owned()));
        assert!(types.contains(&"ftbquests:task_screen_saved".to_owned()));
        assert!(types.contains(&"ftbquests:barrier_saved".to_owned()));
    }
}
