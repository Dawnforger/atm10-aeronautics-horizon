// rules.rs also defines host-facing constants/state exercised by mod/ integration tests.
#[allow(dead_code)]
#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::BTreeSet;

    #[test]
    fn mod_id_and_id_validation() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id("oritechthings:addon_block_speed_tier_2"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("OritechThings"));
        assert!(!is_valid_id("has space"));
    }

    #[test]
    fn block_and_item_catalog_counts_match_upstream() {
        let blocks = all_block_ids();
        assert_eq!(blocks.len(), 52);
        let unique: BTreeSet<_> = blocks.iter().collect();
        assert_eq!(unique.len(), 52, "all block ids must be unique");
        assert!(blocks.contains(&BLOCK_MAGNETIC_FIELD.to_string()));
        assert!(blocks.contains(&BLOCK_SPEED_SENSOR.to_string()));
        assert!(blocks.contains(&BLOCK_INFESTED_AMETHYST.to_string()));
        assert!(blocks.contains(&BLOCK_CROSS_DIMENSIONAL_ADDON.to_string()));
        assert_eq!(STANDALONE_ITEM_IDS.len(), 3);
        for id in &blocks {
            assert!(is_valid_id(id), "invalid block id: {id}");
        }
    }

    #[test]
    fn addon_types_and_tiers_match_config_loader() {
        assert_eq!(AddonType::TIERED.len(), 6);
        assert_eq!(AddonType::ALL.len(), 7);
        assert_eq!(AddonType::parse("speed"), Some(AddonType::Speed));
        assert_eq!(AddonType::parse("minecraft:efficient_speed"), Some(AddonType::EfficientSpeed));
        assert_eq!(AddonType::parse("oritechthings:cross_dimensional"), Some(AddonType::CrossDimensional));
        assert_eq!(AddonType::parse("unknown"), None);

        assert!(AddonType::Speed.is_motor_compatible());
        assert!(AddonType::Efficiency.is_motor_compatible());
        assert!(AddonType::EfficientSpeed.is_motor_compatible());
        assert!(!AddonType::Processing.is_motor_compatible());
        assert!(!AddonType::Acceptor.is_motor_compatible());
        assert!(!AddonType::Capacitor.is_motor_compatible());
        assert!(!AddonType::CrossDimensional.is_motor_compatible());

        assert!(AddonType::Acceptor.accepts_energy());
        assert!(AddonType::Capacitor.accepts_energy());
        assert!(!AddonType::Speed.accepts_energy());

        assert!(addon_info(1).is_none());
        assert!(addon_info(10).is_none());

        let t2 = addon_info(2).unwrap();
        assert_eq!(t2.speed_multiplier, 0.0);
        assert!((t2.efficiency_down - 1.4).abs() < 1e-6);
        assert!((t2.efficiency_up - 0.6).abs() < 1e-6);
        assert_eq!(t2.capacitor_capacity, 4_000_000);
        assert_eq!(t2.capacitor_rate, 2_000);
        assert_eq!(t2.acceptor_capacity, 1_000_000);
        assert_eq!(t2.acceptor_rate, 4_000);
        assert_eq!(t2.processing_chambers, 2);

        // Preserve upstream 0.0.48 tier-8 acceptor_rate quirk (14_000, matching tier 7)
        let t7 = addon_info(7).unwrap();
        let t8 = addon_info(8).unwrap();
        let t9 = addon_info(9).unwrap();
        assert_eq!(t7.acceptor_rate, 14_000);
        assert_eq!(t8.acceptor_rate, 14_000);
        assert_eq!(t9.acceptor_rate, 18_000);
        assert_eq!(t9.capacitor_capacity, 18_000_000);
        assert_eq!(t9.processing_chambers, 9);
    }

    #[test]
    fn addon_block_id_generation_and_descriptions() {
        assert_eq!(
            AddonType::Speed.block_id(5).as_deref(),
            Some("oritechthings:addon_block_speed_tier_5")
        );
        assert_eq!(AddonType::Speed.block_id(1), None);
        assert_eq!(AddonType::Speed.block_id(10), None);
        assert_eq!(
            AddonType::CrossDimensional.block_id(2).as_deref(),
            Some(BLOCK_CROSS_DIMENSIONAL_ADDON)
        );
        assert!(describe_addon(AddonType::Capacitor, 9)
            .unwrap()
            .contains("18000000 RF"));
        assert!(describe_addon(AddonType::CrossDimensional, 2)
            .unwrap()
            .contains("cross_dimensional"));
    }

    #[test]
    fn magnetic_field_energy_formulas_and_tick_dedup() {
        let cfg = MagneticFieldConfig::default();
        // 10000 + (100^2)/50 + 5^2 = 10000 + 200 + 25 = 10225
        assert!((magnetic_field_total_cost(cfg, 5.0, 100.0) - 10_225.0).abs() < 1e-4);
        assert_eq!(magnetic_field_energy_cost(cfg, 5.0, 100.0, 1.0), 10_225);
        // Efficiency floor is 0.1
        assert_eq!(magnetic_field_energy_cost(cfg, 0.0, 0.0, 0.0), 1_000);
        assert_eq!(magnetic_field_energy_cost(cfg, 0.0, 0.0, 2.0), 20_000);

        assert_eq!(magnetic_field_comparator_output(0, 500_000), 0);
        assert_eq!(magnetic_field_comparator_output(1, 500_000), 1);
        assert_eq!(magnetic_field_comparator_output(250_000, 500_000), 8);
        assert_eq!(magnetic_field_comparator_output(500_000, 500_000), 15);
        assert_eq!(magnetic_field_comparator_output(999_999, 500_000), 15);

        assert!(is_within_accelerator_area(cfg, 0));
        assert!(is_within_accelerator_area(cfg, 16));
        assert!(!is_within_accelerator_area(cfg, 17));
        assert!(!is_within_accelerator_area(cfg, -1));

        let mut field = MagneticFieldState::default();
        // Insertion capped at 20_000 RF per insert
        assert_eq!(field.insert_energy(50_000), 20_000);
        assert_eq!(field.energy, 20_000);
        // Assisting bend on tick 10 charges once (10_225), leaving 9_775
        assert!(field.try_assist_bend(cfg, 10, 5.0, 100.0));
        assert_eq!(field.energy, 9_775);
        // Second call same tick is free
        assert!(field.try_assist_bend(cfg, 10, 5.0, 100.0));
        assert_eq!(field.energy, 9_775);
        // Next tick cannot afford 10_225
        assert!(!field.try_assist_bend(cfg, 11, 5.0, 100.0));
    }

    #[test]
    fn motor_addon_math_clamps_properly() {
        let speed5 = motor_addon_stats(AddonType::Speed, 5).unwrap();
        assert!((speed5.speed_bonus - 1.5).abs() < 1e-6);
        assert!((speed5.energy_cost_multiplier - 2.0).abs() < 1e-6);
        assert_eq!(motor_next_velocity(10, speed5.speed_bonus), 12);
        assert_eq!(motor_next_velocity(10, 99.0), 21); // clamped to +10 bonus (+1 base = +11)
        assert_eq!(motor_energy_cost(1000.0, speed5.energy_cost_multiplier), 2000);
        assert!(motor_addon_stats(AddonType::Capacitor, 5).is_none());
    }

    #[test]
    fn speed_sensor_linking_and_redstone_modes() {
        let mut s = SpeedSensorState::default();
        assert_eq!(s.speed_limit, 1000);
        assert!(!s.should_emit_redstone(5000));

        // Too far (> 128 Manhattan)
        assert_eq!(s.link_controller([0, 64, 0], [100, 64, 30]), Err(130));
        assert!(!s.enabled);

        // Exactly at boundary (128)
        assert_eq!(s.link_controller([0, 64, 0], [128, 64, 0]), Ok(128));
        assert!(s.enabled);
        assert_eq!(s.redstone_power(999), 0);
        assert_eq!(s.redstone_power(1000), 15);
        assert_eq!(s.redstone_power(2000), 15);

        s.check_greater = false;
        assert_eq!(s.redstone_power(1000), 15);
        assert_eq!(s.redstone_power(1001), 0);
    }

    #[test]
    fn dimensional_drone_and_jetpack_rules() {
        let drone = DimensionalDroneConfig::default();
        assert_eq!(
            can_send_cross_dimensional(drone, false, 50_000, 500),
            Err(DroneError::AddonRequired)
        );
        assert_eq!(
            can_send_cross_dimensional(drone, true, 5_000, 500),
            Err(DroneError::InsufficientEnergy {
                needed: 10_000,
                available: 5_000
            })
        );
        assert_eq!(
            can_send_cross_dimensional(drone, true, 10_000, 150),
            Err(DroneError::OnCooldown {
                remaining_ticks: 50
            })
        );
        assert_eq!(can_send_cross_dimensional(drone, true, 10_000, 200), Ok(()));

        let jet = ExoJetPackConfig::default();
        assert_eq!(
            evaluate_jetpack_flight(jet, true, false, 15_000, false),
            JetpackFlightDecision::EnableFlight
        );
        assert_eq!(
            evaluate_jetpack_flight(jet, true, true, 10_000, true),
            JetpackFlightDecision::DisableEnergyLow
        );
        assert_eq!(
            evaluate_jetpack_flight(jet, false, true, 0, true),
            JetpackFlightDecision::DisableRemoved
        );
        assert_eq!(
            evaluate_jetpack_flight(jet, false, false, 0, false),
            JetpackFlightDecision::Unchanged
        );
    }

    #[test]
    fn frame_placer_perimeter_geometry_and_target_ref() {
        let p = frame_perimeter_positions(CardinalDir::North, [0, 64, 0], 4, 3, 0);
        // 4x3 perimeter = 2*(4+3) - 4 = 10
        assert_eq!(p.len(), 10);
        assert!(p.contains(&[0, 64, 0]));
        assert!(p.contains(&[3, 64, -2]));
        assert!(!p.contains(&[1, 64, -1])); // interior excluded

        let clamped = frame_perimeter_positions(CardinalDir::East, [0, 0, 0], 0, 999, 0);
        // 1x64 -> 64
        assert_eq!(clamped.len(), 64);

        let target = TargetRef::new([10, 64, -20], "minecraft:the_nether");
        assert_eq!(target.is_cross_dimensional("minecraft:overworld"), true);
        assert!(!target.is_cross_dimensional("minecraft:the_nether"));
        assert_eq!(target.format_short(), "minecraft:the_nether @ [10, 64, -20]");
    }

    #[test]
    fn infested_amethyst_silk_touch_and_creative_rules() {
        assert!(should_spawn_amethyst_fish(false, &[]));
        assert!(should_spawn_amethyst_fish(
            false,
            &[("minecraft:efficiency".into(), 5)]
        ));
        assert!(!should_spawn_amethyst_fish(
            false,
            &[("minecraft:silk_touch".into(), 1)]
        ));
        assert!(should_spawn_amethyst_fish(
            false,
            &[("minecraft:silk_touch".into(), 0)]
        ));
        assert!(!should_spawn_amethyst_fish(true, &[]));
        assert!(has_silk_touch(&[("minecraft:silk_touch".into(), 1)]));
        assert!(!has_silk_touch(&[("minecraft:fortune".into(), 3)]));
    }

    #[test]
    fn speed_sensor_observed_speed_and_world_cleanup() {
        let mut ws = WorldState::default();
        let pos = [4, 100, 0];
        {
            let s = ws.sensor_mut(pos);
            s.link_controller(pos, [0, 100, 0]).unwrap();
            assert_eq!(s.set_observed_speed(999), 0);
            assert_eq!(s.current_redstone_power(), 0);
            assert_eq!(s.set_observed_speed(1000), 15);
            assert_eq!(s.current_redstone_power(), 15);
            s.check_greater = false;
            assert_eq!(s.set_observed_speed(1200), 0);
            assert_eq!(s.set_observed_speed(-50), 15);
            assert_eq!(s.last_speed, 0);
        }
        assert!(ws.remove_sensor(pos).is_some());
        assert!(ws.remove_sensor(pos).is_none());

        let mag_pos = [0, 100, 0];
        ws.mag_field_mut(mag_pos).insert_energy(20_000);
        assert_eq!(ws.mag_field_mut(mag_pos).comparator_output(), 1);
        assert!(ws.remove_mag_field(mag_pos).is_some());
        assert!(ws.remove_mag_field(mag_pos).is_none());
    }
}
