#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn validates_resource_ids_and_normalizes() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id("minecraft:acacia_planks"));
        assert!(is_valid_id("chipped:basket_woven_acacia_planks"));
        assert!(is_valid_id("rechiseled_chipped:mud_bricks"));
        assert!(is_valid_id("stone"));

        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BadCase:stone"));
        assert!(!is_valid_id(":stone"));
        assert!(!is_valid_id("minecraft:"));
        assert!(!is_valid_id("a:b:c"));
        assert!(!is_valid_id("minecraft:../bad"));
        assert!(!is_valid_id("minecraft:/leading"));
        assert!(!is_valid_id("minecraft:trailing/"));
        assert!(!is_valid_id("minecraft:double//slash"));

        assert_eq!(normalize_id("stone").as_deref(), Some("minecraft:stone"));
        assert_eq!(
            normalize_id("chipped:boxed_oak_planks").as_deref(),
            Some("chipped:boxed_oak_planks")
        );
        assert_eq!(id_namespace("chipped:a"), "chipped");
        assert_eq!(id_namespace("stone"), "minecraft");
        assert_eq!(id_path("chipped:boxed_oak_planks"), "boxed_oak_planks");
    }

    #[test]
    fn computes_rechiseled_location_and_jar_recipe_ids() {
        assert_eq!(
            rechiseled_location("minecraft:acacia_planks").as_deref(),
            Some("rechiseled_chipped:acacia_planks")
        );
        assert_eq!(
            rechiseled_location("acacia_planks").as_deref(),
            Some("rechiseled_chipped:acacia_planks")
        );
        assert_eq!(rechiseled_location(""), None);

        assert_eq!(
            parse_jar_recipe_id("data/rechiseled_chipped/chiseling_recipes/acacia_planks.json")
                .as_deref(),
            Some("rechiseled_chipped:acacia_planks")
        );
        assert_eq!(
            parse_jar_recipe_id("data/rechiseled_chipped/chiseling_recipes/redstone_wall_torch.json")
                .as_deref(),
            Some("rechiseled_chipped:redstone_wall_torch")
        );
        assert_eq!(
            parse_jar_recipe_id("data/other/chiseling_recipes/acacia_planks.json"),
            None
        );
        assert_eq!(
            parse_jar_recipe_id("data/rechiseled_chipped/chiseling_recipes/readme.txt"),
            None
        );
    }

    #[test]
    fn chipped_data_registry_deduplicates_and_handles_torch_pair() {
        let mut reg = ChippedDataRegistry::new();
        assert!(reg.add_entry("minecraft:oak_planks"));
        assert!(!reg.add_entry("minecraft:oak_planks"));
        assert_eq!(
            reg.configs.get("minecraft:oak_planks").map(String::as_str),
            Some("rechiseled_chipped:oak_planks")
        );

        let palette = ChippedPalette::new(
            "minecraft:oak_planks",
            vec![
                "chipped:oak_planks_mosaic".into(),
                "chipped:boxed_oak_planks".into(),
            ],
        );
        assert!(reg.add_registry(palette.clone()));
        assert!(!reg.add_registry(palette));

        let standing = ChippedPalette::new(
            "minecraft:torch",
            vec!["chipped:acacia_torch".into(), "chipped:birch_torch".into()],
        );
        let wall = ChippedPalette::wall_variant(
            "minecraft:wall_torch",
            "minecraft:torch",
            vec!["chipped:acacia_torch".into(), "chipped:birch_torch".into()],
        );
        reg.add_torch_pair(standing, wall);

        assert_eq!(reg.configs.len(), 3);
        assert_eq!(reg.registries.len(), 3);
        assert!(reg.configs.contains_key("minecraft:torch"));
        assert!(reg.configs.contains_key("minecraft:wall_torch"));

        let recipes = reg.to_recipes();
        assert_eq!(recipes.len(), 3);
        let wall_rec = recipes
            .iter()
            .find(|r| r.id == "rechiseled_chipped:wall_torch")
            .unwrap();
        assert_eq!(wall_rec.base_item(), Some("minecraft:torch"));
        assert_eq!(wall_rec.entries.len(), 3);

        // Also cover from_chipped_data, group, and clear
        let mut idx = ChiselingIndex::from_chipped_data(&reg);
        assert_eq!(idx.stats().groups, 3);
        assert_eq!(
            idx.group("rechiseled_chipped:oak_planks").map(<[String]>::len),
            Some(3)
        );
        idx.clear();
        assert_eq!(idx.stats().groups, 0);
    }

    #[test]
    fn parses_legacy_item_and_modern_block_recipe_formats() {
        let legacy = r#"{
            "type": "rechiseled:chiseling",
            "entries": [
                { "item": "minecraft:acacia_planks" },
                { "item": "chipped:acacia_planks_mosaic" },
                { "item": "chipped:boxed_acacia_planks" }
            ],
            "overwrite": false
        }"#;
        let parsed = parse_chiseling_recipe_json("rechiseled_chipped:acacia_planks", legacy).unwrap();
        assert_eq!(parsed.id, "rechiseled_chipped:acacia_planks");
        assert!(!parsed.overwrite);
        assert_eq!(parsed.entries.len(), 3);
        assert_eq!(parsed.entries[1].item, "chipped:acacia_planks_mosaic");

        // Round-trip serialization
        let serialized = format_chiseling_recipe_json(&parsed);
        let reparsed =
            parse_chiseling_recipe_json("rechiseled_chipped:acacia_planks", &serialized).unwrap();
        assert_eq!(reparsed, parsed);

        // Modern Rechiseled 1.2.6 format with extra numeric/string fields
        let modern = r#"{
            "type": "rechiseled:chiseling",
            "entries": [
                {
                    "block": "minecraft:acacia_planks",
                    "slab": "minecraft:acacia_slab",
                    "slab_worth": 0.5,
                    "stairs": "minecraft:acacia_stairs"
                },
                {
                    "block": "rechiseled:acacia_planks_beams",
                    "connecting_block": "rechiseled:acacia_planks_beams_connecting",
                    "slab": "rechiseled:acacia_planks_beams_slab",
                    "slab_worth": 0.5,
                    "meta": {"nested": [1, true, null, "ok"]}
                }
            ],
            "overwrite": false
        }"#;
        let pm = parse_chiseling_recipe_json("rechiseled:acacia_planks", modern).unwrap();
        assert_eq!(pm.entries.len(), 2);
        assert_eq!(pm.entries[0].slab.as_deref(), Some("minecraft:acacia_slab"));
        assert_eq!(
            pm.entries[1].connecting_item.as_deref(),
            Some("rechiseled:acacia_planks_beams_connecting")
        );
        assert_eq!(
            pm.entries[1].all_items(),
            vec![
                "rechiseled:acacia_planks_beams",
                "rechiseled:acacia_planks_beams_connecting",
                "rechiseled:acacia_planks_beams_slab",
            ]
        );
        assert_eq!(RECHISELED_NAMESPACE, "rechiseled");
    }

    #[test]
    fn rejects_invalid_recipe_json() {
        assert!(matches!(
            parse_chiseling_recipe_json("x:y", r#"{"type":"minecraft:crafting_shaped","entries":[{"item":"minecraft:stone"}]}"#),
            Err(RecipeError::WrongType(_))
        ));
        assert!(matches!(
            parse_chiseling_recipe_json("x:y", r#"{"type":"rechiseled:chiseling","entries":[]}"#),
            Err(RecipeError::MissingEntries)
        ));
        assert!(matches!(
            parse_chiseling_recipe_json("x:y", r#"{"type":"rechiseled:chiseling"}"#),
            Err(RecipeError::MissingEntries)
        ));
        assert!(matches!(
            parse_chiseling_recipe_json("x:y", r#"{"type":"rechiseled:chiseling","entries":[{}]}"#),
            Err(RecipeError::InvalidEntry(0))
        ));
        assert!(matches!(
            parse_chiseling_recipe_json("x:y", r#"{"type":"rechiseled:chiseling""#),
            Err(RecipeError::InvalidJson(_))
        ));
    }

    #[test]
    fn index_merges_overlapping_groups_and_supports_overwrite() {
        let mut idx = ChiselingIndex::new();
        idx.insert_recipe(
            parse_chiseling_recipe_json(
                "rechiseled:acacia_planks",
                r#"{"type":"rechiseled:chiseling","entries":[{"block":"minecraft:acacia_planks"},{"block":"rechiseled:acacia_planks_beams"}],"overwrite":false}"#,
            )
            .unwrap(),
        );
        idx.insert_recipe(
            parse_chiseling_recipe_json(
                "rechiseled_chipped:acacia_planks",
                r#"{"type":"rechiseled:chiseling","entries":[{"item":"minecraft:acacia_planks"},{"item":"chipped:boxed_acacia_planks"},{"item":"chipped:boxed_acacia_planks"}],"overwrite":false}"#,
            )
            .unwrap(),
        );

        let stats = idx.stats();
        assert_eq!(stats.groups, 2);
        assert_eq!(stats.unique_bases, 1);
        assert_eq!(stats.unique_items, 3);
        assert_eq!(stats.chipped_items, 1);
        assert_eq!(stats.duplicates_merged, 1);

        // Chipped block can chisel directly into Rechiseled block via shared vanilla base group?
        // Only pairs sharing a single group return true for can_chisel, while variants_for of base merges both!
        let base_variants = idx.variants_for("minecraft:acacia_planks", false);
        assert_eq!(base_variants.len(), 2);
        assert!(base_variants.contains(&"rechiseled:acacia_planks_beams".to_owned()));
        assert!(base_variants.contains(&"chipped:boxed_acacia_planks".to_owned()));
        assert!(idx.can_chisel("minecraft:acacia_planks", "chipped:boxed_acacia_planks"));
        assert!(!idx.can_chisel("minecraft:acacia_planks", "minecraft:acacia_planks"));
        assert_eq!(
            idx.convert("minecraft:acacia_planks", 16, "chipped:boxed_acacia_planks"),
            Some(("chipped:boxed_acacia_planks".to_owned(), 16))
        );
        assert_eq!(
            idx.convert("minecraft:acacia_planks", 0, "chipped:boxed_acacia_planks"),
            None
        );

        // Overwrite replaces group entries completely
        idx.insert_recipe(
            parse_chiseling_recipe_json(
                "rechiseled_chipped:acacia_planks",
                r#"{"type":"rechiseled:chiseling","entries":[{"item":"minecraft:acacia_planks"},{"item":"chipped:acacia_planks_shavings"}],"overwrite":true}"#,
            )
            .unwrap(),
        );
        assert!(!idx.can_chisel("minecraft:acacia_planks", "chipped:boxed_acacia_planks"));
        assert!(idx.can_chisel("minecraft:acacia_planks", "chipped:acacia_planks_shavings"));
    }

    #[test]
    fn filter_available_drops_missing_entries_and_singleton_groups() {
        let mut idx = ChiselingIndex::new();
        idx.insert_recipe(
            parse_chiseling_recipe_json(
                "rechiseled_chipped:stone",
                r#"{"type":"rechiseled:chiseling","entries":[{"item":"minecraft:stone"},{"item":"chipped:alpha_stone"},{"item":"chipped:beta_stone"}],"overwrite":false}"#,
            )
            .unwrap(),
        );
        idx.insert_recipe(
            parse_chiseling_recipe_json(
                "rechiseled_chipped:gravel",
                r#"{"type":"rechiseled:chiseling","entries":[{"item":"minecraft:gravel"},{"item":"chipped:missing_gravel"}],"overwrite":false}"#,
            )
            .unwrap(),
        );

        let filtered = idx.filter_available(|id| !id.contains("missing") && !id.contains("beta"));
        assert_eq!(filtered.stats().groups, 1);
        assert_eq!(filtered.group_ids(), vec!["rechiseled_chipped:stone"]);
        assert_eq!(
            filtered.variants_for("minecraft:stone", false),
            vec!["chipped:alpha_stone"]
        );
    }

    #[test]
    fn paginate_groups_is_deterministic() {
        let mut idx = ChiselingIndex::new();
        for name in ["stone", "acacia_planks", "mud", "obsidian", "tuff"] {
            idx.insert_recipe(ChiselingRecipe {
                id: format!("{MOD_ID}:{name}"),
                entries: vec![
                    ChiselingEntry::item(format!("minecraft:{name}")),
                    ChiselingEntry::item(format!("chipped:{name}_var")),
                ],
                overwrite: false,
            });
        }
        assert_eq!(
            idx.paginate_groups(1, 2),
            vec!["rechiseled_chipped:acacia_planks", "rechiseled_chipped:mud"]
        );
        assert_eq!(
            idx.paginate_groups(2, 2),
            vec!["rechiseled_chipped:obsidian", "rechiseled_chipped:stone"]
        );
        assert_eq!(idx.paginate_groups(3, 2), vec!["rechiseled_chipped:tuff"]);
        assert!(idx.paginate_groups(4, 2).is_empty());
        assert!(idx.paginate_groups(0, 2).is_empty());
    }

    #[test]
    fn scroll_state_handles_largest_upstream_mud_palette() {
        // Upstream mud / mud_bricks / packed_mud have 79 entries
        let mut s = ScrollState::new(9, 4, 79);
        assert_eq!(s.total_rows(), 9);
        assert_eq!(s.max_row_offset(), 5);
        assert!(s.needs_scrollbar());
        assert_eq!(s.visible_range(), 0..36);

        s.scroll_by(2);
        assert_eq!(s.row_offset, 2);
        assert_eq!(s.visible_range(), 18..54);

        s.scroll_by(100);
        assert_eq!(s.row_offset, 5);
        assert_eq!(s.visible_range(), 45..79);

        let bottom = s.thumb_metrics(100.0);
        assert!((bottom.top + bottom.height - 100.0).abs() < 0.01);
        assert_eq!(s.row_offset_from_thumb_y(100.0, bottom.top), 5);

        s.scroll_by(-100);
        assert_eq!(s.row_offset, 0);
        let top = s.thumb_metrics(100.0);
        assert!((top.top - 0.0).abs() < 0.01);
        assert_eq!(s.row_offset_from_thumb_y(100.0, 0.0), 0);

        // Shrinking total items re-clamps safely
        s.scroll_by(4);
        s.set_total_items(10);
        assert_eq!(s.row_offset, 0);
        assert!(!s.needs_scrollbar());
        assert_eq!(s.visible_range(), 0..10);
    }

    #[test]
    fn parses_bytes_and_handles_null_optional_fields() {
        let json = br#"{
            "type": "rechiseled:chiseling",
            "entries": [
                {
                    "block": "minecraft:stone",
                    "connecting_block": null,
                    "slab": null,
                    "stairs": null
                },
                {
                    "item": "chipped:mossy_stone",
                    "connecting_item": null
                }
            ],
            "overwrite": false
        }"#;
        let parsed = parse_chiseling_recipe_bytes("rechiseled_chipped:stone", json).unwrap();
        assert_eq!(parsed.entries.len(), 2);
        assert_eq!(parsed.entries[0].connecting_item, None);
        assert_eq!(parsed.entries[0].slab, None);
        assert_eq!(parsed.entries[0].stairs, None);
        assert_eq!(parsed.entries[1].item, "chipped:mossy_stone");

        assert!(matches!(
            parse_chiseling_recipe_bytes("x:y", &[0xff, 0xfe]),
            Err(RecipeError::InvalidJson(_))
        ));
    }

    #[test]
    fn normalizes_bases_and_reports_groups_and_shared_groups() {
        let mut idx = ChiselingIndex::new();
        idx.insert_recipe(ChiselingRecipe {
            id: "rechiseled:stone".into(),
            entries: vec![
                ChiselingEntry::item("stone"),
                ChiselingEntry::item("rechiseled:stone_bricks"),
            ],
            overwrite: false,
        });
        idx.insert_recipe(ChiselingRecipe {
            id: "rechiseled_chipped:stone".into(),
            entries: vec![
                ChiselingEntry::item("minecraft:stone"),
                ChiselingEntry::item("chipped:alpha_stone"),
            ],
            overwrite: false,
        });
        idx.insert_recipe(ChiselingRecipe {
            id: "rechiseled_chipped:torch".into(),
            entries: vec![
                ChiselingEntry::item("minecraft:torch"),
                ChiselingEntry::item("chipped:acacia_torch"),
            ],
            overwrite: false,
        });
        idx.insert_recipe(ChiselingRecipe {
            id: "rechiseled_chipped:wall_torch".into(),
            entries: vec![
                ChiselingEntry::item("minecraft:torch"),
                ChiselingEntry::item("chipped:acacia_torch"),
            ],
            overwrite: false,
        });

        assert_eq!(idx.stats().unique_bases, 2);
        assert_eq!(idx.base_of_group("rechiseled:stone"), Some("minecraft:stone"));
        assert_eq!(
            idx.groups_for("stone"),
            vec!["rechiseled:stone", "rechiseled_chipped:stone"]
        );
        assert_eq!(
            idx.shared_groups("minecraft:torch", "chipped:acacia_torch"),
            vec!["rechiseled_chipped:torch", "rechiseled_chipped:wall_torch"]
        );
        assert!(idx.shared_groups("minecraft:torch", "minecraft:torch").is_empty());
        assert!(idx.shared_groups("minecraft:stone", "minecraft:torch").is_empty());

        // Overwrite cleans up base_of_group and groups_for
        idx.insert_recipe(ChiselingRecipe {
            id: "rechiseled_chipped:wall_torch".into(),
            entries: vec![
                ChiselingEntry::item("minecraft:redstone_torch"),
                ChiselingEntry::item("chipped:blue_redstone_torch"),
            ],
            overwrite: true,
        });
        assert_eq!(
            idx.base_of_group("rechiseled_chipped:wall_torch"),
            Some("minecraft:redstone_torch")
        );
        assert_eq!(
            idx.shared_groups("minecraft:torch", "chipped:acacia_torch"),
            vec!["rechiseled_chipped:torch"]
        );
    }

    #[test]
    fn upstream_constants_match_inspected_jar() {
        assert_eq!(UPSTREAM_RECIPE_COUNT, 275);
        assert_eq!(UPSTREAM_UNIQUE_BASES, 273);
        assert_eq!(UPSTREAM_UNIQUE_CHIPPED_ITEMS, 6865);
        assert_eq!(RECIPE_TYPE, "rechiseled:chiseling");
    }
}
