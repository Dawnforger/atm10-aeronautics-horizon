#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_constants() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad/ID"));
        assert_eq!(FUEL_BURN_TICKS, 300);
        assert_eq!(RAIL_SIGNAL_STRENGTH, 10);
        assert_eq!(BRIDGE_LIGHT_LEVEL, 15);
    }

    #[test]
    fn direction_math_and_yaw() {
        assert_eq!(Dir::from_yaw(0.0), Dir::South);
        assert_eq!(Dir::from_yaw(90.0), Dir::West);
        assert_eq!(Dir::from_yaw(180.0), Dir::North);
        assert_eq!(Dir::from_yaw(-180.0), Dir::North);
        assert_eq!(Dir::from_yaw(-90.0), Dir::East);
        assert_eq!(Dir::from_yaw(270.0), Dir::East);

        for d in Dir::ALL {
            assert_eq!(d.clockwise().counter_clockwise(), d);
            assert_eq!(d.counter_clockwise().clockwise(), d);
            assert_eq!(d.opposite().opposite(), d);
            assert_eq!(Dir::parse(d.as_str()), Some(d));
        }

        assert_eq!(Dir::North.to_axis_td(), Dir::North);
        assert_eq!(Dir::South.to_axis_td(), Dir::North);
        assert_eq!(Dir::East.to_axis_td(), Dir::East);
        assert_eq!(Dir::West.to_axis_td(), Dir::East);
    }

    #[test]
    fn bridge_connection_full_truth_table() {
        use BridgeConnection::*;
        let cases = [
            ((false, false, false, false), MiddleNs),
            ((true, false, true, false), MiddleEw),
            ((false, true, false, true), MiddleNs),
            ((false, false, true, false), MiddleEw),
            ((true, false, false, false), MiddleEw),
            ((false, false, false, true), MiddleNs),
            ((false, true, false, false), MiddleNs),
            ((false, false, true, true), CornerSw),
            ((false, true, true, false), CornerSe),
            ((true, false, false, true), CornerNw),
            ((true, true, false, false), CornerNe),
            ((false, true, true, true), SideN),
            ((true, false, true, true), SideE),
            ((true, true, false, true), SideS),
            ((true, true, true, false), SideW),
            ((true, true, true, true), Base),
        ];
        for ((n, e, s, w), expected) in cases {
            assert_eq!(
                BridgeConnection::from_neighbors(n, e, s, w),
                expected,
                "neighbors ({n},{e},{s},{w})"
            );
        }
    }

    #[test]
    fn bridge_connection_cycle_and_roundtrip() {
        let mut c = BridgeConnection::Base;
        for i in 0..BridgeConnection::ALL.len() {
            assert_eq!(c, BridgeConnection::ALL[i]);
            assert_eq!(BridgeConnection::parse(c.as_str()), Some(c));
            c = c.cycle();
        }
        assert_eq!(c, BridgeConnection::Base);
    }

    #[test]
    fn rope_connection_full_truth_table() {
        use RopeConnection::*;
        let cases = [
            ((false, false, false, false), MiddleNs),
            ((true, false, true, false), MiddleEw),
            ((false, true, false, true), MiddleNs),
            ((false, false, true, false), MiddleEndS),
            ((true, false, false, false), MiddleEndN),
            ((false, false, false, true), MiddleEndW),
            ((false, true, false, false), MiddleEndE),
            ((false, false, true, true), CornerSw),
            ((false, true, true, false), CornerSe),
            ((true, false, false, true), CornerNw),
            ((true, true, false, false), CornerNe),
            ((false, true, true, true), SideN),
            ((true, false, true, true), SideE),
            ((true, true, false, true), SideS),
            ((true, true, true, false), SideW),
            ((true, true, true, true), Base),
        ];
        for ((n, e, s, w), expected) in cases {
            assert_eq!(
                RopeConnection::from_neighbors(n, e, s, w),
                expected,
                "neighbors ({n},{e},{s},{w})"
            );
        }
    }

    #[test]
    fn rope_pliers_toggle_and_locked_states() {
        use RopeConnection::*;
        assert_eq!(Base.pliers_toggle(), BaseToggled);
        assert_eq!(BaseToggled.pliers_toggle(), MiddleEw);
        assert_eq!(MiddleEw.pliers_toggle(), MiddleNs);
        assert_eq!(MiddleNs.pliers_toggle(), CornerSw);
        assert_eq!(CornerNe.pliers_toggle(), EndELeft);
        assert_eq!(CornerNw.pliers_toggle(), EndSLeft);
        assert_eq!(CornerSe.pliers_toggle(), EndWLeft);
        assert_eq!(CornerSw.pliers_toggle(), EndNLeft);
        assert_eq!(EndNLeft.pliers_toggle(), EndSRight);
        assert_eq!(EndNRight.pliers_toggle(), CornerNe);
        assert_eq!(EndELeft.pliers_toggle(), EndWRight);
        assert_eq!(EndERight.pliers_toggle(), BaseToggled);
        assert_eq!(EndSLeft.pliers_toggle(), EndNRight);
        assert_eq!(EndSRight.pliers_toggle(), CornerNw);
        assert_eq!(EndWLeft.pliers_toggle(), EndERight);
        assert_eq!(EndWRight.pliers_toggle(), CornerSe);
        for m in [MiddleEndN, MiddleEndE, MiddleEndS, MiddleEndW] {
            assert_eq!(m.pliers_toggle(), Base);
            assert!(!m.is_locked());
        }
        for s in [SideN, SideE, SideS, SideW] {
            assert_eq!(s.pliers_toggle(), BaseToggled);
            assert!(!s.is_locked());
        }
        for locked in [
            BaseToggled,
            EndNLeft,
            EndNRight,
            EndELeft,
            EndERight,
            EndSLeft,
            EndSRight,
            EndWLeft,
            EndWRight,
        ] {
            assert!(locked.is_locked(), "{locked:?} should be locked");
        }
        for c in RopeConnection::ALL {
            assert_eq!(RopeConnection::parse(c.as_str()), Some(c));
        }
    }

    #[test]
    fn stair_connections_and_extensions() {
        use StairConnection::*;
        assert_eq!(StairConnection::from_neighbors(Dir::North, false, false, false, false), Base);
        assert_eq!(StairConnection::from_neighbors(Dir::North, true, false, false, false), Left);
        assert_eq!(StairConnection::from_neighbors(Dir::North, false, false, true, false), Right);
        assert_eq!(StairConnection::from_neighbors(Dir::North, true, false, true, false), Double);

        assert_eq!(StairConnection::from_neighbors(Dir::South, true, false, false, false), Right);
        assert_eq!(StairConnection::from_neighbors(Dir::South, false, false, true, false), Left);
        assert_eq!(StairConnection::from_neighbors(Dir::South, true, false, true, false), Double);

        assert_eq!(StairConnection::from_neighbors(Dir::East, false, true, false, false), Left);
        assert_eq!(StairConnection::from_neighbors(Dir::East, false, false, false, true), Right);
        assert_eq!(StairConnection::from_neighbors(Dir::East, false, true, false, true), Double);

        assert_eq!(StairConnection::from_neighbors(Dir::West, false, true, false, false), Right);
        assert_eq!(StairConnection::from_neighbors(Dir::West, false, false, false, true), Left);
        assert_eq!(StairConnection::from_neighbors(Dir::West, false, true, false, true), Double);

        assert_eq!(clockwise_placement_facing(Dir::North), Dir::East);
        assert_eq!(bridge_extension_pos([10, 64, 10], Dir::North), [10, 64, 9]);
        assert_eq!(stair_extension_pos([10, 64, 10], Dir::East), [11, 65, 10]);
    }

    #[test]
    fn rail_bridge_redstone_rules() {
        assert_eq!(rail_signal(false), 0);
        assert_eq!(rail_signal(true), 10);
        assert_eq!(rail_interact(false, Some(REDSTONE_TORCH_ITEM_ID)), RailAction::PowerOn);
        assert_eq!(rail_interact(true, Some(REDSTONE_TORCH_ITEM_ID)), RailAction::Pass);
        assert_eq!(rail_interact(true, None), RailAction::PowerOffDropTorch);
        assert_eq!(rail_interact(true, Some("minecraft:air")), RailAction::PowerOffDropTorch);
        assert_eq!(rail_interact(false, None), RailAction::Pass);
        assert_eq!(rail_interact(true, Some("minecraft:stick")), RailAction::Pass);
    }

    #[test]
    fn pier_stacking_rules() {
        assert_eq!(next_pier_y(60, 320, |y| y <= 63), Some(64));
        assert_eq!(next_pier_y(60, 320, |_| false), Some(61));
        assert_eq!(next_pier_y(319, 320, |_| true), None);
    }

    #[test]
    fn light_placement_rules() {
        assert_eq!(light_state_for_support(BlockKind::Stair), LightState::Stair);
        assert_eq!(light_state_for_support(BlockKind::Bridge), LightState::Bridge);
        assert_eq!(light_state_for_support(BlockKind::RopeBridge), LightState::Bridge);

        assert_eq!(light_facing_for_bridge(BridgeConnection::Base), None);
        assert_eq!(light_facing_for_bridge(BridgeConnection::SideE), Some(Dir::South));
        assert_eq!(light_facing_for_bridge(BridgeConnection::MiddleEw), Some(Dir::North));
        assert_eq!(light_facing_for_bridge(BridgeConnection::MiddleNs), Some(Dir::East));
        assert_eq!(light_facing_for_bridge(BridgeConnection::CornerNw), Some(Dir::West));

        assert_eq!(light_facing_for_rope(RopeConnection::Base), None);
        assert_eq!(light_facing_for_rope(RopeConnection::BaseToggled), None);
        assert_eq!(light_facing_for_rope(RopeConnection::EndSRight), Some(Dir::East));
        assert_eq!(light_facing_for_rope(RopeConnection::EndWRight), Some(Dir::West));
        assert_eq!(light_facing_for_rope(RopeConnection::EndNLeft), Some(Dir::South));

        assert_eq!(light_facing_for_stair(StairConnection::Double, Dir::North), None);
        assert_eq!(light_facing_for_stair(StairConnection::Left, Dir::North), Some(Dir::West));
        assert_eq!(light_facing_for_stair(StairConnection::Right, Dir::North), Some(Dir::East));
        assert_eq!(light_facing_for_stair(StairConnection::Base, Dir::East), Some(Dir::South));
    }

    #[test]
    fn tool_and_sound_helpers() {
        assert!(is_pliers_or_shears(PLIERS_ITEM_ID));
        assert!(is_pliers_or_shears(SHEARS_ITEM_ID));
        assert!(!is_pliers_or_shears("minecraft:stick"));
        assert_eq!(BlockKind::LogBridge.extension_sound(), "minecraft:block.wood.place");
        assert_eq!(BlockKind::RopeBridge.extension_sound(), "minecraft:block.wood.place");
        assert_eq!(BlockKind::IronBridge.extension_sound(), "minecraft:block.metal.place");
        assert_eq!(BlockKind::Bridge.extension_sound(), "minecraft:block.stone.place");
        let s = status_summary(145, 69);
        assert!(s.contains("145"));
        assert!(s.contains("69"));
    }

    #[test]
    fn light_update_and_bridge_placement_rules() {
        // Light breaks when block below becomes air
        assert_eq!(light_update_down(true, None), LightUpdateAction::Break);
        assert_eq!(
            light_update_down(true, Some(BlockKind::Stair)),
            LightUpdateAction::Break
        );
        // Light switches state between stair and bridge
        assert_eq!(
            light_update_down(false, Some(BlockKind::Stair)),
            LightUpdateAction::SetLightState(LightState::Stair)
        );
        assert_eq!(
            light_update_down(false, Some(BlockKind::Bridge)),
            LightUpdateAction::SetLightState(LightState::Bridge)
        );
        assert_eq!(
            light_update_down(false, None),
            LightUpdateAction::SetLightState(LightState::Bridge)
        );

        // Bridge update_shape only reacts to horizontal bridge-family neighbors
        assert!(bridge_should_update(true, Some(BlockKind::Bridge)));
        assert!(bridge_should_update(true, Some(BlockKind::LogBridge)));
        assert!(bridge_should_update(true, Some(BlockKind::IronBridge)));
        assert!(!bridge_should_update(false, Some(BlockKind::Bridge)));
        assert!(!bridge_should_update(true, Some(BlockKind::Pier)));
        assert!(!bridge_should_update(true, None));

        // Upstream refuses stacking bridge/rope/stair directly on same family
        assert!(placement_blocked_by_below(BlockKind::Bridge, Some(BlockKind::IronBridge)));
        assert!(placement_blocked_by_below(BlockKind::LogBridge, Some(BlockKind::Bridge)));
        assert!(placement_blocked_by_below(BlockKind::RopeBridge, Some(BlockKind::BambooBridge)));
        assert!(placement_blocked_by_below(BlockKind::Stair, Some(BlockKind::Stair)));
        assert!(!placement_blocked_by_below(BlockKind::Bridge, Some(BlockKind::Pier)));
        assert!(!placement_blocked_by_below(BlockKind::Bridge, Some(BlockKind::RopeBridge)));
        assert!(!placement_blocked_by_below(BlockKind::Pier, Some(BlockKind::Pier)));
        assert!(!placement_blocked_by_below(BlockKind::Light, Some(BlockKind::Bridge)));
    }
}
