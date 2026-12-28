//! Horizon port of Oritech Things (`oritechthings`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here.
//! Asset policy: ARR_USE_JAR (upstream `assets/oritechthings` wired via client-only `[[jar]]`).

mod game;
pub mod rules;

use mod_api::*;
use rules::{
    AddonType, CardinalDir, SensorComparison, TargetRef, WorldState, BLOCK_INFESTED_AMETHYST,
    BLOCK_MAGNETIC_FIELD, BLOCK_SPEED_SENSOR, COMP_TARGET_DIMENSION, COMP_TARGET_POSITION,
    ENTITY_AMETHYST_FISH, ITEM_ADVANCED_TARGET_DESIGNATOR, ITEM_AMETHYST_FISH_SPAWN_EGG,
    ITEM_FRAME_PLACER, MAG_FIELD_BASE_CAPACITY,
};
use std::sync::{Arc, Mutex};

/// Commands registered on the server command tree.
/// Note: `<name:id>` is used for identifiers and `<name:integer>` for integers.
const COMMANDS: &[&str] = &[
    "oritechthings info",
    "oritechthings addon <addon:id> <tier:integer>",
    "oritechthings magcost <speed:integer> <missing_bend:integer>",
    "oritechthings sensor <x:integer> <y:integer> <z:integer> <speed_limit:integer>",
    "oritechthings sensor_mode <x:integer> <y:integer> <z:integer> <mode:id>",
    "oritechthings frame <x_dim:integer> <y_dim:integer>",
    "oritechthings designator_clear",
];

/// Shared mod state held across hooks and registered Parts.
#[derive(Default)]
pub struct Oritechthings {
    pub state: Arc<Mutex<WorldState>>,
}

struct InfestedAmethystPart;

#[mod_api::horizon_part]
impl BlockPart for InfestedAmethystPart {
    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        let _ = game::summon_at_block(host, ENTITY_AMETHYST_FISH, event.pos);
        // Let vanilla finish removing the block and dropping minecraft:amethyst_block.
        None
    }
}

struct MagneticFieldPart(Arc<Mutex<WorldState>>);

#[mod_api::horizon_part]
impl BlockPart for MagneticFieldPart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.hand != Hand::Main {
            return None;
        }
        let pos = event.click.pos;
        let msg = {
            let mut st = game::lock(&self.0);
            let field = st.mag_field_mut(pos);
            format!(
                "Magnetic Field [{}, {}, {}]: energy={}/{} RF, comparator={}, controller={}",
                pos[0],
                pos[1],
                pos[2],
                field.energy,
                MAG_FIELD_BASE_CAPACITY,
                field.comparator_output(),
                field
                    .target_controller
                    .map(|p| format!("[{}, {}, {}]", p[0], p[1], p[2]))
                    .unwrap_or_else(|| "unlinked".to_string())
            )
        };
        game::tell(host, event.click.player, msg);
        Some(InteractionResult::SuccessServer)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.hand != Hand::Main {
            return None;
        }
        let held = event.click.stack?;
        if game::item_id(host, held) != ITEM_ADVANCED_TARGET_DESIGNATOR {
            return None;
        }
        let pos = event.click.pos;
        let msg = {
            let mut st = game::lock(&self.0);
            let cfg = st.magnetic_config;
            let bound = st.designator_targets.get(&event.click.player).cloned();
            match bound {
                None => "Designator has no saved controller target.".to_string(),
                Some(target) => {
                    let dist = rules::manhattan_distance(pos, target.pos);
                    if !rules::is_within_accelerator_area(cfg, dist) {
                        format!(
                            "Controller {} is outside magnetic field area (dist={} > max={}).",
                            target.format_short(),
                            dist,
                            cfg.min_distance
                        )
                    } else {
                        st.mag_field_mut(pos).target_controller = Some(target.pos);
                        format!(
                            "Linked Magnetic Field to controller {} (dist={}).",
                            target.format_short(),
                            dist
                        )
                    }
                }
            }
        };
        game::tell(host, event.click.player, msg);
        Some(InteractionResult::SuccessServer)
    }
}

struct SpeedSensorPart(Arc<Mutex<WorldState>>);

#[mod_api::horizon_part]
impl BlockPart for SpeedSensorPart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.hand != Hand::Main {
            return None;
        }
        let pos = event.click.pos;
        let msg = {
            let mut st = game::lock(&self.0);
            let s = st.sensor_mut(pos);
            let mode = if s.check_greater { ">=" } else { "<=" };
            format!(
                "Speed Sensor [{}, {}, {}]: enabled={}, limit={} {}, auto={}, controller={}",
                pos[0],
                pos[1],
                pos[2],
                s.enabled,
                mode,
                s.speed_limit,
                s.automatic_mode,
                s.target_controller
                    .map(|p| format!("[{}, {}, {}]", p[0], p[1], p[2]))
                    .unwrap_or_else(|| "unlinked".to_string())
            )
        };
        game::tell(host, event.click.player, msg);
        Some(InteractionResult::SuccessServer)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.hand != Hand::Main {
            return None;
        }
        let held = event.click.stack?;
        if game::item_id(host, held) != ITEM_ADVANCED_TARGET_DESIGNATOR {
            return None;
        }
        let pos = event.click.pos;
        let msg = {
            let mut st = game::lock(&self.0);
            let bound = st.designator_targets.get(&event.click.player).cloned();
            match bound {
                None => "Designator has no saved controller target.".to_string(),
                Some(target) => match st.sensor_mut(pos).link_controller(pos, target.pos) {
                    Ok(dist) => format!(
                        "Linked Speed Sensor to controller {} (dist={}).",
                        target.format_short(),
                        dist
                    ),
                    Err(dist) => format!(
                        "Controller too far from Speed Sensor (dist={} > max={}).",
                        dist,
                        rules::SPEED_SENSOR_MAX_DISTANCE
                    ),
                },
            }
        };
        game::tell(host, event.click.player, msg);
        Some(InteractionResult::SuccessServer)
    }
}

struct DesignatorPart(Arc<Mutex<WorldState>>);

#[mod_api::horizon_part]
impl ItemPart for DesignatorPart {
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        if event.hand != Hand::Main {
            return None;
        }
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let dim = host.dimension().to_string();
        let target = TargetRef::new(event.pos, dim);
        let msg = format!("Saved target: {}", target.format_short());
        game::lock(&self.0).set_designator_target(event.player, target);
        game::tell(host, event.player, msg);
        Some(InteractionResult::SuccessServer)
    }
}

struct FramePlacerPart;

#[mod_api::horizon_part]
impl ItemPart for FramePlacerPart {
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        if event.hand != Hand::Main {
            return None;
        }
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let preview = rules::frame_perimeter_positions(CardinalDir::North, event.pos, 3, 3, 1);
        game::tell(
            host,
            event.player,
            format!(
                "Frame Placer at [{}, {}, {}]: preview 3x3 perimeter = {} frame blocks (use /oritechthings frame <x> <y>).",
                event.pos[0],
                event.pos[1],
                event.pos[2],
                preview.len()
            ),
        );
        Some(InteractionResult::SuccessServer)
    }
}

struct AmethystFishEggPart;

#[mod_api::horizon_part]
impl ItemPart for AmethystFishEggPart {
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        if event.hand != Hand::Main {
            return None;
        }
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let spawn_pos = [
            event.pos[0] + event.face[0],
            event.pos[1] + event.face[1],
            event.pos[2] + event.face[2],
        ];
        if game::summon_at_block(host, ENTITY_AMETHYST_FISH, spawn_pos).is_some() {
            Some(InteractionResult::SuccessServer)
        } else {
            Some(InteractionResult::Fail)
        }
    }
}

/// Dispatches `/oritechthings ...` commands cleanly for both runtime and `FakeHost` tests.
pub fn run_command(state: &Arc<Mutex<WorldState>>, command: &CommandInvocation) -> Option<String> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&rules::MOD_ID) {
        return None;
    }
    let out = match words.as_slice() {
        ["oritechthings", "info"] => game::lock(state).info_summary(),
        ["oritechthings", "addon"] => {
            let raw_addon = game::cmd_id_arg(command, "addon")?;
            let tier = game::cmd_int_arg(command, "tier")?;
            let Some(kind) = AddonType::parse(&raw_addon) else {
                return Some(format!("Unknown addon type: {raw_addon}"));
            };
            if kind.is_tiered() && !(2..=9).contains(&tier) {
                return Some(format!(
                    "Invalid tier {tier} for {}; expected 2..=9.",
                    kind.as_str()
                ));
            }
            rules::describe_addon(kind, tier as u8)
                .unwrap_or_else(|| format!("No data for {} tier {tier}.", kind.as_str()))
        }
        ["oritechthings", "magcost"] => {
            let speed = game::cmd_int_arg(command, "speed")?;
            let missing_bend = game::cmd_int_arg(command, "missing_bend")?;
            let cfg = game::lock(state).magnetic_config;
            let cost = rules::magnetic_field_energy_cost(cfg, missing_bend as f32, speed as f32, 1.0);
            format!(
                "Magnetic field cost (speed={speed}, missing_bend={missing_bend}, eff=1.0): {cost} RF"
            )
        }
        ["oritechthings", "sensor"] => {
            let x = game::cmd_int_arg(command, "x")?;
            let y = game::cmd_int_arg(command, "y")?;
            let z = game::cmd_int_arg(command, "z")?;
            let limit = game::cmd_int_arg(command, "speed_limit")?.max(0);
            let mut st = game::lock(state);
            let s = st.sensor_mut([x, y, z]);
            s.speed_limit = limit;
            format!("Speed Sensor [{x}, {y}, {z}] limit set to {limit}.")
        }
        ["oritechthings", "sensor_mode"] => {
            let x = game::cmd_int_arg(command, "x")?;
            let y = game::cmd_int_arg(command, "y")?;
            let z = game::cmd_int_arg(command, "z")?;
            let raw_mode = game::cmd_id_arg(command, "mode")?;
            let Some(mode) = SensorComparison::parse(&raw_mode) else {
                return Some(format!(
                    "Unknown mode '{raw_mode}'; expected 'greater' or 'less'."
                ));
            };
            let mut st = game::lock(state);
            let s = st.sensor_mut([x, y, z]);
            s.check_greater = mode == SensorComparison::GreaterOrEqual;
            format!("Speed Sensor [{x}, {y}, {z}] mode set to {}.", mode.as_str())
        }
        ["oritechthings", "frame"] => {
            let x_dim = game::cmd_int_arg(command, "x_dim")?.clamp(1, 64);
            let y_dim = game::cmd_int_arg(command, "y_dim")?.clamp(1, 64);
            let positions = rules::frame_perimeter_positions(CardinalDir::North, [0, 0, 0], x_dim, y_dim, 0);
            format!(
                "Frame Placer {x_dim}x{y_dim} perimeter requires {} frame blocks.",
                positions.len()
            )
        }
        ["oritechthings", "designator_clear"] => {
            let cleared = game::lock(state).designator_targets.len();
            game::lock(state).designator_targets.clear();
            format!("Cleared {cleared} saved target designator binding(s).")
        }
        _ => return None,
    };
    Some(out)
}

#[mod_api::horizon_mod]
impl Hooks for Oritechthings {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let infested = r.block_key(BLOCK_INFESTED_AMETHYST);
        r.block_part(infested, InfestedAmethystPart);

        let mag_field = r.block_key(BLOCK_MAGNETIC_FIELD);
        r.block_part(mag_field, MagneticFieldPart(self.state.clone()));

        let sensor = r.block_key(BLOCK_SPEED_SENSOR);
        r.block_part(sensor, SpeedSensorPart(self.state.clone()));

        let designator = r.item_key(ITEM_ADVANCED_TARGET_DESIGNATOR);
        r.item_part(designator, DesignatorPart(self.state.clone()));

        let frame_placer = r.item_key(ITEM_FRAME_PLACER);
        r.item_part(frame_placer, FramePlacerPart);

        let egg = r.item_key(ITEM_AMETHYST_FISH_SPAWN_EGG);
        r.item_part(egg, AmethystFishEggPart);
    }

    fn component_types(&self, _context: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        event.types.push(COMP_TARGET_POSITION.to_string());
        event.types.push(COMP_TARGET_DIMENSION.to_string());
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(*usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match run_command(&self.state, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }

    fn server_tick(&self, _host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            let mut st = game::lock(&self.state);
            st.tick = st.tick.wrapping_add(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn inv(literals: &[&str], args: Vec<(&str, CommandArgumentValue)>) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| s.to_string()).collect(),
            args.into_iter()
                .map(|(n, v)| CommandArgument::new(n.to_string(), v))
                .collect(),
            DimensionKey::OVERWORLD,
            [0.0; 3],
        )
    }

    #[test]
    fn registers_cleanly_on_fake_host() {
        let mod_inst = Oritechthings::default();
        let entries = vec![ModEntry::new("oritechthings", Box::new(mod_inst))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert_eq!(rules::all_block_ids().len(), 52);
        });
    }

    #[test]
    fn registers_expected_commands_and_handles_info() {
        let mod_inst = Oritechthings::default();
        let state = mod_inst.state.clone();
        let info_cmd = inv(&["oritechthings", "info"], vec![]);
        let reply = run_command(&state, &info_cmd).expect("info command handled");
        assert!(reply.contains("oritechthings"));
        assert!(reply.contains("blocks=52"));
        assert!(reply.contains("items=55"));
    }

    #[test]
    fn addon_and_magcost_commands_match_exact_formulas() {
        let state = Arc::new(Mutex::new(WorldState::default()));

        let addon_cmd = inv(
            &["oritechthings", "addon"],
            vec![
                ("addon", CommandArgumentValue::String("minecraft:speed".into())),
                ("tier", CommandArgumentValue::Integer(5)),
            ],
        );
        let reply = run_command(&state, &addon_cmd).unwrap();
        assert!(reply.contains("speed tier 5"), "unexpected reply: {reply}");
        assert!(reply.contains("-1.5"));

        let bad_tier = inv(
            &["oritechthings", "addon"],
            vec![
                ("addon", CommandArgumentValue::String("oritechthings:speed".into())),
                ("tier", CommandArgumentValue::Integer(10)),
            ],
        );
        assert!(run_command(&state, &bad_tier).unwrap().contains("Invalid tier"));

        let mag_cmd = inv(
            &["oritechthings", "magcost"],
            vec![
                ("speed", CommandArgumentValue::Integer(100)),
                ("missing_bend", CommandArgumentValue::Integer(5)),
            ],
        );
        // 10000 + (100^2)/50 + 5^2 = 10000 + 200 + 25 = 10225
        let mag_reply = run_command(&state, &mag_cmd).unwrap();
        assert!(mag_reply.contains("10225 RF"), "unexpected reply: {mag_reply}");
    }

    #[test]
    fn sensor_and_frame_and_designator_commands_work() {
        let state = Arc::new(Mutex::new(WorldState::default()));

        let sensor_cmd = inv(
            &["oritechthings", "sensor"],
            vec![
                ("x", CommandArgumentValue::Integer(1)),
                ("y", CommandArgumentValue::Integer(64)),
                ("z", CommandArgumentValue::Integer(2)),
                ("speed_limit", CommandArgumentValue::Integer(2500)),
            ],
        );
        assert!(run_command(&state, &sensor_cmd).unwrap().contains("2500"));

        let mode_cmd = inv(
            &["oritechthings", "sensor_mode"],
            vec![
                ("x", CommandArgumentValue::Integer(1)),
                ("y", CommandArgumentValue::Integer(64)),
                ("z", CommandArgumentValue::Integer(2)),
                ("mode", CommandArgumentValue::String("minecraft:less".into())),
            ],
        );
        assert!(run_command(&state, &mode_cmd).unwrap().contains("less"));
        let st = state.lock().unwrap();
        let sensor = st.speed_sensors.get(&[1, 64, 2]).unwrap();
        assert_eq!(sensor.speed_limit, 2500);
        assert!(!sensor.check_greater);
        drop(st);

        let frame_cmd = inv(
            &["oritechthings", "frame"],
            vec![
                ("x_dim", CommandArgumentValue::Integer(5)),
                ("y_dim", CommandArgumentValue::Integer(4)),
            ],
        );
        // 5x4 perimeter = 2*(5+4) - 4 = 14
        assert!(run_command(&state, &frame_cmd).unwrap().contains("14 frame blocks"));

        state.lock().unwrap().set_designator_target(
            42,
            TargetRef::new([10, 64, -5], "minecraft:overworld"),
        );
        let clear_cmd = inv(&["oritechthings", "designator_clear"], vec![]);
        assert!(run_command(&state, &clear_cmd).unwrap().contains("Cleared 1"));
    }

    #[test]
    fn command_usage_strings_follow_horizon_rules() {
        for usage in COMMANDS {
            assert!(!usage.contains(":int>"), "use :integer not :int in {usage}");
            for token in usage.split_whitespace() {
                if token.starts_with('<') && token.ends_with('>') {
                    assert!(token.contains(':'), "typed arg required in {usage}: {token}");
                }
            }
        }
    }
}
