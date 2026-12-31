#[path = "../../../mod/src/rules.rs"]
pub mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::BTreeMap;

    fn node(kind: PartKind, tier: KineticTier, axis: Axis) -> RedlineNode {
        RedlineNode {
            kind,
            tier,
            axis,
            facing: Face::North,
            generated_rpm: 0.0,
            stress_capacity: 0.0,
            stress_impact: 0.0,
        }
    }

    #[test]
    fn tier_max_rpm_and_turbine_rpm_defaults() {
        assert_eq!(KineticTier::Base.max_rpm(256, 4), 256);
        assert_eq!(KineticTier::Allthemodium.max_rpm(256, 4), 1024);
        assert_eq!(KineticTier::Vibranium.max_rpm(256, 4), 4096);
        assert_eq!(KineticTier::Unobtainium.max_rpm(256, 4), 16384);

        assert_eq!(KineticTier::Base.turbine_rpm(256, 256, 4), 256);
        assert_eq!(KineticTier::Allthemodium.turbine_rpm(256, 256, 4), 512);
        assert_eq!(KineticTier::Vibranium.turbine_rpm(256, 256, 4), 2048);
        assert_eq!(KineticTier::Unobtainium.turbine_rpm(256, 256, 4), 8192);
    }

    #[test]
    fn boiler_capacity_is_four_times_create_baseline() {
        let cfg = RedlineConfig::default();
        assert!((cfg.steam_engine_baseline_su() - 98_304.0).abs() < 1e-3);
        assert!((cfg.turbine_capacity_su() - 393_216.0).abs() < 1e-3);
    }

    #[test]
    fn glow_levels_match_upstream_curve() {
        assert_eq!(glow_light_level(glow_step(256.0, 256)), 0);
        assert_eq!(glow_light_level(glow_step(512.0, 256)), 3);
        assert_eq!(glow_light_level(glow_step(1024.0, 256)), 5);
        assert_eq!(glow_light_level(glow_step(2048.0, 256)), 8);
        assert_eq!(glow_light_level(glow_step(4096.0, 256)), 10);
        assert_eq!(glow_light_level(glow_step(8192.0, 256)), 13);
        assert_eq!(glow_light_level(glow_step(16384.0, 256)), 15);
    }

    #[test]
    fn visual_speed_clamps_high_rpm() {
        assert_eq!(visual_speed_clamp(16384.0, 256.0), 256.0);
        assert_eq!(visual_speed_clamp(-4096.0, 256.0), -256.0);
        assert_eq!(visual_speed_clamp(128.0, 256.0), 128.0);
        assert_eq!(visual_speed_clamp(4096.0, 0.0), 4096.0);
    }

    #[test]
    fn rule2_strict_attachment_blocks_weak_shaft_to_strong_gear() {
        let atm_shaft = node(PartKind::Shaft, KineticTier::Allthemodium, Axis::X);
        let vib_cog = node(PartKind::Cogwheel, KineticTier::Vibranium, Axis::X);
        assert!(!can_link(&atm_shaft, &vib_cog, [1, 0, 0], true));
        assert!(can_link(&atm_shaft, &vib_cog, [1, 0, 0], false));

        // Stronger shaft CAN drive weaker gear.
        let vib_shaft = node(PartKind::Shaft, KineticTier::Vibranium, Axis::X);
        let atm_cog = node(PartKind::Cogwheel, KineticTier::Allthemodium, Axis::X);
        assert!(can_link(&vib_shaft, &atm_cog, [1, 0, 0], true));
    }

    #[test]
    fn cog_meshing_allows_downgearing_across_tiers() {
        let uno_cog = node(PartKind::Cogwheel, KineticTier::Unobtainium, Axis::Y);
        let atm_cog = node(PartKind::Cogwheel, KineticTier::Allthemodium, Axis::Y);
        assert!(can_link(&uno_cog, &atm_cog, [1, 0, 0], true));
        assert_eq!(transmission_ratio(&uno_cog, &atm_cog, [1, 0, 0]), Some(-1.0));
    }

    #[test]
    fn rule1_overspeed_breaks_under_rated_shaft() {
        let mut nodes = BTreeMap::new();
        let mut src = node(PartKind::Shaft, KineticTier::Vibranium, Axis::X);
        src.generated_rpm = 2048.0;
        src.stress_capacity = 100_000.0;
        nodes.insert([0, 0, 0], src);
        nodes.insert([1, 0, 0], node(PartKind::Shaft, KineticTier::Allthemodium, Axis::X));

        let (res, breaks) = solve_networks(&nodes, &RedlineConfig::default());
        assert_eq!(res[&[0, 0, 0]].signed_rpm, 2048.0);
        assert_eq!(res[&[0, 0, 0]].glow, 3);
        assert!(res[&[1, 0, 0]].overspeed);
        assert_eq!(breaks, vec![[1, 0, 0]]);
    }

    #[test]
    fn large_to_small_cog_doubles_speed_and_reverses() {
        let mut nodes = BTreeMap::new();
        let mut src = node(PartKind::LargeCogwheel, KineticTier::Vibranium, Axis::Y);
        src.generated_rpm = 512.0;
        src.stress_capacity = 50_000.0;
        nodes.insert([0, 0, 0], src);
        nodes.insert([1, 0, 0], node(PartKind::Cogwheel, KineticTier::Vibranium, Axis::Y));

        let (res, breaks) = solve_networks(&nodes, &RedlineConfig::default());
        assert!(breaks.is_empty());
        assert_eq!(res[&[1, 0, 0]].signed_rpm, -1024.0);
        assert_eq!(glow_light_level(res[&[1, 0, 0]].glow), 5);
    }

    #[test]
    fn gearbox_redirects_and_reverses_perpendicular_shafts() {
        let mut nodes = BTreeMap::new();
        let mut src = node(PartKind::Shaft, KineticTier::Allthemodium, Axis::X);
        src.generated_rpm = 512.0;
        src.stress_capacity = 10_000.0;
        nodes.insert([0, 0, 0], src);
        nodes.insert([1, 0, 0], node(PartKind::Gearbox, KineticTier::Allthemodium, Axis::Y));
        nodes.insert([1, 0, 1], node(PartKind::Shaft, KineticTier::Allthemodium, Axis::Z));

        let (res, breaks) = solve_networks(&nodes, &RedlineConfig::default());
        assert!(breaks.is_empty());
        assert_eq!(res[&[1, 0, 0]].signed_rpm, -512.0);
        assert_eq!(res[&[1, 0, 1]].signed_rpm, 512.0);
    }

    #[test]
    fn boiler_validation_checks_all_conditions() {
        let good = BoilerProbe {
            tank_behind: true,
            tank_size: [3, 3, 3],
            centered_on_face: true,
            other_turbines: 0,
            seething_burners: 9,
            steam_engines_attached: 0,
            has_water: true,
        };
        assert_eq!(validate_boiler(&good), BoilerStatus::Running);
        assert_eq!(validate_boiler(&BoilerProbe { tank_behind: false, ..good.clone() }), BoilerStatus::NoTank);
        assert_eq!(validate_boiler(&BoilerProbe { tank_size: [2, 3, 2], ..good.clone() }), BoilerStatus::WrongSize);
        assert_eq!(validate_boiler(&BoilerProbe { centered_on_face: false, ..good.clone() }), BoilerStatus::Misaligned);
        assert_eq!(validate_boiler(&BoilerProbe { other_turbines: 1, ..good.clone() }), BoilerStatus::SharedBoiler);
        assert_eq!(validate_boiler(&BoilerProbe { steam_engines_attached: 2, ..good.clone() }), BoilerStatus::EnginesAttached);
        assert_eq!(validate_boiler(&BoilerProbe { seething_burners: 8, ..good.clone() }), BoilerStatus::NeedsSuperheat);
        assert_eq!(validate_boiler(&BoilerProbe { has_water: false, ..good }), BoilerStatus::NoWater);
    }

    #[test]
    fn housing_positions_has_8_blocks_per_axis() {
        for axis in [Axis::X, Axis::Y, Axis::Z] {
            let hp = housing_positions([10, 20, 30], axis);
            assert_eq!(hp.len(), 8);
            assert!(hp.iter().all(|(p, _)| *p != [10, 20, 30]));
        }
    }

    #[test]
    fn expected_tank_min_corner_handles_sides_and_top_rejects_down() {
        assert_eq!(expected_tank_min_corner([0, 64, 0], Face::Down), None);
        let min_n = expected_tank_min_corner([0, 64, 0], Face::North).unwrap();
        assert_eq!(min_n, [-1, 63, 1]);
        assert_eq!(boiler_tank_cells(min_n).len(), 27);
        assert_eq!(boiler_burner_cells(min_n).len(), 9);
    }

    #[test]
    fn overstressed_network_stalls_to_zero() {
        let mut nodes = BTreeMap::new();
        let mut src = node(PartKind::Shaft, KineticTier::Allthemodium, Axis::X);
        src.generated_rpm = 512.0;
        src.stress_capacity = 100.0;
        nodes.insert([0, 0, 0], src);
        let mut load = node(PartKind::ExternalMachine, KineticTier::Unobtainium, Axis::X);
        load.stress_impact = 200.0;
        nodes.insert([1, 0, 0], load);

        let (res, _) = solve_networks(&nodes, &RedlineConfig::default());
        assert!(res[&[0, 0, 0]].overstressed);
        assert_eq!(res[&[0, 0, 0]].signed_rpm, 0.0);
    }
}
