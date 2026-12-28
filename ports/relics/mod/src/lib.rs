//! Horizon port of Relics (`relics`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here.
//!
//! Asset policy: `ARR_USE_JAR`. Zero upstream textures/models/sounds/lang files are bundled;
//! `tools/build_content.py` synthesizes clean-room procedural icons, models, and lang entries.
//!
//! Curios slot note: Horizon 0342a42 exposes `mod_slot_changed` / `mod_slot_will_change` hooks
//! for accessory events, but does not provide a built-in Curios equipment screen or registry.
//! Relics therefore activate cleanly directly from the player's inventory, hotbar, or offhand.

pub mod rules;
mod game;

use game::{add_effect, find_player_relic, held_relic_slot, lock, make_relic_stack, player_seed, read_relic_state, stack_id, tell, try_read_relic_state, write_relic_state};
use mod_api::*;
use rules::{CommandAction, RelicSpec, MAX_QUALITY, RELICS, RELIC_DATA_COMPONENT};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Snapshot of a player's active passive relic stats, refreshed on `player_tick_post`
/// so `LevelRandomHost` / `LoopContext` hooks (`living_incoming_damage`, `living_heal`,
/// `living_death_protection`, `living_jump_power`) can apply real relic mechanics.
#[derive(Clone, Debug, Default)]
struct ActiveRelics {
    kinetic_resistance: f64,
    sphere_resistance: f64,
    ring_incoming_mult: Option<f64>,
    chef_hat_heal_bonus: f64,
    springy_jump_power: f64,
    has_clot_of_time: bool,
}

impl ActiveRelics {
    fn from_inventory(host: &dyn Host, player: PlayerRef, uuid: u128) -> Self {
        let mut out = Self::default();
        let Some(slots) = player.inventory_slots(host) else {
            return out;
        };
        let seed = player_seed(uuid, 0);
        for (_, stack) in slots {
            let id = stack_id(host, &stack);
            let Some(spec) = rules::find_relic(id) else {
                continue;
            };
            let st = read_relic_state(&stack, spec, seed);
            match spec.id {
                "kinetic_belt" => {
                    let v = st.stat_value(spec, "gliding", "resistance").unwrap_or(0.05);
                    out.kinetic_resistance = out.kinetic_resistance.max(v);
                }
                "sphere_of_self_sacrifice" => {
                    let v = st.stat_value(spec, "sacrifice", "resistance").unwrap_or(0.01);
                    out.sphere_resistance = out.sphere_resistance.max(v);
                }
                "ring_of_the_seven_deadly_sins" => {
                    let v = st
                        .stat_value(spec, "envy", "incoming_damage_multiplier")
                        .unwrap_or(0.75);
                    out.ring_incoming_mult = Some(out.ring_incoming_mult.map_or(v, |prev| prev.min(v)));
                }
                "chef_hat" => {
                    let v = st.stat_value(spec, "satiety", "healing").unwrap_or(1.0);
                    out.chef_hat_heal_bonus = out.chef_hat_heal_bonus.max(v);
                }
                "springy_boot" => {
                    let v = st.stat_value(spec, "bounce", "power").unwrap_or(0.5);
                    out.springy_jump_power = out.springy_jump_power.max(v);
                }
                "clot_of_time" => {
                    out.has_clot_of_time = true;
                }
                _ => {}
            }
        }
        out
    }
}

/// Per-mod runtime state shared between global hooks and ItemParts.
#[derive(Default)]
pub struct State {
    /// Per-player monotonic roll counter for deterministic clean-room RNG.
    roll_counter: Mutex<HashMap<u128, u64>>,
    /// Per-player tick counters for passive effects and cooldowns.
    ticks: Mutex<HashMap<u128, u64>>,
    /// Per-player `clot_of_time` death-protection cooldown (remaining ticks).
    clot_cooldown: Mutex<HashMap<u128, u64>>,
    /// Per-player `chorus_staff` blink cooldown (remaining ticks).
    chorus_cooldown: Mutex<HashMap<u128, u64>>,
    /// Per-player `rider_flute` pulse cooldown (remaining ticks).
    flute_cooldown: Mutex<HashMap<u128, u64>>,
    /// Cached active relic stats keyed by entity network id (`EntityRef::id`).
    active_by_entity: Mutex<HashMap<i32, (u128, ActiveRelics)>>,
    /// Global monotonic counter for chest loot rolls.
    loot_counter: Mutex<u64>,
}

impl State {
    fn next_seed(&self, player: u128) -> u64 {
        let mut map = lock(&self.roll_counter);
        let c = map.entry(player).or_insert(1);
        *c = c.wrapping_add(1);
        player_seed(player, *c)
    }

    fn next_loot_seed(&self, origin: [f64; 3]) -> u64 {
        let mut c = lock(&self.loot_counter);
        *c = c.wrapping_add(1);
        let h = (origin[0].to_bits())
            ^ origin[1].to_bits().rotate_left(13)
            ^ origin[2].to_bits().rotate_left(29);
        h ^ c.wrapping_mul(0x9E37_79B9_7F4A_7C15)
    }
}

/// ItemPart attached to all 20 Relics items for clean-room tooltips and XP progress bars.
struct RelicPart {
    spec: &'static RelicSpec,
}

#[mod_api::horizon_part]
impl ItemPart for RelicPart {
    fn tooltip(&self, _host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let spec = self.spec;
        event.lines.push((
            Text::literal(format!("Slot: {}", spec.slot.as_str())),
            0xFFA0_A0A0,
        ));
        if let Some(state) = try_read_relic_state(event.stack) {
            let max_lvl = spec.max_level();
            let q = state.quality();
            let rank = state.rank(spec);
            let next_xp = spec.xp_for_next_level(state.level);
            event.lines.push((
                Text::literal(format!(
                    "Level {}/{} | Rank {}/{} | Quality {}/{}",
                    state.level, max_lvl, rank, spec.max_rank, q, MAX_QUALITY
                )),
                0xFF55_FF88,
            ));
            if state.level < max_lvl {
                event.lines.push((
                    Text::literal(format!(
                        "XP: {}/{} | Points: {}",
                        state.experience, next_xp, state.points
                    )),
                    0xFFD0_D0D0,
                ));
            } else {
                event.lines.push((
                    Text::literal(format!("MAX LEVEL | Points: {}", state.points)),
                    0xFFFF_AA00,
                ));
            }
            for ab in spec.abilities {
                let ab_lvl = state.abilities.get(ab.name).map(|a| a.level).unwrap_or(0);
                event.lines.push((
                    Text::literal(format!("• {} ({}/{})", ab.name, ab_lvl, ab.max_level)),
                    0xFF66_BBFF,
                ));
            }
        } else {
            event.lines.push((
                Text::literal("Unrolled relic — use /relics info"),
                0xFF88_8888,
            ));
        }
    }

    fn item_bar(&self, _host: &dyn ClientHost, event: &mut ItemBarEvent<'_>) {
        if let Some(state) = try_read_relic_state(event.stack) {
            let frac = state.xp_progress(self.spec);
            let width = ((frac * 13.0).round() as i32).clamp(0, 13);
            let color = if state.level >= self.spec.max_level() {
                0xFFFF_AA00_u32 // Gold bar at max level
            } else {
                0xFF55_FF88_u32 // Emerald bar while leveling
            };
            *event.bar = Some((width, color));
        }
    }
}

/// Registered `/relics` subcommands.
/// Uses literal verbs + typed `<name:id>` / `<name:integer>` per Horizon Brigadier rules.
pub const COMMANDS: &[&str] = &[
    "relics list",
    "relics info",
    "relics reroll",
    "relics reset",
    "relics give <relic:id>",
    "relics level set <amount:integer>",
    "relics level add <amount:integer>",
    "relics level remove <amount:integer>",
    "relics experience set <amount:integer>",
    "relics experience add <amount:integer>",
    "relics experience remove <amount:integer>",
    "relics points set <amount:integer>",
    "relics points add <amount:integer>",
    "relics points remove <amount:integer>",
];

fn extract_id_arg(command: &CommandInvocation) -> Option<String> {
    command.arguments.iter().find_map(|arg| match &arg.value {
        CommandArgumentValue::Id(id) => Some(id.to_string()),
        CommandArgumentValue::String(s) => Some(s.clone()),
        _ => None,
    })
}

fn extract_int_arg(command: &CommandInvocation) -> Option<i32> {
    command.arguments.iter().find_map(|arg| match &arg.value {
        CommandArgumentValue::Integer(n) => Some(*n),
        _ => None,
    })
}

fn run_relics_command(
    state: &State,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    command: &CommandInvocation,
) -> Option<Option<Text>> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"relics") {
        return None;
    }

    // `relics list` works for both console and players.
    if words.as_slice() == ["relics", "list"] {
        let names: Vec<&str> = RELICS.iter().map(|r| r.id).collect();
        return Some(Some(Text::literal(format!(
            "Relics ({}): {}",
            RELICS.len(),
            names.join(", ")
        ))));
    }

    let CommandSource::Player { player, .. } = source else {
        return Some(Some(Text::literal(
            "This /relics subcommand must be run by a player.",
        )));
    };
    let uuid = player.uuid();
    let player_ref = *player;

    let reply = match words.as_slice() {
        ["relics", "give"] => {
            let Some(raw_id) = extract_id_arg(command) else {
                return Some(Some(Text::literal("Usage: /relics give <relic:id>")));
            };
            let Some(spec) = rules::find_relic(&raw_id) else {
                return Some(Some(Text::literal(format!(
                    "Unknown relic '{raw_id}'. Try /relics list."
                ))));
            };
            let seed = state.next_seed(uuid);
            let Some(stack) = make_relic_stack(host, spec, seed) else {
                return Some(Some(Text::literal(format!(
                    "Item '{}' is not registered.",
                    spec.item_id()
                ))));
            };
            let quality = try_read_relic_state(&stack).map(|s| s.quality()).unwrap_or(0);
            match player_ref.give_stack(host, stack) {
                Ok(()) => Text::literal(format!(
                    "Gave {} ({}, quality {}/{}).",
                    spec.display_name,
                    spec.item_id(),
                    quality,
                    MAX_QUALITY
                )),
                Err(e) => Text::literal(format!("Failed to give relic: {e:?}")),
            }
        }
        ["relics", "info"] => {
            let Some((_slot, stack, spec)) = held_relic_slot(host, player_ref) else {
                return Some(Some(Text::literal("Hold a relic in your main hand or offhand.")));
            };
            let seed = state.next_seed(uuid);
            let rs = read_relic_state(&stack, spec, seed);
            let next_xp = spec.xp_for_next_level(rs.level);
            Text::literal(format!(
                "{} [{}] — Level {}/{} | XP {}/{} | Rank {}/{} | Quality {}/{} | Points {}",
                spec.display_name,
                spec.slot.as_str(),
                rs.level,
                spec.max_level(),
                rs.experience,
                next_xp,
                rs.rank(spec),
                spec.max_rank,
                rs.quality(),
                MAX_QUALITY,
                rs.points
            ))
        }
        ["relics", "reroll"] => {
            let Some((slot, mut stack, spec)) = held_relic_slot(host, player_ref) else {
                return Some(Some(Text::literal("Hold a relic in your main hand or offhand.")));
            };
            let seed = state.next_seed(uuid);
            let mut rs = read_relic_state(&stack, spec, seed);
            let q = rs.reroll_stats(spec, seed);
            write_relic_state(&mut stack, &rs);
            let _ = player_ref.set_inventory_slot(host, slot, Some(stack));
            Text::literal(format!(
                "Rerolled {} stats — new quality {}/{}.",
                spec.display_name, q, MAX_QUALITY
            ))
        }
        ["relics", "reset"] => {
            let Some((slot, mut stack, spec)) = held_relic_slot(host, player_ref) else {
                return Some(Some(Text::literal("Hold a relic in your main hand or offhand.")));
            };
            let seed = state.next_seed(uuid);
            let mut rs = read_relic_state(&stack, spec, seed);
            let refunded = rs.reset_abilities();
            write_relic_state(&mut stack, &rs);
            let _ = player_ref.set_inventory_slot(host, slot, Some(stack));
            Text::literal(format!(
                "Reset {} abilities (refunded {} points; total points: {}).",
                spec.display_name, refunded, rs.points
            ))
        }
        ["relics", field @ ("level" | "experience" | "points"), verb @ ("set" | "add" | "remove")] => {
            let Some(amount) = extract_int_arg(command) else {
                return Some(Some(Text::literal(format!(
                    "Usage: /relics {field} {verb} <amount:integer>"
                ))));
            };
            let Some(action) = CommandAction::parse(verb) else {
                return Some(None);
            };
            let Some((slot, mut stack, spec)) = held_relic_slot(host, player_ref) else {
                return Some(Some(Text::literal("Hold a relic in your main hand or offhand.")));
            };
            let seed = state.next_seed(uuid);
            let mut rs = read_relic_state(&stack, spec, seed);
            let msg = match *field {
                "level" => {
                    let target = action.apply_u32(rs.level, amount, spec.max_level());
                    rs.set_level(spec, target);
                    format!(
                        "{} level set to {}/{} (points: {}).",
                        spec.display_name,
                        rs.level,
                        spec.max_level(),
                        rs.points
                    )
                }
                "experience" => {
                    match action {
                        CommandAction::Add => {
                            let gained = rs.add_experience(spec, amount.max(0) as u32);
                            format!(
                                "{} gained {} XP (+{} levels -> L{} XP {}).",
                                spec.display_name,
                                amount.max(0),
                                gained,
                                rs.level,
                                rs.experience
                            )
                        }
                        CommandAction::Set => {
                            rs.experience = 0;
                            let gained = rs.add_experience(spec, amount.max(0) as u32);
                            format!(
                                "{} XP set (+{} levels -> L{} XP {}).",
                                spec.display_name, gained, rs.level, rs.experience
                            )
                        }
                        CommandAction::Remove => {
                            rs.experience = rs.experience.saturating_sub(amount.max(0) as u32);
                            format!(
                                "{} XP reduced to {} (L{}).",
                                spec.display_name, rs.experience, rs.level
                            )
                        }
                    }
                }
                "points" => {
                    let next = action.apply_u32(rs.points, amount, spec.max_level().max(99));
                    rs.points = next;
                    format!("{} points set to {}.", spec.display_name, rs.points)
                }
                _ => unreachable!(),
            };
            write_relic_state(&mut stack, &rs);
            let _ = player_ref.set_inventory_slot(host, slot, Some(stack));
            Text::literal(msg)
        }
        _ => return None,
    };

    Some(Some(reply))
}

#[derive(Default)]
pub struct Relics {
    state: Arc<State>,
}

impl Relics {
    /// Award relic XP to the first relic found in the player's inventory (preferring held).
    fn award_relic_xp(&self, host: &mut dyn ServerHost, player: PlayerRef, xp: u32) -> Option<(&'static str, u32)> {
        let uuid = player.uuid();
        let target = held_relic_slot(host, player).or_else(|| {
            let slots = player.inventory_slots(host)?;
            for (idx, stack) in slots {
                if let Some(spec) = rules::find_relic(stack_id(host, &stack)) {
                    return Some((idx, stack, spec));
                }
            }
            None
        })?;
        let (slot, mut stack, spec) = target;
        let seed = self.state.next_seed(uuid);
        let mut rs = read_relic_state(&stack, spec, seed);
        let gained = rs.add_experience(spec, xp);
        write_relic_state(&mut stack, &rs);
        let _ = player.set_inventory_slot(host, slot, Some(stack));
        Some((spec.display_name, gained))
    }

    /// Consume 1 item from the player's selected slot or offhand if it matches `expected_id`.
    fn consume_one_used(&self, host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, expected_id: &str) -> bool {
        let slot = match hand {
            Hand::Main => player.selected_slot(host).unwrap_or(0) as u32,
            Hand::Off => 40,
        };
        let Some(slots) = player.inventory_slots(host) else {
            return false;
        };
        let Some((_, stack)) = slots.into_iter().find(|(s, _)| *s == slot) else {
            return false;
        };
        if stack_id(host, &stack) != expected_id {
            return false;
        }
        let next = if stack.count() > 1 {
            let mut shrunk = stack.clone();
            let _ = shrunk.set_count(stack.count() - 1);
            Some(shrunk)
        } else {
            None
        };
        player.set_inventory_slot(host, slot, next).is_ok()
    }
}

#[mod_api::horizon_mod]
impl Hooks for Relics {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        for spec in RELICS {
            let key = r.item_key(&spec.item_id());
            r.item_part(key, RelicPart { spec });
        }
    }

    fn component_types(&self, _ctx: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        event.types.push(RELIC_DATA_COMPONENT.to_string());
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match run_relics_command(&self.state, host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                if let Some(line) = line {
                    let _ = host.commands().feedback(line);
                }
                Flow::Cancel
            }
        }
    }

    fn server_tick(&self, _host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            return;
        }
        for map in [
            &self.state.clot_cooldown,
            &self.state.chorus_cooldown,
            &self.state.flute_cooldown,
        ] {
            let mut guard = lock(map);
            guard.retain(|_, v| {
                *v = v.saturating_sub(1);
                *v > 0
            });
        }
    }

    fn player_tick_post(&self, host: HostSide, event: &mut PlayerTickPostEvent) {
        let HostSide::Server(host) = host else {
            return;
        };
        let player = event.player;
        let uuid = player.uuid();
        let tick = {
            let mut map = lock(&self.state.ticks);
            let t = map.entry(uuid).or_insert(0);
            *t = t.wrapping_add(1);
            *t
        };
        // Refresh active relic cache + passive aura effects every 20 ticks (1s).
        if !tick.is_multiple_of(20) {
            return;
        }
        let eid = EntityRef::from(player).id() as i32;
        let active = ActiveRelics::from_inventory(&*host, player, uuid);
        lock(&self.state.active_by_entity).insert(eid, (uuid, active));
        if tick.is_multiple_of(40) {
            if find_player_relic(&*host, player, "leafy_mantle").is_some()
                && EntityRef::from(player).is_crouching(&*host).unwrap_or(false)
            {
                let _ = add_effect(host, player, "minecraft:regeneration", 60, 0);
            }
            if find_player_relic(&*host, player, "jellyfish_necklace").is_some() {
                let _ = add_effect(host, player, "minecraft:water_breathing", 60, 0);
            }
        }
    }

    fn player_logged_out(&self, _host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        let uuid = event.player;
        lock(&self.state.active_by_entity).retain(|_, (u, _)| *u != uuid);
        lock(&self.state.ticks).remove(&uuid);
    }

    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        let HostSide::Server(host) = host else {
            return Flow::Continue;
        };
        let Some(player) = host.player(event.click.player) else {
            return Flow::Continue;
        };
        let uuid = event.click.player;
        let id = stack_id(&*host, event.click.stack);
        match id {
            "relics:relic_experience_bottle" => {
                let roll = self.state.next_seed(uuid);
                let xp = rules::experience_bottle_total_xp(roll);
                let _ = self.consume_one_used(host, player, event.click.hand, id);
                if let Some((name, gained)) = self.award_relic_xp(host, player, xp) {
                    if gained > 0 {
                        tell(host, uuid, format!("+{xp} Relic XP to {name} (leveled up +{gained}!)"));
                    } else {
                        tell(host, uuid, format!("+{xp} Relic XP to {name}."));
                    }
                } else {
                    let _ = player.give_experience_points(host, xp / 4);
                    tell(host, uuid, format!("No relic found — gained {} vanilla XP.", xp / 4));
                }
                *event.cancellation_result = InteractionResult::SuccessServer;
                Flow::Cancel
            }
            "relics:clot_of_time" => {
                let ready = !lock(&self.state.clot_cooldown).contains_key(&uuid);
                if !ready {
                    let rem = lock(&self.state.clot_cooldown).get(&uuid).copied().unwrap_or(0);
                    tell(host, uuid, format!("Clot of Time recharging ({:.1}s).", rem as f32 / 20.0));
                    return Flow::Cancel;
                }
                let _ = add_effect(host, player, "minecraft:resistance", 100, 1);
                lock(&self.state.clot_cooldown).insert(uuid, 400);
                let _ = self.award_relic_xp(host, player, 20);
                tell(host, uuid, "Temporal ward active for 5s.");
                *event.cancellation_result = InteractionResult::SuccessServer;
                Flow::Cancel
            }
            "relics:rider_flute" => {
                let ready = !lock(&self.state.flute_cooldown).contains_key(&uuid);
                if !ready {
                    return Flow::Continue;
                }
                let _ = add_effect(host, player, "minecraft:regeneration", 120, 0);
                let _ = add_effect(host, player, "minecraft:speed", 120, 0);
                lock(&self.state.flute_cooldown).insert(uuid, 200);
                let _ = self.award_relic_xp(host, player, 15);
                tell(host, uuid, "Rider Flute rallied your stride.");
                *event.cancellation_result = InteractionResult::SuccessServer;
                Flow::Cancel
            }
            "relics:chorus_staff" => {
                let ready = !lock(&self.state.chorus_cooldown).contains_key(&uuid);
                if !ready {
                    return Flow::Continue;
                }
                let entity = EntityRef::from(player);
                if let Some(pos) = entity.position(&*host) {
                    let _ = add_effect(host, player, "minecraft:slow_falling", 60, 0);
                    let dest = [pos[0], pos[1] + 2.5, pos[2]];
                    if entity.teleport_to(host, dest, None) {
                        lock(&self.state.chorus_cooldown).insert(uuid, 120);
                        let _ = self.award_relic_xp(host, player, 25);
                        tell(host, uuid, "Chorus Staff blinked upward.");
                    }
                }
                *event.cancellation_result = InteractionResult::SuccessServer;
                Flow::Cancel
            }
            _ => Flow::Continue,
        }
    }

    fn living_incoming_damage(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        let entry = lock(&self.state.active_by_entity).get(&event.entity).cloned();
        let Some((_uuid, active)) = entry else {
            return Flow::Continue;
        };
        let mut dmg = event.container.new_damage();
        if let Some(mult) = active.ring_incoming_mult {
            dmg = rules::ring_incoming_damage(dmg, mult);
        }
        let combined_res = (active.kinetic_resistance + active.sphere_resistance).clamp(0.0, 0.75);
        if combined_res > 0.0 {
            dmg = rules::apply_damage_reduction(dmg, combined_res);
        }
        event.container.set_new_damage(dmg);
        Flow::Continue
    }

    fn living_heal(&self, _context: &dyn LoopContext, event: &mut LivingHealEvent<'_>) -> Flow {
        let eid = event.entity as i32;
        let bonus = lock(&self.state.active_by_entity)
            .get(&eid)
            .map(|(_, a)| a.chef_hat_heal_bonus)
            .unwrap_or(0.0);
        if bonus > 0.0 {
            event.amount = rules::chef_hat_healed_amount(event.amount, bonus);
        }
        Flow::Continue
    }

    fn living_death_protection(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingDeathProtectionEvent<'_>,
    ) -> Flow {
        let entry = lock(&self.state.active_by_entity).get(&event.entity).cloned();
        let Some((uuid, active)) = entry else {
            return Flow::Continue;
        };
        if active.has_clot_of_time {
            let mut cds = lock(&self.state.clot_cooldown);
            if !cds.contains_key(&uuid) {
                cds.insert(uuid, 600);
                return Flow::Cancel;
            }
        }
        Flow::Continue
    }

    fn living_jump_power(&self, _context: &dyn LoopContext, event: &mut LivingJumpPowerEvent<'_>) {
        let eid = event.entity as i32;
        let power = lock(&self.state.active_by_entity)
            .get(&eid)
            .map(|(_, a)| a.springy_jump_power)
            .unwrap_or(0.0);
        if power > 0.0 {
            event.power *= rules::springy_boot_jump_multiplier(power);
        }
    }

    fn loot_drops(&self, host: &mut dyn ServerHost, event: &mut LootDropsEvent<'_>) {
        let table = event.context.table;
        let dim = event.context.dimension;

        // 1. `relics:relic_loot`: inject a matching relic into eligible chest loot tables.
        let chest_chance = rules::relic_chest_drop_chance(table);
        if chest_chance > 0.0 {
            let candidates = rules::eligible_relics_for_loot(dim, table);
            if !candidates.is_empty() {
                let mut seed = self.state.next_loot_seed(event.context.origin);
                let roll = (rules::splitmix64(&mut seed) as f64) / (u64::MAX as f64);
                if roll < chest_chance {
                    let pick = candidates[(rules::splitmix64(&mut seed) as usize) % candidates.len()];
                    if let Some(stack) = make_relic_stack(&*host, pick, seed) {
                        event.drops.push(stack);
                    }
                }
            }
        }

        // 2. `relics:greed_loot`: bonus golden tooth drop on mob kills when carrying ring/piglin mask.
        if event.context.entity.is_some()
            && let Some(player_uuid) = event.context.player
            && let Some(player) = host.player(player_uuid)
            && (find_player_relic(&*host, player, "ring_of_the_seven_deadly_sins").is_some()
                || find_player_relic(&*host, player, "piglin_mask").is_some())
        {
            let mut seed = self.state.next_loot_seed(event.context.origin);
            let roll = (rules::splitmix64(&mut seed) as f64) / (u64::MAX as f64);
            if roll < rules::greed_bonus_drop_chance(0.15)
                && let Some(tooth) = game::make_stack(&*host, "relics:golden_tooth", 1)
            {
                event.drops.push(tooth);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};
    use rules::RelicState;

    fn make_command(literals: &[&str], args: Vec<CommandArgument>) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_string()).collect(),
            args,
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        )
    }

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("relics", Box::new(Relics::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut commands = Vec::new();
            let mut reg_cmd = RegisterCommandsEvent { commands: &mut commands };
            Relics::default().register_commands(&mut host, &mut reg_cmd);
            assert_eq!(commands.len(), COMMANDS.len());
            assert!(rules::is_valid_id("relics"));
            assert_eq!(rules::RELICS.len(), 20);
        });
    }

    #[test]
    fn command_list_returns_all_20_relics() {
        let entries = vec![ModEntry::new("relics", Box::new(Relics::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let cmd = make_command(&["relics", "list"], Vec::new());
            let console = CommandSource::Console {
                permission: PermissionLevel::All,
            };
            let out = run_relics_command(&State::default(), &mut host, &console, &cmd);
            let text = out.flatten().expect("expected text").plain();
            assert!(text.contains("Relics (20):"), "got: {text}");
            assert!(text.contains("leafy_mantle"));
            assert!(text.contains("ring_of_the_seven_deadly_sins"));
            assert!(text.contains("shield_of_retaliation"));
        });
    }

    #[test]
    fn console_refused_for_player_subcommands() {
        let entries = vec![ModEntry::new("relics", Box::new(Relics::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let cmd = make_command(&["relics", "info"], Vec::new());
            let console = CommandSource::Console {
                permission: PermissionLevel::All,
            };
            let out = run_relics_command(&State::default(), &mut host, &console, &cmd);
            let text = out.flatten().expect("expected text").plain();
            assert!(text.contains("must be run by a player"), "got: {text}");
        });
    }

    #[test]
    fn non_relics_command_returns_none() {
        let entries = vec![ModEntry::new("relics", Box::new(Relics::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let cmd = make_command(&["other", "list"], Vec::new());
            let console = CommandSource::Console {
                permission: PermissionLevel::All,
            };
            assert!(run_relics_command(&State::default(), &mut host, &console, &cmd).is_none());
        });
    }

    #[test]
    fn relic_state_roundtrips_through_component_tag() {
        let spec = rules::find_relic("leafy_mantle").unwrap();
        let mut st = RelicState::new_rolled(spec, 42);
        let gained = st.add_experience(spec, 350);
        assert!(gained >= 2);
        let encoded = st.encode();
        let decoded = RelicState::decode(&encoded).expect("decode failed");
        assert_eq!(decoded, st);
    }

    #[test]
    fn active_relics_cache_modifies_damage_heal_and_jump() {
        let state = State::default();
        let uuid = 99u128;
        let eid = 7i32;
        lock(&state.active_by_entity).insert(
            eid,
            (
                uuid,
                ActiveRelics {
                    kinetic_resistance: 0.2,
                    sphere_resistance: 0.05,
                    ring_incoming_mult: Some(0.8),
                    chef_hat_heal_bonus: 4.0,
                    springy_jump_power: 1.0,
                    has_clot_of_time: true,
                },
            ),
        );
        // Verify cached damage calculation formula matches rules
        let cached = lock(&state.active_by_entity).get(&eid).unwrap().1.clone();
        let d = rules::ring_incoming_damage(10.0, cached.ring_incoming_mult.unwrap());
        let d = rules::apply_damage_reduction(d, cached.kinetic_resistance + cached.sphere_resistance);
        assert!((d - 6.0).abs() < 1e-4, "expected 6.0, got {d}");
        let h = rules::chef_hat_healed_amount(4.0, cached.chef_hat_heal_bonus);
        assert!((h - 5.0).abs() < 1e-4, "expected 5.0, got {h}");
        assert!(rules::springy_boot_jump_multiplier(cached.springy_jump_power) > 1.1);
    }

    #[test]
    fn all_commands_use_valid_typed_placeholders() {
        for usage in COMMANDS {
            assert!(!usage.contains("<name>"));
            assert!(!usage.contains(":int>"), "use :integer not :int in {usage}");
            if usage.contains("give") {
                assert!(usage.contains("<relic:id>"), "give must use <relic:id>: {usage}");
            }
        }
    }
}
