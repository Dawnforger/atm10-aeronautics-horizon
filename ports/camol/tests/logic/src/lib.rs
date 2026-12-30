#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
#[allow(dead_code)]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{
        self, AIR_BLOCK, CAMO_ITEM, CamoPosition, CamoStore, CamoType, ChunkSyncPayload, GridItem,
        OVERWORLD, SOLID_CAMO_ITEM, UseOnOutcome,
    };

    #[test]
    fn id_validation_and_normalization() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id("camol:camo_item"));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("Camol"));
        assert!(!rules::is_valid_id("bad id"));

        assert_eq!(
            rules::normalize_id("stone"),
            Some("minecraft:stone".to_string())
        );
        assert_eq!(
            rules::normalize_id("  CAMOL:Camo_Item  "),
            Some("camol:camo_item".to_string())
        );
        assert_eq!(rules::normalize_id(""), None);
        assert_eq!(rules::normalize_id("a:b:c"), None);
        assert_eq!(rules::normalize_id(":stone"), None);
        assert_eq!(rules::normalize_id("minecraft:"), None);
        assert_eq!(rules::normalize_id("bad/ns:block"), None);
    }

    #[test]
    fn camo_type_conversions_and_parsing() {
        assert_eq!(CamoType::Normal.as_str(), "normal");
        assert_eq!(CamoType::Solid.as_str(), "solid");
        assert_eq!(CamoType::Normal.item_id(), CAMO_ITEM);
        assert_eq!(CamoType::Solid.item_id(), SOLID_CAMO_ITEM);
        assert_eq!(CamoType::Normal.toggle(), CamoType::Solid);
        assert_eq!(CamoType::Solid.toggle(), CamoType::Normal);

        assert_eq!(CamoType::parse_lenient("solid"), CamoType::Solid);
        assert_eq!(CamoType::parse_lenient("SOLID"), CamoType::Solid);
        assert_eq!(CamoType::parse_lenient("normal"), CamoType::Normal);
        assert_eq!(CamoType::parse_lenient("unknown"), CamoType::Normal);

        assert_eq!(CamoType::parse_strict("normal"), Some(CamoType::Normal));
        assert_eq!(CamoType::parse_strict("camo"), Some(CamoType::Normal));
        assert_eq!(CamoType::parse_strict("solid"), Some(CamoType::Solid));
        assert_eq!(CamoType::parse_strict("glass"), None);

        assert_eq!(CamoType::from_item_id(CAMO_ITEM), Some(CamoType::Normal));
        assert_eq!(
            CamoType::from_item_id(SOLID_CAMO_ITEM),
            Some(CamoType::Solid)
        );
        assert_eq!(CamoType::from_item_id("minecraft:stone"), None);
        assert!(rules::is_camo_item_id(CAMO_ITEM));
        assert!(rules::is_camo_item_id(SOLID_CAMO_ITEM));
        assert!(!rules::is_camo_item_id("minecraft:paper"));
    }

    #[test]
    fn transparency_rule_covers_both_hands_and_fixes_upstream_typo() {
        assert!(!rules::should_be_transparent(None, None));
        assert!(!rules::should_be_transparent(Some("minecraft:stone"), None));
        assert!(rules::should_be_transparent(Some(CAMO_ITEM), None));
        assert!(rules::should_be_transparent(Some(SOLID_CAMO_ITEM), None));
        // Upstream EventHandler checked SOLID_CAMO_ITEM twice in offhand instead of CAMO_ITEM:
        assert!(rules::should_be_transparent(None, Some(CAMO_ITEM)));
        assert!(rules::should_be_transparent(None, Some(SOLID_CAMO_ITEM)));
    }

    #[test]
    fn block_pos_bit_packing_round_trips() {
        let samples = [
            [0, 0, 0],
            [1, 64, 2],
            [-1, -64, -1],
            [15, 319, -16],
            [-123_456, -512, 654_321],
            [33_554_431, 2047, -33_554_432],
            [-33_554_432, -2048, 33_554_431],
        ];
        for pos in samples {
            let packed = rules::pack_block_pos(pos);
            assert_eq!(rules::unpack_block_pos(packed), pos, "pos={pos:?}");
        }
    }

    #[test]
    fn chunk_and_section_math_handles_negatives() {
        assert_eq!(rules::chunk_coords([0, 64, 0]), [0, 0]);
        assert_eq!(rules::chunk_coords([-1, 64, -1]), [-1, -1]);
        assert_eq!(rules::chunk_coords([16, 64, -17]), [1, -2]);

        assert_eq!(rules::section_origin([-1, -1, 17]), [-16, -16, 16]);
        assert_eq!(rules::section_relative([-1, -1, 17]), [15, 15, 1]);

        assert_eq!(rules::relocate_chunk_pos([2, 64, 3], [0, 0]), [2, 64, 3]);
        assert_eq!(
            rules::relocate_chunk_pos([2, 64, 3], [2, -1]),
            [34, 64, -13]
        );
    }

    #[test]
    fn store_crud_section_query_and_dirty_tracking() {
        let mut store = CamoStore::new();
        assert!(!store.is_dirty());
        assert_eq!(store.total_count(), 0);

        let a = [1, 64, 2];
        let b = [1, 80, 2]; // same chunk, next section up
        let c = [20, 64, -5]; // different chunk
        store.set(OVERWORLD, a, CamoPosition::new(CamoType::Normal, "minecraft:stone"));
        store.set(OVERWORLD, b, CamoPosition::new(CamoType::Solid, "minecraft:oak_planks"));
        store.set("minecraft:the_nether", c, CamoPosition::new(CamoType::Normal, "minecraft:obsidian"));
        assert!(store.is_dirty());
        store.mark_clean();
        assert!(!store.is_dirty());

        assert_eq!(store.total_count(), 3);
        assert_eq!(store.dimension_count(OVERWORLD), 2);
        assert_eq!(store.chunk_count(OVERWORLD, [0, 0]), 2);
        assert_eq!(store.entries_in_section(OVERWORLD, [0, 64, 0]).len(), 1);
        assert_eq!(store.entries_in_section(OVERWORLD, [0, 80, 0]).len(), 1);

        // Setting air removes cleanly
        store.set(OVERWORLD, a, CamoPosition::cleared());
        assert!(store.get(OVERWORLD, a).is_none());
        assert_eq!(store.total_count(), 2);

        // Replace chunk replaces all entries inside it
        store.replace_chunk(
            OVERWORLD,
            [0, 0],
            vec![
                ([3, 70, 4], CamoPosition::new(CamoType::Solid, "minecraft:gold_block")),
                ([4, 70, 4], CamoPosition::cleared()), // ignored
            ],
        );
        assert_eq!(store.chunk_count(OVERWORLD, [0, 0]), 1);
        assert_eq!(store.clear_dimension(OVERWORLD), 1);
        assert_eq!(store.total_count(), 1);
        store.clear_all();
        assert_eq!(store.total_count(), 0);
    }

    #[test]
    fn use_on_and_block_break_transitions() {
        let mut store = CamoStore::new();
        let pos = [5, 64, 5];

        // Blacklisted target always passes
        assert_eq!(
            store.apply_use_on(OVERWORLD, pos, CamoType::Normal, Some("stone"), true, false),
            UseOnOutcome::Blacklisted
        );
        // Untuned or air-tuned is a no-op
        assert_eq!(
            store.apply_use_on(OVERWORLD, pos, CamoType::Normal, None, false, false),
            UseOnOutcome::NoOpUntuned
        );
        assert_eq!(
            store.apply_use_on(OVERWORLD, pos, CamoType::Normal, Some(AIR_BLOCK), false, false),
            UseOnOutcome::NoOpUntuned
        );
        // Survival applies and consumes 1
        assert_eq!(
            store.apply_use_on(OVERWORLD, pos, CamoType::Solid, Some("oak_planks"), false, false),
            UseOnOutcome::Applied {
                entry: CamoPosition::new(CamoType::Solid, "minecraft:oak_planks"),
                consume_one: true,
            }
        );
        // Right-clicking disguised block removes it even if holding an untuned camo item
        assert_eq!(
            store.apply_use_on(OVERWORLD, pos, CamoType::Normal, None, false, false),
            UseOnOutcome::Removed {
                dropped: CamoPosition::new(CamoType::Solid, "minecraft:oak_planks"),
            }
        );
        // Creative does not consume
        assert_eq!(
            store.apply_use_on(OVERWORLD, pos, CamoType::Normal, Some("minecraft:glass"), false, true),
            UseOnOutcome::Applied {
                entry: CamoPosition::new(CamoType::Normal, "minecraft:glass"),
                consume_one: false,
            }
        );
        // Breaking block drops active camo
        assert_eq!(
            store.apply_block_break(OVERWORLD, pos),
            Some(CamoPosition::new(CamoType::Normal, "minecraft:glass"))
        );
        assert_eq!(store.apply_block_break(OVERWORLD, pos), None);
    }

    #[test]
    fn migrate_move_and_normalize_chunk() {
        let mut store = CamoStore::new();
        let migrated = store.migrate_legacy_entries(
            OVERWORLD,
            [
                ([0, 64, 0], "stone".to_string()),
                ([1, 64, 0], AIR_BLOCK.to_string()),
            ],
        );
        assert_eq!(migrated, 1);
        assert_eq!(
            store.get(OVERWORLD, [0, 64, 0]),
            Some(&CamoPosition::new(CamoType::Normal, "minecraft:stone"))
        );

        let dirty = store.move_camo(
            OVERWORLD,
            "minecraft:the_end",
            [[0, 64, 0], [9, 64, 9]],
            |[x, y, z]| [x + 32, y + 10, z - 16],
            |block| format!("{block}_bricks"),
        );
        assert_eq!(dirty.len(), 2);
        assert!(store.get(OVERWORLD, [0, 64, 0]).is_none());
        assert_eq!(
            store.get("minecraft:the_end", [32, 74, -16]),
            Some(&CamoPosition::new(
                CamoType::Normal,
                "minecraft:stone_bricks"
            ))
        );
        assert_eq!(store.normalize_chunk("minecraft:the_end", [2, -1]), 0);
    }

    #[test]
    fn persistence_text_round_trips_and_rejects_bad_header() {
        let mut store = CamoStore::new();
        store.set(
            OVERWORLD,
            [-4, 65, 12],
            CamoPosition::new(CamoType::Solid, "minecraft:copper_block"),
        );
        store.set(
            "minecraft:the_nether",
            [100, 32, -99],
            CamoPosition::new(CamoType::Normal, "minecraft:netherrack"),
        );
        let text = store.serialize_text();
        let parsed = CamoStore::deserialize_text(&text).expect("valid state text");
        assert!(!parsed.is_dirty());
        assert_eq!(parsed.total_count(), 2);
        assert_eq!(
            parsed.get(OVERWORLD, [-4, 65, 12]),
            Some(&CamoPosition::new(CamoType::Solid, "minecraft:copper_block"))
        );

        // Empty text produces empty store; bad header returns Err
        assert_eq!(CamoStore::deserialize_text("").unwrap().total_count(), 0);
        assert!(CamoStore::deserialize_text("wrong-header\n").is_err());

        // Malformed lines are safely skipped
        let mixed = "camol-state-v1\n# comment\nbad line\n\nminecraft:overworld\t1\t2\t3\tsolid\tstone\n";
        let mixed_store = CamoStore::deserialize_text(mixed).unwrap();
        assert_eq!(mixed_store.total_count(), 1);
    }

    #[test]
    fn wire_codecs_round_trip_and_handle_truncation() {
        let payload = ChunkSyncPayload {
            dimension: OVERWORLD.into(),
            chunk: [-3, 7],
            entries: vec![
                (
                    [-40, 64, 115],
                    CamoPosition::new(CamoType::Normal, "minecraft:dirt"),
                ),
                (
                    [-39, 65, 116],
                    CamoPosition::new(CamoType::Solid, "minecraft:iron_block"),
                ),
            ],
        };
        let bytes = rules::encode_chunk_sync(&payload);
        assert_eq!(rules::decode_chunk_sync(&bytes), Some(payload));
        assert_eq!(rules::decode_chunk_sync(&bytes[..bytes.len() - 1]), None);
        assert_eq!(rules::decode_chunk_sync(&[]), None);

        let clear = rules::encode_clear("dimension_change");
        assert_eq!(
            rules::decode_clear(&clear).as_deref(),
            Some("dimension_change")
        );
        assert_eq!(rules::decode_clear(&[5, 0, 0, 0]), None);
    }

    #[test]
    fn custom_recipe_json_and_matching() {
        let simple_json = r#"{"type":"camol:simple_camo_crafting","camo_item":{"id":"camol:camo_item"}}"#;
        let simple = rules::parse_simple_recipe_json(simple_json).expect("parse simple");
        assert_eq!(simple.camo_item_id, CAMO_ITEM);
        assert_eq!(
            rules::parse_simple_recipe_json(&rules::format_simple_recipe_json(&simple)),
            Ok(simple.clone())
        );

        let camo = GridItem {
            item_id: CAMO_ITEM.into(),
            tuned_block: None,
            is_block_item: false,
            is_blacklisted: false,
        };
        let planks = GridItem {
            item_id: "minecraft:oak_planks".into(),
            tuned_block: None,
            is_block_item: true,
            is_blacklisted: false,
        };
        let door = GridItem {
            item_id: "minecraft:oak_door".into(),
            tuned_block: None,
            is_block_item: true,
            is_blacklisted: true,
        };
        let stick = GridItem {
            item_id: "minecraft:stick".into(),
            tuned_block: None,
            is_block_item: false,
            is_blacklisted: false,
        };

        assert_eq!(
            rules::match_simple_camo(&simple, &[camo.clone(), planks.clone()]),
            Some("minecraft:oak_planks")
        );
        assert_eq!(rules::match_simple_camo(&simple, &[camo.clone(), door]), None);
        assert_eq!(rules::match_simple_camo(&simple, &[camo.clone(), stick]), None);
        assert_eq!(rules::match_simple_camo(&simple, &[camo.clone()]), None);

        let convert_json = r#"{"camo_input":{"id":"camol:camo_item"},"camo_output":{"id":"camol:solid_camo_item"}}"#;
        let convert = rules::parse_convert_recipe_json(convert_json).expect("parse convert");
        assert_eq!(
            rules::parse_convert_recipe_json(&rules::format_convert_recipe_json(&convert)),
            Ok(convert.clone())
        );
        let tuned_camo = GridItem {
            item_id: CAMO_ITEM.into(),
            tuned_block: Some("minecraft:gold_block".into()),
            is_block_item: false,
            is_blacklisted: false,
        };
        assert_eq!(
            rules::match_convert_camo(&convert, &[tuned_camo]),
            Some((SOLID_CAMO_ITEM, Some("minecraft:gold_block")))
        );
        assert_eq!(
            rules::match_convert_camo(&convert, &[camo]),
            Some((SOLID_CAMO_ITEM, None))
        );
        assert_eq!(rules::match_convert_camo(&convert, &[planks]), None);
    }

    #[test]
    fn display_names_tooltips_and_sprites() {
        assert_eq!(rules::pretty_block_name("minecraft:oak_planks"), "Oak Planks");
        assert_eq!(
            rules::format_item_display_name(CamoType::Normal, None),
            "Camo"
        );
        assert_eq!(
            rules::format_item_display_name(CamoType::Solid, Some("minecraft:stone_bricks")),
            "Solid Camo (Stone Bricks)"
        );
        let tuned_tips = rules::format_tooltip_lines(CamoType::Normal, Some("minecraft:glass"));
        assert!(tuned_tips[0].contains("Glass"));
        let untuned_tips = rules::format_tooltip_lines(CamoType::Solid, None);
        assert!(untuned_tips[0].contains("crafting grid"));
        assert!(untuned_tips[1].contains("solid mode"));

        assert_eq!(
            rules::camo_block_sprite("minecraft:stone"),
            Some("minecraft:block/stone")
        );
        assert_eq!(
            rules::camo_block_sprite("camol:camo_configurator"),
            Some("camol:block/camo_configurator")
        );
        assert_eq!(rules::camo_block_sprite("unknown:mystery_block"), None);

        // Expanded verified 26.4.1 vanilla full-cube blocks
        for (block_id, expected) in [
            ("minecraft:red_terracotta", "minecraft:block/red_terracotta"),
            ("minecraft:cyan_concrete_powder", "minecraft:block/cyan_concrete_powder"),
            ("minecraft:blue_stained_glass", "minecraft:block/blue_stained_glass"),
            ("minecraft:tuff_bricks", "minecraft:block/tuff_bricks"),
            ("minecraft:oxidized_copper", "minecraft:block/oxidized_copper"),
            ("minecraft:deepslate_diamond_ore", "minecraft:block/deepslate_diamond_ore"),
            ("minecraft:pale_oak_planks", "minecraft:block/pale_oak_planks"),
            ("minecraft:resin_bricks", "minecraft:block/resin_bricks"),
            ("minecraft:ochre_froglight", "minecraft:block/ochre_froglight_side"),
            ("minecraft:ancient_debris", "minecraft:block/ancient_debris_side"),
            ("minecraft:stripped_spruce_wood", "minecraft:block/stripped_spruce_log"),
        ] {
            assert_eq!(rules::camo_block_sprite(block_id), Some(expected), "{block_id}");
        }
    }

    #[test]
    fn move_camo_to_air_and_recipe_edge_cases() {
        let mut store = CamoStore::new();
        store.set(
            OVERWORLD,
            [2, 100, 2],
            CamoPosition::new(CamoType::Solid, "minecraft:stone"),
        );
        let dirty = store.move_camo(
            OVERWORLD,
            OVERWORLD,
            [[2, 100, 2]],
            |pos| [pos[0] + 1, pos[1], pos[2]],
            |_| AIR_BLOCK.to_string(),
        );
        assert_eq!(dirty, vec![(OVERWORLD.to_string(), [0, 0])]);
        assert_eq!(store.total_count(), 0);

        // Flat string form & missing fields for custom recipe JSON parsers
        assert_eq!(
            rules::parse_simple_recipe_json(r#"{"camo_item":"camol:solid_camo_item"}"#),
            Ok(rules::SimpleCamoRecipe {
                camo_item_id: SOLID_CAMO_ITEM.to_string(),
            })
        );
        assert!(rules::parse_simple_recipe_json("{}").is_err());
        assert!(rules::parse_convert_recipe_json(r#"{"camo_input":"camol:camo_item"}"#).is_err());

        // Simple camo rejects duplicate camo items or two blocks
        let recipe = rules::SimpleCamoRecipe {
            camo_item_id: CAMO_ITEM.to_string(),
        };
        let c1 = GridItem {
            item_id: CAMO_ITEM.into(),
            tuned_block: None,
            is_block_item: false,
            is_blacklisted: false,
        };
        let b1 = GridItem {
            item_id: "minecraft:stone".into(),
            tuned_block: None,
            is_block_item: true,
            is_blacklisted: false,
        };
        assert_eq!(rules::match_simple_camo(&recipe, &[c1.clone(), c1]), None);
        assert_eq!(rules::match_simple_camo(&recipe, &[b1.clone(), b1]), None);
    }
}
