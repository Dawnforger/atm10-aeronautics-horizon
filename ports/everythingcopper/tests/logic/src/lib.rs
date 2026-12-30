#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::HashSet;

    #[test]
    fn mod_id_and_catalog_counts_match_jar() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Invalid_ID"));

        let blocks = all_blocks();
        assert_eq!(blocks.len(), 97, "ModBlocks registers exactly 97 blocks");
        let unique: HashSet<&str> = blocks.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(unique.len(), 97, "All block IDs must be unique");
        for b in &blocks {
            assert!(is_valid_id(&b.id), "Invalid block ID: {}", b.id);
            assert!(
                b.family.sound_block().starts_with("minecraft:"),
                "Sound block must be namespaced"
            );
            assert_ne!(b.family.sound_block(), "minecraft:metal");
            assert_ne!(b.family.sound_block(), "minecraft:wood");
        }

        assert_eq!(STANDALONE_ITEMS.len(), 12, "ModItems registers 12 items");
        let item_ids: HashSet<&str> = STANDALONE_ITEMS.iter().map(|i| i.id).collect();
        assert_eq!(item_ids.len(), 12);
        assert_eq!(copper_hopper_ids().len(), 8);
    }

    #[test]
    fn block_id_roundtrip_and_weather_chain() {
        for b in all_blocks() {
            let parsed = parse_block_id(&b.id).expect(&format!("failed to parse {}", b.id));
            assert_eq!(parsed, (b.family, b.state, b.waxed));
            assert_eq!(block_id(parsed.0, parsed.1, parsed.2), b.id);
        }

        assert_eq!(
            next_oxidized_block("everythingcopper:copper_anvil").as_deref(),
            Some("everythingcopper:exposed_copper_anvil")
        );
        assert_eq!(
            next_oxidized_block("everythingcopper:exposed_copper_anvil").as_deref(),
            Some("everythingcopper:weathered_copper_anvil")
        );
        assert_eq!(
            next_oxidized_block("everythingcopper:weathered_copper_anvil").as_deref(),
            Some("everythingcopper:oxidized_copper_anvil")
        );
        assert_eq!(
            next_oxidized_block("everythingcopper:oxidized_copper_anvil"),
            None
        );
        assert_eq!(
            next_oxidized_block("everythingcopper:waxed_copper_anvil"),
            None
        );
        assert_eq!(
            next_oxidized_block("everythingcopper:weathering_station"),
            None
        );
        assert_eq!(
            next_oxidized_block("everythingcopper:chipped_copper_anvil").as_deref(),
            Some("everythingcopper:chipped_exposed_copper_anvil")
        );
        assert_eq!(
            next_oxidized_block("everythingcopper:damaged_weathered_copper_anvil").as_deref(),
            Some("everythingcopper:damaged_oxidized_copper_anvil")
        );
    }

    #[test]
    fn block_wax_scrape_interactions() {
        let wax = interact_copper_block("everythingcopper:copper_lantern", "minecraft:honeycomb")
            .unwrap();
        assert_eq!(wax.next_block, "everythingcopper:waxed_copper_lantern");
        assert_eq!(wax.action, "wax");
        assert!(wax.consumes_item);
        assert!(!wax.damages_tool);

        // Already waxed cannot be waxed again.
        assert!(
            interact_copper_block(
                "everythingcopper:waxed_copper_lantern",
                "minecraft:honeycomb"
            )
            .is_none()
        );

        // Scraping a waxed block removes wax first.
        let unwax = interact_copper_block(
            "everythingcopper:waxed_oxidized_copper_lantern",
            "minecraft:iron_axe",
        )
        .unwrap();
        assert_eq!(unwax.next_block, "everythingcopper:oxidized_copper_lantern");
        assert_eq!(unwax.action, "scrape_wax");
        assert!(unwax.damages_tool);

        // Scraping an unwaxed oxidized block steps back oxidation.
        let scrape = interact_copper_block(
            "everythingcopper:oxidized_copper_lantern",
            "everythingcopper:copper_axe",
        )
        .unwrap();
        assert_eq!(
            scrape.next_block,
            "everythingcopper:weathered_copper_lantern"
        );
        assert_eq!(scrape.action, "scrape_oxidation");

        // Unaffected unwaxed cannot be scraped further.
        assert!(
            interact_copper_block("everythingcopper:copper_lantern", "minecraft:iron_axe").is_none()
        );
    }

    #[test]
    fn block_properties_light_and_random_ticks() {
        assert_eq!(BlockFamily::Lantern.light_level(), 15);
        assert_eq!(BlockFamily::SoulLantern.light_level(), 10);
        assert_eq!(BlockFamily::Bars.light_level(), 0);
        assert_eq!(BlockFamily::Chain.template(), "minecraft:iron_chain");

        let unwaxed_bars = BlockSpec {
            path: "copper_bars".into(),
            id: "everythingcopper:copper_bars".into(),
            family: BlockFamily::Bars,
            state: WeatherState::Unaffected,
            waxed: false,
        };
        assert!(unwaxed_bars.random_ticks());

        let oxidized_bars = BlockSpec {
            state: WeatherState::Oxidized,
            ..unwaxed_bars.clone()
        };
        assert!(!oxidized_bars.random_ticks());

        let waxed_bars = BlockSpec {
            waxed: true,
            ..unwaxed_bars
        };
        assert!(!waxed_bars.random_ticks());
    }

    #[test]
    fn weathering_state_modifiers_match_jar() {
        assert_eq!(WeatherState::Unaffected.button_press_ticks(), 30);
        assert_eq!(WeatherState::Exposed.button_press_ticks(), 35);
        assert_eq!(WeatherState::Weathered.button_press_ticks(), 40);
        assert_eq!(WeatherState::Oxidized.button_press_ticks(), 45);

        assert!((WeatherState::Unaffected.golem_speed_modifier() - 1.1).abs() < 1e-6);
        assert!((WeatherState::Exposed.golem_speed_modifier() - 1.0).abs() < 1e-6);
        assert!((WeatherState::Weathered.golem_speed_modifier() - 0.9).abs() < 1e-6);
        assert!((WeatherState::Oxidized.golem_speed_modifier() - 0.8).abs() < 1e-6);

        assert_eq!(WeatherState::parse("EXPOSED"), Some(WeatherState::Exposed));
        assert_eq!(WeatherState::parse("bogus"), None);
    }

    #[test]
    fn block_weathering_chance_formula() {
        let unaffected_alone = block_weathering_chance(WeatherState::Unaffected, 0, 0);
        assert!((unaffected_alone - 0.75).abs() < 1e-6);

        let exposed_alone = block_weathering_chance(WeatherState::Exposed, 0, 0);
        assert!((exposed_alone - 1.0).abs() < 1e-6);

        // One less-weathered neighbor reduces chance by (1/2)^2 = 0.25.
        let suppressed = block_weathering_chance(WeatherState::Exposed, 1, 0);
        assert!((suppressed - 0.25).abs() < 1e-6);

        assert_eq!(block_weathering_chance(WeatherState::Oxidized, 0, 5), 0.0);
        assert!(should_block_weather(
            WeatherState::Unaffected,
            false,
            0,
            0,
            0.01,
            0.5
        ));
        assert!(!should_block_weather(
            WeatherState::Unaffected,
            true,
            0,
            0,
            0.01,
            0.1
        ));
        assert!(!should_block_weather(
            WeatherState::Unaffected,
            false,
            0,
            0,
            0.1,
            0.1
        ));
    }

    #[test]
    fn item_weathering_and_slots() {
        assert!(should_slot_weather("everythingcopper:copper_helmet", 103, false));
        assert!(should_slot_weather("everythingcopper:copper_boots", 100, false));
        assert!(should_slot_weather("everythingcopper:copper_leggings", 101, false));
        assert!(should_slot_weather("everythingcopper:copper_chestplate", 102, false));
        assert!(!should_slot_weather("everythingcopper:copper_helmet", 36, false));
        assert!(!should_slot_weather("everythingcopper:copper_helmet", 5, true));
        assert!(should_slot_weather("everythingcopper:copper_pickaxe", 0, false));
        assert!(should_slot_weather("everythingcopper:copper_sword", 4, true));
        assert!(!should_slot_weather("everythingcopper:copper_sword", 4, false));
        assert!(!should_slot_weather("everythingcopper:copper_nugget", 0, true));

        let mut st = CopperItemState::default();
        assert!(st.can_age());
        assert!(!st.tick_roll(ITEM_OXIDATION_CHANCE)); // strict <
        assert!(st.tick_roll(ITEM_OXIDATION_CHANCE * 0.5));
        assert_eq!(st.age, WeatherState::Exposed);
        assert!(st.wax());
        assert!(!st.wax());
        assert!(!st.can_age());
        assert!(!st.tick_roll(0.0));
        assert!(st.scrape()); // removes wax
        assert!(!st.waxed);
        assert_eq!(st.age, WeatherState::Exposed);
        assert!(st.scrape()); // steps back age
        assert_eq!(st.age, WeatherState::Unaffected);
        assert!(!st.scrape());
    }

    #[test]
    fn weathering_station_full_cycle() {
        let mut st = WeatheringStationState::new();
        assert!(!st.is_wet());
        assert!(st.set_input("everythingcopper:copper_sword".into(), WeatherState::Unaffected, false));
        assert!(!st.can_process(), "Needs water");

        // Fill tank up to capacity (10 buckets = 10,000 mB).
        for _ in 0..10 {
            assert!(st.insert_water_bucket());
        }
        assert!(!st.insert_water_bucket(), "Tank full at 10,000 mB");
        assert_eq!(st.water_mb, STATION_TANK_CAPACITY_MB);
        assert!(st.is_wet());

        for t in 1..STATION_WORK_TICKS {
            assert!(st.tick().is_none(), "Should not finish at tick {t}");
            assert!(st.is_running);
        }
        let done = st.tick().expect("Finishes on tick 200");
        assert_eq!(done.item_id, "everythingcopper:copper_sword");
        assert_eq!(done.age, WeatherState::Exposed);
        assert_eq!(done.water_consumed_mb, 100);
        assert_eq!(st.water_mb, 9_900);
        assert_eq!(st.take_item().unwrap().1, WeatherState::Exposed);

        // Oxidizable block conversion inside Weathering Station.
        assert!(st.set_input("everythingcopper:copper_bars".into(), WeatherState::Unaffected, false));
        let mut out = None;
        for _ in 0..STATION_WORK_TICKS {
            out = st.tick();
        }
        let out = out.unwrap();
        assert_eq!(out.item_id, "everythingcopper:exposed_copper_bars");
        assert_eq!(st.water_mb, 9_800);

        // Waxed items do not process.
        let _ = st.take_item();
        assert!(st.set_input("everythingcopper:copper_axe".into(), WeatherState::Unaffected, true));
        assert!(!st.can_process());
        assert!(st.tick().is_none());
    }

    #[test]
    fn copper_poisoning_and_golem_rules() {
        assert_eq!(copper_poisoning_damage(0), 2.0);
        assert_eq!(copper_poisoning_damage(1), 4.0);
        assert_eq!(copper_poisoning_damage(2), 8.0);
        assert_eq!(copper_poisoning_damage(3), 16.0);
        assert_eq!(copper_poisoning_damage_type(0), "everythingcopper:copper_poisoning1");
        assert_eq!(copper_poisoning_damage_type(1), "everythingcopper:copper_poisoning2");
        assert_eq!(copper_poisoning_damage_type(2), "everythingcopper:copper_poisoning3");
        assert_eq!(copper_poisoning_damage_type(3), "everythingcopper:copper_poisoning");
        assert_eq!(copper_poisoning_damage_type(7), "everythingcopper:copper_poisoning");

        let all_waxed = match_golem_pattern([
            "minecraft:waxed_copper_block",
            "minecraft:waxed_copper_block",
            "minecraft:waxed_exposed_copper",
            "minecraft:waxed_copper_block",
        ])
        .unwrap();
        assert!(all_waxed.waxed);
        assert_eq!(all_waxed.age, WeatherState::Exposed);

        let mixed = match_golem_pattern([
            "minecraft:copper_block",
            "minecraft:waxed_copper_block",
            "minecraft:waxed_copper_block",
            "minecraft:waxed_copper_block",
        ])
        .unwrap();
        assert!(!mixed.waxed);
        assert_eq!(mixed.age, WeatherState::Unaffected);

        assert!(match_golem_pattern([
            "minecraft:iron_block",
            "minecraft:copper_block",
            "minecraft:copper_block",
            "minecraft:copper_block",
        ])
        .is_none());

        assert_eq!(
            golem_weather_step(GOLEM_WEATHER_INTERVAL_TICKS, 0.001, WeatherState::Unaffected, false),
            Some(WeatherState::Exposed)
        );
        assert_eq!(
            golem_weather_step(GOLEM_WEATHER_INTERVAL_TICKS - 1, 0.001, WeatherState::Unaffected, false),
            None
        );
        assert_eq!(
            golem_weather_step(GOLEM_WEATHER_INTERVAL_TICKS, 0.001, WeatherState::Unaffected, true),
            None
        );
        assert_eq!(
            golem_weather_step(GOLEM_WEATHER_INTERVAL_TICKS, 0.5, WeatherState::Unaffected, false),
            None
        );
    }

    #[test]
    fn inspect_id_reports_valid_and_unknown() {
        let block_msg = inspect_id("everythingcopper:copper_lantern");
        assert!(block_msg.contains("exposed_copper_lantern"));
        assert!(block_msg.contains("waxed_copper_lantern"));

        let item_msg = inspect_id("everythingcopper:copper_pickaxe");
        assert!(item_msg.contains("durability=Some(180)"));

        let miss = inspect_id("minecraft:stone");
        assert!(miss.contains("not an everythingcopper"));
    }

    #[test]
    fn jar_spec_constants_match_decompiled_values() {
        assert_eq!(COMPONENT_OXIDATION_STATE, "everythingcopper:oxidation_state");
        assert_eq!(COMPONENT_WAXED, "everythingcopper:waxed");
        assert_eq!(TOOL_DURABILITY, 180);
        assert!((TOOL_MINING_SPEED - 7.0).abs() < 1e-6);
        assert!((TOOL_ATTACK_DAMAGE_BONUS - 1.8).abs() < 1e-6);
        assert_eq!(TOOL_ENCHANTABILITY, 18);
        assert_eq!(SHEARS_DURABILITY, 200);
        assert_eq!(ARMOR_ENCHANTABILITY, 12);
        assert_eq!(ARMOR_TOUGHNESS, 0.0);
        assert!((ARMOR_KNOCKBACK_RESISTANCE - 0.1).abs() < 1e-6);
        assert_eq!(
            (
                ARMOR_DEFENSE_HELMET,
                ARMOR_DEFENSE_CHESTPLATE,
                ARMOR_DEFENSE_LEGGINGS,
                ARMOR_DEFENSE_BOOTS,
                ARMOR_DEFENSE_BODY
            ),
            (2, 5, 4, 2, 3)
        );
        assert_eq!(
            (
                ARMOR_DURABILITY_HELMET,
                ARMOR_DURABILITY_CHESTPLATE,
                ARMOR_DURABILITY_LEGGINGS,
                ARMOR_DURABILITY_BOOTS
            ),
            (180, 280, 250, 210)
        );
        assert!((GOLEM_WIDTH - 1.4).abs() < 1e-6);
        assert!((GOLEM_HEIGHT - 2.7).abs() < 1e-6);
        assert_eq!(GOLEM_TAG, "everythingcopper:copper_golem");
        assert_eq!(
            (STATION_SLOT_INPUT, STATION_SLOT_FUEL, STATION_SLOT_OUTPUT, STATION_SLOT_COUNT),
            (0, 1, 2, 3)
        );
        assert_eq!(COPPER_POISONING_COLOR, 12_741_452);
        assert_eq!(NUGGET_POISON_AMPLIFIER, 1);
        assert_eq!(NUGGET_POISON_DURATION_TICKS, 1);
        assert_eq!(WeatherState::Oxidized.as_float(), 3.0);
        assert_eq!(BlockFamily::WeatheringStation.hardness(), Some(2.5));
        assert_eq!(BlockFamily::WeatheringStation.requires_tool(), Some(false));
    }

    #[test]
    fn anvil_damage_chain_and_state_name_replace() {
        assert_eq!(
            damage_copper_anvil("everythingcopper:copper_anvil").as_deref(),
            Some("everythingcopper:chipped_copper_anvil")
        );
        assert_eq!(
            damage_copper_anvil("everythingcopper:chipped_exposed_copper_anvil").as_deref(),
            Some("everythingcopper:damaged_exposed_copper_anvil")
        );
        assert_eq!(
            damage_copper_anvil("everythingcopper:waxed_weathered_copper_anvil").as_deref(),
            Some("everythingcopper:waxed_chipped_weathered_copper_anvil")
        );
        assert_eq!(
            damage_copper_anvil("everythingcopper:damaged_oxidized_copper_anvil"),
            None
        );
        assert_eq!(damage_copper_anvil("everythingcopper:copper_lantern"), None);

        assert_eq!(
            replace_block_state_name(
                "everythingcopper:copper_lantern[hanging=true,waterlogged=false]",
                "everythingcopper:exposed_copper_lantern"
            ),
            "everythingcopper:exposed_copper_lantern[hanging=true,waterlogged=false]"
        );
        assert_eq!(
            replace_block_state_name(
                "everythingcopper:copper_chain",
                "everythingcopper:waxed_copper_chain"
            ),
            "everythingcopper:waxed_copper_chain"
        );
    }
}
