#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::BTreeSet;

    fn set(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn mod_id_and_recipe_ids_follow_upstream_format() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert_eq!(
            UnificationKind::Crush.unified_recipe_id("mekanism:crushing/iron_ore"),
            "ars_unification:crush/mekanism/crushing/iron_ore"
        );
        assert_eq!(
            UnificationKind::Cut.unified_recipe_id("farmersdelight:cutting/oak_log"),
            "ars_unification:cut/farmersdelight/cutting/oak_log"
        );
        assert_eq!(
            UnificationKind::Press.unified_recipe_id("ae2:inscriber/calculation_processor_print"),
            "ars_unification:press/ae2/inscriber/calculation_processor_print"
        );
    }

    #[test]
    fn config_defaults_match_upstream_config_java() {
        let cfg = Config::default();
        assert_eq!(ProcessorKind::ALL.len(), 16);
        assert_eq!(cfg.priority(ProcessorKind::IntegratedDynamicsSqueezer), 120);
        assert_eq!(cfg.priority(ProcessorKind::OccultismCrusher), 115);
        assert_eq!(cfg.priority(ProcessorKind::EnderIoSagMill), 110);
        assert_eq!(cfg.priority(ProcessorKind::OritechPulverizer), 105);
        assert_eq!(cfg.priority(ProcessorKind::MekanismCrusher), 100);
        assert_eq!(cfg.priority(ProcessorKind::ModernIndustrializationMacerator), 90);
        assert_eq!(cfg.priority(ProcessorKind::ImmersiveEngineeringCrusher), 85);
        assert_eq!(cfg.priority(ProcessorKind::ActuallyAdditionsCrusher), 80);
        assert_eq!(cfg.priority(ProcessorKind::Ae2InscriberCrush), 20);
        assert_eq!(cfg.priority(ProcessorKind::OritechFragmentForge), -1);
        assert_eq!(cfg.priority(ProcessorKind::MekanismSawmill), 100);
        assert_eq!(cfg.priority(ProcessorKind::ImmersiveEngineeringSawmill), 80);
        assert_eq!(cfg.priority(ProcessorKind::FarmersDelightCuttingBoard), 60);
        assert_eq!(cfg.priority(ProcessorKind::ModernIndustrializationCuttingMachine), -1);
        assert_eq!(cfg.priority(ProcessorKind::Ae2InscriberCircuitPrinting), 200);
        assert_eq!(cfg.priority(ProcessorKind::ModernIndustrializationCompressor), -1);
        assert_eq!(cfg.occultism_crusher_tier, 1);
        assert!(cfg.integrateddynamics_use_mechanical);
        assert!(cfg.cut_double_processing_amount);
        assert!(cfg.cut_double_chance_outputs);
        assert!(cfg.press_double_processing_amount);
        assert!(cfg.press_double_chance_outputs);
        assert_eq!(cfg.ae2_presses.len(), 8);
        assert!(cfg.ae2_presses.iter().any(|p| p == "ae2:silicon_press"));
        assert!(cfg.ae2_presses.iter().any(|p| p == "appflux:energy_processor_press"));
    }

    #[test]
    fn active_processors_respects_priority_order_disabled_and_neg_gate() {
        let cfg = Config::default();
        let mods_without_neg = set(&["mekanism", "occultism", "ae2", "oritech"]);
        let active = cfg.active_processors(&mods_without_neg);
        // oritech.fragment_forge is -1; ae2 circuit printing requires not_enough_glyphs
        let kinds: Vec<ProcessorKind> = active.iter().map(|(p, _)| *p).collect();
        assert_eq!(
            kinds,
            vec![
                ProcessorKind::OccultismCrusher,
                ProcessorKind::OritechPulverizer,
                ProcessorKind::MekanismCrusher,
                ProcessorKind::MekanismSawmill,
                ProcessorKind::Ae2InscriberCrush,
            ]
        );

        let mods_with_neg = set(&["ae2", "not_enough_glyphs"]);
        let active_neg = cfg.active_processors(&mods_with_neg);
        assert_eq!(active_neg[0], (ProcessorKind::Ae2InscriberCircuitPrinting, 200));
        assert_eq!(active_neg[1], (ProcessorKind::Ae2InscriberCrush, 20));
    }

    #[test]
    fn exception_matcher_is_anchored_and_case_insensitive() {
        let mut cfg = Config::default();
        cfg.exceptions = vec![
            "mekanism:crushing/diamond".to_owned(),
            "enderio:sag_mill/.*".to_owned(),
            "^occultism:crushing/gold|occultism:crushing/silver$".to_owned(),
        ];
        assert!(cfg.is_excluded("MEKANISM:CRUSHING/DIAMOND"));
        assert!(!cfg.is_excluded("mekanism:crushing/diamond_ore"));
        assert!(cfg.is_excluded("enderio:sag_mill/anything_here"));
        assert!(cfg.is_excluded("occultism:crushing/gold"));
        assert!(cfg.is_excluded("occultism:crushing/silver"));
        assert!(!cfg.is_excluded("occultism:crushing/copper"));
    }

    #[test]
    fn occultism_tier_matching_and_multipliers() {
        assert!(occultism_tier_matches(1, -1, -1));
        assert!(occultism_tier_matches(2, 2, 3));
        assert!(!occultism_tier_matches(1, 2, 3));
        assert!(!occultism_tier_matches(4, 2, 3));
        assert!(occultism_tier_matches(4, 3, -1));
        assert!(occultism_tier_matches(1, -1, 2));
        assert_eq!(occultism_tier_multiplier(1), 1.0);
        assert_eq!(occultism_tier_multiplier(2), 2.0);
        assert_eq!(occultism_tier_multiplier(3), 3.0);
        assert_eq!(occultism_tier_multiplier(4), 4.0);
    }

    #[test]
    fn mi_oritech_mekanism_id_and_ae2_filters_match_bytecode() {
        // MI
        assert!(mi_recipe_allowed(true, &[], &[], 1, 1));
        assert!(!mi_recipe_allowed(false, &[], &[], 1, 1));
        assert!(!mi_recipe_allowed(true, &["minecraft:water"], &[], 1, 1));
        assert!(mi_recipe_allowed(true, &["minecraft:water"], &["minecraft:water"], 1, 1));
        assert!(!mi_recipe_allowed(true, &[], &[], 2, 1));
        assert!(!mi_recipe_allowed(true, &[], &[], 1, 2));

        // Oritech
        assert!(oritech_recipe_allowed(true, &[], &[], 1));
        assert!(!oritech_recipe_allowed(false, &[], &[], 1));
        assert!(!oritech_recipe_allowed(true, &["minecraft:lava"], &[], 1));
        assert!(!oritech_recipe_allowed(true, &[], &[], 2));

        // Mekanism & ID
        assert!(mekanism_input_allowed(1, false));
        assert!(!mekanism_input_allowed(2, false));
        assert!(!mekanism_input_allowed(1, true));
        assert!(integrated_dynamics_squeezer_allowed(false, false));
        assert!(!integrated_dynamics_squeezer_allowed(true, false));

        // AE2 crush vs press (matches bytecode: crush ignores processType; press requires INSCRIBE, single top press, empty bottom)
        assert!(ae2_inscriber_crush_allowed(true, true, false));
        assert!(!ae2_inscriber_crush_allowed(false, true, false));
        assert!(!ae2_inscriber_crush_allowed(true, false, false));
        assert!(!ae2_inscriber_crush_allowed(true, true, true));

        let presses: Vec<String> = DEFAULT_AE2_PRESSES.iter().map(|s| (*s).to_owned()).collect();
        assert!(ae2_inscriber_press_allowed(
            true,
            &["ae2:logic_processor_press"],
            true,
            false,
            "ae2:printed_logic_processor",
            &presses,
        ));
        // Reject non-empty bottom slot
        assert!(!ae2_inscriber_press_allowed(
            true,
            &["ae2:logic_processor_press"],
            false,
            false,
            "ae2:printed_logic_processor",
            &presses,
        ));
        // Reject multiple items in top slot
        assert!(!ae2_inscriber_press_allowed(
            true,
            &["ae2:logic_processor_press", "ae2:silicon_press"],
            true,
            false,
            "ae2:printed_logic_processor",
            &presses,
        ));
        // Reject press duplication recipe
        assert!(!ae2_inscriber_press_allowed(
            true,
            &["ae2:logic_processor_press"],
            true,
            false,
            "ae2:logic_processor_press",
            &presses,
        ));
        // Reject unknown press
        assert!(!ae2_inscriber_press_allowed(
            true,
            &["example:custom_press"],
            true,
            false,
            "example:printed",
            &presses,
        ));
        // Reject non-inscribe mode
        assert!(!ae2_inscriber_press_allowed(
            false,
            &["ae2:logic_processor_press"],
            true,
            false,
            "ae2:printed_logic_processor",
            &presses,
        ));
    }

    #[test]
    fn unification_deduplicates_by_priority_and_filters_tag_items() {
        let mut cfg = Config::default();
        cfg.set_occultism_tier(2);
        let loaded = set(&["occultism", "mekanism", "farmersdelight", "ae2", "not_enough_glyphs"]);
        let existing_crush = set(&["minecraft:cobblestone"]);
        let existing_cut = BTreeSet::new();
        let existing_press = BTreeSet::new();

        let mut occ_recipe = SourceRecipe::simple(
            ProcessorKind::OccultismCrusher,
            "occultism:crushing/iron_ore",
            vec!["minecraft:iron_ore", "minecraft:cobblestone"],
            vec![RecipeOutput::fixed("minecraft:raw_iron", 1)],
        );
        occ_recipe.meta.occultism_min_tier = 1;
        occ_recipe.meta.occultism_max_tier = 4;

        // Lower priority duplicate for iron_ore should be skipped; copper_ore should pass.
        let mek_dup = SourceRecipe::simple(
            ProcessorKind::MekanismCrusher,
            "mekanism:crushing/iron_ore",
            vec!["minecraft:iron_ore"],
            vec![RecipeOutput::fixed("mekanism:dust_iron", 2)],
        );
        let mek_unique = SourceRecipe::simple(
            ProcessorKind::MekanismCrusher,
            "mekanism:crushing/copper_ore",
            vec!["minecraft:copper_ore"],
            vec![RecipeOutput::fixed("mekanism:dust_copper", 2)],
        );
        let fd_cut = SourceRecipe::simple(
            ProcessorKind::FarmersDelightCuttingBoard,
            "farmersdelight:cutting/oak_log",
            vec!["minecraft:oak_log"],
            vec![
                RecipeOutput::fixed("minecraft:stripped_oak_log", 1),
                RecipeOutput::chance("farmersdelight:tree_bark", 1, 1.0),
            ],
        );

        let report = unify_recipes(
            &cfg,
            &loaded,
            &existing_crush,
            &existing_cut,
            &existing_press,
            &[mek_dup, occ_recipe, mek_unique, fd_cut],
        );

        assert_eq!(report.recipes.len(), 3);
        assert_eq!(report.skipped_duplicate, 1);

        // Occultism (115) ran first, filtered out cobblestone, and applied tier 2 multiplier (x2).
        let r0 = &report.recipes[0];
        assert_eq!(r0.id, "ars_unification:crush/occultism/crushing/iron_ore");
        assert_eq!(r0.inputs, vec!["minecraft:iron_ore"]);
        assert_eq!(r0.outputs[0].count, 2);

        // Mekanism (100) emitted copper_ore.
        assert_eq!(report.recipes[1].id, "ars_unification:crush/mekanism/crushing/copper_ore");
        // Farmer's Delight emitted cut recipe.
        assert_eq!(report.recipes[2].id, "ars_unification:cut/farmersdelight/cutting/oak_log");
        assert!(report.recipes[2].to_horizon_json().contains(r#""type":"ars_unification:cut""#));
        assert!(!report.recipes[2].to_horizon_json().contains("neoforge:conditions"));
    }

    #[test]
    fn recipe_cache_caches_misses_and_grows_after_16_congested_ticks() {
        let recipes = vec![UnifiedRecipe {
            id: "ars_unification:cut/fd/log".to_owned(),
            source_id: "fd:log".to_owned(),
            processor: ProcessorKind::FarmersDelightCuttingBoard,
            kind: UnificationKind::Cut,
            inputs: vec!["minecraft:oak_log".to_owned()],
            outputs: vec![RecipeOutput::fixed("minecraft:oak_planks", 2)],
            skip_block_place: false,
        }];

        let mut cache = RecipeCache::new(8);
        assert_eq!(cache.lookup("minecraft:oak_log", &recipes), Some(0));
        assert_eq!(cache.lookup("minecraft:oak_log", &recipes), Some(0));
        assert_eq!(cache.hits(), 1);
        assert_eq!(cache.misses(), 1);

        // Miss caching
        assert_eq!(cache.lookup("minecraft:stone", &recipes), None);
        assert_eq!(cache.lookup("minecraft:stone", &recipes), None);
        assert_eq!(cache.hits(), 2);
        assert_eq!(cache.misses(), 2);

        // Simulate 16 consecutive ticks with > 8 additions
        cache.clear();
        for _ in 0..16 {
            for i in 0..10 {
                let _ = cache.lookup(&format!("minecraft:item_{i}"), &recipes);
            }
            cache.end_tick();
        }
        assert_eq!(cache.capacity(), 16);
    }

    #[test]
    fn glyph_formulas_item_collection_and_batch_processing() {
        assert_eq!(glyph_max_items(0.0, 0, false), 4);
        assert_eq!(glyph_max_items(1.0, 2, false), 16);
        assert_eq!(glyph_max_items(1.0, 2, true), 32);
        assert_eq!(glyph_search_radius(2.5), 3.5);

        let mut col = ItemCollection::new();
        assert_eq!(col.add("minecraft:oak_planks", 50), 50);
        assert_eq!(col.add("minecraft:oak_planks", 30), 80);
        let split = col.split_by_max_stack(64);
        assert_eq!(
            split,
            vec![
                ("minecraft:oak_planks".to_owned(), 64),
                ("minecraft:oak_planks".to_owned(), 16),
            ]
        );

        let recipes = vec![
            UnifiedRecipe {
                id: "ars_unification:cut/test/log".to_owned(),
                source_id: "test:log".to_owned(),
                processor: ProcessorKind::FarmersDelightCuttingBoard,
                kind: UnificationKind::Cut,
                inputs: vec!["minecraft:oak_log".to_owned()],
                outputs: vec![RecipeOutput::fixed("minecraft:oak_planks", 4)],
                skip_block_place: false,
            },
            UnifiedRecipe {
                id: "ars_unification:cut/test/chance".to_owned(),
                source_id: "test:chance".to_owned(),
                processor: ProcessorKind::FarmersDelightCuttingBoard,
                kind: UnificationKind::Cut,
                inputs: vec!["minecraft:gravel".to_owned()],
                outputs: vec![RecipeOutput::ranged("minecraft:flint", 1, 0.99, 2)],
                skip_block_place: false,
            },
        ];

        let mut cache = RecipeCache::new(8);
        let mut rng = DeterministicRng::new(42);
        let batch = process_batch(
            &[("minecraft:oak_log", 3), ("minecraft:stone", 5), ("minecraft:oak_log", 10)],
            5,
            &mut cache,
            &recipes,
            false,
            &mut rng,
        );
        assert_eq!(batch.consumed_items, 5);
        assert_eq!(batch.outputs.get("minecraft:oak_planks"), 20);
        assert_eq!(
            batch.remaining_inputs,
            vec![
                ("minecraft:stone".to_owned(), 5),
                ("minecraft:oak_log".to_owned(), 8),
            ]
        );

        // Chance output doubling with Transmutation Focus
        let mut out_normal = ItemCollection::new();
        let mut rng_a = DeterministicRng::new(7);
        recipes[1].roll_outputs(&mut rng_a, false, &mut out_normal);

        let mut out_doubled = ItemCollection::new();
        let mut rng_b = DeterministicRng::new(7);
        recipes[1].roll_outputs(&mut rng_b, true, &mut out_doubled);
        assert_eq!(out_doubled.get("minecraft:flint"), out_normal.get("minecraft:flint") * 2);

        out_normal.clear();
        assert!(out_normal.is_empty());
    }

    #[test]
    fn bytecode_fixes_lubricant_ignore_and_occultism_ignore_multiplier() {
        // MI Cutting Machine ignores modern_industrialization:lubricant fluid input.
        let mut cfg = Config::default();
        cfg.set_priority(ProcessorKind::ModernIndustrializationCuttingMachine, 75);
        cfg.set_occultism_tier(3);
        assert_eq!(
            ProcessorKind::from_key("modern_industrialization.cutting_machine"),
            Some(ProcessorKind::ModernIndustrializationCuttingMachine)
        );
        assert_eq!(
            ProcessorKind::ModernIndustrializationCuttingMachine.key(),
            "modern_industrialization.cutting_machine"
        );
        assert_eq!(UnificationKind::parse("flatten"), Some(UnificationKind::Press));
        assert_eq!(
            ProcessorKind::IntegratedDynamicsSqueezer.source_recipe_type(true),
            "integrateddynamics:mechanical_squeezer"
        );
        assert_eq!(
            ProcessorKind::IntegratedDynamicsSqueezer.source_recipe_type(false),
            "integrateddynamics:squeezer"
        );

        let mut mi_lube = SourceRecipe::simple(
            ProcessorKind::ModernIndustrializationCuttingMachine,
            "modern_industrialization:cutting/iron_rod",
            vec!["minecraft:iron_ingot"],
            vec![RecipeOutput::fixed("modern_industrialization:iron_rod", 2)],
        );
        mi_lube.meta.fluid_inputs = vec!["modern_industrialization:lubricant".to_owned()];
        assert!(source_recipe_allowed(&cfg, &mi_lube));

        // Non-ignored fluid is still rejected.
        let mut mi_water = mi_lube.clone();
        mi_water.meta.fluid_inputs = vec!["minecraft:water".to_owned()];
        assert!(!source_recipe_allowed(&cfg, &mi_water));

        // Occultism ignore_crushing_multiplier skips tier 3x scaling.
        let mut occ_ignored = SourceRecipe::simple(
            ProcessorKind::OccultismCrusher,
            "occultism:crushing/no_mult",
            vec!["minecraft:diamond_ore"],
            vec![RecipeOutput::fixed("minecraft:diamond", 2)],
        );
        occ_ignored.meta.occultism_ignore_multiplier = true;

        let loaded = set(&["modern_industrialization", "occultism"]);
        let report = unify_recipes(
            &cfg,
            &loaded,
            &BTreeSet::new(),
            &BTreeSet::new(),
            &BTreeSet::new(),
            &[mi_lube, mi_water, occ_ignored],
        );
        assert_eq!(report.skipped_filtered, 1);
        assert_eq!(report.recipes.len(), 2);
        let occ_out = report
            .recipes
            .iter()
            .find(|r| r.processor == ProcessorKind::OccultismCrusher)
            .unwrap();
        assert_eq!(occ_out.outputs[0].count, 2);

        let cache = RecipeCache::new(4);
        assert!(cache.is_empty());
        assert_eq!(cache.len(), 0);
        assert_eq!(cache.ticks_above_size(), 0);
    }

    #[test]
    fn recipe_cache_32bit_window_handles_non_consecutive_spikes() {
        let recipes = vec![UnifiedRecipe {
            id: "ars_unification:cut/fd/log".to_owned(),
            source_id: "fd:log".to_owned(),
            processor: ProcessorKind::FarmersDelightCuttingBoard,
            kind: UnificationKind::Cut,
            inputs: vec!["minecraft:oak_log".to_owned()],
            outputs: vec![RecipeOutput::fixed("minecraft:oak_planks", 2)],
            skip_block_place: false,
        }];
        let mut cache = RecipeCache::new(8);
        // 10 congested ticks, 3 quiet ticks, 6 congested ticks = 16 set bits within a 32-tick window.
        for _ in 0..10 {
            for i in 0..9 {
                let _ = cache.lookup(&format!("minecraft:a_{i}"), &recipes);
            }
            cache.end_tick();
        }
        assert_eq!(cache.capacity(), 8);
        for _ in 0..3 {
            cache.end_tick();
        }
        for _ in 0..5 {
            for i in 0..9 {
                let _ = cache.lookup(&format!("minecraft:b_{i}"), &recipes);
            }
            cache.end_tick();
        }
        assert_eq!(cache.capacity(), 8);
        for i in 0..9 {
            let _ = cache.lookup(&format!("minecraft:c_{i}"), &recipes);
        }
        cache.end_tick();
        assert_eq!(cache.capacity(), 16);
    }

    #[test]
    fn edge_cases_tier_clamp_regex_batch_and_kinds() {
        assert_eq!(UnificationKind::parse("crush"), Some(UnificationKind::Crush));
        assert_eq!(UnificationKind::parse("CUT"), Some(UnificationKind::Cut));
        assert_eq!(UnificationKind::parse("press"), Some(UnificationKind::Press));
        assert_eq!(UnificationKind::parse("flatten"), Some(UnificationKind::Press));
        assert_eq!(UnificationKind::parse("smelt"), None);

        let mut cfg = Config::default();
        cfg.set_occultism_tier(99);
        assert_eq!(cfg.occultism_crusher_tier, 4);
        cfg.set_occultism_tier(-5);
        assert_eq!(cfg.occultism_crusher_tier, 1);

        cfg.exceptions = vec![
            r"mekanism:crushing/a\.b".to_owned(),
            "enderio:sag_mill/.+".to_owned(),
        ];
        assert!(cfg.is_excluded("mekanism:crushing/a.b"));
        assert!(!cfg.is_excluded("mekanism:crushing/axb"));
        assert!(cfg.is_excluded("enderio:sag_mill/x"));
        assert!(!cfg.is_excluded("enderio:sag_mill/"));

        let mut col = ItemCollection::new();
        assert_eq!(col.add("minecraft:iron_ingot", 0), 0);
        assert!(col.is_empty());
        assert_eq!(col.add("minecraft:iron_ingot", 3), 3);
        assert_eq!(col.split_by_max_stack(0), vec![("minecraft:iron_ingot".to_owned(), 1); 3]);

        let mut cache = RecipeCache::new(4);
        let mut rng = DeterministicRng::new(1);
        let empty = process_batch(&[("minecraft:oak_log", 2)], 0, &mut cache, &[], false, &mut rng);
        assert_eq!(empty.consumed_items, 0);
        assert_eq!(empty.remaining_inputs, vec![("minecraft:oak_log".to_owned(), 2)]);
        assert!(empty.outputs.is_empty());
    }
}
