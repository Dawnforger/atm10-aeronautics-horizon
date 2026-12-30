#[cfg(test)]
// rules.rs is shared with the mod crate, which uses the remaining helpers.
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_constants_match_upstream_jar() {
        assert_eq!(MOD_ID, "polyeng");
        assert_eq!(SELECT_ACTION, "polyeng$selectRecipe");
        assert_eq!(AE2WTLIB_Y_OFFSET, -19);
        assert_eq!(OUTPUT_BUTTON_SIZE, 25.0);
        assert_eq!(SELECTOR_BUTTON_SIZE, 16.0);
        assert_eq!(SPRITES_OUTPUT.enabled, "polyeng:output_button");
        assert_eq!(SPRITES_OUTPUT.highlighted, "polyeng:output_button_highlighted");
        assert_eq!(SPRITES_CURRENT_OUTPUT.enabled, "polyeng:current_output");
        assert_eq!(
            SPRITES_CURRENT_OUTPUT.highlighted,
            "polyeng:current_output_highlighted"
        );
        assert_eq!(SPRITES_SELECTOR.enabled, "polyeng:selector_button");
        assert_eq!(
            SPRITES_SELECTOR.highlighted,
            "polyeng:selector_button_highlighted"
        );
    }

    #[test]
    fn id_validation_accepts_namespaced_and_rejects_bad() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BadCase:item"));
        assert!(is_valid_resource_id("minecraft:oak_planks"));
        assert!(is_valid_resource_id("ae2:crafting/network_tool"));
        assert!(!is_valid_resource_id("oak_planks"));
        assert!(!is_valid_resource_id("a:b:c"));
        assert!(!is_valid_resource_id(":empty"));
        assert!(!is_valid_resource_id("empty:"));
        // Total length (including namespace and colon) must respect MAX_RECIPE_ID_LEN.
        let long_ns = "a".repeat(120);
        let long_path = "b".repeat(100);
        assert!(!is_valid_resource_id(&format!("{long_ns}:{long_path}")));
        let exact_path = "b".repeat(MAX_RECIPE_ID_LEN - 2);
        assert!(is_valid_resource_id(&format!("a:{exact_path}")));
        assert!(!is_valid_resource_id(&format!("a:{exact_path}x")));
    }

    #[test]
    fn classify_terminal_menus_matches_instanceof_checks() {
        assert_eq!(
            classify_terminal_menu(Some(AE2_CRAFTING_TERM_MENU)),
            Some(TerminalKind::CraftingTerminal)
        );
        assert_eq!(
            classify_terminal_menu(Some(AE2_PATTERN_ENCODING_TERM_MENU)),
            Some(TerminalKind::PatternEncodingTerminal)
        );
        assert_eq!(
            classify_terminal_menu(Some(AE2WTLIB_WCT_MENU)),
            Some(TerminalKind::WirelessCraftingTerminal)
        );
        assert_eq!(classify_terminal_menu(Some("minecraft:crafting")), None);
        assert_eq!(classify_terminal_menu(None), None);
    }

    #[test]
    fn ae2wtlib_y_pos_matches_bytecode() {
        // WCTMenu with ae2wtlib loaded: outputSlotY - (-19) == outputSlotY + 19
        assert_eq!(
            ae2wtlib_widget_y(TerminalKind::WirelessCraftingTerminal, 40, AE2WTLIB_Y_OFFSET, 20, true),
            59
        );
        // Without ae2wtlib loaded: defaultY
        assert_eq!(
            ae2wtlib_widget_y(TerminalKind::WirelessCraftingTerminal, 40, AE2WTLIB_Y_OFFSET, 20, false),
            20
        );
        // Standard crafting terminal even when ae2wtlib loaded: defaultY
        assert_eq!(
            ae2wtlib_widget_y(TerminalKind::CraftingTerminal, 40, AE2WTLIB_Y_OFFSET, 20, true),
            20
        );
    }

    #[test]
    fn pattern_terminal_widget_gated_on_crafting_mode() {
        let mut state = TerminalMenuState::new(TerminalKind::PatternEncodingTerminal);
        assert!(state.is_widget_active());

        state.set_encoding_mode(EncodingMode::Processing);
        assert!(!state.is_widget_active());
        assert!(!state.popup_open);

        state.set_encoding_mode(EncodingMode::SmithingTable);
        assert!(!state.is_widget_active());

        state.set_encoding_mode(EncodingMode::Stonecutting);
        assert!(!state.is_widget_active());

        state.set_encoding_mode(EncodingMode::Crafting);
        assert!(state.is_widget_active());
    }

    #[test]
    fn menu_mixins_state_transitions() {
        let mut pattern = TerminalMenuState::new(TerminalKind::PatternEncodingTerminal);
        pattern.on_select_action("minecraft:oak_planks");
        assert_eq!(pattern.current_recipe.as_deref(), Some("minecraft:oak_planks"));
        assert!(pattern.output_sync_pending);
        pattern.on_set_item_slot();
        assert_eq!(pattern.current_recipe, None);

        let mut crafting = TerminalMenuState::new(TerminalKind::CraftingTerminal);
        crafting.on_server_data_sync();
        assert!(crafting.output_sync_pending);
        crafting.on_toggle_terminal_style();
        assert!(crafting.take_offsets_dirty());
        assert!(!crafting.take_offsets_dirty());
    }

    #[test]
    fn widget_layout_and_hit_testing() {
        let layout = compute_widget_layout(
            TerminalKind::CraftingTerminal,
            [100.0, 50.0],
            [124, 35],
            false,
            3,
            true,
        );
        assert_eq!(layout.selector.w, 16.0);
        assert_eq!(layout.selector.h, 16.0);
        assert!(layout.selector.contains([layout.selector.x + 1.0, layout.selector.y + 1.0]));
        assert!(!layout.selector.contains([layout.selector.x + 16.0, layout.selector.y]));
        assert_eq!(layout.popup_buttons.len(), 3);
        assert_eq!(layout.popup_buttons[0].1.w, 25.0);
        assert_eq!(layout.popup_buttons[0].1.h, 25.0);

        let closed = compute_widget_layout(
            TerminalKind::CraftingTerminal,
            [100.0, 50.0],
            [124, 35],
            false,
            3,
            false,
        );
        assert!(closed.popup_buttons.is_empty());

        // WCTMenu with ae2wtlib loaded shifts selector Y to output_slot_rel[1] - (-19) = 54.
        let wct = compute_widget_layout(
            TerminalKind::WirelessCraftingTerminal,
            [100.0, 50.0],
            [124, 35],
            true,
            12,
            true,
        );
        assert_eq!(wct.selector.y, 50.0 + 35.0 + 19.0);
        // UI popup row caps at 9 buttons (remaining indices stay accessible via /polyeng pick).
        assert_eq!(wct.popup_buttons.len(), 9);
        // Single or zero recipes produce no popup row even when popup_open is true.
        let single = compute_widget_layout(
            TerminalKind::CraftingTerminal,
            [100.0, 50.0],
            [124, 35],
            false,
            1,
            true,
        );
        assert!(single.popup_buttons.is_empty());
        // Popup row sits strictly above the selector button.
        assert!(wct.popup_buttons[0].1.y + wct.popup_buttons[0].1.h <= wct.selector.y);
    }

    #[test]
    fn select_message_wire_round_trip_and_validation() {
        let sel = SelectMessage::SelectRecipe("mod_a:gear".into());
        let bytes = sel.encode().unwrap();
        assert_eq!(SelectMessage::decode(&bytes), Some(sel));

        let clr = SelectMessage::Clear;
        assert_eq!(SelectMessage::decode(&clr.encode().unwrap()), Some(clr));

        let mode = SelectMessage::SetMode(EncodingMode::Stonecutting);
        assert_eq!(SelectMessage::decode(&mode.encode().unwrap()), Some(mode));

        assert!(SelectMessage::SelectRecipe("BAD".into()).encode().is_none());
        assert!(SelectMessage::decode(&[]).is_none());
        assert!(SelectMessage::decode(&[99]).is_none());
        assert!(SelectMessage::decode(&[1, 5, 0, b'a', b':', b'b']).is_none());
        assert!(SelectMessage::decode(&[1, 3, 0, b'a', b':', b'b', b'x']).is_none());
        assert!(SelectMessage::decode(&[1, 3, 0, 0xFF, b':', b'b']).is_none());
        assert!(SelectMessage::decode(&[1, 0, 0]).is_none());
        assert!(SelectMessage::decode(&[2, 0]).is_none());
        assert!(SelectMessage::decode(&[3, 99]).is_none());
        assert!(SelectMessage::decode(&vec![0u8; MAX_PAYLOAD_BYTES + 1]).is_none());
    }

    #[test]
    fn encoding_mode_parse_aliases_and_reject_unknown() {
        assert_eq!(EncodingMode::parse("crafting"), Some(EncodingMode::Crafting));
        assert_eq!(EncodingMode::parse(" CRAFT "), Some(EncodingMode::Crafting));
        assert_eq!(EncodingMode::parse("process"), Some(EncodingMode::Processing));
        assert_eq!(EncodingMode::parse("smithing"), Some(EncodingMode::SmithingTable));
        assert_eq!(EncodingMode::parse("smithing_table"), Some(EncodingMode::SmithingTable));
        assert_eq!(EncodingMode::parse("stonecutter"), Some(EncodingMode::Stonecutting));
        assert_eq!(EncodingMode::parse("stonecutting"), Some(EncodingMode::Stonecutting));
        assert_eq!(EncodingMode::parse("unknown"), None);
        assert_eq!(EncodingMode::parse(""), None);
    }

    #[test]
    fn fnv1a_hasher_is_deterministic_and_sensitive() {
        use std::hash::Hasher;
        let mut h1 = Fnv1aHasher::default();
        h1.write(b"abc");
        let mut h2 = Fnv1aHasher::default();
        h2.write_bytes(b"abc");
        assert_eq!(h1.finish(), h2.finish_u64());
        let mut h3 = Fnv1aHasher::default();
        h3.write_bytes(b"abd");
        assert_ne!(h1.finish(), h3.finish_u64());
    }

    #[test]
    fn menu_close_preserves_preference_and_kind_switch_resets_terminal() {
        let mut store = SelectionStore::new();
        let p = 77u128;
        let recipes = vec!["a:one".to_owned(), "b:two".to_owned()];
        store.record_conflicts(p, &recipes, &recipes, 9, 3);
        assert_eq!(
            store.select_recipe(p, "b:two", true),
            SelectOutcome::Applied("b:two".into())
        );
        store.set_encoding_mode(p, EncodingMode::Processing);
        store.terminal_mut(p, TerminalKind::CraftingTerminal).popup_open = true;
        // Switching terminal kind resets mode/popup cleanly.
        assert_eq!(
            store.terminal(p).unwrap().encoding_mode,
            EncodingMode::Crafting
        );
        store.on_menu_closed(p);
        assert!(store.last_conflicts(p).is_none());
        assert!(!store.terminal(p).unwrap().popup_open);
        assert!(!store.terminal(p).unwrap().output_sync_pending);
        // Preferred selection persists for future grids.
        assert_eq!(store.preferred(p), Some("b:two"));
        assert_eq!(store.override_count(), 1);
    }

    #[test]
    fn selection_store_coexists_with_polymorph_and_queues_refresh() {
        let mut store = SelectionStore::new();
        let p1 = 1u128;
        let p2 = 2u128;
        let recipes = vec![
            "mod_a:copper_ingot".to_owned(),
            "mod_b:copper_ingot".to_owned(),
        ];
        let results = vec!["mod_a:copper".to_owned(), "mod_b:copper".to_owned()];
        let sig = grid_signature(3, &[(Some("minecraft:iron_ingot"), 1), (None, 0)]);
        assert_eq!(sig, grid_signature(3, &[(Some("minecraft:iron_ingot"), 1), (None, 0)]));
        assert_ne!(sig, grid_signature(2, &[(Some("minecraft:iron_ingot"), 1), (None, 0)]));

        // No explicit choice -> None (polymorph or vanilla index 0 keeps control).
        assert_eq!(store.choose_index(p1, &recipes), None);

        store.record_conflicts(p1, &recipes, &results, sig, 3);
        assert_eq!(
            store.select_recipe(p1, "mod_c:missing", true),
            SelectOutcome::NotInAvailableRecipes
        );
        assert_eq!(
            store.select_recipe(p1, "mod_b:copper_ingot", true),
            SelectOutcome::Applied("mod_b:copper_ingot".into())
        );
        assert_eq!(
            store.select_recipe(p1, "mod_b:copper_ingot", true),
            SelectOutcome::Unchanged("mod_b:copper_ingot".into())
        );
        assert_eq!(store.choose_index(p1, &recipes), Some(1));
        assert_eq!(store.choose_index(p2, &recipes), None);

        // Pending refreshes drained deterministically sorted.
        store.record_conflicts(p2, &recipes, &results, sig, 3);
        assert_eq!(store.pick_index(p2, 0), Ok("mod_a:copper_ingot".into()));
        assert_eq!(store.pick_index(p2, 5).is_err(), true);
        assert_eq!(store.pick_index(p2, -1).is_err(), true);
        assert_eq!(store.take_pending_refreshes(), vec![p1, p2]);
        assert!(store.take_pending_refreshes().is_empty());

        // Clear removes override and schedules refresh.
        assert_eq!(store.clear_player(p1), SelectOutcome::Cleared);
        assert_eq!(store.clear_player(p1), SelectOutcome::AlreadyClear);
        assert_eq!(store.choose_index(p1, &recipes), None);
        assert_eq!(store.take_pending_refreshes(), vec![p1]);
    }

    #[test]
    fn formatters_report_status_and_conflicts() {
        let s = format_status(true, false, true, Some("a:b"), 2, EncodingMode::Crafting);
        assert!(s.contains("ae2=true"));
        assert!(s.contains("ae2wtlib=false"));
        assert!(s.contains("polymorph=true"));
        assert!(s.contains("selected=a:b"));
        assert!(s.contains("conflicts=2"));

        let snap = ConflictSnapshot {
            recipes: vec!["a:one".into(), "b:two".into()],
            result_ids: vec!["a:out".into(), "b:out".into()],
            grid_signature: 1,
            width: 3,
        };
        let list = format_conflict_list(Some(&snap), Some("b:two"));
        assert!(list.contains("[0] a:one"));
        assert!(list.contains("[1]* b:two"));
        assert_eq!(format_conflict_list(None, None), "polyeng: no active recipe conflicts");
    }
}
