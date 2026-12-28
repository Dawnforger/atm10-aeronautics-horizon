//! Horizon native port of Advanced AE (`advanced_ae`).
//!
//! Pure domain rules live in:
//! - `rules.rs` (catalogs, config defaults, throughput monitor cache)
//! - `quantum_computer.rs` (multiblock validator, storage & thread math)
//! - `reaction_chamber.rs` (19 exact recipes, energy/fluid state machine)
//! - `quantum_armor.rs` (24 upgrades, energy buffers, damage absorption, evasion, lava immunity)
//! - `quantum_crafter.rs` (9-slot autocraft buffer state machine)
//! - `patterns.rs` (push face routing, stock export delta)
//!
//! Horizon host glue lives here in `lib.rs` and `game.rs`.

pub mod patterns;
pub mod quantum_armor;
pub mod quantum_computer;
pub mod quantum_crafter;
pub mod reaction_chamber;
pub mod rules;

mod game;

use game::lock;
use mod_api::*;
use quantum_armor::{ArmorLoadout, ArmorSlot, UpgradeType, check_evasion, is_lava_or_fire_damage};
use quantum_computer::{UnitKind, evaluate_summary, format_storage};
use quantum_crafter::QuantumCrafterState;
use reaction_chamber::{ChamberState, ChamberTickOutcome, MAX_POWER_STORAGE, MAX_PROCESSING_TIME, MAX_TANK_CAPACITY, REACTION_RECIPES, find_recipe};
use rules::{AaeConfig, BLOCK_IDS, STANDALONE_ITEM_IDS, ThroughputCache, VERSION};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Commands registered under `/aae`.
const COMMANDS: &[&str] = &[
    "aae info",
    "aae status",
    "aae reaction list",
    "aae reaction info <recipe:word>",
    "aae qc check <w:integer(1,12)> <h:integer(1,12)> <d:integer(1,12)> <accelerators:integer(0,128)> <storages:integer(0,128)> <entanglers:integer(0,4)> <threaders:integer(0,4)>",
    "aae armor charge",
    "aae armor install <upgrade:word>",
    "aae armor toggle <upgrade:word>",
    "aae crafter status",
];

/// Shared mod state across hooks.
#[derive(Default)]
pub struct State {
    pub config: AaeConfig,
    /// Per-player Quantum Armor upgrade loadout & energy buffers (keyed by player UUID).
    pub armor_by_uuid: Mutex<HashMap<u128, ArmorLoadout>>,
    /// Map from entity ID -> player UUID for fast damage/invulnerability hook checks.
    pub entity_to_uuid: Mutex<HashMap<i32, u128>>,
    /// Active Reaction Chambers keyed by `(dimension, pos)`.
    pub chambers: Mutex<HashMap<(String, [i32; 3]), ChamberState>>,
    /// Active Quantum Crafters keyed by `(dimension, pos)`.
    pub crafters: Mutex<HashMap<(String, [i32; 3]), QuantumCrafterState>>,
    /// Rolling throughput monitor cache.
    pub throughput: Mutex<Option<ThroughputCache>>,
    /// Deterministic counter for evasion rolls (replayed ticks stay reproducible).
    pub evasion_seq: Mutex<u64>,
    /// Tick counter for periodic passive armor buffs.
    pub tick_counter: Mutex<u64>,
}

/// Root Horizon mod struct.
#[derive(Default)]
pub struct AdvancedAe {
    pub state: Arc<State>,
}

impl State {
    /// Remember a player's `entity_id -> uuid` mapping.
    fn track_player(&self, entity_id: i32, uuid: u128) {
        lock(&self.entity_to_uuid).insert(entity_id, uuid);
    }

    /// Deterministic pseudo-random roll in `[0.0, 100.0)` for evasion checks.
    fn next_evasion_roll(&self) -> f64 {
        let mut seq = lock(&self.evasion_seq);
        *seq = seq.wrapping_add(1);
        // SplitMix64-style mixing for uniform distribution without wall-clock / unseeded RNG.
        let mut z = seq.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        ((z >> 11) as f64) / ((1u64 << 53) as f64) * 100.0
    }

    /// Advance all active Reaction Chambers and Quantum Crafters by one tick.
    pub fn tick_machines(&self) -> (u32, u32) {
        let mut completed_reactions = 0u32;
        for ch in lock(&self.chambers).values_mut() {
            if matches!(ch.tick(0), ChamberTickOutcome::Completed { .. }) {
                completed_reactions += 1;
            }
        }
        let mut crafts = 0u32;
        for cr in lock(&self.crafters).values_mut() {
            crafts += cr.tick_craft();
        }
        (completed_reactions, crafts)
    }

    /// Run one `/aae ...` command invocation. Returns `None` if the command isn't ours.
    pub fn run_command(
        &self,
        source: &CommandSource,
        command: &CommandInvocation,
    ) -> Option<String> {
        let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
        if words.first() != Some(&"aae") {
            return None;
        }
        let caller_uuid = match source {
            CommandSource::Player { player, .. } => Some(player.uuid()),
            _ => None,
        };
        let msg = match words.as_slice() {
            ["aae", "info"] => {
                format!(
                    "Advanced AE v{VERSION} (Horizon port) | {} blocks, {} standalone items ({} total), {} reaction recipes, {} armor upgrades | QC max={}x{}x{} accel={}t entangler={}x threader={}x",
                    BLOCK_IDS.len(),
                    STANDALONE_ITEM_IDS.len(),
                    BLOCK_IDS.len() - 1 + STANDALONE_ITEM_IDS.len(),
                    REACTION_RECIPES.len(),
                    UpgradeType::ALL.len(),
                    self.config.quantum_computer_max_size,
                    self.config.quantum_computer_max_size,
                    self.config.quantum_computer_max_size,
                    self.config.quantum_computer_accelerator_threads,
                    self.config.quantum_computer_data_entangler_multiplication,
                    self.config.quantum_computer_multi_threader_multiplication,
                )
            }
            ["aae", "status"] => {
                let chambers = lock(&self.chambers).len();
                let crafters = lock(&self.crafters).len();
                if let Some(uuid) = caller_uuid {
                    let map = lock(&self.armor_by_uuid);
                    let (energy, active) = if let Some(loadout) = map.get(&uuid) {
                        let count = UpgradeType::ALL
                            .iter()
                            .filter(|&&u| loadout.is_upgrade_active(u))
                            .count();
                        (loadout.total_energy(), count)
                    } else {
                        (0, 0)
                    };
                    format!(
                        "AAE status: armor_energy={energy} AE, active_upgrades={active}, chambers={chambers}, crafters={crafters}"
                    )
                } else {
                    format!("AAE status: chambers={chambers}, crafters={crafters}")
                }
            }
            ["aae", "reaction", "list"] => {
                let names: Vec<&str> = REACTION_RECIPES.iter().map(|r| r.id).collect();
                format!(
                    "Reaction recipes ({}): {}",
                    names.len(),
                    names.join(", ")
                )
            }
            ["aae", "reaction", "info"] => {
                let Some(CommandArgumentValue::String(id)) = command.argument("recipe") else {
                    return Some("Usage: /aae reaction info <recipe>".into());
                };
                match find_recipe(id) {
                    Some(r) => format!(
                        "Reaction `{}`: {} AE, fluid={}x{}mB -> {}x{} ({:?})",
                        r.id, r.energy, r.fluid_id, r.fluid_amount, r.output_amount, r.output_id, r.output_kind
                    ),
                    None => format!("Unknown reaction recipe: {id}"),
                }
            }
            ["aae", "qc", "check"] => {
                let get_i = |name: &str| match command.argument(name) {
                    Some(CommandArgumentValue::Integer(v)) => Some(*v),
                    _ => None,
                };
                let (Some(w), Some(h), Some(d), Some(acc), Some(st), Some(ent), Some(th)) = (
                    get_i("w"),
                    get_i("h"),
                    get_i("d"),
                    get_i("accelerators"),
                    get_i("storages"),
                    get_i("entanglers"),
                    get_i("threaders"),
                ) else {
                    return Some("Invalid arguments for /aae qc check".into());
                };
                match evaluate_summary(w, h, d, acc as u32, st as u32, ent as u32, th as u32, &self.config) {
                    Ok(stats) => format!(
                        "QC {w}x{h}x{d} VALID: storage={} (raw={}, mult={}x), threads={} (raw={}, mult={}x), glass={}",
                        format_storage(stats.total_storage_bytes),
                        format_storage(stats.raw_storage_bytes),
                        stats.storage_multiplier.max(1),
                        stats.total_threads,
                        stats.raw_threads,
                        stats.acceleration_multiplier.max(1),
                        stats.structure_count,
                    ),
                    Err(e) => format!("QC {w}x{h}x{d} INVALID: {e:?}"),
                }
            }
            ["aae", "armor", "charge"] => {
                let Some(uuid) = caller_uuid else {
                    return Some("Must be run by a player.".into());
                };
                let mut map = lock(&self.armor_by_uuid);
                let loadout = map.entry(uuid).or_default();
                loadout.charge_all_full();
                format!("Quantum Armor charged to full ({} AE total).", loadout.total_energy())
            }
            ["aae", "armor", "install"] => {
                let Some(uuid) = caller_uuid else {
                    return Some("Must be run by a player.".into());
                };
                let Some(CommandArgumentValue::String(name)) = command.argument("upgrade") else {
                    return Some("Usage: /aae armor install <upgrade>".into());
                };
                let Some(upg) = UpgradeType::from_key(name) else {
                    return Some(format!("Unknown upgrade: {name}"));
                };
                let mut map = lock(&self.armor_by_uuid);
                let loadout = map.entry(uuid).or_default();
                match loadout.install_upgrade(upg) {
                    Some(slot) => format!("Installed `{}` into Quantum {slot:?} (cost={} AE).", upg.key(), upg.cost()),
                    None => format!("Upgrade `{}` is already installed or incompatible.", upg.key()),
                }
            }
            ["aae", "armor", "toggle"] => {
                let Some(uuid) = caller_uuid else {
                    return Some("Must be run by a player.".into());
                };
                let Some(CommandArgumentValue::String(name)) = command.argument("upgrade") else {
                    return Some("Usage: /aae armor toggle <upgrade>".into());
                };
                let Some(upg) = UpgradeType::from_key(name) else {
                    return Some(format!("Unknown upgrade: {name}"));
                };
                let mut map = lock(&self.armor_by_uuid);
                let loadout = map.entry(uuid).or_default();
                match loadout.toggle_upgrade(upg) {
                    Some((slot, enabled)) => {
                        format!("Toggled `{}` on Quantum {slot:?} -> {}", upg.key(), if enabled { "ON" } else { "OFF" })
                    }
                    None => format!("Upgrade `{}` is not installed.", upg.key()),
                }
            }
            ["aae", "crafter", "status"] => {
                let map = lock(&self.crafters);
                let total_crafts: u64 = map.values().map(|c| c.total_crafts).sum();
                let configured: usize = map.values().map(|c| c.configured_slot_count()).sum();
                format!(
                    "Quantum Crafters: active={}, configured_slots={configured}, total_crafts={total_crafts}",
                    map.len()
                )
            }
            _ => return None,
        };
        Some(msg)
    }

    /// Evaluate invulnerability override for Quantum Armor (Lava Immunity & Evasion).
    pub fn check_invulnerability(&self, entity_id: i32, kind: &str, damage_type: &str) -> bool {
        if kind != "minecraft:player" {
            return false;
        }
        let Some(uuid) = lock(&self.entity_to_uuid).get(&entity_id).copied() else {
            return false;
        };
        let mut armors = lock(&self.armor_by_uuid);
        let Some(loadout) = armors.get_mut(&uuid) else {
            return false;
        };
        if is_lava_or_fire_damage(damage_type) && loadout.is_upgrade_active(UpgradeType::LavaImmunity) {
            let _ = loadout.consume_for(UpgradeType::LavaImmunity);
            return true;
        }
        if loadout.is_upgrade_active(UpgradeType::Evasion) {
            let roll = self.next_evasion_roll();
            if check_evasion(roll, &self.config) {
                let _ = loadout.consume_for(UpgradeType::Evasion);
                return true;
            }
        }
        false
    }

    /// Apply Quantum Armor energy-backed damage absorption (default 30%).
    /// Returns `(new_damage, drained_ae)` if modified.
    pub fn absorb_player_damage(&self, entity_id: i32, kind: &str, incoming: f32) -> Option<(f32, u64)> {
        if kind != "minecraft:player" {
            return None;
        }
        let uuid = lock(&self.entity_to_uuid).get(&entity_id).copied()?;
        let mut armors = lock(&self.armor_by_uuid);
        let loadout = armors.get_mut(&uuid)?;
        let (remaining, drained) = loadout.absorb_damage(incoming, &self.config);
        if drained > 0 { Some((remaining, drained)) } else { None }
    }
}

#[mod_api::horizon_mod]
impl Hooks for AdvancedAe {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        // Register custom recipe type for `advanced_ae:reaction` so Horizon accepts recipe JSONs.
        r.register_recipe_type("advanced_ae:reaction");
        r.register_raw_recipe_serializer("advanced_ae:reaction", "advanced_ae:reaction");

        // Ensure ThroughputCache is initialized with config size.
        let mut cache = lock(&self.state.throughput);
        if cache.is_none() {
            *cache = Some(ThroughputCache::new(self.state.config.throughput_monitor_cache_size));
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(*usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        if let CommandSource::Player { player, .. } = event.source {
            let _ = player;
        }
        match self.state.run_command(event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            return;
        }
        let (done, crafts) = self.state.tick_machines();
        if (done > 0 || crafts > 0)
            && let Some(cache) = lock(&self.state.throughput).as_mut()
        {
            cache.push_delta(i64::from(done + crafts));
        }

        // Every 20 ticks, refresh passive Quantum Armor status effects for tracked players.
        let mut tc = lock(&self.state.tick_counter);
        *tc = tc.wrapping_add(1);
        if !(*tc).is_multiple_of(20) {
            return;
        }
        drop(tc);

        let players: Vec<(u128, Vec<UpgradeType>)> = {
            let map = lock(&self.state.armor_by_uuid);
            map.iter()
                .map(|(&uuid, loadout)| {
                    let active = [
                        UpgradeType::NightVision,
                        UpgradeType::WaterBreathing,
                        UpgradeType::Regeneration,
                        UpgradeType::Strength,
                        UpgradeType::WalkSpeed,
                        UpgradeType::JumpHeight,
                        UpgradeType::Luck,
                    ]
                    .into_iter()
                    .filter(|&u| loadout.is_upgrade_active(u))
                    .collect();
                    (uuid, active)
                })
                .collect()
        };

        for (uuid, active) in players {
            let Some(player_ref) = host.player(uuid) else {
                continue;
            };
            let entity = player_ref.entity();
            let Some(living) = host.living(entity) else {
                continue;
            };
            for upg in active {
                let (eff_id, amp) = match upg {
                    UpgradeType::NightVision => ("minecraft:night_vision", 0),
                    UpgradeType::WaterBreathing => ("minecraft:water_breathing", 0),
                    UpgradeType::Regeneration => ("minecraft:regeneration", 1),
                    UpgradeType::Strength => ("minecraft:strength", 1),
                    UpgradeType::WalkSpeed => ("minecraft:speed", 1),
                    UpgradeType::JumpHeight => ("minecraft:jump_boost", 1),
                    UpgradeType::Luck => ("minecraft:luck", 1),
                    _ => continue,
                };
                if let Some(key) = host.effect_key(eff_id) {
                    let effect = ActiveEffect::new(key, 240, amp, false, false, false);
                    living.add_effect(host, &effect);
                }
            }
        }
    }

    fn entity_invulnerability_check(
        &self,
        _level: LevelSide,
        event: &mut EntityInvulnerabilityCheckEvent<'_>,
    ) {
        if event.invulnerable {
            return;
        }
        if self.state.check_invulnerability(event.entity, event.kind, event.source.damage_type) {
            event.invulnerable = true;
        }
    }

    fn living_incoming_damage(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        let incoming = event.container.new_damage();
        if let Some((remaining, _drained)) =
            self.state.absorb_player_damage(event.entity, event.kind, incoming)
        {
            event.container.set_new_damage(remaining);
        }
        Flow::Continue
    }

    fn item_durability_cancel(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ItemDurabilityCancelEvent<'_>,
    ) -> Flow {
        let item_id = game::item_stack_id(&*host, event.stack);
        let Some(_slot) = ArmorSlot::from_item_id(&item_id) else {
            return Flow::Continue;
        };
        // Quantum Armor never takes durability wear when powered (or by default).
        if let Some(uuid) = event.player {
            let map = lock(&self.state.armor_by_uuid);
            if let Some(loadout) = map.get(&uuid)
                && loadout.total_energy() == 0
            {
                return Flow::Continue;
            }
        }
        event.amount = 0;
        Flow::Cancel
    }

    fn use_item_on_block(
        &self,
        host: HostSide,
        event: &mut UseItemOnBlockEvent<'_>,
    ) -> Flow {
        let HostSide::Server(server) = host else {
            return Flow::Continue;
        };
        if event.phase != UsePhase::Block {
            return Flow::Continue;
        }
        let click = event.click;
        self.state.track_player(click.player_entity_id, click.player);

        // If player holds a Quantum Upgrade card, install it into their matching armor slot.
        if let Some(stack) = click.stack {
            let id = game::item_stack_id(&*server, stack);
            if let Some(upg) = UpgradeType::from_item_id(&id) {
                let msg = {
                    let mut map = lock(&self.state.armor_by_uuid);
                    let loadout = map.entry(click.player).or_default();
                    match loadout.install_upgrade(upg) {
                        Some(slot) => format!("[AAE] Installed `{}` into Quantum {slot:?}.", upg.key()),
                        None => format!("[AAE] `{}` already installed or incompatible.", upg.key()),
                    }
                };
                game::tell(server, click.player, msg);
                *event.cancellation_result = InteractionResult::Success;
                return Flow::Cancel;
            }
        }

        // Report live status when clicking core Advanced AE blocks.
        let Some(block_id) = game::block_id_at(&*server, click.pos) else {
            return Flow::Continue;
        };
        let dim = server.dimension().to_string();
        if block_id == "advanced_ae:reaction_chamber" {
            let msg = {
                let mut chambers = lock(&self.state.chambers);
                let ch = chambers.entry((dim, click.pos)).or_default();
                format!(
                    "[AAE] Reaction Chamber: {}/{} AE, fluid={}x{}mB/{}mB, progress={}/{}, jobs={}",
                    ch.energy,
                    MAX_POWER_STORAGE,
                    ch.fluid_id.as_deref().unwrap_or("empty"),
                    ch.fluid_amount,
                    MAX_TANK_CAPACITY,
                    ch.progress,
                    MAX_PROCESSING_TIME,
                    ch.completed_jobs,
                )
            };
            game::tell(server, click.player, msg);
            *event.cancellation_result = InteractionResult::Success;
            return Flow::Cancel;
        }
        if block_id == "advanced_ae:quantum_crafter" {
            let msg = {
                let mut crafters = lock(&self.state.crafters);
                let cr = crafters.entry((dim, click.pos)).or_default();
                format!(
                    "[AAE] Quantum Crafter: {}/{} AE, slots={}/{}, crafts={}",
                    cr.energy,
                    quantum_crafter::MAX_POWER_STORAGE,
                    cr.configured_slot_count(),
                    quantum_crafter::PATTERN_SLOTS,
                    cr.total_crafts,
                )
            };
            game::tell(server, click.player, msg);
            *event.cancellation_result = InteractionResult::Success;
            return Flow::Cancel;
        }
        if let Some(unit) = UnitKind::from_block_id(&block_id) {
            let msg = format!(
                "[AAE] {} | storage={}, accel_threads={}, storage_mult={}x, accel_mult={}x",
                unit.block_id(),
                format_storage(unit.storage_bytes()),
                unit.accelerator_threads(&self.state.config),
                unit.storage_multiplier(&self.state.config),
                unit.acceleration_multiplier(&self.state.config),
            );
            game::tell(server, click.player, msg);
            *event.cancellation_result = InteractionResult::Success;
            return Flow::Cancel;
        }
        Flow::Continue
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(rules::MOD_ID, Box::new(AdvancedAe::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert_eq!(COMMANDS.len(), 9);
        });
    }

    #[test]
    fn commands_report_info_reactions_and_qc_math() {
        let mod_inst = AdvancedAe::default();
        let src = CommandSource::Console {
            permission: PermissionLevel::Owners,
        };
        let dim = DimensionKey::OVERWORLD;

        let info_cmd = CommandInvocation::new(
            vec!["aae".into(), "info".into()],
            vec![],
            dim.clone(),
            [0.0; 3],
        );
        let info = mod_inst.state.run_command(&src, &info_cmd).expect("info reply");
        assert!(info.contains("17 blocks"), "unexpected info: {info}");
        assert!(info.contains("19 reaction recipes"), "unexpected info: {info}");
        assert!(info.contains("24 armor upgrades"), "unexpected info: {info}");

        let list_cmd = CommandInvocation::new(
            vec!["aae".into(), "reaction".into(), "list".into()],
            vec![],
            dim.clone(),
            [0.0; 3],
        );
        let list = mod_inst.state.run_command(&src, &list_cmd).expect("list reply");
        assert!(list.contains("quantum_alloy"));
        assert!(list.contains("quantum_infusion"));
        assert!(list.contains("shatteredsingularity"));

        let qc_cmd = CommandInvocation::new(
            vec!["aae".into(), "qc".into(), "check".into()],
            vec![
                CommandArgument::new("w".into(), CommandArgumentValue::Integer(5)),
                CommandArgument::new("h".into(), CommandArgumentValue::Integer(5)),
                CommandArgument::new("d".into(), CommandArgumentValue::Integer(5)),
                CommandArgument::new("accelerators".into(), CommandArgumentValue::Integer(4)),
                CommandArgument::new("storages".into(), CommandArgumentValue::Integer(4)),
                CommandArgument::new("entanglers".into(), CommandArgumentValue::Integer(1)),
                CommandArgument::new("threaders".into(), CommandArgumentValue::Integer(1)),
            ],
            dim,
            [0.0; 3],
        );
        let qc = mod_inst.state.run_command(&src, &qc_cmd).expect("qc reply");
        assert!(qc.contains("VALID"), "expected VALID: {qc}");
        assert!(qc.contains("5 GiB"), "expected 5 GiB: {qc}");
        assert!(qc.contains("threads=128"), "expected 128 threads: {qc}");
    }

    #[test]
    fn armor_hooks_handle_lava_immunity_evasion_and_absorption() {
        let mod_inst = AdvancedAe::default();
        let uuid = 42u128;
        let entity_id = 7i32;
        mod_inst.state.track_player(entity_id, uuid);
        {
            let mut map = lock(&mod_inst.state.armor_by_uuid);
            let loadout = map.entry(uuid).or_default();
            loadout.install_upgrade(UpgradeType::LavaImmunity);
            loadout.install_upgrade(UpgradeType::Evasion);
            loadout.charge_all_full();
        }
        assert!(mod_inst.state.check_invulnerability(entity_id, "minecraft:player", "minecraft:lava"));
        assert!(!mod_inst.state.check_invulnerability(entity_id, "minecraft:zombie", "minecraft:lava"));

        let (rem, drained) = mod_inst
            .state
            .absorb_player_damage(entity_id, "minecraft:player", 20.0)
            .expect("should absorb 30%");
        assert!((rem - 14.0).abs() < 1e-4);
        assert_eq!(drained, 6_000);
    }

    #[test]
    fn tick_machines_advances_registered_chambers_and_crafters() {
        let mod_inst = AdvancedAe::default();
        let key = ("minecraft:overworld".to_string(), [0, 64, 0]);
        {
            let mut ch = ChamberState::default();
            ch.insert_fluid("minecraft:water", 4000);
            ch.insert_energy(20_000);
            ch.start_recipe(find_recipe("quantum_infusion").unwrap());
            lock(&mod_inst.state.chambers).insert(key.clone(), ch);
        }
        let mut total_done = 0;
        for _ in 0..250 {
            let (done, _) = mod_inst.state.tick_machines();
            total_done += done;
        }
        assert_eq!(total_done, 1);
    }
}
