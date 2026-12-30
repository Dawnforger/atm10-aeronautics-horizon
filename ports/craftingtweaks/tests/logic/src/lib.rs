#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::BTreeSet;

    fn item(id: &str, count: u32) -> Option<SlotItem> {
        Some(SlotItem::new(id, count, 64))
    }

    fn item_fp(id: &str, count: u32, fp: u64) -> Option<SlotItem> {
        Some(SlotItem::new(id, count, 64).with_fingerprint(fp))
    }

    fn total_counts(slots: &[Option<SlotItem>]) -> std::collections::BTreeMap<(String, u64), u32> {
        let mut map = std::collections::BTreeMap::new();
        for s in slots.iter().flatten() {
            *map.entry((s.item_id.clone(), s.fingerprint)).or_insert(0) += s.count;
        }
        map
    }

    #[test]
    fn mod_id_and_identifier_validation() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id("minecraft:sandstone"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad:Case"));
        assert!(!is_valid_id("has space"));
    }

    #[test]
    fn config_defaults_and_mode_overrides() {
        let mut cfg = CraftingTweaksConfig::default();
        assert_eq!(cfg.mode, CraftingTweaksMode::Default);
        assert!(cfg.mode.buttons_enabled());
        assert!(cfg.mode.hotkeys_enabled());
        assert!(cfg.compress_requires_crafting_grid);
        assert!(cfg.right_click_crafts_stack);
        assert!(!cfg.hide_vanilla_crafting_guide);
        assert_eq!(cfg.vanilla_crafting_guide_offset_x, -25);
        assert_eq!(cfg.vanilla_crafting_guide_offset_y, 5);
        assert!(cfg.is_compress_denied("minecraft:sandstone"));
        assert!(cfg.is_compress_denied("minecraft:iron_trapdoor"));
        assert!(!cfg.is_compress_denied("minecraft:iron_ingot"));

        cfg.disabled_addons.insert("extendedcrafting".into());
        assert_eq!(
            cfg.mode_for_namespace("extendedcrafting"),
            CraftingTweaksMode::Disabled
        );
        assert_eq!(
            cfg.mode_for_namespace("minecraft"),
            CraftingTweaksMode::Default
        );

        assert_eq!(
            CraftingTweaksMode::from_choice_index(CraftingTweaksMode::Buttons.to_choice_index() as u32),
            CraftingTweaksMode::Buttons
        );
        assert!(CraftingTweaksMode::Buttons.buttons_enabled());
        assert!(!CraftingTweaksMode::Buttons.hotkeys_enabled());
        assert!(!CraftingTweaksMode::Hotkeys.buttons_enabled());
        assert!(CraftingTweaksMode::Hotkeys.hotkeys_enabled());
    }

    #[test]
    fn builtin_grid_registry_matches_upstream_defaults() {
        let grids = builtin_grids();
        assert_eq!(grids.len(), 14); // 2 vanilla + 12 mod compat definitions

        let crafting = find_grid("inventory", Some("minecraft:crafting")).unwrap();
        assert_eq!((crafting.width, crafting.height, crafting.start_slot), (3, 3, 1));
        assert_eq!(crafting.visible_buttons().len(), 3);

        let inv = find_grid("inventory", None).unwrap();
        assert_eq!((inv.width, inv.height, inv.start_slot), (2, 2, 1));
        assert!(inv.hide_buttons);
        assert!(inv.visible_buttons().is_empty());

        // AE2 ships disabled by default just like ae2.json / ae2_wireless.json.
        assert!(find_grid("inventory", Some("ae2:crafting_term")).is_none());
        assert!(find_grid("inventory", Some("extendedcrafting:ultimate_table")).is_some());
        assert!(find_grid("inventory", Some("toms_storage:crafting_terminal")).is_some());

        let adv_auto = find_grid("inventory", Some("extendedcrafting:advanced_auto_table")).unwrap();
        assert_eq!(adv_auto.align, ButtonAlignment::Right);
        assert_eq!(adv_auto.button_offset_x, 0);
        assert_eq!(adv_auto.button_offset_y, 36);
    }

    #[test]
    fn compute_button_rects_aligns_all_four_sides() {
        let panel = [100.0, 50.0, 176.0, 166.0];
        let origin = [30.0, 17.0];
        let btns = TweakType::ALL;

        let left = compute_button_rects(panel, origin, 3, 3, ButtonAlignment::Left, &btns);
        assert_eq!(left.len(), 3);
        assert!(left[0].1[0] < panel[0] + origin[0]);
        assert!(left[1].1[1] > left[0].1[1]);

        let right = compute_button_rects(panel, origin, 3, 3, ButtonAlignment::Right, &btns);
        assert!(right[0].1[0] > panel[0] + origin[0] + 54.0);

        let right_off = compute_button_rects_with_offset(
            panel,
            origin,
            5,
            5,
            ButtonAlignment::Right,
            [0.0, 36.0],
            &btns,
        );
        assert!((right_off[0].1[1] - (panel[1] + origin[1] + 36.0)).abs() < 0.001);

        let top = compute_button_rects(panel, origin, 3, 3, ButtonAlignment::Top, &btns);
        assert!(top[0].1[1] < panel[1] + origin[1]);

        let bottom = compute_button_rects(panel, origin, 3, 3, ButtonAlignment::Bottom, &btns);
        assert!(bottom[0].1[1] > panel[1] + origin[1] + 54.0);
    }

    #[test]
    fn rotate_3x3_cw_ccw_and_center_untouched() {
        assert_eq!(rotate_slot_id_3x3(4, false), None);
        assert_eq!(rotate_slot_id_3x3(4, true), None);
        assert_eq!(rotate_slot_id_3x3(0, false), Some(1));
        assert_eq!(rotate_slot_id_3x3(0, true), Some(3));

        let orig = vec![
            item("a", 1),
            item("b", 2),
            item("c", 3),
            item("d", 4),
            item("center", 5),
            item("f", 6),
            item("g", 7),
            item("h", 8),
            item("i", 9),
        ];
        let cw = rotate_grid(&orig, 3, 3, false);
        assert_eq!(cw[4], orig[4]);
        assert_eq!(cw[1], orig[0]);
        assert_eq!(cw[2], orig[1]);
        assert_eq!(cw[5], orig[2]);
        assert_eq!(cw[8], orig[5]);
        assert_eq!(cw[7], orig[8]);
        assert_eq!(cw[6], orig[7]);
        assert_eq!(cw[3], orig[6]);
        assert_eq!(cw[0], orig[3]);

        // CCW is the exact inverse of CW.
        assert_eq!(rotate_grid(&cw, 3, 3, true), orig);

        // 8 CW rotations return to identity.
        let mut cur = orig.clone();
        for _ in 0..8 {
            cur = rotate_grid(&cur, 3, 3, false);
        }
        assert_eq!(cur, orig);
    }

    #[test]
    fn rotate_2x2_and_large_square_grids() {
        let orig2 = vec![item("a", 1), item("b", 2), item("c", 3), item("d", 4)];
        let cw2 = rotate_grid(&orig2, 2, 2, false);
        assert_eq!(cw2, vec![item("c", 3), item("a", 1), item("d", 4), item("b", 2)]);
        assert_eq!(rotate_grid(&cw2, 2, 2, true), orig2);

        // 5x5 outer ring has 16 cells, inner ring has 8 cells, center stays fixed.
        let orig5: Vec<Option<SlotItem>> = (0..25)
            .map(|i| Some(SlotItem::new(format!("i{i}"), 1, 64)))
            .collect();
        let cw5 = rotate_grid(&orig5, 5, 5, false);
        assert_eq!(cw5[12], orig5[12]); // center untouched
        assert_eq!(rotate_grid(&cw5, 5, 5, true), orig5);
        assert_eq!(total_counts(&cw5), total_counts(&orig5));

        // 2x3 rectangular grid inverse check.
        let orig23: Vec<Option<SlotItem>> = (0..6)
            .map(|i| Some(SlotItem::new(format!("r{i}"), 1, 64)))
            .collect();
        let cw23 = rotate_grid(&orig23, 2, 3, false);
        assert_eq!(rotate_grid(&cw23, 2, 3, true), orig23);
    }

    #[test]
    fn balance_grid_splits_evenly_and_respects_components_and_unstackables() {
        let grid = vec![
            item("minecraft:oak_planks", 10),
            item("minecraft:oak_planks", 2),
            item("minecraft:oak_planks", 3),
            item_fp("minecraft:oak_planks", 8, 99), // different component fingerprint
            Some(SlotItem::new("minecraft:diamond_sword", 1, 1)),
            None,
            None,
            None,
            None,
        ];
        let bal = balance_grid(&grid);
        assert_eq!(bal[0].as_ref().unwrap().count, 5);
        assert_eq!(bal[1].as_ref().unwrap().count, 5);
        assert_eq!(bal[2].as_ref().unwrap().count, 5);
        assert_eq!(bal[3].as_ref().unwrap().count, 8);
        assert_eq!(bal[4].as_ref().unwrap().count, 1);

        // Remainder goes round-robin to earlier slots (10 -> 4,3,3).
        let rem_grid = vec![
            item("minecraft:stick", 8),
            item("minecraft:stick", 1),
            item("minecraft:stick", 1),
        ];
        let rem_bal = balance_grid(&rem_grid);
        let counts: Vec<u32> = rem_bal.iter().map(|s| s.as_ref().unwrap().count).collect();
        assert_eq!(counts, vec![4, 3, 3]);
    }

    #[test]
    fn spread_grid_fills_empty_slots_and_handles_singleton() {
        let grid = vec![
            item("minecraft:iron_ingot", 18),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ];
        let spread = spread_grid(&grid);
        assert!(spread.iter().all(|s| s.as_ref().unwrap().count == 2));

        // Only 2 items in a 9-slot grid: spreads into 1 + 1 and stops cleanly.
        let small = vec![
            item("minecraft:gold_ingot", 2),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ];
        let small_spread = spread_grid(&small);
        assert_eq!(small_spread.iter().filter(|s| s.is_some()).count(), 2);
        assert_eq!(total_counts(&small_spread), total_counts(&small));
    }

    #[test]
    fn clear_grid_normal_force_and_phantom() {
        let grid = vec![item("minecraft:cobblestone", 10), item("minecraft:dirt", 5)];
        let inv = vec![item("minecraft:cobblestone", 60), None]; // room for 4 cobble + 64 of one item

        let normal = plan_clear_grid(&grid, &inv, false, false);
        assert_eq!(normal.inv_after[0].as_ref().unwrap().count, 64);
        assert_eq!(normal.inv_after[1], item("minecraft:cobblestone", 6));
        assert_eq!(normal.grid_after[0], None);
        assert_eq!(normal.grid_after[1], item("minecraft:dirt", 5));
        assert!(normal.dropped.is_empty());
        assert_eq!(normal.slots_to_quick_move, vec![0]);
        assert!(normal.slots_to_throw.is_empty());

        let forced = plan_clear_grid(&grid, &inv, true, false);
        assert_eq!(forced.grid_after, vec![None, None]);
        assert_eq!(forced.dropped, vec![SlotItem::new("minecraft:dirt", 5, 64)]);
        assert_eq!(forced.slots_to_throw, vec![1]);

        let phantom = plan_clear_grid(&grid, &inv, false, true);
        assert_eq!(phantom.grid_after, vec![None, None]);
        assert_eq!(phantom.inv_after, inv);
        assert!(phantom.dropped.is_empty());
    }

    #[test]
    fn click_planner_rotate_preserves_items_for_distinct_and_duplicate_grids() {
        // Distinct 3x3 items -> cycle rotation.
        let orig = vec![
            item("minecraft:stone", 1),
            item("minecraft:dirt", 2),
            item("minecraft:sand", 3),
            item("minecraft:gravel", 4),
            item("minecraft:clay", 5),
            item("minecraft:oak_log", 6),
            item("minecraft:birch_log", 7),
            item("minecraft:spruce_log", 8),
            item("minecraft:oak_planks", 9),
        ];
        let mut slots = vec![None]; // result slot 0
        slots.extend(orig.clone());
        let mut cursor = None;
        let ops = plan_rotate_clicks(1, &orig, true, 3, 3, false);
        assert_eq!(ops.len(), 9);
        simulate_clicks(&mut slots, &mut cursor, &ops);
        assert_eq!(cursor, None);
        assert_eq!(&slots[1..10], rotate_grid(&orig, 3, 3, false).as_slice());

        // Duplicate/stackable items in adjacent ring slots -> merge-safe fallback.
        let dup = vec![
            item("minecraft:oak_planks", 3),
            item("minecraft:oak_planks", 1),
            None,
            None,
            item("minecraft:stick", 2),
            None,
            item("minecraft:cobblestone", 4),
            None,
            None,
        ];
        let mut dup_slots = vec![None];
        dup_slots.extend(dup.clone());
        let mut dup_cursor = None;
        let dup_ops = plan_rotate_clicks(1, &dup, true, 3, 3, false);
        simulate_clicks(&mut dup_slots, &mut dup_cursor, &dup_ops);
        assert_eq!(dup_cursor, None);
        assert_eq!(&dup_slots[1..10], rotate_grid(&dup, 3, 3, false).as_slice());
        assert_eq!(total_counts(&dup_slots[1..10]), total_counts(&dup));
    }

    #[test]
    fn click_planner_balance_and_spread_conserve_every_item() {
        let orig = vec![
            item("minecraft:iron_ingot", 14),
            item("minecraft:iron_ingot", 1),
            item("minecraft:iron_ingot", 2),
            item("minecraft:stick", 5),
            item("minecraft:stick", 1),
            None,
            None,
            None,
            None,
        ];
        let mut slots = vec![None];
        slots.extend(orig.clone());
        let mut cursor = None;
        let ops = plan_balance_clicks(1, &orig, true);
        assert!(!ops.is_empty());
        simulate_clicks(&mut slots, &mut cursor, &ops);
        assert_eq!(cursor, None);
        assert_eq!(&slots[1..10], balance_grid(&orig).as_slice());
        assert_eq!(total_counts(&slots[1..10]), total_counts(&orig));

        // Already balanced -> zero clicks.
        assert!(plan_balance_clicks(1, &slots[1..10], true).is_empty());

        // Spread single large stack into empty 3x3 grid.
        let one = vec![
            item("minecraft:coal", 20),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ];
        let mut s2 = vec![None];
        s2.extend(one.clone());
        let mut c2 = None;
        let ops2 = plan_spread_clicks(1, &one, true);
        simulate_clicks(&mut s2, &mut c2, &ops2);
        assert_eq!(c2, None);
        assert_eq!(&s2[1..10], spread_grid(&one).as_slice());
        assert_eq!(total_counts(&s2[1..10]), total_counts(&one));
    }

    #[test]
    fn compression_classifier_and_planner_respect_denylist_and_grid_size() {
        let deny: BTreeSet<String> = DEFAULT_COMPRESS_DENYLIST
            .iter()
            .map(|s| (*s).to_owned())
            .collect();

        let iron_block = classify_compression_recipe(
            "minecraft:iron_block",
            &[Some("minecraft:iron_ingot"); 9],
            "minecraft:iron_block",
            1,
            3,
            3,
            &deny,
        )
        .unwrap();
        assert_eq!(iron_block.input_count, 9);
        assert!(!iron_block.is_decompress);

        let iron_decomp = classify_compression_recipe(
            "minecraft:iron_ingot_from_iron_block",
            &[Some("minecraft:iron_block")],
            "minecraft:iron_ingot",
            9,
            1,
            1,
            &deny,
        )
        .unwrap();
        assert!(iron_decomp.is_decompress);
        assert_eq!(iron_decomp.output_count, 9);

        // Sandstone is on the default denylist.
        assert!(classify_compression_recipe(
            "minecraft:sandstone",
            &[Some("minecraft:sand"); 4],
            "minecraft:sandstone",
            1,
            2,
            2,
            &deny,
        )
        .is_none());

        let rules_list = vec![iron_block, iron_decomp];
        let one = plan_compress("minecraft:iron_ingot", 30, &rules_list, CompressType::CompressOne, 64, 3, 3).unwrap();
        assert_eq!((one.crafts, one.total_input_consumed, one.total_output_produced), (1, 9, 1));

        let all = plan_compress("minecraft:iron_ingot", 30, &rules_list, CompressType::CompressAll, 64, 3, 3).unwrap();
        assert_eq!((all.crafts, all.total_input_consumed, all.total_output_produced), (3, 27, 3));

        // 3x3 compression cannot fit in 2x2 inventory grid.
        assert!(plan_compress("minecraft:iron_ingot", 30, &rules_list, CompressType::CompressOne, 64, 2, 2).is_none());

        // Decompress stack caps output at one full stack (64 / 9 = 7 crafts -> 63 ingots).
        let ds = plan_compress("minecraft:iron_block", 20, &rules_list, CompressType::DecompressStack, 64, 2, 2).unwrap();
        assert_eq!((ds.crafts, ds.total_output_produced), (7, 63));
    }

    #[test]
    fn refill_and_transfer_stack_logic() {
        let last = LastCrafted {
            recipe_id: "minecraft:stick".into(),
            width: 2,
            height: 2,
            cells: vec![item("minecraft:oak_planks", 1), None, item("minecraft:oak_planks", 1), None],
        };
        let grid = vec![None, None, None, None];
        let inv = vec![item("minecraft:oak_planks", 10)];

        let one = plan_refill(&grid, &inv, &last, false);
        assert_eq!(one.iterations, 1);
        assert_eq!(one.moves.len(), 2);

        let full = plan_refill(&grid, &inv, &last, true);
        assert_eq!(full.iterations, 5);
        assert_eq!(full.moves.len(), 10);

        let g2 = vec![item("minecraft:oak_planks", 60), None, None, None];
        let moves = plan_transfer_stack(&g2, &SlotItem::new("minecraft:oak_planks", 10, 64));
        assert_eq!(moves, vec![(0, 4), (1, 6)]);

        assert_eq!(plan_right_click_craft_stack(true, true), vec![ClickOp::QuickMove(0)]);
        assert!(plan_right_click_craft_stack(false, true).is_empty());
        assert!(plan_right_click_craft_stack(true, false).is_empty());
    }

    #[test]
    fn command_parser_and_formatters() {
        assert_eq!(
            parse_command(&["craftingtweaks".into(), "debug".into()], None),
            Some(CtCommand::DebugToggle)
        );
        assert_eq!(
            parse_command(&["craftingtweaks".into(), "mode".into()], Some("buttons")),
            Some(CtCommand::SetMode(CraftingTweaksMode::Buttons))
        );
        assert_eq!(
            parse_command(&["craftingtweaks".into(), "mode".into()], Some("bogus")),
            None
        );
        assert_eq!(
            parse_command(
                &["craftingtweaks".into(), "denylist".into(), "add".into()],
                Some("minecraft:glowstone")
            ),
            Some(CtCommand::DenylistAdd("minecraft:glowstone".into()))
        );
        assert_eq!(format_debug_message(true), "Crafting Tweaks debug mode: true");
        let msg = format_status_message(&CraftingTweaksConfig::default(), Some("minecraft:stick"));
        assert!(msg.contains("mode=default"));
        assert!(msg.contains("grids=12/14"));
        assert!(msg.contains("last_crafted=minecraft:stick"));
    }

    #[test]
    fn balance_handles_overstacked_synthetic_input_without_looping() {
        let over = vec![
            Some(SlotItem::new("minecraft:ender_pearl", 20, 16)),
            Some(SlotItem::new("minecraft:ender_pearl", 20, 16)),
        ];
        let out = balance_grid(&over);
        assert_eq!(out, over);
    }

    #[test]
    fn spread_handles_two_pairs_and_full_grid_balances() {
        let pairs = vec![
            item("minecraft:iron_ingot", 2),
            item("minecraft:iron_ingot", 2),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ];
        let out = spread_grid(&pairs);
        assert_eq!(out.iter().filter(|s| s.is_some()).count(), 4);
        assert_eq!(total_counts(&out), total_counts(&pairs));

        let full = vec![
            item("minecraft:iron_ingot", 10),
            item("minecraft:iron_ingot", 2),
            item("minecraft:iron_ingot", 3),
        ];
        let full_out = spread_grid(&full);
        assert_eq!(full_out, balance_grid(&full));
    }

    #[test]
    fn click_planner_rotate_full_grid_with_duplicates_conserves_items() {
        let full_dup = vec![
            item("minecraft:oak_planks", 2),
            item("minecraft:oak_planks", 1),
            item("minecraft:stone", 1),
            item("minecraft:oak_planks", 1),
            item("minecraft:stick", 3),
            item("minecraft:dirt", 1),
            item("minecraft:sand", 1),
            item("minecraft:gravel", 1),
            item("minecraft:clay", 1),
        ];
        let mut slots = vec![None];
        slots.extend(full_dup.clone());
        let mut cursor = None;
        let ops = plan_rotate_clicks(1, &full_dup, true, 3, 3, false);
        assert!(!ops.is_empty());
        simulate_clicks(&mut slots, &mut cursor, &ops);
        assert_eq!(cursor, None);
        assert_eq!(&slots[1..10], rotate_grid(&full_dup, 3, 3, false).as_slice());
        assert_eq!(total_counts(&slots[1..10]), total_counts(&full_dup));
    }

    #[test]
    fn remap_last_crafted_and_infer_matrix_dims() {
        assert_eq!(infer_matrix_dims(4), (2, 2));
        assert_eq!(infer_matrix_dims(9), (3, 3));
        assert_eq!(infer_matrix_dims(25), (5, 5));
        assert_eq!(infer_matrix_dims(49), (7, 7));
        assert_eq!(infer_matrix_dims(81), (9, 9));

        // 2x2 stick crafted in inventory -> refilled in 3x3 crafting table uses stride 3.
        let stick_2x2 = LastCrafted {
            recipe_id: "minecraft:stick".into(),
            width: 2,
            height: 2,
            cells: vec![
                item("minecraft:oak_planks", 1),
                None,
                item("minecraft:oak_planks", 1),
                None,
            ],
        };
        let on_3x3 = remap_last_crafted_for_grid(&stick_2x2, 3, 3).unwrap();
        assert_eq!((on_3x3.width, on_3x3.height), (3, 3));
        assert_eq!(on_3x3.cells.len(), 9);
        assert_eq!(on_3x3.cells[0], item("minecraft:oak_planks", 1));
        assert_eq!(on_3x3.cells[3], item("minecraft:oak_planks", 1));
        assert_eq!(on_3x3.cells[2], None);

        // 2x2 recipe placed in bottom-right of 3x3 table crops cleanly to 2x2 inventory.
        let on_3x3_offset = LastCrafted {
            recipe_id: "minecraft:crafting_table".into(),
            width: 3,
            height: 3,
            cells: vec![
                None,
                None,
                None,
                None,
                item("minecraft:oak_planks", 1),
                item("minecraft:oak_planks", 1),
                None,
                item("minecraft:oak_planks", 1),
                item("minecraft:oak_planks", 1),
            ],
        };
        let on_2x2 = remap_last_crafted_for_grid(&on_3x3_offset, 2, 2).unwrap();
        assert_eq!(on_2x2.cells.len(), 4);
        assert!(on_2x2.cells.iter().all(Option::is_some));

        // 3x3 full recipe does not fit in 2x2 inventory.
        let pickaxe_3x3 = LastCrafted {
            recipe_id: "minecraft:stone_pickaxe".into(),
            width: 3,
            height: 3,
            cells: vec![
                item("minecraft:cobblestone", 1),
                item("minecraft:cobblestone", 1),
                item("minecraft:cobblestone", 1),
                None,
                item("minecraft:stick", 1),
                None,
                None,
                item("minecraft:stick", 1),
                None,
            ],
        };
        assert!(remap_last_crafted_for_grid(&pickaxe_3x3, 2, 2).is_none());
    }

    #[test]
    fn select_compress_rule_prefers_3x3_and_falls_back_to_2x2() {
        let deny = BTreeSet::new();
        let r2 = classify_compression_recipe(
            "test:comp_2x2",
            &[Some("test:ing"); 4],
            "test:block_4",
            1,
            2,
            2,
            &deny,
        )
        .unwrap();
        let r3 = classify_compression_recipe(
            "test:comp_3x3",
            &[Some("test:ing"); 9],
            "test:block_9",
            1,
            3,
            3,
            &deny,
        )
        .unwrap();
        let list = vec![r2, r3];

        // 3x3 grid with 9 items -> picks 3x3 rule.
        assert_eq!(
            select_compress_rule("test:ing", 9, &list, CompressType::CompressOne, 3, 3)
                .unwrap()
                .recipe_id,
            "test:comp_3x3"
        );
        // 2x2 grid with 9 items -> falls back to 2x2 rule.
        assert_eq!(
            select_compress_rule("test:ing", 9, &list, CompressType::CompressOne, 2, 2)
                .unwrap()
                .recipe_id,
            "test:comp_2x2"
        );
        // 3x3 grid with only 4 items -> falls back to 2x2 rule.
        assert_eq!(
            select_compress_rule("test:ing", 4, &list, CompressType::CompressOne, 3, 3)
                .unwrap()
                .recipe_id,
            "test:comp_2x2"
        );
    }

    #[test]
    fn clear_phantom_clicks_emit_nothing_and_transfer_respects_fingerprint() {
        let grid = vec![item("minecraft:stone", 4), None];
        let inv = vec![None; 4];
        assert!(plan_clear_clicks_with_phantom(1, &grid, &inv, true, true).is_empty());

        let g_fp = vec![item_fp("minecraft:oak_planks", 10, 123), None];
        let src = SlotItem::new("minecraft:oak_planks", 5, 64).with_fingerprint(456);
        assert_eq!(plan_transfer_stack(&g_fp, &src), vec![(1, 5)]);

        let unstack = SlotItem::new("minecraft:diamond_sword", 1, 1);
        assert_eq!(plan_transfer_stack(&[None, None], &unstack), vec![(0, 1)]);
    }
}
