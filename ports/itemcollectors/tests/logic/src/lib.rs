//! Standalone pure-Rust unit tests for `itemcollectors::rules`.

#[path = "../../../mod/src/rules.rs"]
pub mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn default_config_matches_upstream_item_collectors() {
        let cfg = CollectorConfig::default();
        assert_eq!(cfg.basic_max_range, 5);
        assert!(!cfg.basic_filter);
        assert_eq!(cfg.advanced_max_range, 7);
        assert!(cfg.advanced_filter);
    }

    #[test]
    fn initial_ranges_are_ceil_half_of_max() {
        let cfg = CollectorConfig::default();
        let basic = CollectorState::with_config(CollectorKind::Basic, cfg);
        assert_eq!((basic.range_x, basic.range_y, basic.range_z), (3, 3, 3));
        assert!(!basic.filter_whitelist);
        assert!(basic.filter_durability);
        assert!(!basic.show_area);

        let adv = CollectorState::with_config(CollectorKind::Advanced, cfg);
        assert_eq!((adv.range_x, adv.range_y, adv.range_z), (4, 4, 4));
        assert!(!adv.filter_whitelist);
        assert!(adv.filter_durability);
        assert!(!adv.show_area);

        let even_cfg = CollectorConfig {
            basic_max_range: 6,
            advanced_max_range: 10,
            ..cfg
        };
        assert_eq!(CollectorKind::Basic.initial_range(even_cfg), 3);
        assert_eq!(CollectorKind::Advanced.initial_range(even_cfg), 5);
    }

    #[test]
    fn config_normalization_clamps_ranges_to_1_10() {
        let low = CollectorConfig {
            basic_max_range: 0,
            advanced_max_range: -5,
            ..Default::default()
        }
        .normalized();
        assert_eq!(low.basic_max_range, 1);
        assert_eq!(low.advanced_max_range, 1);

        let high = CollectorConfig {
            basic_max_range: 99,
            advanced_max_range: 42,
            ..Default::default()
        }
        .normalized();
        assert_eq!(high.basic_max_range, 10);
        assert_eq!(high.advanced_max_range, 10);
    }

    #[test]
    fn range_setters_clamp_and_report_changes() {
        let cfg = CollectorConfig::default();
        let mut basic = CollectorState::with_config(CollectorKind::Basic, cfg);
        assert!(basic.set_range_x(5, cfg));
        assert!(!basic.set_range_x(5, cfg));
        assert!(!basic.set_range_x(99, cfg)); // clamped to 5 -> unchanged
        assert_eq!(basic.range_x, 5);

        assert!(basic.set_range_y(0, cfg)); // clamped to 1
        assert_eq!(basic.range_y, 1);
        assert!(!basic.adjust_range(Axis::Y, -1, cfg));
        assert_eq!(basic.range_y, 1);

        assert!(basic.adjust_range(Axis::Z, 2, cfg));
        assert_eq!(basic.range_z, 5);
        assert!(!basic.adjust_range(Axis::Z, 1, cfg));
    }

    #[test]
    fn facing_placement_and_output_pos_match_clicked_face_opposite() {
        assert_eq!(Facing::from_clicked_face([0, 1, 0]), Facing::Down);
        assert_eq!(Facing::from_clicked_face([0, -1, 0]), Facing::Up);
        assert_eq!(Facing::from_clicked_face([0, 0, 1]), Facing::North);
        assert_eq!(Facing::from_clicked_face([0, 0, -1]), Facing::South);
        assert_eq!(Facing::from_clicked_face([1, 0, 0]), Facing::West);
        assert_eq!(Facing::from_clicked_face([-1, 0, 0]), Facing::East);

        let pos = [10, 64, -5];
        assert_eq!(Facing::Down.output_pos(pos), [10, 63, -5]);
        assert_eq!(Facing::Up.output_pos(pos), [10, 65, -5]);
        assert_eq!(Facing::North.output_pos(pos), [10, 64, -6]);
        assert_eq!(Facing::South.output_pos(pos), [10, 64, -4]);
        assert_eq!(Facing::West.output_pos(pos), [9, 64, -5]);
        assert_eq!(Facing::East.output_pos(pos), [11, 64, -5]);

        for f in [
            Facing::Down,
            Facing::Up,
            Facing::North,
            Facing::South,
            Facing::West,
            Facing::East,
        ] {
            assert_eq!(Facing::parse(f.as_str()), Some(f));
            assert_eq!(f.opposite().opposite(), f);
        }
    }

    #[test]
    fn basic_collector_accepts_all_non_empty_items_regardless_of_filter_flags() {
        let cfg = CollectorConfig::default();
        let mut basic = CollectorState::with_config(CollectorKind::Basic, cfg);
        basic.filter_whitelist = true;
        assert!(basic.matches_filter("minecraft:cobblestone", "", cfg));
        assert!(basic.matches_filter("minecraft:diamond_pickaxe", "dmg=10", cfg));
        assert!(!basic.matches_filter("", "", cfg));
        assert!(!basic.apply_action(CollectorAction::ToggleWhitelist, cfg));
        assert!(!basic.apply_action(CollectorAction::ToggleDurability, cfg));
        assert!(basic.apply_action(CollectorAction::ToggleShowArea, cfg));
        assert!(basic.show_area);
    }

    #[test]
    fn advanced_filter_blacklist_and_whitelist_semantics() {
        let cfg = CollectorConfig::default();
        let mut adv = CollectorState::with_config(CollectorKind::Advanced, cfg);
        // Default: empty blacklist allows everything.
        assert!(adv.matches_filter("minecraft:dirt", "", cfg));
        assert!(adv.matches_filter("minecraft:diamond", "", cfg));

        // Add dirt to blacklist.
        assert!(adv.set_filter_slot(0, Some(FilterEntry::simple("minecraft:dirt"))));
        assert!(!adv.matches_filter("minecraft:dirt", "", cfg));
        assert!(adv.matches_filter("minecraft:diamond", "", cfg));

        // Switch to whitelist: only dirt allowed.
        assert!(adv.toggle_whitelist());
        assert!(adv.matches_filter("minecraft:dirt", "", cfg));
        assert!(!adv.matches_filter("minecraft:diamond", "", cfg));

        // Out-of-bounds slot refused.
        assert!(!adv.set_filter_slot(9, Some(FilterEntry::simple("minecraft:stone"))));
        assert_eq!(active_filter_count(&adv.filter), 1);
        adv.clear_filter();
        assert_eq!(active_filter_count(&adv.filter), 0);
        // Empty whitelist blocks everything.
        assert!(!adv.matches_filter("minecraft:dirt", "", cfg));
    }

    #[test]
    fn advanced_filter_durability_component_matching() {
        let cfg = CollectorConfig::default();
        let mut adv = CollectorState::with_config(CollectorKind::Advanced, cfg);
        adv.filter_whitelist = true;
        adv.filter_durability = true;
        adv.set_filter_slot(
            2,
            Some(FilterEntry::new("minecraft:iron_pickaxe", "damage=5")),
        );

        assert!(adv.matches_filter("minecraft:iron_pickaxe", "damage=5", cfg));
        assert!(!adv.matches_filter("minecraft:iron_pickaxe", "damage=20", cfg));
        assert!(!adv.matches_filter("minecraft:iron_pickaxe", "", cfg));

        // Disable durability/component matching -> matches any damage value.
        assert!(!adv.toggle_durability());
        assert!(adv.matches_filter("minecraft:iron_pickaxe", "damage=20", cfg));
        assert!(adv.matches_filter("minecraft:iron_pickaxe", "", cfg));
        assert!(!adv.matches_filter("minecraft:golden_pickaxe", "damage=5", cfg));
    }

    #[test]
    fn affected_area_matches_encapsulating_full_blocks() {
        let mut st = CollectorState::new(CollectorKind::Basic);
        st.range_x = 2;
        st.range_y = 1;
        st.range_z = 3;
        let (min, max) = st.affected_area([10, 64, -5]);
        assert_eq!(min, [8.0, 63.0, -8.0]);
        assert_eq!(max, [13.0, 66.0, -1.0]);

        let (imin, imax) = inflate_box(min, max, 0.05);
        assert!((imin[0] - 7.95).abs() < 1e-9);
        assert!((imax[2] - (-0.95)).abs() < 1e-9);
        assert_eq!(box_edges(imin, imax).len(), 12);
        assert_eq!(box_faces(imin, imax).len(), 6);
    }

    #[test]
    fn remote_movement_marker_rules() {
        assert!(allows_remote_movement(false, false));
        assert!(allows_remote_movement(false, true));
        assert!(!allows_remote_movement(true, false));
        assert!(allows_remote_movement(true, true));
    }

    #[test]
    fn area_color_is_deterministic_and_bright() {
        let c1 = area_color([0, 64, 0]);
        let c2 = area_color([0, 64, 0]);
        let c3 = area_color([1, 64, 0]);
        assert_eq!(c1, c2);
        assert_ne!(c1, c3);
        let r = (c1 >> 16) & 0xFF;
        let g = (c1 >> 8) & 0xFF;
        let b = c1 & 0xFF;
        assert!(r >= 80 && g >= 80 && b >= 80);
    }

    #[test]
    fn button_ids_round_trip_cleanly() {
        let actions = [
            CollectorAction::AdjustRange(Axis::X, -1),
            CollectorAction::AdjustRange(Axis::X, 1),
            CollectorAction::AdjustRange(Axis::Y, -1),
            CollectorAction::AdjustRange(Axis::Y, 1),
            CollectorAction::AdjustRange(Axis::Z, -1),
            CollectorAction::AdjustRange(Axis::Z, 1),
            CollectorAction::ToggleShowArea,
            CollectorAction::ToggleWhitelist,
            CollectorAction::ToggleDurability,
        ];
        for action in actions {
            assert_eq!(CollectorAction::from_button_id(action.to_button_id()), Some(action));
        }
        assert_eq!(CollectorAction::from_button_id(999), None);
    }

    #[test]
    fn data_slots_and_summary_encode_expected_flags() {
        let cfg = CollectorConfig::default();
        let mut st = CollectorState::with_config(CollectorKind::Advanced, cfg);
        st.range_x = 5;
        st.filter_whitelist = true;
        st.show_area = true;
        let slots = st.to_data_slots(cfg);
        assert_eq!(slots[DATA_RANGE_X], 5);
        assert_eq!(slots[DATA_RANGE_Y], 4);
        assert_eq!(slots[DATA_RANGE_Z], 4);
        assert_ne!(slots[DATA_FLAGS] & FLAG_WHITELIST, 0);
        assert_ne!(slots[DATA_FLAGS] & FLAG_DURABILITY, 0);
        assert_ne!(slots[DATA_FLAGS] & FLAG_SHOW_AREA, 0);
        assert_ne!(slots[DATA_FLAGS] & FLAG_HAS_FILTER, 0);

        let text = st.summary([1, 2, 3], Facing::East, cfg);
        assert!(text.contains("itemcollectors:advanced_collector"));
        assert!(text.contains("facing=east"));
        assert!(text.contains("mode=whitelist"));
        assert!(text.contains("show_area=true"));
    }

    #[test]
    fn bool_and_id_parsers() {
        assert_eq!(parse_bool("true"), Some(true));
        assert_eq!(parse_bool("on"), Some(true));
        assert_eq!(parse_bool("false"), Some(false));
        assert_eq!(parse_bool("off"), Some(false));
        assert_eq!(parse_bool("maybe"), None);

        assert!(is_valid_id("itemcollectors:basic_collector"));
        assert!(is_valid_id("minecraft:ender_pearl"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad:ID"));
    }

    #[test]
    fn collector_boxes_all_facings_valid_and_attached_to_face() {
        let facings = [
            Facing::Down,
            Facing::Up,
            Facing::North,
            Facing::South,
            Facing::West,
            Facing::East,
        ];
        for facing in facings {
            let boxes = collector_boxes(facing);
            assert_eq!(boxes.len(), 13);
            for b in boxes {
                assert!(b[0] < b[3] && b[1] < b[4] && b[2] < b[5], "degenerate box for {facing:?}: {b:?}");
                for c in b {
                    assert!((0.0..=1.0).contains(&c), "out of unit cube for {facing:?}: {b:?}");
                }
            }
            // Base plate (index 0) must sit flush against the attached block face.
            let base = boxes[0];
            match facing {
                Facing::Down => assert!((base[1] - 0.0).abs() < 1e-9),
                Facing::Up => assert!((base[4] - 1.0).abs() < 1e-9),
                Facing::North => assert!((base[2] - 0.0).abs() < 1e-9),
                Facing::South => assert!((base[5] - 1.0).abs() < 1e-9),
                Facing::West => assert!((base[0] - 0.0).abs() < 1e-9),
                Facing::East => assert!((base[3] - 1.0).abs() < 1e-9),
            }
        }
    }

    #[test]
    fn multiple_filter_slots_and_range_action_saturation() {
        let cfg = CollectorConfig::default();
        let mut adv = CollectorState::with_config(CollectorKind::Advanced, cfg);
        adv.filter_whitelist = true;
        adv.set_filter_slot(0, Some(FilterEntry::simple("minecraft:diamond")));
        adv.set_filter_slot(8, Some(FilterEntry::simple("minecraft:emerald")));
        assert_eq!(active_filter_count(&adv.filter), 2);
        assert!(adv.matches_filter("minecraft:diamond", "", cfg));
        assert!(adv.matches_filter("minecraft:emerald", "", cfg));
        assert!(!adv.matches_filter("minecraft:coal", "", cfg));

        assert!(adv.set_filter_slot(0, None));
        assert!(!adv.set_filter_slot(0, None));
        assert!(!adv.matches_filter("minecraft:diamond", "", cfg));
        assert!(adv.matches_filter("minecraft:emerald", "", cfg));

        assert!(adv.apply_action(CollectorAction::AdjustRange(Axis::X, 100), cfg));
        assert_eq!(adv.range_x, 7);
        assert!(!adv.apply_action(CollectorAction::AdjustRange(Axis::X, 1), cfg));
        assert!(adv.apply_action(CollectorAction::AdjustRange(Axis::Z, -100), cfg));
        assert_eq!(adv.range_z, 1);
    }
}
