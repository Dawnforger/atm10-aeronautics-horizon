#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_identifier_validation() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id("merrymaking:present"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Invalid Upper"));
    }

    #[test]
    fn config_defaults_and_toggles() {
        let mut cfg = Config::default();
        assert!(cfg.mob_wear_christmas_armor);
        assert!(cfg.mob_drop_christmas_armor);
        assert!(cfg.christmas_creeper_spawn);
        assert!(cfg.show_all_armors_in_tab);
        assert!(cfg.change_stairs_with_snowfall);
        assert_eq!(cfg.date_override, None);

        assert_eq!(cfg.set_flag("mob_wear_christmas_armor", false), Some(false));
        assert_eq!(cfg.get_flag("mob_wear_christmas_armor"), Some(false));
        assert_eq!(cfg.set_flag("unknown_key", true), None);
        assert_eq!(cfg.get_flag("unknown_key"), None);
    }

    #[test]
    fn all_30_loot_modifiers_present_and_rollable() {
        assert_eq!(LOOT_MODIFIERS.len(), 30);

        // Pig always drops ham when roll < 0.55
        let pig_hit = roll_loot_modifiers("minecraft:entities/pig", || 0.54);
        assert_eq!(pig_hit, vec!["merrymaking:ham"]);
        let pig_miss = roll_loot_modifiers("minecraft:entities/pig", || 0.55);
        assert!(pig_miss.is_empty());

        // Spruce leaves drop tiny_spruce
        let leaves = roll_loot_modifiers("minecraft:blocks/spruce_leaves", || 0.1);
        assert_eq!(leaves, vec!["merrymaking:tiny_spruce"]);

        // Simple dungeon can drop iron template + disc 1 + disc 2 + present (4 modifiers)
        let dungeon = roll_loot_modifiers("minecraft:chests/simple_dungeon", || 0.0);
        assert_eq!(dungeon.len(), 4);
        assert!(dungeon.contains(&"merrymaking:iron_upgrade_smithing_template"));
        assert!(dungeon.contains(&"merrymaking:christmas_music_disc_1"));
        assert!(dungeon.contains(&"merrymaking:christmas_music_disc_2"));
        assert!(dungeon.contains(&"merrymaking:present"));

        // Ancient city drops diamond upgrade template
        let city = roll_loot_modifiers("minecraft:chests/ancient_city", || 0.0);
        assert_eq!(city, vec!["merrymaking:diamond_upgrade_smithing_template"]);
    }

    #[test]
    fn present_drop_table_covers_all_20_slots() {
        let expected: [(&str, u32); 20] = [
            ("minecraft:nether_star", 1),
            ("minecraft:small_dripleaf", 3),
            ("minecraft:heart_of_the_sea", 1),
            ("minecraft:prismarine_crystals", 3),
            ("minecraft:diamond_block", 1),
            ("minecraft:amethyst_shard", 3),
            ("minecraft:pointed_dripstone", 3),
            ("minecraft:golden_apple", 3),
            ("minecraft:diamond", 3),
            ("minecraft:gold_ingot", 3),
            ("minecraft:emerald", 3),
            ("minecraft:iron_ingot", 3),
            ("minecraft:redstone_block", 3),
            ("minecraft:lapis_lazuli", 3),
            ("minecraft:candle", 3),
            ("minecraft:honey_bottle", 3),
            ("merrymaking:fruitcake", 3),
            ("minecraft:nautilus_shell", 3),
            ("minecraft:lightning_rod", 3),
            ("minecraft:ender_eye", 3),
        ];
        for (slot, want) in expected.iter().enumerate() {
            assert_eq!(present_drop(slot, 3), *want, "slot {slot}");
        }
        assert_eq!(present_drop(0, 5), ("minecraft:nether_star", 1));
        assert_eq!(present_drop(2, 4), ("minecraft:heart_of_the_sea", 1));
        assert_eq!(present_drop(4, 3), ("minecraft:diamond_block", 1));
        assert_eq!(present_drop(8, 5), ("minecraft:diamond", 5));
        assert_eq!(present_drop(10, 4), ("minecraft:emerald", 4));
        assert_eq!(present_drop(12, 0), ("minecraft:redstone_block", 1)); // clamped
        assert_eq!(present_drop(16, 9), ("merrymaking:fruitcake", 5)); // clamped
        assert_eq!(present_drop(19, 2), ("minecraft:ender_eye", 2));
        assert_eq!(present_drop(20, 2), present_drop(0, 2)); // modulo wrap

        let mut rng = Rng::new(42);
        for _ in 0..200 {
            let (item, qty) = roll_present_drop(&mut rng);
            assert!(item.contains(':'));
            assert!((1..=4).contains(&qty));
        }
    }

    #[test]
    fn kinara_lights_extinguishes_and_rng_is_deterministic() {
        let mut k = CandelabraState::kinara(0, 0, false);
        assert_eq!(k.light_level(), 0);
        for _ in 0..7 {
            k = k.add_candle().unwrap();
        }
        assert!(k.add_candle().is_none());
        for i in 1..=7 {
            k = k.light_next().unwrap();
            assert_eq!(k.lit_candles, i);
            assert!(k.lit);
            assert!(k.light_level() >= 4 && k.light_level() <= 15);
        }
        assert_eq!(k.light_level(), 15);
        assert!(k.light_next().is_none());
        k = k.extinguish().unwrap();
        assert_eq!(k.light_level(), 0);
        assert!(k.extinguish().is_none());

        let mut a = Rng::new(0x1225);
        let mut b = Rng::new(0x1225);
        for _ in 0..32 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn all_roof_pairs_and_holiday_mobs_valid() {
        assert_eq!(ROOF_TO_SNOWY_STAIRS.len(), 14);
        for (roof, snowy) in ROOF_TO_SNOWY_STAIRS {
            assert!(roof.starts_with("merrymaking:roof_"));
            assert!(snowy.starts_with("merrymaking:snowy_"));
            assert_eq!(snowy_stair_for_roof(roof), Some(*snowy));
        }
        assert_eq!(HOLIDAY_ARMOR_MOBS.len(), 7);
        for mob in HOLIDAY_ARMOR_MOBS {
            assert!(is_holiday_armor_mob(mob));
        }
        let cfg = Config { mob_drop_christmas_armor: false, ..Config::default() };
        let mut rng = Rng::new(99);
        for _ in 0..100 {
            let plan = plan_mob_armor("minecraft:skeleton", &cfg, &mut rng);
            assert_eq!(plan.head_drop_chance, 0.0);
            assert_eq!(plan.chest_drop_chance, 0.0);
        }
    }

    #[test]
    fn christmas_tree_decoration_and_swapping() {
        let base = TreeState::default();
        assert_eq!(tree_light_level(base), 0);

        let r1 = apply_tree_item(base, "merrymaking:tree_lights_white").unwrap();
        assert_eq!(r1.state.lights, 1);
        assert!(r1.state.lit);
        assert_eq!(r1.refund_item, None);
        assert_eq!(tree_light_level(r1.state), 12);

        // Applying same lights again is a no-op
        assert!(apply_tree_item(r1.state, "merrymaking:tree_lights_white").is_none());

        // Swapping to multi lights refunds white lights
        let r2 = apply_tree_item(r1.state, "merrymaking:tree_lights_multi").unwrap();
        assert_eq!(r2.state.lights, 2);
        assert_eq!(r2.refund_item, Some("merrymaking:tree_lights_white"));

        // Ornaments swap refunds previous set
        let r3 = apply_tree_item(r2.state, "merrymaking:ornaments").unwrap();
        assert_eq!(r3.state.deco, 1);
        let r4 = apply_tree_item(r3.state, "merrymaking:ornaments_white").unwrap();
        assert_eq!(r4.state.deco, 2);
        assert_eq!(r4.refund_item, Some("merrymaking:ornaments"));

        // Garland can only be added once
        let r5 = apply_tree_item(r4.state, "merrymaking:tree_garland").unwrap();
        assert!(r5.state.garland);
        assert!(apply_tree_item(r5.state, "merrymaking:tree_garland").is_none());

        // Toppers
        let star = apply_tree_item(r5.state, "merrymaking:star").unwrap();
        assert_eq!(star.place_topper, Some(1));
        let bow = apply_tree_item(r5.state, "merrymaking:bow").unwrap();
        assert_eq!(bow.place_topper, Some(2));
    }

    #[test]
    fn christmas_tree_present_spawning_schedule_and_ring() {
        assert!(should_spawn_presents(12, 25, false));
        assert!(!should_spawn_presents(12, 25, true));
        assert!(!should_spawn_presents(12, 24, false));
        assert!(!should_spawn_presents(1, 1, false));

        let offsets = present_offsets();
        assert_eq!(offsets.len(), 24);
        assert!(!offsets.contains(&[0, 0, 0]));
        assert!(offsets.iter().all(|[x, y, z]| (-2..=2).contains(x) && *y == 0 && (-2..=2).contains(z)));
    }

    #[test]
    fn candelabra_menorah_and_kinara() {
        let mut m = CandelabraState::menorah(0, 0, false);
        assert_eq!(m.light_level(), 0);
        assert!(m.light_next().is_none());
        for _ in 0..9 {
            m = m.add_candle().unwrap();
        }
        assert!(m.add_candle().is_none());
        m = m.light_next().unwrap();
        assert!(m.lit);
        assert_eq!(m.lit_candles, 1);
        assert!(m.light_level() > 0);
        for _ in 0..8 {
            m = m.light_next().unwrap();
        }
        assert_eq!(m.light_level(), 15);
        assert!(m.light_next().is_none());
        m = m.extinguish().unwrap();
        assert!(!m.lit);
        assert_eq!(m.lit_candles, 0);

        let mut k = CandelabraState::kinara(0, 0, false);
        for _ in 0..7 {
            k = k.add_candle().unwrap();
        }
        assert!(k.add_candle().is_none());
    }

    #[test]
    fn dreidel_hits_all_four_faces() {
        let mut rng = Rng::new(12345);
        let mut seen = [false; 4];
        for _ in 0..100 {
            let f = spin_dreidel(&mut rng);
            let idx = match f {
                DreidelFace::Nun => 0,
                DreidelFace::Gimel => 1,
                DreidelFace::Hei => 2,
                DreidelFace::Shin => 3,
            };
            seen[idx] = true;
            assert!(!f.describe().0.is_empty());
        }
        assert!(seen.iter().all(|&b| b));
    }

    #[test]
    fn fireplace_and_mantel_rules() {
        assert_eq!(fireplace_action(false, "minecraft:flint_and_steel"), Some(FireplaceAction::Ignite));
        assert_eq!(fireplace_action(true, "minecraft:flint_and_steel"), None);
        assert_eq!(
            fireplace_action(true, "minecraft:water_bucket"),
            Some(FireplaceAction::Extinguish { return_bucket: true })
        );
        assert_eq!(
            fireplace_action(true, ""),
            Some(FireplaceAction::Extinguish { return_bucket: false })
        );
        assert_eq!(mantel_deco_type_for_item("merrymaking:garland_horizontal"), Some("garland"));
        assert_eq!(mantel_deco_type_for_item("merrymaking:garland_horizontal_lights"), Some("garland_white"));
        assert_eq!(mantel_deco_type_for_item("merrymaking:garland_horizontal_multi"), Some("garland_multi"));
        assert_eq!(mantel_deco_type_for_item("minecraft:stick"), None);
    }

    #[test]
    fn edible_blocks_and_trays() {
        let b0 = eat_cake_or_pie(0);
        assert_eq!((b0.nutrition, b0.next_bites, b0.replacement_block), (8, Some(1), None));
        let b7 = eat_cake_or_pie(7);
        assert_eq!((b7.next_bites, b7.replacement_block), (None, None));

        let d0 = eat_dinner(0);
        assert_eq!(d0.next_bites, Some(1));
        let d6 = eat_dinner(6);
        assert_eq!(d6.replacement_block, Some("merrymaking:quartz_platter"));

        assert_eq!(take_tray_item(true, 0), ("merrymaking:mitten_christmas_cookie", Some(1), None));
        assert_eq!(take_tray_item(true, 7), ("merrymaking:mitten_christmas_cookie", None, Some("merrymaking:empty_tray")));
        assert_eq!(take_tray_item(false, 0), ("minecraft:wheat", Some(1), None));
        assert_eq!(take_tray_item(false, 7), ("minecraft:carrot", None, Some("merrymaking:empty_tray")));
    }

    #[test]
    fn roof_stairs_and_mob_armor_and_creeper_rules() {
        assert_eq!(ROOF_TO_SNOWY_STAIRS.len(), 14);
        assert_eq!(
            snowy_stair_for_roof("merrymaking:roof_spruce_stairs"),
            Some("merrymaking:snowy_spruce_stairs")
        );
        assert_eq!(snowy_stair_for_roof("minecraft:oak_stairs"), None);

        let cfg = Config::default();
        assert!(allow_christmas_creeper_spawn(&cfg, "minecraft:plains"));
        assert!(!allow_christmas_creeper_spawn(&cfg, "minecraft:mushroom_fields"));
        let disabled = Config { christmas_creeper_spawn: false, ..cfg };
        assert!(!allow_christmas_creeper_spawn(&disabled, "minecraft:plains"));

        assert_eq!(christmas_creeper_explosion_radii(3.0, false), (3.0, None));
        assert_eq!(christmas_creeper_explosion_radii(3.0, true), (6.0, Some(9.0)));

        assert!(is_curing_drink("merrymaking:hot_cocoa"));
        assert!(is_curing_drink("merrymaking:egg_nog"));
        assert!(is_curing_drink("merrymaking:peppermint_cocoa"));
        assert!(!is_curing_drink("minecraft:water_bucket"));

        let mut rng = Rng::new(7);
        assert!((0.0..1.0).contains(&rng.next_f32()));
        assert_eq!(
            tree_block_for_stand_item("merrymaking:christmas_tree"),
            Some("merrymaking:christmas_tree_spruce")
        );
        assert_eq!(
            tree_block_for_stand_item("merrymaking:snowy_christmas_tree"),
            Some("merrymaking:christmas_tree_snowy")
        );
        assert_eq!(tree_block_for_stand_item("minecraft:stick"), None);
        assert_eq!(TINY_SPRUCE_STACK.len(), 3);
        let mut saw_head = false;
        let mut saw_chest = false;
        for _ in 0..200 {
            let plan = plan_mob_armor("minecraft:zombie", &cfg, &mut rng);
            if plan.head.is_some() {
                saw_head = true;
                assert!((plan.head_drop_chance - 0.05).abs() < 1e-6);
            }
            if plan.chest.is_some() {
                saw_chest = true;
                assert!((plan.chest_drop_chance - 0.05).abs() < 1e-6);
            }
        }
        assert!(saw_head && saw_chest);
        assert_eq!(plan_mob_armor("minecraft:cow", &cfg, &mut rng), HolidayArmorPlan::default());
        let no_wear = Config { mob_wear_christmas_armor: false, ..cfg };
        assert_eq!(plan_mob_armor("minecraft:zombie", &no_wear, &mut rng), HolidayArmorPlan::default());
    }
}
