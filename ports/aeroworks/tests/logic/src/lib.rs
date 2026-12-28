#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn catalog_counts_and_ids_match_jar() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("AeroWorks"));
        assert_eq!(ALL_BLOCKS.len(), 8);
        assert_eq!(CONSOLE_BLOCKS.len(), 4);
        assert_eq!(SocketType::ALL.len(), 12);
        assert_eq!(ALL_MODULES.len(), 34);
        assert_eq!(DYE_COLORS.len(), 16);
        assert_eq!(block_physics_mass(BLOCK_GYROSCOPE), Some(4.0));
        assert_eq!(block_physics_mass(BLOCK_JOYSTICK), Some(0.0));
        assert_eq!(block_physics_mass(BLOCK_MECHANICAL_SERVO), None);
        for &b in ALL_BLOCKS {
            assert!(is_valid_id(b));
            assert!(is_aeroworks_block(b));
        }
        for m in ALL_MODULES {
            assert!(is_valid_id(m.id));
            assert_eq!(lookup_module(m.id), Some(m));
        }
    }

    #[test]
    fn config_defaults_and_clamping() {
        let cfg = AeroworksConfig::default();
        assert_eq!(cfg.gyro_omega_target, 3.0);
        assert_eq!(cfg.gyro_damping_ratio, 0.9);
        assert_eq!(cfg.gyro_authority_per_unit, 5000.0);
        assert_eq!(cfg.gyro_feed_forward_gain, 1.0);
        assert_eq!(cfg.gyro_feed_forward_smoothing, 0.2);
        assert_eq!(cfg.gyro_yaw_damping, 1.0);
        assert_eq!(cfg.gyro_reference_rpm, 256.0);
        assert_eq!(cfg.gyro_stress_impact, 16.0);
        assert_eq!(cfg.servo_stress_impact, 4.0);
        assert_eq!(cfg.stepper_servo_stress_impact, 4.0);
        assert_eq!(cfg.console_pixels_per_step, 30.0);
        assert_eq!(cfg.console_key_repeat_delay_ms, 100);

        let extreme = AeroworksConfig {
            gyro_omega_target: 99.0,
            gyro_damping_ratio: -5.0,
            gyro_authority_per_unit: 1.0,
            gyro_feed_forward_gain: 5.0,
            gyro_feed_forward_smoothing: 0.0,
            gyro_yaw_damping: 500.0,
            gyro_reference_rpm: 0.0,
            gyro_stress_impact: -1.0,
            servo_stress_impact: 9999.0,
            stepper_servo_stress_impact: -2.0,
            console_pixels_per_step: 999.0,
            console_key_repeat_delay_ms: 1,
        }
        .clamped();
        assert_eq!(extreme.gyro_omega_target, 10.0);
        assert_eq!(extreme.gyro_damping_ratio, 0.1);
        assert_eq!(extreme.gyro_authority_per_unit, 100.0);
        assert_eq!(extreme.gyro_feed_forward_gain, 1.0);
        assert_eq!(extreme.gyro_feed_forward_smoothing, 0.01);
        assert_eq!(extreme.gyro_yaw_damping, 20.0);
        assert_eq!(extreme.gyro_reference_rpm, 1.0);
        assert_eq!(extreme.gyro_stress_impact, 0.0);
        assert_eq!(extreme.servo_stress_impact, 1024.0);
        assert_eq!(extreme.stepper_servo_stress_impact, 0.0);
        assert_eq!(extreme.console_pixels_per_step, 500.0);
        assert_eq!(extreme.console_key_repeat_delay_ms, 10);
    }

    #[test]
    fn transform_module_recipes_cover_copper_andesite_and_dyes() {
        assert_eq!(
            transform_module_result("aeroworks:button_module", "minecraft:copper_ingot"),
            Some("aeroworks:copper_button_module")
        );
        assert_eq!(
            transform_module_result("aeroworks:copper_button_module", "create:andesite_alloy"),
            Some("aeroworks:button_module")
        );
        assert_eq!(
            transform_module_result("aeroworks:red_wheel_module", "minecraft:copper_ingot"),
            Some("aeroworks:copper_wheel_module")
        );
        assert_eq!(
            transform_module_result("aeroworks:copper_wheel_module", "minecraft:blue_dye"),
            Some("aeroworks:blue_wheel_module")
        );
        assert_eq!(
            transform_module_result("aeroworks:blue_wheel_module", "minecraft:dried_kelp"),
            Some("aeroworks:wheel_module")
        );
        assert_eq!(transform_module_result("aeroworks:button_module", "minecraft:red_dye"), None);
        assert_eq!(transform_module_result("minecraft:stone", "minecraft:copper_ingot"), None);
        for &dye in DYE_COLORS {
            let item = format!("minecraft:{dye}_dye");
            let expected = format!("aeroworks:{dye}_wheel_module");
            assert_eq!(transform_module_result("aeroworks:wheel_module", &item), Some(expected.as_str()));
        }
        assert_eq!(ALL_MODULES.iter().filter(|m| is_wheel_module(m.id)).count(), 18);
    }

    #[test]
    fn sweep_direction_math_matches_upstream() {
        assert!((SweepDirection::wrap(-10.0) - 350.0).abs() < 1e-4);
        assert!((SweepDirection::wrap(370.0) - 10.0).abs() < 1e-4);
        assert!((SweepDirection::shortest_signed(350.0, 10.0) - 20.0).abs() < 1e-4);
        assert!((SweepDirection::shortest_signed(10.0, 350.0) + 20.0).abs() < 1e-4);
        assert!((SweepDirection::Cw.arc_length(0.0, 90.0) - 90.0).abs() < 1e-4);
        assert!((SweepDirection::Ccw.arc_length(0.0, 90.0) - 270.0).abs() < 1e-4);
        assert!((SweepDirection::Cw.arc_lerp(0.5, 0.0, 90.0) - 45.0).abs() < 1e-4);
        assert!((SweepDirection::Ccw.arc_lerp(0.5, 0.0, 90.0) - 225.0).abs() < 1e-4);
        assert!(SweepDirection::Cw.on_arc(45.0, 0.0, 90.0));
        assert!(!SweepDirection::Cw.on_arc(180.0, 0.0, 90.0));
        assert!(SweepDirection::Ccw.on_arc(180.0, 0.0, 90.0));
    }

    #[test]
    fn mechanical_servo_converges_and_warns_overspeed() {
        let cfg = AeroworksConfig::default();
        let mut s = MechanicalServoState::default();
        s.apply_config(0.0, 90.0, SweepDirection::Cw);
        s.set_redstone_signal(15);
        assert!((s.target - 90.0).abs() < 1e-3);
        s.input_rpm = 128.0;
        assert!(s.over_speed_warning());
        assert!((s.stress_applied(&cfg) - 512.0).abs() < 1e-3);
        for _ in 0..40 {
            s.tick();
        }
        assert!((s.current_angle - 90.0).abs() < 1e-3);
        assert!(!s.moving);
        assert_eq!(s.analog_output(), 15);
        s.input_rpm = 32.0;
        assert!(!s.over_speed_warning());
    }

    #[test]
    fn stepper_servo_sides_hold_and_step() {
        let mut s = StepperServoState::default();
        assert_eq!(s.step_degrees, 15);
        s.set_signals(0, 4);
        assert_eq!(s.signal_side(), SignalSide::Right);
        assert_eq!(s.active_signal_strength(), 4);
        assert!((s.target - 60.0).abs() < 1e-3);

        // Both powered holds the existing target!
        s.set_signals(5, 4);
        assert_eq!(s.signal_side(), SignalSide::Both);
        assert!((s.target - 60.0).abs() < 1e-3);

        // Left side only flips target negative.
        s.set_signals(3, 0);
        assert_eq!(s.signal_side(), SignalSide::Left);
        assert!((s.target + 45.0).abs() < 1e-3);

        s.input_rpm = 60.0;
        for _ in 0..40 {
            s.tick();
        }
        assert!((s.current_angle + 45.0).abs() < 1e-3);
        assert_eq!(s.analog_output(), 3);
    }

    #[test]
    fn gyroscope_controller_gains_clamping_and_fleet() {
        let cfg = AeroworksConfig::default();
        let g = compute_gyro_gains(5000.0, 5000.0, 1.0, &cfg);
        assert!((g.authority_scale - 1.0).abs() < 1e-6);
        assert!((g.kp - 9.0 * 5000.0).abs() < 1e-6);
        assert!((g.kd - 2.0 * 0.9 * 3.0 * 5000.0).abs() < 1e-6);

        let under = compute_gyro_gains(10000.0, 5000.0, 1.0, &cfg);
        assert!((under.authority_scale - 0.5).abs() < 1e-6);

        assert_eq!(gyro_clamping_factor(Vec3::UP, Vec3::UP), 0.0);
        let smooth = gyro_clamping_factor(Vec3 { x: 1.0, y: 0.0, z: 0.0 }, Vec3 { x: -0.05, y: 0.0, z: 0.0 });
        assert!((smooth - 0.975).abs() < 1e-6);

        let mut gyro = GyroscopeState::default();
        assert_eq!(gyro.status(), GyroStatus::Off);
        gyro.target_rpm = 256.0;
        for _ in 0..400 {
            gyro.tick(&cfg);
        }
        assert!(gyro.effective_rpm > 240.0);
        assert_eq!(gyro.analog_output(), 15);
        assert!(matches!(gyro.status(), GyroStatus::Level | GyroStatus::Underpowered(_)));

        // Disturbance cap holds vector length <= 1.0 before smoothing.
        gyro.observe_disturbance(Vec3 { x: 100.0, y: 0.0, z: 0.0 }, &cfg);
        assert!((gyro.filtered_disturbance.x - 0.2).abs() < 1e-6);

        let (cap, count, needed) = compute_gyro_fleet_capacity(&[256.0, 256.0], 10_000.0, &cfg);
        assert_eq!(cap, 100);
        assert_eq!(count, 2);
        assert_eq!(needed, 2);
    }

    #[test]
    fn channel_travel_and_tuning_math() {
        assert_eq!(ChannelTravel::Full.clamp(-12), -12);
        assert_eq!(ChannelTravel::Positive.clamp(-12), 0);
        assert_eq!(ChannelTravel::Negative.clamp(12), 0);
        assert_eq!(ChannelTravel::Full.next(), ChannelTravel::Negative);
        assert_eq!(ChannelTravel::Negative.next(), ChannelTravel::Positive);
        assert_eq!(ChannelTravel::Positive.next(), ChannelTravel::Full);

        let def = ChannelTuning::default();
        assert_eq!(def.output_for(0), 0);
        assert_eq!(def.output_for(15), 15);
        assert_eq!(def.step_magnitude(0, true), 1);

        let inverted = ChannelTuning { output_min: 15, output_max: 0, step_size: 3, ..def };
        assert_eq!(inverted.output_for(0), 15);
        assert_eq!(inverted.output_for(15), 0);
    }

    #[test]
    fn console_sockets_blockers_and_sessions() {
        let mut desk = ConsoleState::new(BLOCK_CONTROL_DESK);
        assert_eq!(desk.enter_session(1), Err("No modules mounted"));

        // Mounting wheel in center socket (2) must block sockets 0 and 1!
        assert!(desk.try_mount_at(2, "aeroworks:wheel_module"));
        assert!(desk.is_socket_blocked(0));
        assert!(desk.is_socket_blocked(1));
        assert!(!desk.try_mount_at(0, "aeroworks:button_module"));

        // Pedal fits pedal socket 3.
        assert!(desk.try_mount_at(3, "aeroworks:pedal_module"));
        assert!(!desk.try_mount_at(4, "aeroworks:wheel_module"));

        assert_eq!(desk.set_primary_channel(2, 11), Some(11));
        assert_eq!(desk.analog_output(), 11);

        assert_eq!(desk.enter_session(1), Ok(()));
        assert_eq!(desk.enter_session(2), Err("Console is already in use"));
        assert!(!desk.exit_session(2));
        assert!(desk.exit_session(1));
        assert_eq!(desk.enter_session(2), Ok(()));
    }

    #[test]
    fn joystick_spring_back_and_analog() {
        let mut j = JoystickState::default();
        j.set_axes(10, -4);
        assert_eq!(j.analog_output(), 10);
        j.active_player = Some(42);
        j.tick();
        assert_eq!((j.x, j.y), (10, -4));
        j.active_player = None;
        j.tick();
        assert_eq!((j.x, j.y), (9, -3));
    }

    #[test]
    fn world_state_round_trip_and_logout_cleanup() {
        let mut ws = WorldState::default();
        let dim = "minecraft:overworld".to_string();

        let mut desk = ConsoleState::new(BLOCK_CONTROL_DESK);
        assert!(desk.try_mount_at(0, "aeroworks:lever_module"));
        desk.set_primary_channel(0, 9);
        desk.enter_session(7).unwrap();
        ws.blocks.insert((dim.clone(), [1, 64, 2]), BlockStateEntry::Console(desk));

        let mut gyro = GyroscopeState { target_rpm: 128.0, effective_rpm: 64.0, ..Default::default() };
        gyro.tick(&ws.config);
        ws.blocks.insert((dim.clone(), [3, 64, 4]), BlockStateEntry::Gyroscope(gyro));

        let mut mech = MechanicalServoState::default();
        mech.apply_config(10.0, 120.0, SweepDirection::Ccw);
        mech.set_redstone_signal(8);
        mech.input_rpm = 48.0;
        ws.blocks.insert((dim.clone(), [5, 64, 6]), BlockStateEntry::MechanicalServo(mech));

        let mut step = StepperServoState::default();
        step.set_step_degrees(30);
        step.set_signals(0, 3);
        step.input_rpm = 24.0;
        ws.blocks.insert((dim.clone(), [7, 64, 8]), BlockStateEntry::StepperServo(step));

        let mut joy = JoystickState { x: 5, y: -7, spring_back: false, active_player: Some(7) };
        ws.blocks.insert((dim.clone(), [9, 64, 10]), BlockStateEntry::Joystick(joy.clone()));

        assert_eq!(ws.release_player(7), 2);
        ws.tick_all();

        let encoded = ws.encode();
        let decoded = WorldState::decode(&encoded);
        assert_eq!(decoded.blocks.len(), 5);
        match decoded.blocks.get(&(dim.clone(), [1, 64, 2])) {
            Some(BlockStateEntry::Console(c)) => {
                assert_eq!(c.analog_output(), 9);
                assert!(c.mounted.contains_key(&0));
            }
            other => panic!("unexpected console: {other:?}"),
        }
        joy.active_player = None;
        assert_eq!(decoded.blocks.get(&(dim, [9, 64, 10])), Some(&BlockStateEntry::Joystick(joy)));
    }

    #[test]
    fn placement_helpers_and_console_codec() {
        assert_eq!(horizontal_facing_from_yaw(0.0), "north");
        assert_eq!(horizontal_facing_from_yaw(90.0), "east");
        assert_eq!(horizontal_facing_from_yaw(180.0), "south");
        assert_eq!(horizontal_facing_from_yaw(270.0), "west");
        assert_eq!(horizontal_facing_from_yaw(-90.0), "west");
        assert_eq!(axis_from_direction("east"), "x");
        assert_eq!(axis_from_direction("west"), "x");
        assert_eq!(axis_from_direction("north"), "z");
        assert_eq!(axis_from_direction("south"), "z");
        assert_eq!(axis_from_direction("up"), "y");
        assert_eq!(stepper_orientation("up", 90.0), "east");
        assert_eq!(stepper_orientation("north", 0.0), "east");
        assert_eq!(stepper_orientation("east", 0.0), "north");

        let mut c = ConsoleState::new(BLOCK_CONTROL_DESK);
        assert!(c.try_mount("aeroworks:button_module").is_some());
        assert_eq!(c.set_channel(0, "press", 15), Some(15));
        let enc = encode_console_contents(&c);
        assert_eq!(enc, "0:aeroworks:button_module:15");
        let mut c2 = ConsoleState::new(BLOCK_CONTROL_DESK);
        decode_console_contents(&mut c2, &enc);
        assert_eq!(c2.analog_output(), 15);
        assert!(c2.unmount(0).is_some());
        assert_eq!(c2.analog_output(), 0);
    }

    #[test]
    fn transform_recipe_parser_handles_26_4_1_and_1_21_1_formats() {
        let flat = r##"{"category":"misc","ingredients":["#aeroworks:wheel_modules","minecraft:black_dye"],"result":{"id":"aeroworks:black_wheel_module","count":1}}"##;
        let p = parse_transform_recipe(flat).unwrap();
        assert_eq!(p.ingredients, vec!["#aeroworks:wheel_modules", "minecraft:black_dye"]);
        assert_eq!(p.result_id, "aeroworks:black_wheel_module");
        assert_eq!(p.result_count, 1);

        let legacy = r#"{"ingredients":[{"item":"aeroworks:button_module"},{"item":"minecraft:copper_ingot"}],"result":{"id":"aeroworks:copper_button_module"}}"#;
        let p2 = parse_transform_recipe(legacy).unwrap();
        assert_eq!(p2.ingredients, vec!["aeroworks:button_module", "minecraft:copper_ingot"]);
        assert_eq!(p2.result_id, "aeroworks:copper_button_module");
        assert_eq!(p2.result_count, 1);

        assert!(parse_transform_recipe(r#"{"ingredients":[]}"#).is_err());
        assert!(parse_transform_recipe("not json").is_err());
    }

    #[test]
    fn remaining_public_catalog_and_state_helpers() {
        assert_eq!(RECIPE_TRANSFORM_MODULE, "aeroworks:transform_module");
        assert_eq!(RECIPE_RESET_MODULE, "aeroworks:reset_module");
        assert_eq!(COMPONENT_CONTROLLER_CONTENTS, "aeroworks:controller_contents");
        assert_eq!(COMPONENT_MODULE_CONFIG, "aeroworks:module_config");
        assert_eq!(COMPONENT_SUBMODULES, "aeroworks:submodules");
        assert!(is_console_block(BLOCK_CONTROL_DESK));
        assert!(!is_console_block(BLOCK_GYROSCOPE));
        assert_eq!(block_display_name(BLOCK_STEPPER_SERVO), "Stepper Servo");
        assert_eq!(SocketType::Small.id(), "aeroworks:small");
        assert_eq!(ModuleKind::Wheel.primary_socket(), SocketType::Large);
        assert_eq!(ModuleKind::Wheel.degrees_per_step(), 12.0);
        assert_eq!(SweepDirection::Cw.toggle(), SweepDirection::Ccw);
        assert_eq!(SweepDirection::Cw.label(), "CW");
        assert_eq!(SignalSide::Both.label(), "Both (held)");

        let cfg = AeroworksConfig::default();
        let mut s = StepperServoState::default();
        s.input_rpm = 128.0;
        assert!(s.over_speed_warning());
        assert!((s.stress_applied(&cfg) - 512.0).abs() < 1e-3);

        let v = Vec3 { x: 3.0, y: 4.0, z: 5.0 }.sub(Vec3 { x: 1.0, y: 2.0, z: 3.0 });
        assert_eq!(v, Vec3 { x: 2.0, y: 2.0, z: 2.0 });

        assert_eq!(GyroStatus::Underpowered(55).format(), "Underpowered (55%)");
        let mut g = GyroscopeState::default();
        g.effective_rpm = 10.0;
        assert!((g.stress_applied(&cfg) - 160.0).abs() < 1e-3);

        assert!((ChannelTravel::Positive.display(30.0) - 1.0).abs() < 1e-5);
        assert_eq!(ChannelNumber::OutputMin.min(), 0);
        assert_eq!(ChannelNumber::OutputMax.max(), 15);
        assert_eq!(ChannelNumber::Deadzone.max(), 20);
        assert_eq!(ChannelNumber::Sensitivity.min(), 10);
        assert_eq!(ChannelNumber::Sensitivity.max(), 400);
        assert_eq!(ChannelNumber::SpringDelay.max(), 5000);
        assert_eq!(ChannelNumber::SpringSpeed.min(), 25);
        assert_eq!(ChannelNumber::StepSize.min(), 1);
        let clamped = ChannelTuning { deadzone: 99, ..Default::default() }.clamped();
        assert_eq!(clamped.deadzone, 20);

        let entry = BlockStateEntry::for_block(BLOCK_GYROSCOPE).unwrap();
        assert_eq!(entry.analog_output(), 0);
        assert!(BlockStateEntry::for_block("minecraft:stone").is_none());
    }
}
