#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn validates_ids_and_splits_namespaces() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id("minecraft:oak_planks"));
        assert!(is_valid_id("mod_a:crafting/iron_ingot"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad:Caps"));
        assert!(!is_valid_id("has space"));
        assert_eq!(split_id("minecraft:stone"), ("minecraft", "stone"));
        assert_eq!(split_id("stone"), ("minecraft", "stone"));
        assert_eq!(split_id("polymorph:test"), ("polymorph", "test"));
    }

    #[test]
    fn recipe_pair_sorting_puts_modded_before_minecraft_and_dedups() {
        let pairs = vec![
            RecipePair::new("minecraft:oak_planks", StackKey::simple("minecraft:oak_planks", 4)),
            RecipePair::new("mod_b:planks", StackKey::simple("mod_b:oak_planks", 4)),
            RecipePair::new("mod_a:planks", StackKey::simple("mod_a:oak_planks", 4)),
            RecipePair::new("mod_z:planks_dup", StackKey::simple("minecraft:oak_planks", 4)),
            RecipePair::new("minecraft:oak_planks_2", StackKey::simple("minecraft:oak_planks", 2)),
        ];
        let sorted = sort_and_dedup_pairs(pairs);
        assert_eq!(sorted.len(), 4);
        // Non-minecraft namespaces come before minecraft
        assert_eq!(sorted[0].output.item, "mod_a:oak_planks");
        assert_eq!(sorted[1].output.item, "mod_b:oak_planks");
        // Same item sorted by count ascending, duplicate minecraft:oak_planks x4 deduped
        assert_eq!(sorted[2].output.item, "minecraft:oak_planks");
        assert_eq!(sorted[2].output.count, 2);
        assert_eq!(sorted[3].output.item, "minecraft:oak_planks");
        assert_eq!(sorted[3].output.count, 4);
    }

    #[test]
    fn recipe_pair_sorting_distinguishes_components() {
        let a = RecipePair::new("a:r", StackKey::new("minecraft:iron_sword", 1, "dmg=10"));
        let b = RecipePair::new("b:r", StackKey::new("minecraft:iron_sword", 1, "dmg=20"));
        let sorted = sort_and_dedup_pairs(vec![b, a]);
        assert_eq!(sorted.len(), 2);
        assert_eq!(sorted[0].output.components, "dmg=10");
        assert_eq!(sorted[1].output.components, "dmg=20");
    }

    #[test]
    fn grid_signature_ignores_stack_counts_for_sticky_selection() {
        let g1 = vec![
            Some(StackKey::simple("minecraft:oak_log", 64)),
            None,
            None,
            None,
        ];
        let g2 = vec![
            Some(StackKey::simple("minecraft:oak_log", 1)),
            None,
            None,
            None,
        ];
        let g3 = vec![
            None,
            Some(StackKey::simple("minecraft:oak_log", 1)),
            None,
            None,
        ];
        assert_eq!(grid_signature(2, &g1), grid_signature(2, &g2));
        assert_ne!(grid_signature(2, &g1), grid_signature(2, &g3));
    }

    #[test]
    fn recipe_cache_lru_move_to_front_eviction_and_generation_reset() {
        let mut cache = RecipeCache::new(3, 1);
        assert_eq!(cache.capacity(), 3);
        assert!(cache.is_empty());

        cache.insert("k1", 1);
        cache.insert("k2", 2);
        cache.insert("k3", 3);
        // Touch k1 so it moves to the front; k2 becomes the tail.
        assert_eq!(cache.get(&"k1"), Some(1));
        cache.insert("k4", 4);
        assert_eq!(cache.len(), 3);
        assert_eq!(cache.get(&"k2"), None);
        assert_eq!(cache.get(&"k1"), Some(1));
        assert_eq!(cache.get(&"k3"), Some(3));
        assert_eq!(cache.get(&"k4"), Some(4));

        // Same generation keeps entries; new generation clears them.
        assert!(!cache.validate_generation(1));
        assert_eq!(cache.len(), 3);
        assert!(cache.validate_generation(2));
        assert!(cache.is_empty());
        assert_eq!(cache.generation(), 2);
    }

    #[test]
    fn selection_store_priority_and_block_persistence_roundtrip() {
        let mut store = SelectionStore::new();
        let recipes = vec![
            "mod_a:gear".to_string(),
            "mod_b:gear".to_string(),
            "mod_c:gear".to_string(),
        ];
        let crafter = BlockKey::new("minecraft:overworld", [12, 64, -8]);

        // Default is 0
        assert_eq!(store.resolve_crafting_choice(Some(7), Some(&crafter), "G2;x", &recipes), 0);

        // Player grid choice applies when no crafter overrides it
        store.set_player_choice(7, "G2;x", "mod_b:gear");
        assert_eq!(store.resolve_crafting_choice(Some(7), None, "G2;x", &recipes), 1);

        // Crafter persistent choice overrides player's personal crafting-table choice
        store.set_block_choice(crafter.clone(), "mod_c:gear");
        assert!(store.block_choices_dirty);
        assert_eq!(store.resolve_crafting_choice(None, Some(&crafter), "G2;x", &recipes), 2);
        assert_eq!(store.resolve_crafting_choice(Some(7), Some(&crafter), "G2;x", &recipes), 2);

        // Unknown recipe falls back cleanly
        assert_eq!(
            store.resolve_crafting_choice(Some(7), Some(&crafter), "G2;y", &["x:a".into(), "x:b".into()]),
            0
        );

        // Persistence roundtrip skips malformed lines
        store.set_block_choice(BlockKey::new("minecraft:the_nether", [0, 70, 0]), "minecraft:quartz");
        let mut encoded = store.encode_block_choices();
        encoded.extend_from_slice(b"corrupted line\n");
        let mut reloaded = SelectionStore::new();
        let loaded = reloaded.decode_block_choices(&encoded);
        assert_eq!(loaded, 2);
        assert!(!reloaded.block_choices_dirty);
        assert_eq!(reloaded.get_block_choice(&crafter), Some("mod_c:gear"));
        assert_eq!(
            reloaded.get_block_choice(&BlockKey::new("minecraft:the_nether", [0, 70, 0])),
            Some("minecraft:quartz")
        );
        assert!(reloaded.clear_block_choice(&crafter));
        assert!(reloaded.block_choices_dirty);
        assert!(!reloaded.clear_block_choice(&crafter));
    }

    #[test]
    fn conflict_scanner_detects_crafting_smelting_smithing_and_skips_special() {
        let log = IngredientSpec::of(["minecraft:oak_log", "minecraft:spruce_log"]);
        let oak_only = IngredientSpec::of(["minecraft:oak_log"]);
        let plank = IngredientSpec::of(["minecraft:oak_planks"]);
        let iron_ore = IngredientSpec::of(["minecraft:iron_ore"]);
        let template = IngredientSpec::of(["minecraft:netherite_upgrade_smithing_template"]);
        let sword = IngredientSpec::of(["minecraft:diamond_sword"]);
        let ingot = IngredientSpec::of(["minecraft:netherite_ingot"]);

        let recipes = vec![
            RecipeSpec::shaped("a:box", 2, 2, vec![log.clone(), log.clone(), log.clone(), log.clone()]),
            RecipeSpec::shaped("b:box", 2, 2, vec![oak_only.clone(), oak_only.clone(), oak_only.clone(), oak_only.clone()]),
            // Different shape should NOT conflict
            RecipeSpec::shaped("c:bar", 1, 4, vec![oak_only.clone(), oak_only.clone(), oak_only.clone(), oak_only.clone()]),
            // Non-overlapping ingredient should NOT conflict
            RecipeSpec::shaped("d:plank_box", 2, 2, vec![plank.clone(), plank.clone(), plank.clone(), plank.clone()]),
            // Special recipe skipped
            RecipeSpec::special("minecraft:crafting_special_armordye", RecipeCategory::Crafting),
            // Smelting conflict
            RecipeSpec::shapeless("a:smelt_iron", RecipeCategory::Smelting, vec![iron_ore.clone()]),
            RecipeSpec::shapeless("b:smelt_iron", RecipeCategory::Smelting, vec![iron_ore.clone()]),
            // Smithing conflict
            RecipeSpec::smithing("a:smith", template.clone(), sword.clone(), ingot.clone()),
            RecipeSpec::smithing("b:smith", template.clone(), sword.clone(), ingot.clone()),
        ];

        let report = scan_all_conflicts(&recipes);
        assert_eq!(report.total_conflicts(), 3);
        let crafting = report.categories.iter().find(|c| c.category == RecipeCategory::Crafting).unwrap();
        assert_eq!(crafting.groups.len(), 1);
        assert!(crafting.groups[0].contains("a:box"));
        assert!(crafting.groups[0].contains("b:box"));
        assert!(crafting.skipped_special.contains("minecraft:crafting_special_armordye"));

        let text = format_conflict_report(&report);
        assert!(text.contains("minecraft:crafting conflicts: 1"));
        assert!(text.contains("minecraft:smelting conflicts: 1"));
        assert!(text.contains("minecraft:smithing conflicts: 1"));
        assert!(text.contains("Skipped special recipes:"));
    }

    #[test]
    fn widget_layout_matches_upstream_offsets_and_clamps_to_screen() {
        let layout = WidgetLayout::compute(124.0, 35.0, 3, 427.0);
        assert_eq!(layout.selector_rect, [124.0, 13.0, 16.0, 16.0]);
        assert_eq!(layout.output_rects.len(), 3);
        assert!(layout.hit_selector(130.0, 20.0));
        assert!(!layout.hit_selector(123.0, 20.0));
        let mid = layout.output_rects[1];
        assert_eq!(layout.hit_output(mid[0] + 10.0, mid[1] + 10.0), Some(1));

        // Clamp near left edge
        let clamped = WidgetLayout::compute(0.0, 20.0, 4, 200.0);
        assert!(clamped.output_rects[0][0] >= 2.0);
        assert!(clamped.output_rects[0][1] >= 2.0);
    }

    #[test]
    fn menu_kind_classification() {
        assert_eq!(MenuKind::from_screen("inventory", None), Some(MenuKind::Inventory));
        assert_eq!(
            MenuKind::from_screen("inventory", Some("minecraft:crafting")),
            Some(MenuKind::CraftingTable)
        );
        assert_eq!(
            MenuKind::from_screen("inventory", Some("minecraft:furnace")),
            Some(MenuKind::Furnace)
        );
        assert!(MenuKind::Furnace.is_persistent());
        assert!(!MenuKind::CraftingTable.is_persistent());
        assert_eq!(MenuKind::from_screen("title", None), None);
    }

    #[test]
    fn payload_codecs_roundtrip_and_reject_malformed() {
        let sp = SelectPlayerPayload {
            recipe_id: "mod_a:oak_planks".into(),
            signature: "G2;minecraft:oak_log|_".into(),
        };
        let bytes = sp.encode().unwrap();
        assert_eq!(SelectPlayerPayload::decode(&bytes).unwrap(), sp);
        assert!(SelectPlayerPayload::decode(&bytes[..bytes.len() - 1]).is_err());

        let sb = SelectBlockPayload {
            dimension: "minecraft:overworld".into(),
            pos: [-12, 64, 99],
            recipe_id: "mod_b:iron_ingot".into(),
        };
        let bytes = sb.encode().unwrap();
        assert_eq!(SelectBlockPayload::decode(&bytes).unwrap(), sb);

        let sync = SyncRecipesPayload {
            recipes: vec![
                RecipePair::new("mod_a:x", StackKey::simple("mod_a:x", 2)),
                RecipePair::new("minecraft:x", StackKey::new("minecraft:x", 1, "dmg=5")),
            ],
            selected: Some("mod_a:x".into()),
            signature: "G2;a".into(),
        };
        let bytes = sync.encode().unwrap();
        assert_eq!(SyncRecipesPayload::decode(&bytes).unwrap(), sync);

        let hl = HighlightPayload {
            recipe_id: "mod_a:x".into(),
        };
        let bytes = hl.encode().unwrap();
        assert_eq!(HighlightPayload::decode(&bytes).unwrap(), hl);
        assert!(HighlightPayload::decode(&[0, 0]).is_err());

        // Reject empty signature in SelectPlayerPayload
        let bad_sp = SelectPlayerPayload {
            recipe_id: "mod_a:oak_planks".into(),
            signature: "".into(),
        };
        assert!(SelectPlayerPayload::decode(&bad_sp.encode().unwrap()).is_err());

        // Reject invalid recipe id / trailing bytes in SelectBlockPayload
        let bad_sb = SelectBlockPayload {
            dimension: "minecraft:overworld".into(),
            pos: [0, 64, 0],
            recipe_id: "Bad:Id".into(),
        };
        assert!(SelectBlockPayload::decode(&bad_sb.encode().unwrap()).is_err());
        let mut sb_trailing = sb.encode().unwrap();
        sb_trailing.push(0xFF);
        assert!(SelectBlockPayload::decode(&sb_trailing).is_err());
    }

    #[test]
    fn smithing_signature_distinguishes_components_and_empty_slots() {
        let tmpl = StackKey::simple("minecraft:netherite_upgrade_smithing_template", 1);
        let plain_base = StackKey::simple("minecraft:diamond_sword", 1);
        let ench_base = StackKey::new("minecraft:diamond_sword", 1, "dmg=3;cmp={sharpness:5}");
        let add = StackKey::simple("minecraft:netherite_ingot", 1);

        let s1 = smithing_signature(Some(&tmpl), Some(&plain_base), Some(&add));
        let s2 = smithing_signature(Some(&tmpl), Some(&ench_base), Some(&add));
        let s3 = smithing_signature(None, Some(&plain_base), Some(&add));
        assert_eq!(s1, "S;minecraft:netherite_upgrade_smithing_template|minecraft:diamond_sword|minecraft:netherite_ingot");
        assert_ne!(s1, s2);
        assert_ne!(s1, s3);
    }

    #[test]
    fn recipe_set_signature_is_order_independent_and_deduplicated() {
        let a = recipe_set_signature(&["mod_b:x".into(), "mod_a:x".into(), "mod_b:x".into()]);
        let b = recipe_set_signature(&["mod_a:x".into(), "mod_b:x".into()]);
        assert_eq!(a, b);
        assert_eq!(a, "R;mod_a:x,mod_b:x");
    }

    #[test]
    fn conflict_scanner_covers_blasting_smoking_shapeless_vs_shaped_and_empty() {
        let raw_gold = IngredientSpec::of(["minecraft:raw_gold"]);
        let beef = IngredientSpec::of(["minecraft:beef"]);
        let plank = IngredientSpec::of(["minecraft:oak_planks"]);
        let empty = IngredientSpec::empty();

        let recipes = vec![
            RecipeSpec::shapeless("a:blast", RecipeCategory::Blasting, vec![raw_gold.clone()]),
            RecipeSpec::shapeless("b:blast", RecipeCategory::Blasting, vec![raw_gold]),
            RecipeSpec::shapeless("a:smoke", RecipeCategory::Smoking, vec![beef.clone()]),
            RecipeSpec::shapeless("b:smoke", RecipeCategory::Smoking, vec![beef]),
            // Shaped + shapeless with same ingredient count and overlapping items conflict upstream
            RecipeSpec::shaped("a:shaped_plank", 1, 2, vec![plank.clone(), plank.clone()]),
            RecipeSpec::shapeless("b:shapeless_plank", RecipeCategory::Crafting, vec![plank, empty.clone()]),
            // Empty matches empty only
            RecipeSpec::shapeless("c:empty_a", RecipeCategory::Crafting, vec![empty.clone()]),
            RecipeSpec::shapeless("c:empty_b", RecipeCategory::Crafting, vec![empty]),
        ];
        let report = scan_all_conflicts(&recipes);
        assert_eq!(report.total_conflicts(), 3);
        let blasting = report.categories.iter().find(|c| c.category == RecipeCategory::Blasting).unwrap();
        assert_eq!(blasting.groups.len(), 1);
        let smoking = report.categories.iter().find(|c| c.category == RecipeCategory::Smoking).unwrap();
        assert_eq!(smoking.groups.len(), 1);
        let crafting = report.categories.iter().find(|c| c.category == RecipeCategory::Crafting).unwrap();
        assert_eq!(crafting.groups.len(), 1);
    }

    #[test]
    fn block_choices_tsv_handles_comments_blanks_and_negative_coords() {
        let input = b"# comment\n\nminecraft:the_end\t-100\t0\t250\tmod_x:alloy/ingot\nbad\tline\nBAD:ID\t0\t0\t0\tmod:a\n";
        let mut store = SelectionStore::new();
        let loaded = store.decode_block_choices(input);
        assert_eq!(loaded, 1);
        assert_eq!(
            store.get_block_choice(&BlockKey::new("minecraft:the_end", [-100, 0, 250])),
            Some("mod_x:alloy/ingot")
        );
    }

    #[test]
    fn menu_kind_covers_all_supported_menus_and_recipe_types() {
        let cases = [
            ("inventory", None, Some(MenuKind::Inventory), false, "minecraft:crafting"),
            ("inventory", Some("minecraft:crafting"), Some(MenuKind::CraftingTable), false, "minecraft:crafting"),
            ("inventory", Some("minecraft:crafter_3x3"), Some(MenuKind::Crafter), true, "minecraft:crafting"),
            ("inventory", Some("minecraft:furnace"), Some(MenuKind::Furnace), true, "minecraft:smelting"),
            ("inventory", Some("minecraft:blast_furnace"), Some(MenuKind::BlastFurnace), true, "minecraft:blasting"),
            ("inventory", Some("minecraft:smoker"), Some(MenuKind::Smoker), true, "minecraft:smoking"),
            ("inventory", Some("minecraft:smithing"), Some(MenuKind::Smithing), false, "minecraft:smithing"),
        ];
        for (screen, menu, expected, persistent, rtype) in cases {
            let k = MenuKind::from_screen(screen, menu);
            assert_eq!(k, expected);
            let k = k.unwrap();
            assert_eq!(k.is_persistent(), persistent);
            assert_eq!(k.recipe_type(), rtype);
        }
        assert_eq!(MenuKind::from_screen("inventory", Some("minecraft:anvil")), None);
        assert_eq!(MenuKind::Crafter.block_id(), Some("minecraft:crafter"));
        assert_eq!(MenuKind::Smithing.block_id(), None);
    }

    #[test]
    fn widget_layout_right_edge_clamping_and_sync_bounds() {
        let layout = WidgetLayout::compute(390.0, 40.0, 5, 427.0);
        let last = layout.output_rects.last().unwrap();
        assert!(last[0] + last[2] <= 427.0 - 2.0 + 0.01);
        assert_eq!(layout.hit_output(-10.0, -10.0), None);

        // Invalid selected flag rejected
        let mut bad_flag = vec![0u8, 0u8, 2u8, 0u8, 0u8];
        assert!(SyncRecipesPayload::decode(&bad_flag).is_err());
        bad_flag[2] = 0;
        bad_flag.push(0x99);
        assert!(SyncRecipesPayload::decode(&bad_flag).is_err());
    }
}
