#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{self, catalog, AttachFace, CandyPart, ClickedFace, Facing, GarlandShape, PlacementOrient};
    use std::collections::BTreeSet;

    #[test]
    fn mod_id_and_constants_match_upstream() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("Invalid Upper"));
        assert_eq!(rules::BLOCK_COUNT, 334);
        assert_eq!(rules::ITEM_COUNT, 335);
        assert_eq!(rules::RECIPE_COUNT, 327);
        assert_eq!(rules::LOOT_TABLE_COUNT, 334);
        assert_eq!(rules::ADVANCEMENT_COUNT, 83);
        assert_eq!(rules::HALLOWEEN_TAB_COUNT, 79);
        assert_eq!(rules::CHRISTMAS_TAB_COUNT, 248);
        assert_eq!(rules::LEAVES_FLAMMABILITY, 30);
        assert_eq!(rules::LEAVES_FIRE_SPREAD, 60);
        assert_eq!(rules::FUEL_ITEM_BLOCK_BURN_TICKS, 120);
        assert_eq!(rules::CANDY_CANE_NUTRITION, 2);
        assert!((rules::CANDY_CANE_SATURATION_MOD - 0.2).abs() < 1e-6);
        assert!((rules::CANDY_CANE_SATURATION - 0.8).abs() < 1e-6);
        assert!((rules::CANDY_CANE_CONSUME_SECONDS - 0.8).abs() < 1e-6);
    }

    #[test]
    fn catalog_lists_are_sorted_unique_and_disjoint() {
        let lists: &[(&str, &[&str])] = &[
            ("TOGGLE_SWAP_BLOCKS", catalog::TOGGLE_SWAP_BLOCKS),
            ("STRING_LIGHTS", catalog::STRING_LIGHTS),
            ("GARLANDS", catalog::GARLANDS),
            ("SLIM_CANES", catalog::SLIM_CANES),
            ("FLAMMABLE_LEAVES_FULL", catalog::FLAMMABLE_LEAVES_FULL),
            ("FLAMMABLE_LEAVES_CARPETS", catalog::FLAMMABLE_LEAVES_CARPETS),
            ("PLAIN_FACING_CLOCKWISE", catalog::PLAIN_FACING_CLOCKWISE),
            ("FACE_ATTACHED_PLAIN", catalog::FACE_ATTACHED_PLAIN),
        ];

        let mut seen = BTreeSet::new();
        for (name, slice) in lists {
            let mut prev = None;
            for id in *slice {
                assert!(id.starts_with("mcwholidays:"), "{name}: bad prefix {id}");
                assert!(rules::is_valid_id(id), "{name}: invalid id {id}");
                if let Some(p) = prev {
                    assert!(p < *id, "{name}: not strictly sorted at {id}");
                }
                prev = Some(*id);
                assert!(seen.insert(*id), "duplicate block {id} across {name}");
            }
        }
        assert!(seen.insert(catalog::SIX_DIRECTIONAL_WEB));
        assert!(seen.insert(catalog::UNMELTABLE_SNOW));
        // Total blocks wired with Rust Parts: 15+21+48+4+7+7+162+19+1+1 = 285.
        assert_eq!(seen.len(), 285);
        assert_eq!(rules::TOGGLE_DESC_KEY, "mcwholidays.toggle.desc");
        assert_eq!(rules::TOGGLE_DESC_COLOR, 0xFFAA_AAAA);
        assert_eq!(rules::COBWEB_SLOWDOWN[0], 0.25);
        assert_eq!(catalog::CANDY_CANE, "mcwholidays:candy_cane");
        assert_eq!(Facing::North.step(), [0, 0, -1]);
        assert_eq!(Facing::South.step(), [0, 0, 1]);
        assert_eq!(Facing::East.step(), [1, 0, 0]);
        assert_eq!(Facing::West.step(), [-1, 0, 0]);
        assert_eq!(AttachFace::Floor.as_str(), "floor");
        assert_eq!(AttachFace::Wall.as_str(), "wall");
        assert_eq!(AttachFace::Ceiling.as_str(), "ceiling");
        assert_eq!(GarlandShape::Straight.as_str(), "straight");
        assert_eq!(GarlandShape::InnerLeft.as_str(), "inner_left");
        assert_eq!(GarlandShape::InnerRight.as_str(), "inner_right");
        assert_eq!(GarlandShape::OuterLeft.as_str(), "outer_left");
        assert_eq!(GarlandShape::OuterRight.as_str(), "outer_right");
        assert_eq!(
            rules::compute_placement(PlacementOrient::FaceAttached, 0.0, ClickedFace::North),
            (Some(AttachFace::Wall), Facing::North)
        );
        assert_eq!(
            rules::compute_placement(PlacementOrient::FaceAttached, 0.0, ClickedFace::South),
            (Some(AttachFace::Wall), Facing::South)
        );
        assert_eq!(
            rules::compute_placement(PlacementOrient::FaceAttached, 0.0, ClickedFace::East),
            (Some(AttachFace::Wall), Facing::East)
        );
    }

    #[test]
    fn ghost_cycles_through_all_three_states() {
        let s0 = "mcwholidays:ghost";
        let s1 = rules::toggle_block_target(s0).unwrap();
        let s2 = rules::toggle_block_target(s1).unwrap();
        let s3 = rules::toggle_block_target(s2).unwrap();
        assert_eq!(s1, "mcwholidays:happy_ghost");
        assert_eq!(s2, "mcwholidays:haunting_ghost");
        assert_eq!(s3, s0);
    }

    #[test]
    fn bat_toggles_between_sleeping_and_awake() {
        assert_eq!(
            rules::toggle_block_target("mcwholidays:bat_sleeping"),
            Some("mcwholidays:bat_awake")
        );
        assert_eq!(
            rules::toggle_block_target("mcwholidays:bat_awake"),
            Some("mcwholidays:bat_sleeping")
        );
    }

    #[test]
    fn all_five_stocking_pairs_toggle_symmetrically() {
        for color in ["red", "white", "blue", "green", "brown"] {
            let single = format!("mcwholidays:{color}_stocking");
            let couple = format!("mcwholidays:couple_{color}_stockings");
            assert_eq!(rules::toggle_block_target(&single), Some(couple.as_str()));
            assert_eq!(rules::toggle_block_target(&couple), Some(single.as_str()));
            assert!(rules::is_toggle_info_item(&single));
            assert!(rules::is_toggle_info_item(&couple));
        }
        assert_eq!(rules::toggle_block_target("mcwholidays:small_pumpkin"), None);
        assert!(!rules::is_toggle_info_item("mcwholidays:small_pumpkin"));
    }

    #[test]
    fn every_toggle_swap_block_is_a_toggle_info_item() {
        for id in catalog::TOGGLE_SWAP_BLOCKS {
            assert!(rules::toggle_block_target(id).is_some(), "missing toggle target for {id}");
            assert!(rules::is_toggle_info_item(id), "missing toggle tooltip for {id}");
        }
    }

    #[test]
    fn string_lights_toggle_twinkle_flag() {
        assert!(!rules::toggle_twinkle(true));
        assert!(rules::toggle_twinkle(false));
        assert_eq!(catalog::STRING_LIGHTS.len(), 21);
        for id in catalog::STRING_LIGHTS {
            assert!(rules::is_string_light(id));
        }
        assert!(!rules::is_string_light("mcwholidays:garland"));
    }

    #[test]
    fn facing_rotations_axis_and_yaw_conversion() {
        for dir in Facing::ALL {
            assert_eq!(dir.opposite().opposite(), dir);
            assert_eq!(dir.clockwise().counter_clockwise(), dir);
            assert_eq!(dir.clockwise().clockwise(), dir.opposite());
            assert_eq!(Facing::parse(dir.as_str()), Some(dir));
            assert!(dir.same_axis(dir));
            assert!(dir.same_axis(dir.opposite()));
            assert!(!dir.same_axis(dir.clockwise()));
        }
        assert_eq!(Facing::from_yaw(0.0), Facing::South);
        assert_eq!(Facing::from_yaw(90.0), Facing::West);
        assert_eq!(Facing::from_yaw(180.0), Facing::North);
        assert_eq!(Facing::from_yaw(-90.0), Facing::East);
        assert_eq!(Facing::from_yaw(270.0), Facing::East);
        assert_eq!(Facing::from_yaw(360.0), Facing::South);
        assert_eq!(Facing::parse("up"), None);
    }

    #[test]
    fn placement_orientations_match_java_block_classes() {
        // Yaw 180 = facing North.
        assert_eq!(
            rules::compute_placement(PlacementOrient::Clockwise, 180.0, ClickedFace::Up),
            (None, Facing::East)
        );
        assert_eq!(
            rules::compute_placement(PlacementOrient::Horizontal, 180.0, ClickedFace::Up),
            (None, Facing::North)
        );
        assert_eq!(
            rules::compute_placement(PlacementOrient::Opposite, 180.0, ClickedFace::Up),
            (None, Facing::South)
        );
        assert_eq!(
            rules::compute_placement(PlacementOrient::FaceAttached, 180.0, ClickedFace::Up),
            (Some(AttachFace::Floor), Facing::North)
        );
        assert_eq!(
            rules::compute_placement(PlacementOrient::FaceAttached, 180.0, ClickedFace::Down),
            (Some(AttachFace::Ceiling), Facing::North)
        );
        assert_eq!(
            rules::compute_placement(PlacementOrient::FaceAttached, 180.0, ClickedFace::West),
            (Some(AttachFace::Wall), Facing::West)
        );
    }

    #[test]
    fn garland_shape_matches_stair_corner_rules() {
        // No neighbors -> straight
        assert_eq!(
            rules::compute_garland_shape(Facing::North, None, None),
            GarlandShape::Straight
        );
        // Same axis neighbors -> straight
        assert_eq!(
            rules::compute_garland_shape(Facing::North, Some(Facing::South), Some(Facing::North)),
            GarlandShape::Straight
        );
        // Front neighbor perpendicular CCW (West for North) -> outer_left
        assert_eq!(
            rules::compute_garland_shape(Facing::North, Some(Facing::West), None),
            GarlandShape::OuterLeft
        );
        // Front neighbor perpendicular CW (East for North) -> outer_right
        assert_eq!(
            rules::compute_garland_shape(Facing::North, Some(Facing::East), None),
            GarlandShape::OuterRight
        );
        // Back neighbor perpendicular CCW (West for North) -> inner_left
        assert_eq!(
            rules::compute_garland_shape(Facing::North, None, Some(Facing::West)),
            GarlandShape::InnerLeft
        );
        // Back neighbor perpendicular CW (East for North) -> inner_right
        assert_eq!(
            rules::compute_garland_shape(Facing::North, None, Some(Facing::East)),
            GarlandShape::InnerRight
        );
        // Front neighbor takes precedence over back neighbor (matches Java early return).
        assert_eq!(
            rules::compute_garland_shape(Facing::South, Some(Facing::East), Some(Facing::West)),
            GarlandShape::OuterLeft
        );
    }

    #[test]
    fn slim_cane_vertical_part_rules() {
        assert_eq!(rules::compute_candy_part(true, true), CandyPart::Bottom);
        assert_eq!(rules::compute_candy_part(true, false), CandyPart::Bottom);
        assert_eq!(rules::compute_candy_part(false, true), CandyPart::Top);
        assert_eq!(rules::compute_candy_part(false, false), CandyPart::Top);
        assert_eq!(CandyPart::Bottom.as_str(), "bottom");
        assert_eq!(CandyPart::Top.as_str(), "top");
    }

    #[test]
    fn lookup_predicates_cover_all_special_families() {
        assert!(rules::is_garland("mcwholidays:garland"));
        assert!(rules::is_garland("mcwholidays:white_wavy_garland_yellow_lights"));
        assert!(!rules::is_garland("mcwholidays:red_present"));

        assert!(rules::is_slim_cane("mcwholidays:red_candy_cane_slim"));
        assert!(!rules::is_slim_cane("mcwholidays:candy_cane"));

        assert!(rules::is_flammable_leaves("mcwholidays:yellow_oak_leaves"));
        assert!(rules::is_flammable_leaves("mcwholidays:snowy_spruce_leaves_carpet"));
        assert!(!rules::is_flammable_leaves("mcwholidays:snowy_grass"));

        assert_eq!(
            rules::format_facing_state("mcwholidays:bat_awake", Facing::East),
            "mcwholidays:bat_awake[facing=east]"
        );
    }

    #[test]
    fn garland_shape_exhaustive_all_facings_and_neighbors() {
        for f in Facing::ALL {
            assert_eq!(rules::compute_garland_shape(f, None, None), GarlandShape::Straight);
            assert_eq!(rules::compute_garland_shape(f, Some(f), Some(f.opposite())), GarlandShape::Straight);
            assert_eq!(
                rules::compute_garland_shape(f, Some(f.counter_clockwise()), None),
                GarlandShape::OuterLeft
            );
            assert_eq!(
                rules::compute_garland_shape(f, Some(f.clockwise()), None),
                GarlandShape::OuterRight
            );
            assert_eq!(
                rules::compute_garland_shape(f, None, Some(f.counter_clockwise())),
                GarlandShape::InnerLeft
            );
            assert_eq!(
                rules::compute_garland_shape(f, None, Some(f.clockwise())),
                GarlandShape::InnerRight
            );
            // Front perpendicular always takes precedence over back perpendicular.
            assert_eq!(
                rules::compute_garland_shape(f, Some(f.clockwise()), Some(f.counter_clockwise())),
                GarlandShape::OuterRight
            );
        }
    }

    #[test]
    fn all_toggle_cycles_terminate_and_avoid_family_overlap() {
        for id in catalog::TOGGLE_SWAP_BLOCKS {
            let mut cur = *id;
            let mut steps = 0;
            loop {
                cur = rules::toggle_block_target(cur).expect("closed toggle cycle");
                steps += 1;
                assert!(steps <= 3, "toggle cycle for {id} exceeded length 3");
                if cur == *id {
                    break;
                }
            }
            assert!(steps == 2 || steps == 3);
            assert!(!rules::is_string_light(id));
            assert!(!rules::is_garland(id));
            assert!(!rules::is_slim_cane(id));
        }
    }

    #[test]
    fn id_validation_and_facing_strings_handle_edge_cases() {
        assert!(rules::is_valid_id("mcwholidays:orn_red_garland"));
        assert!(rules::is_valid_id("mcwholidays:bat_wall_deco_1"));
        assert!(!rules::is_valid_id("mcwholidays:BadCase"));
        assert!(!rules::is_valid_id("mcwholidays:has space"));
        assert!(!rules::is_valid_id("mcwholidays:slash/bad"));
        for f in Facing::ALL {
            assert_eq!(Facing::parse(f.as_str()), Some(f));
            assert!(rules::format_facing_state("mcwholidays:ghost", f).ends_with(&format!("[facing={}]", f.as_str())));
        }
    }
}
