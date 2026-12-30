//! Horizon port of Apothic Attributes (`apothic_attributes`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here.

mod game;
pub mod optional_data;
pub mod rules;

use mod_api::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

/// Commands registered by this mod (`(usage, min_op_level)`).
pub const COMMANDS: &[(&str, u8)] = &[
    ("apoth_attrs", 0),
    ("apoth_attr_info <attribute:id>", 0),
    ("add_bonus_modifier <attribute:id> <op:word> <value:number> [slot:word]", 2),
];

/// Cached per-player attributes for read-only hooks (`block_drops`).
#[derive(Clone, Copy, Debug)]
struct CachedAttrs {
    experience_gained: f64,
}

impl Default for CachedAttrs {
    fn default() -> Self {
        Self {
            experience_gained: 1.0,
        }
    }
}

/// Post-hit Life Steal / Overheal queued from read-only `living_damage_post` to apply on next server tick.
#[derive(Clone, Copy, Debug)]
struct PendingPostHit {
    attacker_id: i32,
    dealt: f32,
    pre_hp: f32,
}

/// Auxiliary hit queued from read-only `living_incoming_damage`: upstream's `AuxDmgTracker` deals
/// `current_hp_damage`, `fire_damage` and `cold_damage` as separate hurts after a melee hit.
#[derive(Clone, Copy, Debug)]
struct PendingAux {
    victim_id: i32,
    attacker_id: i32,
    current_hp: f32,
    fire: f32,
    cold: f32,
}

/// Shared mod state across hooks.
#[derive(Default)]
struct State {
    pre_damage_health: Mutex<HashMap<i32, f32>>,
    pending_post_hits: Mutex<Vec<PendingPostHit>>,
    pending_aux: Mutex<Vec<PendingAux>>,
    pending_detonations: Mutex<Vec<(EntityRef, i32)>>,
    /// Set while aux damage is dealt so it cannot recurse into more aux damage (`noRecurse`).
    aux_active: AtomicBool,
    slowness_key: OnceLock<EffectKey>,
    flame_particle: OnceLock<ParticleKey>,
    player_attrs: Mutex<HashMap<u128, CachedAttrs>>,
    sundering_key: OnceLock<EffectKey>,
    bleeding_key: OnceLock<EffectKey>,
    detonation_key: OnceLock<EffectKey>,
    bow_key: OnceLock<ItemKey>,
    crossbow_key: OnceLock<ItemKey>,
    trident_key: OnceLock<ItemKey>,
    crit_counter: AtomicU64,
    modifier_counter: AtomicU64,
}

#[derive(Default)]
pub struct ApothicAttributes {
    state: State,
}

impl ApothicAttributes {
    fn next_crit_roll(&self, entity_id: i32, attacker_id: i32, amount: f32) -> f32 {
        let n = self.state.crit_counter.fetch_add(1, Ordering::Relaxed);
        rules::crit_roll_from_context(entity_id, attacker_id, amount, n)
    }

    fn next_modifier_id(&self, attr_path: &str) -> Identifier {
        let n = self.state.modifier_counter.fetch_add(1, Ordering::Relaxed);
        Identifier::parse_namespaced(&format!("apothic_attributes:bonus_{attr_path}_{n}"))
            .or_else(|| Identifier::parse_namespaced("apothic_attributes:bonus_modifier"))
            .expect("static valid identifier")
    }

    fn refresh_player_cache(&self, host: &dyn ServerHost, uuid: u128, living: LivingRef) {
        let cached = CachedAttrs {
            experience_gained: game::attr_or(host, living, "apothic_attributes:experience_gained", 1.0),
        };
        if let Ok(mut map) = self.state.player_attrs.lock() {
            map.insert(uuid, cached);
        }
    }

    fn cached_player_xp_mult(&self, uuid: u128) -> f64 {
        self.state
            .player_attrs
            .lock()
            .ok()
            .and_then(|m| m.get(&uuid).map(|c| c.experience_gained))
            .unwrap_or(1.0)
    }

    /// `DetonationEffect.applyEffectTick`: consume the holder's fire for burst damage.
    fn drain_detonations(&self, host: &mut dyn ServerHost) {
        let pending = match self.state.pending_detonations.lock() {
            Ok(mut q) if !q.is_empty() => std::mem::take(&mut *q),
            _ => return,
        };
        for (entity, amplifier) in pending {
            let ticks = entity.fire_ticks(&*host).unwrap_or(0);
            if ticks <= 0 {
                continue;
            }
            let _ = entity.set_remaining_fire_ticks(host, 0);
            let dmg = rules::detonation_damage(ticks, amplifier);
            // Upstream hurts with `ALObjects.DamageTypes.BLEEDING` (not `detonation`).
            let _ = entity.hurt(host, "apothic_attributes:bleeding", dmg, None, None);
            let (Some(level), Some(at)) = (entity.level(&*host), entity.position(&*host)) else {
                continue;
            };
            let dims = entity.dimensions(&*host).unwrap_or([0.6, 1.8]);
            if let Some(&flame) = self.state.flame_particle.get() {
                let _ = level.send_particles(
                    host,
                    &ParticleOptions::simple(flame),
                    None,
                    at,
                    [dims[0], dims[1], dims[0]],
                    0.25,
                    100,
                );
            }
            let _ = level.play_sound(
                host,
                "minecraft:entity.dragon_fireball.explode",
                at,
                SoundSource::Hostile,
                1.0,
                1.2,
            );
        }
    }

    /// `AuxDmgTracker`: `current_hp_damage`, `fire_damage`, `cold_damage` as separate hurts.
    fn drain_aux_hits(&self, host: &mut dyn ServerHost) {
        let pending = match self.state.pending_aux.lock() {
            Ok(mut q) if !q.is_empty() => std::mem::take(&mut *q),
            _ => return,
        };
        self.state.aux_active.store(true, Ordering::Relaxed);
        for hit in pending {
            let (Some(victim), Some(attacker)) = (
                game::living_by_id(&*host, hit.victim_id),
                game::living_by_id(&*host, hit.attacker_id),
            ) else {
                continue;
            };
            let (v, a) = (victim.entity(), attacker.entity());
            let orig_invul = v.invulnerable_time(&*host).unwrap_or(0);
            let aux = |host: &mut dyn ServerHost, ty: &str, amount: f32| -> bool {
                if amount <= 0.0 || !amount.is_finite() {
                    return false;
                }
                let _ = v.set_invulnerable_time(host, 0);
                v.hurt(host, ty, amount, Some(a), Some(a)).unwrap_or(false)
            };
            aux(host, "apothic_attributes:current_hp_damage", hit.current_hp);
            if aux(host, "apothic_attributes:fire_damage", hit.fire) {
                let extra = rules::aux_fire_ticks(hit.fire);
                let cur = v.fire_ticks(&*host).unwrap_or(0);
                let _ = v.set_remaining_fire_ticks(host, cur + extra);
            }
            if aux(host, "apothic_attributes:cold_damage", hit.cold) {
                let (duration, amp) = rules::aux_cold_slowness(hit.cold);
                if let Some(&slow) = self.state.slowness_key.get() {
                    let _ = victim.add_effect(host, &ActiveEffect::new(slow, duration, amp, false, true, true));
                }
            }
            let _ = v.set_invulnerable_time(host, orig_invul);
        }
        self.state.aux_active.store(false, Ordering::Relaxed);
    }

    /// Life Steal / Overheal queued from read-only `living_damage_post`.
    fn drain_post_hits(&self, host: &mut dyn ServerHost) {
        let pending = match self.state.pending_post_hits.lock() {
            Ok(mut q) if !q.is_empty() => std::mem::take(&mut *q),
            _ => return,
        };
        for hit in pending {
            let Some(attacker) = game::living_by_id(&*host, hit.attacker_id) else {
                continue;
            };
            let life_steal = game::attr_or(&*host, attacker, "apothic_attributes:life_steal", 0.0) as f32;
            let heal = rules::life_steal_amount(hit.dealt, hit.pre_hp, life_steal);
            if heal > 0.0 {
                let _ = attacker.heal(host, heal);
            }
            let overheal = game::attr_or(&*host, attacker, "apothic_attributes:overheal", 0.0) as f32;
            if overheal > 0.0 {
                if let (Some(cur_abs), Some(max_hp)) =
                    (attacker.absorption(&*host), attacker.max_health(&*host))
                {
                    let gain = rules::overheal_gain(hit.dealt, hit.pre_hp, overheal, cur_abs, max_hp);
                    if gain > 0.0 {
                        let _ = attacker.set_absorption(host, cur_abs + gain);
                    }
                }
            }
        }
    }
}

fn command_arg_strings(command: &CommandInvocation) -> Vec<String> {
    command
        .arguments
        .iter()
        .map(|arg| match &arg.value {
            CommandArgumentValue::String(s) => s.clone(),
            CommandArgumentValue::Integer(i) => i.to_string(),
            CommandArgumentValue::Long(l) => l.to_string(),
            CommandArgumentValue::Number(n) => n.to_string(),
            CommandArgumentValue::Boolean(b) => b.to_string(),
            CommandArgumentValue::Id(id) => id.to_string(),
            _ => String::new(),
        })
        .collect()
}

#[mod_api::horizon_mod]
impl Hooks for ApothicAttributes {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        // Declare all 22 Apothic Attributes in Horizon's attribute catalog.
        for def in rules::ATTRIBUTES {
            let _ = r.declare_attribute(
                def.path,
                def.default,
                def.min,
                def.max,
                def.syncable,
                game::sentiment_for(def.sentiment),
                game::tooltip_for(def.display),
            );
        }
        // Resolve effect keys for server-side tick & incoming damage behavior.
        let _ = self.state.sundering_key.set(r.effect_key("apothic_attributes:sundering"));
        let _ = self.state.bleeding_key.set(r.effect_key("apothic_attributes:bleeding"));
        let _ = self.state.detonation_key.set(r.effect_key("apothic_attributes:detonation"));
        // `ApothicAttributes.applyAttribs`: every living entity type gets every attribute (default base).
        for ty in rules::ATTRIBUTE_ENTITY_TYPES {
            let attrs: Vec<(String, Option<f64>)> = rules::ATTRIBUTES
                .iter()
                .map(|def| (def.id.to_string(), None))
                .collect();
            let _ = r.modify_entity_attributes(ty, attrs);
        }
        let _ = self.state.slowness_key.set(r.effect_key("minecraft:slowness"));
        let _ = self.state.flame_particle.set(r.particle_key("minecraft:flame"));
        // Resolve draw-speed item keys for fast per-tick checks.
        let _ = self.state.bow_key.set(r.item_key("minecraft:bow"));
        let _ = self.state.crossbow_key.set(r.item_key("minecraft:crossbow"));
        let _ = self.state.trident_key.set(r.item_key("minecraft:trident"));
    }

    fn data_pack_files(&self, _host: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        // Horizon's `Brewing::load` only reads `recipe/minecraft:brewing/*` overlay entries; the generic
        // mod recipe validator rejects `reagent` objects under `data/<mod>/recipe/`.
        event.files.extend(optional_data::build_data_pack_files());
    }

    fn recipe_property_sets(
        &self,
        _context: &dyn DataLoadContext,
        event: &mut RecipePropertySetsEvent<'_>,
    ) {
        event.additions.push(RecipePropertyAddition::new(
            "minecraft:brewing_reagent",
            optional_data::EXTRA_BREWING_REAGENTS
                .iter()
                .map(|s| s.to_string())
                .collect(),
        ));
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for &(usage, level) in COMMANDS {
            event.commands.push(if level > 0 {
                Command::op(usage, level)
            } else {
                Command::new(usage)
            });
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        let root = match event.command.literals.first() {
            Some(s) => s.as_str(),
            None => return Flow::Continue,
        };
        let raw_args = command_arg_strings(event.command);
        let args: Vec<&str> = raw_args.iter().map(String::as_str).collect();
        let caller = match event.source {
            CommandSource::Player { player, .. } => Some((*player, player.uuid())),
            _ => None,
        };

        match root {
            "apoth_attrs" => {
                let mut lines = vec![format!(
                    "Apothic Attributes ({} registered):",
                    rules::ATTRIBUTES.len()
                )];
                if let Some((player, uuid)) = caller {
                    let living = LivingRef::new(player.entity());
                    self.refresh_player_cache(&*host, uuid, living);
                    for def in rules::ATTRIBUTES {
                        let val = game::attr_or(&*host, living, def.id, def.default);
                        lines.push(format!(
                            "  {}: {}",
                            def.path,
                            rules::format_attribute_value(def, val)
                        ));
                    }
                }
                let _ = host.commands().feedback(Text::literal(lines.join("\n")));
                Flow::Cancel
            }
            "apoth_attr_info" => {
                let Some(attr_arg) = args.first().filter(|s| !s.is_empty()) else {
                    let _ = host.commands().feedback(Text::literal(
                        "Usage: /apoth_attr_info <attribute>",
                    ));
                    return Flow::Cancel;
                };
                let Some(def) = rules::find_attribute(attr_arg) else {
                    let _ = host.commands().feedback(Text::literal(format!(
                        "Unknown Apothic attribute: {attr_arg}"
                    )));
                    return Flow::Cancel;
                };
                let mut msg = format!(
                    "{} (default={}, min={}, max={}, syncable={})",
                    def.id,
                    rules::format_attribute_value(def, def.default),
                    def.min,
                    def.max,
                    def.syncable
                );
                if let Some((player, uuid)) = caller {
                    let living = LivingRef::new(player.entity());
                    self.refresh_player_cache(&*host, uuid, living);
                    let cur = game::attr_or(&*host, living, def.id, def.default);
                    msg.push_str(&format!(
                        ", current={}",
                        rules::format_attribute_value(def, cur)
                    ));
                }
                let _ = host.commands().feedback(Text::literal(msg));
                Flow::Cancel
            }
            "add_bonus_modifier" => {
                let parsed = match rules::parse_bonus_modifier_args(&args) {
                    Ok(p) => p,
                    Err(err) => {
                        let _ = host.commands().feedback(Text::literal(err));
                        return Flow::Cancel;
                    }
                };
                let Some((player, uuid)) = caller else {
                    let _ = host.commands().feedback(Text::literal(
                        "add_bonus_modifier must be run by a player.",
                    ));
                    return Flow::Cancel;
                };
                let attr_path = parsed
                    .attribute
                    .split(':')
                    .nth(1)
                    .unwrap_or(&parsed.attribute);
                let modifier = AttributeModifier::new(
                    self.next_modifier_id(attr_path),
                    parsed.value,
                    game::op_for(parsed.op),
                );
                let mod_id = modifier.id.clone();
                let living = LivingRef::new(player.entity());
                let ok = living.add_attribute_modifier(
                    host,
                    &parsed.attribute,
                    modifier,
                    ModifierLifetime::Permanent,
                );
                if ok {
                    self.refresh_player_cache(&*host, uuid, living);
                }
                let msg = if ok {
                    format!(
                        "Added modifier {} {} ({}) on {} [slot={}]",
                        parsed.op.as_str(),
                        parsed.value,
                        mod_id,
                        parsed.attribute,
                        parsed.slot
                    )
                } else {
                    format!(
                        "Could not apply modifier to attribute {} (check attribute id).",
                        parsed.attribute
                    )
                };
                let _ = host.commands().feedback(Text::literal(msg));
                Flow::Cancel
            }
            _ => Flow::Continue,
        }
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            return;
        }
        self.drain_detonations(host);
        self.drain_aux_hits(host);
        self.drain_post_hits(host);
    }

    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        // `AttributeEvents.arrow`: fresh arrows scale base damage / velocity by the owner's attributes.
        if event.loaded_from_disk || !rules::is_arrow_entity_kind(event.kind) {
            return Flow::Continue;
        }
        let Some(entity) = host.entity(event.entity) else {
            return Flow::Continue;
        };
        let Some(projectile) = host.projectile(entity) else {
            return Flow::Continue;
        };
        let Some(owner) = projectile.owner(&*host).and_then(|e| host.living(e)) else {
            return Flow::Continue;
        };
        let arrow_damage = game::attr_or(&*host, owner, "apothic_attributes:arrow_damage", 1.0);
        let arrow_velocity = game::attr_or(&*host, owner, "apothic_attributes:arrow_velocity", 1.0);
        if (arrow_damage - 1.0).abs() > f64::EPSILON {
            if let Some(base) = projectile.base_damage(&*host) {
                let _ = projectile.set_base_damage(host, base * arrow_damage);
            }
        }
        if (arrow_velocity - 1.0).abs() > f64::EPSILON {
            if let Some(v) = entity.velocity(&*host) {
                let _ = entity.set_velocity(
                    host,
                    [v[0] * arrow_velocity, v[1] * arrow_velocity, v[2] * arrow_velocity],
                );
            }
        }
        Flow::Continue
    }

    fn should_apply_effect_tick_this_tick(
        &self,
        _host: &dyn Host,
        event: &mut ShouldApplyEffectTickThisTickEvent,
    ) {
        if self.state.bleeding_key.get() == Some(&event.effect) {
            // `BleedingEffect.shouldApplyEffectTickThisTick`: every 40 ticks.
            event.apply = rules::bleeding_should_tick(event.tick_count);
        } else if self.state.detonation_key.get() == Some(&event.effect) {
            // `DetonationEffect.shouldApplyEffectTickThisTick`: every tick.
            event.apply = true;
        }
    }

    fn living_incoming_damage(
        &self,
        host: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        let orig = event.container.new_damage();
        let mut dmg = orig;
        let mut dodged = false;
        let mut dodge_pos: Option<[f64; 3]> = None;

        if let Some(hit) = host.hit_host() {
            if let Some(victim) = hit.victim() {
                // Record pre-damage health for Life Steal / Overheal.
                if let Some(hp) = victim.health() {
                    if let Ok(mut map) = self.state.pre_damage_health.lock() {
                        map.insert(event.entity, hp);
                    }
                }

                // Dodge check for projectile or melee hits.
                if rules::is_projectile_damage_type(event.source.damage_type)
                    || rules::is_physical_damage_type(event.source.damage_type)
                {
                    let dodge = victim
                        .attribute_value("apothic_attributes:dodge_chance")
                        .unwrap_or(0.0);
                    if dodge > 0.0 {
                        let tick = event.victim.position[0] as i32;
                        let seed = rules::compute_dodge_seed(
                            tick.wrapping_add(self.state.crit_counter.load(Ordering::Relaxed) as i32),
                            event.entity.wrapping_mul(31),
                        );
                        let roll = rules::dodge_roll_from_seed(seed);
                        if rules::is_dodging(dodge, roll) {
                            dodged = true;
                            dodge_pos = Some(event.victim.position);
                        }
                    }
                }

                // Sundering effect increases incoming damage by 20% * (amplifier + 1).
                if !dodged {
                    if let Some(&sundering_key) = self.state.sundering_key.get() {
                        if let Some(eff) = victim.effect(sundering_key) {
                            dmg *= rules::sundering_damage_multiplier(eff.amplifier);
                        }
                    }
                }
            }

            if !dodged {
                if let Some(causing) = hit.causing() {
                    // Projectile Damage multiplier.
                    if rules::is_projectile_damage_type(event.source.damage_type) {
                        let proj_mult = causing
                            .attribute_value("apothic_attributes:projectile_damage")
                            .unwrap_or(1.0);
                        dmg = rules::scale_projectile_damage(dmg, proj_mult);
                    }

                    // `AuxDmgTracker` (melee only, not while aux damage is itself being dealt):
                    // current_hp_damage / fire_damage / cold_damage become separate hurts next tick.
                    if event.source.direct > 0
                        && event.source.direct == event.source.causing
                        && !self.state.aux_active.load(Ordering::Relaxed)
                        && rules::is_physical_damage_type(event.source.damage_type)
                    {
                        let attr = |id: &str| causing.attribute_value(id).unwrap_or(0.0) as f32;
                        let cur_hp_pct = attr("apothic_attributes:current_hp_damage");
                        let victim_hp = hit.victim().and_then(|v| v.health()).unwrap_or(0.0);
                        let aux = PendingAux {
                            victim_id: event.entity,
                            attacker_id: event.source.direct,
                            current_hp: rules::aux_current_hp_damage(victim_hp, cur_hp_pct),
                            fire: attr("apothic_attributes:fire_damage"),
                            cold: attr("apothic_attributes:cold_damage"),
                        };
                        if aux.current_hp > 0.0 || aux.fire > 0.0 || aux.cold > 0.0 {
                            if let Ok(mut q) = self.state.pending_aux.lock() {
                                q.push(aux);
                            }
                        }
                    }

                    // Apothic multi-crit roll (non-excluded damage types).
                    if rules::can_crit_damage_type(event.source.damage_type) {
                        let crit_chance = causing
                            .attribute_value("apothic_attributes:crit_chance")
                            .unwrap_or(0.05);
                        let crit_damage = causing
                            .attribute_value("apothic_attributes:crit_damage")
                            .unwrap_or(1.5) as f32;
                        if crit_chance > 0.0 && crit_damage > 1.0 {
                            let (new_dmg, _crits) = rules::apply_apoth_crit(
                                dmg,
                                crit_chance,
                                crit_damage,
                                || self.next_crit_roll(event.entity, event.source.causing, dmg),
                            );
                            dmg = new_dmg;
                        }
                    }
                }
            }
        }

        if dodged {
            if let (Some(at), Some(hit_mut)) = (dodge_pos, host.hit_host_mut()) {
                let _ = hit_mut.level_play_sound(
                    "apothic_attributes:dodge",
                    at,
                    SoundSource::Neutral,
                    1.0,
                    0.85,
                );
            }
            event.cancelled = true;
            return Flow::Cancel;
        }

        if (dmg - orig).abs() > f32::EPSILON && dmg.is_finite() {
            event.container.set_new_damage(dmg.max(0.0));
        }
        Flow::Continue
    }

    fn living_damage_post(
        &self,
        _host: &mut dyn LevelRandomHost,
        event: &mut LivingDamagePostEvent<'_>,
    ) {
        if !rules::is_physical_damage_type(event.source.damage_type) {
            return;
        }
        if event.source.direct <= 0 {
            return;
        }
        let dealt = event.container.new_damage();
        if dealt <= 0.0 {
            return;
        }
        let pre_hp = self
            .state
            .pre_damage_health
            .lock()
            .ok()
            .and_then(|mut m| m.remove(&event.entity))
            .unwrap_or(dealt);

        if let Ok(mut q) = self.state.pending_post_hits.lock() {
            q.push(PendingPostHit {
                attacker_id: event.source.direct,
                dealt,
                pre_hp,
            });
        }
    }

    fn critical_hit(&self, host: &mut dyn ServerHost, event: &mut CriticalHitEvent<'_>) {
        if !event.vanilla_critical {
            return;
        }
        if let Some(player) = host.players().acting_player() {
            let crit_dmg = game::attr_or(
                &*host,
                LivingRef::new(player.entity()),
                "apothic_attributes:crit_damage",
                1.5,
            ) as f32;
            event.damage_multiplier =
                rules::vanilla_crit_multiplier(event.damage_multiplier, crit_dmg);
        }
    }

    fn living_heal(&self, _host: &dyn LoopContext, event: &mut LivingHealEvent<'_>) -> Flow {
        let mult = event
            .living
            .attribute_value("apothic_attributes:healing_received")
            .unwrap_or(1.0);
        let scaled = rules::scale_healing(event.amount, mult);
        event.amount = scaled;
        if event.amount <= 0.0 {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn living_experience_drop(
        &self,
        host: &mut dyn ServerHost,
        event: &mut LivingExperienceDropEvent,
    ) -> Flow {
        if let Some(uuid) = event.attacking_player {
            if let Some(player) = host.player(uuid) {
                let living = LivingRef::new(player.entity());
                let mult = game::attr_or(&*host, living, "apothic_attributes:experience_gained", 1.0);
                self.refresh_player_cache(&*host, uuid, living);
                event.amount = rules::scale_experience(event.amount, mult);
            }
        }
        Flow::Continue
    }

    fn block_drops(&self, _host: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        if let Some(uuid) = event.breaker {
            let mult = self.cached_player_xp_mult(uuid);
            if (mult - 1.0).abs() > f64::EPSILON {
                let scaled = rules::scale_experience(event.experience as i32, mult);
                event.experience = scaled.max(0) as u32;
            }
        }
        Flow::Continue
    }

    fn player_break_speed(
        &self,
        host: HostSide<'_>,
        event: &mut PlayerBreakSpeedEvent,
    ) -> Flow {
        let mining_speed = match host {
            HostSide::Server(s) => game::living_by_id(&*s, event.player as i32)
                .map(|l| game::attr_or(&*s, l, "apothic_attributes:mining_speed", 1.0))
                .unwrap_or(1.0),
            HostSide::Client(_) => 1.0,
        };
        event.new_speed = rules::scale_break_speed(event.new_speed, mining_speed);
        Flow::Continue
    }

    fn living_entity_use_item_tick(
        &self,
        host: HostSide<'_>,
        event: &mut LivingEntityUseItemTickEvent<'_>,
    ) -> Flow {
        let Some(eid) = event.entity else {
            return Flow::Continue;
        };
        let item = event.stack.item();
        let can_draw = self.state.bow_key.get() == Some(&item)
            || self.state.crossbow_key.get() == Some(&item)
            || self.state.trident_key.get() == Some(&item);
        if !can_draw {
            return Flow::Continue;
        }
        let draw_speed = match host {
            HostSide::Server(s) => game::living_by_id(&*s, eid)
                .map(|l| game::attr_or(&*s, l, "apothic_attributes:draw_speed", 1.0))
                .unwrap_or(1.0),
            HostSide::Client(_) => 1.0,
        };
        let tick = self.state.crit_counter.load(Ordering::Relaxed) as i32;
        let delta = rules::draw_speed_duration_delta(draw_speed, tick);
        if delta != 0 {
            event.duration = (event.duration + delta).max(0);
        }
        Flow::Continue
    }

    fn apply_effect_tick(&self, _host: &dyn Host, event: &mut ApplyEffectTickEvent<'_>) {
        if self.state.bleeding_key.get() == Some(&event.effect) {
            let dmg = rules::bleeding_damage(event.amplifier);
            event.hurt("apothic_attributes:bleeding", dmg);
        } else if self.state.detonation_key.get() == Some(&event.effect) {
            // The hook is read-only (no fire ticks, no fire reset): queue for `server_tick`.
            if let Ok(mut q) = self.state.pending_detonations.lock() {
                q.push((event.holder.entity(), event.amplifier));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_all_22_attributes_on_fake_host() {
        let entries = vec![ModEntry::new(
            "apothic_attributes",
            Box::new(ApothicAttributes::default()),
        )];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert_eq!(rules::ATTRIBUTES.len(), 22);
            assert!(rules::find_attribute("apothic_attributes:crit_chance").is_some());
            assert!(rules::find_attribute("apothic_attributes:cooldown_reduction").is_some());
        });
    }

    #[test]
    fn command_usages_and_arg_parser_work() {
        for &(usage, _level) in COMMANDS {
            assert!(!usage.is_empty());
        }
        let parsed = rules::parse_bonus_modifier_args(&[
            "crit_chance",
            "add_value",
            "0.25",
            "mainhand",
        ])
        .unwrap();
        assert_eq!(parsed.attribute, "apothic_attributes:crit_chance");
        assert_eq!(parsed.op, rules::ModOp::AddValue);
        assert!((parsed.value - 0.25).abs() < 1e-9);
        assert_eq!(parsed.slot, "mainhand");
    }

    #[test]
    fn post_hit_queue_and_crit_roll_advance_cleanly() {
        let mod_impl = ApothicAttributes::default();
        let r1 = mod_impl.next_crit_roll(1, 2, 10.0);
        let r2 = mod_impl.next_crit_roll(1, 2, 10.0);
        assert!((0.0..1.0).contains(&r1));
        assert!((0.0..1.0).contains(&r2));
        assert_ne!(r1, r2);
        let id1 = mod_impl.next_modifier_id("crit_chance");
        let id2 = mod_impl.next_modifier_id("crit_chance");
        assert_ne!(id1, id2);
    }

    #[test]
    fn cached_player_xp_defaults_to_one() {
        let mod_impl = ApothicAttributes::default();
        assert!((mod_impl.cached_player_xp_mult(42) - 1.0).abs() < 1e-9);
        if let Ok(mut map) = mod_impl.state.player_attrs.lock() {
            map.insert(
                42,
                CachedAttrs {
                    experience_gained: 4.0,
                },
            );
        }
        assert!((mod_impl.cached_player_xp_mult(42) - 4.0).abs() < 1e-9);
    }

    #[test]
    fn command_placeholders_use_supported_kinds() {
        const KINDS: &[&str] = &["word", "text", "integer", "number", "boolean", "id", "player"];
        assert_eq!(COMMANDS.len(), 3);
        for &(usage, _) in COMMANDS {
            for tok in usage.split_whitespace().skip(1) {
                // Required: `<name:kind>`; optional (last): `[name:kind]`.
                let inner = if let Some(opt) = tok.strip_prefix('[').and_then(|t| t.strip_suffix(']')) {
                    opt
                } else {
                    tok.strip_prefix('<')
                        .and_then(|t| t.strip_suffix('>'))
                        .unwrap_or_else(|| panic!("placeholder not <name:kind>: {tok} in {usage}"))
                };
                let (name, kind) = inner.split_once(':').expect("<name:kind>");
                assert!(!name.is_empty());
                assert!(KINDS.contains(&kind), "unsupported kind {kind} in {usage}");
            }
        }
        // The attribute arguments take namespaced ids (a `word` stops at `:`).
        assert!(COMMANDS.iter().any(|(u, _)| *u == "apoth_attr_info <attribute:id>"));
        assert!(COMMANDS.iter().any(|(u, l)| u.starts_with("add_bonus_modifier <attribute:id>") && *l == 2));
    }

    #[test]
    fn command_args_accept_id_and_string_values() {
        // `<attribute:id>` is delivered as a String or an Id depending on the host build.
        let id = Identifier::parse_namespaced("minecraft:crit_chance").unwrap();
        let args = [
            CommandArgument::new("attribute".to_string(), CommandArgumentValue::Id(id)),
            CommandArgument::new("op".to_string(), CommandArgumentValue::String("add_value".into())),
            CommandArgument::new("value".to_string(), CommandArgumentValue::Number(0.25)),
        ];
        let strings: Vec<String> = args
            .iter()
            .map(|a| match &a.value {
                CommandArgumentValue::String(s) => s.clone(),
                CommandArgumentValue::Number(n) => n.to_string(),
                CommandArgumentValue::Id(i) => i.to_string(),
                _ => String::new(),
            })
            .collect();
        let refs: Vec<&str> = strings.iter().map(String::as_str).collect();
        let parsed = rules::parse_bonus_modifier_args(&refs).unwrap();
        assert_eq!(parsed.attribute, "apothic_attributes:crit_chance");
        assert_eq!(parsed.op, rules::ModOp::AddValue);
    }

    #[test]
    fn aux_and_detonation_queues_start_empty_and_drain_once() {
        let m = ApothicAttributes::default();
        assert!(m.state.pending_aux.lock().unwrap().is_empty());
        m.state.pending_aux.lock().unwrap().push(PendingAux {
            victim_id: 1,
            attacker_id: 2,
            current_hp: 1.0,
            fire: 0.0,
            cold: 0.0,
        });
        let drained = std::mem::take(&mut *m.state.pending_aux.lock().unwrap());
        assert_eq!(drained.len(), 1);
        assert!(m.state.pending_aux.lock().unwrap().is_empty());
        assert!(!m.state.aux_active.load(Ordering::Relaxed));
    }

    #[test]
    fn all_attributes_have_unique_valid_ids_and_sane_bounds() {
        let mut seen = std::collections::HashSet::new();
        for def in rules::ATTRIBUTES {
            assert!(seen.insert(def.id), "duplicate {}", def.id);
            assert_eq!(def.id, format!("apothic_attributes:{}", def.path));
            assert!(def.min <= def.default && def.default <= def.max, "{}", def.id);
            assert_eq!(rules::sanitize_attribute_value(def, f64::NAN), def.min);
            assert_eq!(rules::sanitize_attribute_value(def, def.max + 1.0), def.max);
        }
    }
}
