#[cfg(test)]
#[allow(dead_code)] // Only a subset of rules.rs helpers are exercised directly by the standalone logic crate.
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_registry_lists_are_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BAD ID"));
        assert_eq!(ALL_BLOCKS.len(), 14);
        assert_eq!(ALL_ITEMS.len(), 18);
        for &id in ALL_BLOCKS.iter().chain(ALL_ITEMS.iter()) {
            assert!(id.starts_with("extrastorage:"), "bad prefix: {id}");
            assert!(is_valid_id(id), "invalid id: {id}");
        }
    }

    #[test]
    fn crafter_tier_exact_bytecode_formulas() {
        // speed = 5^ordinal, rows = 3 + 2*ordinal, slots = rows*9
        let expected = [
            (CrafterTier::Iron, 1, 3, 27, "extrastorage:iron_crafter"),
            (CrafterTier::Gold, 5, 5, 45, "extrastorage:gold_crafter"),
            (CrafterTier::Diamond, 25, 7, 63, "extrastorage:diamond_crafter"),
            (CrafterTier::Netherite, 125, 9, 81, "extrastorage:netherite_crafter"),
        ];
        for (tier, speed, rows, slots, bid) in expected {
            assert_eq!(tier.crafting_speed(), speed);
            assert_eq!(tier.rows_of_slots(), rows);
            assert_eq!(tier.pattern_slots(), slots);
            assert_eq!(tier.block_id(), bid);
            assert_eq!(CrafterTier::from_name(bid), Some(tier));
        }

        // getSteps: IRON -> u + speed; others -> u*(speed/5) + speed
        assert_eq!(CrafterTier::Iron.steps(0), 1);
        assert_eq!(CrafterTier::Iron.steps(4), 5);
        assert_eq!(CrafterTier::Gold.steps(0), 5);
        assert_eq!(CrafterTier::Gold.steps(4), 9); // 4*1 + 5
        assert_eq!(CrafterTier::Diamond.steps(0), 25);
        assert_eq!(CrafterTier::Diamond.steps(4), 45); // 4*5 + 25
        assert_eq!(CrafterTier::Netherite.steps(0), 125);
        assert_eq!(CrafterTier::Netherite.steps(4), 225); // 4*25 + 125

        // getTickRate: 10 - u*2
        assert_eq!(CrafterTier::tick_rate(0), 10);
        assert_eq!(CrafterTier::tick_rate(1), 8);
        assert_eq!(CrafterTier::tick_rate(2), 6);
        assert_eq!(CrafterTier::tick_rate(3), 4);
        assert_eq!(CrafterTier::tick_rate(4), 2);
        assert_eq!(CrafterTier::tick_rate(99), 2); // clamped to MAX_SPEED_UPGRADES=4
    }

    #[test]
    fn crafter_config_and_energy_math() {
        let def = CrafterConfig::default();
        assert_eq!(def.base_energy, 15);
        assert!(def.include_pattern_energy);
        assert!(!def.uniformly_distribute_processing);
        assert_eq!(def.energy_usage(10, 4), 29);

        let no_pat = CrafterConfig::new(20, false, true);
        assert_eq!(no_pat.energy_usage(50, 8), 28);
        // Uniformly distribute caps steps to available slots
        assert_eq!(no_pat.effective_steps(CrafterTier::Netherite, 4, Some(9)), 9);
        assert_eq!(no_pat.effective_steps(CrafterTier::Netherite, 4, Some(0)), 1);
        assert_eq!(def.effective_steps(CrafterTier::Netherite, 4, Some(9)), 225);
    }

    #[test]
    fn crafter_state_tick_lock_and_roundtrip() {
        let cfg = CrafterConfig::default();
        let mut c = CrafterState::new(CrafterTier::Gold);
        assert_eq!(c.tick(&cfg, None), 0); // no patterns yet
        assert!(c.add_pattern());
        assert!(c.add_speed_upgrade()); // tick rate = 8, steps = 6
        for _ in 0..7 {
            assert_eq!(c.tick(&cfg, None), 0);
        }
        assert_eq!(c.tick(&cfg, None), 6);
        assert_eq!(c.total_crafts, 6);

        assert!(c.toggle_lock());
        assert!(!c.active);
        for _ in 0..10 {
            assert_eq!(c.tick(&cfg, None), 0);
        }

        c.custom_name = Some("Auto Smelter".into());
        let encoded = c.encode();
        let decoded = CrafterState::decode(&encoded).unwrap();
        assert_eq!(decoded, c);
    }

    #[test]
    fn storage_variants_exact_capacities_and_energy() {
        let items = [
            (ItemStorageVariant::Tier5, 256_000u64, 10u64),
            (ItemStorageVariant::Tier6, 1_024_000, 12),
            (ItemStorageVariant::Tier7, 4_096_000, 14),
            (ItemStorageVariant::Tier8, 16_384_000, 16),
        ];
        for (v, cap, energy) in items {
            assert_eq!(v.capacity(), cap);
            assert_eq!(v.energy_usage(), energy);
            assert_eq!(ItemStorageVariant::from_any_id(v.block_id()), Some(v));
            assert_eq!(ItemStorageVariant::from_any_id(v.disk_id()), Some(v));
            assert_eq!(ItemStorageVariant::from_any_id(v.part_id()), Some(v));
        }

        let fluids = [
            (FluidStorageVariant::Tier5, 16_384u64, 10u64),
            (FluidStorageVariant::Tier6, 65_536, 12),
            (FluidStorageVariant::Tier7, 262_144, 14),
            (FluidStorageVariant::Tier8, 1_048_576, 16),
        ];
        for (v, buckets, energy) in fluids {
            assert_eq!(v.capacity_buckets(), buckets);
            assert_eq!(v.capacity_mb(), buckets * BUCKET_MB);
            assert_eq!(v.energy_usage(), energy);
            assert_eq!(FluidStorageVariant::from_any_id(v.block_id()), Some(v));
            assert_eq!(FluidStorageVariant::from_any_id(v.disk_id()), Some(v));
            assert_eq!(FluidStorageVariant::from_any_id(v.part_id()), Some(v));
        }
    }

    #[test]
    fn storage_cell_insert_extract_upgrade_and_encode() {
        let mut cell = StorageCell::new_item(ItemStorageVariant::Tier5);
        assert_eq!(cell.insert("minecraft:iron_ingot", 200_000), 200_000);
        assert_eq!(cell.insert("minecraft:gold_ingot", 100_000), 56_000);
        assert_eq!(cell.remaining(), 0);
        assert_eq!(cell.occupied_space_label(), "Occupied space: 256000/256000");

        assert_eq!(cell.extract("minecraft:iron_ingot", 50_000), 50_000);
        assert_eq!(cell.used, 206_000);
        assert_eq!(cell.extract("minecraft:emerald", 10), 0);

        let upgraded = cell.upgrade_to(ItemStorageVariant::Tier6.capacity()).unwrap();
        assert_eq!(upgraded.capacity, 1_024_000);
        assert_eq!(upgraded.used, 206_000);
        assert_eq!(upgraded.entries, cell.entries);
        assert!(cell.upgrade_to(1000).is_err());

        let decoded = StorageCell::decode(&upgraded.encode()).unwrap();
        assert_eq!(decoded, upgraded);
    }

    #[test]
    fn cable_bus_18_slot_filter_and_scheduling() {
        let mut imp = CableBusState::new(false);
        for i in 0..ADVANCED_FILTER_SLOTS {
            assert_eq!(imp.toggle_filter(&format!("minecraft:item_{i}")), Ok(true));
        }
        assert!(imp.toggle_filter("minecraft:overflow").is_err());
        assert_eq!(imp.filters.len(), 18);

        // Block mode (default)
        assert!(!imp.matches_filter("minecraft:item_0"));
        assert!(imp.matches_filter("minecraft:diamond"));
        // Allow mode
        imp.filter_mode = FilterMode::Allow;
        assert!(imp.matches_filter("minecraft:item_0"));
        assert!(!imp.matches_filter("minecraft:diamond"));
        // Fuzzy mode strips state suffix
        imp.fuzzy_mode = true;
        assert!(imp.matches_filter("minecraft:item_3[variant=foo]"));
        // Remove toggles cleanly
        assert_eq!(imp.toggle_filter("minecraft:item_0"), Ok(false));
        assert_eq!(imp.filters.len(), 17);

        let decoded = CableBusState::decode(&imp.encode()).unwrap();
        assert_eq!(decoded, imp);

        // Round-robin scheduling
        let mut exp = CableBusState::new(true);
        exp.scheduling_mode = SchedulingMode::RoundRobin;
        exp.toggle_filter("minecraft:a").unwrap();
        exp.toggle_filter("minecraft:b").unwrap();
        exp.toggle_filter("minecraft:c").unwrap();
        assert_eq!(exp.next_export_slot(0), Some("minecraft:a"));
        assert_eq!(exp.next_export_slot(1), Some("minecraft:b"));
        assert_eq!(exp.next_export_slot(2), Some("minecraft:c"));
        assert_eq!(exp.next_export_slot(3), Some("minecraft:a"));
    }

    #[test]
    fn upgrade_recipe_matrix_and_parser() {
        assert_eq!(
            resolve_upgrade_recipe("refinedstorage:64k_storage_disk", "extrastorage:storagepart_256k"),
            Some("extrastorage:disk_256k")
        );
        assert_eq!(
            resolve_upgrade_recipe("extrastorage:disk_256k", "extrastorage:storagepart_1024k"),
            Some("extrastorage:disk_1024k")
        );
        assert_eq!(
            resolve_upgrade_recipe("extrastorage:block_1024k", "extrastorage:storagepart_4096k"),
            Some("extrastorage:block_4096k")
        );
        assert_eq!(
            resolve_upgrade_recipe("refinedstorage:4096b_fluid_storage_block", "extrastorage:storagepart_16384b_fluid"),
            Some("extrastorage:block_16384b_fluid")
        );
        assert_eq!(
            resolve_upgrade_recipe("extrastorage:disk_262144b_fluid", "extrastorage:storagepart_1048576b_fluid"),
            Some("extrastorage:disk_1048576b_fluid")
        );
        assert_eq!(
            resolve_upgrade_recipe("minecraft:cobblestone", "extrastorage:storagepart_256k"),
            None
        );
    }

    #[test]
    fn facing_helpers() {
        assert_eq!(Facing::ALL.len(), 6);
        for f in Facing::ALL {
            assert_eq!(Facing::parse(f.as_str()), Some(f));
            assert_eq!(f.opposite().opposite(), f);
        }
        assert_eq!(Facing::North.offset(), [0, 0, -1]);
        assert_eq!(Facing::Up.offset(), [0, 1, 0]);
    }

    #[test]
    fn parse_upgrade_recipe_json_expands_self_tags() {
        let json = r#"{
          "type": "extrastorage:upgrade_recipe",
          "base_disk": [
            {"item": "refinedstorage:64k_storage_disk"},
            {"tag": "refinedstorage:disks/items/256k"},
            {"tag": "refinedstorage:disks/items/1024k"},
            {"tag": "refinedstorage:disks/items/4096k"}
          ],
          "storage_part": {"item": "extrastorage:storagepart_16384k"},
          "result": {"count": 1, "id": "extrastorage:disk_16384k"}
        }"#;
        let def = parse_upgrade_recipe_json(json).unwrap();
        assert!(def.matches_pair("extrastorage:disk_256k", "extrastorage:storagepart_16384k"));
        assert!(def.matches_pair("extrastorage:disk_1024k", "extrastorage:storagepart_16384k"));
        assert!(def.matches_pair("extrastorage:disk_4096k", "extrastorage:storagepart_16384k"));
        assert!(def.matches_pair("refinedstorage:64k_storage_disk", "extrastorage:storagepart_16384k"));
        assert!(!def.matches_pair("extrastorage:block_256k", "extrastorage:storagepart_16384k"));
        assert_eq!(def.result_id, "extrastorage:disk_16384k");
        assert_eq!(def.result_count, 1);

        assert_eq!(resolve_self_storage_tag("#refinedstorage:parts/items/256k"), Some("extrastorage:storagepart_256k"));
        assert_eq!(resolve_self_storage_tag("refinedstorage:storage_blocks/fluids/65536b"), Some("extrastorage:block_65536b_fluid"));
        assert_eq!(resolve_self_storage_tag("minecraft:planks"), None);
    }

    #[test]
    fn base_storage_part_covers_all_tiers_and_rs_bases() {
        for v in ItemStorageVariant::ALL {
            assert_eq!(base_storage_part(v.disk_id()), Some(v.part_id()));
            assert_eq!(base_storage_part(v.block_id()), Some(v.part_id()));
        }
        for v in FluidStorageVariant::ALL {
            assert_eq!(base_storage_part(v.disk_id()), Some(v.part_id()));
            assert_eq!(base_storage_part(v.block_id()), Some(v.part_id()));
        }
        assert_eq!(base_storage_part("refinedstorage:64k_storage_disk"), Some("refinedstorage:64k_storage_part"));
        assert_eq!(base_storage_part("refinedstorage:4096b_fluid_storage_block"), Some("refinedstorage:4096b_fluid_storage_part"));
        assert_eq!(base_storage_part("minecraft:chest"), None);
    }

    #[test]
    fn edge_cases_and_corrupt_decode_rejection() {
        // Crafter bounds & corrupt decode
        let mut c = CrafterState::new(CrafterTier::Iron);
        for _ in 0..MAX_SPEED_UPGRADES {
            assert!(c.add_speed_upgrade());
        }
        assert!(!c.add_speed_upgrade());
        assert!(c.remove_speed_upgrade());
        assert_eq!(c.speed_upgrades, 3);
        for _ in 0..27 {
            assert!(c.add_pattern());
        }
        assert!(!c.add_pattern());
        assert!(c.remove_pattern());
        assert!(CrafterState::decode("bad|data").is_none());

        // StorageCell exact drain removes empty key & rejects corrupt decode
        let mut cell = StorageCell::new_fluid(FluidStorageVariant::Tier5);
        assert_eq!(cell.insert("minecraft:water", 1_000), 1_000);
        assert_eq!(cell.extract("minecraft:water", 1_000), 1_000);
        assert!(cell.entries.is_empty());
        assert_eq!(cell.used, 0);
        assert!(StorageCell::decode("s0|invalid").is_none());

        // CableBus random scheduling determinism & cursor wrap on remove
        let mut bus = CableBusState::new(true);
        bus.scheduling_mode = SchedulingMode::Random;
        bus.toggle_filter("minecraft:iron_ingot").unwrap();
        bus.toggle_filter("minecraft:gold_ingot").unwrap();
        bus.toggle_filter("minecraft:diamond").unwrap();
        let first_pick = bus.next_export_slot(42).map(str::to_string);
        let second_pick = bus.next_export_slot(42).map(str::to_string);
        assert_eq!(first_pick, second_pick);
        bus.scheduling_mode = SchedulingMode::RoundRobin;
        bus.round_robin_cursor = 2;
        assert_eq!(bus.toggle_filter("minecraft:diamond"), Ok(false));
        assert_eq!(bus.round_robin_cursor, 0);
        assert!(CableBusState::decode("c9|bad").is_none());
    }

    #[test]
    fn command_formatters_cover_all_tiers_and_variants() {
        let cfg = CrafterConfig::default();
        for tier in CrafterTier::ALL {
            let line = format_crafter_info(tier, 4, &cfg);
            assert!(line.contains(tier.block_id()));
            assert!(line.contains(&format!("slots={}", tier.pattern_slots())));
            assert!(line.contains(&format!("steps={}", tier.steps(4))));
        }
        for v in ItemStorageVariant::ALL {
            let line = format_storage_info(StorageKind::Item(v));
            assert!(line.contains(&v.capacity().to_string()));
            assert!(line.contains("items"));
        }
        for v in FluidStorageVariant::ALL {
            let line = format_storage_info(StorageKind::Fluid(v));
            assert!(line.contains(&v.capacity_mb().to_string()));
            assert!(line.contains("mB"));
        }
    }
}
