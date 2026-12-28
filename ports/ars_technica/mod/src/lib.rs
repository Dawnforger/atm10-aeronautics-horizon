//! Horizon port of Ars Technica (`ars_technica`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, tested in `tests/logic`).
//! Horizon host glue, block entities, item parts, commands, and armor damage hooks live here.

mod game;
pub mod rules;

use game::{consume_one, count_armor_in_slots, held_item_id, is_sneaking, item_id, lock, tell};
use mod_api::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

const SOURCE_MOTOR_BLOCK: &str = "ars_technica:source_motor";
const PRECISE_RELAY_BLOCK: &str = "ars_technica:precise_relay";
const TRANSMUTATION_TURRET_BLOCK: &str = "ars_technica:transmutation_turret";
const RUNIC_SPANNER_ITEM: &str = "ars_technica:runic_spanner";
const SPY_MONOCLE_ITEM: &str = "ars_technica:spy_monocle";
const TRANSMUTATION_FOCUS_ITEM: &str = "ars_technica:transmutation_focus";
const GIANT_XP_GEM_ITEM: &str = "ars_technica:giant_experience_gem";
const GARGANTUAN_XP_GEM_ITEM: &str = "ars_technica:gargantuan_experience_gem";

/// Server commands registered under `/ars_technica` using Horizon 0342a42 argument kinds.
pub const COMMANDS: &[&str] = &[
    "ars_technica status",
    "ars_technica glyphs",
    "ars_technica armor",
    "ars_technica motor <rpm:integer> <ratio:integer>",
    "ars_technica obliterate <fortune:integer>",
    "ars_technica relay <ticks:integer>",
    "ars_technica damage <pieces:integer> <amount:number>",
];

/// Shared mod state across hooks and Parts.
#[derive(Default)]
pub struct State {
    pub motors: Mutex<HashMap<(String, [i32; 3]), rules::SourceMotorState>>,
    pub relays: Mutex<HashMap<(String, [i32; 3]), rules::PreciseRelayState>>,
    /// Cached worn Ars Technica armor piece count per player entity id (updated via
    /// `player_inventory_changed`, because `living_incoming_damage`'s `LivingView` does not
    /// expose equipment slots directly).
    pub worn_armor: Mutex<HashMap<u32, usize>>,
    /// Maps online player UUIDs to entity ids so `player_logged_out` can evict cached state.
    pub player_entities: Mutex<HashMap<u128, u32>>,
    /// Cumulative mana restored by full-set mechanical damage absorption per entity id.
    /// (Ars Nouveau `ManaCap` / `MANA_REGEN_EFFECT` is not yet ported on Horizon.)
    pub restored_mana: Mutex<HashMap<u32, f64>>,
    pub server_ticks: AtomicU64,
}

#[derive(Default)]
pub struct ArsTechnica {
    pub state: Arc<State>,
}

/// Source Motor block & block entity Part.
struct SourceMotorPart(Arc<State>);

impl SourceMotorPart {
    fn interact(&self, host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
        let player = host.player(click.player)?;
        let dim = host.dimension().to_string();
        let pos = click.pos;
        let held = held_item_id(&*host, player, click.hand);
        let sneaking = is_sneaking(&*host, player);

        let msg = {
            let mut motors = lock(&self.0.motors);
            let m = motors.entry((dim, pos)).or_default();
            if held == RUNIC_SPANNER_ITEM {
                let step = if sneaking { -16 } else { 16 };
                m.set_speed(m.speed_rpm + step);
                format!(
                    "Source Motor speed set to {} RPM (cost: {} source/s, cap: {} SU)",
                    m.speed_rpm,
                    m.source_cost(rules::SOURCE_MOTOR_DEFAULT_MULTIPLIER),
                    m.added_stress_capacity(rules::SOURCE_MOTOR_DEFAULT_BASE_CAPACITY)
                )
            } else {
                format!(
                    "Source Motor: {} RPM, {}% SU ratio, fueled={}, cost={} source/s (use Arcane Wrench to tune)",
                    m.speed_rpm,
                    m.stress_units_ratio,
                    m.fueled,
                    m.source_cost(rules::SOURCE_MOTOR_DEFAULT_MULTIPLIER)
                )
            }
        };
        tell(host, click.player, msg);
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockPart for SourceMotorPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        self.interact(host, event.click)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        self.interact(host, event.click)
    }

    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        let dim = host.dimension().to_string();
        lock(&self.0.motors).remove(&(dim, event.pos));
        None
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for SourceMotorPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let dim = host.dimension().to_string();
        let pos = event.pos;
        let mut motors = lock(&self.0.motors);
        let m = motors.entry((dim, pos)).or_default();
        // Ars Nouveau Source Jar network is not yet ported in Horizon; step timer cleanly with 0 source.
        let _ = m.step_tick(0, rules::SOURCE_MOTOR_DEFAULT_MULTIPLIER);
    }
}

/// Precise Relay block Part.
struct PreciseRelayPart(Arc<State>);

impl PreciseRelayPart {
    fn interact(&self, host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
        let player = host.player(click.player)?;
        let dim = host.dimension().to_string();
        let pos = click.pos;
        let held = held_item_id(&*host, player, click.hand);
        let sneaking = is_sneaking(&*host, player);

        let msg = {
            let mut relays = lock(&self.0.relays);
            let relay = relays.entry((dim, pos)).or_default();
            if held == RUNIC_SPANNER_ITEM {
                let delta = if sneaking {
                    -rules::WRENCH_COOLDOWN_STEP_TICKS
                } else {
                    rules::WRENCH_COOLDOWN_STEP_TICKS
                };
                let ticks = relay.adjust_cooldown(
                    delta,
                    rules::RELAY_MIN_COOLDOWN_TICKS,
                    rules::RELAY_MAX_COOLDOWN_TICKS,
                );
                format!(
                    "Precise Relay cooldown set to {} ({}t, anim {:.2}x)",
                    rules::cooldown_text(ticks),
                    ticks,
                    relay.animation_speed()
                )
            } else {
                let ticks = relay.effective_cooldown();
                format!(
                    "Precise Relay cooldown: {} ({}t; use Arcane Wrench to adjust)",
                    rules::cooldown_text(ticks),
                    ticks
                )
            }
        };
        tell(host, click.player, msg);
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockPart for PreciseRelayPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        self.interact(host, event.click)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        self.interact(host, event.click)
    }

    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        let dim = host.dimension().to_string();
        lock(&self.0.relays).remove(&(dim, event.pos));
        None
    }
}

/// Transmutation Turret block Part.
struct TransmutationTurretPart;

impl TransmutationTurretPart {
    fn inspect(&self, host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
        tell(
            host,
            click.player,
            format!(
                "Transmutation Turret: source cost {:.1}x, range {} blocks (requires Ars Nouveau spell network)",
                rules::TRANSMUTATION_TURRET_SOURCE_COST_MULTIPLIER,
                rules::TRANSMUTATION_TURRET_SOURCE_RANGE
            ),
        );
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockPart for TransmutationTurretPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        self.inspect(host, event.click)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        self.inspect(host, event.click)
    }
}

/// Experience gem item Part (`giant_experience_gem` = 48 XP, `gargantuan_experience_gem` = 192 XP).
struct ExperienceGemPart(u32);

#[mod_api::horizon_part]
impl ItemPart for ExperienceGemPart {
    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let player = host.players().acting_player()?;
        let uuid = player.uuid();
        let granted = player.give_experience_points(host, self.0);
        if granted {
            consume_one(host, player, event.hand, event.stack);
            tell(host, uuid, format!("Absorbed +{} experience points.", self.0));
        } else {
            tell(host, uuid, "Could not grant experience points right now.");
        }
        Some(InteractionResult::SuccessServer)
    }
}

/// Gadget / Glyph item Part providing clean-room usage feedback.
struct GadgetItemPart;

#[mod_api::horizon_part]
impl ItemPart for GadgetItemPart {
    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let player = host.players().acting_player()?;
        let id = item_id(&*host, event.stack);
        let msg = if let Some(g) = rules::find_glyph(&id) {
            format!(
                "Glyph {} (Tier {}, {} mana, [{}]): {}",
                g.name,
                g.tier,
                g.mana_cost,
                g.schools.join(", "),
                g.summary
            )
        } else {
            match id.as_str() {
                RUNIC_SPANNER_ITEM => {
                    "Arcane Wrench: right-click Source Motor or Precise Relay to adjust (sneak to decrease).".to_string()
                }
                SPY_MONOCLE_ITEM => {
                    "Spy Monocle: optical zoom gadget (Curios slot pending Horizon API support).".to_string()
                }
                TRANSMUTATION_FOCUS_ITEM => {
                    "Focus of Transmutation: adds Fortune augment to transmutation spells (Curios slot pending Horizon API).".to_string()
                }
                _ => return None,
            }
        };
        tell(host, player.uuid(), msg);
        Some(InteractionResult::SuccessServer)
    }
}

/// Dispatch a parsed Horizon `CommandInvocation` for `/ars_technica ...`.
/// Returns `None` if the command root does not belong to this mod.
pub fn run_command(state: &State, command: &CommandInvocation) -> Option<String> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"ars_technica") {
        return None;
    }
    match words.get(1).copied() {
        Some("status") | None => {
            let motors = lock(&state.motors).len();
            let relays = lock(&state.relays).len();
            let tracked_players = lock(&state.worn_armor).len();
            let ticks = state.server_ticks.load(Ordering::Relaxed);
            Some(format!(
                "Ars Technica v0.1.0-alpha.1 | blocks={} items={} glyphs={} | active_motors={} active_relays={} tracked_players={} ticks={}",
                rules::BLOCK_IDS.len(),
                rules::ITEM_IDS.len(),
                rules::GLYPHS.len(),
                motors,
                relays,
                tracked_players,
                ticks
            ))
        }
        Some("glyphs") => Some(rules::format_glyphs_summary()),
        Some("armor") => Some(rules::format_armor_summary()),
        Some("motor") => {
            let rpm = match command.argument("rpm") {
                Some(CommandArgumentValue::Integer(v)) => *v,
                _ => 16,
            };
            let ratio = match command.argument("ratio") {
                Some(CommandArgumentValue::Integer(v)) => *v,
                _ => 100,
            };
            Some(rules::format_motor_calc(rpm, ratio))
        }
        Some("obliterate") => {
            let fortune = match command.argument("fortune") {
                Some(CommandArgumentValue::Integer(v)) => *v,
                _ => 0,
            };
            Some(rules::format_obliterate_calc(fortune))
        }
        Some("relay") => {
            let ticks = match command.argument("ticks") {
                Some(CommandArgumentValue::Integer(v)) => *v,
                _ => rules::DEFAULT_RELAY_COOLDOWN_TICKS,
            };
            Some(format!(
                "Precise Relay cooldown {} => '{}'",
                ticks,
                rules::cooldown_text(ticks)
            ))
        }
        Some("damage") => {
            let pieces = match command.argument("pieces") {
                Some(CommandArgumentValue::Integer(v)) => *v,
                _ => 0,
            };
            let amount = match command.argument("amount") {
                Some(CommandArgumentValue::Number(v)) => *v,
                _ => 10.0,
            };
            Some(rules::format_damage_calc(pieces, amount))
        }
        Some(other) => Some(format!(
            "Unknown ars_technica subcommand '{other}'. Try: status, glyphs, armor, motor <rpm> <ratio>, obliterate <fortune>, relay <ticks>, damage <pieces> <amount>"
        )),
    }
}

/// Apply mechanical damage mitigation for an entity id using the cached worn-armor count.
/// Returns `Some(outcome)` if damage was mitigated.
pub fn apply_mechanical_damage(
    state: &State,
    entity_id: i32,
    damage_type: &str,
    container: &mut DamageContainer,
) -> Option<rules::MechanicalDamageResult> {
    if !rules::is_mechanical_damage(damage_type) || entity_id < 0 {
        return None;
    }
    let key = entity_id as u32;
    let pieces = lock(&state.worn_armor).get(&key).copied().unwrap_or(0);
    if pieces == 0 {
        return None;
    }
    let raw = container.new_damage();
    let outcome = rules::mechanical_damage_mitigation(pieces, raw);
    container.set_new_damage(outcome.final_damage);
    if outcome.mana_restored > 0.0 {
        let mut mana = lock(&state.restored_mana);
        *mana.entry(key).or_insert(0.0) += outcome.mana_restored as f64;
    }
    Some(outcome)
}

#[mod_api::horizon_mod]
impl Hooks for ArsTechnica {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let s = &self.state;

        // Block entities & block Parts
        let motor_be = r
            .block_entity_type("source_motor")
            .blocks(&[SOURCE_MOTOR_BLOCK])
            .build();
        let _ = r.block_entity_part(&motor_be, SourceMotorPart(s.clone()));

        let relay_key = r.block_key(PRECISE_RELAY_BLOCK);
        r.block_part(relay_key, PreciseRelayPart(s.clone()));

        let turret_key = r.block_key(TRANSMUTATION_TURRET_BLOCK);
        r.block_part(turret_key, TransmutationTurretPart);

        // Experience gem items
        let giant_key = r.item_key(GIANT_XP_GEM_ITEM);
        r.item_part(giant_key, ExperienceGemPart(rules::GIANT_EXPERIENCE_VALUE));

        let gargantuan_key = r.item_key(GARGANTUAN_XP_GEM_ITEM);
        r.item_part(
            gargantuan_key,
            ExperienceGemPart(rules::GARGANTUAN_EXPERIENCE_VALUE),
        );

        // Gadgets & glyph items
        for id in [RUNIC_SPANNER_ITEM, SPY_MONOCLE_ITEM, TRANSMUTATION_FOCUS_ITEM] {
            let key = r.item_key(id);
            r.item_part(key, GadgetItemPart);
        }
        for glyph in rules::GLYPHS {
            let full = format!("{}:{}", rules::MOD_ID, glyph.id);
            let key = r.item_key(&full);
            r.item_part(key, GadgetItemPart);
        }
    }

    fn server_tick(&self, _host: &mut dyn ServerHost, _event: &mut ServerTickEvent<'_>) {
        self.state.server_ticks.fetch_add(1, Ordering::Relaxed);
    }

    fn player_inventory_changed(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerInventoryChangedEvent<'_>,
    ) {
        let Some(player) = host.player(event.player) else {
            return;
        };
        let entity_id = player.entity().id();
        let pieces = count_armor_in_slots(&*host, event.stacks);
        lock(&self.state.player_entities).insert(event.player, entity_id);
        if pieces == 0 {
            lock(&self.state.worn_armor).remove(&entity_id);
        } else {
            lock(&self.state.worn_armor).insert(entity_id, pieces);
        }
    }

    fn player_logged_out(&self, _host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        if let Some(entity_id) = lock(&self.state.player_entities).remove(&event.player) {
            lock(&self.state.worn_armor).remove(&entity_id);
            lock(&self.state.restored_mana).remove(&entity_id);
        }
    }

    fn living_incoming_damage(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        let _ = apply_mechanical_damage(
            &self.state,
            event.entity,
            event.source.damage_type,
            event.container,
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
        match run_command(&self.state, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn invoke(literals: &[&str], args: Vec<(&str, CommandArgumentValue)>) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_string()).collect(),
            args.into_iter()
                .map(|(name, value)| CommandArgument::new(name.to_string(), value))
                .collect(),
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        )
    }

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("ars_technica", Box::new(ArsTechnica::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert_eq!(COMMANDS.len(), 7);
            for usage in COMMANDS {
                assert!(!usage.contains(":i32"), "invalid Horizon arg type in {usage}");
                assert!(!usage.contains(":int>"), "invalid Horizon arg type in {usage}");
            }
        });
    }

    #[test]
    fn command_dispatch_matches_rules() {
        let state = State::default();
        state.server_ticks.store(42, Ordering::Relaxed);

        let status = run_command(&state, &invoke(&["ars_technica", "status"], vec![])).unwrap();
        assert!(status.contains("blocks=3 items=22 glyphs=11"));
        assert!(status.contains("ticks=42"));

        let glyphs = run_command(&state, &invoke(&["ars_technica", "glyphs"], vec![])).unwrap();
        assert!(glyphs.contains("glyph_obliterate"));
        assert!(glyphs.contains("glyph_superheat"));
        assert!(!glyphs.contains("earth")); // verified via javap EffectObliterate

        let armor = run_command(&state, &invoke(&["ars_technica", "armor"], vec![])).unwrap();
        assert!(armor.contains("Artificer"));
        assert!(armor.contains("tough 1"));
        assert!(armor.contains("Technomancer"));
        assert!(armor.contains("tough 2"));
        assert!(armor.contains("Machinaguard"));
        assert!(armor.contains("tough 4"));

        let motor = run_command(
            &state,
            &invoke(
                &["ars_technica", "motor"],
                vec![
                    ("rpm", CommandArgumentValue::Integer(32)),
                    ("ratio", CommandArgumentValue::Integer(50)),
                ],
            ),
        )
        .unwrap();
        assert!(motor.contains("128 SU capacity"));
        assert!(motor.contains("64 source/sec"));

        let obliterate = run_command(
            &state,
            &invoke(
                &["ars_technica", "obliterate"],
                vec![("fortune", CommandArgumentValue::Integer(3))],
            ),
        )
        .unwrap();
        assert!(obliterate.contains("1.263x"));

        let relay = run_command(
            &state,
            &invoke(
                &["ars_technica", "relay"],
                vec![("ticks", CommandArgumentValue::Integer(25))],
            ),
        )
        .unwrap();
        assert!(relay.contains("'1s 5t'"));

        let damage = run_command(
            &state,
            &invoke(
                &["ars_technica", "damage"],
                vec![
                    ("pieces", CommandArgumentValue::Integer(4)),
                    ("amount", CommandArgumentValue::Number(10.0)),
                ],
            ),
        )
        .unwrap();
        assert!(damage.contains("final=2.00"));
        assert!(damage.contains("mana_restored=50.00"));

        assert!(run_command(&state, &invoke(&["minecraft", "say"], vec![])).is_none());
        let unknown = run_command(&state, &invoke(&["ars_technica", "nope"], vec![])).unwrap();
        assert!(unknown.contains("Unknown ars_technica subcommand"));
    }

    #[test]
    fn mechanical_damage_hook_applies_cached_armor() {
        let state = State::default();
        lock(&state.worn_armor).insert(7, 4);
        lock(&state.worn_armor).insert(8, 2);

        // Non-mechanical damage passes untouched
        let mut c_fall = DamageContainer::new(10.0);
        assert!(apply_mechanical_damage(&state, 7, "minecraft:fall", &mut c_fall).is_none());
        assert!((c_fall.new_damage() - 10.0).abs() < 1e-6);

        // Unarmored entity passes untouched
        let mut c_unarmored = DamageContainer::new(10.0);
        assert!(apply_mechanical_damage(&state, 99, "create:saw", &mut c_unarmored).is_none());
        assert!((c_unarmored.new_damage() - 10.0).abs() < 1e-6);

        // 2 pieces -> 20% reduction, no mana burst
        let mut c_two = DamageContainer::new(10.0);
        let out2 = apply_mechanical_damage(&state, 8, "create:crush", &mut c_two).unwrap();
        assert!((c_two.new_damage() - 8.0).abs() < 1e-6);
        assert_eq!(out2.mana_restored, 0.0);

        // 4 pieces -> 80% reduction + 5x mana restored
        let mut c_four = DamageContainer::new(10.0);
        let out4 = apply_mechanical_damage(&state, 7, "create:drill", &mut c_four).unwrap();
        assert!((c_four.new_damage() - 2.0).abs() < 1e-5);
        assert!((out4.mana_restored - 50.0).abs() < 1e-5);
        assert!((*lock(&state.restored_mana).get(&7).unwrap() - 50.0).abs() < 1e-5);
    }

    #[test]
    fn state_tracks_motors_relays_and_cleanup() {
        let state = State::default();
        let pos_m = [1, 64, 2];
        let pos_r = [3, 64, 4];
        {
            let mut motors = lock(&state.motors);
            let m = motors
                .entry(("minecraft:overworld".into(), pos_m))
                .or_default();
            m.set_speed(64);
            m.set_stress_ratio(75);
            assert_eq!(m.source_cost(4.0), 192);
        }
        {
            let mut relays = lock(&state.relays);
            let r = relays
                .entry(("minecraft:overworld".into(), pos_r))
                .or_default();
            assert_eq!(r.adjust_cooldown(10, 5, 600), 30);
        }
        let status = run_command(&state, &invoke(&["ars_technica", "status"], vec![])).unwrap();
        assert!(status.contains("active_motors=1 active_relays=1"));

        lock(&state.motors).remove(&("minecraft:overworld".into(), pos_m));
        lock(&state.relays).remove(&("minecraft:overworld".into(), pos_r));
        let status_after =
            run_command(&state, &invoke(&["ars_technica", "status"], vec![])).unwrap();
        assert!(status_after.contains("active_motors=0 active_relays=0"));
    }
}
