#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules;
    use std::collections::HashSet;

    #[test]
    fn mod_id_and_all_ore_ids_are_valid_and_unique() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("Bad:ID"));
        assert_eq!(rules::ORES.len(), 22);

        let mut seen = HashSet::new();
        for spec in rules::ORES {
            assert!(seen.insert(spec.entry_name), "duplicate ore {}", spec.entry_name);
            assert!(rules::is_valid_id(&spec.base_powder_id()));
            assert!(rules::is_valid_id(&spec.calcinated_powder_id()));
            assert!(rules::is_valid_id(&spec.effect_id()));
            assert!(rules::is_valid_id(&spec.potion_id()));
            assert_eq!(spec.java_color as u32 & 0x00FF_FFFF, spec.color_rgb);
        }
    }

    #[test]
    fn lookup_helpers_match_aliases_and_effect_ids() {
        let diamond = rules::find_ore("diamond").expect("diamond");
        assert_eq!(diamond.color_rgb, 0x3DDBE3);
        assert_eq!(diamond.argb(0xFF), 0xFF3D_DBE3);
        assert_eq!(diamond.base_powder_path(), "diamond_oresight_powder");
        assert_eq!(rules::CALCINATE_XP, 0.1);
        assert_eq!(rules::CALCINATE_COOK_TICKS, 100);
        assert_eq!(rules::MORTAR_SHAPE, [0.1875, 0.0, 0.1875, 0.8125, 0.3125, 0.8125]);
        assert_eq!(rules::find_ore("potionsmaster:diamond"), Some(diamond));
        assert_eq!(rules::find_ore("potionsmaster:diamond_sight"), Some(diamond));
        assert_eq!(
            rules::find_ore_by_effect_id("potionsmaster:diamond_sight"),
            Some(diamond)
        );
        assert_eq!(
            rules::find_ore_by_calcinated_powder("potionsmaster:calcinated_diamond_oresight_powder"),
            Some(diamond)
        );
        let netherite = rules::find_ore("netherite").expect("netherite alias");
        assert_eq!(netherite.entry_name, "netherite_scrap");
        assert_eq!(netherite.color_rgb, 0xFFA500);
        assert!(rules::find_ore("minecraft:dirt").is_none());
        assert!(rules::find_ore_by_effect_id("minecraft:speed").is_none());
    }

    #[test]
    fn brewing_and_curing_rules_match_upstream() {
        assert_eq!(rules::ORE_SIGHT_DURATION_TICKS, 2500);
        assert_eq!(rules::ORE_SIGHT_RADIUS, 24);
        assert_eq!(
            rules::resolve_brewing_output(
                "minecraft:mundane",
                "potionsmaster:calcinated_gold_oresight_powder"
            ),
            Some("potionsmaster:gold_sight_potion".to_string())
        );
        assert!(
            rules::resolve_brewing_output(
                "minecraft:awkward",
                "potionsmaster:calcinated_gold_oresight_powder"
            )
            .is_none()
        );
        assert!(
            rules::resolve_brewing_output("minecraft:mundane", "minecraft:diamond").is_none()
        );

        assert_eq!(rules::cured_effect("potionsmaster:bezoar"), Some("minecraft:poison"));
        assert_eq!(
            rules::cured_effect("potionsmaster:gallbladder"),
            Some("minecraft:mining_fatigue")
        );
        assert_eq!(
            rules::cured_effect("potionsmaster:activated_charcoal"),
            Some("minecraft:wither")
        );
        assert_eq!(rules::cured_effect("minecraft:apple"), None);

        assert!(rules::is_crafting_tool("potionsmaster:pestle"));
        assert!(rules::is_crafting_tool("potionsmaster:tile_mortar"));
        assert!(!rules::is_crafting_tool("potionsmaster:ender_powder"));
    }

    #[test]
    fn scan_bounds_clamp_to_world_height() {
        let (min_b, max_b) = rules::build_scan_bounds([10.7, -60.2, -3.1], 24, -64, 320);
        assert_eq!(min_b, [-14, -64, -28]);
        assert_eq!(max_b, [34, -37, 20]);

        let (min_hi, max_hi) = rules::build_scan_bounds([0.0, 315.0, 0.0], 24, -64, 320);
        assert_eq!(min_hi[1], 291);
        assert_eq!(max_hi[1], 319);
    }

    #[test]
    fn rescan_hysteresis_and_effect_changes() {
        assert!(!rules::should_rescan(None, &[], [0.0, 64.0, 0.0], &[], 100));
        assert!(rules::should_rescan(None, &[], [0.0, 64.0, 0.0], &["diamond"], 0));
        assert!(!rules::should_rescan(
            Some([0.0, 64.0, 0.0]),
            &["diamond"],
            [0.5, 64.0, 0.5],
            &["diamond"],
            5
        ));
        assert!(rules::should_rescan(
            Some([0.0, 64.0, 0.0]),
            &["diamond"],
            [2.0, 64.0, 0.0],
            &["diamond"],
            1
        ));
        assert!(rules::should_rescan(
            Some([0.0, 64.0, 0.0]),
            &["diamond"],
            [0.0, 64.0, 0.0],
            &["diamond"],
            rules::SCAN_INTERVAL_TICKS
        ));
        assert!(rules::should_rescan(
            Some([0.0, 64.0, 0.0]),
            &["diamond"],
            [0.0, 64.0, 0.0],
            &["gold"],
            0
        ));
    }

    #[test]
    fn sort_cap_and_line_budget() {
        let mut hits = vec![
            rules::OreHit {
                pos: [10, 0, 0],
                color_rgb: 0x3DDBE3,
            },
            rules::OreHit {
                pos: [0, 0, 2],
                color_rgb: 0xD4AF37,
            },
            rules::OreHit {
                pos: [2, 0, 0],
                color_rgb: 0xFF0000,
            },
        ];
        rules::sort_and_cap_ores([0.0, 0.0, 0.0], &mut hits, 2);
        assert_eq!(hits.len(), 2);
        // Same distance (2.0), deterministic tie-break puts [0,0,2] before [2,0,0].
        assert_eq!(hits[0].pos, [0, 0, 2]);
        assert_eq!(hits[1].pos, [2, 0, 0]);

        assert_eq!(rules::line_budget_to_max_boxes(0, 120), 10);
        assert_eq!(rules::line_budget_to_max_boxes(115, 120), 0);
        assert_eq!(rules::line_budget_to_max_boxes(200, 120), 0);

        let edges = rules::cube_wireframe_edges([1, 2, 3]);
        assert_eq!(edges.len(), 12);
        assert!(edges[0].0[0] < 1.0 && edges[0].1[0] > 2.0);
    }

    #[test]
    fn vanilla_ore_fallback_and_info_formatting() {
        let gold = rules::find_ore("gold").unwrap();
        assert!(rules::matches_vanilla_ore(gold, "minecraft:gold_ore"));
        assert!(rules::matches_vanilla_ore(gold, "minecraft:deepslate_gold_ore"));
        assert!(rules::matches_vanilla_ore(gold, "minecraft:nether_gold_ore"));
        assert!(!rules::matches_vanilla_ore(gold, "minecraft:iron_ore"));

        let info = rules::format_ore_info(gold);
        assert!(info.contains("#D4AF37"));
        assert!(info.contains("2500t"));
        assert!(info.contains("potionsmaster:gold_sight_potion"));
    }

    #[test]
    fn recipe_items_match_atm10a_and_partition_cleanly() {
        let diamond = rules::find_ore("diamond").unwrap();
        let emerald = rules::find_ore("emerald").unwrap();
        assert_eq!(diamond.recipe_item, "minecraft:diamond");
        assert_eq!(emerald.recipe_item, "minecraft:emerald");

        let vanilla = rules::ORES.iter().filter(|s| rules::is_vanilla_ore_recipe(s)).count();
        let allthemodium = rules::ORES
            .iter()
            .filter(|s| rules::item_namespace(s.recipe_item) == Some("allthemodium"))
            .count();
        let alltheores = rules::ORES
            .iter()
            .filter(|s| rules::item_namespace(s.recipe_item) == Some("alltheores"))
            .count();
        assert_eq!(vanilla, 10);
        assert_eq!(allthemodium, 3);
        assert_eq!(alltheores, 9);
        assert_eq!(vanilla + allthemodium + alltheores, rules::ORES.len());
    }

    #[test]
    fn brewing_tiers_and_json_schema_match_horizon() {
        let diamond = rules::find_ore("diamond").unwrap();
        assert_eq!(
            rules::resolve_brewing_step(
                "minecraft:potion",
                "minecraft:mundane",
                "potionsmaster:calcinated_diamond_oresight_powder"
            ),
            Some(("minecraft:potion", "potionsmaster:diamond_sight_potion".to_string()))
        );
        assert_eq!(
            rules::resolve_brewing_step(
                "minecraft:potion",
                "potionsmaster:diamond_sight_potion",
                "minecraft:gunpowder"
            ),
            Some(("minecraft:splash_potion", "potionsmaster:diamond_sight_potion".to_string()))
        );
        assert_eq!(
            rules::resolve_brewing_step(
                "minecraft:splash_potion",
                "potionsmaster:diamond_sight_potion",
                "minecraft:dragon_breath"
            ),
            Some(("minecraft:lingering_potion", "potionsmaster:diamond_sight_potion".to_string()))
        );
        assert_eq!(
            rules::resolve_brewing_step(
                "minecraft:potion",
                "potionsmaster:diamond_sight_potion",
                "minecraft:dragon_breath"
            ),
            None
        );

        let key_base = rules::brewing_recipe_key(diamond, rules::BrewTier::Base);
        let key_splash = rules::brewing_recipe_key(diamond, rules::BrewTier::Splash);
        let key_ling = rules::brewing_recipe_key(diamond, rules::BrewTier::Lingering);
        assert!(key_base.starts_with("recipe/minecraft:brewing/"));
        assert!(key_splash.starts_with("recipe/minecraft:brewing/"));
        assert!(key_ling.starts_with("recipe/minecraft:brewing/"));

        let base_json = rules::brewing_recipe_json(diamond, rules::BrewTier::Base);
        assert!(base_json.contains("\"potions\":\"minecraft:mundane\""));
        assert!(base_json.contains("\"reagent\":{\"item\":\"potionsmaster:calcinated_diamond_oresight_powder\"}"));
        let splash_json = rules::brewing_recipe_json(diamond, rules::BrewTier::Splash);
        assert!(splash_json.contains("\"reagent\":{\"item\":\"minecraft:gunpowder\"}"));
        assert!(splash_json.contains("\"id\":\"minecraft:splash_potion\""));
        let ling_json = rules::brewing_recipe_json(diamond, rules::BrewTier::Lingering);
        assert!(ling_json.contains("\"item\":\"minecraft:splash_potion\""));
        assert!(ling_json.contains("\"reagent\":{\"item\":\"minecraft:dragon_breath\"}"));
        assert!(ling_json.contains("\"id\":\"minecraft:lingering_potion\""));

        let atm = rules::find_ore("allthemodium").unwrap();
        let opt_key = rules::optional_powder_recipe_key(atm);
        assert_eq!(opt_key, "recipe/potionsmaster:allthemodium_oresight_powder");
        let opt_json = rules::optional_powder_recipe_json(atm);
        assert!(opt_json.contains("\"allthemodium:raw_allthemodium\""));
        assert!(!opt_json.contains("#c:"));

        assert_eq!(rules::BREW_TIERS.len(), 3);
        let reagents = rules::all_calcinated_powder_ids();
        assert_eq!(reagents.len(), 22);
        assert!(reagents.iter().all(|id| id.starts_with("potionsmaster:calcinated_")));
    }
}
