#[cfg(test)]
#[allow(dead_code)] // logic crate compiles rules.rs standalone without game glue
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::{BTreeMap, BTreeSet};

    #[test]
    fn mod_id_and_block_catalog_counts() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad Id!"));
        let blocks = all_block_paths();
        assert_eq!(blocks.len(), 140);
        // Every single block path resolves to a valid KitchenRole
        for path in &blocks {
            let full = format!("{MOD_ID}:{path}");
            assert!(kitchen_role(&full).is_some(), "missing role for {full}");
        }
        // Unrelated blocks do not match
        assert_eq!(kitchen_role("minecraft:stone"), None);
        assert_eq!(kitchen_role("other:sink"), None);
    }

    #[test]
    fn dyeing_and_cleaning_roundtrip() {
        assert_eq!(
            recolor_block("cookingforblockheads:sink", "minecraft:red_dye"),
            Some("cookingforblockheads:red_sink".into())
        );
        assert_eq!(
            recolor_block("cookingforblockheads:red_sink", "minecraft:blue_dye"),
            Some("cookingforblockheads:blue_sink".into())
        );
        // Same color is a no-op
        assert_eq!(
            recolor_block("cookingforblockheads:red_sink", "minecraft:red_dye"),
            None
        );
        // Non-dyeable block cannot be dyed
        assert_eq!(
            recolor_block("cookingforblockheads:toaster", "minecraft:red_dye"),
            None
        );
        // Cleaning returns undyed default where one exists
        assert_eq!(
            clean_dyed_item("cookingforblockheads:cyan_cooking_table"),
            Some("cookingforblockheads:cooking_table".into())
        );
        // Fridge has no undyed default
        assert_eq!(clean_dyed_item("cookingforblockheads:red_fridge"), None);
        assert_eq!(clean_dyed_item("cookingforblockheads:sink"), None);
        assert_eq!(clean_dyed_item("minecraft:red_wool"), None);
    }

    #[test]
    fn upgrade_compatibility() {
        assert!(can_install_upgrade(KitchenRole::Oven, "cookingforblockheads:heating_unit"));
        assert!(!can_install_upgrade(KitchenRole::Fridge, "cookingforblockheads:heating_unit"));
        assert!(can_install_upgrade(KitchenRole::Fridge, "cookingforblockheads:ice_unit"));
        assert!(!can_install_upgrade(KitchenRole::Oven, "cookingforblockheads:ice_unit"));
        for role in [
            KitchenRole::Fridge,
            KitchenRole::Counter,
            KitchenRole::Cabinet,
            KitchenRole::FruitBasket,
            KitchenRole::SpiceRack,
        ] {
            assert!(can_install_upgrade(role, "cookingforblockheads:preservation_chamber"));
        }
        assert!(!can_install_upgrade(KitchenRole::Sink, "cookingforblockheads:preservation_chamber"));
    }

    #[test]
    fn kitchen_config_defaults_and_scaling() {
        let cfg = KitchenConfig::default();
        assert!(cfg.cow_jar_enabled);
        assert_eq!(cfg.cow_jar_milk_per_tick, 1);
        assert!((cfg.compressed_cow_jar_milk_multiplier - 9.0).abs() < 1e-6);
        assert!(!cfg.sink_requires_water);
        assert_eq!(cfg.counter_slots(), 27);
        assert_eq!(cfg.oven_cook_ticks(), 200);
        // Coal = 1600 ticks * 0.33 = 528 ticks
        assert_eq!(cfg.scaled_fuel_ticks(1600), 528);
        assert_eq!(cfg.scaled_fuel_ticks(0), 0);

        let large = KitchenConfig {
            large_counters: true,
            oven_cook_time_multiplier: 0.5,
            ..Default::default()
        };
        assert_eq!(large.counter_slots(), 54);
        assert_eq!(large.oven_cook_ticks(), 100);
    }

    #[test]
    fn kitchen_multiblock_bfs_discovers_connected_appliances() {
        let cfg = KitchenConfig::default();
        let mut world = BTreeMap::new();
        world.insert([0, 64, 0], KitchenRole::CookingTable);
        world.insert([1, 64, 0], KitchenRole::Counter);
        world.insert([2, 64, 0], KitchenRole::Oven);
        world.insert([2, 64, 1], KitchenRole::KitchenFloor);
        world.insert([3, 64, 1], KitchenRole::Sink);
        world.insert([3, 64, 2], KitchenRole::Fridge);
        world.insert([3, 65, 2], KitchenRole::Fridge); // double fridge!
        world.insert([1, 65, 0], KitchenRole::Toaster);
        world.insert([0, 65, 0], KitchenRole::CowJar);
        // Disconnected island (should NOT be included)
        world.insert([10, 64, 10], KitchenRole::Cabinet);

        let mb = discover_kitchen([0, 64, 0], &cfg, |p| world.get(&p).copied());
        assert_eq!(mb.blocks.len(), 9);
        assert!(mb.has_cooking_table);
        assert!(mb.has_sink);
        assert!(mb.has_milk_source);
        assert!(mb.has_oven);
        assert!(mb.has_toaster);
        assert!(mb.has_double_fridge);
        assert_eq!(mb.processors, 2);
        assert_eq!(mb.providers, 5); // counter, sink, 2x fridge, cow_jar
        assert_eq!(mb.storage_slots, 27 + 20 + 27 + 27 + 2);
    }

    #[test]
    fn toaster_inserts_ticks_and_pops_at_1200_ticks() {
        let mut t = ToasterState::default();
        assert!(!t.insert("minecraft:stone", true));
        assert!(t.insert("minecraft:bread", true));
        assert!(t.insert("minecraft:bread", true));
        assert!(!t.insert("minecraft:bread", true)); // full (2 slots)
        assert_eq!(t.count(), 2);

        assert!(t.start());
        assert!(!t.start()); // already running
        assert_eq!(t.toast_ticks, TOASTER_TOAST_TICKS);

        for _ in 0..(TOASTER_TOAST_TICKS - 1) {
            assert_eq!(t.tick(true), ToasterEvent::None);
            assert!(t.active);
        }
        assert_eq!(
            t.tick(true),
            ToasterEvent::Popped(vec!["minecraft:bread".into(), "minecraft:bread".into()])
        );
        assert!(!t.active);
        assert!(t.is_empty());
    }

    #[test]
    fn milk_jar_and_cow_jar_mechanics() {
        let cfg = KitchenConfig::default();
        let mut jar = MilkJarState::default();
        assert!(!jar.drain_bucket());
        assert!(jar.fill_bucket());
        assert_eq!(jar.milk_mb, 1_000);
        assert_eq!(jar.buckets(), 1);
        assert!(jar.drain_bucket());
        assert_eq!(jar.milk_mb, 0);

        // Normal cow jar: 1 mB/tick
        assert_eq!(jar.tick_cow_jar(&cfg), 1);
        assert_eq!(jar.milk_mb, 1);

        // Compressed cow jar: 9 mB/tick
        jar.compressed_cow = true;
        assert_eq!(jar.tick_cow_jar(&cfg), 9);
        assert_eq!(jar.milk_mb, 10);

        // Clamps cleanly at 32,000 mB
        jar.milk_mb = MILK_JAR_CAPACITY_MB - 3;
        assert_eq!(jar.tick_cow_jar(&cfg), 3);
        assert_eq!(jar.milk_mb, MILK_JAR_CAPACITY_MB);
        assert!(!jar.fill_bucket());

        // Anvil conversion trigger
        assert!(is_cow_jar_conversion(&cfg, "minecraft:cow", "anvil", "cookingforblockheads:milk_jar"));
        assert!(!is_cow_jar_conversion(&cfg, "minecraft:pig", "anvil", "cookingforblockheads:milk_jar"));
        assert!(!is_cow_jar_conversion(&cfg, "minecraft:cow", "fall", "cookingforblockheads:milk_jar"));
        assert!(!is_cow_jar_conversion(&cfg, "minecraft:cow", "anvil", "minecraft:glass"));
    }

    #[test]
    fn sink_infinite_vs_finite_water() {
        let inf_cfg = KitchenConfig::default();
        let fin_cfg = KitchenConfig { sink_requires_water: true, ..Default::default() };
        let mut sink = SinkState::default();

        assert!(sink.can_drain(&inf_cfg, BUCKET_MB));
        assert!(sink.drain(&inf_cfg, BUCKET_MB));
        assert!(!sink.can_drain(&fin_cfg, BUCKET_MB));
        assert!(!sink.drain(&fin_cfg, BUCKET_MB));

        assert_eq!(sink.fill(2_000), 2_000);
        assert!(sink.drain(&fin_cfg, BUCKET_MB));
        assert_eq!(sink.water_mb, 1_000);
        assert_eq!(sink.fill(100_000), SINK_CAPACITY_MB - 1_000);
    }

    #[test]
    fn oven_parallel_smelting_and_fuel_scaling() {
        let cfg = KitchenConfig::default();
        let mut oven = OvenState::default();
        assert_eq!(oven.insert_input("minecraft:beef", 9), 0);
        assert_eq!(oven.insert_fuel("minecraft:coal", 1), 0);

        // First tick pulls up to 9 items into processing and ignites coal (528 ticks)
        assert!(oven.tick(&cfg).is_empty());
        assert!(oven.is_burning());
        assert_eq!(oven.burn_time_max, 528);
        assert_eq!(oven.processing.iter().filter(|s| s.is_some()).count(), 9);

        // Run through 200 ticks total: all 9 cook in parallel!
        let mut produced = 0;
        for _ in 0..210 {
            for s in oven.tick(&cfg) {
                assert_eq!(s.id, "minecraft:cooked_beef");
                produced += s.count;
            }
        }
        assert_eq!(produced, 9);
        assert_eq!(oven.take_outputs().iter().map(|s| s.count).sum::<u32>(), 9);
    }

    #[test]
    fn oven_heating_unit_powered_smelting() {
        let cfg = KitchenConfig::default();
        let mut oven = OvenState::default();
        assert_eq!(oven.add_energy(500), 0); // rejected without upgrade
        oven.has_power_upgrade = true;
        assert_eq!(oven.add_energy(50_000), OVEN_ENERGY_CAPACITY);
        assert_eq!(oven.insert_input("minecraft:book", 1), 0);

        let mut produced = Vec::new();
        for _ in 0..205 {
            produced.extend(oven.tick(&cfg));
        }
        assert_eq!(produced, vec![Stack::new("cookingforblockheads:recipe_book", 1)]);
        assert_eq!(oven.energy, OVEN_ENERGY_CAPACITY - 200 * OVEN_ENERGY_PER_TICK);
    }

    #[test]
    fn oven_stops_when_power_runs_out() {
        let cfg = KitchenConfig::default();
        let mut oven = OvenState::default();
        oven.has_power_upgrade = true;
        assert_eq!(oven.add_energy(50), 50); // enough for 5 ticks only
        assert_eq!(oven.insert_input("minecraft:beef", 1), 0);

        let mut produced = Vec::new();
        for _ in 0..30 {
            produced.extend(oven.tick(&cfg));
        }
        assert!(produced.is_empty());
        assert_eq!(oven.energy, 0);
        assert!(!oven.is_burning());
    }

    #[test]
    fn recipe_matching_virtual_providers_and_sorting() {
        let mut inv = KitchenInventory::default();
        inv.add("minecraft:wheat", 5);
        inv.add("minecraft:sugar", 2);
        inv.add("minecraft:egg", 1);
        inv.milk_buckets_virtual = 3; // from Milk Jar / Cow Jar!

        let cake = find_recipe("cake").unwrap();
        let bread = find_recipe("bread").unwrap();
        let steak = find_recipe("cooked_beef").unwrap();
        assert!(inv.can_craft(cake));
        assert!(inv.can_craft(bread));
        assert!(!inv.can_craft(steak));

        let craftable = list_recipes(&inv, BookEdition::Recipe, SortMode::Hunger, &BTreeSet::new());
        assert_eq!(craftable[0].id, "minecraft:cake"); // nutrition 14 > bread 5
        assert!(craftable.iter().any(|r| r.id == "minecraft:bread"));

        let all = list_recipes(&inv, BookEdition::NoFilter, SortMode::Name, &BTreeSet::new());
        assert!(all.len() > craftable.len());

        // Atomic craft consumes virtual milk first (no empty bucket remainder) and physical wheat/sugar/egg
        let (out, rem) = inv.consume_for(cake).unwrap();
        assert_eq!(out, Stack::new("minecraft:cake", 1));
        assert!(rem.is_empty());
        assert_eq!(inv.milk_buckets_virtual, 0);
        assert_eq!(inv.available("minecraft:wheat"), 2);
        assert!(!inv.can_craft(bread)); // only 2 wheat left
    }

    #[test]
    fn command_parser() {
        assert_eq!(parse_command("cfb"), Some(CfbCommand::Status));
        assert_eq!(parse_command("/cfb status"), Some(CfbCommand::Status));
        assert_eq!(parse_command("cfb kitchen"), Some(CfbCommand::Kitchen));
        assert_eq!(
            parse_command("cfb recipes all hunger"),
            Some(CfbCommand::Recipes { all: true, sort: SortMode::Hunger })
        );
        assert_eq!(
            parse_command("/cfb craft minecraft:bread"),
            Some(CfbCommand::Craft("minecraft:bread".into()))
        );
        assert_eq!(
            parse_command("/cfb favorite minecraft:cake"),
            Some(CfbCommand::Favorite("minecraft:cake".into()))
        );
        assert_eq!(parse_command("cfb favorites"), Some(CfbCommand::Favorites));
        assert_eq!(parse_command("cfb milk"), Some(CfbCommand::Milk));
        assert_eq!(parse_command("cfb oven"), Some(CfbCommand::Oven));
        assert_eq!(parse_command("cfb nope"), None);
        assert_eq!(parse_command("other status"), None);
    }

    #[test]
    fn favorites_sorting_puts_favorited_recipes_first() {
        let inv = KitchenInventory::default();
        let mut favs = BTreeSet::new();
        favs.insert("minecraft:sugar".to_string());
        favs.insert("minecraft:dried_kelp".to_string());
        let list = list_recipes(&inv, BookEdition::NoFilter, SortMode::Favorites, &favs);
        assert_eq!(list[0].id, "minecraft:dried_kelp");
        assert_eq!(list[1].id, "minecraft:sugar");
    }

    #[test]
    fn toaster_very_toasted_toggle_and_pop_all() {
        assert_eq!(toast_result("cookingforblockheads:toast", true), Some("minecraft:charcoal"));
        assert_eq!(toast_result("cookingforblockheads:toast", false), None);

        let mut t = ToasterState::default();
        assert!(t.insert("cookingforblockheads:toast", true));
        assert!(!t.insert("cookingforblockheads:toast", false));
        assert!(t.start());
        let cancelled = t.pop_all();
        assert_eq!(cancelled, vec!["cookingforblockheads:toast".to_string()]);
        assert!(!t.active);
        assert_eq!(t.toast_ticks, 0);
        assert!(t.is_empty());
    }

    #[test]
    fn oven_lava_bucket_returns_empty_bucket_and_respects_full_output() {
        let cfg = KitchenConfig::default();
        let mut oven = OvenState::default();
        assert_eq!(oven.insert_input("minecraft:potato", 1), 0);
        assert_eq!(oven.insert_fuel("minecraft:lava_bucket", 1), 0);
        assert!(oven.tick(&cfg).is_empty());
        assert_eq!(oven.fuel, Some(Stack::new("minecraft:bucket", 1)));
        assert!(oven.burn_time > 0);

        // Fill all 3 output slots with unrelated items so completion waits cleanly
        oven.output = [
            Some(Stack::new("minecraft:stone", 64)),
            Some(Stack::new("minecraft:stone", 64)),
            Some(Stack::new("minecraft:stone", 64)),
        ];
        for _ in 0..205 {
            assert!(oven.tick(&cfg).is_empty());
        }
        assert!(oven.processing[0].is_some());
        assert_eq!(oven.cook_time[0], cfg.oven_cook_ticks());
        // Free one output slot -> finishes on the very next tick
        oven.output[0] = None;
        assert_eq!(oven.tick(&cfg), vec![Stack::new("minecraft:baked_potato", 1)]);
        assert!(oven.processing[0].is_none());
    }

    #[test]
    fn all_dye_families_recolor_across_all_16_colors() {
        let families = [
            ("cooking_table", true),
            ("counter", true),
            ("cabinet", true),
            ("connector", true),
            ("sink", true),
            ("fridge", false),
            ("oven", false),
            ("kitchen_floor", false),
        ];
        for (base, has_undyed) in families {
            for color in DYE_COLORS {
                let target = format!("{MOD_ID}:{color}_{base}");
                let dye = format!("minecraft:{color}_dye");
                if has_undyed {
                    assert_eq!(recolor_block(&format!("{MOD_ID}:{base}"), &dye), Some(target.clone()));
                    assert_eq!(clean_dyed_item(&target), Some(format!("{MOD_ID}:{base}")));
                } else {
                    assert_eq!(clean_dyed_item(&target), None);
                }
                assert_eq!(recolor_block(&target, &dye), None);
                let other_color = if color == "red" { "blue" } else { "red" };
                assert_eq!(
                    recolor_block(&target, &format!("minecraft:{other_color}_dye")),
                    Some(format!("{MOD_ID}:{other_color}_{base}"))
                );
            }
        }
    }

    #[test]
    fn discover_kitchen_respects_max_multiblock_cap() {
        let cfg = KitchenConfig::default();
        let mb = discover_kitchen([0, 64, 0], &cfg, |[_, y, _]| {
            (y == 64).then_some(KitchenRole::KitchenFloor)
        });
        assert_eq!(mb.blocks.len(), MAX_MULTIBLOCK_BLOCKS);
    }

    #[test]
    fn saturation_sort_and_physical_milk_bucket_remainder() {
        let mut inv = KitchenInventory::default();
        inv.add("minecraft:wheat", 3);
        inv.add("minecraft:sugar", 2);
        inv.add("minecraft:egg", 1);
        inv.add("minecraft:milk_bucket", 3);

        let cake = find_recipe("minecraft:cake").unwrap();
        let (_, rems) = inv.consume_for(cake).unwrap();
        assert_eq!(rems, vec![Stack::new("minecraft:bucket", 3)]);

        let by_sat = list_recipes(&inv, BookEdition::NoFilter, SortMode::Saturation, &BTreeSet::new());
        assert_eq!(by_sat[0].id, "minecraft:golden_carrot");
        let by_name = list_recipes(&inv, BookEdition::NoFilter, SortMode::Name, &BTreeSet::new());
        assert!(by_name.windows(2).all(|w| w[0].display_name <= w[1].display_name));
    }
}
