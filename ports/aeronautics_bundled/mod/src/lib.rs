//! Horizon port of Create Aeronautics (`aeronautics_bundled`).
//!
//! Pure domain rules live in `rules.rs`, `balloons.rs`, `propulsion.rs`, `offroad.rs`,
//! and `contraption.rs` (zero Horizon types, tested in `tests/logic/`).
//! Horizon `Hooks`, `Parts`, commands, redstone signal sources, and block/item glue live here.

pub mod balloons;
pub mod contraption;
mod game;
pub mod offroad;
pub mod propulsion;
pub mod rules;

use game::{lock, tell};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Blocks that emit real redstone signals via `BlockPart::is_signal_source` / `block_signal`.
const SIGNAL_BLOCKS: [&str; 10] = [
    "simulated:altitude_sensor",
    "simulated:velocity_sensor",
    "simulated:gimbal_sensor",
    "simulated:optical_sensor",
    "simulated:laser_sensor",
    "simulated:throttle_lever",
    "simulated:directional_linked_receiver",
    "simulated:modulating_linked_receiver",
    "simulated:redstone_accumulator",
    "simulated:redstone_inductor",
];

/// Interactive standalone items wired via `right_click_item`.
const AVIATORS_GOGGLES: &str = "aeronautics:aviators_goggles";
const PHYSICS_STAFF: &str = "simulated:creative_physics_staff";

/// All `/aero` server commands (strict `<name:integer>` / `<name:id>` parameter syntax).
const COMMANDS: [&str; 9] = [
    "aero status",
    "aero catalog",
    "aero config",
    "aero list",
    "aero levitite <altitude:integer>",
    "aero freq <channel:integer> <power:integer>",
    "aero simulate <mass:integer> <burners:integer> <propellers:integer> <altitude:integer>",
    "aero tire <tire:id>",
    "aero nav <x:integer> <y:integer> <z:integer>",
];

/// Per-block runtime state tracked across ticks and player interactions.
#[derive(Debug, Clone)]
pub struct BlockRuntime {
    pub block_id: String,
    pub power_step: u8,         // 0..=4 for burners/vents, or 0..=15 for redstone outputs
    pub throttle_step: i8,      // -4..=4 for throttle lever
    pub rpm: f64,               // propellers & swivel bearings
    pub yaw_trim_deg: i32,      // steering wheel trim (-45..=45)
    pub mounted_tire: Option<String>,
    pub magnet_polarity: contraption::MagnetPolarity,
    pub extended: bool,         // docking connector extended state
    pub rope_length: f64,       // rope winch reel length (0..=40m)
    pub target_altitude: i32,   // altitude sensor target Y
    pub freq_channel: i32,      // linked receiver frequency channel
    pub signal: u8,             // current 0..=15 redstone signal output
    pub accumulator: contraption::RedstoneAccumulator,
    pub inductor: contraption::RedstoneInductor,
}

impl BlockRuntime {
    fn new(block_id: impl Into<String>, pos: [i32; 3]) -> Self {
        Self {
            block_id: block_id.into(),
            power_step: 2,
            throttle_step: 0,
            rpm: 64.0,
            yaw_trim_deg: 0,
            mounted_tire: None,
            magnet_polarity: contraption::MagnetPolarity::Off,
            extended: false,
            rope_length: 10.0,
            target_altitude: pos[1] + 32,
            freq_channel: 0,
            signal: 0,
            accumulator: contraption::RedstoneAccumulator::default(),
            inductor: contraption::RedstoneInductor::default(),
        }
    }
}

/// Assembled virtual physics contraption (honest substitute for absent Sable sub-level engine).
#[derive(Debug, Clone)]
pub struct VirtualContraption {
    pub id: u32,
    pub dimension: String,
    pub anchor: [i32; 3],
    pub block_count: usize,
    pub levitite_blocks: u32,
    pub burner_gas: u32,
    pub steam_gas: u32,
    pub propeller_thrust: f64,
    pub flight: rules::FlightState,
}

impl VirtualContraption {
    pub fn summary(&self) -> contraption::ContraptionSummary {
        let density = rules::air_density_at_y(self.flight.pos[1]);
        let hot_lift = balloons::balloon_buoyancy_force(self.burner_gas, density, false);
        let steam_lift = balloons::balloon_buoyancy_force(self.steam_gas, density, true);
        let (lev_lift, _) = balloons::levitite_lift_and_drag(self.levitite_blocks, self.flight.vel, 1.0);
        let lift = hot_lift + steam_lift + lev_lift;
        let weight = self.flight.mass * rules::GRAVITY;
        let net_vertical = lift - weight;
        let twr = if weight > 0.0 { (lift + self.propeller_thrust.abs()) / weight } else { 0.0 };
        contraption::ContraptionSummary {
            id: self.id,
            anchor: self.anchor,
            block_count: self.block_count,
            mass: self.flight.mass,
            lift,
            thrust: self.propeller_thrust,
            net_vertical,
            twr,
        }
    }
}

/// Shared mod state across hooks and Parts.
#[derive(Default)]
pub struct State {
    blocks: Mutex<HashMap<(String, [i32; 3]), BlockRuntime>>,
    contraptions: Mutex<Vec<VirtualContraption>>,
    next_contraption_id: Mutex<u32>,
    frequencies: Mutex<HashMap<i32, u8>>,
    waypoints: Mutex<HashMap<u128, [i32; 3]>>,
    tick_counter: Mutex<u64>,
}

impl State {
    fn ensure_block(&self, dim: &str, pos: [i32; 3], id: &str) -> BlockRuntime {
        let mut map = lock(&self.blocks);
        map.entry((dim.to_string(), pos))
            .or_insert_with(|| BlockRuntime::new(id, pos))
            .clone()
    }

    fn update_block<F, R>(&self, dim: &str, pos: [i32; 3], id: &str, f: F) -> R
    where
        F: FnOnce(&mut BlockRuntime) -> R,
    {
        let mut map = lock(&self.blocks);
        let entry = map
            .entry((dim.to_string(), pos))
            .or_insert_with(|| BlockRuntime::new(id, pos));
        f(entry)
    }

    fn signal_at(&self, dim: &str, pos: [i32; 3]) -> u8 {
        lock(&self.blocks)
            .get(&(dim.to_string(), pos))
            .map(|b| b.signal.min(15))
            .unwrap_or(0)
    }

    fn assemble_around(&self, host: &dyn ServerHost, dim: &str, anchor: [i32; 3]) -> contraption::ContraptionSummary {
        let Some(level) = host.level(dim) else {
            return contraption::ContraptionSummary {
                id: 0,
                anchor,
                block_count: 1,
                mass: 1.0,
                lift: 0.0,
                thrust: 0.0,
                net_vertical: -rules::GRAVITY,
                twr: 0.0,
            };
        };
        let mut block_count = 0usize;
        let mut mass = 0.0;
        let mut drag = 0.25;
        let mut levitite_blocks = 0u32;
        let mut burner_gas = 0u32;
        let mut steam_gas = 0u32;
        let mut thrust = 0.0;
        let density = rules::air_density_at_y(anchor[1] as f64);

        // Scan 7x7x7 assembly envelope around the physics assembler.
        for dx in -3..=3 {
            for dy in -3..=3 {
                for dz in -3..=3 {
                    let p = [anchor[0] + dx, anchor[1] + dy, anchor[2] + dz];
                    let id = game::block_name(host, level.block(host, p));
                    if !rules::is_owned_id(id) {
                        continue;
                    }
                    block_count += 1;
                    let rt = self.ensure_block(dim, p, id);
                    let props = rules::block_properties(id, rt.extended);
                    mass += props.mass;
                    drag += props.drag_scale * 0.05;
                    if props.is_levitite {
                        levitite_blocks += 1;
                    }
                    if id == "aeronautics:adjustable_burner" {
                        burner_gas += balloons::heater_output(balloons::HeaterKind::AdjustableBurner, rt.power_step);
                    } else if id == "aeronautics:steam_vent" {
                        steam_gas += balloons::heater_output(balloons::HeaterKind::SteamVent, rt.power_step);
                    }
                    if let Some(kind) = propulsion::PropellerKind::from_id(id) {
                        thrust += propulsion::propeller_thrust(kind, rt.rpm, density, 4);
                    }
                }
            }
        }
        if block_count == 0 {
            block_count = 1;
            mass = 1.0;
        }
        let mut id_guard = lock(&self.next_contraption_id);
        *id_guard += 1;
        let cid = *id_guard;
        drop(id_guard);

        let vc = VirtualContraption {
            id: cid,
            dimension: dim.to_string(),
            anchor,
            block_count,
            levitite_blocks,
            burner_gas,
            steam_gas,
            propeller_thrust: thrust,
            flight: rules::FlightState::new(
                [anchor[0] as f64, anchor[1] as f64, anchor[2] as f64],
                mass,
                drag,
            ),
        };
        let summary = vc.summary();
        let mut list = lock(&self.contraptions);
        if let Some(existing) = list.iter_mut().find(|c| c.dimension == dim && c.anchor == anchor) {
            *existing = vc;
        } else {
            list.push(vc);
        }
        summary
    }

    fn tick_server(&self, ticks: u64) {
        let freqs = lock(&self.frequencies).clone();
        // Update redstone sensor & receiver outputs every tick (low cost over tracked blocks).
        let mut blocks = lock(&self.blocks);
        for ((_, pos), rt) in blocks.iter_mut() {
            match rt.block_id.as_str() {
                "simulated:throttle_lever" => {
                    rt.signal = contraption::throttle_to_signal(rt.throttle_step);
                }
                "simulated:altitude_sensor" => {
                    rt.signal = contraption::altitude_sensor_signal(pos[1] as f64, rt.target_altitude as f64, 32.0);
                }
                "simulated:directional_linked_receiver" | "simulated:modulating_linked_receiver" => {
                    rt.signal = *freqs.get(&rt.freq_channel).unwrap_or(&0);
                }
                "simulated:redstone_accumulator" => {
                    let target = *freqs.get(&rt.freq_channel).unwrap_or(&rt.power_step);
                    rt.signal = rt.accumulator.tick(target);
                }
                "simulated:redstone_inductor" => {
                    let target = *freqs.get(&rt.freq_channel).unwrap_or(&rt.power_step);
                    rt.signal = rt.inductor.tick(target);
                }
                "simulated:optical_sensor" => {
                    rt.signal = contraption::optical_sensor_signal(
                        (ticks % (contraption::OPTICAL_SENSOR_MAX_RANGE as u64 + 1)) as f64,
                        contraption::OPTICAL_SENSOR_MAX_RANGE,
                    );
                }
                "simulated:laser_sensor" => {
                    rt.signal = contraption::optical_sensor_signal(
                        (ticks % (contraption::LASER_POINTER_MAX_RANGE as u64 + 1)) as f64,
                        contraption::LASER_POINTER_MAX_RANGE,
                    );
                }
                _ => {}
            }
        }
        drop(blocks);

        // Step active virtual contraptions once per second (20 ticks) to keep overhead negligible.
        if ticks % 20 == 0 {
            let mut list = lock(&self.contraptions);
            for vc in list.iter_mut() {
                let density = rules::air_density_at_y(vc.flight.pos[1]);
                let lift = balloons::balloon_buoyancy_force(vc.burner_gas, density, false)
                    + balloons::balloon_buoyancy_force(vc.steam_gas, density, true)
                    + balloons::levitite_lift_and_drag(vc.levitite_blocks, vc.flight.vel, 1.0).0;
                let (end_b, end_d) = balloons::end_sea_force(&vc.dimension, vc.flight.pos[1], vc.flight.vel[1]);
                vc.flight.step(0.05, [vc.propeller_thrust, 0.0, 0.0], lift + end_b, end_d.abs() * 0.01);
            }
        }
    }

    fn handle_block_interact(
        &self,
        host: &mut dyn ServerHost,
        player: u128,
        dim: &str,
        pos: [i32; 3],
        block_id: &str,
        held_id: &str,
        sneaking: bool,
    ) -> Option<String> {
        // In-world dye swapping for envelopes, encased shafts, symmetric sails, nameplates, and portable engines.
        if let Some(target_id) = rules::dye_variant(block_id, held_id)
            && let Some(level) = host.level(dim)
            && game::set_block(host, level, pos, &target_id)
        {
            return Some(format!(
                "[Aero] Dyed {} -> {}",
                rules::block_label(block_id),
                rules::block_label(&target_id)
            ));
        }

        match block_id {
            "aeronautics:adjustable_burner" => {
                let step = self.update_block(dim, pos, block_id, |rt| {
                    rt.power_step = if sneaking { 0 } else { (rt.power_step + 1) % 5 };
                    rt.power_step
                });
                let gas = balloons::heater_output(balloons::HeaterKind::AdjustableBurner, step);
                let lift = balloons::balloon_buoyancy_force(gas, rules::air_density_at_y(pos[1] as f64), false);
                Some(format!("[Aero] Adjustable Burner power: {}% ({} hot air, {:.1} N lift)", step * 25, gas, lift))
            }
            "aeronautics:steam_vent" => {
                let step = self.update_block(dim, pos, block_id, |rt| {
                    rt.power_step = if sneaking { 0 } else { (rt.power_step + 1) % 5 };
                    rt.power_step
                });
                let gas = balloons::heater_output(balloons::HeaterKind::SteamVent, step);
                let lift = balloons::balloon_buoyancy_force(gas, rules::air_density_at_y(pos[1] as f64), true);
                Some(format!("[Aero] Steam Vent power: {}% ({} steam, {:.1} N lift)", step * 25, gas, lift))
            }
            id if propulsion::PropellerKind::from_id(id).is_some() => {
                let kind = propulsion::PropellerKind::from_id(id)?;
                let rpm = self.update_block(dim, pos, id, |rt| {
                    rt.rpm = if sneaking {
                        0.0
                    } else if rt.rpm >= 256.0 {
                        -64.0
                    } else {
                        rt.rpm + 64.0
                    };
                    rt.rpm
                });
                let thrust = propulsion::propeller_thrust(kind, rpm, rules::air_density_at_y(pos[1] as f64), 4);
                let reach = propulsion::propeller_airflow_range(kind, rpm);
                Some(format!(
                    "[Aero] {} RPM={:.0} | thrust={:.1} N | airflow={:.1} m",
                    rules::block_label(id),
                    rpm,
                    thrust,
                    reach
                ))
            }
            "aeronautics:mounted_potato_cannon" => {
                let recoil = propulsion::potato_cannon_recoil(1.0);
                Some(format!("[Aero] Mounted Potato Cannon fired (recoil impulse {:.2})", recoil))
            }
            "offroad:wheel_mount" => {
                if sneaking {
                    let prev = self.update_block(dim, pos, block_id, |rt| rt.mounted_tire.take());
                    return Some(match prev {
                        Some(t) => format!("[Offroad] Dismounted {} from Wheel Mount", rules::block_label(&t)),
                        None => "[Offroad] Wheel Mount has no tire mounted.".to_string(),
                    });
                }
                if let Some(spec) = offroad::tire_spec(held_id) {
                    self.update_block(dim, pos, block_id, |rt| rt.mounted_tire = Some(spec.id.to_string()));
                    Some(format!(
                        "[Offroad] Mounted {} (r={:.5}m, max_load={:.0}, k={:.0}, traction={:.2})",
                        rules::block_label(spec.id),
                        spec.radius,
                        spec.max_load,
                        spec.suspension_stiffness,
                        spec.traction
                    ))
                } else {
                    let cur = self.ensure_block(dim, pos, block_id).mounted_tire;
                    Some(match cur {
                        Some(t) => format!("[Offroad] Wheel Mount holds {}. Hold a tire to swap or sneak-click to remove.", rules::block_label(&t)),
                        None => "[Offroad] Wheel Mount empty. Right-click with Small/Standard/Large/Monstrous Tire.".to_string(),
                    })
                }
            }
            "offroad:borehead_bearing" => {
                let rpm = offroad::borehead_rpm(64.0, false);
                Some(format!(
                    "[Offroad] Borehead Bearing: {:.1} RPM (div={:.1}, radius={:.1}m, recovery={}t)",
                    rpm,
                    offroad::BOREHEAD_ROTATION_DIVISOR,
                    offroad::BOREHEAD_SEARCH_RADIUS,
                    offroad::BOREHEAD_STALL_RECOVERY_TICKS
                ))
            }
            "simulated:physics_assembler" => {
                let s = self.assemble_around(host, dim, pos);
                Some(format!(
                    "[Simulated] Contraption #{} assembled ({} blocks, mass={:.2}, lift={:.1} N, thrust={:.1} N, net_y={:.1} N, TWR={:.2})",
                    s.id, s.block_count, s.mass, s.lift, s.thrust, s.net_vertical, s.twr
                ))
            }
            "simulated:throttle_lever" => {
                let (step, sig) = self.update_block(dim, pos, block_id, |rt| {
                    rt.throttle_step = if sneaking {
                        0
                    } else if rt.throttle_step >= 4 {
                        -4
                    } else {
                        rt.throttle_step + 1
                    };
                    rt.signal = contraption::throttle_to_signal(rt.throttle_step);
                    (rt.throttle_step, rt.signal)
                });
                Some(format!("[Simulated] Throttle Lever: {:+}% (redstone {})", step * 25, sig))
            }
            "simulated:steering_wheel" => {
                let trim = self.update_block(dim, pos, block_id, |rt| {
                    rt.yaw_trim_deg = if sneaking {
                        0
                    } else if rt.yaw_trim_deg >= 45 {
                        -45
                    } else {
                        rt.yaw_trim_deg + 15
                    };
                    rt.yaw_trim_deg
                });
                Some(format!("[Simulated] Steering Wheel yaw trim: {:+} deg", trim))
            }
            "simulated:docking_connector" => {
                let ext = self.update_block(dim, pos, block_id, |rt| {
                    rt.extended = !rt.extended;
                    rt.extended
                });
                let props = rules::block_properties(block_id, ext);
                Some(format!(
                    "[Simulated] Docking Connector {} (mass={:.1}, vol={:.1}, tol={:.1}m/{:.0}deg, FE cap={})",
                    if ext { "EXTENDED" } else { "RETRACTED" },
                    props.mass,
                    props.volume,
                    contraption::DOCKING_DISTANCE_TOLERANCE,
                    contraption::DOCKING_ANGLE_TOLERANCE_DEG,
                    contraption::DOCKING_FE_CAPACITY
                ))
            }
            "simulated:rope_winch" => {
                let len = self.update_block(dim, pos, block_id, |rt| {
                    rt.rope_length = if sneaking {
                        0.0
                    } else if rt.rope_length >= contraption::MAX_ROPE_RANGE {
                        5.0
                    } else {
                        rt.rope_length + 5.0
                    };
                    rt.rope_length
                });
                Some(format!(
                    "[Simulated] Rope Winch length: {:.1}m (max {:.0}m, stretch {:.0}%, zipline <={:.0}deg)",
                    len,
                    contraption::MAX_ROPE_RANGE,
                    contraption::MAX_ROPE_STRETCH_PCT,
                    contraption::MAX_ROPE_ZIPLINE_ANGLE_DEG
                ))
            }
            "simulated:redstone_magnet" => {
                let pol = self.update_block(dim, pos, block_id, |rt| {
                    rt.magnet_polarity = rt.magnet_polarity.next();
                    rt.magnet_polarity
                });
                let sample_f = contraption::magnet_force(2.0, pol, 1.0);
                Some(format!(
                    "[Simulated] Redstone Magnet: {} (force@2m={:.1}, clamp={:.0})",
                    pol.label(),
                    sample_f,
                    contraption::REDSTONE_MAGNET_LINEAR_CLAMP
                ))
            }
            "simulated:altitude_sensor" => {
                let (target, sig) = self.update_block(dim, pos, block_id, |rt| {
                    rt.target_altitude = if sneaking { pos[1] } else { rt.target_altitude + 16 };
                    rt.signal = contraption::altitude_sensor_signal(pos[1] as f64, rt.target_altitude as f64, 32.0);
                    (rt.target_altitude, rt.signal)
                });
                Some(format!("[Simulated] Altitude Sensor target Y={} (current Y={}, redstone {})", target, pos[1], sig))
            }
            "simulated:directional_linked_receiver" | "simulated:modulating_linked_receiver" => {
                let (ch, sig) = self.update_block(dim, pos, block_id, |rt| {
                    rt.freq_channel = (rt.freq_channel + 1) % 16;
                    let s = *lock(&self.frequencies).get(&rt.freq_channel).unwrap_or(&0);
                    rt.signal = s;
                    (rt.freq_channel, s)
                });
                Some(format!("[Simulated] {} channel={} (redstone {})", rules::block_label(block_id), ch, sig))
            }
            "simulated:swivel_bearing" => {
                let rpm = self.update_block(dim, pos, block_id, |rt| {
                    rt.rpm = propulsion::clamp_swivel_rpm(if rt.rpm >= 96.0 { 0.0 } else { rt.rpm + 24.0 });
                    rt.rpm
                });
                Some(format!(
                    "[Simulated] Swivel Bearing target {:.0} RPM (max {:.0}, stiffness={:.0}, damping={:.0})",
                    rpm,
                    propulsion::SWIVEL_MAX_SPEED_RPM,
                    propulsion::SWIVEL_STIFFNESS,
                    propulsion::SWIVEL_DAMPING
                ))
            }
            "simulated:navigation_table" => {
                lock(&self.waypoints).insert(player, pos);
                Some(format!("[Simulated] Navigation waypoint saved at ({}, {}, {})", pos[0], pos[1], pos[2]))
            }
            "simulated:velocity_sensor" => {
                let sig = self.update_block(dim, pos, block_id, |rt| {
                    rt.power_step = if sneaking { 0 } else { (rt.power_step + 1) % 16 };
                    rt.signal = contraption::velocity_sensor_signal(rt.power_step as f64 * 1.5, 20.0);
                    rt.signal
                });
                Some(format!("[Simulated] Velocity Sensor test signal: redstone {}", sig))
            }
            "simulated:gimbal_sensor" => {
                let (tilt, sig) = self.update_block(dim, pos, block_id, |rt| {
                    rt.yaw_trim_deg = if sneaking { 0 } else { (rt.yaw_trim_deg + 15) % 105 };
                    rt.signal = contraption::gimbal_sensor_signal(rt.yaw_trim_deg as f64);
                    (rt.yaw_trim_deg, rt.signal)
                });
                Some(format!("[Simulated] Gimbal Sensor tilt={}deg (redstone {})", tilt, sig))
            }
            "simulated:optical_sensor" => {
                let sig = self.ensure_block(dim, pos, block_id).signal;
                Some(format!(
                    "[Simulated] Optical Sensor range={}m (redstone {})",
                    contraption::OPTICAL_SENSOR_MAX_RANGE,
                    sig
                ))
            }
            "simulated:laser_sensor" => {
                let sig = self.ensure_block(dim, pos, block_id).signal;
                Some(format!(
                    "[Simulated] Laser Sensor range={}m (redstone {})",
                    contraption::LASER_POINTER_MAX_RANGE,
                    sig
                ))
            }
            "simulated:redstone_accumulator" => {
                let (step, sig) = self.update_block(dim, pos, block_id, |rt| {
                    rt.power_step = if sneaking { 0 } else { (rt.power_step + 1) % 16 };
                    if sneaking {
                        rt.accumulator = contraption::RedstoneAccumulator::default();
                    }
                    rt.signal = rt.accumulator.tick(rt.power_step);
                    (rt.power_step, rt.signal)
                });
                Some(format!("[Simulated] Redstone Accumulator rate={} (redstone {})", step, sig))
            }
            "simulated:redstone_inductor" => {
                let (step, sig) = self.update_block(dim, pos, block_id, |rt| {
                    rt.power_step = if sneaking { 0 } else { (rt.power_step + 3) % 16 };
                    if sneaking {
                        rt.inductor = contraption::RedstoneInductor::default();
                    }
                    rt.signal = rt.inductor.tick(rt.power_step);
                    (rt.power_step, rt.signal)
                });
                Some(format!("[Simulated] Redstone Inductor target={} (redstone {})", step, sig))
            }
            "simulated:directional_gearshift" => {
                let step = self.update_block(dim, pos, block_id, |rt| {
                    rt.power_step = if sneaking { 0 } else { (rt.power_step + 1) % 3 };
                    rt.power_step
                });
                let (fwd, rev, label) = match step {
                    1 => (true, false, "FORWARD"),
                    2 => (false, true, "REVERSE"),
                    _ => (false, false, "NEUTRAL"),
                };
                let out_rpm = propulsion::directional_gearshift_rpm(64.0, fwd, rev);
                Some(format!(
                    "[Simulated] Directional Gearshift: {} ({:+.0} RPM @ 64 input)",
                    label, out_rpm
                ))
            }
            "simulated:analog_transmission" => {
                let step = self.update_block(dim, pos, block_id, |rt| {
                    rt.power_step = if sneaking { 0 } else { (rt.power_step + 1) % 16 };
                    rt.power_step
                });
                let out_rpm = propulsion::analog_transmission_rpm(64.0, step);
                Some(format!(
                    "[Simulated] Analog Transmission: redstone {} -> {:.1} RPM (@ 64 input)",
                    step, out_rpm
                ))
            }
            "simulated:torsion_spring" => {
                let angle_deg = self.update_block(dim, pos, block_id, |rt| {
                    rt.yaw_trim_deg = if sneaking { 0 } else { (rt.yaw_trim_deg + 15) % 105 };
                    rt.yaw_trim_deg
                });
                let torque = propulsion::torsion_spring_torque(
                    (angle_deg as f64).to_radians(),
                    100.0,
                    10.0,
                    0.0,
                );
                Some(format!(
                    "[Simulated] Torsion Spring angle={}deg | restoring torque={:.1}",
                    angle_deg, torque
                ))
            }
            "simulated:rope_connector" => {
                let len = self.ensure_block(dim, pos, block_id).rope_length;
                let state = contraption::rope_constraint_state(len, 10.0);
                Some(format!(
                    "[Simulated] Rope Connector: length={:.1}m | state={:?} (max {:.0}m)",
                    len,
                    state,
                    contraption::MAX_ROPE_RANGE
                ))
            }
            "offroad:rockcutting_wheel" => {
                let spec = offroad::tire_spec(block_id)?;
                let speed = offroad::rolling_speed(64.0, spec.radius);
                Some(format!(
                    "[Offroad] Rockcutting Wheel: r={:.2}m, max_load={:.0}, traction={:.2}, speed@64RPM={:.2}m/s",
                    spec.radius, spec.max_load, spec.traction, speed
                ))
            }
            "aeronautics:levitite" | "aeronautics:pearlescent_levitite" => {
                let (lift, drag) = balloons::levitite_lift_and_drag(1, [0.0, 1.0, 0.0], 1.0);
                Some(format!(
                    "[Aero] {}: lift={:.1}/blk, drag_y@1m/s={:.2}, transition={:.1}m/s",
                    rules::block_label(block_id),
                    lift,
                    drag[1],
                    balloons::LEVITITE_TRANSITION_SPEED
                ))
            }
            id if id.starts_with("aeronautics:") && id.ends_with("_envelope") => {
                let res = if let Some(level) = host.level(dim) {
                    let origin = [pos[0], pos[1] - 1, pos[2]];
                    balloons::flood_fill_cavity(origin, 128, |p| {
                        let bid = game::block_name(host, level.block(host, p));
                        rules::block_properties(bid, false).is_airtight
                    })
                } else {
                    balloons::CavityResult {
                        volume: 0,
                        leaked: true,
                        sealed_faces: 0,
                    }
                };
                Some(format!(
                    "[Aero] {} cavity below: volume={} sealed_faces={} ({})",
                    rules::block_label(id),
                    res.volume,
                    res.sealed_faces,
                    if res.leaked { "OPEN/LEAKED" } else { "SEALED" }
                ))
            }
            id if id.starts_with("simulated:") && id.ends_with("_portable_engine") => {
                let step = self.update_block(dim, pos, id, |rt| {
                    rt.power_step = if sneaking { 0 } else { (rt.power_step + 1) % 3 };
                    rt.power_step
                });
                let mode = match step {
                    1 => "RUNNING (1.0x SU)",
                    2 => "SUPERHEATED (2.0x SU)",
                    _ => "IDLE (0 SU)",
                };
                Some(format!("[Simulated] {}: {}", rules::block_label(id), mode))
            }
            _ => None,
        }
    }
}

/// Signal-emitting `BlockPart` shared by all 10 redstone sensor/receiver/control blocks.
struct SignalPart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for SignalPart {
    fn is_signal_source(&self, _level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, _level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let dim = event.dimension.key().id();
        event.signal = self.0.signal_at(dim, pos) as i32;
    }
}

/// Root Horizon mod struct for Create Aeronautics (`aeronautics_bundled`).
#[derive(Default)]
pub struct AeronauticsBundled {
    state: Arc<State>,
}

#[mod_api::horizon_mod]
impl Hooks for AeronauticsBundled {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        for block_id in SIGNAL_BLOCKS {
            let key = r.block_key(block_id);
            r.block_part(key, SignalPart(self.state.clone()));
        }
    }

    fn server_tick(&self, _host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            let tick = {
                let mut c = lock(&self.state.tick_counter);
                *c = c.wrapping_add(1);
                *c
            };
            self.state.tick_server(tick);
        }
    }

    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        let click = event.click;
        let HostSide::Server(host) = host else { return Flow::Continue };
        let dim = click.dimension.key().id().to_string();
        let Some(level) = host.level(&dim).or_else(|| host.level(host.dimension())) else {
            return Flow::Continue;
        };
        let block_id = game::block_name(&*host, level.block(&*host, click.pos)).to_string();
        if !rules::is_owned_id(&block_id) {
            return Flow::Continue;
        }
        let held_id = click
            .stack
            .map(|s| game::item_id(&*host, s).to_string())
            .unwrap_or_default();
        let sneaking = host
            .player(click.player)
            .and_then(|p| p.entity().is_shift_key_down(&*host))
            .unwrap_or(false);

        if let Some(msg) = self.state.handle_block_interact(host, click.player, &dim, click.pos, &block_id, &held_id, sneaking) {
            tell(host, click.player, msg);
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        let HostSide::Server(host) = host else { return Flow::Continue };
        let click = event.click;
        let item_id = game::item_id(&*host, click.stack);
        match item_id {
            AVIATORS_GOGGLES => {
                let count = lock(&self.state.contraptions).len();
                let density = rules::air_density_at_y(click.pos[1] as f64);
                tell(
                    host,
                    click.player,
                    format!(
                        "[Aero] Aviator's Goggles HUD: Y={} | air_density={:.2} | contraptions={}",
                        click.pos[1], density, count
                    ),
                );
                Flow::Cancel
            }
            PHYSICS_STAFF => {
                let dim = click.dimension.key().id();
                let target_id = host
                    .level(dim)
                    .map(|l| game::block_name(&*host, l.block(&*host, click.pos)))
                    .filter(|s| !s.is_empty())
                    .unwrap_or("minecraft:air");
                let props = rules::block_properties(target_id, false);
                tell(
                    host,
                    click.player,
                    format!(
                        "[Simulated] Physics Staff: {} | mass={:.2}, vol={:.2}, drag={:.2}, airtight={}, levitite={} (k={:.0}/{:.0})",
                        target_id,
                        props.mass,
                        props.volume,
                        props.drag_scale,
                        props.is_airtight,
                        props.is_levitite,
                        contraption::PHYSICS_STAFF_LINEAR_STIFFNESS,
                        contraption::PHYSICS_STAFF_ANGULAR_STIFFNESS
                    ),
                );
                Flow::Cancel
            }
            _ => Flow::Continue,
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match run_command(&self.state, host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }
}

/// Execute `/aero ...` commands; returns `None` if command belongs to another mod.
pub fn run_command(
    s: &State,
    _host: &mut dyn ServerHost,
    source: &CommandSource,
    command: &CommandInvocation,
) -> Option<String> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"aero") {
        return None;
    }

    let out = match words.as_slice() {
        ["aero", "status"] => {
            let tracked = lock(&s.blocks).len();
            let contraptions = lock(&s.contraptions).len();
            let ticks = *lock(&s.tick_counter);
            format!(
                "[Create Aeronautics] v0.1.0-alpha.1 | blocks={} items={} | tracked={} contraptions={} ticks={} | note: pure-Rust simulation (no Sable sub-level API in Horizon 0342a42)",
                rules::TOTAL_BLOCKS,
                rules::TOTAL_STANDALONE_ITEMS,
                tracked,
                contraptions,
                ticks
            )
        }
        ["aero", "catalog"] => {
            format!(
                "Catalog: aeronautics (43 blocks, 4 items) | offroad (3 blocks, 4 items) | simulated (95 blocks, 9 items) => {} blocks, {} standalone items, {} vanilla-clean recipes",
                rules::TOTAL_BLOCKS,
                rules::TOTAL_STANDALONE_ITEMS,
                rules::TOTAL_RECIPES
            )
        }
        ["aero", "config"] => {
            let a = rules::AeroPhysicsDefaults::default();
            let o = rules::OffroadDefaults::default();
            let sim = rules::SimPhysicsDefaults::default();
            format!(
                "Defaults: prop_thrust={}/{}, hot_air={}, steam={}, burner_max={}, vent_max={}, bore_r={}, bore_div={}, magnet={}/{}, dock_tol={}m/{}deg, rope={}m, swivel={}RPM",
                a.propeller_bearing_thrust,
                a.wooden_propeller_thrust,
                a.hot_air_strength,
                a.steam_strength,
                balloons::HOT_AIR_BURNER_MAX_HOT_AIR,
                balloons::STEAM_VENT_MAX_HOT_AIR,
                o.borehead_search_radius,
                o.borehead_rotation_divisor,
                sim.redstone_magnet_strength,
                sim.redstone_magnet_linear_clamp,
                sim.docking_connector_distance_tolerance,
                sim.docking_connector_angle_tolerance_deg,
                sim.max_rope_range,
                sim.swivel_bearing_max_speed_rpm
            )
        }
        ["aero", "list"] => {
            let list = lock(&s.contraptions);
            if list.is_empty() {
                "No virtual contraptions assembled. Right-click a simulated:physics_assembler block.".to_string()
            } else {
                list.iter()
                    .map(|c| {
                        let sm = c.summary();
                        format!("#{} @ ({},{},{}) {}blk mass={:.1} TWR={:.2}", sm.id, sm.anchor[0], sm.anchor[1], sm.anchor[2], sm.block_count, sm.mass, sm.twr)
                    })
                    .collect::<Vec<_>>()
                    .join(" | ")
            }
        }
        ["aero", "levitite"] => {
            let Some(CommandArgumentValue::Integer(alt)) = command.argument("altitude") else {
                return Some("Usage: /aero levitite <altitude:integer>".to_string());
            };
            let (lift, drag) = balloons::levitite_lift_and_drag(1, [1.0, 1.0, 1.0], 1.0);
            let (end_b, end_d) = balloons::end_sea_force("minecraft:the_end", *alt as f64, -1.0);
            let rho = rules::air_density_at_y(*alt as f64);
            format!(
                "Y={}: air_density={:.2}, levitite_lift={:.1}/blk, levitite_drag_y={:.2}, end_sea_buoyancy={:.1}, end_sea_drag={:.1}",
                alt, rho, lift, drag[1], end_b, end_d
            )
        }
        ["aero", "freq"] => {
            let (Some(CommandArgumentValue::Integer(ch)), Some(CommandArgumentValue::Integer(pw))) =
                (command.argument("channel"), command.argument("power"))
            else {
                return Some("Usage: /aero freq <channel:integer> <power:integer>".to_string());
            };
            let clamped = (*pw).clamp(0, 15) as u8;
            lock(&s.frequencies).insert(*ch, clamped);
            format!("Linked frequency channel {} set to redstone power {}", ch, clamped)
        }
        ["aero", "simulate"] => {
            let (
                Some(CommandArgumentValue::Integer(mass)),
                Some(CommandArgumentValue::Integer(burners)),
                Some(CommandArgumentValue::Integer(props)),
                Some(CommandArgumentValue::Integer(alt)),
            ) = (
                command.argument("mass"),
                command.argument("burners"),
                command.argument("propellers"),
                command.argument("altitude"),
            )
            else {
                return Some("Usage: /aero simulate <mass:integer> <burners:integer> <propellers:integer> <altitude:integer>".to_string());
            };
            let m = (*mass).max(1) as f64;
            let b = (*burners).max(0) as u32;
            let p = (*props).max(0) as f64;
            let rho = rules::air_density_at_y(*alt as f64);
            let lift = balloons::balloon_buoyancy_force(b * balloons::HOT_AIR_BURNER_MAX_HOT_AIR, rho, false);
            let thrust = propulsion::propeller_thrust(propulsion::PropellerKind::Andesite, 128.0, rho, 4) * p;
            let net = lift - m * rules::GRAVITY;
            let twr = (lift + thrust) / (m * rules::GRAVITY);
            format!(
                "Sim (mass={:.0}, burners={}, props={:.0}, Y={}): density={:.2}, lift={:.1}N, thrust={:.1}N, net_y={:.1}N, TWR={:.2} ({})",
                m,
                b,
                p,
                alt,
                rho,
                lift,
                thrust,
                net,
                twr,
                if net >= 0.0 { "ASCENDING" } else { "DESCENDING" }
            )
        }
        ["aero", "tire"] => {
            let id_str = match command.argument("tire") {
                Some(CommandArgumentValue::Id(ident)) => ident.to_string(),
                Some(CommandArgumentValue::String(s)) => s.clone(),
                _ => return Some("Usage: /aero tire <tire:id>".to_string()),
            };
            match offroad::tire_spec(&id_str) {
                Some(spec) => {
                    let speed = offroad::rolling_speed(64.0, spec.radius);
                    format!(
                        "Tire {}: radius={:.5}m, max_load={:.0}, stiffness={:.0}, damping={:.0}, traction={:.2}, speed@64RPM={:.2}m/s",
                        spec.id, spec.radius, spec.max_load, spec.suspension_stiffness, spec.suspension_damping, spec.traction, speed
                    )
                }
                None => format!("Unknown tire id: {}", id_str),
            }
        }
        ["aero", "nav"] => {
            let (
                Some(CommandArgumentValue::Integer(x)),
                Some(CommandArgumentValue::Integer(y)),
                Some(CommandArgumentValue::Integer(z)),
            ) = (command.argument("x"), command.argument("y"), command.argument("z"))
            else {
                return Some("Usage: /aero nav <x:integer> <y:integer> <z:integer>".to_string());
            };
            let origin = match source {
                CommandSource::Player { player, .. } => {
                    lock(&s.waypoints)
                        .get(&player.uuid())
                        .map(|p| [p[0] as f64, p[1] as f64, p[2] as f64])
                        .unwrap_or([0.0, 64.0, 0.0])
                }
                _ => [0.0, 64.0, 0.0],
            };
            let nav = contraption::navigation_bearing_distance(origin, [*x as f64, *y as f64, *z as f64]);
            format!(
                "Nav to ({},{},{}): dist={:.1}m, horiz={:.1}m, bearing={:.1}deg, pitch={:.1}deg",
                x, y, z, nav.distance, nav.horizontal_distance, nav.bearing_deg, nav.pitch_deg
            )
        }
        _ => return None,
    };
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("aeronautics_bundled", Box::new(AeronauticsBundled::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id("aeronautics_bundled"));
            assert_eq!(SIGNAL_BLOCKS.len(), 10);
            assert_eq!(COMMANDS.len(), 9);
        });
    }

    #[test]
    fn block_interactions_and_signals_update_state() {
        let state = State::default();
        let mut host = FakeHost::new();
        let dim = "minecraft:overworld";

        // Adjustable burner steps 2 -> 3 (75%) -> 0 on sneak
        let msg = state
            .handle_block_interact(&mut host, 1, dim, [0, 70, 0], "aeronautics:adjustable_burner", "", false)
            .unwrap();
        assert!(msg.contains("75%"));
        let msg_off = state
            .handle_block_interact(&mut host, 1, dim, [0, 70, 0], "aeronautics:adjustable_burner", "", true)
            .unwrap();
        assert!(msg_off.contains("0%"));

        // Wheel mount mounts & dismounts exact TireLike specs
        let mount = state
            .handle_block_interact(&mut host, 1, dim, [1, 70, 0], "offroad:wheel_mount", "offroad:monstrous_tire", false)
            .unwrap();
        assert!(mount.contains("2.00000m"));
        let dismount = state
            .handle_block_interact(&mut host, 1, dim, [1, 70, 0], "offroad:wheel_mount", "", true)
            .unwrap();
        assert!(dismount.contains("Dismounted"));

        // Throttle lever emits redstone signal strength
        for _ in 0..4 {
            let _ = state.handle_block_interact(&mut host, 1, dim, [2, 70, 0], "simulated:throttle_lever", "", false);
        }
        assert_eq!(state.signal_at(dim, [2, 70, 0]), 15);

        // Docking connector toggles mass/volume override
        let dock = state
            .handle_block_interact(&mut host, 1, dim, [3, 70, 0], "simulated:docking_connector", "", false)
            .unwrap();
        assert!(dock.contains("EXTENDED"));
        assert!(dock.contains("mass=0.5"));

        // Redstone magnet cycles polarity
        let mag = state
            .handle_block_interact(&mut host, 1, dim, [4, 70, 0], "simulated:redstone_magnet", "", false)
            .unwrap();
        assert!(mag.contains("attract"));

        // Linked receiver reacts to frequency bus
        let _ = state.handle_block_interact(&mut host, 1, dim, [5, 70, 0], "simulated:directional_linked_receiver", "", false);
        lock(&state.frequencies).insert(1, 11);
        state.tick_server(20);
        assert_eq!(state.signal_at(dim, [5, 70, 0]), 11);
    }

    #[test]
    fn aero_commands_execute_cleanly() {
        let state = State::default();
        let mut host = FakeHost::new();
        let src = CommandSource::Console {
            permission: PermissionLevel::Owners,
        };

        let make_cmd = |lits: &[&str], args: Vec<(&str, CommandArgumentValue)>| {
            CommandInvocation::new(
                lits.iter().map(|s| s.to_string()).collect(),
                args.into_iter()
                    .map(|(k, v)| CommandArgument::new(k.to_string(), v))
                    .collect(),
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            )
        };

        let status = run_command(&state, &mut host, &src, &make_cmd(&["aero", "status"], vec![])).unwrap();
        assert!(status.contains("blocks=141"));

        let catalog = run_command(&state, &mut host, &src, &make_cmd(&["aero", "catalog"], vec![])).unwrap();
        assert!(catalog.contains("aeronautics (43 blocks, 4 items)"));

        let sim = run_command(
            &state,
            &mut host,
            &src,
            &make_cmd(
                &["aero", "simulate"],
                vec![
                    ("mass", CommandArgumentValue::Integer(10)),
                    ("burners", CommandArgumentValue::Integer(2)),
                    ("propellers", CommandArgumentValue::Integer(2)),
                    ("altitude", CommandArgumentValue::Integer(64)),
                ],
            ),
        )
        .unwrap();
        assert!(sim.contains("ASCENDING"));

        let freq = run_command(
            &state,
            &mut host,
            &src,
            &make_cmd(
                &["aero", "freq"],
                vec![
                    ("channel", CommandArgumentValue::Integer(3)),
                    ("power", CommandArgumentValue::Integer(15)),
                ],
            ),
        )
        .unwrap();
        assert!(freq.contains("power 15"));
        assert_eq!(*lock(&state.frequencies).get(&3).unwrap(), 15);

        let lev = run_command(
            &state,
            &mut host,
            &src,
            &make_cmd(&["aero", "levitite"], vec![("altitude", CommandArgumentValue::Integer(-50))]),
        )
        .unwrap();
        assert!(lev.contains("end_sea_buoyancy=10.0"));

        let nav = run_command(
            &state,
            &mut host,
            &src,
            &make_cmd(
                &["aero", "nav"],
                vec![
                    ("x", CommandArgumentValue::Integer(0)),
                    ("y", CommandArgumentValue::Integer(64)),
                    ("z", CommandArgumentValue::Integer(100)),
                ],
            ),
        )
        .unwrap();
        assert!(nav.contains("dist=100.0m"));

        let tire = run_command(
            &state,
            &mut host,
            &src,
            &make_cmd(
                &["aero", "tire"],
                vec![("tire", CommandArgumentValue::Id(Identifier::parse("offroad:monstrous_tire").unwrap()))],
            ),
        )
        .unwrap();
        assert!(tire.contains("radius=2.00000m"));

        // Verify Horizon <tire:id> bare-name prefixing (minecraft:<name>) resolves properly.
        let tire_bare = run_command(
            &state,
            &mut host,
            &src,
            &make_cmd(
                &["aero", "tire"],
                vec![("tire", CommandArgumentValue::Id(Identifier::parse("minecraft:monstrous_tire").unwrap()))],
            ),
        )
        .unwrap();
        assert!(tire_bare.contains("offroad:monstrous_tire"));
        assert!(tire_bare.contains("radius=2.00000m"));

        let cfg = run_command(&state, &mut host, &src, &make_cmd(&["aero", "config"], vec![])).unwrap();
        assert!(cfg.contains("burner_max=500"));
        assert!(cfg.contains("vent_max=5000"));
        assert!(cfg.contains("swivel=96RPM"));

        let list = run_command(&state, &mut host, &src, &make_cmd(&["aero", "list"], vec![])).unwrap();
        assert!(list.contains("No virtual contraptions"));

        assert!(run_command(&state, &mut host, &src, &make_cmd(&["other"], vec![])).is_none());
    }

    #[test]
    fn sensor_blocks_and_virtual_contraption_tick_cleanly() {
        let state = State::default();
        let mut host = FakeHost::new();
        let dim = "minecraft:overworld";

        let vel = state
            .handle_block_interact(&mut host, 1, dim, [0, 80, 0], "simulated:velocity_sensor", "", false)
            .unwrap();
        assert!(vel.contains("Velocity Sensor"));

        let gim = state
            .handle_block_interact(&mut host, 1, dim, [1, 80, 0], "simulated:gimbal_sensor", "", false)
            .unwrap();
        assert!(gim.contains("tilt=15deg"));

        let acc = state
            .handle_block_interact(&mut host, 1, dim, [2, 80, 0], "simulated:redstone_accumulator", "", false)
            .unwrap();
        assert!(acc.contains("Redstone Accumulator"));

        let ind = state
            .handle_block_interact(&mut host, 1, dim, [3, 80, 0], "simulated:redstone_inductor", "", false)
            .unwrap();
        assert!(ind.contains("Redstone Inductor"));

        let asm = state
            .handle_block_interact(&mut host, 1, dim, [4, 80, 0], "simulated:physics_assembler", "", false)
            .unwrap();
        assert!(asm.contains("Contraption #"));

        // Inject a positive-lift virtual contraption and step 20 ticks to confirm ascent.
        {
            let mut list = lock(&state.contraptions);
            list.push(VirtualContraption {
                id: 99,
                dimension: dim.to_string(),
                anchor: [10, 70, 10],
                block_count: 8,
                levitite_blocks: 4,
                burner_gas: 500,
                steam_gas: 0,
                propeller_thrust: 60.0,
                flight: rules::FlightState::new([10.0, 70.0, 10.0], 5.0, 0.3),
            });
        }
        state.tick_server(20);
        let list = lock(&state.contraptions);
        let vc = list.iter().find(|c| c.id == 99).unwrap();
        assert!(vc.flight.pos[1] > 70.0);
        assert!(vc.flight.pos[0] > 10.0);
        drop(list);

        // Optical & laser sensors cycle signal outputs on tick
        let _ = state.handle_block_interact(&mut host, 1, dim, [6, 80, 0], "simulated:optical_sensor", "", false);
        let _ = state.handle_block_interact(&mut host, 1, dim, [7, 80, 0], "simulated:laser_sensor", "", false);
        state.tick_server(0);
        assert_eq!(state.signal_at(dim, [6, 80, 0]), 15);
        assert_eq!(state.signal_at(dim, [7, 80, 0]), 15);

        // Verify navigation table waypoint is honored by /aero nav for that player
        let nav_msg = state
            .handle_block_interact(&mut host, 42, dim, [100, 64, 0], "simulated:navigation_table", "", false)
            .unwrap();
        assert!(nav_msg.contains("(100, 64, 0)"));
        assert_eq!(*lock(&state.waypoints).get(&42).unwrap(), [100, 64, 0]);

        // Verify newly wired interactive blocks execute pure-Rust math cleanly.
        let gs = state
            .handle_block_interact(&mut host, 1, dim, [8, 80, 0], "simulated:directional_gearshift", "", false)
            .unwrap();
        assert!(gs.contains("NEUTRAL"));
        let gs2 = state
            .handle_block_interact(&mut host, 1, dim, [8, 80, 0], "simulated:directional_gearshift", "", false)
            .unwrap();
        assert!(gs2.contains("FORWARD"));
        let at = state
            .handle_block_interact(&mut host, 1, dim, [9, 80, 0], "simulated:analog_transmission", "", false)
            .unwrap();
        assert!(at.contains("redstone 3"));
        let ts = state
            .handle_block_interact(&mut host, 1, dim, [10, 80, 0], "simulated:torsion_spring", "", false)
            .unwrap();
        assert!(ts.contains("angle=15deg"));
        let rc = state
            .handle_block_interact(&mut host, 1, dim, [11, 80, 0], "simulated:rope_connector", "", false)
            .unwrap();
        assert!(rc.contains("Taut"));
        let rw = state
            .handle_block_interact(&mut host, 1, dim, [12, 80, 0], "offroad:rockcutting_wheel", "", false)
            .unwrap();
        assert!(rw.contains("traction=1.35"));
        let lev = state
            .handle_block_interact(&mut host, 1, dim, [13, 80, 0], "aeronautics:levitite", "", false)
            .unwrap();
        assert!(lev.contains("lift=10.0/blk"));
        let pe = state
            .handle_block_interact(&mut host, 1, dim, [14, 80, 0], "simulated:red_portable_engine", "", false)
            .unwrap();
        assert!(pe.contains("IDLE"));
        let pe2 = state
            .handle_block_interact(&mut host, 1, dim, [14, 80, 0], "simulated:red_portable_engine", "", false)
            .unwrap();
        assert!(pe2.contains("RUNNING"));
        let env = state
            .handle_block_interact(&mut host, 1, dim, [15, 80, 0], "aeronautics:white_envelope", "", false)
            .unwrap();
        assert!(env.contains("cavity below"));
    }
}
