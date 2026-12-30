#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_and_block_ids_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(STARBUNCLE_WHEEL_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("ArsCreo"));
        assert!(!is_valid_id("bad id"));
    }

    #[test]
    fn facing_geometry_and_roundtrip() {
        for f in Facing::ALL {
            assert_eq!(Facing::parse(f.as_str()), Some(f));
            assert_eq!(f.opposite().opposite(), f);
            assert_eq!(f.axis(), f.opposite().axis());
        }
        assert_eq!(Facing::parse("sideways"), None);
        assert_eq!(Facing::North.clockwise_y(), Some(Facing::East));
        assert_eq!(Facing::East.clockwise_y(), Some(Facing::South));
        assert_eq!(Facing::South.clockwise_y(), Some(Facing::West));
        assert_eq!(Facing::West.clockwise_y(), Some(Facing::North));
        assert_eq!(Facing::Up.clockwise_y(), None);
        assert_eq!(Facing::Down.clockwise_y(), None);
    }

    #[test]
    fn facing_from_yaw_matches_minecraft() {
        assert_eq!(Facing::from_yaw(0.0), Facing::South);
        assert_eq!(Facing::from_yaw(90.0), Facing::West);
        assert_eq!(Facing::from_yaw(180.0), Facing::North);
        assert_eq!(Facing::from_yaw(270.0), Facing::East);
        assert_eq!(Facing::from_yaw(-90.0), Facing::East);
        assert_eq!(Facing::from_yaw(360.0), Facing::South);
    }

    #[test]
    fn starbuncle_wheel_placement_rules() {
        // Placing against an existing wheel copies its facing even while sneaking
        assert_eq!(placement_facing(Some(Facing::West), Facing::North, true), Facing::West);
        assert_eq!(placement_facing(Some(Facing::Up), Facing::South, false), Facing::Up);
        // Normal placement uses player horizontal facing
        assert_eq!(placement_facing(None, Facing::East, false), Facing::East);
        // Sneaking flips facing
        assert_eq!(placement_facing(None, Facing::East, true), Facing::West);
    }

    #[test]
    fn starbuncle_wheel_kinetics_and_gold_boost() {
        let cfg = WheelConfig::default();
        assert_eq!(cfg.base_speed, 16);
        assert_eq!(cfg.bonus_speed, 24);
        assert_eq!(cfg.stress_capacity, 16.0);

        let base = compute_wheel_status(Facing::North, false, &cfg);
        assert_eq!(base.rpm_magnitude, 16.0);
        assert_eq!(base.signed_rpm, -16.0);
        assert_eq!(base.stress_capacity, 256.0);
        assert!(!base.has_gold_block);

        let boosted = compute_wheel_status(Facing::East, true, &cfg);
        assert_eq!(boosted.rpm_magnitude, 24.0);
        assert_eq!(boosted.signed_rpm, 24.0);
        assert_eq!(boosted.stress_capacity, 384.0);
        assert!(boosted.has_gold_block);

        // Vertical wheels ignore gold block bonus just like StarbuncleWheelTile.findGoldBlock
        let vertical = compute_wheel_status(Facing::Up, true, &cfg);
        assert_eq!(vertical.rpm_magnitude, 16.0);
        assert!(!vertical.has_gold_block);
        assert_eq!(gold_block_offset(Facing::Up), None);
        assert_eq!(gold_block_offset(Facing::Down), None);
        assert_eq!(gold_block_offset(Facing::North), Some([1, 0, 0]));
        assert_eq!(gold_block_offset(Facing::East), Some([0, 0, 1]));
        assert_eq!(add_pos([10, 64, 20], [1, 0, 0]), [11, 64, 20]);
        assert_eq!(WHEEL_LIGHT_LEVEL, 10);
        assert_eq!(WHEEL_HARDNESS, 2.0);
        assert_eq!(WHEEL_RESISTANCE, 6.0);
        assert_eq!(WHEEL_PARTICLE_INITIAL_RADIUS, 1.0);
        assert_eq!(WHEEL_PARTICLE_TARGET_RADIUS, 1.125);

        assert!(is_gold_block_id("minecraft:gold_block"));
        assert!(!is_gold_block_id("minecraft:iron_block"));
    }

    #[test]
    fn shaft_connection_matches_axis() {
        assert!(has_shaft_towards(Facing::North, Facing::South));
        assert!(has_shaft_towards(Facing::North, Facing::North));
        assert!(!has_shaft_towards(Facing::North, Facing::East));
        assert!(has_shaft_towards(Facing::Up, Facing::Down));
        assert!(!has_shaft_towards(Facing::Up, Facing::North));
    }

    #[test]
    fn potion_tank_conversions_and_operations() {
        assert_eq!(potion_to_mb(0), 0);
        assert_eq!(potion_to_mb(-5), 0);
        assert_eq!(potion_to_mb(100), 250);
        assert_eq!(mb_to_potion_ceil(0), 0);
        assert_eq!(mb_to_potion_ceil(250), 100);
        assert_eq!(mb_to_potion_ceil(251), 101); // ceil(100.4)

        let mut tank = PotionTankState::new(300);
        assert_eq!(tank.capacity_mb(), 750);
        assert!(tank.is_empty());

        // Simulate does not mutate
        assert_eq!(tank.fill("minecraft:healing", 250, true), 250);
        assert!(tank.is_empty());

        // Execute fill
        assert_eq!(tank.fill("minecraft:healing", 250, false), 250);
        assert_eq!(tank.amount, 100);
        assert_eq!(tank.potion_id.as_deref(), Some("minecraft:healing"));

        // Mismatching potion rejected
        assert_eq!(tank.fill("minecraft:swiftness", 100, false), 0);

        // Overflow clamped to remaining capacity
        assert_eq!(tank.fill("minecraft:healing", 1000, false), 500);
        assert_eq!(tank.amount, 300);

        // Drain simulate & execute
        assert_eq!(
            tank.drain(250, true),
            (Some("minecraft:healing".to_owned()), 250)
        );
        assert_eq!(tank.amount, 300);
        assert_eq!(
            tank.drain(250, false),
            (Some("minecraft:healing".to_owned()), 250)
        );
        assert_eq!(tank.amount, 200);
        // Drain rest clears potion id
        let (id, drained) = tank.drain(999, false);
        assert_eq!(id.as_deref(), Some("minecraft:healing"));
        assert_eq!(drained, 500);
        assert!(tank.is_empty());
        assert!(tank.potion_id.is_none());
    }

    #[test]
    fn source_jar_fill_states_match_java_formula() {
        assert_eq!(source_jar_fill_state(0), 1);
        assert_eq!(source_jar_fill_state(999), 1);
        assert_eq!(source_jar_fill_state(1000), 2);
        assert_eq!(source_jar_fill_state(5500), 6);
        assert_eq!(source_jar_fill_state(10_000), 11);
        assert_eq!(source_jar_fill_state(25_000), 11);
        assert_eq!(source_jar_fill_state(-5000), 0);
    }

    #[test]
    fn contraption_source_pool_deduction_and_creative() {
        let mut pool = ContraptionSourcePool::new(vec![
            SourceJar::standard(400),
            SourceJar::standard(700),
        ]);
        assert_eq!(pool.total_source(), 1100);
        assert_eq!(pool.max_source(), 20_000);
        assert_eq!(pool.transfer_rate(), 10_000);
        assert!(pool.can_accept_source());
        assert!(!pool.has_infinite_source());

        // Insufficient deduction is all-or-nothing
        assert!(!pool.remove_source(1200));
        assert_eq!(pool.total_source(), 1100);

        // Deduction spans multiple jars
        assert!(pool.remove_source(600));
        assert_eq!(pool.jars[0].source, 0);
        assert_eq!(pool.jars[1].source, 500);

        // Add clamps to max and returns overflow
        assert_eq!(pool.add_source(20_000), 500);
        assert_eq!(pool.total_source(), 20_000);
        assert!(!pool.can_accept_source());

        // Creative jar provides infinite source without draining normal jars
        let mut creative = ContraptionSourcePool::new(vec![
            SourceJar::standard(100),
            SourceJar::creative(),
        ]);
        assert!(creative.has_infinite_source());
        assert!(creative.remove_source(999_999));
        assert_eq!(creative.jars[0].source, 100);
        assert_eq!(creative.jars[1].fill_state(), 11);
    }

    #[test]
    fn turret_behaviors_and_display_sources() {
        assert!(!should_fire_timer(20, 0));
        assert!(!should_fire_timer(20, -10));
        assert!(should_fire_timer(40, 20));
        assert!(!should_fire_timer(41, 20));
        let kinds = [
            TurretKind::Basic,
            TurretKind::Timer { interval_ticks: 20 },
            TurretKind::Enhanced,
        ];
        assert_eq!(kinds.len(), 3);

        assert!(should_fire_enhanced(None, [0, 64, 0]));
        assert!(!should_fire_enhanced(Some([0, 64, 0]), [0, 64, 0]));
        assert!(should_fire_enhanced(Some([0, 64, 0]), [1, 64, 0]));

        let mut pool = ContraptionSourcePool::new(vec![SourceJar::standard(50)]);
        assert!(!try_fire_turret(&mut pool, 75));
        assert!(try_fire_turret(&mut pool, 50));
        assert_eq!(pool.total_source(), 0);

        assert_eq!(
            format_source_display(1, false, 500),
            vec!["Not enough space for source status"]
        );
        assert_eq!(format_source_display(2, false, 500), vec!["Source: 500"]);

        assert_eq!(
            format_turret_display(1, false, Some("Break")),
            vec!["Not enough space for turret status"]
        );
        assert_eq!(format_turret_display(2, false, None), vec!["No Spell set."]);
        assert_eq!(
            format_turret_display(2, false, Some("Break")),
            vec!["Spell: Break", "Break"]
        );
        assert_eq!(
            format_turret_display(2, true, Some("Break")),
            vec!["Spell: Break\nBreak"]
        );
    }

    #[test]
    fn wheel_config_negative_guards_and_all_facings() {
        let neg = WheelConfig {
            base_speed: -5,
            bonus_speed: -10,
            stress_capacity: -2.0,
        };
        for f in Facing::ALL {
            let st = compute_wheel_status(f, true, &neg);
            assert_eq!(st.rpm_magnitude, 0.0);
            assert_eq!(st.stress_capacity, 0.0);
            assert_eq!(st.has_gold_block, gold_block_offset(f).is_some());
        }
        assert_eq!(gold_block_offset(Facing::South), Some([-1, 0, 0]));
        assert_eq!(gold_block_offset(Facing::West), Some([0, 0, -1]));
        assert!(is_gold_block_id("gold_block"));
    }

    #[test]
    fn potion_tank_edge_cases() {
        let mut empty = PotionTankState::new(0);
        assert_eq!(empty.fill("minecraft:healing", 100, false), 0);
        assert_eq!(empty.drain(100, false), (None, 0));

        let mut tank = PotionTankState::new(100);
        assert_eq!(tank.fill("minecraft:healing", 0, false), 0);
        assert_eq!(tank.fill("minecraft:healing", -50, false), 0);
        assert_eq!(tank.drain(0, false), (None, 0));
        assert_eq!(tank.drain(-10, false), (None, 0));
    }

    #[test]
    fn contraption_source_pool_zero_and_empty() {
        let mut empty = ContraptionSourcePool::default();
        assert_eq!(empty.total_source(), 0);
        assert_eq!(empty.max_source(), 0);
        assert_eq!(empty.transfer_rate(), 0);
        assert!(!empty.can_accept_source());
        assert!(empty.remove_source(0));
        assert!(!empty.remove_source(1));
        assert_eq!(empty.add_source(0), 0);
        assert_eq!(empty.add_source(50), 50);

        let mut creative_only = ContraptionSourcePool::new(vec![SourceJar::creative()]);
        assert_eq!(creative_only.add_source(500), 500);
        assert!(creative_only.remove_source(500_000));
        assert_eq!(creative_only.transfer_rate(), CREATIVE_SOURCE_AMOUNT);
    }
}
