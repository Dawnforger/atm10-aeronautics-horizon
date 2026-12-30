#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn backpack_tier_exact_defaults_match_jar() {
        let expected = [
            (BackpackTier::Leather, "sophisticatedbackpacks:backpack", 27, 1, 0.8, 1),
            (BackpackTier::Copper, "sophisticatedbackpacks:copper_backpack", 45, 1, 0.8, 1),
            (BackpackTier::Iron, "sophisticatedbackpacks:iron_backpack", 54, 2, 0.8, 1),
            (BackpackTier::Gold, "sophisticatedbackpacks:gold_backpack", 81, 3, 0.8, 2),
            (BackpackTier::Diamond, "sophisticatedbackpacks:diamond_backpack", 108, 5, 0.8, 2),
            (BackpackTier::Netherite, "sophisticatedbackpacks:netherite_backpack", 120, 7, 1200.0, 3),
        ];
        for (tier, id, slots, up_slots, resist, pages) in expected {
            assert_eq!(tier.id(), id);
            assert_eq!(tier.slots(), slots);
            assert_eq!(tier.upgrade_slots(), up_slots);
            assert_eq!(tier.hardness(), 0.8);
            assert_eq!(tier.explosion_resistance(), resist);
            assert_eq!(tier.page_count(), pages);
            assert_eq!(BackpackTier::from_id(id), Some(tier));
            assert_eq!(BackpackTier::from_id(tier.path()), Some(tier));
        }
        assert!(BackpackTier::Netherite.is_fireproof());
        assert!(!BackpackTier::Diamond.is_fireproof());
        assert_eq!(BackpackTier::Leather.next(), Some(BackpackTier::Copper));
        assert_eq!(BackpackTier::Netherite.next(), None);
    }

    #[test]
    fn page_bounds_cover_all_slots_without_gaps() {
        for tier in BackpackTier::ALL {
            let mut covered = 0;
            for p in 0..tier.page_count() {
                let (start, end, rows) = tier.page_bounds(p).expect("valid page");
                assert_eq!(start, covered);
                assert!(end > start);
                assert!(end - start <= MENU_PAGE_SLOTS);
                assert!((1..=6).contains(&rows));
                covered = end;
            }
            assert_eq!(covered, tier.slots());
            assert!(tier.page_bounds(tier.page_count()).is_none());
        }
        // Netherite: 54 + 54 + 12 (2 rows)
        assert_eq!(BackpackTier::Netherite.page_bounds(2), Some((108, 120, 2)));
    }

    #[test]
    fn upgrade_catalog_and_stack_multipliers_exact() {
        assert!(UPGRADE_SPECS.len() >= 60);
        assert_eq!(find_upgrade("stack_upgrade_starter_tier").unwrap().stack_multiplier, Some(1.5));
        assert_eq!(find_upgrade("stack_upgrade_tier_1").unwrap().stack_multiplier, Some(2.0));
        assert_eq!(find_upgrade("stack_upgrade_tier_2").unwrap().stack_multiplier, Some(4.0));
        assert_eq!(find_upgrade("stack_upgrade_tier_3").unwrap().stack_multiplier, Some(8.0));
        assert_eq!(find_upgrade("stack_upgrade_tier_4").unwrap().stack_multiplier, Some(16.0));
        assert_eq!(find_upgrade("stack_upgrade_omega_tier").unwrap().stack_multiplier, Some(2_147_483_647.0));
        assert_eq!(find_upgrade("stack_downgrade_tier_1").unwrap().stack_multiplier, Some(0.125));
        assert_eq!(find_upgrade("stack_downgrade_tier_2").unwrap().stack_multiplier, Some(0.0625));
        assert_eq!(find_upgrade("stack_downgrade_tier_3").unwrap().stack_multiplier, Some(0.03125));
        assert_eq!(find_upgrade("magnet_upgrade").unwrap().magnet_range, Some(3));
        assert_eq!(find_upgrade("advanced_magnet_upgrade").unwrap().magnet_range, Some(5));
        assert!(!is_installable_upgrade("upgrade_base"));
        assert!(!is_installable_upgrade("stack_upgrade_tier_1_to_tier_2_conversion"));
        assert!(is_installable_upgrade("sophisticatedbackpacks:magnet_upgrade"));
    }

    #[test]
    fn install_toggle_remove_and_slot_limit() {
        let mut meta = BackpackMeta::default();
        assert_eq!(meta.install_upgrade(BackpackTier::Leather, "magnet_upgrade"), Ok(0));
        assert_eq!(
            meta.install_upgrade(BackpackTier::Leather, "void_upgrade"),
            Err(UpgradeError::SlotsFull { max: 1 })
        );
        assert_eq!(meta.magnet_range(), Some(3));
        assert_eq!(meta.toggle_upgrade(0), Ok(false));
        assert_eq!(meta.magnet_range(), None);
        assert_eq!(meta.toggle_upgrade(0), Ok(true));
        assert_eq!(meta.magnet_range(), Some(3));
        let removed = meta.remove_upgrade(0).unwrap();
        assert_eq!(removed.path, "magnet_upgrade");
        assert!(meta.upgrades.is_empty());
    }

    #[test]
    fn stack_multiplier_and_tank_battery_formulas() {
        let mut meta = BackpackMeta::default();
        assert_eq!(meta.effective_slot_limit(64), 64);
        meta.install_upgrade(BackpackTier::Netherite, "stack_upgrade_tier_2").unwrap(); // 4x
        assert_eq!(meta.effective_slot_limit(64), 256);
        assert_eq!(meta.effective_slot_limit(16), 64);
        meta.install_upgrade(BackpackTier::Netherite, "stack_upgrade_tier_1").unwrap(); // 8x total
        assert_eq!(meta.effective_slot_limit(64), 512);
        meta.install_upgrade(BackpackTier::Netherite, "tank_upgrade").unwrap();
        meta.install_upgrade(BackpackTier::Netherite, "battery_upgrade").unwrap();
        // Leather has 3 rows; Iron has 6 rows -> 4000 * 6 * (8 * 5) = 960_000 mB
        assert_eq!(meta.tank_capacity_mb(BackpackTier::Iron), 960_000);
        // 10000 * 6 * (8 * 5) = 2_400_000 FE
        assert_eq!(meta.battery_capacity_fe(BackpackTier::Iron), 2_400_000);
        // Omega caps safely at i32::MAX
        meta.install_upgrade(BackpackTier::Netherite, "stack_upgrade_omega_tier").unwrap();
        assert_eq!(meta.effective_slot_limit(64), i32::MAX as u32);
    }

    #[test]
    fn stack_downgrade_scales_below_64_min_1() {
        let mut meta = BackpackMeta::default();
        meta.install_upgrade(BackpackTier::Iron, "stack_downgrade_tier_1").unwrap();
        assert_eq!(meta.effective_slot_limit(64), 8);
        meta.install_upgrade(BackpackTier::Iron, "stack_downgrade_tier_3").unwrap();
        assert_eq!(meta.effective_slot_limit(16), 1);
    }

    #[test]
    fn nesting_blocked_without_inception_upgrade() {
        let mut meta = BackpackMeta::default();
        assert!(meta.can_insert_item("minecraft:cobblestone"));
        assert!(!meta.can_insert_item("sophisticatedbackpacks:backpack"));
        assert!(!meta.can_insert_item("sophisticatedbackpacks:netherite_backpack"));
        meta.install_upgrade(BackpackTier::Gold, "inception_upgrade").unwrap();
        assert!(meta.can_insert_item("sophisticatedbackpacks:netherite_backpack"));
    }

    #[test]
    fn filters_void_safety_and_feeding_selection() {
        let mut meta = BackpackMeta::default();
        meta.install_upgrade(BackpackTier::Gold, "void_upgrade").unwrap();
        // Empty allow-list on void upgrade MUST NOT void everything!
        assert!(!meta.should_void("minecraft:diamond"));
        assert_eq!(
            meta.toggle_filter_item("cobblestone"),
            Ok(("void_upgrade".to_string(), true))
        );
        assert!(meta.should_void("minecraft:cobblestone"));
        assert!(!meta.should_void("minecraft:diamond"));
        // Remove cobblestone from filter
        assert_eq!(
            meta.toggle_filter_item("minecraft:cobblestone"),
            Ok(("void_upgrade".to_string(), false))
        );
        assert!(!meta.should_void("minecraft:cobblestone"));

        // Feeding selection prefers best fit without excessive waste
        meta.install_upgrade(BackpackTier::Gold, "feeding_upgrade").unwrap();
        let foods = [
            (0, "minecraft:stone"),
            (1, "minecraft:cooked_beef"), // 8
            (2, "minecraft:apple"),       // 4
            (3, "minecraft:carrot"),      // 3
        ];
        assert_eq!(choose_food_slot(4, &foods, &meta), Some((2, 4)));
        assert_eq!(choose_food_slot(10, &foods, &meta), Some((1, 8)));
        assert_eq!(choose_food_slot(0, &foods, &meta), None);
    }

    #[test]
    fn meta_round_trip_encode_decode() {
        let mut meta = BackpackMeta {
            main_color: 0x336699,
            accent_color: 0xFFCC00,
            upgrades: Vec::new(),
            tank_mb: 12_345,
            battery_fe: 678_900,
        };
        meta.install_upgrade(BackpackTier::Diamond, "magnet_upgrade").unwrap();
        meta.install_upgrade(BackpackTier::Diamond, "void_upgrade").unwrap();
        meta.upgrades[0].enabled = false;
        meta.upgrades[1].allow_list = false;
        meta.upgrades[1].filter = vec!["minecraft:diamond".into(), "minecraft:netherite_ingot".into()];

        let encoded = meta.encode();
        let decoded = BackpackMeta::decode(&encoded);
        assert_eq!(decoded, meta);

        // Corrupt input falls back cleanly to default
        assert_eq!(BackpackMeta::decode("garbage"), BackpackMeta::default());
    }

    #[test]
    fn dye_mixing_comparator_and_xp_mending_math() {
        assert_eq!(mix_dye_colors(0xFFFFFF, &[]), 0xFFFFFF);
        assert_eq!(mix_dye_colors(0xFFFFFF, &[0x000000]), 0x7F7F7F);

        assert_eq!(comparator_signal(27, &[]), 0);
        assert_eq!(comparator_signal(27, &[(1, 64)]), 1);
        assert_eq!(comparator_signal(27, &vec![(64, 64); 27]), 15);

        assert_eq!(xp_points_for_mending(0, 100), (0, 0));
        assert_eq!(xp_points_for_mending(20, 0), (0, 0));
        assert_eq!(xp_points_for_mending(20, 100), (5, 10));
        assert_eq!(xp_points_for_mending(3, 10), (2, 3));
        assert_eq!(xp_points_for_mending(20, 3), (3, 6));
    }

    #[test]
    fn compact_rules_and_command_parser() {
        assert_eq!(find_compact_rule("minecraft:iron_ingot").unwrap().output, "minecraft:iron_block");
        assert_eq!(find_compact_rule("minecraft:iron_ingot").unwrap().count, 9);
        assert_eq!(find_compact_rule("minecraft:quartz").unwrap().count, 4);
        assert!(find_compact_rule("minecraft:cobblestone").is_none());

        assert_eq!(parse_command("/sbp list"), Some(SbpCommand::List));
        assert_eq!(parse_command("sbp info"), Some(SbpCommand::Info));
        assert_eq!(parse_command("/sbp page 2"), Some(SbpCommand::Page(1)));
        assert_eq!(
            parse_command("/sbp give sophisticatedbackpacks:gold_backpack"),
            Some(SbpCommand::Give("sophisticatedbackpacks:gold_backpack".into()))
        );
        assert_eq!(
            parse_command("/sbp install magnet_upgrade"),
            Some(SbpCommand::Install("magnet_upgrade".into()))
        );
        assert_eq!(parse_command("/sbp toggle 0"), Some(SbpCommand::Toggle(0)));
        assert_eq!(parse_command("/sbp remove 1"), Some(SbpCommand::Remove(1)));
        assert_eq!(parse_command("/sbp filter minecraft:dirt"), Some(SbpCommand::Filter("minecraft:dirt".into())));
        assert_eq!(parse_command("/other list"), None);
        assert!(is_valid_id(MOD_ID));

        // Verify should_magnet / should_compact / should_refill + display_name
        assert_eq!(BackpackTier::Netherite.display_name(), "Netherite Backpack");
        let mut meta = BackpackMeta::default();
        meta.install_upgrade(BackpackTier::Diamond, "magnet_upgrade").unwrap();
        meta.install_upgrade(BackpackTier::Diamond, "compacting_upgrade").unwrap();
        meta.install_upgrade(BackpackTier::Diamond, "refill_upgrade").unwrap();
        assert!(meta.should_magnet("minecraft:iron_ingot"));
        assert!(!meta.should_magnet("sophisticatedbackpacks:backpack"));
        assert!(meta.should_compact("minecraft:iron_ingot"));
        assert!(meta.should_refill("minecraft:torch"));
    }

    #[test]
    fn compact_rules_no_self_loops_and_diamond_emerald_fixed() {
        for rule in COMPACT_RULES {
            assert_ne!(rule.input, rule.output, "compact rule must not self-loop: {:?}", rule);
            assert!(rule.count >= 2, "compact count must be >= 2: {:?}", rule);
        }
        assert_eq!(find_compact_rule("minecraft:diamond").unwrap().output, "minecraft:diamond_block");
        assert_eq!(find_compact_rule("minecraft:diamond").unwrap().count, 9);
        assert_eq!(find_compact_rule("minecraft:emerald").unwrap().output, "minecraft:emerald_block");
        assert_eq!(find_compact_rule("minecraft:emerald").unwrap().count, 9);
        assert!(find_compact_rule("minecraft:diamond_block").is_none());
        assert!(find_compact_rule("minecraft:emerald_block").is_none());
    }

    #[test]
    fn pickup_filter_mode_everlasting_and_unique_upgrade_paths() {
        let mut seen = std::collections::BTreeSet::new();
        for spec in UPGRADE_SPECS {
            assert!(seen.insert(spec.path), "duplicate upgrade path: {}", spec.path);
            assert!(is_valid_id(spec.path), "invalid upgrade path: {}", spec.path);
        }
        assert_eq!(UPGRADE_SPECS.len(), 65);

        let mut meta = BackpackMeta::default();
        assert!(!meta.should_pickup("minecraft:cobblestone"));
        assert!(!meta.has_everlasting());

        meta.install_upgrade(BackpackTier::Diamond, "pickup_upgrade").unwrap();
        assert!(meta.should_pickup("minecraft:cobblestone"));
        assert!(!meta.should_pickup("sophisticatedbackpacks:backpack")); // anti-nesting

        // Allow-list with cobblestone only matches cobblestone
        assert_eq!(meta.toggle_filter_item("cobblestone"), Ok(("pickup_upgrade".into(), true)));
        assert!(meta.should_pickup("minecraft:cobblestone"));
        assert!(!meta.should_pickup("minecraft:diamond"));

        // Switch to BLOCK-LIST via toggle_filter_mode / /sbp mode
        assert_eq!(parse_command("/sbp mode"), Some(SbpCommand::Mode));
        assert_eq!(meta.toggle_filter_mode(), Ok(("pickup_upgrade".into(), false)));
        assert!(!meta.should_pickup("minecraft:cobblestone"));
        assert!(meta.should_pickup("minecraft:diamond"));

        // Everlasting upgrade detection
        meta.install_upgrade(BackpackTier::Diamond, "everlasting_upgrade").unwrap();
        assert!(meta.has_everlasting());
        assert_eq!(meta.toggle_upgrade(1), Err(UpgradeError::NotToggleable("everlasting_upgrade".into())));
    }
}
