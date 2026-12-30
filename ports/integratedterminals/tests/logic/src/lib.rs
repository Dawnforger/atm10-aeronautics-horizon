#[cfg(test)]
#[allow(dead_code)] // Shared rules.rs items used by the main mod crate.
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{
        self, AutoRefillType, CraftingFilter, CraftingJobStatus, GridSlot, GuiScale,
        IngredientEntry, IngredientQuery, NetworkRegistry, NetworkState, RefillSource, SortMode,
        SortOrder, balance_crafting_grid, clear_crafting_grid, compare_entries, config,
        contains_wildcard, display_name_of, flatten_plan, has_recipe_cycle, namespace_of,
    };
    use std::cmp::Ordering;
    use std::collections::BTreeMap;

    #[test]
    fn mod_id_and_constants_match_upstream_config() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id(rules::BLOCK_CHORUS_GLASS));
        assert!(rules::is_valid_id(rules::BLOCK_MENRIL_GLASS));
        assert!(rules::is_valid_id(rules::BLOCK_PART_TERMINAL_STORAGE));
        assert!(rules::is_valid_id(rules::BLOCK_PART_TERMINAL_CRAFTING_JOB));
        assert!(rules::is_valid_id(rules::ITEM_TERMINAL_STORAGE_PORTABLE));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("BadUpper"));

        assert_eq!(config::TERMINAL_STORAGE_PACKET_MAX_INSTANCES, 512);
        assert_eq!(config::TERMINAL_STORAGE_PACKET_MAX_RECIPES, 128);
        assert_eq!(config::TERMINAL_STORAGE_MAX_TREE_PLAN_SIZE, 64);
        assert_eq!(config::TERMINAL_STORAGE_BASE_CONSUMPTION, 2);
        assert_eq!(config::TERMINAL_CRAFTING_BASE_CONSUMPTION, 1);
        assert_eq!(config::GUI_STORAGE_ITEM_INITIAL_QUANTITY, 64);
        assert_eq!(config::GUI_STORAGE_FLUID_INITIAL_QUANTITY, 100_000);
        assert_eq!(config::GUI_STORAGE_ENERGY_INITIAL_QUANTITY, 100_000);
        assert_eq!(config::MENRIL_GLASS_LIGHT_LEVEL, 3);
        assert_eq!(config::ENDER_PARTICLE_INTERVAL_TICKS, 5);
    }

    #[test]
    fn namespace_and_display_name_helpers() {
        assert_eq!(namespace_of("integratedterminals:menril_glass"), "integratedterminals");
        assert_eq!(namespace_of("iron_ingot"), "minecraft");
        assert_eq!(display_name_of("integratedterminals:chorus_glass"), "Chorus Glass");
        assert_eq!(display_name_of("minecraft:ender_eye"), "Ender Eye");
    }

    #[test]
    fn wildcard_matching() {
        assert!(contains_wildcard("iron_ingot", "iron"));
        assert!(contains_wildcard("iron_ingot", "i*t"));
        assert!(contains_wildcard("gold_ingot", "g?ld"));
        assert!(!contains_wildcard("copper_ingot", "g?ld"));
    }

    #[test]
    fn query_parser_supports_mod_tag_tooltip_and_or_not() {
        let mut iron = IngredientEntry::item("minecraft:iron_ingot", 32);
        iron.tags.push("c:ingots".into());
        iron.tooltip.push("Common crafting metal".into());

        let mut menril = IngredientEntry::item("integratedterminals:menril_glass", 8);
        menril.tags.push("c:glass_blocks".into());
        menril.tooltip.push("Illuminating glass".into());

        let mut chorus = IngredientEntry::item("integratedterminals:chorus_glass", 4);
        chorus.tags.push("c:glass_blocks".into());
        chorus.tooltip.push("Passable glass".into());

        assert!(IngredientQuery::parse("").matches(&iron));
        assert!(IngredientQuery::parse("@integratedterminals").matches(&menril));
        assert!(!IngredientQuery::parse("@integratedterminals").matches(&iron));
        assert!(IngredientQuery::parse("#glass_blocks").matches(&chorus));
        assert!(IngredientQuery::parse("$passable").matches(&chorus));
        assert!(!IngredientQuery::parse("$passable").matches(&menril));

        // AND + negation
        let q = IngredientQuery::parse("#glass_blocks -chorus");
        assert!(q.matches(&menril));
        assert!(!q.matches(&chorus));

        // OR
        let q_or = IngredientQuery::parse("iron | chorus");
        assert!(q_or.matches(&iron));
        assert!(q_or.matches(&chorus));
        assert!(!q_or.matches(&menril));
    }

    #[test]
    fn sorters_and_crafting_filters() {
        let a = IngredientEntry::item("minecraft:cobblestone", 128);
        let b = IngredientEntry::item("minecraft:iron_ingot", 16);
        let mut c = IngredientEntry::item("integratedterminals:menril_glass", 0);
        c.craftable = true;

        assert_eq!(
            compare_entries(&a, &b, CraftingFilter::All, SortMode::Quantity, SortOrder::Descending),
            Ordering::Less
        );
        assert_eq!(
            compare_entries(&a, &b, CraftingFilter::All, SortMode::Id, SortOrder::Ascending),
            Ordering::Less
        );
        assert_eq!(
            compare_entries(&b, &a, CraftingFilter::All, SortMode::Name, SortOrder::Descending),
            Ordering::Less
        );
        assert_eq!(
            compare_entries(&c, &a, CraftingFilter::All, SortMode::Quantity, SortOrder::Descending),
            Ordering::Greater
        );
        assert_eq!(
            compare_entries(&c, &a, CraftingFilter::AllCraftableFirst, SortMode::Quantity, SortOrder::Descending),
            Ordering::Less
        );

        assert!(CraftingFilter::Storage.matches(1, false));
        assert!(!CraftingFilter::Storage.matches(0, true));
        assert!(CraftingFilter::Craftable.matches(0, true));
        assert!(!CraftingFilter::Craftable.matches(10, false));
        assert_eq!(CraftingFilter::All.next(), CraftingFilter::AllCraftableFirst);
        assert_eq!(CraftingFilter::Craftable.next(), CraftingFilter::All);
    }

    #[test]
    fn auto_refill_and_gui_scale_cycles() {
        assert_eq!(AutoRefillType::Disabled.sources(), &[]);
        assert_eq!(
            AutoRefillType::StoragePlayer.sources(),
            &[RefillSource::Storage, RefillSource::Player]
        );
        assert_eq!(
            AutoRefillType::PlayerStorage.sources(),
            &[RefillSource::Player, RefillSource::Storage]
        );
        assert_eq!(AutoRefillType::PlayerStorage.next(), AutoRefillType::Disabled);

        assert_eq!(GuiScale::Small.dimensions(10, 12), (5, 9));
        assert_eq!(GuiScale::Medium.dimensions(10, 12), (7, 10));
        assert_eq!(GuiScale::Large.dimensions(10, 12), (9, 11));
        assert_eq!(GuiScale::Height.dimensions(99, 99), (20, 9));
        assert_eq!(GuiScale::Width.dimensions(99, 99), (5, 32));
        assert_eq!(GuiScale::Width.next(), GuiScale::Small);
    }

    #[test]
    fn balance_and_clear_crafting_grid() {
        let mut slots = vec![
            Some(GridSlot { id: "minecraft:oak_planks".into(), count: 10 }),
            Some(GridSlot { id: "minecraft:oak_planks".into(), count: 1 }),
            Some(GridSlot { id: "minecraft:oak_planks".into(), count: 3 }),
            Some(GridSlot { id: "minecraft:stick".into(), count: 5 }),
            None,
        ];
        balance_crafting_grid(&mut slots);
        assert_eq!(slots[0].as_ref().unwrap().count, 5);
        assert_eq!(slots[1].as_ref().unwrap().count, 5);
        assert_eq!(slots[2].as_ref().unwrap().count, 4);
        assert_eq!(slots[3].as_ref().unwrap().count, 5);

        let cleared = clear_crafting_grid(&mut slots);
        assert!(slots.iter().all(Option::is_none));
        assert_eq!(
            cleared,
            vec![
                ("minecraft:oak_planks".into(), 14),
                ("minecraft:stick".into(), 5),
            ]
        );
    }

    #[test]
    fn crafting_job_statuses_match_bytecode_colors_and_priorities() {
        assert_eq!(CraftingJobStatus::Error.rgba(), (250, 0, 0, 150));
        assert!(!CraftingJobStatus::Error.is_valid());
        assert_eq!(CraftingJobStatus::Error.priority(), 5);

        assert_eq!(CraftingJobStatus::Invalid.rgba(), (250, 10, 13, 150));
        assert!(!CraftingJobStatus::Invalid.is_valid());

        assert_eq!(CraftingJobStatus::Crafting.rgba(), (43, 174, 231, 150));
        assert!(CraftingJobStatus::Crafting.is_valid());
        assert_eq!(CraftingJobStatus::Crafting.priority(), 3);

        assert_eq!(CraftingJobStatus::Finished.rgba(), (43, 231, 47, 150));
        assert_eq!(CraftingJobStatus::Finished.priority(), 0);
    }

    #[test]
    fn crafting_plan_cycle_detection_and_flattening() {
        let mut dag = BTreeMap::new();
        dag.insert("a".into(), vec![("b".into(), 2), ("c".into(), 3)]);
        dag.insert("b".into(), vec![("c".into(), 1)]);
        let flat = flatten_plan("a", 4, &dag).unwrap();
        assert_eq!(flat.get("a"), Some(&4));
        assert_eq!(flat.get("b"), Some(&8));
        assert_eq!(flat.get("c"), Some(&20));

        let mut cyc = BTreeMap::new();
        cyc.insert("x".into(), vec!["y".into()]);
        cyc.insert("y".into(), vec!["x".into()]);
        assert!(has_recipe_cycle("x", &cyc));
    }

    #[test]
    fn network_state_accounting_and_job_lifecycle() {
        let mut net = NetworkState::new(1);
        net.storage_terminals = 2;
        net.crafting_terminals = 1;
        net.energy_stored = 1000;
        assert_eq!(net.energy_consumption_per_tick(), 5);

        assert_eq!(net.deposit_item("minecraft:diamond", 10), 10);
        assert_eq!(net.extract_item("minecraft:diamond", 4), 4);
        assert_eq!(net.total_item_count(), 6);
        assert_eq!(net.deposit_fluid("minecraft:water", 1000), 1000);

        let j = net.queue_job("integratedterminals:menril_glass", 2, 20);
        assert_eq!(j, 1);
        let mut finished = Vec::new();
        for _ in 0..5 {
            finished.extend(net.tick(10));
        }
        assert_eq!(finished.len(), 1);
        assert_eq!(finished[0].1, "integratedterminals:menril_glass");
        assert!(net.energy_consumed_total > 0);
        assert!(net.energy_stored < 1000);
    }

    #[test]
    fn registry_allocates_sequential_ids_and_ticks_all() {
        let mut reg = NetworkRegistry::new();
        let a = reg.create_network();
        let b = reg.create_network();
        assert_eq!((a, b), (1, 2));
        assert_eq!(reg.count(), 2);
        reg.get_mut(a).unwrap().storage_terminals = 1;
        reg.get_mut(b).unwrap().crafting_terminals = 3;
        assert_eq!(reg.total_energy_rate(), 5);
    }

    #[test]
    fn crafting_job_dependency_state_machine_and_pct() {
        let mut job = super::rules::CraftingJob {
            id: 1,
            output_id: "minecraft:diamond_pickaxe".into(),
            target_count: 1,
            crafted_count: 0,
            status: CraftingJobStatus::Unstarted,
            progress_ticks: 0,
            duration_ticks: 40,
            dependencies: vec!["minecraft:diamond".into()],
        };
        assert_eq!(job.completion_pct(), 0);
        assert!(!job.tick(20));
        assert_eq!(job.status, CraftingJobStatus::Queueing);
        assert!(!job.tick(20));
        assert_eq!(job.status, CraftingJobStatus::PendingDependencies);
        assert!(!job.tick(20));
        assert_eq!(job.status, CraftingJobStatus::Crafting);
        assert!(!job.tick(20));
        assert_eq!(job.completion_pct(), 50);
        assert!(job.tick(20));
        assert_eq!(job.status, CraftingJobStatus::Finished);
        assert_eq!(job.completion_pct(), 100);
        assert_eq!(job.crafted_count, 1);
    }

    #[test]
    fn flatten_plan_rejects_cycles_and_oversized_trees() {
        let mut cyc = BTreeMap::new();
        cyc.insert("a".into(), vec![("b".into(), 1)]);
        cyc.insert("b".into(), vec![("a".into(), 1)]);
        assert_eq!(flatten_plan("a", 1, &cyc), Err("recursive_recipe"));

        let mut wide = BTreeMap::new();
        wide.insert(
            "root".into(),
            (0..=config::TERMINAL_STORAGE_MAX_TREE_PLAN_SIZE)
                .map(|i| (format!("leaf_{i}"), 1))
                .collect(),
        );
        assert_eq!(flatten_plan("root", 1, &wide), Err("plan_too_large"));
    }

    #[test]
    fn extract_preserves_craftable_and_cancel_job() {
        let mut net = NetworkState::new(1);
        net.deposit_item("minecraft:glass", 4);
        net.items.get_mut("minecraft:glass").unwrap().craftable = true;
        assert_eq!(net.extract_item("minecraft:glass", 10), 4);
        assert!(net.items.contains_key("minecraft:glass"));
        assert_eq!(net.items.get("minecraft:glass").unwrap().quantity, 0);

        net.deposit_item("minecraft:dirt", 3);
        assert_eq!(net.extract_item("minecraft:dirt", 3), 3);
        assert!(!net.items.contains_key("minecraft:dirt"));

        let j1 = net.queue_job("minecraft:glass", 2, 20);
        assert!(net.cancel_job(j1));
        assert!(!net.cancel_job(j1));
        assert!(net.crafting_jobs.is_empty());
    }

    #[test]
    fn parse_cycles_and_query_edge_cases() {
        assert_eq!(SortMode::parse("qty"), Some(SortMode::Quantity));
        assert_eq!(SortMode::Id.next(), SortMode::Name);
        assert_eq!(SortOrder::parse("desc"), Some(SortOrder::Descending));
        assert_eq!(SortOrder::Ascending.flip(), SortOrder::Descending);
        assert_eq!(CraftingFilter::parse("stored"), Some(CraftingFilter::Storage));
        assert_eq!(CraftingFilter::parse("unknown"), None);

        let iron = IngredientEntry::item("minecraft:iron_ingot", 1);
        assert!(IngredientQuery::parse("- @ $ #").matches(&iron));
        assert!(!IngredientQuery::parse("-@minecraft").matches(&iron));
        assert!(IngredientQuery::parse("i??n_*").matches(&iron));
    }
}
