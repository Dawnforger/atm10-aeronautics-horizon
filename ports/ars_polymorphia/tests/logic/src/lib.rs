#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    fn pair() -> Vec<String> {
        vec![
            "minecraft:oak_planks".to_owned(),
            "ars_nouveau:archwood_planks".to_owned(),
        ]
    }

    #[test]
    fn mod_id_and_recipe_id_validation() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_recipe_id(RESET_CHANNEL));
        assert!(is_valid_recipe_id(SYNC_CHANNEL));
        assert!(is_valid_recipe_id(SELECT_CHANNEL));
        assert!(is_valid_recipe_id("minecraft:crafting/oak_planks"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_recipe_id("oak_planks"));
        assert!(!is_valid_recipe_id(":oak_planks"));
        assert!(!is_valid_recipe_id("minecraft:"));
        assert!(!is_valid_recipe_id("minecraft:a:b"));
        assert!(!is_valid_recipe_id("MINECRAFT:oak_planks"));
        assert!(!is_valid_recipe_id("minecraft:oak planks"));
    }

    #[test]
    fn target_terminal_menu_matching() {
        assert!(is_target_terminal_menu(Some("ars_nouveau:crafting_terminal")));
        assert!(is_target_terminal_menu(Some("ars_nouveau:storage_lectern")));
        assert!(is_target_terminal_menu(Some("ars_nouveau:crafting_lectern")));
        assert!(is_target_terminal_menu(Some("ars_nouveau:storage_terminal")));
        assert!(is_target_terminal_menu(Some("other:custom_crafting_terminal")));
        assert!(!is_target_terminal_menu(Some("minecraft:chest")));
        assert!(!is_target_terminal_menu(Some("minecraft:furnace")));
        assert!(!is_target_terminal_menu(Some("minecraft:crafting")));
        assert!(!is_target_terminal_menu(None));
    }

    #[test]
    fn conflict_key_is_order_independent_and_deduplicated() {
        let a = vec!["b:two".to_owned(), "a:one".to_owned(), "b:two".to_owned()];
        let b = vec!["a:one".to_owned(), "b:two".to_owned()];
        assert_eq!(conflict_key(&a), "a:one|b:two");
        assert_eq!(conflict_key(&a), conflict_key(&b));
    }

    #[test]
    fn player_data_precedence_per_conflict_then_global_then_zero() {
        let mut data = PlayerRecipeData::default();
        let p = pair();
        // Default is vanilla index 0.
        assert_eq!(data.observe_and_choose(&p), 0);
        // Select second recipe.
        assert_eq!(data.select_recipe("ars_nouveau:archwood_planks", false), Ok(Some(1)));
        assert_eq!(data.resolve_choice(&p), 1);

        // Switching order of matching recipes still picks archwood_planks.
        let reversed = vec![p[1].clone(), p[0].clone()];
        assert_eq!(data.observe_and_choose(&reversed), 0);

        // Rejects unknown recipe when conflict is active and allow_global is false.
        assert_eq!(
            data.select_recipe("minecraft:stick", false),
            Err(SelectError::NotInActiveMatches)
        );
        // Allows invalid check rejection even when allow_global is true.
        assert_eq!(data.select_recipe("BadId", true), Err(SelectError::InvalidId));

        // Another conflict falls back to 0 when neither recipe matches global selection.
        let other = vec!["minecraft:stick".to_owned(), "mod:stick".to_owned()];
        assert_eq!(data.observe_and_choose(&other), 0);
        assert_eq!(data.select_recipe("mod:stick", false), Ok(Some(1)));
        // Returning to original conflict still remembers per-conflict choice!
        assert_eq!(data.observe_and_choose(&p), 1);
    }

    #[test]
    fn player_data_cycle_and_clear_and_reapply() {
        let mut data = PlayerRecipeData::default();
        assert_eq!(data.cycle(), None);

        let three = vec!["a:1".to_owned(), "b:2".to_owned(), "c:3".to_owned()];
        assert_eq!(data.observe_and_choose(&three), 0);
        assert_eq!(data.cycle(), Some((1, "b:2".to_owned())));
        assert_eq!(data.cycle(), Some((2, "c:3".to_owned())));
        assert_eq!(data.cycle(), Some((0, "a:1".to_owned())));

        let sync = data.reapply_for_sync();
        assert_eq!(sync.selected.as_deref(), Some("a:1"));
        assert_eq!(sync.recipes, three);
        assert_eq!(data.reset_count, 1);

        data.clear_selection();
        assert_eq!(data.selected_recipe, None);
        assert!(data.per_conflict.is_empty());
        assert_eq!(data.reset_count, 2);

        // Single-recipe grid clears active conflict list.
        assert_eq!(data.observe_and_choose(&["a:1".to_owned()]), 0);
        assert!(data.active_recipes.is_empty());
    }

    #[test]
    fn registry_isolates_players_and_tracks_metrics() {
        let mut reg = PolymorphRegistry::new();
        let p = pair();
        assert_eq!(reg.resolve_choice(None, None, &p), 0);
        assert_eq!(reg.total_choices_resolved(), 0);

        assert_eq!(reg.resolve_choice(Some(1), None, &p), 0);
        assert_eq!(reg.resolve_choice(Some(2), None, &p), 0);
        reg.select_for(1, "ars_nouveau:archwood_planks", false).unwrap();
        assert_eq!(reg.resolve_choice(Some(1), None, &p), 1);
        assert_eq!(reg.resolve_choice(Some(2), None, &p), 0);
        assert_eq!(reg.total_choices_resolved(), 4);
        assert_eq!(reg.total_overrides_applied(), 1);

        assert!(reg.on_menu_open(1, "ars_nouveau:storage_lectern", Some([1, 2, 3])));
        assert!(!reg.on_menu_open(2, "minecraft:chest", Some([4, 5, 6])));
        assert_eq!(reg.status_for(1).open_pos, Some([1, 2, 3]));
        assert_eq!(reg.status_for(2).open_menu, None);

        assert_eq!(reg.cycle_for(1), Some((0, "minecraft:oak_planks".to_owned(), SyncPayload {
            selected: Some("minecraft:oak_planks".to_owned()),
            recipes: p.clone(),
        })));
        let sync = reg.reapply_for(1);
        assert_eq!(sync.selected.as_deref(), Some("minecraft:oak_planks"));
        let cleared = reg.clear_for(1);
        assert_eq!(cleared.selected, None);

        reg.on_menu_close(1);
        assert_eq!(reg.status_for(1).open_menu, None);
        reg.on_player_logout(1);
        assert_eq!(reg.player_count(), 1);
    }

    #[test]
    fn constants_match_upstream_sprites_and_protocol() {
        assert_eq!(PAYLOAD_VERSION, "1");
        assert!(MAX_CLIENT_RESULT_CACHE >= MAX_SYNC_RECIPES);
        for sprite in [
            SPRITE_SELECTOR,
            SPRITE_SELECTOR_HOVER,
            SPRITE_OUTPUT,
            SPRITE_OUTPUT_HOVER,
            SPRITE_CURRENT_OUTPUT,
            SPRITE_CURRENT_OUTPUT_HOVER,
        ] {
            assert!(sprite.starts_with("ars_polymorphia:"));
            assert!(is_valid_recipe_id(sprite));
        }
    }

    #[test]
    fn wire_codec_round_trip_and_rejection() {
        // Reset unit packet
        assert!(encode_reset_payload().is_empty());
        assert_eq!(decode_reset_payload(&[]), Ok(()));
        assert_eq!(decode_reset_payload(&[1]), Err(WireError::TrailingBytes));

        // Sync payload with selection
        let sync = SyncPayload {
            selected: Some("ars_nouveau:archwood_planks".to_owned()),
            recipes: pair(),
        };
        let bytes = sync.encode().unwrap();
        assert_eq!(SyncPayload::decode(&bytes), Ok(sync));

        // Sync payload empty
        let empty = SyncPayload::default();
        let bytes = empty.encode().unwrap();
        assert_eq!(SyncPayload::decode(&bytes), Ok(empty));

        // Bad flag, truncation, trailing bytes
        assert_eq!(SyncPayload::decode(&[2, 0, 0]), Err(WireError::InvalidFlag));
        assert_eq!(SyncPayload::decode(&[0, 0]), Err(WireError::Truncated));
        let mut trailing = SyncPayload::default().encode().unwrap();
        trailing.push(0xFF);
        assert_eq!(SyncPayload::decode(&trailing), Err(WireError::TrailingBytes));

        // Too many recipes
        let huge = SyncPayload {
            selected: None,
            recipes: (0..=MAX_SYNC_RECIPES).map(|i| format!("m:r{i}")).collect(),
        };
        assert_eq!(huge.encode(), Err(WireError::TooManyRecipes));

        // Select payload
        let sel = SelectPayload {
            recipe_id: "minecraft:oak_planks".to_owned(),
        };
        let sb = sel.encode().unwrap();
        assert_eq!(SelectPayload::decode(&sb), Ok(sel));
        assert_eq!(
            (SelectPayload { recipe_id: "bad".to_owned() }).encode(),
            Err(WireError::InvalidRecipeId)
        );
    }

    #[test]
    fn widget_layout_matches_upstream_dimensions_and_y_offset() {
        assert_eq!(SELECTOR_SIZE, [16.0, 16.0]);
        assert_eq!(OUTPUT_SIZE, [25.0, 25.0]);
        assert_eq!(TERMINAL_Y_OFFSET, -2.0);

        let panel = [100.0, 50.0, 200.0, 180.0];
        let layout = WidgetLayout::compute(panel, 3, Some([480.0, 270.0]));
        assert_eq!(layout.selector[2], 16.0);
        assert_eq!(layout.selector[3], 16.0);
        // py (50) + 12 + TERMINAL_Y_OFFSET (-2) = 60
        assert_eq!(layout.selector[1], 60.0);
        assert_eq!(layout.outputs.len(), 3);
        for rect in &layout.outputs {
            assert_eq!(rect[2], 25.0);
            assert_eq!(rect[3], 25.0);
        }

        // Hit testing respects popup_open flag.
        let sel_center = [layout.selector[0] + 8.0, layout.selector[1] + 8.0];
        assert_eq!(layout.hit_test(sel_center, false), WidgetHit::Selector);
        let out_center = [layout.outputs[1][0] + 12.0, layout.outputs[1][1] + 12.0];
        assert_eq!(layout.hit_test(out_center, false), WidgetHit::None);
        assert_eq!(layout.hit_test(out_center, true), WidgetHit::Output(1));

        // Clamps within tiny screen bounds.
        let clamped = WidgetLayout::compute([10.0, 0.0, 176.0, 166.0], 5, Some([120.0, 80.0]));
        assert!(clamped.selector[0] >= 2.0 && clamped.selector[0] + 16.0 <= 118.0);
        assert!(clamped.selector[1] >= 2.0 && clamped.selector[1] + 16.0 <= 78.0);
        for rect in &clamped.outputs {
            assert!(rect[0] >= 2.0 && rect[0] + 25.0 <= 118.0);
            assert!(rect[1] >= 2.0 && rect[1] + 25.0 <= 78.0);
        }
    }

    #[test]
    fn client_ui_state_transitions() {
        let mut ui = ClientUiState::default();
        assert!(!ui.on_screen_init(Some("minecraft:chest")));
        assert!(!ui.has_conflict());

        assert!(ui.on_screen_init(Some("ars_nouveau:crafting_terminal")));
        let p = pair();
        ui.apply_sync(SyncPayload {
            selected: Some(p[1].clone()),
            recipes: p.clone(),
        });
        assert!(ui.has_conflict());
        assert_eq!(ui.selected_index(), 1);
        ui.popup_open = true;
        assert_eq!(ui.select_index(0), Some(p[0].clone()));
        assert!(!ui.popup_open);
        assert_eq!(ui.selected_index(), 0);
        // Dropping to a single recipe closes popup and clears conflict.
        assert_eq!(ui.observe_and_choose(&[p[0].clone()]), 0);
        assert!(!ui.has_conflict());
    }

    #[test]
    fn sprite_atlas_key_normalizes_gui_sprites_path() {
        assert_eq!(
            sprite_atlas_key(SPRITE_SELECTOR),
            "ars_polymorphia:gui/sprites/selector_button"
        );
        assert_eq!(
            sprite_atlas_key("ars_polymorphia:gui/sprites/output_button"),
            "ars_polymorphia:gui/sprites/output_button"
        );
        assert_eq!(
            sprite_atlas_key("output_button"),
            "gui/sprites/output_button"
        );
        assert_eq!(
            sprite_atlas_key("gui/sprites/output_button"),
            "gui/sprites/output_button"
        );
    }

    #[test]
    fn select_tab_completions_filters_active_recipes() {
        let recipes = vec![
            "minecraft:oak_planks".to_owned(),
            "ars_nouveau:archwood_planks".to_owned(),
            "minecraft:oak_slab".to_owned(),
        ];
        assert_eq!(
            select_tab_completions("ars_polymorphia select ", &recipes),
            vec![
                "ars_nouveau:archwood_planks".to_owned(),
                "minecraft:oak_planks".to_owned(),
                "minecraft:oak_slab".to_owned(),
            ]
        );
        assert_eq!(
            select_tab_completions("/ars_polymorphia select ars_", &recipes),
            vec!["ars_nouveau:archwood_planks".to_owned()]
        );
        assert_eq!(
            select_tab_completions("ars_polymorphia select minecraft:oak_planks extra", &recipes),
            Vec::<String>::new()
        );
        assert_eq!(
            select_tab_completions("ars_polymorphia status", &recipes),
            Vec::<String>::new()
        );
        assert_eq!(
            select_tab_completions("  /ars_polymorphia select ars_", &recipes),
            vec!["ars_nouveau:archwood_planks".to_owned()]
        );
    }

    #[test]
    fn multi_row_popup_centering_and_icon_rect() {
        let panel = [100.0, 80.0, 176.0, 166.0];
        let layout = WidgetLayout::compute(panel, 5, Some([480.0, 270.0]));
        assert_eq!(layout.outputs.len(), 5);
        // Row 0 has 4 items, row 1 has 1 item centered over the selector button.
        let sel_center_x = layout.selector[0] + SELECTOR_SIZE[0] * 0.5;
        let row1_center_x = layout.outputs[4][0] + OUTPUT_SIZE[0] * 0.5;
        assert!((row1_center_x - sel_center_x).abs() < 0.01);
        assert!(layout.outputs[4][1] < layout.outputs[0][1]);

        let icon = item_icon_rect(layout.outputs[0]);
        assert_eq!(icon[2], 16.0);
        assert_eq!(icon[3], 16.0);
        assert!((icon[0] - (layout.outputs[0][0] + 4.5)).abs() < 0.01);
        assert!((icon[1] - (layout.outputs[0][1] + 4.5)).abs() < 0.01);
    }

    #[test]
    fn has_open_target_menu_and_ui_helpers() {
        let mut reg = PolymorphRegistry::new();
        let p = 99u128;
        assert!(!reg.has_open_target_menu(p));
        assert!(!reg.on_menu_open(p, "minecraft:chest", Some([0, 64, 0])));
        assert!(!reg.has_open_target_menu(p));
        assert!(reg.on_menu_open(p, "ars_nouveau:crafting_terminal", Some([1, 64, 1])));
        assert!(reg.has_open_target_menu(p));
        reg.on_menu_close(p);
        assert!(!reg.has_open_target_menu(p));
        assert!(reg.on_menu_open(p, "ars_nouveau:storage_lectern", Some([1, 64, 1])));
        reg.on_player_logout(p);
        assert!(!reg.has_open_target_menu(p));

        assert_eq!(format_selector_tooltip(1), "1 matching recipe");
        assert_eq!(format_selector_tooltip(3), "3 matching recipes");
        let mut ui = ClientUiState::default();
        ui.apply_sync(SyncPayload {
            selected: None,
            recipes: pair(),
        });
        assert_eq!(ui.recipe_at(0), Some("minecraft:oak_planks"));
        assert_eq!(ui.recipe_at(1), Some("ars_nouveau:archwood_planks"));
        assert_eq!(ui.recipe_at(2), None);
    }

    #[test]
    fn wire_codec_edge_case_rejections() {
        // SelectPayload truncation, trailing bytes, invalid UTF-8, oversized length.
        assert_eq!(SelectPayload::decode(&[]), Err(WireError::Truncated));
        assert_eq!(SelectPayload::decode(&[3, 0, b'a', b':']), Err(WireError::Truncated));
        assert_eq!(
            SelectPayload::decode(&[4, 0, 0xFF, 0xFE, b'a', b'b']),
            Err(WireError::InvalidUtf8)
        );
        let mut sel_trail = (SelectPayload {
            recipe_id: "minecraft:stick".to_owned(),
        })
        .encode()
        .unwrap();
        sel_trail.push(0);
        assert_eq!(SelectPayload::decode(&sel_trail), Err(WireError::TrailingBytes));
        let too_long_len = ((MAX_RECIPE_ID_BYTES + 1) as u16).to_le_bytes();
        assert_eq!(SelectPayload::decode(&too_long_len), Err(WireError::StringTooLong));

        // SyncPayload invalid recipe id inside selected and recipes list.
        let mut bad_sel = vec![1u8];
        bad_sel.extend_from_slice(&3u16.to_le_bytes());
        bad_sel.extend_from_slice(b"bad");
        bad_sel.extend_from_slice(&0u16.to_le_bytes());
        assert_eq!(SyncPayload::decode(&bad_sel), Err(WireError::InvalidRecipeId));

        let mut bad_entry = vec![0u8];
        bad_entry.extend_from_slice(&1u16.to_le_bytes());
        bad_entry.extend_from_slice(&3u16.to_le_bytes());
        bad_entry.extend_from_slice(b"bad");
        assert_eq!(SyncPayload::decode(&bad_entry), Err(WireError::InvalidRecipeId));

        // SyncPayload count exceeding MAX_SYNC_RECIPES.
        let mut bad_count = vec![0u8];
        bad_count.extend_from_slice(&((MAX_SYNC_RECIPES + 1) as u16).to_le_bytes());
        assert_eq!(SyncPayload::decode(&bad_count), Err(WireError::TooManyRecipes));
    }

    #[test]
    fn select_recipe_trimming_and_allow_global_and_reapply_fallback() {
        let mut data = PlayerRecipeData::default();
        let p = pair();
        assert_eq!(data.observe_and_choose(&p), 0);
        // Trimming whitespace works.
        assert_eq!(
            data.select_recipe("  ars_nouveau:archwood_planks  ", false),
            Ok(Some(1))
        );
        // allow_global = true accepts valid non-matching id and stores as global preference.
        assert_eq!(data.select_recipe("minecraft:stick", true), Ok(None));
        assert_eq!(data.selected_recipe.as_deref(), Some("minecraft:stick"));
        // Per-conflict choice for `p` still wins over global `minecraft:stick`.
        assert_eq!(data.reapply_for_sync().selected.as_deref(), Some("ars_nouveau:archwood_planks"));

        // Fresh conflict with unmatched global selection resolves to index 0.
        let mut data2 = PlayerRecipeData::default();
        data2.selected_recipe = Some("minecraft:stick".to_owned());
        data2.observe_and_choose(&p);
        assert_eq!(data2.reapply_for_sync().selected.as_deref(), Some("minecraft:oak_planks"));
    }
}
