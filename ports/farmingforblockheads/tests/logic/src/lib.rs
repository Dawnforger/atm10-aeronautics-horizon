#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_all_asset_ids_valid() {
        assert!(is_valid_id(MOD_ID));
        for id in [
            BLOCK_MARKET,
            BLOCK_CHICKEN_NEST,
            BLOCK_FEEDING_TROUGH,
            BLOCK_FARMLAND_RICH,
            BLOCK_FARMLAND_HEALTHY,
            BLOCK_FARMLAND_STABLE,
            BLOCK_FARMLAND_RICH_STABLE,
            BLOCK_FARMLAND_HEALTHY_STABLE,
            ITEM_RED_FERTILIZER,
            ITEM_GREEN_FERTILIZER,
            ITEM_YELLOW_FERTILIZER,
        ] {
            assert!(is_valid_id(id), "invalid id: {id}");
        }
        assert!(!is_valid_id(""));
    }

    #[test]
    fn fertilizer_trait_lattice_matches_upstream() {
        // From vanilla farmland
        assert_eq!(apply_fertilizer(BLOCK_VANILLA_FARMLAND, FertilizerType::Healthy), Some(BLOCK_FARMLAND_HEALTHY));
        assert_eq!(apply_fertilizer(BLOCK_VANILLA_FARMLAND, FertilizerType::Rich), Some(BLOCK_FARMLAND_RICH));
        assert_eq!(apply_fertilizer(BLOCK_VANILLA_FARMLAND, FertilizerType::Stable), Some(BLOCK_FARMLAND_STABLE));

        // Stable combines with Healthy and Rich (both orders)
        assert_eq!(apply_fertilizer(BLOCK_FARMLAND_HEALTHY, FertilizerType::Stable), Some(BLOCK_FARMLAND_HEALTHY_STABLE));
        assert_eq!(apply_fertilizer(BLOCK_FARMLAND_STABLE, FertilizerType::Healthy), Some(BLOCK_FARMLAND_HEALTHY_STABLE));
        assert_eq!(apply_fertilizer(BLOCK_FARMLAND_RICH, FertilizerType::Stable), Some(BLOCK_FARMLAND_RICH_STABLE));
        assert_eq!(apply_fertilizer(BLOCK_FARMLAND_STABLE, FertilizerType::Rich), Some(BLOCK_FARMLAND_RICH_STABLE));

        // Healthy + Rich are mutually exclusive
        assert_eq!(apply_fertilizer(BLOCK_FARMLAND_HEALTHY, FertilizerType::Rich), None);
        assert_eq!(apply_fertilizer(BLOCK_FARMLAND_RICH, FertilizerType::Healthy), None);
        assert_eq!(apply_fertilizer(BLOCK_FARMLAND_HEALTHY_STABLE, FertilizerType::Rich), None);
        assert_eq!(apply_fertilizer(BLOCK_FARMLAND_RICH_STABLE, FertilizerType::Healthy), None);

        // Re-applying same trait is a no-op
        assert_eq!(apply_fertilizer(BLOCK_FARMLAND_HEALTHY, FertilizerType::Healthy), None);
        assert_eq!(apply_fertilizer(BLOCK_FARMLAND_RICH_STABLE, FertilizerType::Stable), None);

        // Non-farmland is untouched
        assert_eq!(apply_fertilizer("minecraft:dirt", FertilizerType::Rich), None);
    }

    #[test]
    fn farmland_trait_predicates_consistent() {
        assert!(!is_fertilized_farmland(BLOCK_VANILLA_FARMLAND));
        for b in [
            BLOCK_FARMLAND_RICH,
            BLOCK_FARMLAND_HEALTHY,
            BLOCK_FARMLAND_STABLE,
            BLOCK_FARMLAND_RICH_STABLE,
            BLOCK_FARMLAND_HEALTHY_STABLE,
        ] {
            assert!(is_fertilized_farmland(b));
        }

        assert!(is_healthy_farmland(BLOCK_FARMLAND_HEALTHY));
        assert!(is_healthy_farmland(BLOCK_FARMLAND_HEALTHY_STABLE));
        assert!(!is_healthy_farmland(BLOCK_FARMLAND_RICH));

        assert!(is_rich_farmland(BLOCK_FARMLAND_RICH));
        assert!(is_rich_farmland(BLOCK_FARMLAND_RICH_STABLE));
        assert!(!is_rich_farmland(BLOCK_FARMLAND_HEALTHY));

        assert!(is_stable_farmland(BLOCK_FARMLAND_STABLE));
        assert!(is_stable_farmland(BLOCK_FARMLAND_RICH_STABLE));
        assert!(is_stable_farmland(BLOCK_FARMLAND_HEALTHY_STABLE));
        assert!(!is_stable_farmland(BLOCK_FARMLAND_RICH));
    }

    #[test]
    fn rich_bonus_drop_skips_seeds() {
        assert!(is_probably_seed("minecraft:wheat_seeds"));
        assert!(is_probably_seed("minecraft:melon_seeds"));
        assert!(!is_probably_seed("minecraft:wheat"));
        assert!(!is_probably_seed("minecraft:carrot"));
        assert_eq!(select_rich_bonus_drop(&["minecraft:wheat_seeds", "minecraft:wheat"]), Some(1));
        assert_eq!(select_rich_bonus_drop(&["minecraft:wheat_seeds"]), None);
        assert_eq!(select_rich_bonus_drop(&["minecraft:potato", "minecraft:poisonous_potato"]), Some(0));
    }

    #[test]
    fn chance_and_crop_age_helpers() {
        assert!(!should_trigger_chance(0.0, 0.0));
        assert!(should_trigger_chance(0.999, 1.0));
        assert!(should_trigger_chance(0.25, 0.5));
        assert!(!should_trigger_chance(0.75, 0.5));

        assert_eq!(clamp_moisture(-3), 0);
        assert_eq!(clamp_moisture(5), 5);
        assert_eq!(clamp_moisture(12), 7);

        assert_eq!(vanilla_crop_max_age("minecraft:wheat"), Some(7));
        assert_eq!(vanilla_crop_max_age("minecraft:beetroots"), Some(3));
        assert_eq!(next_crop_age(6, 7), Some(7));
        assert_eq!(next_crop_age(7, 7), None);
    }

    #[test]
    fn single_slot_buffer_insert_and_extract() {
        let mut buf = SingleSlotBuffer::empty();
        assert!(buf.is_empty());
        assert_eq!(buf.insert("minecraft:egg", 16), 16);
        assert_eq!(buf.count, 16);
        // Rejects mismatched item
        assert_eq!(buf.insert("minecraft:wheat", 10), 0);
        // Caps at 64
        assert_eq!(buf.insert("minecraft:egg", 60), 48);
        assert_eq!(buf.count, 64);
        assert_eq!(buf.insert("minecraft:egg", 1), 0);
        // Extract partial and full
        assert_eq!(buf.extract(20), Some(("minecraft:egg".into(), 20)));
        assert_eq!(buf.count, 44);
        assert_eq!(buf.extract(64), Some(("minecraft:egg".into(), 44)));
        assert!(buf.is_empty());
        assert_eq!(buf.extract(1), None);
    }

    #[test]
    fn chicken_nest_and_feeding_trough_rules() {
        assert!(is_egg_item("minecraft:egg"));
        assert!(is_egg_item("minecraft:brown_egg"));
        assert!(is_egg_item("minecraft:blue_egg"));
        assert!(!is_egg_item("minecraft:wheat"));

        let (min, max) = block_aabb([10, 64, -4], DEFAULT_CHICKEN_NEST_RANGE);
        assert_eq!(min, [2.0, 56.0, -12.0]);
        assert_eq!(max, [18.0, 72.0, 4.0]);

        assert!(is_food_for_animal("minecraft:cow", "minecraft:wheat"));
        assert!(is_food_for_animal("minecraft:pig", "minecraft:carrot"));
        assert!(is_food_for_animal("minecraft:chicken", "minecraft:wheat_seeds"));
        assert!(!is_food_for_animal("minecraft:cow", "minecraft:carrot"));

        assert!(can_breed_pair(2, DEFAULT_FEEDING_TROUGH_MAX_ANIMALS, 2, 2));
        assert!(!can_breed_pair(2, DEFAULT_FEEDING_TROUGH_MAX_ANIMALS, 2, 1));
        assert!(!can_breed_pair(24, DEFAULT_FEEDING_TROUGH_MAX_ANIMALS, 2, 64));
        assert!(!can_breed_pair(5, DEFAULT_FEEDING_TROUGH_MAX_ANIMALS, 1, 64));
    }

    #[test]
    fn merchant_helpers_match_upstream() {
        assert_eq!(choose_merchant_spawn_kind(true, true), MerchantSpawnKind::Falling);
        assert_eq!(choose_merchant_spawn_kind(false, true), MerchantSpawnKind::Digging);
        assert_eq!(choose_merchant_spawn_kind(false, false), MerchantSpawnKind::Magic);
        assert_eq!(facing_back_offset("north"), [0, 0, 1]);
        assert_eq!(facing_back_offset("south"), [0, 0, -1]);
        assert_eq!(facing_back_offset("west"), [1, 0, 0]);
        assert_eq!(facing_back_offset("east"), [-1, 0, 0]);
        assert_eq!(pick_merchant_name(0), "Swap-O-Matic");
        assert_eq!(pick_merchant_name(1), "Emerald Muncher");
        assert_eq!(pick_merchant_name(2), "Weathered Salesperson");
        assert_eq!(yaw_to_facing(0.0), "south");
        assert_eq!(yaw_to_facing(90.0), "west");
        assert_eq!(yaw_to_facing(180.0), "north");
        assert_eq!(yaw_to_facing(-90.0), "east");
        assert_eq!(yaw_to_facing(360.0), "south");
    }

    #[test]
    fn currency_and_animal_foods_match_upstream() {
        assert_eq!(ITEM_EMERALD, "minecraft:emerald");
        assert_eq!(ITEM_DIAMOND, "minecraft:diamond");
        for l in MARKET_LISTINGS {
            assert!(
                matches!(l.payment_item(), "minecraft:emerald" | "minecraft:diamond"),
                "unexpected currency {} for {}",
                l.payment_item(),
                l.item
            );
        }
        assert!(is_food_for_animal("minecraft:hoglin", "minecraft:crimson_fungus"));
        assert!(is_food_for_animal("minecraft:strider", "minecraft:warped_fungus"));
        assert!(is_food_for_animal("minecraft:bee", "minecraft:torchflower"));
        assert!(is_any_breeding_food("minecraft:wheat"));
        assert!(is_any_breeding_food("minecraft:crimson_fungus"));
        assert!(!is_any_breeding_food("minecraft:cobblestone"));
        assert!(!is_any_breeding_food("minecraft:diamond_pickaxe"));
        assert!(is_water_block_id("minecraft:water"));
        assert!(!is_water_block_id("minecraft:air"));
    }

    #[test]
    fn market_catalog_complete_and_valid() {
        assert_eq!(MARKET_LISTINGS.len(), 68);
        assert_eq!(MARKET_PRESETS.len(), 11);
        for l in MARKET_LISTINGS {
            assert!(is_valid_id(l.item));
            assert!(find_preset(l.preset_id).is_some(), "missing preset {}", l.preset_id);
        }
        // Default enabled: 4 seeds + 7 saplings + 1 bone_meal = 12
        assert_eq!(filter_listings(None, "", false).len(), 12);
        // All enabled: 68
        assert_eq!(filter_listings(None, "", true).len(), 68);
        // Categories
        assert_eq!(filter_listings(Some(MarketCategory::Flowers), "", true).len(), 12);
        assert_eq!(filter_listings(Some(MarketCategory::Saplings), "", true).len(), 10);
        assert_eq!(filter_listings(Some(MarketCategory::Seeds), "", true).len(), 6);
        assert_eq!(filter_listings(Some(MarketCategory::Other), "", true).len(), 40);
        // Search
        assert_eq!(filter_listings(None, "fertilizer", true).len(), 3);
        assert_eq!(filter_listings(None, "spawn_egg", true).len(), 20);
    }

    #[test]
    fn market_purchase_planner_validates_all_cases() {
        let oak = find_listing("oak_sapling").unwrap();
        let plan = plan_purchase(oak, 3, 5, false).unwrap();
        assert_eq!(plan.payment_item, ITEM_EMERALD);
        assert_eq!(plan.total_cost, 3);
        assert_eq!(plan.output_item, "minecraft:oak_sapling");
        assert_eq!(plan.total_output, 3);

        assert_eq!(plan_purchase(oak, 0, 10, false), Err(PurchaseError::ZeroQuantity));
        assert_eq!(plan_purchase(oak, 300, 1000, false), Err(PurchaseError::QuantityTooLarge));
        assert_eq!(
            plan_purchase(oak, 4, 2, false),
            Err(PurchaseError::InsufficientFunds { needed: 4, have: 2, item: ITEM_EMERALD })
        );

        let cow_egg = find_listing("minecraft:cow_spawn_egg").unwrap();
        assert_eq!(
            plan_purchase(cow_egg, 1, 10, false),
            Err(PurchaseError::DisabledPreset("minecraft:animal_eggs"))
        );
        let egg_plan = plan_purchase(cow_egg, 2, 2, true).unwrap();
        assert_eq!(egg_plan.payment_item, ITEM_DIAMOND);
        assert_eq!(egg_plan.total_cost, 2);

        let fert = find_listing(ITEM_RED_FERTILIZER).unwrap();
        assert!(plan_purchase(fert, 1, 1, false).is_err());
        assert!(plan_purchase(fert, 1, 1, true).is_ok());
    }
}
