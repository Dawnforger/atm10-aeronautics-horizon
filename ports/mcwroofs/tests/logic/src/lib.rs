#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_prefix_helpers() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(ROOFING_HAMMER_ID));
        assert!(is_valid_id(RAIN_GUTTER_ITEM_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BadCase"));
        assert_eq!(strip_mod_prefix("mcwroofs:oak_roof"), "oak_roof");
        assert_eq!(strip_mod_prefix("oak_roof"), "oak_roof");
    }

    #[test]
    fn facing_rotations_mirrors_and_yaw() {
        assert_eq!(Facing::North.cw(), Facing::East);
        assert_eq!(Facing::East.cw(), Facing::South);
        assert_eq!(Facing::South.cw(), Facing::West);
        assert_eq!(Facing::West.cw(), Facing::North);
        for f in Facing::ALL {
            assert_eq!(f.cw().ccw(), f);
            assert_eq!(f.opposite().opposite(), f);
            assert_eq!(f.rotate(Turn::Cw180), f.opposite());
            assert_eq!(f.rotate(Turn::Cw90), f.cw());
            assert_eq!(f.rotate(Turn::Ccw90), f.ccw());
            assert_eq!(Facing::parse(f.as_str()), Some(f));
        }
        assert_eq!(Facing::North.mirror(Flip::LeftRight), Facing::South);
        assert_eq!(Facing::East.mirror(Flip::LeftRight), Facing::East);
        assert_eq!(Facing::East.mirror(Flip::FrontBack), Facing::West);
        assert_eq!(Facing::North.mirror(Flip::FrontBack), Facing::North);

        assert_eq!(Facing::from_yaw(0.0), Facing::South);
        assert_eq!(Facing::from_yaw(90.0), Facing::West);
        assert_eq!(Facing::from_yaw(180.0), Facing::North);
        assert_eq!(Facing::from_yaw(270.0), Facing::East);
        assert_eq!(Facing::from_yaw(-90.0), Facing::East);
        assert_eq!(Facing::from_yaw(360.0), Facing::South);
    }

    #[test]
    fn stairs_shape_cycle_matches_upstream_roof_block() {
        let mut s = StairsShape::Straight;
        let seen = (0..5)
            .map(|_| {
                let cur = s;
                s = s.cycle();
                cur
            })
            .collect::<Vec<_>>();
        assert_eq!(
            seen,
            vec![
                StairsShape::Straight,
                StairsShape::InnerLeft,
                StairsShape::InnerRight,
                StairsShape::OuterLeft,
                StairsShape::OuterRight,
            ]
        );
        assert_eq!(s, StairsShape::Straight);
        assert_eq!(
            StairsShape::InnerLeft.mirror_with_facing(Facing::North, Flip::LeftRight),
            StairsShape::InnerRight
        );
        assert_eq!(
            StairsShape::OuterLeft.mirror_with_facing(Facing::North, Flip::FrontBack),
            StairsShape::OuterLeft
        );
    }

    #[test]
    fn compute_roof_shape_corners_and_half_checks() {
        // Outer left when front neighbor faces CCW and same half.
        assert_eq!(
            compute_roof_shape(
                Facing::North,
                Half::Bottom,
                Some(NeighborRoof { facing: Facing::West, half: Half::Bottom }),
                None,
                |_| true
            ),
            StairsShape::OuterLeft
        );
        // Outer right when front neighbor faces CW and same half.
        assert_eq!(
            compute_roof_shape(
                Facing::North,
                Half::Bottom,
                Some(NeighborRoof { facing: Facing::East, half: Half::Bottom }),
                None,
                |_| true
            ),
            StairsShape::OuterRight
        );
        // Inner left when back neighbor faces CCW and same half.
        assert_eq!(
            compute_roof_shape(
                Facing::North,
                Half::Top,
                None,
                Some(NeighborRoof { facing: Facing::West, half: Half::Top }),
                |_| true
            ),
            StairsShape::InnerLeft
        );
        // Inner right when back neighbor faces CW and same half.
        assert_eq!(
            compute_roof_shape(
                Facing::North,
                Half::Top,
                None,
                Some(NeighborRoof { facing: Facing::East, half: Half::Top }),
                |_| true
            ),
            StairsShape::InnerRight
        );
        // Mismatched half stays straight.
        assert_eq!(
            compute_roof_shape(
                Facing::North,
                Half::Bottom,
                Some(NeighborRoof { facing: Facing::West, half: Half::Top }),
                None,
                |_| true
            ),
            StairsShape::Straight
        );
        // can_take_shape = false suppresses corner.
        assert_eq!(
            compute_roof_shape(
                Facing::North,
                Half::Bottom,
                Some(NeighborRoof { facing: Facing::West, half: Half::Bottom }),
                None,
                |_| false
            ),
            StairsShape::Straight
        );
    }

    #[test]
    fn roof_part_all_16_truth_table_and_cycle() {
        // Verify full 16-step cycle closes cleanly and every variant round-trips.
        let mut p = RoofPart::Pyramid;
        let mut visited = Vec::new();
        for _ in 0..16 {
            assert_eq!(RoofPart::parse(p.as_str()), Some(p));
            visited.push(p);
            p = p.cycle();
        }
        assert_eq!(visited.len(), 16);
        assert_eq!(p, RoofPart::Pyramid);
        assert_eq!(visited, RoofPart::ALL);

        // Exhaustive 16-entry truth table verified against RoofTopNew.getRoofPart bytecode.
        let cases = [
            ((false, true, false, true), RoofPart::Switched90),
            ((true, true, true, true), RoofPart::FourWay),
            ((true, false, false, true), RoofPart::TopOuter0),
            ((true, true, false, false), RoofPart::TopOuter90),
            ((false, true, true, false), RoofPart::TopOuter180),
            ((false, false, true, true), RoofPart::TopOuter270),
            ((true, false, false, false), RoofPart::TopEnd0),
            ((false, true, false, false), RoofPart::TopEnd90),
            ((false, false, true, false), RoofPart::TopEnd180),
            ((false, false, false, true), RoofPart::TopEnd270),
            ((true, true, true, false), RoofPart::ThreeWay0),
            ((false, true, true, true), RoofPart::ThreeWay90),
            ((true, false, true, true), RoofPart::ThreeWay180),
            ((true, true, false, true), RoofPart::ThreeWay270),
            ((true, false, true, false), RoofPart::Switched0),
            ((false, false, false, false), RoofPart::Switched0),
        ];
        for ((n, e, s, w), expected) in cases {
            assert_eq!(
                RoofPart::from_neighbors(n, e, s, w),
                expected,
                "mismatch for N={n} E={e} S={s} W={w}"
            );
        }
    }

    #[test]
    fn roof_kind_connection_isolation() {
        assert!(RoofKind::BaseRoof.connects_roof_shape(RoofKind::BaseRoof));
        assert!(!RoofKind::BaseRoof.connects_roof_shape(RoofKind::Lower));
        assert!(!RoofKind::BaseRoof.connects_roof_shape(RoofKind::Steep));
        assert!(!RoofKind::BaseRoof.connects_roof_shape(RoofKind::SteepRoof));
        assert!(RoofKind::Awning.connects_awning_shape(RoofKind::Awning));
        assert!(RoofKind::Awning.connects_awning_shape(RoofKind::RainGutter));
        assert!(RoofKind::RainGutter.connects_awning_shape(RoofKind::Awning));
        assert!(!RoofKind::Awning.connects_awning_shape(RoofKind::GutterTall));
    }

    #[test]
    fn placement_half_matches_stairs() {
        assert_eq!(placement_half(true, false, 0.2), Half::Top);
        assert_eq!(placement_half(false, true, 0.9), Half::Bottom);
        assert_eq!(placement_half(false, false, 0.75), Half::Top);
        assert_eq!(placement_half(false, false, 0.25), Half::Bottom);
        assert_eq!(placement_half(false, false, 0.5), Half::Bottom);
    }

    #[test]
    fn awning_and_roof_glass_interactions() {
        assert_eq!(
            roof_glass_interaction(Some(ROOFING_HAMMER_ID), Facing::North, false),
            RoofGlassAction::CycleFacing(Facing::East)
        );
        assert_eq!(
            roof_glass_interaction(None, Facing::North, false),
            RoofGlassAction::ToggleOpen(true)
        );
        assert_eq!(
            roof_glass_interaction(Some("minecraft:stick"), Facing::East, true),
            RoofGlassAction::ToggleOpen(false)
        );

        assert_eq!(
            awning_interaction(Some(ROOFING_HAMMER_ID), StairsShape::Straight),
            AwningAction::CycleShape(StairsShape::InnerLeft)
        );
        assert_eq!(
            awning_interaction(Some("minecraft:red_dye"), StairsShape::Straight),
            AwningAction::Dye("mcwroofs:red_striped_awning")
        );
        assert_eq!(
            awning_interaction(Some("minecraft:white_dye"), StairsShape::Straight),
            AwningAction::None
        );
    }

    #[test]
    fn rain_gutter_and_tall_gutter_interactions() {
        assert_eq!(
            rain_gutter_interaction(Some(ROOFING_HAMMER_ID), false, StairsShape::OuterRight, false),
            GutterAction::CycleShape(StairsShape::Straight)
        );
        assert_eq!(
            rain_gutter_interaction(Some("minecraft:water_bucket"), false, StairsShape::Straight, false),
            GutterAction::FillFromWaterBucket
        );
        assert_eq!(
            rain_gutter_interaction(Some("minecraft:water_bucket"), false, StairsShape::Straight, true),
            GutterAction::None
        );
        assert_eq!(
            rain_gutter_interaction(Some("minecraft:bucket"), false, StairsShape::Straight, true),
            GutterAction::EmptyToBucket
        );
        assert_eq!(
            rain_gutter_interaction(Some("minecraft:glass_bottle"), false, StairsShape::Straight, true),
            GutterAction::EmptyToGlassBottle
        );
        assert_eq!(
            rain_gutter_interaction(Some("minecraft:potion"), true, StairsShape::Straight, false),
            GutterAction::FillFromWaterPotion
        );
        assert_eq!(
            rain_gutter_interaction(Some("minecraft:potion"), false, StairsShape::Straight, false),
            GutterAction::None
        );
        assert_eq!(
            rain_gutter_interaction(Some("minecraft:white_dye"), false, StairsShape::Straight, false),
            GutterAction::Dye("mcwroofs:gutter_base_white")
        );
        assert_eq!(
            gutter_tall_interaction(Some("minecraft:blue_dye"), false, true),
            GutterAction::Dye("mcwroofs:gutter_middle_blue")
        );
        assert_eq!(
            gutter_tall_interaction(Some(ROOFING_HAMMER_ID), false, false),
            GutterAction::None
        );
    }

    #[test]
    fn rain_gutter_weather_rules_and_constants() {
        assert_eq!(gutter_rain_decision(true, false), GutterRainAction::FillAndSpread);
        assert_eq!(gutter_rain_decision(false, true), GutterRainAction::DrainAndClear);
        assert_eq!(gutter_rain_decision(true, true), GutterRainAction::NoChange);
        assert_eq!(gutter_rain_decision(false, false), GutterRainAction::NoChange);
        assert_eq!(FUEL_BURN_TICKS, 300);
        assert_eq!(GUTTER_RAIN_ABOVE_OFFSET, 30);
        assert_eq!(GUTTER_SPREAD_DELAY_TICKS, 6);

        let all_dyes = [
            "white", "light_gray", "gray", "black", "brown", "red", "orange", "yellow",
            "lime", "green", "cyan", "light_blue", "blue", "purple", "magenta", "pink",
        ];
        for dye in all_dyes {
            let item = format!("minecraft:{dye}_dye");
            assert!(dyed_gutter_base_block(&item).is_some(), "missing base gutter dye {dye}");
            assert!(dyed_gutter_middle_block(&item).is_some(), "missing middle gutter dye {dye}");
            if dye == "white" {
                assert!(dyed_awning_block(&item).is_none());
            } else {
                assert!(dyed_awning_block(&item).is_some(), "missing awning dye {dye}");
            }
        }

        let summary = format_summary(605, 148, 2);
        assert!(summary.contains("605 blocks"));
        assert!(summary.contains("607 items"));
        assert!(summary.contains("148 furnace-fuel blocks @ 300 ticks"));
    }

    #[test]
    fn rain_gutter_and_tall_gutter_shape_indices_cover_all_states_in_bounds() {
        let check_box = |b: &[f64; 6], label: &str| {
            assert!(b[0] >= 0.0 && b[1] >= 0.0 && b[2] >= 0.0, "negative min in {label}: {b:?}");
            assert!(b[3] <= 1.0 && b[4] <= 1.0 && b[5] <= 1.0, "max > 1 in {label}: {b:?}");
            assert!(b[0] < b[3] && b[1] < b[4] && b[2] < b[5], "degenerate box in {label}: {b:?}");
        };

        for (i, group) in RAIN_GUTTER_SHAPES.iter().enumerate() {
            assert!(!group.is_empty());
            for b in *group {
                check_box(b, &format!("RAIN_GUTTER_SHAPES[{i}]"));
            }
        }
        let mut seen_rg = std::collections::HashSet::new();
        for f in Facing::ALL {
            for s in StairsShape::ALL {
                let idx = rain_gutter_shape_index(f, s);
                assert!(idx < RAIN_GUTTER_SHAPES.len());
                seen_rg.insert(idx);
            }
        }
        assert_eq!(seen_rg.len(), 12, "all 12 RainGutter shape buckets must be reachable");

        for (i, group) in GUTTER_TALL_SHAPES.iter().enumerate() {
            assert!(!group.is_empty());
            for b in *group {
                check_box(b, &format!("GUTTER_TALL_SHAPES[{i}]"));
            }
        }
        let mut seen_gt = std::collections::HashSet::new();
        for above in [false, true] {
            for below in [false, true] {
                for f in Facing::ALL {
                    let idx = gutter_tall_shape_index(above, below, f);
                    assert!(idx < GUTTER_TALL_SHAPES.len());
                    seen_gt.insert(idx);
                }
            }
        }
        assert_eq!(seen_gt.len(), 12, "all 12 GutterTall shape buckets must be reachable");

        for f in Facing::ALL {
            for b in &roof_glass_closed_shapes(f) {
                check_box(b, &format!("roof_glass_closed_shapes({f:?})"));
            }
        }
        check_box(&AWNING_SHAPE, "AWNING_SHAPE");
        check_box(&LOWER_BOTTOM_SHAPE, "LOWER_BOTTOM_SHAPE");
        check_box(&LOWER_TOP_SHAPE, "LOWER_TOP_SHAPE");
        check_box(&ROOF_TOP_SHAPE, "ROOF_TOP_SHAPE");
    }
}
