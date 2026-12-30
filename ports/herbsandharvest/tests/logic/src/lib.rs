#[cfg(test)]
#[allow(dead_code)] // Shared module with mod/; host-facing helpers are exercised in mod/ tests.
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
#[allow(dead_code)] // Shared module with mod/; lookup helpers are exercised in mod/ tests.
#[path = "../../../mod/src/catalog.rs"]
mod catalog;

#[cfg(test)]
mod tests {
    use super::{catalog, rules};
    use std::collections::HashSet;

    #[test]
    fn mod_id_and_catalog_counts() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("INVALID"));
        assert_eq!(catalog::TOTAL_BLOCKS, 143);
        assert_eq!(catalog::STANDALONE_ITEMS.len(), 344);
        assert_eq!(catalog::total_items(), 389);
    }

    #[test]
    fn catalog_ids_unique_and_sounds_valid() {
        let mut blocks = HashSet::new();
        let mut items = HashSet::new();
        for b in catalog::BLOCKS {
            assert!(blocks.insert(b.name), "dup block {}", b.name);
            assert!(rules::is_valid_id(b.name));
            assert!(b.sounds.starts_with("minecraft:"));
            assert!(!matches!(
                b.sounds,
                "minecraft:metal" | "minecraft:wood" | "minecraft:wool" | "minecraft:grass"
            ));
            if b.has_item {
                assert!(items.insert(b.name), "dup block item {}", b.name);
            }
        }
        for i in catalog::STANDALONE_ITEMS {
            assert!(items.insert(i.name), "dup item {}", i.name);
            assert!(rules::is_valid_id(i.name));
            assert!((1..=99).contains(&i.max_stack));
        }
        assert_eq!(items.len(), 389);
    }

    #[test]
    fn milk_combination_matrix_matches_upstream() {
        use rules::{CheeseRecipeType as R, MilkType as M};
        assert_eq!(M::None.combine(M::Cow), M::Cow);
        assert_eq!(M::Cow.combine(M::Cow), M::Cow);
        assert_eq!(M::Cow.combine(M::Goat), M::MixCowGoat);
        assert_eq!(M::Goat.combine(M::Cow), M::MixCowGoat);
        assert_eq!(M::Sheep.combine(M::Goat), M::MixSheepGoat);
        assert_eq!(M::Goat.combine(M::Sheep), M::MixSheepGoat);
        assert_eq!(M::Camel.combine(M::Goat), M::MixCamelGoat);
        assert_eq!(M::Goat.combine(M::Camel), M::MixCamelGoat);
        assert_eq!(M::Camel.combine(M::Sheep), M::MixCamelSheep);
        assert_eq!(M::Sheep.combine(M::Camel), M::MixCamelSheep);
        // Unlisted pairs stay as original
        assert_eq!(M::Cow.combine(M::Sheep), M::Cow);
        assert_eq!(M::Cow.combine(M::Camel), M::Cow);

        assert_eq!(M::Cow.recipe(), R::Cheddar);
        assert_eq!(M::Goat.recipe(), R::Chevre);
        assert_eq!(M::Sheep.recipe(), R::Gouda);
        assert_eq!(M::Camel.recipe(), R::Caravane);
        assert_eq!(M::MixCowGoat.recipe(), R::Parmesan);
        assert_eq!(M::MixSheepGoat.recipe(), R::Swiss);
        assert_eq!(M::MixCamelGoat.recipe(), R::Feta);
        assert_eq!(M::MixCamelSheep.recipe(), R::Ricotta);
    }

    #[test]
    fn milk_buckets_map_correctly() {
        use rules::MilkType as M;
        assert_eq!(M::from_bucket_item("minecraft:milk_bucket"), Some(M::Cow));
        assert_eq!(M::from_bucket_item("herbsandharvest:goat_milk_bucket"), Some(M::Goat));
        assert_eq!(M::from_bucket_item("herbsandharvest:sheep_milk_bucket"), Some(M::Sheep));
        assert_eq!(M::from_bucket_item("herbsandharvest:camel_milk_bucket"), Some(M::Camel));
        assert_eq!(M::from_bucket_item("minecraft:water_bucket"), None);
    }

    #[test]
    fn cauldron_cream_cycle() {
        let mut c = rules::CauldronState::with_milk(rules::MilkType::Cow, false);
        assert_eq!(c.stage, rules::CheeseStage::Milk);
        // Unheated never advances
        for _ in 0..300 {
            assert_eq!(c.tick(false), rules::CauldronTickOutcome::Unchanged);
        }
        assert_eq!(c.stage, rules::CheeseStage::Milk);
        // Heated reaches CREAM at exactly MILK_COOK_THRESHOLD (200)
        for _ in 0..(rules::MILK_COOK_THRESHOLD - 1) {
            c.tick(true);
            assert_eq!(c.stage, rules::CheeseStage::Milk);
        }
        c.tick(true);
        assert_eq!(c.stage, rules::CheeseStage::Cream);
        assert_eq!(c.comparator_output(), 8);
        assert_eq!(c.skim_cream(), Some("herbsandharvest:cream_bucket"));
        assert_eq!(c.stage, rules::CheeseStage::Empty);
    }

    #[test]
    fn cauldron_cheese_and_lemon_ricotta_cycles() {
        let mut c = rules::CauldronState::with_milk(rules::MilkType::Cow, true);
        assert!(c.add_milk(rules::MilkType::Goat));
        assert_eq!(c.milk, rules::MilkType::MixCowGoat);
        assert_eq!(c.recipe, rules::CheeseRecipeType::Parmesan);
        assert!(c.apply_rennet());
        assert!(!c.apply_rennet());
        assert_eq!(c.stage, rules::CheeseStage::Curdling);
        // Cooling resets cook time
        for _ in 0..100 {
            c.tick(true);
        }
        c.tick(false);
        assert_eq!(c.cook_time, 0);
        // Reheat for full 400 ticks
        for _ in 0..(rules::CURDLING_COOK_THRESHOLD - 1) {
            c.tick(true);
            assert_eq!(c.stage, rules::CheeseStage::Curdling);
        }
        c.tick(true);
        assert_eq!(c.stage, rules::CheeseStage::Curds);
        assert_eq!(c.comparator_output(), 15);
        assert_eq!(c.apply_salt(), Some("herbsandharvest:raw_parmesan"));
        assert_eq!(c.stage, rules::CheeseStage::Empty);

        // Lemon shortcut for camel + sheep milk -> ricotta
        let mut r = rules::CauldronState::with_milk(rules::MilkType::Camel, true);
        assert!(!r.apply_lemon());
        assert!(r.add_milk(rules::MilkType::Sheep));
        assert_eq!(r.milk, rules::MilkType::MixCamelSheep);
        assert!(r.apply_lemon());
        assert_eq!(r.recipe, rules::CheeseRecipeType::Ricotta);
        for _ in 0..rules::CURDLING_COOK_THRESHOLD {
            r.tick(true);
        }
        assert_eq!(r.apply_salt(), Some("herbsandharvest:ricotta"));
    }

    #[test]
    fn empty_heated_cauldron_reverts_to_vanilla() {
        let mut c = rules::CauldronState::default();
        assert_eq!(c.tick(true), rules::CauldronTickOutcome::RevertToVanilla);
    }

    #[test]
    fn butter_churn_completes_in_200_ticks() {
        let mut ch = rules::ChurnState::default();
        assert!(ch.tick().is_none());
        assert!(ch.add_cream());
        assert!(!ch.add_cream());
        assert!(ch.comparator_output() >= 1);
        for _ in 0..199 {
            assert!(ch.tick().is_none());
        }
        assert_eq!(ch.tick(), Some("herbsandharvest:butter"));
        assert!(!ch.is_churning);
        assert_eq!(ch.comparator_output(), 0);
    }

    #[test]
    fn salt_basin_full_lifecycle() {
        assert!(rules::SaltBasinState::can_dig_from_sand("minecraft:sand", "minecraft:wooden_shovel"));
        assert!(!rules::SaltBasinState::can_dig_from_sand("minecraft:dirt", "minecraft:iron_shovel"));
        assert!(!rules::SaltBasinState::can_dig_from_sand("minecraft:sand", "minecraft:iron_pickaxe"));

        let mut sb = rules::SaltBasinState::default();
        assert_eq!(sb.blockstate_id(), "herbsandharvest:salt_basin[drying=false,stage=3]");
        assert!(sb.fill());
        assert_eq!(sb.blockstate_id(), "herbsandharvest:salt_basin[drying=true,stage=0]");
        assert!(!sb.fill());
        assert!(sb.collect_water());
        assert_eq!(sb.stage, 3);
        // Refill by rain, then evaporate 0 -> 1 -> 2 -> 3 + salt
        assert_eq!(sb.random_tick(true, false), None);
        assert_eq!(sb.stage, 0);
        assert!(sb.drying);
        assert_eq!(sb.random_tick(false, false), None);
        assert_eq!(sb.stage, 1);
        assert_eq!(sb.random_tick(false, false), None);
        assert_eq!(sb.stage, 2);
        assert_eq!(sb.random_tick(false, false), Some("herbsandharvest:salt"));
        assert_eq!(sb.stage, 3);
        assert!(!sb.drying);
    }

    #[test]
    fn cheese_shelf_ages_raw_cheeses() {
        let mut sh = rules::CheeseShelfState::default();
        assert!(!sh.insert_raw("herbsandharvest:chevre")); // soft cheese cannot age
        assert!(sh.insert_raw("herbsandharvest:raw_cheddar"));
        assert!(sh.insert_raw("herbsandharvest:raw_gouda"));
        assert!(!sh.insert_raw("herbsandharvest:raw_swiss")); // full
        assert!(sh.is_processing());
        for _ in 0..(rules::CHEESE_AGE_TICKS - 1) {
            assert!(sh.tick());
            assert!(sh.output[0].is_none());
        }
        assert!(sh.tick());
        assert_eq!(sh.output[0].as_deref(), Some("herbsandharvest:aged_cheddar"));
        assert_eq!(sh.output[1].as_deref(), Some("herbsandharvest:aged_gouda"));
        assert!(!sh.is_processing());
        assert_eq!(sh.take_one().as_deref(), Some("herbsandharvest:aged_cheddar"));
        assert_eq!(sh.take_one().as_deref(), Some("herbsandharvest:aged_gouda"));
        assert!(sh.take_one().is_none());
    }

    #[test]
    fn cheese_wheel_slicing_and_milking_and_crops() {
        let (w, rem) = rules::slice_cheese_wheel(rules::CheeseWheelType::Swiss, 4);
        assert_eq!(w, "herbsandharvest:swiss_wedge");
        assert_eq!(rem, 3);
        assert_eq!(rules::slice_cheese_wheel(rules::CheeseWheelType::Cheddar, 1).1, 0);
        assert!(rules::CheeseWheelType::Ricotta.is_soft());
        assert!(!rules::CheeseWheelType::Parmesan.is_soft());

        assert_eq!(rules::milk_bucket_for_entity("minecraft:sheep"), Some("herbsandharvest:sheep_milk_bucket"));
        assert_eq!(rules::milk_bucket_for_entity("minecraft:goat"), Some("herbsandharvest:goat_milk_bucket"));
        assert_eq!(rules::milk_bucket_for_entity("minecraft:camel"), Some("herbsandharvest:camel_milk_bucket"));
        assert_eq!(rules::milk_bucket_for_entity("minecraft:cow"), None);

        assert!(rules::is_double_tall_crop("herbsandharvest:corn_crop"));
        assert!(rules::is_double_tall_crop("tomato_crop"));
        assert!(!rules::is_double_tall_crop("basil_crop"));
        assert_eq!(rules::advance_crop_age(5, 4), 7);
        assert_eq!(rules::basket_fill_level(99), 8);
        assert!(rules::jar_can_accept(None, 0, "herbsandharvest:salt"));
        assert!(!rules::jar_can_accept(Some("herbsandharvest:salt"), 64, "herbsandharvest:salt"));
        assert!(!rules::jar_can_accept(Some("herbsandharvest:salt"), 1, "herbsandharvest:basil"));
    }

    #[test]
    fn heat_sources_and_tags() {
        assert!(catalog::is_heat_source("minecraft:campfire"));
        assert!(catalog::is_heat_source("minecraft:magma_block"));
        assert!(catalog::is_heat_source("minecraft:fire"));
        assert!(!catalog::is_heat_source("minecraft:dirt"));
        assert!(catalog::is_spice_or_herb("herbsandharvest:fresh_basil"));
        assert!(catalog::is_spice_or_herb("herbsandharvest:salt"));
        assert!(!catalog::is_spice_or_herb("minecraft:cobblestone"));
        assert!(catalog::is_produce("herbsandharvest:tomato"));
        assert!(catalog::is_produce("minecraft:carrot"));
    }

    #[test]
    fn command_parsing_and_lookups() {
        assert_eq!(rules::parse_command("status", None), Some(rules::CommandAction::Status));
        assert_eq!(rules::parse_command("guide", None), Some(rules::CommandAction::Guide));
        assert_eq!(rules::parse_command("starter", None), Some(rules::CommandAction::Starter));
        assert_eq!(
            rules::parse_command("cheese", Some("herbsandharvest:parmesan")),
            Some(rules::CommandAction::CheeseInfo("parmesan".into()))
        );
        assert_eq!(rules::parse_command("unknown", None), None);
        assert!(rules::cheese_info("cheddar").unwrap().contains("aged_cheddar"));
        assert!(rules::cheese_info("ricotta").unwrap().contains("Lemon"));
        assert!(rules::cheese_info("bogus").is_none());
        assert!(rules::guide_lines().len() >= 5);
    }

    #[test]
    fn all_cheese_wheels_and_shelf_comparator_coverage() {
        for &wheel in rules::CheeseWheelType::ALL {
            let (wedge, rem) = rules::slice_cheese_wheel(wheel, 4);
            assert!(wedge.starts_with("herbsandharvest:") && wedge.ends_with("_wedge"));
            assert_eq!(rem, 3);
            let info = rules::cheese_info(wheel.as_str());
            assert!(info.is_some(), "missing cheese_info for {}", wheel.as_str());
        }
        let mut sh = rules::CheeseShelfState::default();
        assert_eq!(sh.comparator_output(), 0);
        sh.input[0] = Some("herbsandharvest:raw_cheddar".into());
        assert_eq!(sh.comparator_output(), 4);
        sh.input[1] = Some("herbsandharvest:raw_swiss".into());
        assert_eq!(sh.comparator_output(), 8);
        sh.output[0] = Some("herbsandharvest:aged_parmesan".into());
        assert_eq!(sh.comparator_output(), 12);
        sh.output[1] = Some("herbsandharvest:aged_gouda".into());
        assert_eq!(sh.comparator_output(), 15);
    }

    #[test]
    fn salt_basin_drip_refill_and_dry_noop() {
        let mut sb = rules::SaltBasinState::default();
        assert_eq!(sb.random_tick(false, false), None);
        assert_eq!(sb.stage, 3);
        assert!(!sb.drying);
        // Water drip above refills dry basin
        assert_eq!(sb.random_tick(false, true), None);
        assert_eq!(sb.stage, 0);
        assert!(sb.drying);
        assert!(sb.collect_water());
        assert_eq!(sb.stage, 3);
        assert!(!sb.drying);
    }
}
