#[cfg(test)]
#[path = "../../../mod/src/catalog.rs"]
pub mod catalog;

#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::catalog;
    use super::rules::{
        self, ChippedCommand, CraftError, HorizontalFacing, PaletteIndex, SessionStore,
    };

    #[test]
    fn catalog_counts_match_chipped_4_0_2() {
        assert_eq!(catalog::WORKBENCHES.len(), 7);
        assert_eq!(catalog::PORTABLE_TOOLS.len(), 6);
        assert_eq!(catalog::PALETTES.len(), 277);
        assert_eq!(catalog::BLOCKS.len(), 2139);
        assert_eq!(catalog::BLOCK_COUNT, catalog::BLOCKS.len());
        assert_eq!(catalog::PALETTE_COUNT, catalog::PALETTES.len());
    }

    #[test]
    fn every_block_and_template_id_is_valid() {
        let mut seen = std::collections::BTreeSet::new();
        for b in catalog::BLOCKS {
            assert!(rules::is_valid_id(b.id), "invalid block id: {}", b.id);
            assert!(seen.insert(b.id), "duplicate block id: {}", b.id);
            assert!(
                b.template.starts_with("minecraft:"),
                "template must be minecraft:* for {}: {}",
                b.id,
                b.template
            );
            assert!(rules::is_valid_id(b.template), "invalid template: {}", b.template);
            if !b.wall_block.is_empty() {
                assert!(rules::is_valid_id(b.wall_block));
            }
            if !b.sounds.is_empty() {
                assert!(
                    b.sounds.starts_with("minecraft:"),
                    "sounds must be real minecraft block id for {}: {}",
                    b.id,
                    b.sounds
                );
            }
        }
    }

    #[test]
    fn wall_torches_have_no_item_and_are_linked_by_standing_torches() {
        let standing_count = catalog::BLOCKS
            .iter()
            .filter(|b| !b.wall_block.is_empty())
            .count();
        let no_item_count = catalog::BLOCKS.iter().filter(|b| !b.has_item).count();
        assert_eq!(standing_count, 14);
        assert_eq!(no_item_count, 14);
        for b in catalog::BLOCKS.iter().filter(|b| !b.wall_block.is_empty()) {
            let wall = catalog::BLOCKS
                .iter()
                .find(|w| w.id == b.wall_block)
                .expect("wall block exists");
            assert!(!wall.has_item);
            assert!(
                wall.template == "minecraft:wall_torch"
                    || wall.template == "minecraft:redstone_wall_torch"
            );
        }
    }

    #[test]
    fn every_portable_tool_maps_to_a_real_workbench() {
        for &(tool, wb) in catalog::PORTABLE_TOOLS {
            let idx = rules::workbench_for_tool(tool).expect("tool maps to bench");
            assert_eq!(rules::workbench_def(idx).unwrap().id, wb);
            assert_eq!(
                rules::workbench_for_tool(&format!("chipped:{tool}")),
                Some(idx)
            );
        }
        assert_eq!(rules::workbench_for_tool("chipped:chisel"), rules::workbench_index("mason_table"));
        assert_eq!(rules::workbench_for_tool("chipped:saw"), rules::workbench_index("carpenters_table"));
        assert_eq!(rules::workbench_for_tool("chipped:watering_can"), rules::workbench_index("botanist_workbench"));
        assert_eq!(rules::workbench_for_tool("chipped:alchemy_book"), rules::workbench_index("alchemy_bench"));
        assert_eq!(rules::workbench_for_tool("chipped:needles"), rules::workbench_index("loom_table"));
        assert_eq!(rules::workbench_for_tool("chipped:multimeter"), rules::workbench_index("tinkering_table"));
        assert_eq!(rules::workbench_for_tool("minecraft:stick"), None);
    }

    #[test]
    fn two_wide_workbench_geometry_matches_java() {
        let base = [10, 64, 20];
        for (facing, expected_side) in [
            (HorizontalFacing::North, [11, 64, 20]), // clockwise = East (+X)
            (HorizontalFacing::East, [10, 64, 21]),  // clockwise = South (+Z)
            (HorizontalFacing::South, [9, 64, 20]),  // clockwise = West (-X)
            (HorizontalFacing::West, [10, 64, 19]),  // clockwise = North (-Z)
        ] {
            let side = rules::workbench_partner_pos(base, facing, true);
            assert_eq!(side, expected_side);
            let back_to_main = rules::workbench_partner_pos(side, facing, false);
            assert_eq!(back_to_main, base);
            assert_eq!(facing.clockwise().counter_clockwise(), facing);
            assert_eq!(facing.opposite().opposite(), facing);
        }
        assert_eq!(HorizontalFacing::placement_from_yaw(0.0), HorizontalFacing::North);
        assert_eq!(HorizontalFacing::placement_from_yaw(90.0), HorizontalFacing::East);
        assert_eq!(HorizontalFacing::placement_from_yaw(180.0), HorizontalFacing::South);
        assert_eq!(HorizontalFacing::placement_from_yaw(270.0), HorizontalFacing::West);
        assert_eq!(HorizontalFacing::placement_from_yaw(-90.0), HorizontalFacing::West);
    }

    #[test]
    fn palette_index_looks_up_variants_and_filters() {
        let index = PaletteIndex::new();
        assert!(index.indexed_item_count() > 2000);
        let mason = rules::workbench_index("mason_table").unwrap();
        let all_stone = index.variants_for(mason, "minecraft:stone", "");
        assert!(all_stone.len() >= 4);
        assert!(all_stone.contains(&"minecraft:stone"));
        assert!(all_stone.contains(&"chipped:stone_mini_tiles"));

        // Case-insensitive substring filter
        let tiles = index.variants_for(mason, "minecraft:stone", "MINI_TILES");
        assert!(!tiles.is_empty());
        assert!(tiles.iter().all(|v| v.contains("mini_tiles")));

        // Wrong workbench returns empty
        let loom = rules::workbench_index("loom_table").unwrap();
        assert!(index.variants_for(loom, "minecraft:stone", "").is_empty());
        assert_eq!(index.workbenches_for("minecraft:stone"), vec![mason]);

        // Round-trip from variant back to vanilla base
        let from_variant = index.variants_for(mason, "chipped:stone_mini_tiles", "");
        assert_eq!(from_variant, all_stone);
    }

    #[test]
    fn property_less_variants_use_property_less_templates() {
        let forbidden = [
            "minecraft:basalt",
            "minecraft:deepslate",
            "minecraft:ochre_froglight",
            "minecraft:pearlescent_froglight",
            "minecraft:verdant_froglight",
            "minecraft:brown_mushroom_block",
            "minecraft:red_mushroom_block",
            "minecraft:mushroom_stem",
        ];
        for b in catalog::BLOCKS {
            assert!(
                !forbidden.contains(&b.template),
                "block {} still uses property-mismatched template {}",
                b.id,
                b.template
            );
        }
        let basalt = catalog::BLOCKS.iter().find(|b| b.id == "angry_basalt").unwrap();
        assert_eq!(basalt.template, "minecraft:blackstone");
        assert_eq!(basalt.sounds, "minecraft:basalt");
        assert_eq!((basalt.hardness, basalt.resistance), (1.25, 4.2));

        let deepslate = catalog::BLOCKS.iter().find(|b| b.id == "angry_deepslate").unwrap();
        assert_eq!(deepslate.template, "minecraft:cobbled_deepslate");
        assert_eq!(deepslate.sounds, "minecraft:deepslate");
        assert_eq!((deepslate.hardness, deepslate.resistance), (3.0, 6.0));

        let froglight = catalog::BLOCKS.iter().find(|b| b.id == "ad_astra_ochre_froglight").unwrap();
        assert_eq!(froglight.template, "minecraft:glowstone");
        assert_eq!(froglight.sounds, "minecraft:ochre_froglight");
        assert_eq!(froglight.light, 15);
        assert_eq!((froglight.hardness, froglight.resistance), (0.3, 0.3));

        let mushroom = catalog::BLOCKS
            .iter()
            .find(|b| b.id == "dark_dusted_brown_mushroom_block")
            .unwrap();
        assert_eq!(mushroom.template, "minecraft:melon");
        assert_eq!(mushroom.sounds, "minecraft:brown_mushroom_block");
        assert_eq!((mushroom.hardness, mushroom.resistance), (0.2, 0.2));
    }

    #[test]
    fn facing_and_workbench_counts_match_chipped_4_0_2() {
        let workbenches = catalog::BLOCKS
            .iter()
            .filter(|b| b.props == catalog::PropsKind::Workbench)
            .count();
        let facing = catalog::BLOCKS
            .iter()
            .filter(|b| b.props == catalog::PropsKind::Facing)
            .count();
        assert_eq!(workbenches, 7);
        assert_eq!(facing, 40);
    }

    #[test]
    fn special_lanterns_belong_to_tinkering_table() {
        let index = PaletteIndex::new();
        let tinker = rules::workbench_index("tinkering_table").unwrap();
        let variants = index.variants_for(tinker, "chipped:big_lantern", "");
        assert!(variants.contains(&"minecraft:lantern"));
        assert!(variants.contains(&"chipped:big_lantern"));
        assert!(variants.contains(&"chipped:donut_lantern"));
        let block = catalog::BLOCKS.iter().find(|b| b.id == "big_lantern").unwrap();
        assert_eq!(block.light, 15);
        assert_eq!(block.occludes, 0);
        assert_eq!(block.sounds, "minecraft:lantern");
        assert_eq!((block.hardness, block.resistance), (3.5, 3.5));
        let soul = catalog::BLOCKS.iter().find(|b| b.id == "big_soul_lantern").unwrap();
        assert_eq!(soul.light, 10);
        assert_eq!(soul.occludes, 0);
        assert_eq!(soul.sounds, "minecraft:soul_lantern");
        assert_eq!((soul.hardness, soul.resistance), (3.5, 3.5));
    }

    #[test]
    fn soul_sand_tag_rule_matches_nether_wart_mixin() {
        let index = PaletteIndex::new();
        assert!(index.is_chipped_soul_sand("minecraft:soul_sand"));
        assert!(index.is_chipped_soul_sand("chipped:faded_soul_sand"));
        assert!(!index.is_chipped_soul_sand("minecraft:stone"));
        assert!(!index.is_chipped_soul_sand("chipped:stone_mini_tiles"));
    }

    #[test]
    fn self_drop_loot_rule_matches_block_behaviour_mixin() {
        let index = PaletteIndex::new();
        assert!(index.is_chipped_block_with_item("chipped:stone_mini_tiles"));
        assert!(index.is_chipped_block_with_item("chipped:mason_table"));
        assert!(!index.is_chipped_block_with_item("chipped:acacia_wall_torch"));
        assert!(!index.is_chipped_block_with_item("minecraft:stone"));
    }

    #[test]
    fn craft_planner_validates_single_and_replace_all() {
        let index = PaletteIndex::new();
        let mason = rules::workbench_index("mason_table").unwrap();
        let plan = rules::plan_craft(&index, mason, "minecraft:stone", 16, Some(4), "stone_mini_tiles", false).unwrap();
        assert_eq!(plan.target, "chipped:stone_mini_tiles");
        assert_eq!(plan.count, 4);
        assert!(!plan.replace_all);

        let all = rules::plan_craft(&index, mason, "minecraft:stone", 64, None, "chipped:stone_mini_tiles", true).unwrap();
        assert_eq!(all.target, "chipped:stone_mini_tiles");
        assert_eq!(all.count, 64);
        assert!(all.replace_all);

        assert_eq!(
            rules::plan_craft(&index, mason, "minecraft:stone", 2, Some(5), "stone_mini_tiles", false),
            Err(CraftError::InsufficientCount { requested: 5, available: 2 })
        );
        assert_eq!(
            rules::plan_craft(&index, mason, "minecraft:stone", 1, None, "minecraft:stone", false),
            Err(CraftError::SameItem { item: "minecraft:stone".into() })
        );
        assert!(matches!(
            rules::plan_craft(&index, mason, "minecraft:stone", 1, None, "chipped:oak_planks_mosaic", false),
            Err(CraftError::InvalidTarget { .. })
        ));
        assert!(matches!(
            rules::plan_craft(&index, mason, "minecraft:oak_planks", 1, None, "oak_planks_mosaic", false),
            Err(CraftError::NoMatchingPalette { .. })
        ));
        assert_eq!(
            rules::plan_craft(&index, mason, "", 0, None, "stone_mini_tiles", false),
            Err(CraftError::EmptyInput)
        );

        // Horizon's <target:id> parser canonicalizes bare names to minecraft:<path>;
        // resolve_target must still match chipped:<path> variants.
        let canon = rules::plan_craft(
            &index,
            mason,
            "minecraft:stone",
            16,
            Some(8),
            "minecraft:stone_mini_tiles",
            false,
        )
        .unwrap();
        assert_eq!(canon.target, "chipped:stone_mini_tiles");
        assert_eq!(canon.count, 8);
    }

    #[test]
    fn next_variant_cycles_and_wraps() {
        let index = PaletteIndex::new();
        let mason = rules::workbench_index("mason_table").unwrap();
        let variants = index.variants_for(mason, "minecraft:stone", "");
        assert!(variants.len() >= 2);
        let next = index.next_variant(mason, variants[0]).unwrap();
        assert_eq!(next, variants[1]);
        let wrap = index.next_variant(mason, variants[variants.len() - 1]).unwrap();
        assert_eq!(wrap, variants[0]);
    }

    #[test]
    fn pagination_and_session_store_work() {
        let items: Vec<&'static str> = vec!["a", "b", "c", "d", "e"];
        let (p, tot, slice) = rules::paginate(&items, 1, 2);
        assert_eq!((p, tot, slice), (1, 3, &["a", "b"][..]));
        let (p, tot, slice) = rules::paginate(&items, 99, 2);
        assert_eq!((p, tot, slice), (3, 3, &["e"][..]));
        let (p, tot, slice) = rules::paginate(&[], 1, 9);
        assert_eq!((p, tot, slice), (1, 1, &[][..]));

        let mut store = SessionStore::default();
        store.open(42, 0);
        assert_eq!(store.active_count(), 1);
        assert!(store.set_filter(42, "pillar".into()));
        assert_eq!(store.get(42).unwrap().filter, "pillar");
        assert_eq!(store.get(42).unwrap().page, 1);
        store.close(42);
        assert_eq!(store.active_count(), 0);
    }

    #[test]
    fn human_name_formats_ids_cleanly() {
        assert_eq!(rules::human_name("chipped:stone_mini_tiles"), "Stone Mini Tiles");
        assert_eq!(rules::human_name("minecraft:oak_planks"), "Oak Planks");
        assert_eq!(rules::human_name("mason_table"), "Mason Table");
    }

    #[test]
    fn command_parser_handles_all_subcommands() {
        assert_eq!(rules::parse_command("/chipped info"), Some(ChippedCommand::Info));
        assert_eq!(
            rules::parse_command("chipped bench chipped:mason_table"),
            Some(ChippedCommand::Bench("chipped:mason_table".into()))
        );
        assert_eq!(rules::parse_command("chipped list"), Some(ChippedCommand::List { page: 1 }));
        assert_eq!(rules::parse_command("chipped list 3"), Some(ChippedCommand::List { page: 3 }));
        assert_eq!(rules::parse_command("chipped filter"), Some(ChippedCommand::ClearFilter));
        assert_eq!(
            rules::parse_command("chipped filter mini tile"),
            Some(ChippedCommand::Filter("mini tile".into()))
        );
        assert_eq!(
            rules::parse_command("chipped convert chipped:stone_mini_tiles"),
            Some(ChippedCommand::Convert {
                target: "chipped:stone_mini_tiles".into(),
                count: None
            })
        );
        assert_eq!(
            rules::parse_command("chipped convert chipped:stone_mini_tiles 16"),
            Some(ChippedCommand::Convert {
                target: "chipped:stone_mini_tiles".into(),
                count: Some(16)
            })
        );
        assert_eq!(rules::parse_command("chipped convert chipped:stone_mini_tiles 0"), None);
        assert_eq!(
            rules::parse_command("chipped replace chipped:stone_mini_tiles"),
            Some(ChippedCommand::Replace {
                target: "chipped:stone_mini_tiles".into()
            })
        );
        assert_eq!(rules::parse_command("chipped next"), Some(ChippedCommand::Next));
        assert_eq!(
            rules::parse_command("chipped palette minecraft:stone"),
            Some(ChippedCommand::Palette("minecraft:stone".into()))
        );
        assert_eq!(
            rules::parse_command("chipped lookup chipped:stone_mini_tiles"),
            Some(ChippedCommand::Lookup("chipped:stone_mini_tiles".into()))
        );
        assert_eq!(rules::parse_command("other info"), None);
        assert_eq!(rules::parse_command("chipped unknown"), None);
    }
}
