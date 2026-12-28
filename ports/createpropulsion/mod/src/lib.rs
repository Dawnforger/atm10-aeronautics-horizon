//! Horizon port of Create Propulsion: Simulated (`createpropulsion`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, tested in `tests/logic`).
//! Horizon host glue (capabilities, Parts, commands, ticks) lives here.

pub mod rules;
mod game;

use game::{best_signal_at, block_id_at, dim_id, exhaust_dir_from_state, lock, stack_item_id, tell};
use mod_api::*;
use rules::{
    BurnerKind, BurnerState, CoralGeneratorState, DebugVars, PropulsionConfig,
    RedstoneTransmissionState, StirlingEngineState, ThrusterKind, ThrusterState, TiltAdapterState,
    CORAL_FE_PER_MB, CORAL_FLUID_ID, CORAL_GEN_ENERGY_CAPACITY, CORAL_GEN_FLUID_CAPACITY_MB,
    CORAL_GEN_FLUID_CONSUMPTION_PER_TICK_MB,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Registered `/propulsion` command usages (strictly using `<name:id>` for namespaced IDs
/// and `<name:integer>` for integers per Horizon command parser rules).
pub const COMMANDS: &[&str] = &[
    "propulsion status",
    "propulsion coral",
    "propulsion fuel <fluid:id>",
    "propulsion solidfuel <item:id>",
    "propulsion thrust <base:number> <power:integer> <obstruct:integer>",
    "propulsion atmosphere <dim:id> <y:integer>",
    "propulsion scan <pos:block_pos>",
    "propulsion var <key:word> <val:number>",
];

/// Shared mod runtime state across hooks and Parts.
#[derive(Default)]
pub struct State {
    pub config: Mutex<PropulsionConfig>,
    pub thrusters: Mutex<HashMap<(String, [i32; 3]), ThrusterState>>,
    pub coral_generators: Mutex<HashMap<(String, [i32; 3]), CoralGeneratorState>>,
    pub burners: Mutex<HashMap<(String, [i32; 3]), BurnerState>>,
    pub stirling_engines: Mutex<HashMap<(String, [i32; 3]), StirlingEngineState>>,
    pub transmissions: Mutex<HashMap<(String, [i32; 3]), RedstoneTransmissionState>>,
    pub tilt_adapters: Mutex<HashMap<(String, [i32; 3]), TiltAdapterState>>,
    pub cable_spool_start: Mutex<HashMap<u128, [i32; 3]>>,
    pub debug_vars: Mutex<DebugVars>,
}

impl State {
    fn clear_world_state(&self) {
        lock(&self.thrusters).clear();
        lock(&self.coral_generators).clear();
        lock(&self.burners).clear();
        lock(&self.stirling_engines).clear();
        lock(&self.transmissions).clear();
        lock(&self.tilt_adapters).clear();
        lock(&self.cable_spool_start).clear();
    }
}

#[derive(Default)]
pub struct Createpropulsion {
    s: Arc<State>,
}

// ---------------------------------------------------------------------------
// Block Parts
// ---------------------------------------------------------------------------

struct ThrusterPart {
    s: Arc<State>,
    kind: ThrusterKind,
}

#[mod_api::horizon_part]
impl BlockPart for ThrusterPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let dim = dim_id(click.dimension);
        let key = (dim.clone(), click.pos);
        let cfg = lock(&self.s.config).clone();
        let held = stack_item_id(host, click.stack);

        let msg = {
            let mut map = lock(&self.s.thrusters);
            let t = map.entry(key).or_insert_with(|| ThrusterState::new(self.kind, &cfg));
            if let Some(ref item_id) = held {
                if item_id == "createpropulsion:turpentine_bucket" && self.kind.uses_liquid_fuel() {
                    let added = t.fill_fuel("createpropulsion:turpentine", 1000, &cfg);
                    format!(
                        "[CreatePropulsion] {} fueled +{added} mB turpentine ({}/{} mB)",
                        self.kind.block_name(),
                        t.fuel_mb,
                        self.kind.tank_capacity_mb(&cfg)
                    )
                } else if item_id == "createpropulsion:oxidizer_bucket" && self.kind.uses_liquid_fuel() {
                    t.has_oxidizer = true;
                    format!(
                        "[CreatePropulsion] {} oxidizer boost enabled",
                        self.kind.block_name()
                    )
                } else if self.kind.uses_solid_fuel() && rules::lookup_solid_fuel(item_id).is_some() {
                    if t.load_solid_fuel(item_id) {
                        format!(
                            "[CreatePropulsion] {} loaded {item_id} ({} ticks)",
                            self.kind.block_name(),
                            t.solid_burn_ticks
                        )
                    } else {
                        format!(
                            "[CreatePropulsion] {} already burning ({} ticks left)",
                            self.kind.block_name(),
                            t.solid_burn_ticks
                        )
                    }
                } else {
                    format_thruster_status(t, &cfg)
                }
            } else {
                format_thruster_status(t, &cfg)
            }
        };

        tell(host, click.player, msg);
        Some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let dim = dim_id(click.dimension);
        let key = (dim, click.pos);
        let cfg = lock(&self.s.config).clone();
        let msg = {
            let mut map = lock(&self.s.thrusters);
            let t = map.entry(key).or_insert_with(|| ThrusterState::new(self.kind, &cfg));
            format_thruster_status(t, &cfg)
        };
        tell(host, click.player, msg);
        Some(InteractionResult::Success)
    }

    fn neighbor_changed(&self, level: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let sig = level.best_neighbor_signal(pos).clamp(0, 15) as u8;
        let key = (dim_id(event.dimension), pos);
        let cfg = lock(&self.s.config).clone();
        let mut map = lock(&self.s.thrusters);
        let t = map.entry(key).or_insert_with(|| ThrusterState::new(self.kind, &cfg));
        t.redstone_power = sig;
    }
}

fn format_thruster_status(t: &ThrusterState, cfg: &PropulsionConfig) -> String {
    let kn = rules::thrust_to_kn(t.last_thrust_units, cfg.thrust_units_per_kn);
    match t.kind {
        ThrusterKind::Standard | ThrusterKind::LiquidVector => format!(
            "[CreatePropulsion] {} | fuel: {}/{} mB ({}) | throttle: {}/15 | obstr: {}/{} | thrust: {:.2} kN",
            t.kind.block_name(),
            t.fuel_mb,
            t.kind.tank_capacity_mb(cfg),
            t.fuel_id.as_deref().unwrap_or("empty"),
            t.redstone_power,
            t.empty_blocks,
            cfg.obstruction_scan_length,
            kn
        ),
        ThrusterKind::Ion | ThrusterKind::Vector => format!(
            "[CreatePropulsion] {} | energy: {}/{} FE | throttle: {}/15 | thrust: {:.2} kN",
            t.kind.block_name(),
            t.energy_fe,
            t.kind.energy_capacity_fe(cfg),
            t.redstone_power,
            kn
        ),
        ThrusterKind::SolidFuel => format!(
            "[CreatePropulsion] solid_fuel_thruster | burn: {}/{} ticks | throttle: {}/15 | thrust: {:.2} kN",
            t.solid_burn_ticks,
            t.solid_total_burn_ticks,
            t.redstone_power,
            kn
        ),
        ThrusterKind::Creative | ThrusterKind::CreativeVector => format!(
            "[CreatePropulsion] {} | throttle: {}/15 | multiblock: {}x | thrust: {:.2} kN",
            t.kind.block_name(),
            t.redstone_power,
            t.multiblock_size,
            kn
        ),
    }
}

struct CoralGeneratorPart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for CoralGeneratorPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let key = (dim_id(click.dimension), click.pos);
        let held = stack_item_id(host, click.stack);
        let msg = {
            let mut map = lock(&self.0.coral_generators);
            let coral_gen = map.entry(key).or_default();
            if held.as_deref() == Some("createpropulsion:coral_bucket") {
                let added = coral_gen.fill_coral(1000);
                format!(
                    "[CreatePropulsion] coral_generator filled +{added} mB ({}/{CORAL_GEN_FLUID_CAPACITY_MB} mB | {}/{CORAL_GEN_ENERGY_CAPACITY} FE)",
                    coral_gen.coral_mb, coral_gen.energy_fe
                )
            } else {
                format!(
                    "[CreatePropulsion] coral_generator | coral: {}/{CORAL_GEN_FLUID_CAPACITY_MB} mB | energy: {}/{CORAL_GEN_ENERGY_CAPACITY} FE ({CORAL_FE_PER_MB} FE/mB)",
                    coral_gen.coral_mb, coral_gen.energy_fe
                )
            }
        };
        tell(host, click.player, msg);
        Some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let key = (dim_id(click.dimension), click.pos);
        let msg = {
            let mut map = lock(&self.0.coral_generators);
            let coral_gen = map.entry(key).or_default();
            format!(
                "[CreatePropulsion] coral_generator | coral: {}/{CORAL_GEN_FLUID_CAPACITY_MB} mB | energy: {}/{CORAL_GEN_ENERGY_CAPACITY} FE",
                coral_gen.coral_mb, coral_gen.energy_fe
            )
        };
        tell(host, click.player, msg);
        Some(InteractionResult::Success)
    }
}

struct BurnerPart {
    s: Arc<State>,
    kind: BurnerKind,
}

#[mod_api::horizon_part]
impl BlockPart for BurnerPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let key = (dim_id(click.dimension), click.pos);
        let cfg = lock(&self.s.config).clone();
        let held = stack_item_id(host, click.stack);
        let msg = {
            let mut map = lock(&self.s.burners);
            let b = map.entry(key).or_insert_with(|| BurnerState::new(self.kind));
            match (self.kind, held.as_deref()) {
                (BurnerKind::Liquid, Some("createpropulsion:turpentine_bucket")) => {
                    let added = b.fill_liquid_fuel(1000, cfg.fuel_tank_capacity_mb);
                    format!(
                        "[CreatePropulsion] liquid_burner +{added} mB ({} mB | heat {:.1}/{:.0})",
                        b.fluid_mb,
                        b.heat,
                        self.kind.max_heat()
                    )
                }
                (BurnerKind::Solid, Some(item_id)) => {
                    if let Some(def) = rules::lookup_solid_fuel(item_id) {
                        b.add_solid_fuel(def.burn_ticks.unwrap_or(1600), &cfg);
                        format!(
                            "[CreatePropulsion] solid_burner fueled ({} ticks | heat {:.1}/{:.0})",
                            b.burn_ticks,
                            b.heat,
                            self.kind.max_heat()
                        )
                    } else {
                        format!(
                            "[CreatePropulsion] solid_burner | lit: {} | burn: {}t | heat: {:.1}/{:.0}",
                            b.is_lit(),
                            b.burn_ticks,
                            b.heat,
                            self.kind.max_heat()
                        )
                    }
                }
                _ => format!(
                    "[CreatePropulsion] {:?} burner | lit: {} | burn: {}t | heat: {:.1}/{:.0}",
                    self.kind,
                    b.is_lit(),
                    b.burn_ticks,
                    b.heat,
                    self.kind.max_heat()
                ),
            }
        };
        tell(host, click.player, msg);
        Some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let key = (dim_id(click.dimension), click.pos);
        let msg = {
            let mut map = lock(&self.s.burners);
            let b = map.entry(key).or_insert_with(|| BurnerState::new(self.kind));
            format!(
                "[CreatePropulsion] {:?} burner | lit: {} | burn: {}t | heat: {:.1}/{:.0}",
                self.kind,
                b.is_lit(),
                b.burn_ticks,
                b.heat,
                self.kind.max_heat()
            )
        };
        tell(host, click.player, msg);
        Some(InteractionResult::Success)
    }
}

struct RedstoneConverterPart;

#[mod_api::horizon_part]
impl BlockPart for RedstoneConverterPart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let dim = dim_id(click.dimension);
        let sig = host
            .level(&dim)
            .and_then(|lvl| best_signal_at(host, lvl, click.pos))
            .unwrap_or(0);
        let msg = format!(
            "[CreatePropulsion] redstone_converter | signal: {sig}/15 | powered: {}",
            sig > 0
        );
        tell(host, click.player, msg);
        Some(InteractionResult::Success)
    }
}

struct StirlingEnginePart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for StirlingEnginePart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let key = (dim_id(click.dimension), click.pos);
        let cfg = lock(&self.0.config).clone();
        let msg = {
            let mut map = lock(&self.0.stirling_engines);
            let e = map.entry(key).or_default();
            format!(
                "[CreatePropulsion] stirling_engine | active: {} | target: {:.0} RPM | SU: {:.0} | piston: {:.3}m",
                e.active,
                e.target_rpm,
                e.generated_su(&cfg),
                e.piston_displacement(&cfg)
            )
        };
        tell(host, click.player, msg);
        Some(InteractionResult::Success)
    }
}

struct RedstoneTransmissionPart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for RedstoneTransmissionPart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let key = (dim_id(click.dimension), click.pos);
        let msg = {
            let mut map = lock(&self.0.transmissions);
            let tx = map.entry(key).or_default();
            tx.mode = tx.mode.next();
            format!(
                "[CreatePropulsion] redstone_transmission mode -> {} (shift {}/256, ratio {:.2})",
                tx.mode.label(),
                tx.shift_level,
                tx.rotation_speed_modifier()
            )
        };
        tell(host, click.player, msg);
        Some(InteractionResult::Success)
    }

    fn neighbor_changed(&self, level: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let sig = level.best_neighbor_signal(pos).clamp(0, 15) as u8;
        let key = (dim_id(event.dimension), pos);
        let mut map = lock(&self.0.transmissions);
        let tx = map.entry(key).or_default();
        let _ = tx.apply_signal(sig);
    }
}

struct TiltAdapterPart {
    s: Arc<State>,
    advanced: bool,
}

#[mod_api::horizon_part]
impl BlockPart for TiltAdapterPart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let key = (dim_id(click.dimension), click.pos);
        let cfg = lock(&self.s.config).clone();
        let msg = {
            let mut map = lock(&self.s.tilt_adapters);
            let ta = map
                .entry(key)
                .or_insert_with(|| TiltAdapterState::new(self.advanced, &cfg));
            if self.advanced {
                ta.shared_angles = !ta.shared_angles;
            }
            format!(
                "[CreatePropulsion] {} | limits: -{}°/+{}{}° | shared: {}",
                if self.advanced {
                    "advanced_tilt_adapter"
                } else {
                    "tilt_adapter"
                },
                ta.left_limit_deg,
                ta.right_limit_deg,
                if self.advanced { " (adv)" } else { "" },
                ta.shared_angles
            )
        };
        tell(host, click.player, msg);
        Some(InteractionResult::Success)
    }

    fn neighbor_changed(&self, level: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let sig = level.best_neighbor_signal(pos).clamp(0, 15) as u8;
        let key = (dim_id(event.dimension), pos);
        let cfg = lock(&self.s.config).clone();
        let mut map = lock(&self.s.tilt_adapters);
        let ta = map
            .entry(key)
            .or_insert_with(|| TiltAdapterState::new(self.advanced, &cfg));
        ta.current_angle_deg = ta.target_angle(sig, 0, &cfg);
    }
}

// ---------------------------------------------------------------------------
// Item Parts (cable spool & assembler stick / contraption scan tools)
// ---------------------------------------------------------------------------

struct CableSpoolPart(Arc<State>);

#[mod_api::horizon_part]
impl ItemPart for CableSpoolPart {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(sh) = host else {
            return Some(InteractionResult::Success);
        };
        let prev = lock(&self.0.cable_spool_start).insert(event.player, event.pos);
        let msg = match prev {
            None => format!(
                "[CreatePropulsion] Cable start set at {}, {}, {}",
                event.pos[0], event.pos[1], event.pos[2]
            ),
            Some(start) => {
                lock(&self.0.cable_spool_start).remove(&event.player);
                let dist = rules::block_distance(start, event.pos);
                format!(
                    "[CreatePropulsion] Cable endpoint linked: ({},{},{}) -> ({},{},{}) dist={:.1}m",
                    start[0], start[1], start[2], event.pos[0], event.pos[1], event.pos[2], dist
                )
            }
        };
        tell(sh, event.player, msg);
        Some(InteractionResult::Success)
    }
}

struct ContraptionToolPart {
    tool_name: &'static str,
}

#[mod_api::horizon_part]
impl ItemPart for ContraptionToolPart {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(sh) = host else {
            return Some(InteractionResult::Success);
        };
        let msg = if let Some(level) = sh.level(sh.dimension()) {
            let bounds = rules::scan_connected_structure(event.pos, 256, |p| {
                block_id_at(sh, level, p)
                    .is_some_and(|id| !rules::is_blacklisted_block(&id))
            });
            match bounds {
                Some(b) => format!(
                    "[CreatePropulsion] {} scanned {} block(s) [({},{},{})..({},{},{})]{}",
                    self.tool_name,
                    b.block_count,
                    b.min[0],
                    b.min[1],
                    b.min[2],
                    b.max[0],
                    b.max[1],
                    b.max[2],
                    if b.truncated { " (cap 256)" } else { "" }
                ),
                None => format!(
                    "[CreatePropulsion] {}: block at {},{},{} is blacklisted or unloaded",
                    self.tool_name, event.pos[0], event.pos[1], event.pos[2]
                ),
            }
        } else {
            format!("[CreatePropulsion] {}: no active level", self.tool_name)
        };
        tell(sh, event.player, msg);
        Some(InteractionResult::Success)
    }
}

// ---------------------------------------------------------------------------
// Command execution
// ---------------------------------------------------------------------------

fn arg_string(cmd: &CommandInvocation, name: &str) -> Option<String> {
    cmd.arguments.iter().find(|a| a.name == name).and_then(|a| match &a.value {
        CommandArgumentValue::String(s) => Some(s.clone()),
        CommandArgumentValue::Id(id) => Some(id.to_string()),
        _ => None,
    })
}

fn arg_int(cmd: &CommandInvocation, name: &str) -> Option<i32> {
    cmd.arguments.iter().find(|a| a.name == name).and_then(|a| match &a.value {
        CommandArgumentValue::Integer(n) => Some(*n),
        _ => None,
    })
}

fn arg_num(cmd: &CommandInvocation, name: &str) -> Option<f64> {
    cmd.arguments.iter().find(|a| a.name == name).and_then(|a| match &a.value {
        CommandArgumentValue::Number(n) => Some(*n),
        _ => None,
    })
}

fn arg_pos(cmd: &CommandInvocation, name: &str) -> Option<[i32; 3]> {
    cmd.arguments.iter().find(|a| a.name == name).and_then(|a| match &a.value {
        CommandArgumentValue::BlockPos(p) => Some(*p),
        _ => None,
    })
}

pub fn run_command(s: &State, host: &mut dyn ServerHost, cmd: &CommandInvocation) -> Option<String> {
    let lits: Vec<&str> = cmd.literals.iter().map(|l| l.as_str()).collect();
    if lits.first() != Some(&"propulsion") {
        return None;
    }
    let cfg = lock(&s.config).clone();

    match lits.get(1).copied() {
        Some("status") => Some(format!(
            "Create Propulsion: Simulated | blocks={} items={} liquid_fuels={} solid_fuels={} tracked(thrusters={} coral_gens={} burners={} stirling={} tx={} tilt={})",
            rules::BLOCKS.len(),
            rules::ITEMS.len(),
            rules::LIQUID_FUELS.len(),
            rules::SOLID_FUELS.len(),
            lock(&s.thrusters).len(),
            lock(&s.coral_generators).len(),
            lock(&s.burners).len(),
            lock(&s.stirling_engines).len(),
            lock(&s.transmissions).len(),
            lock(&s.tilt_adapters).len(),
        )),
        Some("coral") => Some(format!(
            "Coral Generator | fluid={CORAL_FLUID_ID} rate={CORAL_FE_PER_MB} FE/mB consumption={CORAL_GEN_FLUID_CONSUMPTION_PER_TICK_MB} mB/t tank={CORAL_GEN_FLUID_CAPACITY_MB} mB energy={CORAL_GEN_ENERGY_CAPACITY} FE"
        )),
        Some("fuel") => {
            let fluid = arg_string(cmd, "fluid")?;
            match rules::lookup_liquid_fuel(&fluid) {
                Some(f) => Some(format!(
                    "Fuel {fluid}: thrust={}x consumption={}x required_mod={}",
                    f.thrust_multiplier,
                    f.consumption_multiplier,
                    f.required_mod.unwrap_or("none")
                )),
                None => Some(format!("Unknown thruster fuel: {fluid}")),
            }
        }
        Some("solidfuel") => {
            let item = arg_string(cmd, "item")?;
            match rules::lookup_solid_fuel(&item) {
                Some(f) => Some(format!(
                    "Solid fuel {item}: thrust={}x consumption={}x burn_ticks={} particle={}",
                    f.thrust_multiplier,
                    f.consumption_multiplier,
                    f.burn_ticks
                        .map(|t| t.to_string())
                        .unwrap_or_else(|| "vanilla".into()),
                    f.particle
                )),
                None => Some(format!("Unknown solid thruster fuel: {item}")),
            }
        }
        Some("thrust") => {
            let base = arg_num(cmd, "base").unwrap_or(cfg.base_thrust);
            let power = arg_int(cmd, "power").unwrap_or(15).clamp(0, 15) as u8;
            let obstruct = arg_int(cmd, "obstruct").unwrap_or(cfg.obstruction_scan_length);
            let units = ThrusterState::compute_raw_thrust(
                base,
                power,
                obstruct,
                cfg.obstruction_scan_length,
                1.0,
            );
            let kn = rules::thrust_to_kn(units, cfg.thrust_units_per_kn);
            Some(format!(
                "Thrust(base={base:.2}, power={power}/15, empty={obstruct}/{}) = {units:.2} units ({kn:.3} kN)",
                cfg.obstruction_scan_length
            ))
        }
        Some("atmosphere") => {
            let dim = arg_string(cmd, "dim")?;
            let y = arg_int(cmd, "y").unwrap_or(64);
            match rules::lookup_atmosphere(&dim) {
                Some(atm) => {
                    let p = rules::pressure_at_altitude(atm, y);
                    Some(format!(
                        "Atmosphere {dim} at y={y}: pressure={p:.4} (sea_level={}, height={:.0}, gravity={:.2})",
                        atm.sea_level, atm.height, atm.gravity
                    ))
                }
                None => Some(format!("No atmosphere data for {dim}")),
            }
        }
        Some("scan") => {
            let pos = arg_pos(cmd, "pos")?;
            let level = host.level(host.dimension())?;
            let bounds = rules::scan_connected_structure(pos, 256, |p| {
                block_id_at(host, level, p).is_some_and(|id| !rules::is_blacklisted_block(&id))
            });
            match bounds {
                Some(b) => Some(format!(
                    "Scan ({},{},{}): {} block(s) bounds=({},{},{})..({},{},{})",
                    pos[0],
                    pos[1],
                    pos[2],
                    b.block_count,
                    b.min[0],
                    b.min[1],
                    b.min[2],
                    b.max[0],
                    b.max[1],
                    b.max[2]
                )),
                None => Some(format!(
                    "Scan ({},{},{}): empty/blacklisted",
                    pos[0], pos[1], pos[2]
                )),
            }
        }
        Some("var") => {
            let key = arg_string(cmd, "key")?;
            let val = arg_num(cmd, "val")? as f32;
            lock(&s.debug_vars).set(key.clone(), val);
            Some(format!("Propulsion debug var {key} = {val}"))
        }
        _ => None,
    }
}

/// Advance all tracked Create Propulsion machines for one server end tick.
pub fn tick_world(s: &State, host: &mut dyn ServerHost) {
    let cfg = lock(&s.config).clone();

    // Tick coral generators
    {
        let mut gens = lock(&s.coral_generators);
        for coral_gen in gens.values_mut() {
            let _ = coral_gen.tick();
        }
    }

    // Tick burners
    let mut burner_heat_snapshot: HashMap<(String, [i32; 3]), f32> = HashMap::new();
    {
        let mut burners = lock(&s.burners);
        for (k, b) in burners.iter_mut() {
            let h = b.tick();
            burner_heat_snapshot.insert(k.clone(), h);
        }
    }

    // Tick stirling engines reading burner directly below
    {
        let mut engines = lock(&s.stirling_engines);
        for ((dim, pos), eng) in engines.iter_mut() {
            let below = (dim.clone(), [pos[0], pos[1] - 1, pos[2]]);
            let heat = burner_heat_snapshot.get(&below).copied().unwrap_or(0.0);
            let _ = eng.tick(heat, &cfg);
        }
    }

    // Decay flicker scores on transmissions (live signals arrive via neighbor_changed)
    {
        let mut txs = lock(&s.transmissions);
        for tx in txs.values_mut() {
            tx.decay_flicker();
        }
    }

    // Tick active thrusters with obstruction scan on each dimension's level
    {
        let mut thrusters = lock(&s.thrusters);
        for ((dim, pos), t) in thrusters.iter_mut() {
            if let Some(level) = host.level(dim) {
                if let Some(state) = level.block_state(host, *pos) {
                    let exhaust = exhaust_dir_from_state(host, state);
                    let mut empty = 0;
                    for step_pos in
                        rules::plume_ray_positions(*pos, exhaust, cfg.obstruction_scan_length)
                    {
                        match block_id_at(host, level, step_pos) {
                            Some(id)
                                if id == "minecraft:air"
                                    || id == "minecraft:cave_air"
                                    || id == "minecraft:void_air" =>
                            {
                                empty += 1;
                            }
                            _ => break,
                        }
                    }
                    t.empty_blocks = empty;
                }
            }
            let _ = t.tick(dim, pos[1], &cfg);
        }
    }
}

// ---------------------------------------------------------------------------
// Horizon Hooks
// ---------------------------------------------------------------------------

#[mod_api::horizon_mod]
impl Hooks for Createpropulsion {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let s = &self.s;
        let cfg = PropulsionConfig::default();

        // Block entity types & native fluid/energy capabilities
        let fluid_all_faces: [Vec<usize>; 6] = [
            vec![0],
            vec![0],
            vec![0],
            vec![0],
            vec![0],
            vec![0],
        ];

        for &(name, cap_mb) in &[
            ("thruster", cfg.fuel_tank_capacity_mb),
            ("liquid_vector_thruster", cfg.liquid_vector_tank_capacity_mb),
            ("liquid_burner", cfg.fuel_tank_capacity_mb),
            ("coral_generator", CORAL_GEN_FLUID_CAPACITY_MB),
            ("platinum_fluid_tank", 16_000),
            ("platinum_fluid_vessel", 16_000),
        ] {
            let fq = format!("createpropulsion:{name}");
            let bkey = r.block_key(&fq);
            let mut tanks = ModFluidTanks::default();
            tanks.tanks = vec![cap_mb];
            tanks.faces = fluid_all_faces.clone();
            tanks.inputs = vec![0];
            tanks.outputs = vec![0];
            r.block_fluids(&bkey, tanks);
        }

        for &(name, cap_fe, max_io) in &[
            ("ion_thruster", cfg.ion_energy_capacity_fe, cfg.cable_energy_transfer),
            ("vector_thruster", cfg.ion_energy_capacity_fe, cfg.cable_energy_transfer),
            ("coral_generator", CORAL_GEN_ENERGY_CAPACITY, cfg.cable_energy_transfer),
            ("cable", cfg.cable_energy_transfer, cfg.cable_energy_transfer),
            ("cable_hub", cfg.cable_energy_transfer * 4, cfg.cable_energy_transfer),
            ("cable_relay", cfg.cable_energy_transfer * 2, cfg.cable_energy_transfer),
        ] {
            let fq = format!("createpropulsion:{name}");
            let bkey = r.block_key(&fq);
            r.block_energy(
                &bkey,
                ModEnergyBuffer {
                    capacity: cap_fe,
                    max_insert: max_io,
                    max_extract: max_io,
                    insert_faces: [true; 6],
                    extract_faces: [true; 6],
                },
            );
        }

        // Attach BlockParts
        for &name in rules::THRUSTER_BLOCKS {
            if let Some(kind) = ThrusterKind::from_block_id(name) {
                let bkey = r.block_key(&format!("createpropulsion:{name}"));
                r.block_part(bkey, ThrusterPart { s: s.clone(), kind });
            }
        }
        let coral_key = r.block_key("createpropulsion:coral_generator");
        r.block_part(coral_key, CoralGeneratorPart(s.clone()));
        let solid_burner_key = r.block_key("createpropulsion:solid_burner");
        r.block_part(
            solid_burner_key,
            BurnerPart {
                s: s.clone(),
                kind: BurnerKind::Solid,
            },
        );
        let liquid_burner_key = r.block_key("createpropulsion:liquid_burner");
        r.block_part(
            liquid_burner_key,
            BurnerPart {
                s: s.clone(),
                kind: BurnerKind::Liquid,
            },
        );
        let stirling_key = r.block_key("createpropulsion:stirling_engine");
        r.block_part(stirling_key, StirlingEnginePart(s.clone()));
        let conv_key = r.block_key("createpropulsion:redstone_converter");
        r.block_part(conv_key, RedstoneConverterPart);
        let tx_key = r.block_key("createpropulsion:redstone_transmission");
        r.block_part(tx_key, RedstoneTransmissionPart(s.clone()));
        let tilt_key = r.block_key("createpropulsion:tilt_adapter");
        r.block_part(
            tilt_key,
            TiltAdapterPart {
                s: s.clone(),
                advanced: false,
            },
        );
        let adv_tilt_key = r.block_key("createpropulsion:advanced_tilt_adapter");
        r.block_part(
            adv_tilt_key,
            TiltAdapterPart {
                s: s.clone(),
                advanced: true,
            },
        );

        // Attach ItemParts
        let spool_key = r.item_key("createpropulsion:cable_spool");
        r.item_part(spool_key, CableSpoolPart(s.clone()));
        for &tool in &[
            "assembler_stick",
            "auto_glue",
            "contraption_remover",
            "glued_contraption_cloner",
            "glued_contraption_mover",
        ] {
            let ikey = r.item_key(&format!("createpropulsion:{tool}"));
            r.item_part(ikey, ContraptionToolPart { tool_name: tool });
        }
    }

    fn server_started(&self, _host: &mut dyn ServerHost, _event: &mut ServerStartedEvent) {
        self.s.clear_world_state();
    }

    fn server_stopping(&self, _host: &mut dyn ServerHost, _event: &mut ServerStoppingEvent) {
        self.s.clear_world_state();
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            return;
        }
        tick_world(&self.s, host);
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for &usage in COMMANDS {
            if usage.starts_with("propulsion var ") {
                event.commands.push(Command::op(usage, 2));
            } else {
                event.commands.push(Command::new(usage));
            }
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(
            "createpropulsion",
            Box::new(Createpropulsion::default()),
        )];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id("createpropulsion"));
            assert_eq!(COMMANDS.len(), 8);
        });
    }

    #[test]
    fn commands_report_real_fuel_and_thrust_math() {
        let state = State::default();
        let mut host = FakeHost::new();
        let dim = DimensionKey::OVERWORLD;

        // /propulsion status
        let status_cmd = CommandInvocation::new(
            vec!["propulsion".into(), "status".into()],
            vec![],
            dim,
            [0.0, 64.0, 0.0],
        );
        let status = run_command(&state, &mut host, &status_cmd).unwrap();
        assert!(status.contains("blocks=30"), "unexpected status: {status}");
        assert!(status.contains("liquid_fuels=24"));

        // /propulsion fuel createpropulsion:turpentine
        let fuel_cmd = CommandInvocation::new(
            vec!["propulsion".into(), "fuel".into()],
            vec![CommandArgument::new(
                "fluid".into(),
                CommandArgumentValue::Id(Identifier::parse("createpropulsion:turpentine").unwrap()),
            )],
            dim,
            [0.0, 64.0, 0.0],
        );
        let fuel = run_command(&state, &mut host, &fuel_cmd).unwrap();
        assert!(fuel.contains("thrust=1x"));
        assert!(fuel.contains("consumption=1x"));

        // /propulsion thrust 533.33 15 5
        let thrust_cmd = CommandInvocation::new(
            vec!["propulsion".into(), "thrust".into()],
            vec![
                CommandArgument::new("base".into(), CommandArgumentValue::Number(533.33)),
                CommandArgument::new("power".into(), CommandArgumentValue::Integer(15)),
                CommandArgument::new("obstruct".into(), CommandArgumentValue::Integer(5)),
            ],
            dim,
            [0.0, 64.0, 0.0],
        );
        let thrust = run_command(&state, &mut host, &thrust_cmd).unwrap();
        assert!(thrust.contains("266.66") || thrust.contains("266.67"), "got: {thrust}");

        // /propulsion coral
        let coral_cmd = CommandInvocation::new(
            vec!["propulsion".into(), "coral".into()],
            vec![],
            dim,
            [0.0, 64.0, 0.0],
        );
        let coral = run_command(&state, &mut host, &coral_cmd).unwrap();
        assert!(coral.contains("16 FE/mB"));

        // /propulsion atmosphere minecraft:overworld 63
        let atm_cmd = CommandInvocation::new(
            vec!["propulsion".into(), "atmosphere".into()],
            vec![
                CommandArgument::new(
                    "dim".into(),
                    CommandArgumentValue::Id(Identifier::parse("minecraft:overworld").unwrap()),
                ),
                CommandArgument::new("y".into(), CommandArgumentValue::Integer(63)),
            ],
            dim,
            [0.0, 64.0, 0.0],
        );
        let atm = run_command(&state, &mut host, &atm_cmd).unwrap();
        assert!(atm.contains("1.2250"), "got: {atm}");

        // /propulsion var test_gain 2.5
        let var_cmd = CommandInvocation::new(
            vec!["propulsion".into(), "var".into()],
            vec![
                CommandArgument::new("key".into(), CommandArgumentValue::String("test_gain".into())),
                CommandArgument::new("val".into(), CommandArgumentValue::Number(2.5)),
            ],
            dim,
            [0.0, 64.0, 0.0],
        );
        let var_msg = run_command(&state, &mut host, &var_cmd).unwrap();
        assert!(var_msg.contains("test_gain = 2.5"));
        assert_eq!(lock(&state.debug_vars).get("test_gain"), Some(2.5));

        // /propulsion solidfuel minecraft:coal
        let solid_cmd = CommandInvocation::new(
            vec!["propulsion".into(), "solidfuel".into()],
            vec![CommandArgument::new(
                "item".into(),
                CommandArgumentValue::Id(Identifier::parse("minecraft:coal").unwrap()),
            )],
            dim,
            [0.0, 64.0, 0.0],
        );
        let solid_msg = run_command(&state, &mut host, &solid_cmd).unwrap();
        assert!(solid_msg.contains("burn_ticks=4000"), "got: {solid_msg}");

        // Unknown fuel / atmosphere return friendly error text
        let bad_fuel = CommandInvocation::new(
            vec!["propulsion".into(), "fuel".into()],
            vec![CommandArgument::new(
                "fluid".into(),
                CommandArgumentValue::Id(Identifier::parse("minecraft:water").unwrap()),
            )],
            dim,
            [0.0, 64.0, 0.0],
        );
        assert!(run_command(&state, &mut host, &bad_fuel)
            .unwrap()
            .contains("Unknown thruster fuel"));

        let bad_atm = CommandInvocation::new(
            vec!["propulsion".into(), "atmosphere".into()],
            vec![
                CommandArgument::new(
                    "dim".into(),
                    CommandArgumentValue::Id(Identifier::parse("minecraft:unknown").unwrap()),
                ),
                CommandArgument::new("y".into(), CommandArgumentValue::Integer(64)),
            ],
            dim,
            [0.0, 64.0, 0.0],
        );
        assert!(run_command(&state, &mut host, &bad_atm)
            .unwrap()
            .contains("No atmosphere data"));

        // Non-propulsion command passes through as None
        let other_cmd = CommandInvocation::new(vec!["say".into()], vec![], dim, [0.0, 64.0, 0.0]);
        assert!(run_command(&state, &mut host, &other_cmd).is_none());
    }

    #[test]
    fn server_tick_advances_coral_burners_stirling_and_thrusters() {
        let mod_inst = Createpropulsion::default();
        let cfg = PropulsionConfig::default();
        let dim = "minecraft:overworld".to_owned();

        // Seed world machines
        {
            let mut cg = CoralGeneratorState::default();
            cg.fill_coral(100);
            lock(&mod_inst.s.coral_generators).insert((dim.clone(), [0, 64, 0]), cg);

            let mut burner = BurnerState::new(BurnerKind::Solid);
            burner.add_solid_fuel(200, &cfg);
            lock(&mod_inst.s.burners).insert((dim.clone(), [1, 64, 0]), burner);

            lock(&mod_inst.s.stirling_engines)
                .insert((dim.clone(), [1, 65, 0]), StirlingEngineState::default());

            let mut t = ThrusterState::new(ThrusterKind::Standard, &cfg);
            t.fill_fuel("createpropulsion:turpentine", 50, &cfg);
            t.redstone_power = 15;
            lock(&mod_inst.s.thrusters).insert((dim.clone(), [2, 64, 0]), t);

            let mut tx = RedstoneTransmissionState::default();
            tx.flicker_score = 10;
            lock(&mod_inst.s.transmissions).insert((dim.clone(), [3, 64, 0]), tx);
        }

        let _phase = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
        let mut host = FakeHost::new();
        tick_world(&mod_inst.s, &mut host);

        // Verify coral generator produced 160 FE from 10 mB
        {
            let gens = lock(&mod_inst.s.coral_generators);
            let cg = &gens[&(dim.clone(), [0, 64, 0])];
            assert_eq!(cg.coral_mb, 90);
            assert_eq!(cg.energy_fe, 160);
        }

        // Verify solid burner heated up & stirling engine above it activated
        {
            let burners = lock(&mod_inst.s.burners);
            assert!(burners[&(dim.clone(), [1, 64, 0])].heat > 0.0);
            let engines = lock(&mod_inst.s.stirling_engines);
            assert!(engines[&(dim.clone(), [1, 65, 0])].active);
        }

        // Verify thruster consumed 1 mB turpentine and generated thrust
        {
            let thrusters = lock(&mod_inst.s.thrusters);
            let t = &thrusters[&(dim.clone(), [2, 64, 0])];
            assert_eq!(t.fuel_mb, 49);
            assert!((t.last_thrust_units - cfg.base_thrust).abs() < 1e-6);
        }

        // Verify transmission flicker score decayed
        {
            let txs = lock(&mod_inst.s.transmissions);
            assert_eq!(txs[&(dim.clone(), [3, 64, 0])].flicker_score, 9);
        }

        // Verify server_stopping clears world state cleanly
        let mut stop = ServerStoppingEvent { dedicated: false };
        mod_inst.server_stopping(&mut host, &mut stop);
        assert!(lock(&mod_inst.s.thrusters).is_empty());
        assert!(lock(&mod_inst.s.coral_generators).is_empty());
    }

    #[test]
    fn command_declarations_follow_horizon_rules() {
        let mod_inst = Createpropulsion::default();
        let mut host = FakeHost::new();
        let mut cmds = Vec::new();
        let mut ev = RegisterCommandsEvent {
            commands: &mut cmds,
        };
        mod_inst.register_commands(&mut host, &mut ev);
        assert_eq!(cmds.len(), 8);
        for c in &cmds {
            assert!(
                !c.usage.contains(":int>") && !c.usage.contains("<fluid>"),
                "bad arg type in command usage: {}",
                c.usage
            );
        }
    }
}
