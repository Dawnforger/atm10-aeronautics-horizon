// Domain modules are shared directly with mod/src/; not every constant is exercised in every test.
#![allow(dead_code)]

#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;
#[cfg(test)]
#[path = "../../../mod/src/balloons.rs"]
mod balloons;
#[cfg(test)]
#[path = "../../../mod/src/propulsion.rs"]
mod propulsion;
#[cfg(test)]
#[path = "../../../mod/src/offroad.rs"]
mod offroad;
#[cfg(test)]
#[path = "../../../mod/src/contraption.rs"]
mod contraption;

#[cfg(test)]
mod tests {
    use super::{balloons, contraption, offroad, propulsion, rules};

    #[test]
    fn mod_id_and_namespaces_valid() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("Bad Uppercase"));
        for ns in rules::NAMESPACES {
            assert!(rules::is_valid_id(ns));
        }
        assert!(rules::is_owned_id("aeronautics:propeller_bearing"));
        assert!(rules::is_owned_id("offroad:wheel_mount"));
        assert!(rules::is_owned_id("simulated:physics_assembler"));
        assert!(!rules::is_owned_id("minecraft:stone"));
        assert_eq!(rules::subsystem_of("aeronautics:levitite"), Some(rules::Subsystem::Aeronautics));
        assert_eq!(rules::subsystem_of("offroad:tire"), Some(rules::Subsystem::Offroad));
        assert_eq!(rules::subsystem_of("simulated:rope_winch"), Some(rules::Subsystem::Simulated));
        assert_eq!(rules::subsystem_of("create:shaft"), None);
    }

    #[test]
    fn exact_default_config_constants_match_upstream_1_3_2() {
        let aero = rules::AeroPhysicsDefaults::default();
        assert_eq!(aero.mounted_potato_cannon_recoil, 0.2);
        assert_eq!(aero.propeller_bearing_thrust, 0.2);
        assert_eq!(aero.propeller_bearing_airflow, 0.05);
        assert_eq!(aero.wooden_propeller_thrust, 1.0);
        assert_eq!(aero.wooden_propeller_airflow, 0.1);
        assert_eq!(aero.hot_air_strength, 1.5);
        assert_eq!(aero.steam_strength, 1.5);

        let off = rules::OffroadDefaults::default();
        assert_eq!(off.borehead_search_radius, 1.5);
        assert_eq!(off.borehead_stall_recovery_ticks, 10);
        assert!(off.borehead_stalling_enabled);
        assert_eq!(off.borehead_rotation_divisor, 4.0);

        let sim = rules::SimPhysicsDefaults::default();
        assert_eq!(sim.redstone_magnet_strength, 1000.0);
        assert_eq!(sim.redstone_magnet_linear_clamp, 500.0);
        assert_eq!(sim.redstone_magnet_angular_clamp, 50.0);
        assert_eq!(sim.docking_connector_angle_tolerance_deg, 20.0);
        assert_eq!(sim.docking_connector_distance_tolerance, 0.5);
        assert_eq!(sim.docking_connector_fe_capacity, 10_000);
        assert_eq!(sim.swivel_bearing_stiffness, 1600.0);
        assert_eq!(sim.swivel_bearing_damping, 40.0);
        assert_eq!(sim.swivel_bearing_max_speed_rpm, 96.0);
        assert_eq!(sim.handle_max_force, 120.0);
        assert_eq!(sim.physics_staff_linear_stiffness, 2650.0);
        assert_eq!(sim.physics_staff_angular_stiffness, 10_000.0);
        assert_eq!(sim.optical_sensor_max_range, 15);
        assert_eq!(sim.laser_pointer_max_range, 100);
        assert_eq!(sim.max_rope_range, 40.0);
        assert_eq!(sim.max_rope_stretch_pct, 25.0);
        assert_eq!(sim.max_rope_zipline_angle_deg, 85.0);
    }

    #[test]
    fn block_properties_honor_physics_json_overrides() {
        let dock_closed = rules::block_properties("simulated:docking_connector", false);
        assert_eq!((dock_closed.mass, dock_closed.volume), (1.0, 1.0));
        let dock_ext = rules::block_properties("simulated:docking_connector", true);
        assert_eq!((dock_ext.mass, dock_ext.volume), (0.5, 0.5));
        let swivel_asm = rules::block_properties("simulated:swivel_bearing", true);
        assert_eq!(swivel_asm.mass, 0.75);
        let env = rules::block_properties("aeronautics:red_envelope", false);
        assert!(env.is_airtight);
        assert_eq!(env.drag_scale, 0.33);
        let lev = rules::block_properties("aeronautics:levitite", false);
        assert!(lev.is_levitite);
        assert!(rules::is_redstone_source_block("simulated:altitude_sensor"));
        assert!(!rules::is_redstone_source_block("aeronautics:white_envelope"));
    }

    #[test]
    fn air_density_and_flight_integration() {
        assert!((rules::air_density_at_y(64.0) - 1.0).abs() < 1e-6);
        assert!(rules::air_density_at_y(256.0) < rules::air_density_at_y(64.0));
        assert!(rules::air_density_at_y(2000.0) >= 0.1);
        assert!(rules::air_density_at_y(-64.0) <= 1.25);

        let mut craft = rules::FlightState::new([0.0, 80.0, 0.0], 10.0, 0.5);
        // Strong upward lift + forward thrust
        for _ in 0..20 {
            craft.step(0.05, [50.0, 0.0, 0.0], 150.0, 0.0);
        }
        assert!(craft.pos[0] > 0.0);
        assert!(craft.pos[1] > 80.0);
        assert!(craft.speed() > 0.0);

        // Zero lift -> falls under gravity
        let mut falling = rules::FlightState::new([0.0, 100.0, 0.0], 10.0, 0.5);
        for _ in 0..20 {
            falling.step(0.05, [0.0; 3], 0.0, 0.0);
        }
        assert!(falling.pos[1] < 100.0);
        assert!(falling.vel[1] < 0.0);
    }

    #[test]
    fn balloon_heaters_levitite_and_end_sea() {
        assert_eq!(balloons::heater_output(balloons::HeaterKind::AdjustableBurner, 0), 0);
        assert_eq!(balloons::heater_output(balloons::HeaterKind::AdjustableBurner, 2), 250);
        assert_eq!(balloons::heater_output(balloons::HeaterKind::AdjustableBurner, 4), 500);
        assert_eq!(balloons::heater_output(balloons::HeaterKind::SteamVent, 4), 5000);
        assert_eq!(balloons::heater_output(balloons::HeaterKind::SteamVent, 9), 5000);

        let hot_lift = balloons::balloon_buoyancy_force(500, 1.0, false);
        let steam_lift = balloons::balloon_buoyancy_force(5000, 1.0, true);
        assert!(steam_lift > hot_lift * 9.0);

        let (lev_lift, lev_drag) = balloons::levitite_lift_and_drag(4, [1.0, 2.0, 0.0], 1.0);
        assert_eq!(lev_lift, 40.0);
        assert!(lev_drag[0] < 0.0 && lev_drag[1] < 0.0 && lev_drag[2] == 0.0);
        assert_eq!(balloons::levitite_lift_and_drag(0, [5.0; 3], 1.0), (0.0, [0.0; 3]));

        // End sea buoyancy only activates below start_y
        assert_eq!(balloons::end_sea_force("minecraft:overworld", -100.0, -5.0), (0.0, 0.0));
        assert_eq!(balloons::end_sea_force("minecraft:the_end", 0.0, -5.0), (0.0, 0.0));
        let (b, d) = balloons::end_sea_force("minecraft:the_end", -50.0, -2.0);
        assert!((b - 10.0).abs() < 1e-6);
        assert!((d - 2.0).abs() < 1e-6);
    }

    #[test]
    fn balloon_cavity_flood_fill_detects_sealed_and_leaked() {
        // Sealed 3x3x3 hollow cube centered at (0,0,0) -> inner cavity is 1x1x1 (volume 1, 6 sealed faces)
        let sealed = balloons::flood_fill_cavity([0, 0, 0], 64, |[x, y, z]| {
            x.abs() == 1 || y.abs() == 1 || z.abs() == 1
        });
        assert_eq!(sealed.volume, 1);
        assert!(!sealed.leaked);
        assert_eq!(sealed.sealed_faces, 6);

        // Open space leaks immediately past max_blocks
        let open = balloons::flood_fill_cavity([0, 0, 0], 12, |_| false);
        assert!(open.leaked);
        assert_eq!(open.volume, 12);
    }

    #[test]
    fn propulsion_propellers_gyro_transmission_and_swivel() {
        assert_eq!(
            propulsion::PropellerKind::from_id("aeronautics:smart_propeller"),
            Some(propulsion::PropellerKind::Smart)
        );
        let wood = propulsion::propeller_thrust(propulsion::PropellerKind::Wooden, 64.0, 1.0, 4);
        let smart = propulsion::propeller_thrust(propulsion::PropellerKind::Smart, 64.0, 1.0, 4);
        let rev = propulsion::propeller_thrust(propulsion::PropellerKind::Wooden, -64.0, 1.0, 4);
        assert!(smart > wood);
        assert!((wood + rev).abs() < 1e-6);
        assert!(propulsion::propeller_airflow_range(propulsion::PropellerKind::Andesite, 128.0) > 10.0);

        let gyro = propulsion::gyro_stabilizing_torque(15.0, -10.0, [0.0, 0.0], 5.0);
        assert!(gyro[0] < 0.0 && gyro[1] > 0.0);

        assert!((propulsion::analog_transmission_rpm(64.0, 0) - 64.0).abs() < 1e-6);
        assert!((propulsion::analog_transmission_rpm(64.0, 15)).abs() < 1e-6);
        assert_eq!(propulsion::directional_gearshift_rpm(32.0, true, false), 32.0);
        assert_eq!(propulsion::directional_gearshift_rpm(32.0, false, true), -32.0);
        assert_eq!(propulsion::directional_gearshift_rpm(32.0, true, true), 0.0);
        assert_eq!(propulsion::clamp_swivel_rpm(200.0), 96.0);
        assert!(propulsion::swivel_bearing_torque(1.0, 0.0, 0.0) > 1000.0);
        assert!(propulsion::torsion_spring_torque(0.5, 100.0, 10.0, 1.0) < 0.0);
        assert!((propulsion::potato_cannon_recoil(2.0) - 0.4).abs() < 1e-6);
    }

    #[test]
    fn offroad_tires_suspension_and_borehead() {
        assert_eq!(offroad::tire_spec("offroad:small_tire").unwrap().radius, 0.75);
        assert_eq!(offroad::tire_spec("tire").unwrap().radius, 0.96875);
        assert_eq!(offroad::tire_spec("minecraft:monstrous_tire").unwrap().radius, 2.0);
        assert_eq!(offroad::tire_spec("offroad:large_tire").unwrap().radius, 1.25);
        assert_eq!(offroad::tire_spec("offroad:monstrous_tire").unwrap().radius, 2.0);
        assert_eq!(offroad::tire_spec("offroad:rockcutting_wheel").unwrap().radius, 1.0);
        assert!(offroad::tire_spec("offroad:missing_tire").is_none());

        assert_eq!(
            rules::dye_variant("simulated:white_symmetric_sail", "minecraft:light_blue_dye"),
            Some("simulated:light_blue_symmetric_sail".to_string())
        );
        assert_eq!(
            rules::dye_variant("aeronautics:red_envelope", "minecraft:red_dye"),
            None
        );
        assert_eq!(
            rules::dye_variant("aeronautics:white_envelope_encased_shaft", "minecraft:cyan_dye"),
            Some("aeronautics:cyan_envelope_encased_shaft".to_string())
        );
        assert_eq!(
            rules::dye_variant("simulated:red_portable_engine", "minecraft:black_dye"),
            Some("simulated:black_portable_engine".to_string())
        );
        assert_eq!(
            rules::dye_variant("aeronautics:propeller_bearing", "minecraft:red_dye"),
            None
        );

        let monster = offroad::tire_spec("offroad:monstrous_tire").unwrap();
        let small = offroad::tire_spec("offroad:small_tire").unwrap();
        assert!(offroad::rolling_speed(60.0, monster.radius) > offroad::rolling_speed(60.0, small.radius));
        assert!(offroad::suspension_force(0.5, 0.0, monster) > offroad::suspension_force(0.5, 0.0, small));
        assert_eq!(offroad::suspension_force(-0.5, -10.0, small), 0.0);

        let mut bore = offroad::BoreheadState::default();
        assert_eq!(offroad::borehead_rpm(64.0, bore.stalled), 16.0);
        bore.trigger_stall();
        assert!(bore.stalled);
        assert_eq!(offroad::borehead_rpm(64.0, bore.stalled), 0.0);
        for _ in 0..10 {
            bore.tick();
        }
        assert!(!bore.stalled);
        assert_eq!(offroad::borehead_rpm(64.0, bore.stalled), 16.0);
    }

    #[test]
    fn simulated_sensors_magnets_docking_rope_and_nav() {
        let mut pol = contraption::MagnetPolarity::Off;
        assert_eq!(contraption::magnet_force(1.0, pol, 1.0), 0.0);
        pol = pol.next();
        assert_eq!(pol, contraption::MagnetPolarity::Attract);
        assert_eq!(contraption::magnet_force(0.2, pol, 1.0), 500.0); // clamped
        pol = pol.next();
        assert_eq!(pol, contraption::MagnetPolarity::Repel);
        assert!(contraption::magnet_force(4.0, pol, 1.0) < 0.0);

        assert!(contraption::docking_can_pair(0.4, 15.0));
        assert!(!contraption::docking_can_pair(0.6, 15.0));
        assert!(!contraption::docking_can_pair(0.2, 25.0));
        assert_eq!(contraption::docking_fe_transfer(12_000, 6_000), (8_000, 10_000, 4_000));

        assert_eq!(contraption::rope_constraint_state(5.0, 10.0), contraption::RopeState::Slack);
        assert_eq!(contraption::rope_constraint_state(10.0, 10.0), contraption::RopeState::Taut);
        assert_eq!(contraption::rope_constraint_state(11.5, 10.0), contraption::RopeState::Stretched);
        assert_eq!(contraption::rope_constraint_state(14.0, 10.0), contraption::RopeState::Snapped);
        assert!(contraption::zipline_allowed(80.0));
        assert!(!contraption::zipline_allowed(88.0));

        assert_eq!(contraption::altitude_sensor_signal(100.0, 100.0, 16.0), 15);
        assert_eq!(contraption::altitude_sensor_signal(200.0, 100.0, 16.0), 0);
        assert_eq!(contraption::velocity_sensor_signal(20.0, 20.0), 15);
        assert_eq!(contraption::gimbal_sensor_signal(90.0), 15);
        assert_eq!(contraption::optical_sensor_signal(0.0, 15), 15);
        assert_eq!(contraption::optical_sensor_signal(20.0, 15), 0);
        assert_eq!(contraption::throttle_to_signal(-4), 0);
        assert_eq!(contraption::throttle_to_signal(4), 15);

        let mut acc = contraption::RedstoneAccumulator::default();
        assert_eq!(acc.tick(5), 1);
        assert_eq!(acc.tick(5), 2);
        let mut ind = contraption::RedstoneInductor::default();
        assert_eq!(ind.tick(10), 10);
        assert_eq!(ind.tick(10), 0);
        assert_eq!(ind.tick(4), 6);

        let nav = contraption::navigation_bearing_distance([0.0, 64.0, 0.0], [0.0, 64.0, 100.0]);
        assert!((nav.distance - 100.0).abs() < 1e-6);
        assert!((nav.bearing_deg - 0.0).abs() < 1e-6);
        assert!((nav.pitch_deg - 0.0).abs() < 1e-6);

        let staff = contraption::physics_staff_force([1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]);
        assert_eq!(staff[0], 2650.0);
    }
}
