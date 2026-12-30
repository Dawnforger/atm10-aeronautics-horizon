#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_constants_match_atm10a_jar() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad/Id"));

        // Verified directly from sophisticateditemactions-1.21.1-0.5.18.441.jar
        assert_eq!(HIGHLIGHT_RANGE, 32);
        assert_eq!(INTERACTION_RANGE, 10);
        assert_eq!(MATCHING_STACK_HIGHLIGHT_COLOR, 5025616);
        assert_eq!(MATCHING_ITEM_HIGHLIGHT_COLOR, 4367861);
        assert_eq!(MIN_HIGHLIGHT_DURATION, 40);
        assert_eq!(MAX_HIGHLIGHT_DURATION, 160);
        assert!(DEFAULT_RECIPE_RESTOCK_ENABLED);
        assert_eq!(MIN_STORAGE_SLOTS, 27);
        assert_eq!(MIN_PLAYER_SLOTS, 36);
        assert_eq!(DEPOSIT_DIRECTIONS.len(), 5);
        assert_eq!(DEPOSIT_DIRECTIONS[0], ProbeSide::Up);

        let n = NudgeConfig::default();
        assert!(n.enabled);
        assert_eq!(n.global_cooldown_ticks, 144_000);
        assert_eq!(n.max_nudges_per_session, 3);
        assert_eq!(n.action_cooldown_ticks, 288_000);
        assert_eq!(n.max_successful_uses_before_suppressing, 5);
        assert_eq!(n.highlight_action_threshold, 4);
        assert_eq!(n.restock_action_threshold, 3);
        assert_eq!(n.deposit_action_threshold, 3);
        assert_eq!(n.check_interval_ticks, 40);
    }

    #[test]
    fn color_helpers_and_match_priority() {
        assert_eq!(argb_opaque(MATCHING_STACK_HIGHLIGHT_COLOR), 0xFF4CAF50);
        assert_eq!(argb_opaque(MATCHING_ITEM_HIGHLIGHT_COLOR), 0xFF42A5F5);
        let rgb = rgb_floats(0xFF8000);
        assert!((rgb[0] - 1.0).abs() < 1e-4);
        assert!((rgb[1] - 128.0 / 255.0).abs() < 1e-4);
        assert!((rgb[2] - 0.0).abs() < 1e-4);

        let plain = StackView::new("minecraft:diamond_sword", 1, 1);
        let enchanted = StackView::new("minecraft:diamond_sword", 1, 1).with_components("sharp5");
        assert_eq!(plain.match_against(&plain), ItemMatchResult::MatchingStack);
        assert_eq!(plain.match_against(&enchanted), ItemMatchResult::MatchingItem);
        assert_eq!(
            plain.match_against(&StackView::new("minecraft:iron_sword", 1, 1)),
            ItemMatchResult::NoMatch
        );

        let slots = vec![None, Some(enchanted), Some(plain.clone())];
        assert_eq!(match_container(&plain, &slots), ItemMatchResult::MatchingStack);
        assert_eq!(
            ItemMatchResult::MatchingItem.highlight_color(),
            Some(MATCHING_ITEM_HIGHLIGHT_COLOR)
        );
        assert_eq!(ItemMatchResult::NoMatch.highlight_color(), None);
    }

    #[test]
    fn highlight_duration_scales_with_distance() {
        assert_eq!(compute_highlight_duration(0.0), 40);
        assert_eq!(compute_highlight_duration(-10.0), 40);
        assert_eq!(compute_highlight_duration(f64::NAN), 40);
        // Half range (16 blocks) -> 40 + 0.5 * 120 = 100
        assert_eq!(compute_highlight_duration(16.0 * 16.0), 100);
        // Full range (32 blocks) -> 160
        assert_eq!(compute_highlight_duration(32.0 * 32.0), 160);
        // Beyond range -> clamped at 160
        assert_eq!(compute_highlight_duration(100.0 * 100.0), 160);
    }

    #[test]
    fn range_group_key_and_chunk_tiling() {
        assert!(within_range([0.5, 64.5, 0.5], [10, 64, 0], INTERACTION_RANGE));
        assert!(!within_range([0.5, 64.5, 0.5], [11, 64, 0], INTERACTION_RANGE));
        assert_eq!(
            highlight_group_key(&[[5, 64, 2], [4, 64, 2]], [9, 64, 9]),
            [4, 64, 2]
        );
        assert_eq!(highlight_group_key(&[], [9, 64, 9]), [9, 64, 9]);

        // Highlight range box around [0, 64, 0] spans [-32, 33) on X and Z.
        let tiles = tile_chunk_boxes([-32, 32, -32], [33, 97, 33]);
        assert!(!tiles.is_empty());
        for (mn, mx) in &tiles {
            let cx = mx[0].saturating_sub(1).div_euclid(16) - mn[0].div_euclid(16) + 1;
            let cz = mx[2].saturating_sub(1).div_euclid(16) - mn[2].div_euclid(16) + 1;
            assert!(cx * cz <= 16, "tile exceeds 16 chunks: {cx}x{cz}");
        }
    }

    #[test]
    fn wireframe_edges_and_flight_curve() {
        let edges = wireframe_box_edges([10, 64, -5], 0.02);
        assert_eq!(edges.len(), 12);
        for [a, b] in edges {
            let dist = distance_sq(a, b).sqrt();
            assert!((dist - 1.04).abs() < 1e-6);
        }
        let mid = sample_flight_point([0.0, 64.0, 0.0], [10.0, 64.0, 0.0], 0.5);
        assert!(mid[0] > 5.0 && mid[0] < 6.0);
        assert!(mid[1] > 64.2); // lifted upward by arc
        let end = sample_flight_point([0.0, 64.0, 0.0], [10.0, 66.0, -2.0], 1.0);
        assert!((end[0] - 10.0).abs() < 1e-6);
        assert!((end[1] - 66.0).abs() < 1e-6);
        assert!((end[2] - (-2.0)).abs() < 1e-6);
    }

    #[test]
    fn direction_dots_hide_close_center_and_group_nearby() {
        // Player at origin facing South (+Z, yaw=0).
        // Close target straight ahead (< 10 blocks, yaw 0) is hidden.
        let close = [([0, 64, 5], MATCHING_STACK_HIGHLIGHT_COLOR)];
        assert!(compute_direction_dots([0.5, 64.5, 0.5], 0.0, &close).is_empty());

        // Far target straight ahead (> 10 blocks) is shown centered.
        let far = [([0, 64, 15], MATCHING_ITEM_HIGHLIGHT_COLOR)];
        let dots = compute_direction_dots([0.5, 64.5, 0.5], 0.0, &far);
        assert_eq!(dots.len(), 1);
        assert!(dots[0].x_offset.abs() < 1.0);

        // Two close-angle targets merge; green (MatchingStack) wins priority over blue.
        let pair = [
            ([2, 64, 20], MATCHING_ITEM_HIGHLIGHT_COLOR),
            ([3, 64, 20], MATCHING_STACK_HIGHLIGHT_COLOR),
        ];
        let grouped = compute_direction_dots([0.5, 64.5, 0.5], 0.0, &pair);
        assert_eq!(grouped.len(), 1);
        assert_eq!(grouped[0].count, 2);
        assert_eq!(grouped[0].color, MATCHING_STACK_HIGHLIGHT_COLOR);
    }

    #[test]
    fn deposit_prefers_matching_stack_then_nearest_container() {
        let sword = StackView::new("minecraft:diamond_sword", 1, 1);
        let enchanted_sword =
            StackView::new("minecraft:diamond_sword", 1, 1).with_components("unb3");

        let mut player = vec![None; 36];
        player[0] = Some(StackView::new("minecraft:cobblestone", 40, 64));
        player[1] = Some(sword.clone());
        player[2] = Some(StackView::new("minecraft:emerald", 5, 64)); // no container has emerald

        let mut containers = vec![
            // Nearer chest has only component-mismatched sword
            ContainerSnapshot::new([2, 64, 0], vec![Some(enchanted_sword), None]),
            // Farther chest has exact matching plain sword
            ContainerSnapshot::new([5, 64, 0], vec![Some(sword.clone()), None]),
            // Chest with partial cobblestone stack
            ContainerSnapshot::new(
                [3, 64, 0],
                vec![Some(StackView::new("minecraft:cobblestone", 50, 64)), None],
            ),
        ];

        let summary = plan_deposit(
            [0.5, 64.5, 0.5],
            &mut player,
            InventoryScope::Hotbar.range(0),
            &mut containers,
            false,
        );

        assert_eq!(summary.total_items, 41);
        assert_eq!(summary.distinct_items, 2);
        assert_eq!(summary.containers_touched, 2);
        assert_eq!(summary.failed_slots, 1); // emerald had nowhere to go
        assert!(player[0].is_none());
        assert!(player[1].is_none());
        assert_eq!(player[2].as_ref().unwrap().count, 5);
        // Sword went to [5, 64, 0] (exact match), NOT [2, 64, 0] (item-only match)!
        assert!(
            summary
                .transfers
                .iter()
                .any(|t| t.item_id == "minecraft:diamond_sword" && t.container_pos == [5, 64, 0])
        );
        // Cobblestone topped up slot 0 (14) and overflowed remainder (26) to slot 1!
        assert_eq!(containers[2].slots[0].as_ref().unwrap().count, 64);
        assert_eq!(containers[2].slots[1].as_ref().unwrap().count, 26);
    }

    #[test]
    fn restock_scope_item_alternatives_and_recipe() {
        let mut player = vec![None; 36];
        player[0] = Some(StackView::new("minecraft:torch", 10, 64));

        let mut containers = vec![
            ContainerSnapshot::new(
                [4, 64, 0],
                vec![Some(StackView::new("minecraft:torch", 64, 64))],
            ),
            ContainerSnapshot::new(
                [2, 64, 0],
                vec![
                    Some(StackView::new("minecraft:oak_planks", 8, 64)),
                    Some(StackView::new("minecraft:stick", 4, 64)),
                ],
            ),
        ];

        // Scope restock tops up hotbar torches from 10 -> 64.
        let r1 = plan_restock_scope(
            [0.5, 64.5, 0.5],
            &mut player,
            InventoryScope::Held.range(0),
            &mut containers,
        );
        assert_eq!(r1.total_items, 54);
        assert_eq!(player[0].as_ref().unwrap().count, 64);
        assert_eq!(containers[0].slots[0].as_ref().unwrap().count, 10);

        // Alternative restock picks oak_planks when spruce_planks is unavailable.
        let r2 = plan_restock_alternatives(
            [0.5, 64.5, 0.5],
            &mut player,
            &mut containers,
            &[
                StackView::new("minecraft:spruce_planks", 1, 64),
                StackView::new("minecraft:oak_planks", 1, 64),
            ],
            4,
        );
        assert_eq!(r2.total_items, 4);
        assert_eq!(player[1].as_ref().unwrap().item_id, "minecraft:oak_planks");

        // Recipe restock fetches remaining oak_planks + sticks.
        let r3 = plan_restock_recipe(
            [0.5, 64.5, 0.5],
            &mut player,
            &mut containers,
            &[
                vec![StackView::new("minecraft:oak_planks", 2, 64)],
                vec![StackView::new("minecraft:stick", 2, 64)],
            ],
        );
        assert_eq!(r3.total_items, 4);
        assert_eq!(r3.failed_slots, 0);
    }

    #[test]
    fn nudge_state_machine_respects_thresholds_cooldowns_and_suppression() {
        let cfg = NudgeConfig::default();
        let mut tracker = NudgeTracker::default();

        // 3 empty container sessions are below highlight threshold (4).
        for _ in 0..3 {
            tracker.on_container_opened(100, 27);
            tracker.close_active_session();
        }
        assert_eq!(tracker.evaluate(100, &cfg), None);

        // 4th session triggers Highlight nudge.
        tracker.on_container_opened(100, 27);
        tracker.close_active_session();
        assert_eq!(tracker.evaluate(200, &cfg), Some(NudgeHintType::Highlight));
        assert_eq!(tracker.session_nudges_shown, 1);

        // Restock threshold met (3 sessions with inventory gain), blocked by global cooldown!
        for _ in 0..3 {
            tracker.on_container_opened(10, 27);
            tracker.on_inventory_delta(20);
            tracker.close_active_session();
        }
        assert_eq!(tracker.evaluate(1000, &cfg), None);

        // After global cooldown (144_000 ticks), Restock nudge fires.
        assert_eq!(
            tracker.evaluate(200 + 144_000, &cfg),
            Some(NudgeHintType::Restock)
        );
        assert_eq!(tracker.session_nudges_shown, 2);

        // Small containers (< 27 slots) do not count toward nudges.
        tracker.on_container_opened(10, 5);
        tracker.on_inventory_delta(2);
        tracker.close_active_session();
        assert_eq!(tracker.state(NudgeHintType::Deposit).manual_actions, 0);

        // 5 successful uses suppress the action permanently.
        for _ in 0..5 {
            tracker.record_successful_use(NudgeHintType::Deposit, &cfg);
        }
        assert!(tracker.state(NudgeHintType::Deposit).suppressed);
        for _ in 0..10 {
            tracker.on_container_opened(20, 27);
            tracker.on_inventory_delta(10);
            tracker.close_active_session();
        }
        assert_eq!(tracker.evaluate(1_000_000, &cfg), None);
    }

    #[test]
    fn wire_codecs_round_trip_and_reject_malformed() {
        assert_eq!(ClientAction::decode(&ClientAction::Highlight.encode()), Some(ClientAction::Highlight));
        assert_eq!(ClientAction::decode(&ClientAction::Deposit.encode()), Some(ClientAction::Deposit));
        assert_eq!(ClientAction::decode(&ClientAction::Restock.encode()), Some(ClientAction::Restock));
        assert_eq!(ClientAction::decode(&ClientAction::CloseContainer.encode()), Some(ClientAction::CloseContainer));
        assert_eq!(ClientAction::decode(&[]), None);
        assert_eq!(ClientAction::decode(&[99]), None);

        let pkt = HighlightPacket {
            duration_ticks: 120,
            entries: vec![
                SyncedHighlight { pos: [1, 64, -2], color: MATCHING_STACK_HIGHLIGHT_COLOR },
                SyncedHighlight { pos: [-10, 70, 8], color: MATCHING_ITEM_HIGHLIGHT_COLOR },
            ],
        };
        let encoded = pkt.encode();
        assert_eq!(HighlightPacket::decode(&encoded), Some(pkt));
        assert_eq!(HighlightPacket::decode(&encoded[..encoded.len() - 1]), None);
        assert_eq!(HighlightPacket::decode(&[0, 1, 2]), None);
    }

    #[test]
    fn keybind_defaults_match_atm10a_jar_glfw_codes() {
        // ClientEventHandler.<clinit>: 59 = semicolon, 39 = apostrophe, 92 = backslash
        assert_eq!(KEY_HIGHLIGHT_DEFAULT, "key.keyboard.semicolon");
        assert_eq!(KEY_DEPOSIT_DEFAULT, "key.keyboard.apostrophe");
        assert_eq!(KEY_RESTOCK_DEFAULT, "key.keyboard.backslash");
        assert_eq!(HUD_LAYER_DIRECTIONS, "sophisticateditemactions:highlight_directions");
    }

    #[test]
    fn deposit_runs_matching_slot_pass_across_all_containers_before_empty_slots() {
        let mut player = vec![None; 36];
        player[0] = Some(StackView::new("minecraft:cobblestone", 20, 64));

        let mut containers = vec![
            // Nearer chest has 1 cobblestone (63 room) AND empty slot 1.
            ContainerSnapshot::new(
                [2, 64, 0],
                vec![Some(StackView::new("minecraft:cobblestone", 63, 64)), None],
            ),
            // Farther chest has 50 cobblestone (14 room) AND empty slot 1.
            ContainerSnapshot::new(
                [5, 64, 0],
                vec![Some(StackView::new("minecraft:cobblestone", 50, 64)), None],
            ),
        ];

        let summary = plan_deposit(
            [0.5, 64.5, 0.5],
            &mut player,
            InventoryScope::Held.range(0),
            &mut containers,
            false,
        );

        assert_eq!(summary.total_items, 20);
        assert_eq!(summary.containers_touched, 2);
        assert!(player[0].is_none());
        // Pass 1 fills chest A slot 0 (1), then chest B slot 0 (14) BEFORE touching chest A slot 1!
        assert_eq!(containers[0].slots[0].as_ref().unwrap().count, 64);
        assert_eq!(containers[1].slots[0].as_ref().unwrap().count, 64);
        // Only the remaining 5 goes into chest A's empty slot 1!
        assert_eq!(containers[0].slots[1].as_ref().unwrap().count, 5);
        assert!(containers[1].slots[1].is_none());
    }

    #[test]
    fn deposit_matching_stack_tier_beats_matching_item_tier_even_for_empty_slots() {
        let plain = StackView::new("minecraft:diamond_sword", 1, 1);
        let enchanted = StackView::new("minecraft:diamond_sword", 1, 1).with_components("mending");
        let mut player = vec![None; 36];
        player[0] = Some(plain.clone());

        let mut containers = vec![
            // Nearer chest has only item-match (enchanted) + empty slot.
            ContainerSnapshot::new([2, 64, 0], vec![Some(enchanted), None]),
            // Farther chest has exact stack match + empty slot.
            ContainerSnapshot::new([6, 64, 0], vec![Some(plain.clone()), None]),
        ];

        let summary = plan_deposit(
            [0.5, 64.5, 0.5],
            &mut player,
            InventoryScope::Held.range(0),
            &mut containers,
            false,
        );
        assert_eq!(summary.total_items, 1);
        assert_eq!(summary.transfers[0].container_pos, [6, 64, 0]);
        assert_eq!(summary.transfers[0].container_slot, 1);
        assert!(containers[0].slots[1].is_none());
    }

    #[test]
    fn overlay_fade_and_layout_helpers() {
        assert_eq!(overlay_alpha(0.0), 0.0);
        assert_eq!(overlay_alpha(-5.0), 0.0);
        assert_eq!(overlay_alpha(f32::NAN), 0.0);
        assert!((overlay_alpha(12.5) - 0.5).abs() < 1e-4);
        assert_eq!(overlay_alpha(25.0), 1.0);
        assert_eq!(overlay_alpha(120.0), 1.0);

        assert_eq!(argb_with_alpha(0x4CAF50, 0.0), 0x004CAF50);
        assert_eq!(argb_with_alpha(0x4CAF50, 1.0), 0xFF4CAF50);
        assert_eq!(argb_with_alpha(0x4CAF50, 0.5) >> 24, 128);

        let bar = overlay_bar_rect([640.0, 360.0]);
        assert_eq!(bar, [229.0, 280.0, 182.0, 5.0]);
        let dot = overlay_dot_rect(bar, 0.0);
        assert_eq!(dot, [317.5, 280.0, 5.0, 5.0]);
    }

    #[test]
    fn recipe_shortfalls_reserve_existing_inventory_without_double_counting() {
        use std::collections::BTreeMap;
        let mut inv = BTreeMap::new();
        inv.insert("minecraft:oak_planks".to_string(), 1);
        inv.insert("minecraft:stick".to_string(), 4);

        // Two plank slots (alternatives include oak_planks) + one stick slot.
        let reqs = vec![
            (
                vec!["minecraft:oak_planks".into(), "minecraft:spruce_planks".into()],
                1,
            ),
            (
                vec!["minecraft:oak_planks".into(), "minecraft:spruce_planks".into()],
                1,
            ),
            (vec!["minecraft:stick".into()], 2),
        ];
        let missing = compute_recipe_shortfalls(&inv, &reqs);
        // Only the SECOND plank slot is missing; the single oak plank is not double-counted,
        // and sticks are already satisfied.
        assert_eq!(missing.len(), 1);
        assert_eq!(missing[0].1, 1);
        assert_eq!(missing[0].0[0], "minecraft:oak_planks");
    }

    #[test]
    fn nudge_session_records_both_deposit_and_restock_when_both_occur() {
        let mut tracker = NudgeTracker::default();
        tracker.on_container_opened(10, 27);
        tracker.on_inventory_delta(20); // took items
        tracker.on_inventory_delta(5);  // deposited items
        tracker.close_active_session();
        assert_eq!(tracker.state(NudgeHintType::Restock).manual_actions, 1);
        assert_eq!(tracker.state(NudgeHintType::Deposit).manual_actions, 1);
        assert_eq!(tracker.state(NudgeHintType::Highlight).manual_actions, 0);
    }
}
