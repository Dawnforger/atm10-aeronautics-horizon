//! Horizon port of Create Bits 'n' Bobs (`bits_n_bobs`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types); Horizon `Hooks`,
//! `BlockPart`s, and `/bitsnbobs` commands live here.

pub mod rules;
mod game;

use mod_api::*;
use rules::{
    angular_mass_tier, chains_required_for_length, configured_max_angular_velocity,
    format_angular_mass, rpm_to_deg_per_tick, BnbConfig, ChairState, Facing, FlywheelState,
    HeadlampAlignment, HeadlampMask, LightState, ThrottleLeverState, COMMAND_ROOT,
    CREATE_MAX_ROTATION_SPEED, DYE_COLORS, MOD_ID, STONE_FAMILIES, TOTAL_BLOCK_COUNT,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

type BlockKeyPos = (String, [i32; 3]);

/// Command usages registered under `/bitsnbobs`.
pub const COMMANDS: &[&str] = &[
    "bitsnbobs status",
    "bitsnbobs config",
    "bitsnbobs flywheel <mass:number> <rpm:number>",
    "bitsnbobs chain_cost <length:number>",
    "bitsnbobs peek",
];

/// Shared mod runtime state across hooks and block parts.
#[derive(Default)]
pub struct State {
    pub config: BnbConfig,
    pub lights: Mutex<HashMap<BlockKeyPos, LightState>>,
    pub levers: Mutex<HashMap<BlockKeyPos, ThrottleLeverState>>,
    pub headlamps: Mutex<HashMap<BlockKeyPos, HeadlampMask>>,
    pub flywheels: Mutex<HashMap<BlockKeyPos, FlywheelState>>,
    pub chairs: Mutex<HashMap<BlockKeyPos, ChairState>>,
}

/// Execute a `/bitsnbobs ...` command from its literal path and numeric arguments.
pub fn execute_command(state: &State, words: &[&str], args: &[(&str, f64)]) -> Option<String> {
    if words.first() != Some(&COMMAND_ROOT) {
        return None;
    }
    let arg_f64 = |name: &str, default: f64| -> f64 {
        args.iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| *v)
            .unwrap_or(default)
    };
    let sub = words.get(1).copied().unwrap_or("status");
    match sub {
        "status" => {
            let lights = game::lock(&state.lights).len();
            let levers = game::lock(&state.levers).len();
            let headlamps = game::lock(&state.headlamps).len();
            let flywheels = game::lock(&state.flywheels).len();
            Some(format!(
                "[bits_n_bobs] {TOTAL_BLOCK_COUNT} blocks ({} stone families, {} dye colors) | active: lights={lights} levers={levers} headlamps={headlamps} flywheels={flywheels}",
                STONE_FAMILIES.len(),
                DYE_COLORS.len()
            ))
        }
        "config" => {
            let c = &state.config;
            Some(format!(
                "[bits_n_bobs] flywheel_storage={} storage_factor={} transfer_per_mass={} max_rpm_factor={} chain_cost_factor={} headlamp_cc_range={} max_bounds={} max_nodes={} suppress_wooden_cogs={}",
                c.flywheel_storage_capacity,
                c.flywheel_storage_factor,
                c.flywheel_transfer_capacity_per_angular_mass,
                c.flywheel_max_rpm_factor,
                c.cogwheel_chain_drive_cost_factor,
                c.headlamp_cc_block_range,
                c.cogwheel_max_bounds,
                c.cogwheel_max_node_count,
                c.suppress_external_wooden_cogwheels
            ))
        }
        "flywheel" => {
            let mass = arg_f64("mass", 10.0).max(0.0) as f32;
            let rpm = arg_f64("rpm", 64.0).max(0.0) as f32;
            let fw = FlywheelState {
                angular_mass: mass,
                angular_velocity: rpm_to_deg_per_tick(rpm),
                ..Default::default()
            };
            let max_w = configured_max_angular_velocity(&state.config, CREATE_MAX_ROTATION_SPEED);
            Some(format!(
                "[bits_n_bobs] flywheel mass={} ({}) rpm={rpm:.1} stored={:.1} SU max_stored={:.1} SU transfer_cap={:.1} SU/t max_w={max_w:.1} deg/t",
                format_angular_mass(fw.angular_mass),
                angular_mass_tier(fw.angular_mass),
                fw.stored_stress_ticks(&state.config),
                fw.max_stored_stress_ticks(&state.config, CREATE_MAX_ROTATION_SPEED),
                fw.max_transfer_capacity(&state.config),
            ))
        }
        "chain_cost" => {
            let len = arg_f64("length", 10.0).max(0.0);
            let cost = chains_required_for_length(
                len,
                state.config.cogwheel_chain_drive_cost_factor,
                1.0,
                false,
            );
            Some(format!(
                "[bits_n_bobs] chain_cost length={len:.2} factor={} => {cost} chain(s)",
                state.config.cogwheel_chain_drive_cost_factor
            ))
        }
        "peek" => Some(
            "[bits_n_bobs] cogwheel chain peek requires Create's kinetic network (unavailable standalone on Horizon 0342a42)."
                .to_string(),
        ),
        other => Some(format!(
            "[bits_n_bobs] unknown subcommand '{other}'. Use: status | config | flywheel <mass> <rpm> | chain_cost <length> | peek"
        )),
    }
}

/// Execute a `/bitsnbobs ...` parsed command invocation against `state`.
pub fn run_command(state: &State, command: &CommandInvocation) -> Option<String> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    let args: Vec<(&str, f64)> = command
        .arguments
        .iter()
        .filter_map(|a| {
            let v = match &a.value {
                CommandArgumentValue::Number(v) => *v,
                CommandArgumentValue::Integer(v) => f64::from(*v),
                CommandArgumentValue::Long(v) => *v as f64,
                _ => return None,
            };
            Some((a.name.as_str(), v))
        })
        .collect();
    execute_command(state, &words, &args)
}

/// Block part for `bits_n_bobs:brass_lamp` and `bits_n_bobs:lightbulb`.
struct LightPart {
    state: Arc<State>,
    block_id: &'static str,
    supports_cage: bool,
}

#[mod_api::horizon_part]
impl BlockPart for LightPart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let key = (game::dim_key(event.click.dimension), event.click.pos);
        let existing_forced =
            game::get_block_prop(host, event.click.dimension, event.click.pos, "forced_on")
                .map(|v| v == "true");
        let existing_power =
            game::get_block_prop(host, event.click.dimension, event.click.pos, "power")
                .map(|v| rules::parse_power_prop(&v));
        let (forced, light) = {
            let mut map = game::lock(&self.state.lights);
            let entry = map.entry(key).or_default();
            if let Some(f) = existing_forced {
                entry.forced_on = f;
            }
            if let Some(p) = existing_power {
                entry.set_power(p);
            }
            let forced = entry.toggle_forced_on();
            (forced, entry.effective_light_level())
        };
        let _ = game::set_block_prop(
            host,
            event.click.dimension,
            event.click.pos,
            self.block_id,
            "forced_on",
            if forced { "true" } else { "false" },
        );
        game::tell(
            host,
            event.click.player,
            format!(
                "[bits_n_bobs] {} always-on={} (light={light})",
                self.block_id.strip_prefix("bits_n_bobs:").unwrap_or(self.block_id),
                forced
            ),
        );
        Some(InteractionResult::Success)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        if !self.supports_cage {
            return None;
        }
        let stack = event.click.stack?;
        let held = game::item_id(&*host, stack);
        if !matches!(held.as_str(), "create:wrench" | "minecraft:iron_ingot" | "minecraft:stick") {
            return None;
        }
        let key = (game::dim_key(event.click.dimension), event.click.pos);
        let existing_cage =
            game::get_block_prop(host, event.click.dimension, event.click.pos, "cage")
                .map(|v| v == "true");
        let caged = {
            let mut map = game::lock(&self.state.lights);
            let entry = map.entry(key).or_default();
            if let Some(c) = existing_cage {
                entry.caged = c;
            }
            entry.toggle_cage()
        };
        let _ = game::set_block_prop(
            host,
            event.click.dimension,
            event.click.pos,
            self.block_id,
            "cage",
            if caged { "true" } else { "false" },
        );
        game::tell(
            host,
            event.click.player,
            format!("[bits_n_bobs] lightbulb cage={caged}"),
        );
        Some(InteractionResult::Success)
    }

    fn light_emission(&self, host: &dyn Host, event: &mut LightEmissionEvent) -> Option<u8> {
        if let Some(state_str) = host.block_state_string(event.state) {
            if let Some(level) = rules::effective_light_from_state_str(&state_str) {
                return Some(level);
            }
        }
        let key = (game::dim_key(event.dimension), [event.pos.x, event.pos.y, event.pos.z]);
        let map = game::lock(&self.state.lights);
        map.get(&key).map(|l| l.effective_light_level())
    }
}

/// Block part for `bits_n_bobs:throttle_lever`.
struct ThrottleLeverPart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for ThrottleLeverPart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let key = (game::dim_key(event.click.dimension), event.click.pos);
        let power = {
            let mut map = game::lock(&self.0.levers);
            map.entry(key).or_default().cycle_notch()
        };
        game::tell(
            host,
            event.click.player,
            format!("[bits_n_bobs] throttle lever power={power}/15"),
        );
        Some(InteractionResult::Success)
    }

    fn is_signal_source(&self, _level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, _level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let key = (game::dim_key(event.dimension), [event.pos.x, event.pos.y, event.pos.z]);
        let map = game::lock(&self.0.levers);
        if let Some(lever) = map.get(&key) {
            event.signal = i32::from(lever.power);
        }
    }
}

/// Block part for `bits_n_bobs:flywheel_bearing`.
struct FlywheelPart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for FlywheelPart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let key = (game::dim_key(event.click.dimension), event.click.pos);
        let (mass_str, tier, stored, cap, max_stored) = {
            let mut map = game::lock(&self.0.flywheels);
            let fw = map.entry(key).or_default();
            (
                format_angular_mass(fw.angular_mass),
                angular_mass_tier(fw.angular_mass),
                fw.stored_stress_ticks(&self.0.config),
                fw.max_transfer_capacity(&self.0.config),
                fw.max_stored_stress_ticks(&self.0.config, CREATE_MAX_ROTATION_SPEED),
            )
        };
        game::tell(
            host,
            event.click.player,
            format!(
                "[bits_n_bobs] flywheel mass={mass_str} ({tier}) stored={stored:.1}/{max_stored:.1} SU cap={cap:.1} SU/t (storage_enabled={})",
                self.0.config.flywheel_storage_capacity
            ),
        );
        Some(InteractionResult::Success)
    }
}

/// Block part for `bits_n_bobs:headlamp`.
struct HeadlampPart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for HeadlampPart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let key = (game::dim_key(event.click.dimension), event.click.pos);
        let hx = (event.click.hit.point[0] - f64::from(event.click.pos[0])).clamp(0.0, 1.0);
        let hy = (event.click.hit.point[1] - f64::from(event.click.pos[1])).clamp(0.0, 1.0);
        let ax = HeadlampAlignment::from_offset(hx).bit_index();
        let ay = HeadlampAlignment::from_offset(hy).bit_index();
        let (on, mask_val, active) = {
            let mut map = game::lock(&self.0.headlamps);
            let mask = map.entry(key).or_default();
            let on = mask.toggle(ax, ay);
            (on, mask.0, mask.active_count())
        };
        game::tell(
            host,
            event.click.player,
            format!("[bits_n_bobs] headlamp ({ax},{ay})={on} active={active}/4 mask=0b{mask_val:04b}"),
        );
        Some(InteractionResult::Success)
    }
}

/// Block part for all 16 dyed `bits_n_bobs:*_chair` blocks.
struct ChairPart {
    state: Arc<State>,
    block_id: String,
}

#[mod_api::horizon_part]
impl BlockPart for ChairPart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let key = (game::dim_key(event.click.dimension), event.click.pos);
        let existing_flat = game::get_block_prop(
            host,
            event.click.dimension,
            event.click.pos,
            "forced_back_flat",
        )
        .map(|v| v == "true");
        let flat = {
            let mut map = game::lock(&self.state.chairs);
            let chair = map
                .entry(key)
                .or_insert_with(|| ChairState::new(Facing::North));
            if let Some(f) = existing_flat {
                chair.forced_back_flat = f;
            }
            chair.toggle_forced_back_flat()
        };
        let val = if flat { "true" } else { "false" };
        let _ = game::set_block_prop(
            host,
            event.click.dimension,
            event.click.pos,
            &self.block_id,
            "forced_back_flat",
            val,
        );
        let _ = game::set_block_prop(
            host,
            event.click.dimension,
            event.click.pos,
            &self.block_id,
            "back_flat",
            val,
        );
        game::tell(
            host,
            event.click.player,
            format!(
                "[bits_n_bobs] {} forced_back_flat={flat}",
                self.block_id.strip_prefix("bits_n_bobs:").unwrap_or(&self.block_id)
            ),
        );
        Some(InteractionResult::Success)
    }
}

/// Root Horizon mod struct for Create Bits 'n' Bobs.
#[derive(Default)]
pub struct BitsNBobs {
    state: Arc<State>,
}

#[mod_api::horizon_mod]
impl Hooks for BitsNBobs {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let brass_lamp = r.block_key("bits_n_bobs:brass_lamp");
        r.block_part(
            brass_lamp,
            LightPart {
                state: self.state.clone(),
                block_id: "bits_n_bobs:brass_lamp",
                supports_cage: false,
            },
        );

        let lightbulb = r.block_key("bits_n_bobs:lightbulb");
        r.block_part(
            lightbulb,
            LightPart {
                state: self.state.clone(),
                block_id: "bits_n_bobs:lightbulb",
                supports_cage: true,
            },
        );

        let throttle = r.block_key("bits_n_bobs:throttle_lever");
        r.block_part(throttle, ThrottleLeverPart(self.state.clone()));

        let flywheel = r.block_key("bits_n_bobs:flywheel_bearing");
        r.block_part(flywheel, FlywheelPart(self.state.clone()));

        let headlamp = r.block_key("bits_n_bobs:headlamp");
        r.block_part(headlamp, HeadlampPart(self.state.clone()));

        for color in DYE_COLORS {
            let block_id = format!("{MOD_ID}:{color}_chair");
            let key = r.block_key(&block_id);
            r.block_part(
                key,
                ChairPart {
                    state: self.state.clone(),
                    block_id,
                },
            );
        }
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        for usage in COMMANDS {
            event.commands.push(Command::new(*usage));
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

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(MOD_ID, Box::new(BitsNBobs::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(MOD_ID));
        });
    }

    #[test]
    fn command_handlers_produce_expected_output() {
        let state = State::default();
        let status = execute_command(&state, &["bitsnbobs", "status"], &[]).unwrap();
        assert!(status.contains("148 blocks"));
        assert!(status.contains("14 stone families"));
        assert!(status.contains("16 dye colors"));

        let cfg = execute_command(&state, &["bitsnbobs", "config"], &[]).unwrap();
        assert!(cfg.contains("flywheel_storage=false"));
        assert!(cfg.contains("max_rpm_factor=0.25"));
        assert!(cfg.contains("headlamp_cc_range=32"));

        let fw = execute_command(&state, &["bitsnbobs", "flywheel"], &[("mass", 10.0), ("rpm", 64.0)]).unwrap();
        assert!(fw.contains("10.0 cg·m²"));
        assert!(fw.contains("(light)"));
        assert!(fw.contains("transfer_cap=50.0 SU/t"));

        let cost = execute_command(&state, &["bitsnbobs", "chain_cost"], &[("length", 25.0)]).unwrap();
        assert!(cost.contains("=> 5 chain(s)"));

        let peek = execute_command(&state, &["bitsnbobs", "peek"], &[]).unwrap();
        assert!(peek.contains("Create's kinetic network"));

        assert!(execute_command(&state, &["say"], &[]).is_none());
    }

    #[test]
    fn register_commands_pushes_all_subcommands() {
        let mod_inst = BitsNBobs::default();
        let mut host = FakeHost::new();
        let mut commands = Vec::new();
        let mut event = RegisterCommandsEvent {
            commands: &mut commands,
        };
        mod_inst.register_commands(&mut host, &mut event);
        assert_eq!(commands.len(), COMMANDS.len());
        // Verify every placeholder uses `<name:kind>` format.
        for usage in COMMANDS {
            for tok in usage.split_whitespace() {
                if tok.starts_with('<') {
                    assert!(tok.ends_with('>'), "unclosed placeholder in {usage}");
                    assert!(tok.contains(':'), "placeholder missing :kind in {usage}");
                }
            }
        }
    }

    #[test]
    fn command_handlers_clamp_negative_and_report_unknown() {
        let state = State::default();
        let fw = execute_command(&state, &["bitsnbobs", "flywheel"], &[("mass", -5.0), ("rpm", -10.0)]).unwrap();
        assert!(fw.contains("0 cg·m²"));
        assert!(fw.contains("rpm=0.0"));

        let cost = execute_command(&state, &["bitsnbobs", "chain_cost"], &[("length", -20.0)]).unwrap();
        assert!(cost.contains("length=0.00"));
        assert!(cost.contains("=> 1 chain(s)"));

        let unk = execute_command(&state, &["bitsnbobs", "bogus"], &[]).unwrap();
        assert!(unk.contains("unknown subcommand 'bogus'"));
    }

    #[test]
    fn run_command_parses_typed_arguments() {
        let state = State::default();
        let dim = DimensionKey::OVERWORLD;
        let inv = CommandInvocation::new(
            vec!["bitsnbobs".to_string(), "flywheel".to_string()],
            vec![
                CommandArgument::new("mass".to_string(), CommandArgumentValue::Integer(10)),
                CommandArgument::new("rpm".to_string(), CommandArgumentValue::Number(64.0)),
            ],
            dim,
            [0.0, 100.0, 0.0],
        );
        let out = run_command(&state, &inv).unwrap();
        assert!(out.contains("transfer_cap=50.0 SU/t"));

        let inv_cost = CommandInvocation::new(
            vec!["bitsnbobs".to_string(), "chain_cost".to_string()],
            vec![CommandArgument::new("length".to_string(), CommandArgumentValue::Long(25))],
            dim,
            [0.0, 100.0, 0.0],
        );
        let out_cost = run_command(&state, &inv_cost).unwrap();
        assert!(out_cost.contains("=> 5 chain(s)"));
    }

    #[test]
    fn light_and_chair_state_helpers_preserve_properties() {
        let bulb = "bits_n_bobs:lightbulb[cage=false,facing=up,forced_on=false,power=7]";
        let forced = rules::replace_block_state_prop(bulb, "forced_on", "true").unwrap();
        assert_eq!(
            forced,
            "bits_n_bobs:lightbulb[cage=false,facing=up,forced_on=true,power=7]"
        );
        assert_eq!(rules::effective_light_from_state_str(bulb), Some(7));
        assert_eq!(rules::effective_light_from_state_str(&forced), Some(15));
    }

    #[test]
    fn state_maps_track_light_lever_headlamp_and_chair() {
        let state = State::default();
        let key = ("minecraft:overworld".to_string(), [0, 64, 0]);

        {
            let mut lights = game::lock(&state.lights);
            let l = lights.entry(key.clone()).or_default();
            assert_eq!(l.effective_light_level(), 0);
            l.toggle_forced_on();
            assert_eq!(l.effective_light_level(), 15);
            l.toggle_cage();
            assert!(l.caged);
        }

        {
            let mut levers = game::lock(&state.levers);
            let lv = levers.entry(key.clone()).or_default();
            assert_eq!(lv.cycle_notch(), 5);
            assert_eq!(lv.cycle_notch(), 10);
            assert_eq!(lv.cycle_notch(), 15);
        }

        {
            let mut lamps = game::lock(&state.headlamps);
            let mask = lamps.entry(key.clone()).or_default();
            assert!(!mask.toggle(0, 1));
            assert_eq!(mask.active_count(), 3);
        }

        {
            let mut chairs = game::lock(&state.chairs);
            let ch = chairs
                .entry(key)
                .or_insert_with(|| ChairState::new(Facing::North));
            assert!(ch.toggle_forced_back_flat());
            assert!(ch.back_flat);
        }
    }
}
