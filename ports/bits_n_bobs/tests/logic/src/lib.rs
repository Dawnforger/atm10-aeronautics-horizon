#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_catalog_counts() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(COMMAND_ROOT));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BitsNBobs"));
        assert_eq!(STONE_FAMILIES.len(), 14);
        assert_eq!(DYE_COLORS.len(), 16);
        assert_eq!(TOTAL_BLOCK_COUNT, 148);
        assert!(is_chair_block("bits_n_bobs:red_chair"));
        assert!(!is_chair_block("minecraft:oak_stairs"));
        assert!(is_light_block("bits_n_bobs:brass_lamp"));
        assert!(is_light_block("bits_n_bobs:lightbulb"));
        assert!(!is_light_block("bits_n_bobs:headlamp"));
        assert!(is_bnb_id("bits_n_bobs:andesite_tiles"));
        assert!(!is_bnb_id("minecraft:andesite"));
        assert_eq!(parse_power_prop("12"), 12);
        assert_eq!(parse_power_prop("99"), 15);
        assert_eq!(parse_power_prop("bad"), 0);
        assert_eq!(Axis::X.as_str(), "x");
        assert_eq!(Axis::Y.as_str(), "y");
        assert_eq!(Axis::Z.as_str(), "z");
        assert_eq!(Facing::from_str_name("north"), Some(Facing::North));
        assert_eq!(Facing::from_str_name("invalid"), None);
        assert_eq!(Facing::East.as_str(), "east");
        assert_eq!(AttachFace::from_str_name("ceiling"), Some(AttachFace::Ceiling));
        assert_eq!(AttachFace::from_str_name("none"), None);
    }

    #[test]
    fn config_defaults_and_clamping() {
        let cfg = BnbConfig::default();
        assert!(!cfg.flywheel_storage_capacity);
        assert_eq!(cfg.flywheel_storage_factor, 1.0);
        assert_eq!(cfg.flywheel_transfer_capacity_per_angular_mass, 5.0);
        assert_eq!(cfg.flywheel_max_rpm_factor, 0.25);
        assert_eq!(cfg.cogwheel_chain_drive_cost_factor, 1.0);
        assert_eq!(cfg.headlamp_cc_block_range, 32);
        assert_eq!(cfg.cogwheel_max_bounds, 64);
        assert_eq!(cfg.cogwheel_max_node_count, 64);
        assert!(cfg.suppress_external_wooden_cogwheels);

        // 0.25 * 256 RPM = 64 RPM -> 64 * 360 / 1200 = 19.2 deg/tick
        let max_w = configured_max_angular_velocity(&cfg, CREATE_MAX_ROTATION_SPEED);
        assert!((max_w - 19.2).abs() < 1e-4);

        let extreme = BnbConfig {
            flywheel_storage_capacity: true,
            flywheel_storage_factor: 999.0,
            flywheel_transfer_capacity_per_angular_mass: -5.0,
            flywheel_max_rpm_factor: 0.0,
            cogwheel_chain_drive_cost_factor: 50.0,
            headlamp_cc_block_range: 500,
            cogwheel_max_bounds: 0,
            cogwheel_max_node_count: 999,
            suppress_external_wooden_cogwheels: false,
        }
        .clamped();
        assert_eq!(extreme.flywheel_storage_factor, 100.0);
        assert_eq!(extreme.flywheel_transfer_capacity_per_angular_mass, 0.1);
        assert_eq!(extreme.flywheel_max_rpm_factor, 0.1);
        assert_eq!(extreme.cogwheel_chain_drive_cost_factor, 10.0);
        assert_eq!(extreme.headlamp_cc_block_range, 128);
        assert_eq!(extreme.cogwheel_max_bounds, 1);
        assert_eq!(extreme.cogwheel_max_node_count, 256);
    }

    #[test]
    fn flywheel_angular_mass_and_tiers() {
        let blocks = [
            ([0, 0, 0], BlockMassClass::Heavy),       // r=1 -> 2*1 = 2
            ([2, 0, 0], BlockMassClass::Normal),      // r=3 -> 1*9 = 9
            ([0, 5, 0], BlockMassClass::SuperHeavy),  // on Y axis: r=1 -> 4*1 = 4
            ([3, 0, 0], BlockMassClass::Weightless),  // 0
            ([0, 0, 1], BlockMassClass::Light),       // r=2 -> 0.5*4 = 2
        ];
        let mass = compute_angular_mass(&blocks, [0, 0, 0], Axis::Y);
        assert!((mass - 17.0).abs() < 1e-4);

        assert_eq!(angular_mass_tier(0.0), "none");
        assert_eq!(angular_mass_tier(0.01), "none");
        assert_eq!(angular_mass_tier(0.5), "super_light");
        assert_eq!(angular_mass_tier(5.0), "light");
        assert_eq!(angular_mass_tier(50.0), "medium");
        assert_eq!(angular_mass_tier(500.0), "heavy");
        assert_eq!(angular_mass_tier(5000.0), "super_heavy");
        assert_eq!(angular_mass_tier(50000.0), "absurdly_heavy");

        assert_eq!(format_angular_mass(0.0), "0 cg·m²");
        assert_eq!(format_angular_mass(0.05), "<0.1 cg·m²");
        assert_eq!(format_angular_mass(17.25), "17.2 cg·m²");
    }

    #[test]
    fn flywheel_storage_charge_clamp_and_discharge() {
        let cfg = BnbConfig::default();
        let mut fw = FlywheelState {
            angular_mass: 10.0,
            ..Default::default()
        };
        let max_stored = fw.max_stored_stress_ticks(&cfg, CREATE_MAX_ROTATION_SPEED);
        assert!((max_stored - 0.5 * 10.0 * 19.2 * 19.2 * 8.0).abs() < 1e-1);
        assert_eq!(HeadlampAlignment::LeftOrTop.bit_index(), 0);
        assert_eq!(HeadlampAlignment::RightOrBottom.bit_index(), 1);
        assert_eq!(fw.max_transfer_capacity(&cfg), 50.0);
        assert!(fw.can_receive_stress(&cfg, CREATE_MAX_ROTATION_SPEED));
        assert!(!fw.can_provide_stress(&cfg));

        // Charge with more than transfer cap: clamped to 50 SU/tick.
        fw.tick_storage(500.0, &cfg, CREATE_MAX_ROTATION_SPEED);
        assert_eq!(fw.kinetic_transfer, 50.0);
        let expected_ke = 50.0 / STRESS_UNITS_PER_KE_JOULE;
        let expected_w = (2.0 * expected_ke / 10.0_f32).sqrt();
        assert!((fw.angular_velocity - expected_w).abs() < 1e-5);
        assert!((fw.stored_stress_ticks(&cfg) - 50.0).abs() < 1e-3);
        assert!(fw.can_provide_stress(&cfg));

        // Discharge to zero never goes negative.
        for _ in 0..5 {
            fw.tick_storage(-500.0, &cfg, CREATE_MAX_ROTATION_SPEED);
        }
        assert_eq!(fw.angular_velocity, 0.0);
        assert_eq!(fw.stored_stress_ticks(&cfg), 0.0);

        // Zero angular mass cannot store energy.
        let mut empty = FlywheelState {
            angular_mass: 0.0,
            ..Default::default()
        };
        empty.tick_storage(100.0, &cfg, CREATE_MAX_ROTATION_SPEED);
        assert_eq!(empty.angular_velocity, 0.0);

        // Max velocity cap is respected.
        let mut fast = FlywheelState {
            angular_mass: 1.0,
            angular_velocity: 19.0,
            ..Default::default()
        };
        for _ in 0..200 {
            fast.tick_storage(1000.0, &cfg, CREATE_MAX_ROTATION_SPEED);
        }
        assert!((fast.angular_velocity - 19.2).abs() < 1e-4);
        assert!(!fast.can_receive_stress(&cfg, CREATE_MAX_ROTATION_SPEED));

        fast.zero();
        assert_eq!(fast.angular_velocity, 0.0);
        assert_eq!(fast.angle, 0.0);
        assert_eq!(fast.angular_mass, 1.0);
    }

    #[test]
    fn flywheel_driven_smoothing() {
        let mut fw = FlywheelState {
            angular_mass: 100.0,
            ..Default::default()
        };
        fw.tick_driven(64.0);
        // alpha = 1/100 = 0.01, target_w = 19.2
        assert!((fw.angular_velocity - 0.192).abs() < 1e-4);
        assert!((fw.angle - 0.192).abs() < 1e-4);
    }

    #[test]
    fn light_state_power_and_overrides() {
        let mut l = LightState::default();
        assert_eq!(l.effective_light_level(), 0);
        assert!(!l.should_use_on_model());
        l.set_power(9);
        assert_eq!(l.effective_light_level(), 9);
        assert!(l.should_use_on_model());
        l.set_power(20);
        assert_eq!(l.effective_light_level(), 15);
        l.set_power(0);
        assert!(l.toggle_forced_on());
        assert_eq!(l.effective_light_level(), 15);
        assert!(l.should_use_on_model());
        assert!(l.toggle_cage());
        assert!(!l.toggle_cage());
        assert!(!l.toggle_forced_on());
        assert_eq!(l.effective_light_level(), 0);
    }

    #[test]
    fn headlamp_mask_and_cc_range() {
        let mut mask = HeadlampMask::default();
        assert_eq!(mask.0, 15);
        assert_eq!(mask.active_count(), 4);
        mask.set(1, 0, false);
        assert!(!mask.is_on(1, 0));
        assert!(mask.is_on(0, 1));
        assert_eq!(mask.0, 0b1101);
        assert_eq!(mask.active_count(), 3);
        assert!(mask.toggle(1, 0));
        assert_eq!(mask.0, 0b1111);

        assert_eq!(HeadlampAlignment::from_offset(0.49), HeadlampAlignment::LeftOrTop);
        assert_eq!(HeadlampAlignment::from_offset(0.50), HeadlampAlignment::RightOrBottom);

        // block_range=32 => [-61, 64]
        assert!(is_within_headlamp_cc_range([-61, 0, 64], 32));
        assert!(!is_within_headlamp_cc_range([-62, 0, 0], 32));
        assert!(!is_within_headlamp_cc_range([0, 65, 0], 32));
    }

    #[test]
    fn throttle_lever_steps_and_shaft_dir() {
        let mut lever = ThrottleLeverState::default();
        assert_eq!(lever.power, 0);
        assert_eq!(lever.shaft_direction(), Facing::South);
        assert_eq!(lever.cycle_notch(), 5);
        assert_eq!(lever.cycle_notch(), 10);
        assert_eq!(lever.cycle_notch(), 15);
        assert_eq!(lever.cycle_notch(), 0);
        assert_eq!(lever.step_power(7), 7);
        assert_eq!(lever.step_power(20), 15);
        assert_eq!(lever.step_power(-30), 0);
        lever.set_power(22);
        assert_eq!(lever.power, 15);
        lever.set_power(4);
        assert_eq!(lever.power, 4);

        lever.face = AttachFace::Floor;
        assert_eq!(lever.shaft_direction(), Facing::Down);
        lever.face = AttachFace::Ceiling;
        assert_eq!(lever.shaft_direction(), Facing::Up);
    }

    #[test]
    fn chair_connections_and_corners() {
        let mut c = ChairState::new(Facing::North);
        c.recompute(Some(Facing::North), None, None, None, true);
        assert!(!c.left_arm);
        assert!(c.right_arm);
        assert!(c.back_flat);
        assert!(!c.corner);

        c.recompute(None, None, Some(Facing::East), None, false);
        assert!(c.corner);
        assert!(!c.inverted_corner);

        c.recompute(None, None, None, Some(Facing::West), false);
        assert!(!c.corner);
        assert!(c.inverted_corner);

        assert!(c.toggle_forced_back_flat());
        assert!(c.back_flat);
    }

    #[test]
    fn cogwheel_chain_cost_and_validation() {
        assert_eq!(chains_required_for_length(25.0, 0.0, 1.0, false), 0);
        assert_eq!(chains_required_for_length(100.0, 1.0, 2.0, true), 1);
        assert_eq!(chains_required_for_length(1.0, 1.0, 1.0, false), 1);
        assert_eq!(chains_required_for_length(25.0, 1.0, 1.0, false), 5);
        assert_eq!(chains_required_for_length(25.0, 2.0, 1.5, false), 15);

        let rect = [[0, 0, 0], [4, 0, 0], [4, 3, 0], [0, 3, 0]];
        assert!((total_loop_length(&rect) - 14.0).abs() < 1e-9);

        let cfg = BnbConfig {
            cogwheel_max_bounds: 10,
            cogwheel_max_node_count: 3,
            ..Default::default()
        };
        let nodes = vec![([0, 0, 0], Axis::Z), ([5, 0, 0], Axis::Z)];
        assert_eq!(validate_chain_node([5, 0, 0], Axis::Z, &nodes, &cfg), Err(ChainError::DuplicatePosition));
        assert_eq!(validate_chain_node([6, 0, 0], Axis::X, &nodes, &cfg), Err(ChainError::AxisMismatch));
        assert_eq!(validate_chain_node([11, 0, 0], Axis::Z, &nodes, &cfg), Err(ChainError::OutOfBounds));
        assert_eq!(validate_chain_node([10, 0, 0], Axis::Z, &nodes, &cfg), Ok(()));

        let full = vec![([0, 0, 0], Axis::Z), ([2, 0, 0], Axis::Z), ([4, 0, 0], Axis::Z)];
        assert_eq!(validate_chain_node([6, 0, 0], Axis::Z, &full, &cfg), Err(ChainError::TooManyNodes));
    }

    #[test]
    fn block_state_prop_parsing_and_replacement() {
        let bulb = "bits_n_bobs:lightbulb[cage=false,facing=up,forced_on=false,power=9]";
        assert_eq!(parse_block_state_prop(bulb, "facing"), Some("up"));
        assert_eq!(parse_block_state_prop(bulb, "power"), Some("9"));
        assert_eq!(parse_block_state_prop(bulb, "missing"), None);
        assert_eq!(parse_block_state_prop("bits_n_bobs:andesite_tiles", "power"), None);

        let updated = replace_block_state_prop(bulb, "forced_on", "true").unwrap();
        assert_eq!(
            updated,
            "bits_n_bobs:lightbulb[cage=false,facing=up,forced_on=true,power=9]"
        );

        let caged = replace_block_state_prop(&updated, "cage", "true").unwrap();
        assert_eq!(
            caged,
            "bits_n_bobs:lightbulb[cage=true,facing=up,forced_on=true,power=9]"
        );

        let inserted = replace_block_state_prop("bits_n_bobs:chair", "back_flat", "true").unwrap();
        assert_eq!(inserted, "bits_n_bobs:chair[back_flat=true]");
        assert_eq!(replace_block_state_prop("", "a", "b"), None);

        assert_eq!(effective_light_from_state_str(bulb), Some(9));
        assert_eq!(effective_light_from_state_str(&updated), Some(15));
        assert_eq!(
            effective_light_from_state_str("bits_n_bobs:brass_lamp[facing=north,forced_on=false,power=0]"),
            Some(0)
        );
        assert_eq!(
            effective_light_from_state_str("bits_n_bobs:andesite_tiles"),
            None
        );
    }

    #[test]
    fn chair_defaults_and_headlamp_bounds() {
        let chair = ChairState::new(Facing::North);
        assert!(chair.left_arm);
        assert!(chair.right_arm);
        assert!(!chair.back_flat);
        assert!(!chair.forced_back_flat);

        let mut mask = HeadlampMask::default();
        mask.set(2, 0, false); // out of bounds ignored
        mask.set(0, 2, false);
        assert_eq!(mask.0, 0b1111);
        assert!(!mask.is_on(2, 0));
        assert!(!mask.is_on(0, 3));

        let mut cfg = BnbConfig::default();
        cfg.flywheel_storage_factor = 0.0;
        let mut fw = FlywheelState {
            angular_mass: 10.0,
            angular_velocity: 5.0,
            ..Default::default()
        };
        fw.tick_storage(100.0, &cfg, CREATE_MAX_ROTATION_SPEED);
        assert_eq!(fw.angular_velocity, 0.0);
    }
}
