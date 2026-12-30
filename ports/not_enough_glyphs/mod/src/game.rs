//! Thin helpers bridging pure `rules` and Horizon host traits.
use std::collections::BTreeMap;
use std::sync::Mutex;

use mod_api::*;

use crate::rules::{
    self, ActiveContingency, ContingencyTracker, ContingencyTrigger, GlyphKind, ResizeOutcome,
    Rng, SpellBinderState, TargetSnapshot,
};

/// Registered `/neg` command usages (using `<name:id>` and `<name:integer>` per Horizon rules).
pub const COMMANDS: &[&str] = &[
    "neg status",
    "neg glyphs",
    "neg glyph <glyph:id>",
    "neg binder status",
    "neg binder slot <slot:integer>",
    "neg binder dye <color:word>",
    "neg binder thread <thread:id>",
    "neg binder cast <base_mana:integer>",
    "neg contingency <trigger:word> <seconds:integer>",
    "neg filter <filter:id> <amp:integer> <light:integer>",
    "neg flatten <hardness:integer> <amp:integer>",
    "neg resize <amp:integer>",
    "neg stuffed <level:integer>",
];

/// Thread-safe runtime state for Not Enough Glyphs.
pub struct NegState {
    pub inner: Mutex<InnerState>,
}

pub struct InnerState {
    pub binders: BTreeMap<u128, SpellBinderState>,
    pub contingencies: BTreeMap<u32, ContingencyTracker>,
    /// Tracks entity id -> online player uuid for delivering tick/expire messages.
    pub entity_to_player: BTreeMap<u32, u128>,
    /// Tracks player uuid -> entity id for mapping commands to entity contingencies.
    pub player_to_entity: BTreeMap<u128, u32>,
    /// Tracks stuffed amplifier (`level - 1`) applied via `/neg stuffed` or feed spells.
    pub stuffed: BTreeMap<u32, u8>,
    pub rng: Rng,
}

impl Default for NegState {
    fn default() -> Self {
        Self {
            inner: Mutex::new(InnerState {
                binders: BTreeMap::new(),
                contingencies: BTreeMap::new(),
                entity_to_player: BTreeMap::new(),
                player_to_entity: BTreeMap::new(),
                stuffed: BTreeMap::new(),
                rng: Rng::new(0x4E45_475F_3236_3431),
            }),
        }
    }
}

impl NegState {
    pub fn record_player(&self, uuid: u128, entity_id: u32) {
        if let Ok(mut st) = self.inner.lock() {
            st.entity_to_player.insert(entity_id, uuid);
            st.player_to_entity.insert(uuid, entity_id);
        }
    }

    pub fn binder_status_line(&self, uuid: u128) -> String {
        let Ok(st) = self.inner.lock() else {
            return "Spell Binder state unavailable".into();
        };
        let b = st.binders.get(&uuid);
        let (slot, dye, threads) = match b {
            Some(b) => (
                b.active_slot,
                b.dye.as_str(),
                b.threads.keys().cloned().collect::<Vec<_>>(),
            ),
            None => (0, "purple", Vec::new()),
        };
        let thread_list = if threads.is_empty() {
            "none".to_string()
        } else {
            threads.join(",")
        };
        format!(
            "Spell Binder: slot={slot} dye={dye} threads=[{thread_list}]"
        )
    }
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Extract a string/id argument by name.
fn arg_str(cmd: &CommandInvocation, name: &str) -> Option<String> {
    cmd.arguments.iter().find(|a| a.name == name).and_then(|a| match &a.value {
        CommandArgumentValue::String(s) => Some(s.clone()),
        CommandArgumentValue::Id(id) => Some(id.to_string()),
        _ => None,
    })
}

/// Extract an integer argument by name.
fn arg_int(cmd: &CommandInvocation, name: &str) -> Option<i32> {
    cmd.arguments.iter().find(|a| a.name == name).and_then(|a| match &a.value {
        CommandArgumentValue::Integer(v) => Some(*v),
        _ => None,
    })
}

/// Execute a parsed `/neg` command and return the feedback message (or `None` if not ours).
pub fn run_command(
    state: &NegState,
    _host: &mut dyn ServerHost,
    source: &CommandSource,
    cmd: &CommandInvocation,
) -> Option<String> {
    let lits: Vec<&str> = cmd.literals.iter().map(String::as_str).collect();
    if lits.first().copied() != Some("neg") {
        return None;
    }

    // Identify caller UUID (console uses sentinel 0).
    let (player_uuid, entity_id) = match source {
        CommandSource::Player { player, .. } => {
            let uuid = player.uuid();
            let eid = player.entity().id();
            state.record_player(uuid, eid);
            (uuid, Some(eid))
        }
        _ => (0_u128, cmd.entity.map(|e| e.id())),
    };

    let msg = match lits.as_slice() {
        ["neg", "status"] => {
            let Ok(st) = state.inner.lock() else {
                return Some("Not Enough Glyphs: state lock error".into());
            };
            let binder = st.binders.get(&player_uuid);
            let armed = entity_id
                .and_then(|eid| st.contingencies.get(&eid))
                .map_or(0, |t| t.armed.len());
            let slot = binder.map_or(0, |b| b.active_slot);
            let dye = binder.map_or("purple", |b| b.dye.as_str());
            format!(
                "Not Enough Glyphs active: glyphs={} threads={} effects=3 entities=2 binder_slot={slot} binder_dye={dye} armed_contingencies={armed}",
                rules::GLYPHS.len(),
                rules::THREADS.len()
            )
        }
        ["neg", "glyphs"] => format!(
            "NEG Glyphs ({}): effects={} forms={} propagators={} filters={} contingencies={} threads={}",
            rules::GLYPHS.len(),
            rules::count_glyphs_by_kind(GlyphKind::Effect),
            rules::count_glyphs_by_kind(GlyphKind::Form),
            rules::count_glyphs_by_kind(GlyphKind::Propagator),
            rules::count_glyphs_by_kind(GlyphKind::Filter),
            rules::count_glyphs_by_kind(GlyphKind::Contingency),
            rules::THREADS.len()
        ),
        ["neg", "glyph"] => {
            let id = arg_str(cmd, "glyph").unwrap_or_default();
            match rules::find_glyph(&id) {
                Some(g) => format!(
                    "{} ({}:{}) kind={} tier={} mana={} school={} enabled={} — {}",
                    g.display_name,
                    rules::MOD_ID,
                    g.id,
                    g.kind.as_str(),
                    g.tier as u8,
                    g.mana_cost,
                    g.school.as_str(),
                    g.enabled_by_default,
                    g.description
                ),
                None => format!("Unknown NEG glyph: {id}"),
            }
        }
        ["neg", "binder", "status"] => state.binder_status_line(player_uuid),
        ["neg", "binder", "slot"] => {
            let slot = arg_int(cmd, "slot").unwrap_or(-1);
            if slot < 0 {
                return Some(format!("Invalid slot {slot} (expected 0..9)"));
            }
            let Ok(mut st) = state.inner.lock() else {
                return Some("State lock error".into());
            };
            let binder = st.binders.entry(player_uuid).or_default();
            if binder.set_active_slot(slot as usize) {
                format!("Spell Binder active slot set to {slot}")
            } else {
                format!("Invalid slot {slot} (expected 0..{})", rules::BINDER_ACTIVE_SLOTS - 1)
            }
        }
        ["neg", "binder", "dye"] => {
            let color = arg_str(cmd, "color").unwrap_or_default();
            let Ok(mut st) = state.inner.lock() else {
                return Some("State lock error".into());
            };
            let binder = st.binders.entry(player_uuid).or_default();
            if binder.set_dye(&color) {
                format!("Spell Binder dyed {}", binder.dye)
            } else {
                format!("Unknown dye color: {color}")
            }
        }
        ["neg", "binder", "thread"] => {
            let tid = arg_str(cmd, "thread").unwrap_or_default();
            let Ok(mut st) = state.inner.lock() else {
                return Some("State lock error".into());
            };
            let binder = st.binders.entry(player_uuid).or_default();
            match binder.toggle_thread(&tid) {
                Some(added) => {
                    let m = binder.modifiers();
                    let verb = if added { "attached" } else { "removed" };
                    format!(
                        "Spell Binder thread {verb}: {} (mana_discount={} spell_dmg={:+.1} melee_dmg={:+.1} kb={:+.1} crit={:.0}%/{:+.0}% wild={:.0}%)",
                        rules::full_id(&tid),
                        m.mana_discount,
                        m.spell_damage_bonus,
                        m.melee_damage,
                        m.melee_knockback,
                        m.spell_crit_chance * 100.0,
                        m.spell_crit_damage * 100.0,
                        m.wild_magic_chance * 100.0
                    )
                }
                None => format!("Unknown focus thread: {tid}"),
            }
        }
        ["neg", "binder", "cast"] => {
            let base_mana = arg_int(cmd, "base_mana").unwrap_or(0).max(0) as u32;
            let Ok(mut st) = state.inner.lock() else {
                return Some("State lock error".into());
            };
            let (slot, effective, wild) = {
                let mut rng = st.rng;
                let binder = st.binders.entry(player_uuid).or_default();
                let slot = binder.active_slot;
                let effective = binder.effective_mana_cost(base_mana);
                let wild = binder.roll_wild_magic(&mut rng);
                st.rng = rng;
                (slot, effective, wild)
            };
            format!(
                "Spell Binder cast slot={slot} base_mana={base_mana} effective_mana={effective} wild_magic_proc={wild}"
            )
        }
        ["neg", "contingency"] => {
            let trigger_str = arg_str(cmd, "trigger").unwrap_or_default();
            let seconds = arg_int(cmd, "seconds").unwrap_or(30).max(1) as u32;
            let Some(trigger) = ContingencyTrigger::parse(&trigger_str) else {
                return Some(format!(
                    "Unknown contingency trigger: {trigger_str} (use fall|heal|health|death|fire|blink|expire)"
                ));
            };
            let eid = entity_id.unwrap_or(0);
            let Ok(mut st) = state.inner.lock() else {
                return Some("State lock error".into());
            };
            st.contingencies
                .entry(eid)
                .or_default()
                .arm(ActiveContingency::new(
                    trigger,
                    seconds,
                    format!("contingency_{}", trigger.as_str()),
                ));
            let extra = match trigger {
                ContingencyTrigger::Fall => format!(
                    " threshold={:.1}blocks",
                    rules::CONTINGENCY_FALL_BASE_BLOCKS
                ),
                ContingencyTrigger::Health => format!(
                    " threshold={:.0}%",
                    rules::CONTINGENCY_HEALTH_BASE_FRACTION * 100.0
                ),
                _ => String::new(),
            };
            format!(
                "Armed contingency={} duration={}s entity={eid}{extra}",
                trigger.as_str(),
                seconds
            )
        }
        ["neg", "filter"] => {
            let fid = arg_str(cmd, "filter").unwrap_or_default();
            let amp = arg_int(cmd, "amp").unwrap_or(0);
            let light = arg_int(cmd, "light").unwrap_or(15).clamp(0, 15) as u8;
            let snap = TargetSnapshot {
                is_block: true,
                is_entity: true,
                is_living: true,
                is_player: true,
                light_level: light,
                ..Default::default()
            };
            let Ok(mut st) = state.inner.lock() else {
                return Some("State lock error".into());
            };
            match rules::evaluate_filter(&fid, snap, amp, &mut st.rng) {
                Some(pass) => {
                    let bare = rules::bare_id(&fid);
                    let extra = if bare.contains("random") {
                        format!(" chance={:.2}%", rules::random_filter_chance(amp) * 100.0)
                    } else if bare.contains("light") || bare.contains("dark") {
                        format!(" threshold={:.0}", rules::light_filter_threshold(amp))
                    } else {
                        String::new()
                    };
                    format!("Filter {bare} amp={amp} light={light} => pass={pass}{extra}")
                }
                None => format!("Unknown filter glyph: {fid}"),
            }
        }
        ["neg", "flatten"] => {
            let hardness = arg_int(cmd, "hardness").unwrap_or(0);
            let amp = arg_int(cmd, "amp").unwrap_or(0).max(0);
            let dmg = rules::flatten_damage(hardness as f32, f64::from(amp));
            format!("Flatten hardness={hardness} amp={amp} => damage={dmg:.2}")
        }
        ["neg", "resize"] => {
            let amp = arg_int(cmd, "amp").unwrap_or(0);
            match rules::compute_resize(amp, 0, 0) {
                ResizeOutcome::Clear => "Resize amp=0 => reset scale (clear grow/shrink)".into(),
                ResizeOutcome::Grow { amplifier, duration_ticks, scale_delta } => format!(
                    "Resize amp={amp} => not_enough_glyphs:grow amplifier={amplifier} duration_ticks={duration_ticks} scale_delta={scale_delta:+.2}"
                ),
                ResizeOutcome::Shrink { amplifier, duration_ticks, scale_delta } => format!(
                    "Resize amp={amp} => not_enough_glyphs:shrink amplifier={amplifier} duration_ticks={duration_ticks} scale_delta={scale_delta:+.2}"
                ),
            }
        }
        ["neg", "stuffed"] => {
            let level = arg_int(cmd, "level").unwrap_or(0).clamp(0, 255);
            let eid = entity_id.unwrap_or(0);
            let Ok(mut st) = state.inner.lock() else {
                return Some("State lock error".into());
            };
            if level == 0 {
                st.stuffed.remove(&eid);
                format!("Cleared Stuffed on entity={eid}")
            } else {
                let amp = (level - 1) as u8;
                st.stuffed.insert(eid, amp);
                let mult = rules::stuffed_crush_damage(1.0, amp);
                let chance = rules::stuffed_explosion_chance(amp) * 100.0;
                format!(
                    "Stuffed level={level} (amp={amp}) on entity={eid}: crush_mult={mult:.2}x explosion_chance={chance:.0}%"
                )
            }
        }
        _ => return None,
    };

    Some(msg)
}
