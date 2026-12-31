//! Horizon port of Lumen Lance (`lumenlance`).
//!
//! Full FE-powered beam emitter system:
//! - 4 blocks (`emitter`, `orbital_uplink`, `target_designator`, `creative_power_cell`)
//! - 15 items (5 capacitors, 5 lenses, 3 filters, `targeting_card`, `lumen_tuner`)
//! - `ENERGY` capability (`horizon:energy`) on emitters, uplinks, and creative power cell
//! - Channel, Pulse, and Projectile (Lumen Bolt) firing modes with overcharge & brownout
//! - Filter-aware beam marching, center-line Stop shielding, drop collection, entity damage
//! - Orbital Uplink sky column strikes & Target Designator 256-block laser lock/track
//! - Custom `lumenlance:beam` WGSL `RenderPipeline` + `WorldBeam` / `WorldText` waypoints
//! - Native interactive control screens for Emitter, Orbital Uplink, and Filter editing

pub mod client_render;
mod game;
pub mod rules;
pub mod screens;

use client_render::{
    BEAM_PIPELINE_ID, BeamRenderEntry, BoltRenderEntry, ClientRenderSnapshot, LaserRenderEntry,
    StrikeRenderEntry, WaypointRenderEntry,
};
use game::{
    block_id_at, block_id_from_state, dim_id, dim_key_str, lock, prop_from_level,
    prop_from_server, set_block, tell,
};
use mod_api::*;
use rules::{
    BeamConfig, CapacitorTier, DropMode, FaceRole, Facing, FilterSettings, FilterTier, FiringMode,
    LensTier, PulsePhase, RuleAction,
};
use screens::{ScreenAction, ScreenKind};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

pub const MOD_ID: &str = "lumenlance";
pub const COMMANDS: &[&str] = &[
    "lumenlance status",
    "lumenlance inspect <pos:block_pos>",
    "lumenlance mode <pos:block_pos> <mode:word>",
    "lumenlance fire <pos:block_pos> <on:word>",
    "lumenlance strike <pos:block_pos>",
    "lumenlance target <pos:block_pos> <target:block_pos>",
    "lumenlance equip <pos:block_pos> <cap:word> <lens:word> <filter:word>",
    "lumenlance filter_preset <pos:block_pos> <preset:word>",
];

#[derive(Clone, Debug)]
struct EmitterState {
    facing: Facing,
    cap: CapacitorTier,
    lens: LensTier,
    filter_tier: FilterTier,
    filter: FilterSettings,
    mode: FiringMode,
    radius: i32,
    length: i32,
    analog: bool,
    roles: [FaceRole; 5],
    energy_fe: u64,
    manual_fire: bool,
    prev_trigger: bool,
    prev_mode_sig: bool,
    firing_ticks: u32,
    beam_len: f32,
    firing: bool,
    bolt_cooldown: u32,
    pulse: PulsePhase,
    active_state: bool,
}

impl EmitterState {
    fn new(facing: Facing) -> Self {
        Self {
            facing,
            cap: CapacitorTier::Resonant,
            lens: LensTier::Emerald,
            filter_tier: FilterTier::Advanced,
            filter: FilterSettings::default(),
            mode: FiringMode::Channel,
            radius: 2,
            length: 24,
            analog: false,
            roles: rules::default_face_roles(),
            energy_fe: CapacitorTier::Resonant.buffer_fe(),
            manual_fire: false,
            prev_trigger: false,
            prev_mode_sig: false,
            firing_ticks: 0,
            beam_len: 0.0,
            firing: false,
            bolt_cooldown: 0,
            pulse: PulsePhase::Idle,
            active_state: false,
        }
    }

    fn max_fe(&self) -> u64 {
        self.cap.buffer_fe()
    }

    fn comparator(&self) -> u8 {
        rules::emitter_comparator_output(self.mode, self.firing)
    }
}

#[derive(Clone, Debug)]
struct UplinkState {
    cap: CapacitorTier,
    lens: LensTier,
    filter: FilterSettings,
    radius: i32,
    depth: i32,
    target: Option<[i32; 3]>,
    linked_designator: Option<[i32; 3]>,
    energy_fe: u64,
    charging: bool,
    paid_fe: f64,
    total_cost: f64,
    prev_redstone: bool,
}

impl UplinkState {
    fn new() -> Self {
        Self {
            cap: CapacitorTier::Hyper,
            lens: LensTier::Diamond,
            filter: FilterSettings::default(),
            radius: 4,
            depth: 12,
            target: None,
            linked_designator: None,
            energy_fe: CapacitorTier::Hyper.buffer_fe(),
            charging: false,
            paid_fe: 0.0,
            total_cost: 0.0,
            prev_redstone: false,
        }
    }
}

#[derive(Clone, Debug)]
struct DesignatorState {
    facing: Facing,
    tracking: bool,
    locked_target: Option<[i32; 3]>,
    last_hit: Option<[f64; 3]>,
    prev_redstone: bool,
}

impl DesignatorState {
    fn new(facing: Facing) -> Self {
        Self {
            facing,
            tracking: false,
            locked_target: None,
            last_hit: None,
            prev_redstone: false,
        }
    }
}

#[derive(Clone, Debug)]
struct ActiveBolt {
    dim: String,
    pos: [f64; 3],
    dir: [f64; 3],
    dist_traveled: f64,
    max_dist: f64,
    blast_radius: i32,
    filter: FilterSettings,
    fe_spent: f64,
}

#[derive(Clone, Debug)]
struct ActiveStrike {
    dim: String,
    target: [i32; 3],
    radius: i32,
    depth: i32,
    filter: FilterSettings,
    ticks_elapsed: u32,
    carve_queue: Vec<[i32; 3]>,
    rgb: u32,
}

#[derive(Clone, Debug)]
enum TunerClipboard {
    Emitter {
        mode: FiringMode,
        radius: i32,
        length: i32,
        analog: bool,
        roles: [FaceRole; 5],
        filter: FilterSettings,
    },
    Uplink {
        radius: i32,
        depth: i32,
    },
}

#[derive(Default)]
struct State {
    config: Mutex<BeamConfig>,
    emitters: Mutex<BTreeMap<(String, [i32; 3]), EmitterState>>,
    uplinks: Mutex<BTreeMap<(String, [i32; 3]), UplinkState>>,
    designators: Mutex<BTreeMap<(String, [i32; 3]), DesignatorState>>,
    cells: Mutex<BTreeSet<(String, [i32; 3])>>,
    bolts: Mutex<Vec<ActiveBolt>>,
    strikes: Mutex<Vec<ActiveStrike>>,
    carve_queues: Mutex<Vec<(String, Vec<[i32; 3]>, FilterSettings, DropMode)>>,
    card_targets: Mutex<BTreeMap<u128, ([i32; 3], Option<[i32; 3]>)>>, // player -> (target, linked_designator)
    tuner_clip: Mutex<BTreeMap<u128, TunerClipboard>>,
    filter_draft: Mutex<FilterSettings>,
    pending_open: Mutex<Option<ScreenKind>>,
    pending_close: Mutex<bool>,
    beam_pipeline: Mutex<Option<RenderPipelineRef>>,
    render_snap: Mutex<ClientRenderSnapshot>,
}

/// Simple energy sink handler for Emitter / Orbital Uplink.
struct MachineEnergyHandler {
    s: Arc<State>,
    dim: String,
    pos: [i32; 3],
    is_uplink: bool,
}

impl EnergyHandler for MachineEnergyHandler {
    fn amount(&self, _host: &mut dyn ServerHost) -> u32 {
        if self.is_uplink {
            lock(&self.s.uplinks)
                .get(&(self.dim.clone(), self.pos))
                .map_or(0, |u| u.energy_fe.min(u32::MAX as u64) as u32)
        } else {
            lock(&self.s.emitters)
                .get(&(self.dim.clone(), self.pos))
                .map_or(0, |e| e.energy_fe.min(u32::MAX as u64) as u32)
        }
    }

    fn capacity(&self, _host: &mut dyn ServerHost) -> u32 {
        if self.is_uplink {
            lock(&self.s.uplinks)
                .get(&(self.dim.clone(), self.pos))
                .map_or(0, |u| u.cap.buffer_fe().min(u32::MAX as u64) as u32)
        } else {
            lock(&self.s.emitters)
                .get(&(self.dim.clone(), self.pos))
                .map_or(0, |e| e.max_fe().min(u32::MAX as u64) as u32)
        }
    }

    fn insert(&self, _host: &mut dyn ServerHost, _tx: &Transaction, amount: u32) -> u32 {
        if self.is_uplink {
            let mut map = lock(&self.s.uplinks);
            let Some(u) = map.get_mut(&(self.dim.clone(), self.pos)) else {
                return 0;
            };
            let max_fe = u.cap.buffer_fe();
            let space = max_fe.saturating_sub(u.energy_fe);
            let accept = space.min(amount as u64).min(u.cap.max_fe_per_tick());
            u.energy_fe += accept;
            accept as u32
        } else {
            let mut map = lock(&self.s.emitters);
            let Some(e) = map.get_mut(&(self.dim.clone(), self.pos)) else {
                return 0;
            };
            let space = e.max_fe().saturating_sub(e.energy_fe);
            let accept = space.min(amount as u64).min(e.cap.max_fe_per_tick());
            e.energy_fe += accept;
            accept as u32
        }
    }

    fn extract(&self, _host: &mut dyn ServerHost, _tx: &Transaction, _amount: u32) -> u32 {
        0
    }
}

struct CreativeCellEnergy;

impl EnergyHandler for CreativeCellEnergy {
    fn amount(&self, _host: &mut dyn ServerHost) -> u32 {
        u32::MAX / 2
    }

    fn capacity(&self, _host: &mut dyn ServerHost) -> u32 {
        u32::MAX / 2
    }

    fn insert(&self, _host: &mut dyn ServerHost, _tx: &Transaction, _amount: u32) -> u32 {
        0
    }

    fn extract(&self, _host: &mut dyn ServerHost, _tx: &Transaction, amount: u32) -> u32 {
        amount
    }
}

fn held_item_id(host: &dyn Host, click: &BlockClick<'_>) -> Option<String> {
    click.stack.map(|st| st.item().id(host))
}

struct EmitterPart {
    s: Arc<State>,
}

#[mod_api::horizon_part]
impl BlockPart for EmitterPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let dim = dim_id(click.dimension);
        let pos = click.pos;
        let facing = prop_from_server(host, event.state, "facing")
            .and_then(|v| Facing::parse(&v))
            .unwrap_or(Facing::North);
        let held = held_item_id(host, click);

        let mut e = lock(&self.s.emitters)
            .entry((dim.clone(), pos))
            .or_insert_with(|| EmitterState::new(facing))
            .clone();

        // Install component items directly on right-click.
        if let Some(ref iid) = held {
            let short = iid.strip_prefix("lumenlance:").unwrap_or(iid);
            if let Some(cap) = CapacitorTier::parse(short) {
                e.cap = cap;
                e.energy_fe = e.energy_fe.min(e.max_fe());
                lock(&self.s.emitters).insert((dim, pos), e.clone());
                tell(host, click.player, format!("[LumenLance] Installed {}", cap.label()));
                return Some(InteractionResult::Success);
            }
            if let Some(lens) = LensTier::parse(short) {
                e.lens = lens;
                e.radius = e.radius.min(lens.max_radius());
                e.length = e.length.min(lens.max_length());
                lock(&self.s.emitters).insert((dim, pos), e.clone());
                tell(host, click.player, format!("[LumenLance] Installed {}", lens.label()));
                return Some(InteractionResult::Success);
            }
            if iid == "lumenlance:basic_filter"
                || iid == "lumenlance:advanced_filter"
                || iid == "lumenlance:arcane_filter"
            {
                e.filter_tier = match short {
                    "basic_filter" => FilterTier::Basic,
                    "advanced_filter" => FilterTier::Advanced,
                    _ => FilterTier::Arcane,
                };
                if !e.filter_tier.allows_mode(e.mode) {
                    e.mode = FiringMode::Channel;
                }
                lock(&self.s.emitters).insert((dim, pos), e.clone());
                tell(host, click.player, format!("[LumenLance] Installed {} filter", e.filter_tier.key()));
                return Some(InteractionResult::Success);
            }
            if iid == "lumenlance:lumen_tuner" {
                let sneaking = host
                    .player(click.player)
                    .is_some_and(|p| p.entity().is_shift_key_down(host).unwrap_or(false));
                let clip = lock(&self.s.tuner_clip).get(&click.player).cloned();
                if sneaking || clip.is_none() {
                    lock(&self.s.tuner_clip).insert(
                        click.player,
                        TunerClipboard::Emitter {
                            mode: e.mode,
                            radius: e.radius,
                            length: e.length,
                            analog: e.analog,
                            roles: e.roles,
                            filter: e.filter.clone(),
                        },
                    );
                    tell(host, click.player, "[LumenLance] Copied emitter settings to Lumen Tuner");
                } else if let Some(TunerClipboard::Emitter {
                    mode,
                    radius,
                    length,
                    analog,
                    roles,
                    filter,
                }) = clip
                {
                    if e.filter_tier.allows_mode(mode) {
                        e.mode = mode;
                    }
                    e.radius = radius.min(e.lens.max_radius());
                    e.length = length.min(e.lens.max_length());
                    e.analog = analog;
                    e.roles = roles;
                    e.filter = filter;
                    lock(&self.s.emitters).insert((dim, pos), e.clone());
                    tell(host, click.player, "[LumenLance] Pasted settings onto emitter");
                }
                return Some(InteractionResult::Success);
            }
        }

        // Open native Emitter control screen.
        *lock(&self.s.pending_open) = Some(ScreenKind::Emitter {
            pos,
            cap: e.cap,
            lens: e.lens,
            filter_tier: e.filter_tier,
            mode: e.mode,
            radius: e.radius,
            length: e.length,
            analog: e.analog,
            roles: e.roles,
            energy_fe: e.energy_fe,
            max_fe: e.max_fe(),
            firing: e.firing || e.manual_fire,
        });
        tell(
            host,
            click.player,
            format!(
                "[LumenLance] Emitter ({}) mode={} r={} L={} FE={}/{}",
                e.cap.key(),
                e.mode.label(),
                e.radius,
                e.length,
                e.energy_fe,
                e.max_fe()
            ),
        );
        Some(InteractionResult::Success)
    }
}

struct UplinkPart {
    s: Arc<State>,
}

#[mod_api::horizon_part]
impl BlockPart for UplinkPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let dim = dim_id(click.dimension);
        let pos = click.pos;
        let held = held_item_id(host, click);

        let mut u = lock(&self.s.uplinks)
            .entry((dim.clone(), pos))
            .or_insert_with(UplinkState::new)
            .clone();

        if held.as_deref() == Some("lumenlance:targeting_card")
            && let Some(&(tgt, linked)) = lock(&self.s.card_targets).get(&click.player)
        {
            u.target = Some(tgt);
            u.linked_designator = linked;
            lock(&self.s.uplinks).insert((dim, pos), u);
            tell(
                host,
                click.player,
                format!("[LumenLance] Loaded Targeting Card ({},{},{})", tgt[0], tgt[1], tgt[2]),
            );
            return Some(InteractionResult::Success);
        }

        let cfg = lock(&self.s.config).clone();
        let cost = rules::orbital_cost(u.radius, u.depth, &cfg);
        *lock(&self.s.pending_open) = Some(ScreenKind::Uplink {
            pos,
            radius: u.radius,
            depth: u.depth,
            charge: u.paid_fe,
            cost,
            target: u.target,
        });
        tell(
            host,
            click.player,
            format!(
                "[LumenLance] Orbital Uplink r={} depth={} target={:?} charge={:.0}/{:.0}",
                u.radius, u.depth, u.target, u.paid_fe, cost
            ),
        );
        Some(InteractionResult::Success)
    }
}

struct DesignatorPart {
    s: Arc<State>,
}

#[mod_api::horizon_part]
impl BlockPart for DesignatorPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let dim = dim_id(click.dimension);
        let pos = click.pos;
        let facing = prop_from_server(host, event.state, "facing")
            .and_then(|v| Facing::parse(&v))
            .unwrap_or(Facing::North);
        let held = held_item_id(host, click);

        let mut d = lock(&self.s.designators)
            .entry((dim.clone(), pos))
            .or_insert_with(|| DesignatorState::new(facing))
            .clone();

        let sneaking = host
            .player(click.player)
            .is_some_and(|p| p.entity().is_shift_key_down(host).unwrap_or(false));
        if held.as_deref() == Some("lumenlance:targeting_card") && sneaking {
            let tgt = d.locked_target.unwrap_or(pos);
            lock(&self.s.card_targets).insert(click.player, (tgt, Some(pos)));
            tell(
                host,
                click.player,
                format!("[LumenLance] Linked Targeting Card to Designator @ ({},{},{})", pos[0], pos[1], pos[2]),
            );
            return Some(InteractionResult::Success);
        }

        d.tracking = !d.tracking;
        let tracking = d.tracking;
        lock(&self.s.designators).insert((dim, pos), d);
        if let Some(lvl) = host.level(&dim_id(click.dimension)) {
            let st = format!("lumenlance:target_designator[facing={},tracking={tracking}]", facing.as_str());
            let _ = set_block(host, lvl, pos, &st);
        }
        tell(
            host,
            click.player,
            format!("[LumenLance] Target Designator mode: {}", if tracking { "Track" } else { "Lock" }),
        );
        Some(InteractionResult::Success)
    }
}

struct TargetingCardItemPart {
    s: Arc<State>,
}

#[mod_api::horizon_part]
impl ItemPart for TargetingCardItemPart {
    fn use_on(
        &self,
        host: HostSide<'_>,
        event: &mut UseOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let is_sneaking = host
            .player(event.player)
            .is_some_and(|p| p.entity().is_shift_key_down(host).unwrap_or(false));
        if is_sneaking {
            lock(&self.s.card_targets).insert(event.player, (event.pos, None));
            tell(
                host,
                event.player,
                format!(
                    "[LumenLance] Targeting Card set to ({}, {}, {})",
                    event.pos[0], event.pos[1], event.pos[2]
                ),
            );
            return Some(InteractionResult::Success);
        }
        None
    }
}

struct FilterItemPart {
    s: Arc<State>,
}

#[mod_api::horizon_part]
impl ItemPart for FilterItemPart {
    fn use_item(
        &self,
        _host: HostSide<'_>,
        _event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let draft = lock(&self.s.filter_draft).clone();
        *lock(&self.s.pending_open) = Some(ScreenKind::Filter { settings: draft });
        Some(InteractionResult::Success)
    }
}

fn spawn_strike(s: &State, dim: &str, target: [i32; 3], radius: i32, depth: i32, filter: FilterSettings) {
    let mut queue = Vec::new();
    let disc = rules::disc_offsets(radius);
    for dy in (-depth..=4).rev() {
        for &(du, dv) in &disc {
            queue.push([target[0] + du, target[1] + dy, target[2] + dv]);
        }
    }
    let rgb = filter.look.primary_rgb;
    lock(&s.strikes).push(ActiveStrike {
        dim: dim.to_owned(),
        target,
        radius,
        depth,
        filter,
        ticks_elapsed: 0,
        carve_queue: queue,
        rgb,
    });
}

fn run_command(state: &State, host: &mut dyn ServerHost, inv: &CommandInvocation) -> Option<String> {
    if inv.literals.first().map(String::as_str) != Some("lumenlance") {
        return None;
    }
    let sub = inv.literals.get(1).map(String::as_str).unwrap_or("status");
    let dim = dim_key_str(host, inv.dimension);
    let get_pos = |idx: usize| {
        inv.arguments
            .iter()
            .filter_map(|a| match &a.value {
                CommandArgumentValue::BlockPos(p) => Some([p[0], p[1], p[2]]),
                _ => None,
            })
            .nth(idx)
    };
    let get_word = |idx: usize| {
        inv.arguments
            .iter()
            .filter_map(|a| match &a.value {
                CommandArgumentValue::String(s) => Some(s.as_str()),
                _ => None,
            })
            .nth(idx)
    };

    let msg = match sub {
        "status" => format!(
            "[LumenLance] blocks=4 items=15 emitters={} uplinks={} designators={} bolts={} strikes={}",
            lock(&state.emitters).len(),
            lock(&state.uplinks).len(),
            lock(&state.designators).len(),
            lock(&state.bolts).len(),
            lock(&state.strikes).len(),
        ),
        "inspect" => {
            if let Some(pos) = get_pos(0) {
                if let Some(e) = lock(&state.emitters).get(&(dim.clone(), pos)) {
                    format!(
                        "[LumenLance] Emitter @ ({},{},{}) cap={} lens={} mode={} r={} L={} FE={}/{} firing={}",
                        pos[0], pos[1], pos[2], e.cap.key(), e.lens.key(), e.mode.as_str(),
                        e.radius, e.length, e.energy_fe, e.max_fe(), e.firing
                    )
                } else if let Some(u) = lock(&state.uplinks).get(&(dim.clone(), pos)) {
                    format!(
                        "[LumenLance] Uplink @ ({},{},{}) r={} depth={} target={:?} charge={:.0}/{:.0}",
                        pos[0], pos[1], pos[2], u.radius, u.depth, u.target, u.paid_fe, u.total_cost
                    )
                } else if let Some(d) = lock(&state.designators).get(&(dim, pos)) {
                    format!(
                        "[LumenLance] Designator @ ({},{},{}) tracking={} locked={:?}",
                        pos[0], pos[1], pos[2], d.tracking, d.locked_target
                    )
                } else {
                    format!("[LumenLance] No Lumen Lance block at ({},{},{})", pos[0], pos[1], pos[2])
                }
            } else {
                "[LumenLance] Usage: /lumenlance inspect <x> <y> <z>".to_owned()
            }
        }
        "mode" => {
            if let (Some(pos), Some(m_str)) = (get_pos(0), get_word(0))
                && let Some(mode) = FiringMode::parse(m_str)
            {
                let mut map = lock(&state.emitters);
                if let Some(e) = map.get_mut(&(dim, pos)) {
                    e.mode = mode;
                    format!("[LumenLance] Emitter mode set to {}", mode.label())
                } else {
                    "[LumenLance] No emitter at that position".to_owned()
                }
            } else {
                "[LumenLance] Usage: /lumenlance mode <pos> <channel|pulse|projectile>".to_owned()
            }
        }
        "fire" => {
            if let (Some(pos), Some(on_str)) = (get_pos(0), get_word(0)) {
                let on = matches!(on_str.to_ascii_lowercase().as_str(), "on" | "true" | "1" | "start");
                let mut map = lock(&state.emitters);
                if let Some(e) = map.get_mut(&(dim, pos)) {
                    e.manual_fire = on;
                    format!("[LumenLance] Emitter fire={on}")
                } else {
                    "[LumenLance] No emitter at that position".to_owned()
                }
            } else {
                "[LumenLance] Usage: /lumenlance fire <pos> <on|off>".to_owned()
            }
        }
        "target" => {
            if let (Some(pos), Some(tgt)) = (get_pos(0), get_pos(1)) {
                let mut map = lock(&state.uplinks);
                let u = map.entry((dim, pos)).or_insert_with(UplinkState::new);
                u.target = Some(tgt);
                format!("[LumenLance] Uplink target set to ({},{},{})", tgt[0], tgt[1], tgt[2])
            } else {
                "[LumenLance] Usage: /lumenlance target <uplink_pos> <target_pos>".to_owned()
            }
        }
        "strike" => {
            if let Some(pos) = get_pos(0) {
                let u = lock(&state.uplinks).get(&(dim.clone(), pos)).cloned();
                if let Some(u) = u
                    && let Some(tgt) = u.target
                {
                    spawn_strike(state, &dim, tgt, u.radius, u.depth, u.filter);
                    format!("[LumenLance] Orbital strike launched onto ({},{},{})", tgt[0], tgt[1], tgt[2])
                } else {
                    "[LumenLance] Uplink missing or has no target".to_owned()
                }
            } else {
                "[LumenLance] Usage: /lumenlance strike <uplink_pos>".to_owned()
            }
        }
        "equip" => {
            if let (Some(pos), Some(c), Some(l), Some(f)) =
                (get_pos(0), get_word(0), get_word(1), get_word(2))
            {
                let mut map = lock(&state.emitters);
                if let Some(e) = map.get_mut(&(dim, pos)) {
                    if let Some(cap) = CapacitorTier::parse(c) {
                        e.cap = cap;
                        e.energy_fe = e.max_fe();
                    }
                    if let Some(lens) = LensTier::parse(l) {
                        e.lens = lens;
                        e.radius = e.radius.min(lens.max_radius());
                        e.length = e.length.min(lens.max_length());
                    }
                    e.filter_tier = match f.to_ascii_lowercase().as_str() {
                        "basic" => FilterTier::Basic,
                        "advanced" => FilterTier::Advanced,
                        "arcane" => FilterTier::Arcane,
                        _ => e.filter_tier,
                    };
                    format!("[LumenLance] Equipped cap={} lens={} filter={}", e.cap.key(), e.lens.key(), e.filter_tier.key())
                } else {
                    "[LumenLance] No emitter at that position".to_owned()
                }
            } else {
                "[LumenLance] Usage: /lumenlance equip <pos> <cap> <lens> <filter>".to_owned()
            }
        }
        "filter_preset" => {
            if let (Some(pos), Some(preset)) = (get_pos(0), get_word(0))
                && let Some(fs) = FilterSettings::preset(preset)
            {
                let mut map = lock(&state.emitters);
                if let Some(e) = map.get_mut(&(dim, pos)) {
                    e.filter = fs;
                    format!("[LumenLance] Applied filter preset '{preset}'")
                } else {
                    "[LumenLance] No emitter at that position".to_owned()
                }
            } else {
                "[LumenLance] Presets: miner | weapon | siege".to_owned()
            }
        }
        _ => "[LumenLance] Subcommands: status | inspect | mode | fire | target | strike | equip | filter_preset".to_owned(),
    };
    Some(msg)
}

#[derive(Default)]
pub struct LumenLance {
    s: Arc<State>,
}

#[mod_api::horizon_mod]
impl Hooks for LumenLance {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        let emitter_key = r.block_key("lumenlance:emitter");
        let uplink_key = r.block_key("lumenlance:orbital_uplink");
        let designator_key = r.block_key("lumenlance:target_designator");
        let cell_key = r.block_key("lumenlance:creative_power_cell");

        r.block_part(emitter_key, EmitterPart { s: self.s.clone() });
        r.block_part(uplink_key, UplinkPart { s: self.s.clone() });
        r.block_part(designator_key, DesignatorPart { s: self.s.clone() });

        let s_e = self.s.clone();
        r.block_capability(&ENERGY, &emitter_key, move |host, at, _st, _ent| {
            Some(Box::new(MachineEnergyHandler {
                s: s_e.clone(),
                dim: dim_key_str(host, at.level.dimension()),
                pos: at.pos,
                is_uplink: false,
            }))
        });

        let s_u = self.s.clone();
        r.block_capability(&ENERGY, &uplink_key, move |host, at, _st, _ent| {
            Some(Box::new(MachineEnergyHandler {
                s: s_u.clone(),
                dim: dim_key_str(host, at.level.dimension()),
                pos: at.pos,
                is_uplink: true,
            }))
        });

        r.block_capability(&ENERGY, &cell_key, |_host, _at, _st, _ent| {
            Some(Box::new(CreativeCellEnergy))
        });

        let card_key = r.item_key("lumenlance:targeting_card");
        r.item_part(card_key, TargetingCardItemPart { s: self.s.clone() });

        for f in ["basic_filter", "advanced_filter", "arcane_filter"] {
            let fk = r.item_key(&format!("lumenlance:{f}"));
            r.item_part(fk, FilterItemPart { s: self.s.clone() });
        }
    }

    fn register_render_pipelines(
        &self,
        _cx: &RegistrationContext,
        event: &mut RegisterRenderPipelinesEvent<'_>,
    ) {
        let id = mod_api::Identifier::parse(BEAM_PIPELINE_ID).expect("valid beam pipeline id");
        event.pipelines.push(RenderPipeline::new(
            id.clone(),
            id,
            PipelineBlend::Translucent,
            WorldDepth::Tested,
        ));
    }

    fn client_setup(&self, host: &mut dyn ClientHost, _event: &mut ClientSetupEvent) {
        let id = mod_api::Identifier::parse(BEAM_PIPELINE_ID).expect("valid beam pipeline id");
        *lock(&self.s.beam_pipeline) = host.render_assets().render_pipeline(&id).ok();
    }

    fn client_resources_reloaded(
        &self,
        host: &mut dyn ClientHost,
        _event: &mut ClientResourcesReloadedEvent,
    ) {
        let id = mod_api::Identifier::parse(BEAM_PIPELINE_ID).expect("valid beam pipeline id");
        *lock(&self.s.beam_pipeline) = host.render_assets().render_pipeline(&id).ok();
    }

    fn submit_custom_geometry(
        &self,
        _host: &dyn ClientHost,
        event: &mut SubmitCustomGeometryEvent<'_>,
    ) {
        let snap = lock(&self.s.render_snap).clone();
        let pipe = *lock(&self.s.beam_pipeline);
        client_render::submit_world_geometry(
            event.draw,
            pipe,
            &snap,
            event.view.camera,
            event.view.game_time,
            event.view.partial_tick,
        );
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        if *lock(&self.s.pending_close) {
            *lock(&self.s.pending_close) = false;
            screens::on_closing();
            host.mod_screen_close(MOD_ID);
        }
        if let Some(kind) = lock(&self.s.pending_open).take() {
            screens::open(host, MOD_ID, kind);
        }
        for action in screens::drain_actions() {
            apply_screen_action(&self.s, action);
            if *lock(&self.s.pending_close) {
                *lock(&self.s.pending_close) = false;
                screens::on_closing();
                host.mod_screen_close(MOD_ID);
            }
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if event.screen.id == "mod" && host.mod_screen() == Some(MOD_ID) && screens::is_open() {
            screens::render(event.draw, event.screen);
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if event.screen.id == "mod"
            && host.mod_screen() == Some(MOD_ID)
            && screens::mouse_pressed(event.screen, event.button)
        {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn screen_closing(&self, _host: &dyn ClientHost, event: &mut ScreenClosingEvent<'_>) {
        if event.screen.id == "mod" {
            screens::on_closing();
        }
    }

    fn world_lifecycle(&self, _host: &mut dyn ServerHost, _event: &mut WorldLifecycleEvent<'_>) {
        lock(&self.s.emitters).clear();
        lock(&self.s.uplinks).clear();
        lock(&self.s.designators).clear();
        lock(&self.s.cells).clear();
        lock(&self.s.bolts).clear();
        lock(&self.s.strikes).clear();
        lock(&self.s.carve_queues).clear();
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        for &usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        match run_command(&self.s, host, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }

    fn block_changed(&self, level: &dyn LevelHost, event: &mut BlockChangedEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let dim = dim_id(event.dimension);
        let old_id = block_id_from_state(level, event.old);
        let new_id = block_id_from_state(level, event.new);

        if old_id != new_id {
            match old_id.as_str() {
                "lumenlance:emitter" => {
                    lock(&self.s.emitters).remove(&(dim.clone(), pos));
                }
                "lumenlance:orbital_uplink" => {
                    lock(&self.s.uplinks).remove(&(dim.clone(), pos));
                }
                "lumenlance:target_designator" => {
                    lock(&self.s.designators).remove(&(dim.clone(), pos));
                }
                "lumenlance:creative_power_cell" => {
                    lock(&self.s.cells).remove(&(dim.clone(), pos));
                }
                _ => {}
            }
        }

        match new_id.as_str() {
            "lumenlance:emitter" => {
                let facing = prop_from_level(level, event.new, "facing")
                    .and_then(|v| Facing::parse(&v))
                    .unwrap_or(Facing::North);
                lock(&self.s.emitters)
                    .entry((dim, pos))
                    .or_insert_with(|| EmitterState::new(facing));
            }
            "lumenlance:orbital_uplink" => {
                lock(&self.s.uplinks)
                    .entry((dim, pos))
                    .or_insert_with(UplinkState::new);
            }
            "lumenlance:target_designator" => {
                let facing = prop_from_level(level, event.new, "facing")
                    .and_then(|v| Facing::parse(&v))
                    .unwrap_or(Facing::North);
                lock(&self.s.designators)
                    .entry((dim, pos))
                    .or_insert_with(|| DesignatorState::new(facing));
            }
            "lumenlance:creative_power_cell" => {
                lock(&self.s.cells).insert((dim, pos));
            }
            _ => {}
        }
    }

    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        let HostSide::Server(host) = host else {
            return;
        };
        if !event.level.in_place(host) {
            return;
        }
        let dim = dim_key_str(host, event.level.dimension());
        let cfg = lock(&self.s.config).clone();

        // 1. Creative Power Cells push unlimited FE into adjacent ENERGY receivers.
        let cells: Vec<[i32; 3]> = lock(&self.s.cells)
            .iter()
            .filter(|(d, _)| d == &dim)
            .map(|(_, p)| *p)
            .collect();
        for cpos in cells {
            for f in Facing::ALL {
                let n = f.normal();
                let adj = [cpos[0] + n[0], cpos[1] + n[1], cpos[2] + n[2]];
                if let Some(receiver) = event.level.capability(host, &ENERGY, adj, None) {
                    let seal = host.transaction_open();
                    let _ = receiver.insert(host, seal.transaction(), 20_000_000);
                    host.transaction_close(&seal, true);
                }
            }
        }

        // 2. Tick Emitters (Channel, Pulse, Projectile).
        let mut snap = ClientRenderSnapshot::default();
        let emitter_keys: Vec<[i32; 3]> = lock(&self.s.emitters)
            .keys()
            .filter(|(d, _)| d == &dim)
            .map(|(_, p)| *p)
            .collect();
        for epos in emitter_keys {
            let signal = event
                .level
                .best_neighbor_signal(host, epos)
                .unwrap_or(0)
                .clamp(0, 15) as u8;
            let mut em = match lock(&self.s.emitters).get(&(dim.clone(), epos)).cloned() {
                Some(e) => e,
                None => continue,
            };
            let triggered = em.manual_fire || signal > 0;
            let rising = triggered && !em.prev_trigger;
            em.prev_trigger = triggered;

            let req_r = if em.analog && signal > 0 {
                rules::analog_radius(em.radius, signal)
            } else {
                em.radius
            }
            .min(em.lens.max_radius())
            .max(1);
            let req_l = em.length.min(em.lens.max_length()).max(1);

            let mut active_now = false;
            let mut active_len = 0.0_f32;
            match em.mode {
                FiringMode::Channel => {
                    if triggered {
                        let eff_r = rules::brownout_radius(req_r, req_l, em.energy_fe as f64, &cfg);
                        if eff_r > 0 {
                            let cost = rules::beam_cost(eff_r, req_l, &cfg);
                            let oc = rules::overcharge_multiplier(cost, em.energy_fe as f64, em.cap.overcharge_cap());
                            em.energy_fe = em.energy_fe.saturating_sub((cost * oc) as u64);
                            em.firing_ticks = em.firing_ticks.saturating_add(1);
                            let ramp = rules::channel_ramp(em.firing_ticks, &cfg);
                            let dmg = rules::hit_damage(cost * oc, ramp, &cfg);
                            let budget = ((cfg.blocks_per_tick as f64) * oc).round() as usize;
                            active_len = fire_beam(host, event.level, epos, em.facing, eff_r, req_l, &em.filter, dmg, budget);
                            active_now = true;
                        } else {
                            em.firing_ticks = 0;
                        }
                    } else {
                        em.firing_ticks = 0;
                    }
                }
                FiringMode::Pulse => {
                    if em.pulse.step(rising, req_r, em.lens.max_radius(), &cfg) {
                        let cost = rules::beam_cost(req_r, req_l, &cfg);
                        if em.energy_fe as f64 >= cost {
                            em.energy_fe = em.energy_fe.saturating_sub(cost as u64);
                            let dmg = rules::hit_damage(cost, 1.8, &cfg);
                            active_len = fire_beam(host, event.level, epos, em.facing, req_r, req_l, &em.filter, dmg, cfg.blocks_per_tick * 2);
                            active_now = true;
                        }
                    }
                }
                FiringMode::Projectile => {
                    if em.bolt_cooldown > 0 {
                        em.bolt_cooldown -= 1;
                    } else if triggered {
                        let br = req_r.min(em.lens.blast_radius()).max(1);
                        let cost = rules::bolt_cost(br, &cfg);
                        if em.energy_fe as f64 >= cost {
                            em.energy_fe = em.energy_fe.saturating_sub(cost as u64);
                            em.bolt_cooldown = cfg.bolt_interval_ticks;
                            let n = em.facing.normal();
                            lock(&self.s.bolts).push(ActiveBolt {
                                dim: dim.clone(),
                                pos: [
                                    epos[0] as f64 + 0.5 + n[0] as f64 * 0.75,
                                    epos[1] as f64 + 0.5 + n[1] as f64 * 0.75,
                                    epos[2] as f64 + 0.5 + n[2] as f64 * 0.75,
                                ],
                                dir: [n[0] as f64, n[1] as f64, n[2] as f64],
                                dist_traveled: 0.0,
                                max_dist: req_l as f64,
                                blast_radius: br,
                                filter: em.filter.clone(),
                                fe_spent: cost,
                            });
                            let _ = event.level.play_sound(
                                host,
                                "lumenlance:bolt_fire",
                                [epos[0] as f64 + 0.5, epos[1] as f64 + 0.5, epos[2] as f64 + 0.5],
                                SoundSource::Blocks,
                                0.9,
                                1.0,
                            );
                        }
                    }
                }
            }

            em.firing = active_now;
            em.beam_len = active_len;
            if active_now != em.active_state {
                em.active_state = active_now;
                let st = format!(
                    "lumenlance:emitter[facing={},active={active_now}]",
                    em.facing.as_str()
                );
                let _ = set_block(host, event.level, epos, &st);
            }
            if active_now {
                let n = em.facing.normal();
                let origin = [
                    epos[0] as f64 + 0.5 + n[0] as f64 * 0.5,
                    epos[1] as f64 + 0.5 + n[1] as f64 * 0.5,
                    epos[2] as f64 + 0.5 + n[2] as f64 * 0.5,
                ];
                let end = [
                    origin[0] + n[0] as f64 * active_len as f64,
                    origin[1] + n[1] as f64 * active_len as f64,
                    origin[2] + n[2] as f64 * active_len as f64,
                ];
                snap.beams.push(BeamRenderEntry {
                    origin,
                    end,
                    radius: req_r as f32,
                    primary_rgb: em.filter.look.primary_rgb,
                    secondary_rgb: em.filter.look.secondary_rgb,
                    shape: em.filter.look.shape,
                });
            }
            lock(&self.s.emitters).insert((dim.clone(), epos), em);
        }

        // 3. Advance Lumen Bolts (3 blocks/tick).
        let mut bolts = lock(&self.s.bolts);
        let mut i = 0;
        while i < bolts.len() {
            if bolts[i].dim != dim {
                i += 1;
                continue;
            }
            let mut impact = false;
            for _ in 0..3 {
                bolts[i].pos[0] += bolts[i].dir[0];
                bolts[i].pos[1] += bolts[i].dir[1];
                bolts[i].pos[2] += bolts[i].dir[2];
                bolts[i].dist_traveled += 1.0;
                let bp = [
                    bolts[i].pos[0].floor() as i32,
                    bolts[i].pos[1].floor() as i32,
                    bolts[i].pos[2].floor() as i32,
                ];
                let bid = block_id_at(host, event.level, bp).unwrap_or_default();
                if !bid.is_empty() && bid != "minecraft:air" {
                    let act = bolts[i].filter.eval_block(&bid, &BTreeSet::new());
                    if act != RuleAction::Pass {
                        impact = true;
                        break;
                    }
                }
                if bolts[i].dist_traveled >= bolts[i].max_dist {
                    break;
                }
            }
            if impact {
                let b = bolts.swap_remove(i);
                let center = [
                    b.pos[0].floor() as i32,
                    b.pos[1].floor() as i32,
                    b.pos[2].floor() as i32,
                ];
                let queue: Vec<[i32; 3]> = rules::sphere_offsets(b.blast_radius)
                    .into_iter()
                    .map(|off| [center[0] + off[0], center[1] + off[1], center[2] + off[2]])
                    .collect();
                lock(&self.s.carve_queues).push((dim.clone(), queue, b.filter.clone(), b.filter.drop_mode));
                let dmg = rules::hit_damage(b.fe_spent, 1.2, &cfg);
                damage_entities_in_box(
                    host,
                    event.level,
                    [b.pos[0] - b.blast_radius as f64, b.pos[1] - b.blast_radius as f64, b.pos[2] - b.blast_radius as f64],
                    [b.pos[0] + b.blast_radius as f64, b.pos[1] + b.blast_radius as f64, b.pos[2] + b.blast_radius as f64],
                    dmg,
                );
                let _ = event.level.play_sound(host, "lumenlance:bolt_impact", b.pos, SoundSource::Blocks, 1.0, 1.0);
            } else if bolts[i].dist_traveled >= bolts[i].max_dist {
                bolts.swap_remove(i);
            } else {
                snap.bolts.push(BoltRenderEntry {
                    pos: bolts[i].pos,
                    radius: bolts[i].blast_radius as f32,
                    rgb: bolts[i].filter.look.primary_rgb,
                });
                i += 1;
            }
        }
        drop(bolts);

        // 4. Process progressive bolt blast carve queues.
        let mut cqueues = lock(&self.s.carve_queues);
        let mut qi = 0;
        while qi < cqueues.len() {
            if cqueues[qi].0 != dim {
                qi += 1;
                continue;
            }
            let take = cqueues[qi].1.len().min(cfg.blocks_per_tick);
            let batch: Vec<[i32; 3]> = cqueues[qi].1.drain(..take).collect();
            let filter = cqueues[qi].2.clone();
            let drop_mode = cqueues[qi].3;
            for bp in batch {
                if let Some(bid) = block_id_at(host, event.level, bp)
                    && bid != "minecraft:air"
                    && !rules::is_beam_immune(&bid)
                    && filter.eval_block(&bid, &BTreeSet::new()) == RuleAction::Destroy
                {
                    let drop_world = drop_mode == DropMode::Ground;
                    let _ = event.level.destroy_block(host, bp, drop_world, None, false);
                }
            }
            if cqueues[qi].1.is_empty() {
                cqueues.swap_remove(qi);
            } else {
                qi += 1;
            }
        }
        drop(cqueues);

        // 5. Tick Orbital Uplinks & active Orbital Strikes.
        let uplink_keys: Vec<[i32; 3]> = lock(&self.s.uplinks)
            .keys()
            .filter(|(d, _)| d == &dim)
            .map(|(_, p)| *p)
            .collect();
        for upos in uplink_keys {
            let sig = event.level.best_neighbor_signal(host, upos).unwrap_or(0) > 0;
            let mut u = match lock(&self.s.uplinks).get(&(dim.clone(), upos)).cloned() {
                Some(v) => v,
                None => continue,
            };
            let rising = sig && !u.prev_redstone;
            u.prev_redstone = sig;
            if let Some(des_pos) = u.linked_designator
                && let Some(d) = lock(&self.s.designators).get(&(dim.clone(), des_pos))
                && d.locked_target.is_some()
            {
                u.target = d.locked_target;
            }
            if rising && !u.charging && u.target.is_some() {
                u.charging = true;
                u.paid_fe = 0.0;
                u.total_cost = rules::orbital_cost(u.radius, u.depth, &cfg);
            }
            if u.charging {
                let per_tick = u.total_cost / cfg.orbital_charge_ticks.max(1) as f64;
                let draw = per_tick.min(u.energy_fe as f64).min(u.total_cost - u.paid_fe);
                u.energy_fe = u.energy_fe.saturating_sub(draw as u64);
                u.paid_fe += draw;
                if u.paid_fe + 0.5 >= u.total_cost {
                    u.charging = false;
                    if let Some(tgt) = u.target {
                        spawn_strike(&self.s, &dim, tgt, u.radius, u.depth, u.filter.clone());
                    }
                    u.paid_fe = 0.0;
                }
            }
            lock(&self.s.uplinks).insert((dim.clone(), upos), u);
        }

        let mut strikes = lock(&self.s.strikes);
        let mut si = 0;
        while si < strikes.len() {
            if strikes[si].dim != dim {
                si += 1;
                continue;
            }
            strikes[si].ticks_elapsed += 1;
            if strikes[si].ticks_elapsed >= 10 {
                let take = strikes[si].carve_queue.len().min(cfg.blocks_per_tick * 2);
                let batch: Vec<[i32; 3]> = strikes[si].carve_queue.drain(..take).collect();
                for bp in batch {
                    if let Some(bid) = block_id_at(host, event.level, bp)
                        && bid != "minecraft:air"
                        && !rules::is_beam_immune(&bid)
                        && strikes[si].filter.eval_block(&bid, &BTreeSet::new()) == RuleAction::Destroy
                    {
                        let _ = event.level.destroy_block(host, bp, false, None, false);
                    }
                }
            }
            snap.strikes.push(StrikeRenderEntry {
                target: [
                    strikes[si].target[0] as f64 + 0.5,
                    strikes[si].target[1] as f64,
                    strikes[si].target[2] as f64 + 0.5,
                ],
                radius: strikes[si].radius as f32,
                height: 160,
                rgb: strikes[si].rgb,
            });
            if strikes[si].ticks_elapsed > 10 && strikes[si].carve_queue.is_empty() {
                strikes.swap_remove(si);
            } else {
                si += 1;
            }
        }
        drop(strikes);

        // 6. Tick Target Designators (256-block raycast) + Waypoints.
        let des_keys: Vec<[i32; 3]> = lock(&self.s.designators)
            .keys()
            .filter(|(d, _)| d == &dim)
            .map(|(_, p)| *p)
            .collect();
        for dpos in des_keys {
            let sig = event.level.best_neighbor_signal(host, dpos).unwrap_or(0) > 0;
            let mut d = match lock(&self.s.designators).get(&(dim.clone(), dpos)).cloned() {
                Some(v) => v,
                None => continue,
            };
            let rising = sig && !d.prev_redstone;
            d.prev_redstone = sig;
            let n = d.facing.normal();
            let mut hit_pos = [
                dpos[0] + n[0] * cfg.designator_range,
                dpos[1] + n[1] * cfg.designator_range,
                dpos[2] + n[2] * cfg.designator_range,
            ];
            for step in 1..=cfg.designator_range {
                let p = [dpos[0] + n[0] * step, dpos[1] + n[1] * step, dpos[2] + n[2] * step];
                if let Some(bid) = block_id_at(host, event.level, p)
                    && bid != "minecraft:air"
                {
                    hit_pos = p;
                    break;
                }
            }
            d.last_hit = Some([hit_pos[0] as f64 + 0.5, hit_pos[1] as f64 + 0.5, hit_pos[2] as f64 + 0.5]);
            if (d.tracking && sig) || (!d.tracking && rising) {
                d.locked_target = Some(hit_pos);
            }
            snap.lasers.push(LaserRenderEntry {
                origin: [dpos[0] as f64 + 0.5, dpos[1] as f64 + 0.5, dpos[2] as f64 + 0.5],
                hit: [hit_pos[0] as f64 + 0.5, hit_pos[1] as f64 + 0.5, hit_pos[2] as f64 + 0.5],
                rgb: 0xFF3850,
            });
            if let Some(lt) = d.locked_target {
                snap.waypoints.push(WaypointRenderEntry {
                    target: [lt[0] as f64 + 0.5, lt[1] as f64, lt[2] as f64 + 0.5],
                    label: "Target".to_owned(),
                    rgb: 0xFF4444,
                });
            }
            lock(&self.s.designators).insert((dim.clone(), dpos), d);
        }

        *lock(&self.s.render_snap) = snap;
    }
}

fn fire_beam(
    host: &mut dyn ServerHost,
    level: LevelRef,
    origin: [i32; 3],
    facing: Facing,
    radius: i32,
    length: i32,
    filter: &FilterSettings,
    damage: f32,
    mut budget: usize,
) -> f32 {
    let n = facing.normal();
    let (u, v) = facing.basis();
    let disc = rules::disc_offsets(radius);
    let mut actual_len = 0.0_f32;
    let empty_tags = BTreeSet::new();

    for dist in 1..=length {
        let center = [
            origin[0] + n[0] * dist,
            origin[1] + n[1] * dist,
            origin[2] + n[2] * dist,
        ];
        // Center-line check terminates the beam on Stop or immune blocks.
        if let Some(cbid) = block_id_at(host, level, center)
            && cbid != "minecraft:air"
        {
            if rules::is_beam_immune(&cbid) || filter.eval_block(&cbid, &empty_tags) == RuleAction::Stop {
                actual_len = (dist - 1) as f32;
                break;
            }
        }
        actual_len = dist as f32;
        if budget == 0 {
            continue;
        }
        for &(du, dv) in &disc {
            if budget == 0 {
                break;
            }
            let bp = [
                center[0] + u[0] * du + v[0] * dv,
                center[1] + u[1] * du + v[1] * dv,
                center[2] + u[2] * du + v[2] * dv,
            ];
            let Some(bid) = block_id_at(host, level, bp) else {
                continue;
            };
            if bid == "minecraft:air" || rules::is_beam_immune(&bid) {
                continue;
            }
            if filter.eval_block(&bid, &empty_tags) == RuleAction::Destroy {
                let drop_world = filter.drop_mode == DropMode::Ground;
                let collect = filter.drop_mode == DropMode::Collect;
                if let Ok(Some(drops)) = level.destroy_block(host, bp, drop_world, None, collect)
                    && collect
                {
                    for stack in drops {
                        let _ = level.spawn_item(
                            host,
                            origin[0] as f64 + 0.5,
                            origin[1] as f64 + 1.1,
                            origin[2] as f64 + 0.5,
                            stack,
                            10,
                        );
                    }
                }
                budget -= 1;
            }
        }
    }

    if filter.damage_entities && actual_len > 0.0 {
        let end = [
            origin[0] as f64 + 0.5 + n[0] as f64 * actual_len as f64,
            origin[1] as f64 + 0.5 + n[1] as f64 * actual_len as f64,
            origin[2] as f64 + 0.5 + n[2] as f64 * actual_len as f64,
        ];
        let min = [
            (origin[0] as f64 + 0.5).min(end[0]) - radius as f64,
            (origin[1] as f64 + 0.5).min(end[1]) - radius as f64,
            (origin[2] as f64 + 0.5).min(end[2]) - radius as f64,
        ];
        let max = [
            (origin[0] as f64 + 0.5).max(end[0]) + radius as f64,
            (origin[1] as f64 + 0.5).max(end[1]) + radius as f64,
            (origin[2] as f64 + 0.5).max(end[2]) + radius as f64,
        ];
        damage_entities_in_box(host, level, min, max, damage);
    }

    actual_len
}

fn damage_entities_in_box(
    host: &mut dyn ServerHost,
    level: LevelRef,
    min: [f64; 3],
    max: [f64; 3],
    damage: f32,
) {
    if damage <= 0.0 {
        return;
    }
    if let Some(entities) = level.entities_in(host, min, max) {
        for ent in entities {
            let _ = ent.hurt(host, "lumenlance:beam", damage, None, None);
        }
    }
}

fn apply_screen_action(s: &State, action: ScreenAction) {
    match action {
        ScreenAction::Close => *lock(&s.pending_close) = true,
        ScreenAction::EmitterCycleCap(pos) => {
            if let Some((_, e)) = lock(&s.emitters).iter_mut().find(|((_, p), _)| *p == pos) {
                e.cap = e.cap.next();
                e.energy_fe = e.energy_fe.min(e.max_fe());
                refresh_emitter_screen(pos, e);
            }
        }
        ScreenAction::EmitterCycleLens(pos) => {
            if let Some((_, e)) = lock(&s.emitters).iter_mut().find(|((_, p), _)| *p == pos) {
                e.lens = e.lens.next();
                e.radius = e.radius.min(e.lens.max_radius());
                e.length = e.length.min(e.lens.max_length());
                refresh_emitter_screen(pos, e);
            }
        }
        ScreenAction::EmitterCycleFilter(pos) => {
            if let Some((_, e)) = lock(&s.emitters).iter_mut().find(|((_, p), _)| *p == pos) {
                e.filter_tier = e.filter_tier.next();
                if !e.filter_tier.allows_mode(e.mode) {
                    e.mode = FiringMode::Channel;
                }
                refresh_emitter_screen(pos, e);
            }
        }
        ScreenAction::EmitterCycleMode(pos) => {
            if let Some((_, e)) = lock(&s.emitters).iter_mut().find(|((_, p), _)| *p == pos) {
                e.mode = e.mode.next_allowed(e.filter_tier);
                refresh_emitter_screen(pos, e);
            }
        }
        ScreenAction::EmitterRadius(pos, delta) => {
            if let Some((_, e)) = lock(&s.emitters).iter_mut().find(|((_, p), _)| *p == pos) {
                e.radius = (e.radius + delta).clamp(1, e.lens.max_radius());
                refresh_emitter_screen(pos, e);
            }
        }
        ScreenAction::EmitterLength(pos, delta) => {
            if let Some((_, e)) = lock(&s.emitters).iter_mut().find(|((_, p), _)| *p == pos) {
                e.length = (e.length + delta).clamp(1, e.lens.max_length());
                refresh_emitter_screen(pos, e);
            }
        }
        ScreenAction::EmitterToggleAnalog(pos) => {
            if let Some((_, e)) = lock(&s.emitters).iter_mut().find(|((_, p), _)| *p == pos) {
                e.analog = !e.analog;
                refresh_emitter_screen(pos, e);
            }
        }
        ScreenAction::EmitterCycleRole(pos, idx) => {
            if let Some((_, e)) = lock(&s.emitters).iter_mut().find(|((_, p), _)| *p == pos)
                && idx < 5
            {
                e.roles[idx] = e.roles[idx].next();
                refresh_emitter_screen(pos, e);
            }
        }
        ScreenAction::EmitterToggleFire(pos) => {
            if let Some((_, e)) = lock(&s.emitters).iter_mut().find(|((_, p), _)| *p == pos) {
                e.manual_fire = !e.manual_fire;
                refresh_emitter_screen(pos, e);
            }
        }
        ScreenAction::UplinkRadius(pos, delta) => {
            let cfg = lock(&s.config).clone();
            if let Some((_, u)) = lock(&s.uplinks).iter_mut().find(|((_, p), _)| *p == pos) {
                u.radius = (u.radius + delta).clamp(1, u.lens.max_radius());
                screens::update_active(ScreenKind::Uplink {
                    pos,
                    radius: u.radius,
                    depth: u.depth,
                    charge: u.paid_fe,
                    cost: rules::orbital_cost(u.radius, u.depth, &cfg),
                    target: u.target,
                });
            }
        }
        ScreenAction::UplinkDepth(pos, delta) => {
            let cfg = lock(&s.config).clone();
            if let Some((_, u)) = lock(&s.uplinks).iter_mut().find(|((_, p), _)| *p == pos) {
                u.depth = (u.depth + delta).clamp(1, 64);
                screens::update_active(ScreenKind::Uplink {
                    pos,
                    radius: u.radius,
                    depth: u.depth,
                    charge: u.paid_fe,
                    cost: rules::orbital_cost(u.radius, u.depth, &cfg),
                    target: u.target,
                });
            }
        }
        ScreenAction::UplinkTrigger(pos) => {
            let found = lock(&s.uplinks)
                .iter()
                .find(|((_, p), _)| *p == pos)
                .map(|((d, _), u)| (d.clone(), u.clone()));
            if let Some((dim, u)) = found
                && let Some(tgt) = u.target
            {
                spawn_strike(s, &dim, tgt, u.radius, u.depth, u.filter);
            }
            *lock(&s.pending_close) = true;
        }
        ScreenAction::FilterToggleBlocks => {
            let mut f = lock(&s.filter_draft);
            f.break_blocks = !f.break_blocks;
            screens::update_active(ScreenKind::Filter { settings: f.clone() });
        }
        ScreenAction::FilterToggleEntities => {
            let mut f = lock(&s.filter_draft);
            f.damage_entities = !f.damage_entities;
            screens::update_active(ScreenKind::Filter { settings: f.clone() });
        }
        ScreenAction::FilterCycleDrop => {
            let mut f = lock(&s.filter_draft);
            f.drop_mode = f.drop_mode.next();
            screens::update_active(ScreenKind::Filter { settings: f.clone() });
        }
        ScreenAction::FilterCycleShape => {
            let mut f = lock(&s.filter_draft);
            f.look.shape = f.look.shape.next();
            screens::update_active(ScreenKind::Filter { settings: f.clone() });
        }
        ScreenAction::FilterCycleParticles => {
            let mut f = lock(&s.filter_draft);
            f.look.particles = f.look.particles.next();
            screens::update_active(ScreenKind::Filter { settings: f.clone() });
        }
        ScreenAction::FilterPreset(name) => {
            if let Some(p) = FilterSettings::preset(name) {
                *lock(&s.filter_draft) = p.clone();
                screens::update_active(ScreenKind::Filter { settings: p });
            }
        }
    }
}

fn refresh_emitter_screen(pos: [i32; 3], e: &EmitterState) {
    screens::update_active(ScreenKind::Emitter {
        pos,
        cap: e.cap,
        lens: e.lens,
        filter_tier: e.filter_tier,
        mode: e.mode,
        radius: e.radius,
        length: e.length,
        analog: e.analog,
        roles: e.roles,
        energy_fe: e.energy_fe,
        max_fe: e.max_fe(),
        firing: e.firing || e.manual_fire,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_and_handles_status_command() {
        let entries = vec![ModEntry::new(MOD_ID, Box::new(LumenLance::default()))];
        testing::with_mods(entries.into(), || {
            let _phase = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
            let state = State::default();
            let mut host = FakeHost::new();
            let inv = CommandInvocation::new(
                vec!["lumenlance".into(), "status".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let out = run_command(&state, &mut host, &inv).unwrap();
            assert!(out.contains("blocks=4 items=15"), "got: {out}");
        });
    }
}
