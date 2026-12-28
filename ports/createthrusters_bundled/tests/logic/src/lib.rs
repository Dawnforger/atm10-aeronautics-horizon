#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn smoke_mod_id_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id("createthrusters_bundled:thruster"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("UPPER"));
        assert!(!is_valid_id("has space"));
    }

    #[test]
    fn propulsion_upgrade_multipliers_match_upstream() {
        assert_eq!(propulsion_upgrade_multiplier(0), 1.0);
        assert_eq!(propulsion_upgrade_multiplier(1), 2.0);
        assert_eq!(propulsion_upgrade_multiplier(2), 4.0);
        assert_eq!(propulsion_upgrade_multiplier(3), 8.0);
        assert_eq!(propulsion_upgrade_multiplier(4), 16.0);
        assert_eq!(propulsion_upgrade_multiplier(99), 16.0);

        assert_eq!(propulsion_upgrade_fuel_cost_multiplier(0), 1.0);
        assert_eq!(propulsion_upgrade_fuel_cost_multiplier(1), 2.0);
        assert_eq!(propulsion_upgrade_fuel_cost_multiplier(2), 6.0);
        assert_eq!(propulsion_upgrade_fuel_cost_multiplier(3), 10.0);
        assert_eq!(propulsion_upgrade_fuel_cost_multiplier(4), 18.0);
    }

    #[test]
    fn processing_upgrade_scaling_matches_upstream() {
        assert_eq!(processing_upgrade_fuel_drain_multiplier(0), 1.0);
        assert_eq!(processing_upgrade_fuel_drain_multiplier(1), 1.25);
        assert_eq!(processing_upgrade_fuel_drain_multiplier(2), 1.5);
        assert_eq!(processing_upgrade_fuel_drain_multiplier(3), 2.0);
        assert_eq!(processing_upgrade_fuel_drain_multiplier(4), 2.5);

        assert_eq!(processing_upgrade_speed_multiplier(0), 0.0);
        assert_eq!(processing_upgrade_speed_multiplier(1), 0.5);
        assert_eq!(processing_upgrade_speed_multiplier(2), 1.0);
        assert_eq!(processing_upgrade_speed_multiplier(3), 1.5);
        assert_eq!(processing_upgrade_speed_multiplier(4), 2.0);
    }

    #[test]
    fn thruster_mode_cycle_and_parse() {
        let mut m = ThrusterMode::Standard;
        for expected in [
            ThrusterMode::Focused,
            ThrusterMode::Peaceful,
            ThrusterMode::Combat,
            ThrusterMode::Soul,
            ThrusterMode::Standard,
        ] {
            m = m.next();
            assert_eq!(m, expected);
            assert_eq!(ThrusterMode::parse(m.as_str()), Some(m));
        }
        assert_eq!(ThrusterMode::parse("normal"), Some(ThrusterMode::Standard));
        assert_eq!(ThrusterMode::parse("invalid"), None);
    }

    #[test]
    fn thruster_exhaust_damage_modes() {
        assert_eq!(thruster_exhaust_damage(ThrusterMode::Peaceful, ProcessingUpgradeType::Smelting), (0.0, 0.0));
        assert_eq!(thruster_exhaust_damage(ThrusterMode::Standard, ProcessingUpgradeType::None), (2.0, 4.0));
        assert_eq!(thruster_exhaust_damage(ThrusterMode::Standard, ProcessingUpgradeType::Smelting), (4.0, 10.0));
        assert_eq!(thruster_exhaust_damage(ThrusterMode::Standard, ProcessingUpgradeType::Smoking), (2.0, 2.0));
        assert_eq!(thruster_exhaust_damage(ThrusterMode::Combat, ProcessingUpgradeType::Haunting), (2.0, 4.0));
    }

    #[test]
    fn fuel_profiles_cover_upstream_defaults() {
        // 29 fluid entries (excl. flowing_*) + 11 solid entries (coals split into coal+charcoal)
        assert_eq!(DEFAULT_FUEL_PROFILES.len(), 40);
        let lava = lookup_fuel_profile("minecraft:lava").unwrap();
        assert_eq!(lava.burn_time_ticks, 180);
        assert_eq!(lava.weight, 1.0);
        assert_eq!(lava.propulsion, 1.0);
        assert!(!lava.oxidized);

        let napalm = lookup_fuel_profile("tfmg:napalm").unwrap();
        assert_eq!(napalm.propulsion, 1.8);

        let oritech = lookup_fuel_profile("oritech:still_fuel").unwrap();
        assert_eq!(oritech.weight, 1.8);
        assert_eq!(oritech.propulsion, 1.7);

        let ox = lookup_fuel_profile("createthrusters_bundled:oxidized_solid_fuel").unwrap();
        assert_eq!(ox.burn_time_ticks, 3_200);
        assert!(ox.oxidized);
        assert!(!ox.infinite_burn);

        let creative_ox = lookup_fuel_profile("createthrusters_bundled:oxidized_creative_blaze_cake").unwrap();
        assert!(creative_ox.oxidized);
        assert!(creative_ox.infinite_burn);

        assert!(lookup_fuel_profile("nonexistent:fuel").is_none());
    }

    #[test]
    fn thruster_state_defaults_and_step() {
        let mut t = ThrusterState::default();
        assert_eq!(t.fuel_capacity_mb, 16_000.0);
        assert_eq!(t.beam_color, 0xFF_3A_3A);
        assert!(!t.is_active());
        assert_eq!(t.effective_thrust(), 0.0);

        t.enabled = true;
        t.set_throttle(f64::NAN);
        assert_eq!(t.throttle, 0.0);
        t.set_throttle(2.0);
        assert_eq!(t.throttle, 1.0);
        t.fuel_mb = 100.0;
        assert!(t.is_active());
        assert_eq!(t.effective_thrust(), 900.0);
        assert_eq!(t.effective_airflow(), 80.0);
        assert!((t.fuel_use_per_tick() - 5.6).abs() < 1e-9);
        assert!(t.step_tick());
        assert!((t.fuel_mb - 94.4).abs() < 1e-9);

        // Dense fuel efficiency divisor (1.45)
        t.fuel_weight = 1.45;
        let dense_drain = t.fuel_use_per_tick();
        assert!((dense_drain - (5.6 / 1.45)).abs() < 1e-9);

        // Oxidized + T4
        t.set_propulsion_tier(4);
        t.oxidized_propellant = true;
        assert_eq!(t.effective_thrust(), 900.0 * 16.0 * 1.5);
    }

    #[test]
    fn thruster_focused_mode_and_solid_fuel() {
        let mut t = ThrusterState::default();
        t.enabled = true;
        t.set_throttle(1.0);
        t.mode = ThrusterMode::Focused;
        assert!(!t.step_tick()); // no FE yet
        t.energy_fe = 100;
        assert_eq!(t.required_beam_fe_per_tick(), 30);
        assert_eq!(t.effective_thrust(), 900.0 * 1.5);
        assert!(t.step_tick());
        assert_eq!(t.energy_fe, 70);

        // Solid & infinite fuel
        t.mode = ThrusterMode::Standard;
        t.solid_fuel_ticks = 1;
        assert_eq!(t.fuel_use_per_tick(), 0.0);
        assert!(t.step_tick());
        assert_eq!(t.solid_fuel_ticks, 0);
        assert!(!t.step_tick());

        t.infinite_solid_fuel = true;
        assert!(t.step_tick());
        assert_eq!(t.effective_thrust(), 900.0);
    }

    #[test]
    fn rcs_thruster_scaling_and_rpm() {
        let rcs = RcsThrusterState { throttle: 0.5, creative: false, powered: true };
        assert_eq!(rcs.thrust(), 107.5);
        let creative = RcsThrusterState { throttle: 0.0, creative: true, powered: true };
        assert_eq!(creative.thrust(), 215.0);
        let off = RcsThrusterState { throttle: 1.0, creative: true, powered: false };
        assert_eq!(off.thrust(), 0.0);

        assert_eq!(rcs_throttle_from_rpm(0.0, false), 0.0);
        assert_eq!(rcs_throttle_from_rpm(128.0, false), 0.5);
        assert_eq!(rcs_throttle_from_rpm(-512.0, false), 1.0);
        assert_eq!(rcs_throttle_from_rpm(f64::NAN, false), 0.0);
        assert_eq!(rcs_throttle_from_rpm(0.0, true), 1.0);
    }

    #[test]
    fn alternator_and_motor_exact_curves() {
        assert_eq!(alternator_fe_per_tick(0.0), 0);
        assert_eq!(alternator_fe_per_tick(f64::NAN), 0);
        assert_eq!(alternator_fe_per_tick(256.0), 5_000);
        assert_eq!(alternator_fe_per_tick(-256.0), 5_000);
        assert_eq!(alternator_stress_impact(256.0), 96_800.0);
        assert_eq!(alternator_stress_impact(128.0), 48_400.0);

        let mut alt = AlternatorState { rpm: 256.0, ..Default::default() };
        assert_eq!(alt.tick(), 5_000);
        assert_eq!(alt.stored_fe, 5_000);
        assert_eq!(alt.tick(), 5_000);
        assert_eq!(alt.stored_fe, ALTERNATOR_CAPACITY); // capped

        assert_eq!(motor_energy_consumption(0.0), 0);
        assert_eq!(motor_energy_consumption(0.1), 8); // min consumption floor
        assert_eq!(motor_energy_consumption(256.0), 5_883);
        assert_eq!(motor_stress_capacity_base(0.0), 0.0);
        assert!((motor_stress_capacity_base(256.0) - (96_800.0 / 256.0)).abs() < 1e-9);

        let mut mot = IndustrialMotorState { enabled: true, target_rpm: 128.0, stored_fe: 3_000, ..Default::default() };
        assert!(mot.tick());
        assert!(mot.active);
        assert_eq!(mot.last_consumption_fe, 2_942);
        assert_eq!(mot.stored_fe, 58);
        assert!(!mot.tick());
        assert!(!mot.active);
    }

    #[test]
    fn smart_battery_and_tank_scaling() {
        assert_eq!(smart_battery_capacity(0), 10_000_000);
        assert_eq!(smart_battery_capacity(1), 10_000_000);
        assert_eq!(smart_battery_capacity(81), 5_000_000_000);
        assert_eq!(smart_battery_capacity(200), 5_000_000_000);
        // Midpoint block 41 -> 2,505,000,000
        assert_eq!(smart_battery_capacity(41), 2_505_000_000);

        let mut bat = SmartBatteryState::default();
        assert_eq!(bat.receive(6_000_000), 6_000_000);
        assert_eq!(bat.receive(10_000_000), 4_000_000);
        assert_eq!(bat.fill_ratio(), 1.0);
        assert_eq!(bat.extract(3_000_000), 3_000_000);
        assert_eq!(bat.energy, 7_000_000);

        assert_eq!(smart_tank_capacity_mb(0), 16_000);
        assert_eq!(smart_tank_capacity_mb(1), 16_000);
        assert_eq!(smart_tank_capacity_mb(9), 144_000);
    }

    #[test]
    fn bearing_debounce_and_smoothing() {
        let mut b = BearingState::default();
        b.set_target(120.0);
        assert_eq!(b.target_deg, 90.0); // clamped
        assert_eq!(b.debounce_counter, 2);
        assert_eq!(b.tick(), 0.0); // debounce 1
        assert_eq!(b.tick(), 0.0); // debounce 2
        assert_eq!(b.tick(), 22.5); // 0 + 90 * 0.25
        for _ in 0..100 {
            b.tick();
        }
        assert_eq!(b.current_deg, 90.0);
    }

    #[test]
    fn gyroscope_link_range_and_timeout() {
        let mut g = GyroscopeLinkState { origin: [0, 0, 0], ..Default::default() };
        assert!(!g.try_link([129, 0, 0]));
        assert!(g.try_link([128, 0, 0]));
        g.push_orientation(60.0, -60.0, -10.0);
        assert_eq!(g.pitch_deg, 45.0);
        assert_eq!(g.roll_deg, -45.0);
        assert_eq!(g.yaw_deg, 350.0);
        for _ in 0..39 {
            assert!(g.tick());
        }
        assert!(!g.tick()); // timed out at 40
        assert_eq!(g.pitch_deg, 0.0);
        assert_eq!(g.roll_deg, 0.0);
        g.unlink();
        assert!(g.linked_pos.is_none());
    }

    #[test]
    fn scorching_fuel_cooling_and_water_quench() {
        let (next, res) = step_scorching_fuel(19, false);
        assert_eq!(next, 20);
        assert!(!res.cooled);
        assert!(res.inflict_fire_damage);

        let (next, res) = step_scorching_fuel(20, false);
        assert_eq!(next, 21);
        assert!(!res.cooled);
        assert!(!res.inflict_fire_damage);

        let (next, res) = step_scorching_fuel(599, false);
        assert_eq!(next, 600);
        assert!(res.cooled);
        assert!(!res.inflict_fire_damage);

        let (next, res) = step_scorching_fuel(5, true);
        assert_eq!(next, 600);
        assert!(res.cooled);
        assert!(!res.inflict_fire_damage);
    }

    #[test]
    fn fuel_oxidizer_and_scissor_piston() {
        let mut ox = FuelOxidizerState { active: true, input_charges: 1, ..Default::default() };
        for _ in 0..99 {
            assert!(!ox.tick());
        }
        assert!(ox.tick());
        assert_eq!(ox.input_charges, 0);
        assert_eq!(ox.output_charges, 1);
        assert!(!ox.tick());

        let mut sp = ScissorPistonState::default();
        sp.set_target(100);
        assert_eq!(sp.target_extension, 32);
        assert_eq!(sp.step(), 1);
        sp.set_target(-5);
        assert_eq!(sp.target_extension, 0);
        assert_eq!(sp.step(), 0);
    }

    #[test]
    fn launcher_zipline_and_controller_graph() {
        assert_eq!(clamp_launcher_knockback(10.0), 4.0);
        assert_eq!(clamp_launcher_knockback(-1.0), 0.0);
        assert_eq!(clamp_launcher_knockback(f64::INFINITY), 0.0);
        assert_eq!(clamp_grapple_velocity(2.0), 0.78);
        assert!((apply_zipline_damping(1.0) - 0.55).abs() < 1e-9);

        let mut g = ControllerGraph::default();
        let a = g.add_node().unwrap();
        let b = g.add_node().unwrap();
        let c = g.add_node().unwrap();
        assert!(!g.add_edge(a, a));
        assert!(g.add_edge(a, b));
        assert!(g.add_edge(b, c));
        assert!(!g.has_cycle());
        assert!(g.add_edge(c, a));
        assert!(g.has_cycle());

        let mut full = ControllerGraph::default();
        for _ in 0..ADVANCED_CONTROLLER_MAX_NODES {
            assert!(full.add_node().is_some());
        }
        assert!(full.add_node().is_none());
    }

    #[test]
    fn block_mass_table_covers_all_51_blocks() {
        let all = [
            "thruster", "rcs_thruster", "creative_rcs_thruster", "fuel_oxidizer",
            "thruster_bearing", "aileron_bearing", "vector_bearing", "bidirectional_gearbox",
            "variable_transmission", "bi_directional_gearshift", "ratchet_cogwheel",
            "large_ratchet_cogwheel", "scissor_piston", "scissor_piston_arm", "scissor_piston_link",
            "alternator", "industrial_motor", "smart_battery", "smart_tank", "smart_vault",
            "andesite_cable", "gyroscope_link", "analogue_joystick", "analogue_contraption_controller",
            "advanced_contraption_controller", "advanced_navigation_table", "ship_control_module",
            "ship_coupler", "ship_dock", "shipping_manifest", "acc_display", "acc_display_block",
            "acc_display_half_panel", "acc_display_panel", "acc_display_slab",
            "universal_display_adapter", "camera", "claw", "copycat_double_button", "double_button",
            "entity_launcher_anchor", "powered_zipline", "rope_knot", "physics_gantry_belt_wheel",
            "physics_gantry_carriage", "physics_gantry_shaft", "blackstone_alloy_block",
            "blackstone_casing", "blackstone_encased_shaft", "blackstone_encased_cogwheel",
            "blackstone_encased_large_cogwheel",
        ];
        assert_eq!(all.len(), BLOCK_COUNT);
        for b in all {
            let full = format!("{MOD_ID}:{b}");
            assert!(block_mass(&full).unwrap() > 0.0, "missing mass for {full}");
        }
        assert_eq!(block_mass("createthrusters_bundled:diagnostic_tablet"), Some(0.001));
        assert_eq!(block_mass("minecraft:stone"), None);
    }
}
