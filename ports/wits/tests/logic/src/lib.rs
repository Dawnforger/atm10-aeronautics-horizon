#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{self, CommandKind, StructureEntry, WitsReport};

    #[test]
    fn smoke_mod_id_valid() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id("minecraft:village_plains"));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("Bad:Id"));
    }

    #[test]
    fn classify_command_matches_exact_roots() {
        assert_eq!(rules::classify_command(&["wits"]), CommandKind::Wits);
        assert_eq!(rules::classify_command(&["witsop"]), CommandKind::WitsOp);
        assert_eq!(
            rules::classify_command(&["wits", "extra"]),
            CommandKind::Other
        );
        assert_eq!(rules::classify_command(&["say"]), CommandKind::Other);
        let empty: [&str; 0] = [];
        assert_eq!(rules::classify_command(&empty), CommandKind::Other);
    }

    #[test]
    fn block_pos_from_vec3_floors_negatives_and_rejects_non_finite() {
        assert_eq!(
            rules::block_pos_from_vec3([12.9, 64.0, -0.1]),
            Some([12, 64, -1])
        );
        assert_eq!(
            rules::block_pos_from_vec3([-16.0, -64.0, -16.9]),
            Some([-16, -64, -17])
        );
        assert_eq!(rules::block_pos_from_vec3([f64::NAN, 0.0, 0.0]), None);
        assert_eq!(rules::block_pos_from_vec3([0.0, f64::INFINITY, 0.0]), None);
        assert_eq!(rules::block_pos_from_vec3([1e20, 0.0, 0.0]), None);
    }

    #[test]
    fn chunk_pos_from_block_pos_handles_negative_blocks() {
        assert_eq!(rules::chunk_pos_from_block_pos([0, 64, 0]), [0, 0]);
        assert_eq!(rules::chunk_pos_from_block_pos([15, 64, 16]), [0, 1]);
        assert_eq!(rules::chunk_pos_from_block_pos([-1, 64, -16]), [-1, -1]);
        assert_eq!(rules::chunk_pos_from_block_pos([-17, 64, 31]), [-2, 1]);
    }

    #[test]
    fn filter_structures_keeps_only_in_box_in_order() {
        let entries = vec![
            StructureEntry {
                id: "minecraft:village_plains".into(),
                in_box: true,
                in_piece: true,
            },
            StructureEntry {
                id: "minecraft:shipwreck".into(),
                in_box: false,
                in_piece: true,
            },
            StructureEntry {
                id: "minecraft:ruined_portal".into(),
                in_box: true,
                in_piece: false,
            },
        ];
        assert_eq!(
            rules::filter_structures_in_box(&entries),
            vec!["minecraft:village_plains", "minecraft:ruined_portal"]
        );
    }

    #[test]
    fn build_report_and_plain_formatting_match_vanilla_strings() {
        let empty_self = rules::build_report(&[], [1, 2, 3], true);
        assert!(!empty_self.is_failure());
        assert_eq!(
            empty_self.format_plain(),
            "There's no structures at your location."
        );

        let empty_at = rules::build_report(
            &[StructureEntry {
                id: "minecraft:mineshaft".into(),
                in_box: false,
                in_piece: true,
            }],
            [1, 2, 3],
            false,
        );
        assert!(!empty_at.is_failure());
        assert_eq!(
            empty_at.format_plain(),
            "There's no structures at the location."
        );

        let found_self = rules::build_report(
            &[StructureEntry {
                id: "minecraft:ancient_city".into(),
                in_box: true,
                in_piece: true,
            }],
            [10, -50, 20],
            true,
        );
        assert_eq!(
            found_self.format_plain(),
            "Structure(s) at your location:\n - minecraft:ancient_city"
        );

        let found_at = rules::build_report(
            &[
                StructureEntry {
                    id: "minecraft:fortress".into(),
                    in_box: true,
                    in_piece: false,
                },
                StructureEntry {
                    id: "minecraft:bastion_remnant".into(),
                    in_box: true,
                    in_piece: true,
                },
            ],
            [12, 64, -1],
            false,
        );
        assert_eq!(
            found_at.format_plain(),
            "Structure(s) at 12, 64, -1:\n - minecraft:fortress\n - minecraft:bastion_remnant"
        );

        let unavailable = WitsReport::Unavailable {
            caller_position: true,
            pos: [0, 0, 0],
        };
        assert!(unavailable.is_failure());
        assert!(unavailable.format_plain().contains("chunk not loaded"));
    }

    #[test]
    fn broadcast_matches_vanilla_non_player_rule() {
        assert!(!rules::should_broadcast(true));
        assert!(rules::should_broadcast(false));
    }

    #[test]
    fn has_witsop_permission_enforces_level_two() {
        assert!(!rules::has_witsop_permission(0));
        assert!(!rules::has_witsop_permission(1));
        assert!(rules::has_witsop_permission(2));
        assert!(rules::has_witsop_permission(3));
        assert!(rules::has_witsop_permission(4));
    }

    #[test]
    fn resolve_wits_pos_matches_vanilla_executor_rule() {
        assert_eq!(
            rules::resolve_wits_pos(Some([10, 64, -5]), [99.9, 100.0, 99.9], true),
            Some([10, 64, -5])
        );
        assert_eq!(
            rules::resolve_wits_pos(None, [12.9, 64.0, -0.2], true),
            Some([12, 64, -1])
        );
        assert_eq!(
            rules::resolve_wits_pos(Some([10, 64, -5]), [99.9, 100.0, 99.9], false),
            Some([0, 0, 0])
        );
        assert_eq!(
            rules::resolve_wits_pos(None, [f64::NAN, 0.0, 0.0], true),
            None
        );
    }

    #[test]
    fn block_pos_from_vec3_handles_i32_bounds_and_neg_zero() {
        assert_eq!(
            rules::block_pos_from_vec3([-0.0, 0.0, -0.0]),
            Some([0, 0, 0])
        );
        assert_eq!(
            rules::block_pos_from_vec3([f64::from(i32::MIN), f64::from(i32::MAX), 0.9]),
            Some([i32::MIN, i32::MAX, 0])
        );
        assert_eq!(
            rules::block_pos_from_vec3([f64::from(i32::MIN) - 0.1, 0.0, 0.0]),
            None
        );
        assert_eq!(
            rules::block_pos_from_vec3([f64::from(i32::MAX) + 1.0, 0.0, 0.0]),
            None
        );
        assert_eq!(
            rules::block_pos_from_vec3([f64::NEG_INFINITY, 0.0, 0.0]),
            None
        );
    }

    #[test]
    fn chunk_pos_from_block_pos_handles_i32_extremes() {
        assert_eq!(
            rules::chunk_pos_from_block_pos([i32::MIN, 0, i32::MAX]),
            [i32::MIN >> 4, i32::MAX >> 4]
        );
        assert_eq!(rules::chunk_pos_from_block_pos([-15, 0, -16]), [-1, -1]);
        assert_eq!(rules::chunk_pos_from_block_pos([-17, 0, 16]), [-2, 1]);
    }

    #[test]
    fn filter_structures_preserves_duplicates_and_order() {
        let entries = vec![
            StructureEntry {
                id: "minecraft:village_plains".into(),
                in_box: true,
                in_piece: true,
            },
            StructureEntry {
                id: "minecraft:village_plains".into(),
                in_box: true,
                in_piece: false,
            },
            StructureEntry {
                id: "minecraft:mineshaft".into(),
                in_box: false,
                in_piece: true,
            },
        ];
        assert_eq!(
            rules::filter_structures_in_box(&entries),
            vec!["minecraft:village_plains", "minecraft:village_plains"]
        );
    }

    #[test]
    fn vanilla_constants_and_unavailable_messages_exact() {
        assert_eq!(rules::USAGE_WITS, "wits");
        assert_eq!(
            rules::USAGE_WITSOP,
            "witsop <dimension:dimension> <location:vec3>"
        );
        assert_eq!(rules::WITSOP_PERMISSION_LEVEL, 2);
        assert_eq!(rules::COORDS_TRANSLATION_KEY, "chat.coordinates");
        assert_eq!(rules::COORDS_FALLBACK, "%s, %s, %s");
        assert_eq!(rules::COPY_CLICK_TRANSLATION_KEY, "chat.copy.click");
        assert_eq!(rules::COPY_CLICK_FALLBACK, "Click to Copy to Clipboard");
        assert_eq!(rules::ENTRY_COLOR, "gold");

        let unavail_self = WitsReport::Unavailable {
            caller_position: true,
            pos: [0, 0, 0],
        };
        let unavail_at = WitsReport::Unavailable {
            caller_position: false,
            pos: [10, 64, 10],
        };
        assert_eq!(unavail_self.format_plain(), rules::MSG_UNAVAILABLE_SELF);
        assert_eq!(unavail_at.format_plain(), rules::MSG_UNAVAILABLE_AT);
        assert_ne!(unavail_self.format_plain(), unavail_at.format_plain());
    }
}
