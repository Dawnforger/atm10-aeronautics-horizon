#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::HashMap;

    #[test]
    fn mod_id_and_all_59_blocks_are_valid_and_unique() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad Caps"));
        assert_eq!(ALL_BLOCKS.len(), 59);
        let mut seen = std::collections::BTreeSet::new();
        for b in ALL_BLOCKS {
            assert!(b.starts_with("sophisticatedstorage:"), "bad prefix: {b}");
            assert!(is_valid_id(b), "invalid id: {b}");
            assert!(seen.insert(b), "duplicate block: {b}");
        }
    }

    #[test]
    fn tier_inventory_and_upgrade_slot_counts_match_config_server() {
        let expected = [
            (StorageTier::Wood, 27, 1, false),
            (StorageTier::Copper, 45, 1, false),
            (StorageTier::Iron, 54, 2, false),
            (StorageTier::Gold, 81, 3, false),
            (StorageTier::Diamond, 108, 4, false),
            (StorageTier::Netherite, 132, 5, true),
        ];
        for (tier, inv, upg, fireproof) in expected {
            assert_eq!(tier.inventory_slots(), inv);
            assert_eq!(tier.upgrade_slots(), upg);
            assert_eq!(tier.is_fireproof(), fireproof);
            assert_eq!(StorageTier::from_name(tier.as_str()), Some(tier));
        }
        assert_eq!(StorageTier::from_name("basic"), Some(StorageTier::Wood));
        assert_eq!(StorageTier::from_name("obsidian"), None);
    }

    #[test]
    fn limited_barrel_base_multipliers_match_config_server() {
        // I
        assert_eq!(StorageTier::Wood.limited_base_multiplier(1), 32);
        assert_eq!(StorageTier::Copper.limited_base_multiplier(1), 53);
        assert_eq!(StorageTier::Iron.limited_base_multiplier(1), 64);
        assert_eq!(StorageTier::Gold.limited_base_multiplier(1), 96);
        assert_eq!(StorageTier::Diamond.limited_base_multiplier(1), 128);
        assert_eq!(StorageTier::Netherite.limited_base_multiplier(1), 160);
        // II
        assert_eq!(StorageTier::Wood.limited_base_multiplier(2), 16);
        assert_eq!(StorageTier::Copper.limited_base_multiplier(2), 27);
        assert_eq!(StorageTier::Iron.limited_base_multiplier(2), 32);
        assert_eq!(StorageTier::Gold.limited_base_multiplier(2), 48);
        assert_eq!(StorageTier::Diamond.limited_base_multiplier(2), 64);
        assert_eq!(StorageTier::Netherite.limited_base_multiplier(2), 80);
        // III
        assert_eq!(StorageTier::Wood.limited_base_multiplier(3), 10);
        assert_eq!(StorageTier::Copper.limited_base_multiplier(3), 17);
        assert_eq!(StorageTier::Iron.limited_base_multiplier(3), 20);
        assert_eq!(StorageTier::Gold.limited_base_multiplier(3), 30);
        assert_eq!(StorageTier::Diamond.limited_base_multiplier(3), 40);
        assert_eq!(StorageTier::Netherite.limited_base_multiplier(3), 50);
        // IV
        assert_eq!(StorageTier::Wood.limited_base_multiplier(4), 8);
        assert_eq!(StorageTier::Copper.limited_base_multiplier(4), 13);
        assert_eq!(StorageTier::Iron.limited_base_multiplier(4), 16);
        assert_eq!(StorageTier::Gold.limited_base_multiplier(4), 24);
        assert_eq!(StorageTier::Diamond.limited_base_multiplier(4), 32);
        assert_eq!(StorageTier::Netherite.limited_base_multiplier(4), 40);
    }

    #[test]
    fn storage_spec_roundtrips_all_42_storage_blocks() {
        let mut count = 0;
        for bid in ALL_BLOCKS {
            if let Some(spec) = storage_spec(bid) {
                assert_eq!(spec.block_id(), bid);
                count += 1;
            }
        }
        assert_eq!(count, 42);
        assert_eq!(ALL_BLOCKS.iter().filter(|b| is_connector_block(b)).count(), 11);
        assert_eq!(ALL_BLOCKS.iter().filter(|b| is_network_node(b)).count(), 16);
    }

    #[test]
    fn tier_upgrade_transitions_preserve_kind() {
        assert_eq!(
            apply_tier_upgrade("minecraft:barrel", "sophisticatedstorage:basic_tier_upgrade"),
            Some("sophisticatedstorage:barrel")
        );
        assert_eq!(
            apply_tier_upgrade("minecraft:chest", "sophisticatedstorage:basic_tier_upgrade"),
            Some("sophisticatedstorage:chest")
        );
        assert_eq!(
            apply_tier_upgrade("minecraft:blue_shulker_box", "sophisticatedstorage:basic_tier_upgrade"),
            Some("sophisticatedstorage:shulker_box")
        );
        assert_eq!(
            apply_tier_upgrade("sophisticatedstorage:barrel", "sophisticatedstorage:basic_to_iron_tier_upgrade"),
            Some("sophisticatedstorage:iron_barrel")
        );
        assert_eq!(
            apply_tier_upgrade("sophisticatedstorage:limited_copper_barrel_3", "sophisticatedstorage:copper_to_netherite_tier_upgrade"),
            Some("sophisticatedstorage:limited_netherite_barrel_3")
        );
        assert_eq!(
            apply_tier_upgrade("sophisticatedstorage:gold_chest", "sophisticatedstorage:gold_to_diamond_tier_upgrade"),
            Some("sophisticatedstorage:diamond_chest")
        );
        // Wrong source tier rejected.
        assert_eq!(
            apply_tier_upgrade("sophisticatedstorage:iron_barrel", "sophisticatedstorage:copper_to_gold_tier_upgrade"),
            None
        );
    }

    #[test]
    fn stack_upgrade_and_downgrade_capacity_math() {
        assert_eq!(effective_slot_capacity(64, 1, &[]), 64);
        assert_eq!(effective_slot_capacity(64, 1, &[StackModifier::TIER_1]), 128);
        assert_eq!(effective_slot_capacity(64, 1, &[StackModifier::TIER_1_PLUS]), 192);
        assert_eq!(effective_slot_capacity(64, 1, &[StackModifier::TIER_2]), 256);
        assert_eq!(effective_slot_capacity(64, 1, &[StackModifier::TIER_3]), 512);
        assert_eq!(effective_slot_capacity(64, 1, &[StackModifier::TIER_4]), 1024);
        assert_eq!(effective_slot_capacity(64, 1, &[StackModifier::TIER_5]), 2048);
        // Multiplicative stacking
        assert_eq!(
            effective_slot_capacity(64, 1, &[StackModifier::TIER_2, StackModifier::TIER_3]),
            64 * 32
        );
        // Omega clamps cleanly without overflow
        assert_eq!(
            effective_slot_capacity(64, 1, &[StackModifier::OMEGA]),
            64 * STACK_OMEGA_MULTIPLIER
        );
        assert_eq!(
            effective_slot_capacity(64, 160, &[StackModifier::OMEGA, StackModifier::TIER_5]),
            64 * STACK_OMEGA_MULTIPLIER
        );
        // Huge base multiplier without omega clamps cleanly to i32::MAX
        assert_eq!(
            effective_slot_capacity(64, 160, &[StackModifier::TIER_5, StackModifier::TIER_5, StackModifier::TIER_5, StackModifier::TIER_5]),
            i32::MAX as i64
        );
        // Downgrades clamp to >= 1
        assert_eq!(effective_slot_capacity(64, 1, &[StackModifier::DOWNGRADE_1]), 8);
        assert_eq!(effective_slot_capacity(64, 1, &[StackModifier::DOWNGRADE_2]), 4);
        assert_eq!(effective_slot_capacity(64, 1, &[StackModifier::DOWNGRADE_3]), 2);
        assert_eq!(effective_slot_capacity(1, 1, &[StackModifier::DOWNGRADE_3]), 1);
        // Limited barrel IV Netherite (40x) + Tier 5 (32x)
        assert_eq!(effective_slot_capacity(64, 40, &[StackModifier::TIER_5]), 64 * 40 * 32);
    }

    #[test]
    fn stack_upgrade_conversion_validation() {
        assert_eq!(
            apply_stack_conversion(
                "sophisticatedstorage:stack_upgrade_tier_1",
                "sophisticatedstorage:stack_upgrade_tier_1_to_tier_1_plus_conversion"
            ),
            Some("sophisticatedstorage:stack_upgrade_tier_1_plus")
        );
        assert_eq!(
            apply_stack_conversion(
                "sophisticatedstorage:stack_upgrade_tier_2",
                "sophisticatedstorage:stack_upgrade_tier_2_to_tier_5_conversion"
            ),
            Some("sophisticatedstorage:stack_upgrade_tier_5")
        );
        assert_eq!(
            apply_stack_conversion(
                "sophisticatedstorage:stack_upgrade_tier_3",
                "sophisticatedstorage:stack_upgrade_tier_1_to_tier_2_conversion"
            ),
            None
        );
    }

    #[test]
    fn limited_barrel_deposit_withdraw_lock_void_infinity_and_serialization() {
        let spec = storage_spec("sophisticatedstorage:limited_barrel_2").unwrap();
        let mut st = LimitedBarrelState::new(spec);
        // Wood limited barrel II: 2 slots, 16x base = 1024 per slot
        assert_eq!(st.slot_capacity(64), 1024);
        assert_eq!(st.comparator_signal(64), 0);

        let d1 = st.deposit("minecraft:oak_planks", 512, 64);
        assert_eq!(d1.accepted, 512);
        assert_eq!(d1.slot_index, Some(0));
        assert_eq!(st.fill_percent(64), 25);
        assert!(st.comparator_signal(64) >= 1);

        // Lock slot 0 and withdraw all -> item_id stays reserved!
        st.set_locked(true);
        let w = st.withdraw(0, 512).unwrap();
        assert_eq!(w.taken, 512);
        assert_eq!(st.slots[0].item_id, "minecraft:oak_planks");
        assert!(st.slots[0].locked);

        // New item cannot take locked slot 0, goes to slot 1.
        let d2 = st.deposit("minecraft:stone", 1000, 64);
        assert_eq!(d2.slot_index, Some(1));

        // Void upgrade deletes overflow instead of returning remainder.
        st.void_enabled = true;
        let d3 = st.deposit("minecraft:stone", 100, 64);
        assert_eq!(d3.accepted, 24);
        assert_eq!(d3.voided, 76);
        assert_eq!(d3.remainder, 0);

        // Encode/decode roundtrip preserves everything.
        let encoded = st.encode();
        let mut decoded = LimitedBarrelState::new(spec);
        decoded.decode_into(&encoded);
        assert_eq!(decoded.slots, st.slots);

        // Infinity upgrade yields items without decrementing count.
        st.infinity_enabled = true;
        let before = st.slots[1].count;
        let inf = st.withdraw(1, 64).unwrap();
        assert_eq!(inf.taken, 64);
        assert_eq!(st.slots[1].count, before);
    }

    #[test]
    fn upgrade_classification_and_hopper_config() {
        assert_eq!(
            parse_upgrade_kind("sophisticatedstorage:void_upgrade"),
            Some(UpgradeKind::Void { advanced: false })
        );
        assert_eq!(
            parse_upgrade_kind("sophisticatedstorage:advanced_hopper_upgrade"),
            Some(UpgradeKind::Hopper { advanced: true })
        );
        assert_eq!(
            parse_upgrade_kind("sophisticatedstorage:auto_blasting_upgrade"),
            Some(UpgradeKind::Cooking { auto: true, mode: CookingMode::Blasting })
        );
        assert_eq!(parse_upgrade_kind("minecraft:stick"), None);

        let basic = vec!["sophisticatedstorage:hopper_upgrade".into()];
        let h1 = hopper_config(&basic).unwrap();
        assert_eq!(h1.cooldown_ticks, 8);
        assert_eq!(h1.items_per_op, 1);
        assert_eq!(h1.filter_slots, 2);

        let both = vec![
            "sophisticatedstorage:hopper_upgrade".into(),
            "sophisticatedstorage:advanced_hopper_upgrade".into(),
        ];
        let h2 = hopper_config(&both).unwrap();
        assert_eq!(h2.cooldown_ticks, 2);
        assert_eq!(h2.items_per_op, 4);
        assert_eq!(h2.filter_slots, 4);
    }

    #[test]
    fn filter_shulker_disallow_and_compacting_rules() {
        let allow = ItemFilter { is_allow_list: true, items: vec!["minecraft:diamond".into()] };
        assert!(allow.permits("minecraft:diamond"));
        assert!(!allow.permits("minecraft:dirt"));

        let deny = ItemFilter { is_allow_list: false, items: vec!["minecraft:dirt".into()] };
        assert!(!deny.permits("minecraft:dirt"));
        assert!(deny.permits("minecraft:diamond"));

        assert!(is_disallowed_in_shulker("minecraft:shulker_box"));
        assert!(is_disallowed_in_shulker("minecraft:red_shulker_box"));
        assert!(is_disallowed_in_shulker("sophisticatedstorage:diamond_shulker_box"));
        assert!(!is_disallowed_in_shulker("sophisticatedstorage:diamond_barrel"));

        assert_eq!(try_compact("minecraft:iron_ingot", 20), Some(("minecraft:iron_block", 2, 2)));
        assert_eq!(try_compact("minecraft:iron_ingot", 8), None);
        assert_eq!(try_uncompact("minecraft:iron_block", 2), Some(("minecraft:iron_ingot", 18)));
        assert_eq!(try_compact("minecraft:quartz", 9), Some(("minecraft:quartz_block", 2, 1)));
    }

    #[test]
    fn tool_modes_display_flags_and_packing_tape() {
        let mut mode = StorageToolMode::Link;
        for _ in 0..StorageToolMode::ALL.len() {
            mode = mode.cycle(true);
        }
        assert_eq!(mode, StorageToolMode::Link);
        assert_eq!(mode.cycle(false), StorageToolMode::FillLevelDisplay);

        let mut flags = DisplayFlags::default();
        flags.apply_tool_mode(StorageToolMode::Lock);
        flags.apply_tool_mode(StorageToolMode::UpgradesDisplay);
        flags.apply_tool_mode(StorageToolMode::CountDisplay);
        let round = DisplayFlags::unpack_bits(flags.pack_bits());
        assert_eq!(round, flags);

        assert_eq!(packing_tape_max_uses("sophisticatedstorage:packing_tape"), Some(8));
        assert_eq!(packing_tape_max_uses("sophisticatedstorage:super_packing_tape"), Some(32));
        assert_eq!(use_packing_tape(0, 8), Some(1));
        assert_eq!(use_packing_tape(7, 8), None);
    }

    #[test]
    fn controller_bfs_respects_range_connectors_manual_links_and_cycles() {
        let origin = [0, 64, 0];
        let mut world: HashMap<Pos, NetworkNodeKind> = HashMap::new();
        world.insert(origin, NetworkNodeKind::Controller);
        world.insert([1, 64, 0], NetworkNodeKind::Connector);
        world.insert([2, 64, 0], NetworkNodeKind::Connector);
        world.insert([2, 64, 1], NetworkNodeKind::Storage);
        world.insert([2, 64, 2], NetworkNodeKind::Storage);
        world.insert([3, 64, 0], NetworkNodeKind::Io);
        // Unconnected but manually linked inside range (15)
        world.insert([10, 64, 10], NetworkNodeKind::Storage);
        // Outside range (16 > 15)
        world.insert([16, 64, 0], NetworkNodeKind::Storage);
        // Disconnected and unlinked
        world.insert([-5, 64, -5], NetworkNodeKind::Storage);

        let scan = scan_controller_network(origin, CONTROLLER_RANGE_DEFAULT, &[[10, 64, 10], [16, 64, 0]], |p| {
            world.get(&p).copied()
        });
        assert_eq!(scan.storages, vec![[2, 64, 1], [2, 64, 2], [10, 64, 10]]);
        assert_eq!(scan.connectors, vec![[1, 64, 0], [2, 64, 0]]);
        assert_eq!(scan.io_blocks, vec![[3, 64, 0]]);
    }

    #[test]
    fn storage_paging_layout_covers_all_tiers() {
        // Wood/Copper/Iron fit on 1 exact page.
        assert_eq!(storage_page(27, 0), StoragePage { page: 0, total_pages: 1, start_slot: 0, end_slot: 27 });
        assert_eq!(storage_page(45, 5), StoragePage { page: 0, total_pages: 1, start_slot: 0, end_slot: 45 });
        assert_eq!(storage_page(54, 0), StoragePage { page: 0, total_pages: 1, start_slot: 0, end_slot: 54 });
        // Gold (81) -> 2 pages (45 + 36)
        assert_eq!(storage_page(81, 0), StoragePage { page: 0, total_pages: 2, start_slot: 0, end_slot: 45 });
        assert_eq!(storage_page(81, 1), StoragePage { page: 1, total_pages: 2, start_slot: 45, end_slot: 81 });
        // Diamond (108) -> 3 pages (45 + 45 + 18)
        assert_eq!(storage_page(108, 2), StoragePage { page: 2, total_pages: 3, start_slot: 90, end_slot: 108 });
        // Netherite (132) -> 3 pages (45 + 45 + 42)
        assert_eq!(storage_page(132, 2), StoragePage { page: 2, total_pages: 3, start_slot: 90, end_slot: 132 });
    }

    #[test]
    fn pos_and_upgrades_codecs_roundtrip() {
        assert_eq!(decode_pos(&encode_pos([-12, 64, 300])), Some([-12, 64, 300]));
        assert_eq!(decode_pos("bad"), None);
        let u = vec!["a:one".to_string(), "b:two".to_string()];
        assert_eq!(decode_upgrades(&encode_upgrades(&u)), u);
        assert!(decode_upgrades("").is_empty());
    }

    #[test]
    fn all_tier_upgrade_items_and_tool_modes_roundtrip() {
        assert_eq!(TIER_UPGRADE_ITEMS.len(), 16);
        for item in TIER_UPGRADE_ITEMS {
            let parsed = parse_tier_upgrade(item);
            assert!(parsed.is_some(), "unparsed tier upgrade: {item}");
        }
        for mode in StorageToolMode::ALL {
            assert_eq!(StorageToolMode::from_name(mode.as_str()), Some(mode));
            assert!(!mode.label().is_empty());
        }
    }

    #[test]
    fn limited_barrel_upgrade_preserves_counts_across_all_sizes() {
        for n in 1..=4u8 {
            let iron = format!("sophisticatedstorage:limited_iron_barrel_{n}");
            let diamond = format!("sophisticatedstorage:limited_diamond_barrel_{n}");
            let netherite = format!("sophisticatedstorage:limited_netherite_barrel_{n}");
            assert_eq!(
                apply_tier_upgrade(&iron, "sophisticatedstorage:iron_to_diamond_tier_upgrade"),
                Some(diamond.as_str())
            );
            assert_eq!(
                apply_tier_upgrade(&diamond, "sophisticatedstorage:diamond_to_netherite_tier_upgrade"),
                Some(netherite.as_str())
            );
            let spec_iron = storage_spec(&iron).unwrap();
            let spec_netherite = storage_spec(&netherite).unwrap();
            assert_eq!(spec_iron.slot_count(), n as usize);
            assert_eq!(spec_netherite.slot_count(), n as usize);
            assert!(spec_netherite.base_stack_multiplier() > spec_iron.base_stack_multiplier());
        }
    }
}
