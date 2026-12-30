#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_ids_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(SAWMILL_BLOCK));
        assert!(is_valid_id(CARPENTER_PROFESSION));
        assert!(is_valid_id(WOODCUTTING_RECIPE_TYPE));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Sawmill:Bad!"));
        assert_eq!(namespace_of("sawmill:sawmill"), "sawmill");
        assert_eq!(namespace_of("oak_planks"), "minecraft");
    }

    #[test]
    fn default_config_matches_upstream_common_configs() {
        let cfg = SawmillConfig::default();
        assert!(cfg.sort_recipes);
        assert_eq!(cfg.gen_mode, GenMode::Cached);
        assert!(cfg.allow_non_blocks);
        assert!(cfg.allow_non_variants);
        assert_eq!(cfg.mods_blacklist, vec!["framedblocks"]);
        assert!(cfg.planks_only_one);
        assert!(!cfg.wider_gui);
        assert_eq!(cfg.search_mode, SearchMode::Automatic);
        assert_eq!(cfg.search_bar_threshold, 32);
        assert!((cfg.max_discount - 0.35).abs() < 1e-9);
        assert_eq!(cfg.special_recipe_costs.get("stairs").copied(), Some(1.0));
        assert_eq!(cfg.special_recipe_costs.get("boat").copied(), Some(4.0));
        assert!(cfg.repurposed_structures_compat);
        assert!(!cfg.create_saw_compat);
        assert!((cfg.carpenter_house_spawn_rate - 1.0).abs() < 1e-9);
    }

    #[test]
    fn search_bar_modes_work() {
        let mut cfg = SawmillConfig::default();
        cfg.search_mode = SearchMode::Never;
        assert!(!cfg.has_search_bar(100, true));
        cfg.search_mode = SearchMode::Always;
        assert!(cfg.has_search_bar(0, false));
        cfg.search_mode = SearchMode::Automatic;
        assert!(cfg.has_search_bar(5, true));
        assert!(!cfg.has_search_bar(100, false));
        cfg.search_mode = SearchMode::Threshold;
        assert!(!cfg.has_search_bar(32, false));
        assert!(cfg.has_search_bar(33, false));
    }

    #[test]
    fn input_output_cost_matches_java_formula() {
        // 1 plank from 1 log (log_cost = 0.25) -> 1:4
        let planks = get_input_output_cost(0.25, 64, 0.35);
        assert_eq!(planks, InputOutputCost { input_count: 1, output_count: 4 });

        // 1 slab from 1 log (log_cost = 0.125) -> 1:8
        let slabs = get_input_output_cost(0.125, 64, 0.35);
        assert_eq!(slabs, InputOutputCost { input_count: 1, output_count: 8 });

        // Boat (special cost 4.0 planks = 1.0 log) capped at max_stack=1
        let boat = get_input_output_cost(1.0, 1, 0.35);
        assert_eq!(boat, InputOutputCost { input_count: 1, output_count: 1 });

        // Expensive recipe > 1 + max_discount: chest (8 planks -> 2.0 logs)
        let chest = get_input_output_cost(2.0, 64, 0.35);
        assert_eq!(chest, InputOutputCost { input_count: 2, output_count: 1 });

        // Very expensive plank recipe (chest from planks = 8.0) -> 8:1
        let chest_planks = get_input_output_cost(8.0, 64, 0.35);
        assert_eq!(chest_planks, InputOutputCost { input_count: 8, output_count: 1 });

        // Fractional output > 0.25 gets blended discount bump (e.g. door: 2/4 = 0.5 -> 2, fence: ~0.416 -> 2.4 -> ~3)
        let fence = get_input_output_cost((4.0 / 3.0 + 2.0 / 6.0) / 4.0, 64, 0.35);
        assert_eq!(fence.input_count, 1);
        assert!(fence.output_count >= 2 && fence.output_count <= 3);

        // max_discount=0 gives pure rounded 1/cost
        let no_disc = get_input_output_cost(0.5, 64, 0.0);
        assert_eq!(no_disc, InputOutputCost { input_count: 1, output_count: 2 });
    }

    #[test]
    fn catalog_contains_all_wood_families_and_log_conversions() {
        let cfg = SawmillConfig::default();
        let cat = build_catalog(&cfg);
        assert_eq!(WOOD_FAMILIES.len(), 12);
        assert!(cat.len() > 800, "expected rich catalog, got {}", cat.len());

        // Pairwise oak log <-> stripped/wood 1:1
        for (a, b) in [
            ("minecraft:oak_log", "minecraft:stripped_oak_log"),
            ("minecraft:oak_log", "minecraft:oak_wood"),
            ("minecraft:oak_log", "minecraft:stripped_oak_wood"),
            ("minecraft:oak_wood", "minecraft:oak_log"),
            ("minecraft:stripped_oak_wood", "minecraft:stripped_oak_log"),
        ] {
            let r = find_recipe(&cat, a, b).unwrap_or_else(|| panic!("missing {a} -> {b}"));
            assert_eq!(r.input_count, 1);
            assert_eq!(r.output_count, 1);
            assert_eq!(r.category, RecipeCategory::LogConversion);
        }

        // Special cost: oak_log -> oak_stairs should be 1 -> 4 (1 plank cost = 0.25 log)
        let stairs = find_recipe(&cat, "minecraft:oak_log", "minecraft:oak_stairs").unwrap();
        assert_eq!(stairs.input_count, 1);
        assert_eq!(stairs.output_count, 4);

        // Oak planks -> oak stairs should be 1 -> 1
        let plank_stairs =
            find_recipe(&cat, "minecraft:oak_planks", "minecraft:oak_stairs").unwrap();
        assert_eq!(plank_stairs.input_count, 1);
        assert_eq!(plank_stairs.output_count, 1);

        // Bamboo uses bamboo_block & bamboo_raft & mosaic variants
        assert!(find_recipe(&cat, "minecraft:bamboo_block", "minecraft:bamboo_mosaic").is_some());
        assert!(find_recipe(&cat, "minecraft:bamboo_block", "minecraft:bamboo_raft").is_some());

        // Nether stems have no boats
        let crimson = recipes_for_input(&cat, "minecraft:crimson_stem");
        assert!(!crimson.iter().any(|r| r.output.contains("boat")));
    }

    #[test]
    fn catalog_filters_respect_config() {
        let mut cfg = SawmillConfig::default();
        cfg.planks_only_one = true;
        let cat_one = build_catalog(&cfg);
        assert!(find_recipe(&cat_one, "minecraft:oak_planks", "minecraft:chest").is_none());

        cfg.planks_only_one = false;
        let cat_all = build_catalog(&cfg);
        assert!(find_recipe(&cat_all, "minecraft:oak_planks", "minecraft:chest").is_some());
        assert!(cat_all.len() > cat_one.len());

        cfg.allow_non_blocks = false;
        let cat_blocks = build_catalog(&cfg);
        assert!(find_recipe(&cat_blocks, "minecraft:oak_log", "minecraft:stick").is_none());
        assert!(find_recipe(&cat_blocks, "minecraft:oak_log", "minecraft:oak_boat").is_none());

        cfg.allow_non_variants = false;
        let cat_variants = build_catalog(&cfg);
        assert!(
            find_recipe(&cat_variants, "minecraft:oak_log", "minecraft:crafting_table").is_none()
        );
        assert!(find_recipe(&cat_variants, "minecraft:oak_log", "minecraft:oak_planks").is_some());

        // Blacklist works
        let mut bl = SawmillConfig::default();
        bl.mods_blacklist.push("minecraft".to_string());
        assert!(build_catalog(&bl).is_empty());
    }

    #[test]
    fn recipe_matching_crafting_and_sorting() {
        let cat = build_catalog(&SawmillConfig::default());
        let r = find_recipe(&cat, "minecraft:oak_log", "minecraft:oak_planks").unwrap();
        assert!(r.matches("minecraft:oak_log", 1));
        assert!(!r.matches("minecraft:oak_log", 0));
        assert!(!r.matches("minecraft:spruce_log", 5));

        assert_eq!(r.craft(5, 3), Some((3, 12)));
        assert_eq!(r.craft(2, 10), Some((2, 8)));
        assert_eq!(r.craft(0, 1), None);

        let mut oak = recipes_for_input(&cat, "minecraft:oak_log");
        let filtered = filter_by_query(&oak, "stairs");
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].output, "minecraft:oak_stairs");

        sort_recipes(&mut oak, Some(&["minecraft:oak_slab", "minecraft:oak_planks"]));
        assert_eq!(oak[0].output, "minecraft:oak_slab");
        assert_eq!(oak[1].output, "minecraft:oak_planks");
    }

    #[test]
    fn placement_and_voxel_shapes_match_sawmill_block() {
        assert!(!is_bottom_placement("down", 0.0));
        assert!(is_bottom_placement("up", 1.0));
        assert!(is_bottom_placement("north", 64.25));
        assert!(!is_bottom_placement("north", 64.75));

        let n_down = block_boxes("north", true);
        assert_eq!(n_down[0], [0.0, 0.0, 0.0, 1.0, 7.0 / 16.0, 1.0]);
        assert_eq!(n_down[1], [0.0, 7.0 / 16.0, 6.0 / 16.0, 1.0, 1.0, 10.0 / 16.0]);

        let e_down = block_boxes("east", true);
        assert_eq!(e_down[1], [6.0 / 16.0, 7.0 / 16.0, 0.0, 10.0 / 16.0, 1.0, 1.0]);

        let n_up = block_boxes("north", false);
        assert_eq!(n_up[0], [0.0, 9.0 / 16.0, 0.0, 1.0, 1.0, 1.0]);
        assert_eq!(n_up[1], [0.0, 0.0, 6.0 / 16.0, 1.0, 9.0 / 16.0, 10.0 / 16.0]);
    }

    #[test]
    fn carpenter_trades_and_village_weights() {
        assert_eq!(CARPENTER_TRADES.len(), 14);
        assert_eq!(base_carpenter_trades().len(), 12);
        assert_eq!(CARPENTER_TRADE_SETS.len(), 5);
        for t in base_carpenter_trades() {
            assert!(
                !t.price_item.contains("emerald_block") && !t.offer_item.contains("emerald_block"),
                "trade should use minecraft:emerald, not emerald_block: {:?}",
                t
            );
        }
        let fine_wood = CARPENTER_TRADES
            .iter()
            .find(|t| t.offer_item == "supplementaries:fine_wood")
            .unwrap();
        assert_eq!(fine_wood.level, 4);

        assert_eq!(biome_woods("minecraft:plains"), &["oak", "birch"]);
        assert_eq!(biome_woods("minecraft:jungle"), &["jungle", "bamboo"]);
        assert_eq!(biome_woods("minecraft:desert"), &["jungle"]);
        assert_eq!(biome_woods("minecraft:swamp"), &["mangrove"]);
        assert_eq!(biome_woods("minecraft:savanna"), &["oak"]);
        assert_eq!(biome_woods("minecraft:taiga"), &["spruce"]);
        assert_eq!(biome_woods("minecraft:snowy_plains"), &["spruce"]);
        assert_eq!(biome_woods("minecraft:dark_forest"), &["dark_oak"]);
        assert_eq!(biome_woods("minecraft:beach"), &["jungle"]);
        assert_eq!(biome_woods("minecraft:unknown_biome"), &["oak"]);

        assert_eq!(VILLAGE_HOUSES.len(), 13);
        let plains = VILLAGE_HOUSES[0];
        assert_eq!(scaled_house_weight(&plains, 0.0), 0);
        assert_eq!(scaled_house_weight(&plains, 1.0), 2);
        assert_eq!(scaled_house_weight(&plains, 2.5), 5);
    }

    #[test]
    fn max_stack_and_config_normalization() {
        let cfg = SawmillConfig::default();
        let cat = build_catalog(&cfg);
        let boat = find_recipe(&cat, "minecraft:oak_log", "minecraft:oak_boat").unwrap();
        assert_eq!(boat.max_stack, 1);
        let sign = find_recipe(&cat, "minecraft:oak_log", "minecraft:oak_sign").unwrap();
        assert_eq!(sign.max_stack, 16);
        let planks = find_recipe(&cat, "minecraft:oak_log", "minecraft:oak_planks").unwrap();
        assert_eq!(planks.max_stack, 64);

        let mut extreme = SawmillConfig::default();
        extreme.max_discount = 5.0;
        extreme.search_bar_threshold = 999;
        extreme.carpenter_house_spawn_rate = 100.0;
        let norm = extreme.normalized();
        assert!((norm.max_discount - 1.0).abs() < 1e-9);
        assert_eq!(norm.search_bar_threshold, 200);
        assert!((norm.carpenter_house_spawn_rate - 16.0).abs() < 1e-9);

        assert_eq!(
            get_input_output_cost(0.0, 64, 0.35),
            InputOutputCost { input_count: 1, output_count: 1 }
        );
        assert_eq!(
            get_input_output_cost(-1.0, 64, 0.35),
            InputOutputCost { input_count: 1, output_count: 1 }
        );
    }

    #[test]
    fn menu_state_paging_and_slot_lookup() {
        let cfg = SawmillConfig::default();
        let mut menu = SawmillMenuState::new(1, Some("minecraft:oak_log".to_string()), &cfg);
        assert_eq!(menu.total_pages(0), 1);
        assert_eq!(menu.total_pages(45), 1);
        assert_eq!(menu.total_pages(46), 2);

        menu.page = 5;
        menu.clamp_page(46);
        assert_eq!(menu.page, 1);

        menu.recipes_shown
            .push(("minecraft:oak_planks".to_string(), 1, 4, 64));
        assert!(menu.recipe_at_slot(0).is_none());
        let entry = menu.recipe_at_slot(SawmillMenuState::RESULTS_START).unwrap();
        assert_eq!(entry.0, "minecraft:oak_planks");
        assert_eq!(entry.3, 64);
        assert!(menu.recipe_at_slot(SawmillMenuState::SLOTS).is_none());

        menu.planks_only_one = false;
        let eff = menu.effective_config(&cfg);
        assert!(!eff.planks_only_one);
        assert!(cfg.planks_only_one);
    }
}
