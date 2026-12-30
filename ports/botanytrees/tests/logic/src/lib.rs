#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
#[path = "../../../mod/src/tree_data.rs"]
mod tree_data;

#[cfg(test)]
mod tests {
    use super::rules;
    use std::collections::{BTreeMap, BTreeSet};

    #[test]
    fn mod_constants_and_id_validation() {
        assert_eq!(rules::MOD_ID, "botanytrees");
        assert_eq!(rules::MOD_NAME, "BotanyTrees");
        assert_eq!(rules::id("minecraft/oak"), "botanytrees:minecraft/oak");
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id("botanytrees:tree_drops/minecraft/oak"));
        assert!(rules::is_valid_id("minecraft:oak_sapling"));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("bad:two:colons"));
        assert!(!rules::is_valid_id("UpperCase"));
        assert!(!rules::is_valid_id("ns/bad:path"));
        assert!(!rules::is_valid_id(":missing_ns"));
        assert!(!rules::is_valid_id("missing_path:"));
    }

    #[test]
    fn catalog_matches_full_upstream_jar_invariants() {
        let all = rules::all_recipes();
        assert_eq!(all.len(), 368);
        assert_eq!(super::tree_data::TREE_COUNT, 368);
        assert_eq!(rules::unique_namespaces().len(), 47);

        let mut seen_ids = BTreeSet::new();
        let mut seen_blocks = BTreeSet::new();
        let mut soil_counts: BTreeMap<&str, usize> = BTreeMap::new();
        let mut render_opt_ids = Vec::new();

        for r in all {
            assert!(rules::is_valid_id(r.id), "invalid recipe id: {}", r.id);
            assert!(rules::is_valid_id(r.block), "invalid block id: {}", r.block);
            assert!(rules::is_valid_id(r.loot_table), "invalid loot id: {}", r.loot_table);
            assert!(seen_ids.insert(r.id), "duplicate recipe id: {}", r.id);
            assert!(seen_blocks.insert(r.block), "duplicate block id: {}", r.block);
            assert_eq!(r.grow_time, rules::DEFAULT_GROW_TIME_TICKS);
            assert!(!r.pools.is_empty(), "empty pools for {}", r.id);
            if let Some(tag) = r.soil_tag {
                *soil_counts.entry(tag).or_default() += 1;
            }
            if r.render.rotation.is_some() || r.render.offset.is_some() {
                render_opt_ids.push(r.id);
            }
        }

        assert_eq!(soil_counts.get("botanypots:soil/nether"), Some(&4));
        assert_eq!(soil_counts.get("botanypots:soil/sand"), Some(&4));
        assert_eq!(soil_counts.get("botanypots:soil/sculk"), Some(&1));
        assert_eq!(soil_counts.get("botanypots:soil/water"), Some(&1));
        assert_eq!(soil_counts.values().sum::<usize>(), 10);
        assert_eq!(render_opt_ids, vec!["eternal_starlight/cradlewood", "eternal_starlight/jinglestem"]);
    }

    #[test]
    fn render_options_and_upstream_maple_typo_fixes_preserved() {
        let cradlewood = rules::find_by_id("eternal_starlight/cradlewood").unwrap();
        assert_eq!(cradlewood.render.rotation, Some("X_180"));
        assert_eq!(cradlewood.render.offset, None);

        let jinglestem = rules::find_by_id("eternal_starlight/jinglestem").unwrap();
        assert_eq!(jinglestem.render.rotation, None);
        assert_eq!(jinglestem.render.offset, Some([0.0, -0.3, 0.0]));
        assert_eq!(jinglestem.soil_tag, Some("botanypots:soil/water"));

        for maple in ["biomesoplenty/orange_maple", "biomesoplenty/yellow_maple"] {
            let r = rules::find_by_id(maple).unwrap();
            let leaf_pool = r.pools.iter().find(|p| {
                matches!(p, rules::DropPool::Single(items) if items[0].item.ends_with("_leaves"))
            });
            let Some(rules::DropPool::Single(items)) = leaf_pool else {
                panic!("missing leaf pool for {maple}");
            };
            assert_eq!(items[0].tool, rules::ToolRequirement::Shears, "typo not fixed for {maple}");
        }
    }

    #[test]
    fn flexible_lookup_and_active_filtering() {
        let mc = rules::recipes_for_namespace("minecraft");
        assert_eq!(mc.len(), 8);

        let expected = rules::find_by_id("minecraft/oak").unwrap();
        assert_eq!(rules::find_by_block("minecraft:oak_sapling"), Some(expected));
        assert_eq!(rules::find_recipe("minecraft/oak"), Some(expected));
        assert_eq!(rules::find_recipe("botanytrees:minecraft/oak"), Some(expected));
        assert_eq!(rules::find_recipe("minecraft:oak_sapling"), Some(expected));
        assert_eq!(rules::find_recipe("minecraft:minecraft/oak"), Some(expected));
        assert_eq!(rules::find_recipe("minecraft:oak"), Some(expected));
        assert_eq!(rules::find_recipe("oak"), Some(expected));
        assert_eq!(rules::find_recipe("nonexistent"), None);

        let active = rules::active_recipes(|b| b.starts_with("minecraft:"));
        assert_eq!(active.len(), 8);

        let stats = rules::catalog_stats(|b| b.starts_with("minecraft:"));
        assert_eq!(stats.total_recipes, 368);
        assert_eq!(stats.active_recipes, 8);
        assert_eq!(stats.namespaces, 47);
        assert_eq!(stats.custom_soil_recipes, 10);
        assert_eq!(stats.render_option_recipes, 2);
    }

    #[test]
    fn soil_compatibility_mapping() {
        assert!(rules::vanilla_soils_for_tag("botanypots:soil/dirt").contains(&"minecraft:dirt"));
        assert!(rules::vanilla_soils_for_tag("botanypots:soil/nether").contains(&"minecraft:netherrack"));
        assert!(rules::vanilla_soils_for_tag("botanypots:soil/sand").contains(&"minecraft:red_sand"));
        assert!(rules::vanilla_soils_for_tag("botanypots:soil/sand").contains(&"minecraft:suspicious_sand"));
        assert!(rules::vanilla_soils_for_tag("botanypots:soil/sculk").contains(&"minecraft:sculk"));
        assert!(rules::vanilla_soils_for_tag("botanypots:soil/water").contains(&"minecraft:water_bucket"));
        assert!(rules::vanilla_soils_for_tag("botanypots:soil/unknown").is_empty());

        let echo = rules::find_by_id("deeperdarker/echo").unwrap();
        assert_eq!(rules::soil_tag(echo), "botanypots:soil/sculk");
        assert!(rules::is_soil_compatible(echo, "minecraft:sculk"));
        assert!(rules::is_soil_compatible(echo, "minecraft:sculk_catalyst"));
        assert!(!rules::is_soil_compatible(echo, "minecraft:dirt"));

        let oak = rules::find_by_id("minecraft/oak").unwrap();
        assert_eq!(rules::soil_tag(oak), "botanypots:soil/dirt");
        assert!(rules::is_soil_compatible(oak, "minecraft:dirt"));
        assert!(rules::is_soil_compatible(oak, "minecraft:farmland"));
        assert!(!rules::is_soil_compatible(oak, "minecraft:netherrack"));

        let palm = rules::find_by_id("biomeswevegone/palm").unwrap();
        assert!(rules::is_soil_compatible(palm, "minecraft:sand"));
        assert!(rules::is_soil_compatible(palm, "minecraft:suspicious_sand"));
        assert!(!rules::is_soil_compatible(palm, "minecraft:water_bucket"));

        let jingle = rules::find_by_id("eternal_starlight/jinglestem").unwrap();
        assert!(rules::is_soil_compatible(jingle, "minecraft:water_bucket"));
        assert!(!rules::is_soil_compatible(jingle, "minecraft:dirt"));

        let ancient = rules::find_by_id("allthemodium/ancient").unwrap();
        assert!(rules::is_soil_compatible(ancient, "minecraft:netherrack"));
        assert!(!rules::is_soil_compatible(ancient, "minecraft:sand"));
    }

    #[test]
    fn generated_data_files_match_26_4_1_schema_and_catalog() {
        use std::fs;
        use std::path::Path;

        let data_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mod/data/botanytrees");
        assert!(data_root.join("license/license.txt").is_file(), "missing bundled LGPL license");
        assert!(data_root.join("license/notice.txt").is_file(), "missing bundled NOTICE");

        const INSTALLED_NAMESPACES: &[&str] = &[
            "aether",
            "allthemodium",
            "ars_elemental",
            "forbidden_arcanus",
            "herbsandharvest",
            "merrymaking",
            "minecraft",
        ];

        let mut recipe_count = 0usize;
        let mut loot_count = 0usize;

        for r in rules::all_recipes() {
            let recipe_path = data_root.join("recipe").join(format!("{}.json", r.id));
            assert!(
                !recipe_path.exists(),
                "unregistered botanypots:block_derived_crop recipe should be omitted: {}",
                recipe_path.display()
            );
            recipe_count += 1;

            let loot_rel = r.loot_table.strip_prefix("botanytrees:").expect("botanytrees loot ns");
            let loot_path = data_root.join("loot_table").join(format!("{loot_rel}.json"));
            let loot_ns = loot_rel
                .strip_prefix("tree_drops/")
                .expect("tree_drops prefix")
                .split('/')
                .next()
                .expect("loot namespace");
            if !INSTALLED_NAMESPACES.contains(&loot_ns) {
                assert!(
                    !loot_path.exists(),
                    "uninstalled-mod loot table should be omitted: {}",
                    loot_path.display()
                );
                continue;
            }
            let loot_txt = fs::read_to_string(&loot_path)
                .unwrap_or_else(|e| panic!("missing loot {}: {e}", loot_path.display()));
            assert!(!loot_txt.contains("load_conditions"), "leftover load_conditions in loot {}", r.id);
            assert!(!loot_txt.contains("porangeicate"), "unfixed orange typo in {}", r.id);
            assert!(!loot_txt.contains("pyellowicate"), "unfixed yellow typo in {}", r.id);
            assert!(!loot_txt.contains("\"conditions\":"), "unconverted 1.21 conditions in {}", r.id);
            assert!(!loot_txt.contains("\"functions\":"), "unconverted 1.21 functions in {}", r.id);
            assert!(!loot_txt.contains("\"add\": false"), "redundant add:false in set_count of {}", r.id);
            assert!(!loot_txt.contains("\"bonus_rolls\": 0"), "redundant bonus_rolls in {}", r.id);
            let expected_seq = loot_rel.strip_prefix("tree_drops/").expect("tree_drops prefix");
            assert!(
                loot_txt.contains(&format!("\"random_sequence\": \"botanytrees:{expected_seq}\"")),
                "random_sequence mismatch in {}",
                r.id
            );
            if r.namespace == "minecraft" {
                for pool in r.pools {
                    let entries = match *pool {
                        rules::DropPool::Single(e)
                        | rules::DropPool::Alternatives(e)
                        | rules::DropPool::Weighted(e) => e,
                    };
                    for e in entries {
                        assert!(
                            e.item.starts_with("minecraft:"),
                            "vanilla recipe {} references non-vanilla item {}",
                            r.id,
                            e.item
                        );
                    }
                }
            }
            loot_count += 1;
        }

        assert_eq!(recipe_count, 368);
        assert_eq!(loot_count, 25);
    }

    #[test]
    fn all_eight_vanilla_trees_have_complete_drop_profiles() {
        let mc = rules::recipes_for_namespace("minecraft");
        assert_eq!(mc.len(), 8);
        for r in mc {
            assert_eq!(rules::soil_tag(r), "botanypots:soil/dirt");
            let hand = rules::roll_tree_drops(r, rules::ToolContext::none(), 123);
            let shears = rules::roll_tree_drops(r, rules::ToolContext::shears(), 123);
            assert!(
                hand.iter().any(|d| d.item.ends_with("_log")),
                "{} did not drop a log",
                r.id
            );
            assert!(
                !hand.iter().any(|d| d.item.ends_with("_leaves")),
                "{} dropped leaves without shears",
                r.id
            );
            assert!(
                shears.iter().any(|d| d.item.ends_with("_leaves")),
                "{} did not drop leaves with shears",
                r.id
            );
        }
    }

    #[test]
    fn growth_math_handles_multipliers_and_edges() {
        assert_eq!(rules::effective_grow_ticks(2400, 1.0), 2400);
        assert_eq!(rules::effective_grow_ticks(2400, 2.0), 1200);
        assert_eq!(rules::effective_grow_ticks(2400, 0.0), u32::MAX);
        assert_eq!(rules::effective_grow_ticks(2400, f32::NAN), u32::MAX);
        assert!((rules::growth_progress(600, 2400, 1.0) - 0.25).abs() < 1e-6);
        assert_eq!(rules::growth_progress(9999, 2400, 1.0), 1.0);
        assert_eq!(rules::growth_progress(500, 2400, 0.0), 0.0);
        assert!(!rules::is_ready(1199, 2400, 2.0));
        assert!(rules::is_ready(1200, 2400, 2.0));
    }

    #[test]
    fn loot_roller_is_deterministic_and_respects_tools() {
        let oak = rules::find_by_id("minecraft/oak").unwrap();
        let a = rules::roll_tree_drops(oak, rules::ToolContext::shears(), 42);
        let b = rules::roll_tree_drops(oak, rules::ToolContext::shears(), 42);
        assert_eq!(a, b);

        for seed in 0..200 {
            let hand = rules::roll_tree_drops(oak, rules::ToolContext::none(), seed);
            let log = hand.iter().find(|d| d.item == "minecraft:oak_log").expect("always drops log");
            assert!((1..=4).contains(&log.count));
            assert!(!hand.iter().any(|d| d.item == "minecraft:oak_leaves"));

            let sheared = rules::roll_tree_drops(oak, rules::ToolContext::shears(), seed);
            let leaves = sheared.iter().find(|d| d.item == "minecraft:oak_leaves").expect("shears drop leaves");
            assert!((1..=3).contains(&leaves.count));
        }

        // Aether golden oak alternatives pool: silk touch -> golden_oak_log, otherwise skyroot_log.
        let golden = rules::find_by_id("aether/golden_oak").unwrap();
        let silk_drops = rules::roll_tree_drops(golden, rules::ToolContext::silk_touch(), 7);
        assert!(silk_drops.iter().any(|d| d.item == "aether:golden_oak_log"));
        assert!(!silk_drops.iter().any(|d| d.item == "aether:skyroot_log"));

        let bare_drops = rules::roll_tree_drops(golden, rules::ToolContext::none(), 7);
        assert!(bare_drops.iter().any(|d| d.item == "aether:skyroot_log"));
        assert!(!bare_drops.iter().any(|d| d.item == "aether:golden_oak_log"));
    }

    #[test]
    fn loot_roller_drop_rates_and_weighted_mangrove_pool() {
        let oak = rules::find_by_id("minecraft/oak").unwrap();
        let n = 10_000u64;
        let mut saplings = 0u64;
        let mut apples = 0u64;
        for seed in 0..n {
            let drops = rules::roll_tree_drops(oak, rules::ToolContext::none(), seed);
            if drops.iter().any(|d| d.item == "minecraft:oak_sapling") {
                saplings += 1;
            }
            if drops.iter().any(|d| d.item == "minecraft:apple") {
                apples += 1;
            }
        }
        let sapling_rate = saplings as f64 / n as f64;
        let apple_rate = apples as f64 / n as f64;
        assert!((sapling_rate - 0.05).abs() < 0.015, "sapling_rate={sapling_rate}");
        assert!((apple_rate - 0.05).abs() < 0.015, "apple_rate={apple_rate}");

        let mangrove = rules::find_by_id("minecraft/mangrove").unwrap();
        let mut seen_roots = false;
        let mut seen_muddy = false;
        for seed in 0..2_000u64 {
            let drops = rules::roll_tree_drops(mangrove, rules::ToolContext::none(), seed);
            seen_roots |= drops.iter().any(|d| d.item == "minecraft:mangrove_roots");
            seen_muddy |= drops.iter().any(|d| d.item == "minecraft:muddy_mangrove_roots");
            if seen_roots && seen_muddy {
                break;
            }
        }
        assert!(seen_roots, "mangrove_roots never rolled");
        assert!(seen_muddy, "muddy_mangrove_roots never rolled");
    }

    #[test]
    fn tool_parsing_and_formatting_helpers() {
        assert_eq!(rules::ToolContext::parse("hand"), Some(rules::ToolContext::none()));
        assert_eq!(rules::ToolContext::parse("shears"), Some(rules::ToolContext::shears()));
        assert_eq!(rules::ToolContext::parse("silk_touch"), Some(rules::ToolContext::silk_touch()));
        assert_eq!(rules::ToolContext::parse("invalid"), None);

        let stats = rules::catalog_stats(|b| b.starts_with("minecraft:"));
        let status = rules::format_status_line(&stats);
        assert!(status.contains("368 recipes across 47 namespaces (8 active, 10 custom soils, 2 render opts)"));

        let oak = rules::find_by_id("minecraft/oak").unwrap();
        let info = rules::format_tree_info(oak, true);
        assert!(info.contains("minecraft/oak [active]"));
        assert!(info.contains("botanytrees:tree_drops/minecraft/oak"));

        let empty_ns = rules::format_namespace_list("missing", &[]);
        assert!(empty_ns.contains("no recipes"));

        let drops_fmt = rules::format_drops(oak, rules::ToolContext::none(), &[]);
        assert!(drops_fmt.contains("no drops"));
    }
}
