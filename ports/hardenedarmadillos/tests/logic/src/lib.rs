#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{self, LootTableAction};

    #[test]
    fn smoke_mod_id_valid() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id(rules::SHED_LOOT_TABLE));
        assert!(rules::is_valid_id(rules::BRUSH_LOOT_TABLE));
        assert!(rules::is_valid_id(rules::DEATH_LOOT_TABLE));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("BadId"));
    }

    #[test]
    fn loot_table_actions_match_upstream_mod() {
        assert_eq!(
            rules::loot_table_action(rules::SHED_LOOT_TABLE),
            LootTableAction::ClearPools
        );
        assert_eq!(
            rules::loot_table_action(rules::BRUSH_LOOT_TABLE),
            LootTableAction::ClearPools
        );
        assert_eq!(
            rules::loot_table_action(rules::DEATH_LOOT_TABLE),
            LootTableAction::AppendArmadilloScutePool
        );
        assert_eq!(
            rules::loot_table_action("minecraft:entities/cow"),
            LootTableAction::Keep
        );
        assert_eq!(
            rules::loot_table_action("minecraft:gameplay/chicken_lay"),
            LootTableAction::Keep
        );
    }

    #[test]
    fn brush_interaction_only_blocks_brush_on_armadillo() {
        assert!(rules::should_block_brush_interaction(
            "minecraft:armadillo",
            Some("minecraft:brush")
        ));
        assert!(!rules::should_block_brush_interaction(
            "minecraft:armadillo",
            Some("minecraft:spider_eye")
        ));
        assert!(!rules::should_block_brush_interaction(
            "minecraft:armadillo",
            None
        ));
        assert!(!rules::should_block_brush_interaction(
            "minecraft:cow",
            Some("minecraft:brush")
        ));
    }

    #[test]
    fn dispenser_brush_only_blocks_when_adult_armadillo_present() {
        assert!(rules::should_block_dispenser_brush("minecraft:brush", true));
        assert!(!rules::should_block_dispenser_brush("minecraft:brush", false));
        assert!(!rules::should_block_dispenser_brush("minecraft:shears", true));
        assert!(!rules::should_block_dispenser_brush("", true));
        assert!(!rules::should_block_dispenser_brush("MINECRAFT:BRUSH", true));
    }

    #[test]
    fn brush_action_ability_denies_only_brush_brush() {
        assert_eq!(rules::BRUSH_ABILITY, "brush_brush");
        assert!(!rules::can_perform_brush_action("brush_brush", true));
        assert!(!rules::can_perform_brush_action("brush_brush", false));
        assert!(rules::can_perform_brush_action("shears_harvest", true));
        assert!(!rules::can_perform_brush_action("shears_harvest", false));
        assert!(rules::can_perform_brush_action("brush", true));
        assert!(rules::can_perform_brush_action("BRUSH_BRUSH", true));
        assert!(rules::can_perform_brush_action("", true));
    }

    #[test]
    fn suppress_loot_drops_targets_only_shed_and_brush() {
        assert!(rules::should_suppress_loot_drops(rules::SHED_LOOT_TABLE));
        assert!(rules::should_suppress_loot_drops(rules::BRUSH_LOOT_TABLE));
        assert!(!rules::should_suppress_loot_drops(rules::DEATH_LOOT_TABLE));
        assert!(!rules::should_suppress_loot_drops("minecraft:chests/simple_dungeon"));
    }

    #[test]
    fn target_block_aabb_computes_unit_cube_for_all_cardinal_faces() {
        let cases = [
            ([0, -1, 0], ([10.0, 63.0, -5.0], [11.0, 64.0, -4.0])),
            ([0, 1, 0], ([10.0, 65.0, -5.0], [11.0, 66.0, -4.0])),
            ([0, 0, -1], ([10.0, 64.0, -6.0], [11.0, 65.0, -5.0])),
            ([0, 0, 1], ([10.0, 64.0, -4.0], [11.0, 65.0, -3.0])),
            ([-1, 0, 0], ([9.0, 64.0, -5.0], [10.0, 65.0, -4.0])),
            ([1, 0, 0], ([11.0, 64.0, -5.0], [12.0, 65.0, -4.0])),
        ];
        for (offset, expected) in cases {
            assert_eq!(rules::target_block_aabb([10, 64, -5], offset), expected);
        }
    }

    #[test]
    fn bonus_scute_count_matches_ingredient_modifier_distribution() {
        assert_eq!(rules::compute_bonus_scute_count(0.0, 0.0), 1);
        assert_eq!(rules::compute_bonus_scute_count(0.0, 0.333), 1);
        assert_eq!(rules::compute_bonus_scute_count(0.5, 0.334), 2);
        assert_eq!(rules::compute_bonus_scute_count(0.5, 0.666), 2);
        assert_eq!(rules::compute_bonus_scute_count(1.0, 0.667), 3);
        assert_eq!(rules::compute_bonus_scute_count(1.0, 0.999), 3);
        assert_eq!(rules::compute_bonus_scute_count(1.0, 1.0), 3);
        // Roll strictly above chance=1.0 would yield 0
        assert_eq!(rules::compute_bonus_scute_count(1.01, 0.5), 0);
        // All bucket samples stay within [1, 3]
        for i in 0..100 {
            let r = (i as f32) / 100.0;
            let count = rules::compute_bonus_scute_count(0.99, r);
            assert!((1..=3).contains(&count), "unexpected count {count} for roll {r}");
        }
    }

    #[test]
    fn tooltip_targets_armadillo_scute_with_clean_room_text() {
        assert!(rules::should_add_scute_tooltip("minecraft:armadillo_scute"));
        assert!(!rules::should_add_scute_tooltip("minecraft:turtle_scute"));
        assert!(!rules::should_add_scute_tooltip("minecraft:brush"));
        assert!(rules::SCUTE_TOOLTIP_TEXT.contains("Hardened Armadillos"));
        assert!(rules::SCUTE_TOOLTIP_TEXT.contains("1-3"));
        // ARR_USE_JAR guard: never copy upstream en_us.json phrasing.
        assert!(!rules::SCUTE_TOOLTIP_TEXT.contains("You have Hardened Armadillos installed"));
    }

    #[test]
    fn constants_match_upstream_spec() {
        assert_eq!(rules::DISPENSER_FAIL_EVENT, 1001);
        assert_eq!(rules::SCUTE_TOOLTIP_HEX, "#FFC864");
        assert!(rules::SCUTE_TOOLTIP_HEX.starts_with('#'));
        assert_eq!(rules::SCUTE_TOOLTIP_HEX.len(), 7);
        assert!(rules::SCUTE_TOOLTIP_HEX[1..].bytes().all(|b| b.is_ascii_hexdigit()));
        assert_eq!(rules::SCUTE_TOOLTIP_LINE_COLOR, u32::MAX);
        assert_eq!(
            rules::COMMAND_USAGES,
            &["hardenedarmadillos", "hardenedarmadillos info"]
        );
    }

    #[test]
    fn command_response_matches_registered_usages() {
        assert_eq!(
            rules::command_response_words(&["hardenedarmadillos"]),
            Some(rules::COMMAND_STATUS_MESSAGE)
        );
        assert_eq!(
            rules::command_response_words(&["hardenedarmadillos", "info"]),
            Some(rules::COMMAND_STATUS_MESSAGE)
        );
        assert_eq!(rules::command_response_words(&["hardenedarmadillos", "other"]), None);
        assert_eq!(
            rules::command_response("  /hardenedarmadillos  "),
            Some(rules::COMMAND_STATUS_MESSAGE)
        );
        assert_eq!(
            rules::command_response("hardenedarmadillos   info"),
            Some(rules::COMMAND_STATUS_MESSAGE)
        );
        assert_eq!(rules::command_response("HardenedArmadillos"), None);
        assert_eq!(rules::command_response("hardenedarmadillos bogus"), None);
        assert_eq!(rules::command_response("hardenedarmadillos info extra"), None);
        assert_eq!(rules::command_response("say hello"), None);
    }

    #[test]
    fn pool_json_contains_expected_uniform_range_without_replace() {
        let json = rules::armadillo_scute_pool_json();
        assert!(json.contains("\"rolls\":1"));
        assert!(json.contains("\"name\":\"minecraft:armadillo_scute\""));
        assert!(json.contains("\"type\":\"minecraft:uniform\""));
        assert!(json.contains("\"min\":1,\"max\":3"));
        assert!(!json.contains("\"replace\":true"));
    }
}
