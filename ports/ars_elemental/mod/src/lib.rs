//! Horizon port of Ars Elemental (`ars_elemental`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here.
//! Asset policy: `ARR_USE_JAR` — zero upstream textures/models/sounds/lang are bundled;
//! client visuals reference the player's local jar via `[[jar]]` in `horizon-mod.toml`.

pub mod rules;
mod game;

use mod_api::*;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

/// Raw custom recipe types owned by Ars Elemental.
const CUSTOM_RECIPE_TYPES: &[&str] = &[
    "ars_elemental:head_cut",
    "ars_elemental:netherite_upgrade",
];

/// Command usages registered under `/ars_elemental`.
const COMMANDS: &[&str] = &[
    "ars_elemental status",
    "ars_elemental effects",
    "ars_elemental mana",
    "ars_elemental mana add <amount:number>",
    "ars_elemental focus <school:word>",
    "ars_elemental focus <school:word> <tier:word>",
    "ars_elemental shield <level:integer> <cost:number>",
    "ars_elemental siren <score:integer>",
    "ars_elemental lens <name:word>",
];

/// Server-side runtime state shared across hooks.
#[derive(Default)]
pub struct State {
    tick_counter: Mutex<u64>,
    mana: Mutex<HashMap<u128, rules::ManaPool>>,
    /// Map runtime entity id -> player UUID for fast combat hook lookup.
    entity_to_player: Mutex<HashMap<i32, u128>>,
    /// Entities currently afflicted by `ars_elemental:hellfire` (bypasses Fire Resistance).
    hellfire_afflicted: Mutex<HashSet<i32>>,
    /// Entities currently protected by `ars_elemental:mana_shield` (entity_id -> amplifier).
    mana_shield_active: Mutex<HashMap<i32, u32>>,
    /// Players wearing Earth Bangle (grants cactus / berry bush immunity).
    earth_bangle_wearers: Mutex<HashSet<u128>>,
    /// Players with an equipped elemental focus school (player -> schools).
    equipped_foci: Mutex<HashMap<u128, Vec<rules::School>>>,
    /// Players' equipped elemental armor piece count (0..=4).
    armor_piece_counts: Mutex<HashMap<u128, u32>>,
    /// Soulbound ledger for death/respawn item tracking.
    #[allow(dead_code)]
    soulbound: Mutex<rules::SoulboundLedger>,
}

impl State {
    /// Ensure a player has a mana pool initialized and return its snapshot.
    pub fn player_mana(&self, player: u128) -> rules::ManaPool {
        let mut pools = game::lock(&self.mana);
        let pool = pools.entry(player).or_default();
        let pieces = game::lock(&self.armor_piece_counts).get(&player).copied().unwrap_or(0);
        pool.refresh_for_armor(pieces);
        pool.clone()
    }

    /// Add mana to a player's pool (clamped to `[0, max]`) and return updated snapshot.
    pub fn add_mana(&self, player: u128, amount: f64) -> rules::ManaPool {
        let mut pools = game::lock(&self.mana);
        let pool = pools.entry(player).or_default();
        let pieces = game::lock(&self.armor_piece_counts).get(&player).copied().unwrap_or(0);
        pool.refresh_for_armor(pieces);
        pool.add(amount);
        pool.clone()
    }

    /// Record a player's runtime entity id so damage hooks can resolve their mana/foci.
    pub fn track_player_entity(&self, entity_id: i32, player: u128) {
        game::lock(&self.entity_to_player).insert(entity_id, player);
    }

    /// Record whether an entity has `ars_elemental:hellfire`.
    pub fn set_hellfire(&self, entity_id: i32, active: bool) {
        let mut set = game::lock(&self.hellfire_afflicted);
        if active {
            set.insert(entity_id);
        } else {
            set.remove(&entity_id);
        }
    }

    /// Record whether an entity has `ars_elemental:mana_shield` and its amplifier.
    pub fn set_mana_shield(&self, entity_id: i32, amplifier: Option<u32>) {
        let mut map = game::lock(&self.mana_shield_active);
        match amplifier {
            Some(amp) => {
                map.insert(entity_id, amp);
            }
            None => {
                map.remove(&entity_id);
            }
        }
    }

    /// Record whether a player is wearing an Earth Bangle.
    pub fn set_earth_bangle(&self, player: u128, active: bool) {
        let mut set = game::lock(&self.earth_bangle_wearers);
        if active {
            set.insert(player);
        } else {
            set.remove(&player);
        }
    }

    /// Record a player's equipped focus school(s).
    pub fn set_equipped_foci(&self, player: u128, foci: Vec<rules::School>) {
        game::lock(&self.equipped_foci).insert(player, foci);
    }

    /// Record a player's equipped elemental armor piece count (0..=4).
    pub fn set_armor_piece_count(&self, player: u128, count: u32) {
        let clamped = count.min(4);
        game::lock(&self.armor_piece_counts).insert(player, clamped);
        if let Some(pool) = game::lock(&self.mana).get_mut(&player) {
            pool.refresh_for_armor(clamped);
        }
    }

    /// Regenerate all tracked players' mana pools by one second (20 ticks).
    pub fn regen_all_mana(&self) {
        let armor_counts = game::lock(&self.armor_piece_counts).clone();
        let mut pools = game::lock(&self.mana);
        for (player, pool) in pools.iter_mut() {
            let pieces = armor_counts.get(player).copied().unwrap_or(0);
            pool.refresh_for_armor(pieces);
            pool.regen_one_second();
        }
    }

    fn has_focus(&self, entity_id: i32, school: rules::School) -> bool {
        let player = game::lock(&self.entity_to_player).get(&entity_id).copied();
        let Some(player) = player else { return false };
        game::lock(&self.equipped_foci)
            .get(&player)
            .is_some_and(|list| list.contains(&school))
    }

    fn has_earth_bangle(&self, entity_id: i32) -> bool {
        let player = game::lock(&self.entity_to_player).get(&entity_id).copied();
        let Some(player) = player else { return false };
        game::lock(&self.earth_bangle_wearers).contains(&player)
    }

    /// Format response for a parsed `/ars_elemental` command.
    pub fn exec_command(&self, caller: Option<u128>, action: rules::CommandAction) -> String {
        match action {
            rules::CommandAction::Status => {
                let mana_str = match caller {
                    Some(u) => {
                        let p = self.player_mana(u);
                        format!("{:.0}/{:.0} (+{:.0}/s)", p.current, p.max, p.regen_per_sec)
                    }
                    None => "n/a (console)".to_string(),
                };
                format!(
                    "[ars_elemental] loaded | effects={} rituals={} pierce_limit={} chain_limit={} mana={mana_str}",
                    rules::MOB_EFFECTS.len(),
                    rules::RITUALS.len(),
                    rules::PIERCE_LENS_LIMIT,
                    rules::CHAIN_LENS_LIMIT,
                )
            }
            rules::CommandAction::EffectsList => {
                let names: Vec<&str> = rules::MOB_EFFECTS
                    .iter()
                    .map(|e| rules::strip_mod_prefix(e.id))
                    .collect();
                format!("[ars_elemental] effects ({}): {}", names.len(), names.join(", "))
            }
            rules::CommandAction::ManaShow => match caller {
                Some(u) => {
                    let p = self.player_mana(u);
                    format!(
                        "[ars_elemental] mana: {:.1}/{:.1} (regen {:.1}/s)",
                        p.current, p.max, p.regen_per_sec
                    )
                }
                None => "[ars_elemental] mana: requires a player source".to_string(),
            },
            rules::CommandAction::ManaAdd(amount) => match caller {
                Some(u) => {
                    let p = self.add_mana(u, amount);
                    format!(
                        "[ars_elemental] mana updated: {:.1}/{:.1} (delta {amount:+.1})",
                        p.current, p.max
                    )
                }
                None => "[ars_elemental] mana add: requires a player source".to_string(),
            },
            rules::CommandAction::FocusInfo { school, tier } => {
                let disc_pct = (tier.discount() * 100.0).round() as u32;
                let amp = rules::focus_amplify_delta(school, tier, school);
                let dampen = if tier.dampens_other_elements() {
                    rules::FOCUS_DAMPEN_BASE
                } else {
                    0.0
                };
                let tier_name = match tier {
                    rules::FocusTier::Lesser => "lesser",
                    rules::FocusTier::Greater => "greater",
                };
                format!(
                    "[ars_elemental] {tier_name} {} focus: discount={disc_pct}% amplify={amp:+.1} dampen={dampen:+.1}",
                    school.as_str(),
                )
            }
            rules::CommandAction::ShieldInfo { level, resolve_cost } => {
                match rules::mirror_shield_stats(level, resolve_cost) {
                    Some(stats) => format!(
                        "[ars_elemental] mirror_shield lvl {level}: chance={:.0}% mana_cost={:.1} cooldown={}t",
                        stats.chance * 100.0,
                        stats.mana_cost,
                        stats.cooldown_ticks,
                    ),
                    None => "[ars_elemental] mirror_shield lvl 0: disabled".to_string(),
                }
            }
            rules::CommandAction::SirenInfo { score } => {
                let chance = rules::SirenShrine::treasure_chance(score) * 100.0;
                let rolls = rules::SirenShrine::extra_rolls(score);
                format!(
                    "[ars_elemental] siren score={score}: treasure={chance:.2}% extra_rolls={rolls} cost={} source",
                    rules::SIREN_MANA_COST,
                )
            }
            rules::CommandAction::LensInfo { lens } => {
                let limit_note = match lens {
                    rules::PrismLens::Piercing => format!(" limit={}", rules::PIERCE_LENS_LIMIT),
                    rules::PrismLens::Chaining => format!(" limit={}", rules::CHAIN_LENS_LIMIT),
                    _ => String::new(),
                };
                format!(
                    "[ars_elemental] lens {}: vel={:.2}x{limit_note}",
                    lens.id(),
                    lens.velocity_multiplier(),
                )
            }
            rules::CommandAction::Invalid(msg) => format!("[ars_elemental] {msg}"),
        }
    }
}

/// Top-level Horizon mod entry point for Ars Elemental.
#[derive(Default)]
pub struct ArsElemental {
    state: Arc<State>,
}

impl ArsElemental {
    /// Access the shared state (useful for unit tests).
    pub fn state(&self) -> Arc<State> {
        self.state.clone()
    }
}

fn dispatch_command(
    state: &State,
    source: &CommandSource,
    command: &CommandInvocation,
) -> Option<Text> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&rules::MOD_ID) {
        return None;
    }
    let caller = match source {
        CommandSource::Player { player, .. } => Some(player.uuid()),
        _ => None,
    };

    let action = match words.as_slice() {
        ["ars_elemental", "status"] => rules::CommandAction::Status,
        ["ars_elemental", "effects"] => rules::CommandAction::EffectsList,
        ["ars_elemental", "mana"] => rules::CommandAction::ManaShow,
        ["ars_elemental", "mana", "add"] => match command.argument("amount") {
            Some(CommandArgumentValue::Number(n)) => rules::CommandAction::ManaAdd(*n),
            _ => rules::CommandAction::Invalid("Usage: /ars_elemental mana add <amount>".into()),
        },
        ["ars_elemental", "focus"] => {
            let school = match command.argument("school") {
                Some(CommandArgumentValue::String(s)) => s.as_str(),
                _ => "",
            };
            let tier = match command.argument("tier") {
                Some(CommandArgumentValue::String(s)) => Some(s.as_str()),
                _ => None,
            };
            match tier {
                Some(t) => rules::parse_command("focus", &[school, t]),
                None => rules::parse_command("focus", &[school]),
            }
        }
        ["ars_elemental", "shield"] => {
            let level = match command.argument("level") {
                Some(CommandArgumentValue::Integer(n)) => (*n).max(0) as u32,
                _ => 0,
            };
            let cost = match command.argument("cost") {
                Some(CommandArgumentValue::Number(n)) => *n as f32,
                _ => 0.0,
            };
            rules::CommandAction::ShieldInfo { level, resolve_cost: cost }
        }
        ["ars_elemental", "siren"] => {
            let score = match command.argument("score") {
                Some(CommandArgumentValue::Integer(n)) => (*n).max(0) as u32,
                _ => 0,
            };
            rules::CommandAction::SirenInfo { score }
        }
        ["ars_elemental", "lens"] => {
            let name = match command.argument("name") {
                Some(CommandArgumentValue::String(s)) => s.as_str(),
                _ => "",
            };
            rules::parse_command("lens", &[name])
        }
        _ => return None,
    };

    Some(Text::literal(state.exec_command(caller, action)))
}

#[mod_api::horizon_mod]
impl Hooks for ArsElemental {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        // Register custom Ars Elemental recipe types as raw serializers so data packs load cleanly.
        for kind in CUSTOM_RECIPE_TYPES {
            r.register_recipe_type(kind);
            r.register_raw_recipe_serializer(kind, kind);
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(*usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match dispatch_command(&self.state, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(line);
                Flow::Cancel
            }
        }
    }

    fn server_tick(&self, _host: &mut dyn ServerHost, _event: &mut ServerTickEvent<'_>) {
        let mut ticks = game::lock(&self.state.tick_counter);
        *ticks = ticks.wrapping_add(1);
        let do_regen = (*ticks).is_multiple_of(20);
        drop(ticks);
        if do_regen {
            self.state.regen_all_mana();
        }
    }

    fn entity_invulnerability_check(
        &self,
        _level: LevelSide,
        event: &mut EntityInvulnerabilityCheckEvent<'_>,
    ) {
        // Hellfire bypasses fire resistance invulnerability.
        if event.original_invulnerability
            && rules::is_fire_damage(event.source.damage_type)
            && game::lock(&self.state.hellfire_afflicted).contains(&event.entity)
        {
            event.invulnerable = false;
        }
    }

    fn living_incoming_damage(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        let ctx = rules::IncomingDamageCtx {
            damage_type: event.source.damage_type.to_string(),
            amount: event.container.new_damage(),
            victim_has_earth_focus: self.state.has_focus(event.entity, rules::School::Earth),
            victim_has_earth_bangle: self.state.has_earth_bangle(event.entity),
            attacker_has_water_focus: self.state.has_focus(event.source.causing, rules::School::Water),
            attacker_has_air_focus: self.state.has_focus(event.source.causing, rules::School::Air),
            victim_frozen_fraction: 0.0,
            victim_has_levitation: false,
            victim_has_hellfire: game::lock(&self.state.hellfire_afflicted).contains(&event.entity),
            victim_has_fire_resistance: false,
        };
        let res = rules::compute_incoming_damage(&ctx);
        if res.canceled {
            return Flow::Cancel;
        }
        if (res.new_amount - event.container.new_damage()).abs() > f32::EPSILON {
            event.container.set_new_damage(res.new_amount);
        }
        Flow::Continue
    }

    fn living_damage_pre(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingDamagePreEvent<'_>,
    ) {
        let mut dmg = event.container.new_damage();

        // Hellfire halves armor reduction on magic/fire damage.
        if game::lock(&self.state.hellfire_afflicted).contains(&event.entity) {
            let armor_red = event.container.reduction(Reduction::Armor);
            let is_mf = rules::is_magic_damage(event.source.damage_type)
                || rules::is_fire_damage(event.source.damage_type);
            dmg = rules::apply_hellfire_armor_bypass(dmg, armor_red, is_mf);
        }

        // Mana Shield (Bubble Shield) absorbs incoming damage from the player's mana pool.
        let shield_amp = game::lock(&self.state.mana_shield_active)
            .get(&event.entity)
            .copied();
        if let Some(amp) = shield_amp {
            let player = game::lock(&self.state.entity_to_player)
                .get(&event.entity)
                .copied();
            if let Some(player) = player {
                let mut pools = game::lock(&self.state.mana);
                let pool = pools.entry(player).or_default();
                let res = rules::apply_mana_shield(dmg, amp, 0.0, pool);
                dmg = res.remaining_damage;
                if res.shield_depleted {
                    game::lock(&self.state.mana_shield_active).remove(&event.entity);
                }
            }
        }

        if (dmg - event.container.new_damage()).abs() > f32::EPSILON {
            event.container.set_new_damage(dmg);
        }
    }

    fn apply_effect_tick(&self, host: &dyn Host, event: &mut ApplyEffectTickEvent<'_>) {
        let id = game::effect_id(host, event.effect);
        let entity_id = event.entity.unwrap_or(0);
        let amp = event.amplifier.max(0) as u32;

        match id.as_str() {
            "ars_elemental:hellfire" => {
                if entity_id != 0 {
                    self.state.set_hellfire(entity_id, true);
                }
                event.hurt("minecraft:on_fire", 1.0 + amp as f32 * 0.5);
            }
            "ars_elemental:venom" => {
                event.hurt("minecraft:magic", 1.0 + amp as f32 * 0.5);
            }
            "ars_elemental:mana_shield" => {
                if entity_id != 0 {
                    self.state.set_mana_shield(entity_id, Some(amp));
                }
            }
            "ars_elemental:watery_grave" => {
                // Pull entity downward while submerged/afflicted.
                event.set_delta_movement([0.0, -0.2 - amp as f64 * 0.05, 0.0]);
            }
            "ars_elemental:repel" => {
                // Gently lift/repel affected mobs away vertically.
                event.set_delta_movement([0.0, 0.15 + amp as f64 * 0.05, 0.0]);
            }
            "ars_elemental:static_charged" => {
                if amp >= 1 {
                    event.hurt("minecraft:lightning_bolt", 0.5 * amp as f32);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(rules::MOD_ID, Box::new(ArsElemental::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
        });
    }

    #[test]
    fn command_outputs_real_mod_metrics() {
        let mod_inst = ArsElemental::default();
        let state = mod_inst.state();
        let player = 42u128;

        state.set_armor_piece_count(player, 4);
        let status = state.exec_command(Some(player), rules::CommandAction::Status);
        assert!(status.contains("effects=15"), "unexpected status: {status}");
        assert!(status.contains("rituals=8"), "unexpected status: {status}");
        assert!(status.contains("500"), "expected armor-boosted max mana 500: {status}");

        let focus = state.exec_command(
            Some(player),
            rules::CommandAction::FocusInfo {
                school: rules::School::Fire,
                tier: rules::FocusTier::Greater,
            },
        );
        assert!(focus.contains("discount=25%"), "unexpected focus output: {focus}");
        assert!(focus.contains("amplify=+2.0"), "unexpected focus output: {focus}");

        let shield = state.exec_command(
            Some(player),
            rules::CommandAction::ShieldInfo { level: 3, resolve_cost: 120.0 },
        );
        assert!(shield.contains("chance=75%"), "unexpected shield output: {shield}");
        assert!(shield.contains("mana_cost=20.0"), "unexpected shield output: {shield}");
        assert!(shield.contains("cooldown=60t"), "unexpected shield output: {shield}");

        let effects = state.exec_command(Some(player), rules::CommandAction::EffectsList);
        assert!(effects.contains("hellfire") && effects.contains("mana_shield"));
    }

    #[test]
    fn combat_hooks_modify_and_cancel_damage_correctly() {
        struct FakeLevel;
        impl LevelHost for FakeLevel {}
        impl LevelRandomHost for FakeLevel {}

        let mod_inst = ArsElemental::default();
        let state = mod_inst.state();
        let player = 7u128;
        let entity_id = 99i32;

        state.track_player_entity(entity_id, player);
        state.set_earth_bangle(player, true);
        state.set_equipped_foci(player, vec![rules::School::Earth]);
        state.set_hellfire(entity_id, true);
        state.set_mana_shield(entity_id, Some(1));
        state.add_mana(player, 100.0);

        // Earth bangle cancels cactus damage via living_incoming_damage.
        let mut container = DamageContainer::new(2.0);
        let src = HurtSource {
            damage_type: "minecraft:cactus",
            causing: 0,
            direct: 0,
            position: None,
        };
        let victim = Victim { position: [0.0; 3], view: [0.0, 0.0, 1.0] };
        let mut event = LivingIncomingDamageEvent {
            entity: entity_id,
            kind: "minecraft:player",
            source: &src,
            victim: &victim,
            weapon: None,
            container: &mut container,
            cancelled: false,
        };
        let mut fake = FakeLevel;
        let flow = mod_inst.living_incoming_damage(&mut fake, &mut event);
        assert_eq!(flow, Flow::Cancel);

        // Earth focus reduces falling stalactite damage to 0.85x.
        let mut container2 = DamageContainer::new(10.0);
        let src2 = HurtSource {
            damage_type: "minecraft:falling_stalactite",
            causing: 0,
            direct: 0,
            position: None,
        };
        let mut event2 = LivingIncomingDamageEvent {
            entity: entity_id,
            kind: "minecraft:player",
            source: &src2,
            victim: &victim,
            weapon: None,
            container: &mut container2,
            cancelled: false,
        };
        let flow2 = mod_inst.living_incoming_damage(&mut fake, &mut event2);
        assert_eq!(flow2, Flow::Continue);
        assert!((event2.container.new_damage() - 8.5).abs() < 1e-4);

        // Hellfire bypasses fire resistance invulnerability.
        let fire_src = HurtSource {
            damage_type: "minecraft:on_fire",
            causing: 0,
            direct: 0,
            position: None,
        };
        let mut invuln_event = EntityInvulnerabilityCheckEvent {
            entity: entity_id,
            kind: "minecraft:player",
            source: &fire_src,
            original_invulnerability: true,
            invulnerable: true,
        };
        let level_side = LevelSide::Server(&fake);
        mod_inst.entity_invulnerability_check(level_side, &mut invuln_event);
        assert!(!invuln_event.invulnerable);

        // Mana shield absorbs incoming damage during living_damage_pre.
        let mut pre_container = DamageContainer::new(6.0);
        let mut pre_event = LivingDamagePreEvent {
            entity: entity_id,
            kind: "minecraft:player",
            source: &src2,
            container: &mut pre_container,
        };
        mod_inst.living_damage_pre(&mut fake, &mut pre_event);
        assert!(pre_event.container.new_damage() < 6.0);
        assert!(state.player_mana(player).current < 100.0);
    }

    #[test]
    fn command_dispatch_covers_all_subcommands_and_console() {
        let mod_inst = ArsElemental::default();
        let state = mod_inst.state();
        let player = 101u128;

        assert!(state.exec_command(None, rules::CommandAction::Status).contains("n/a (console)"));
        assert!(state.exec_command(None, rules::CommandAction::ManaShow).contains("requires a player"));
        assert!(state.exec_command(None, rules::CommandAction::ManaAdd(10.0)).contains("requires a player"));

        state.set_armor_piece_count(player, 2);
        let added = state.exec_command(Some(player), rules::CommandAction::ManaAdd(50.0));
        assert!(added.contains("150.0/300.0"), "unexpected mana add: {added}");
        let shown = state.exec_command(Some(player), rules::CommandAction::ManaShow);
        assert!(shown.contains("150.0/300.0"), "unexpected mana show: {shown}");

        // Regen ticks every 20 ticks
        state.regen_all_mana();
        let after = state.player_mana(player);
        assert!((after.current - 168.0).abs() < 1e-6);

        let siren = state.exec_command(Some(player), rules::CommandAction::SirenInfo { score: 50 });
        assert!(siren.contains("treasure=10.00%") && siren.contains("extra_rolls=2"), "unexpected siren: {siren}");

        let lens = state.exec_command(
            Some(player),
            rules::CommandAction::LensInfo { lens: rules::PrismLens::Piercing },
        );
        assert!(lens.contains("piercing_prism_lens") && lens.contains("limit=10"), "unexpected lens: {lens}");

        let shield0 = state.exec_command(
            Some(player),
            rules::CommandAction::ShieldInfo { level: 0, resolve_cost: 50.0 },
        );
        assert!(shield0.contains("disabled"));

        // Verify COMMANDS list contains no syntax bugs (no <x:greedy>, valid <name:kind>)
        for usage in COMMANDS {
            assert!(usage.starts_with("ars_elemental "), "bad command prefix: {usage}");
            assert!(!usage.contains(":greedy"), "forbidden greedy kind: {usage}");
        }
    }

    #[test]
    fn hellfire_armor_bypass_stacks_with_mana_shield() {
        struct FakeLevel;
        impl LevelHost for FakeLevel {}
        impl LevelRandomHost for FakeLevel {}

        let mod_inst = ArsElemental::default();
        let state = mod_inst.state();
        let player = 11u128;
        let entity_id = 55i32;

        state.track_player_entity(entity_id, player);
        state.set_hellfire(entity_id, true);
        state.set_mana_shield(entity_id, Some(0)); // absorbs up to 5 HP at 20 mana/HP
        state.add_mana(player, 100.0); // already at 100 max

        // Verify hellfire restores 50% of armor reduction (4.0 + 0.5 * 6.0 = 7.0).
        let after_hellfire = rules::apply_hellfire_armor_bypass(4.0, 6.0, true);
        assert!((after_hellfire - 7.0).abs() < 1e-4);

        let mut container = DamageContainer::new(after_hellfire);
        let fire_src = HurtSource {
            damage_type: "ars_elemental:hellfire",
            causing: 0,
            direct: 0,
            position: None,
        };
        let mut pre_event = LivingDamagePreEvent {
            entity: entity_id,
            kind: "minecraft:player",
            source: &fire_src,
            container: &mut container,
        };
        let mut fake = FakeLevel;
        mod_inst.living_damage_pre(&mut fake, &mut pre_event);
        // Mana shield lvl 0 absorbs 5.0 HP -> 2.0 remaining, draining all 100 mana.
        assert!((pre_event.container.new_damage() - 2.0).abs() < 1e-4);
        assert!(state.player_mana(player).current <= 0.001);
        // Shield should be removed once mana is depleted.
        assert!(!game::lock(&state.mana_shield_active).contains_key(&entity_id));
    }
}
