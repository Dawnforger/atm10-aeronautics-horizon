#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_catalog_ids_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("ExpandedAE"));
        assert_eq!(ALL_BLOCKS.len(), 24);
        assert_eq!(ALL_ITEMS.len(), 7);
        for id in ALL_BLOCKS.iter().chain(ALL_ITEMS.iter()) {
            assert!(is_valid_id(id), "invalid id: {id}");
            assert!(id.starts_with("expandedae:"));
        }
    }

    #[test]
    fn all_21_tiers_match_exact_powers_of_two() {
        assert_eq!(ExpTier::ALL.len(), 21);
        assert_eq!(ExpTier::Unit.threads(), 0);
        assert!(!ExpTier::Unit.is_cpu());
        assert_eq!(ExpTier::Unit.storage_bytes(), 0);
        for (i, tier) in ExpTier::ALL.iter().skip(1).enumerate() {
            let expected = 1u32 << (i + 1);
            assert_eq!(tier.threads(), expected, "tier {:?} mismatch", tier);
            assert!(tier.is_cpu());
            assert_eq!(tier.storage_bytes(), 0);
            assert_eq!(ExpTier::from_block_id(tier.block_id()), Some(*tier));
            assert_eq!(ExpTier::from_block_id(tier.block_path()), Some(*tier));
        }
        assert_eq!(ExpTier::Tier1M.threads(), 1_048_576);
        assert_eq!(ExpTier::Tier1M.affix(), "1m");
        assert_eq!(ExpTier::Tier1M.display_name(), "1M Crafting Co-Processing Unit");
        assert_eq!(ExpTier::Tier2.prev_tier(), None);
        assert_eq!(ExpTier::Tier1M.prev_tier(), Some(ExpTier::Tier512K));
        assert_eq!(PATTERN_PROVIDER_UPGRADE_SLOTS, 1);
    }

    #[test]
    fn cluster_threads_and_parallel_ops() {
        assert_eq!(cluster_total_threads(&[]), 0);
        assert_eq!(cluster_parallel_ops(&[]), 1);
        let cluster = [ExpTier::Unit, ExpTier::Tier4, ExpTier::Tier1K, ExpTier::Tier1M];
        assert_eq!(cluster_total_threads(&cluster), 4 + 1_024 + 1_048_576);
        assert_eq!(cluster_parallel_ops(&cluster), 1 + 4 + 1_024 + 1_048_576);
    }

    #[test]
    fn io_port_transfer_rate_matches_bytecode_formula() {
        assert_eq!(io_port_transfer_rate(0, 0), 4_194_303);
        // 1 speed card -> 2^(2*1-1) = 2x
        assert_eq!(io_port_transfer_rate(1, 0), 4_194_303 * 2);
        // 5 speed cards -> 2^(2*5-1) = 512x
        assert_eq!(io_port_transfer_rate(5, 0), 4_194_303 * 512);
        // 1 greater card -> 2^(3*1-1) = 4x
        assert_eq!(io_port_transfer_rate(0, 1), 4_194_303 * 4);
        // 5 greater cards -> 2^(3*5-1) = 16384x
        assert_eq!(io_port_transfer_rate(0, 5), 4_194_303 * 16_384);
        // combined clamped to 5 each
        assert_eq!(
            io_port_transfer_rate(2, 3),
            4_194_303u128 * (1 << 3) * (1 << 8)
        );
        assert_eq!(io_port_transfer_rate(99, 0), io_port_transfer_rate(5, 0));
    }

    #[test]
    fn io_port_power_draw_scales_steeply_with_greater_cards() {
        let base = io_port_power_draw_ae_t(0, 0);
        let speed5 = io_port_power_draw_ae_t(5, 0);
        let greater1 = io_port_power_draw_ae_t(0, 1);
        let greater5 = io_port_power_draw_ae_t(0, 5);
        assert!(base < speed5);
        assert!(speed5 < greater1);
        assert!(greater1 < greater5);
        assert_eq!(greater5, 5 + 2_048);
    }

    #[test]
    fn io_port_state_upgrades_transfer_and_roundtrip() {
        let mut port = IoPortState::default();
        assert!(port.install_greater_accel_card());
        assert!(port.install_speed_card());
        assert!(port.install_redstone_card());
        assert!(!port.install_redstone_card()); // max 1 redstone
        assert!(port.install_greater_accel_card());
        assert!(port.install_speed_card());
        assert_eq!(port.used_upgrade_slots(), 5);
        assert!(!port.install_speed_card()); // full 5 slots

        port.input_bytes = [1_000, 2_000, 0, 500, 0, 0];
        let moved = port.tick_transfer();
        assert_eq!(moved, 3_500);
        assert_eq!(port.output_ready, 3);
        assert_eq!(port.total_transferred, 3_500);

        port.fullness_mode = FullnessMode::Half;
        assert_eq!(port.fullness_mode.next(), FullnessMode::Full);
        assert!(port.power_draw() > 5);
        assert!(FullnessMode::Empty.matches(0, 100));
        assert!(!FullnessMode::Empty.matches(1, 100));
        assert!(FullnessMode::Half.matches(50, 100));
        assert!(!FullnessMode::Half.matches(49, 100));
        assert!(FullnessMode::Full.matches(100, 100));

        let encoded = port.encode();
        let decoded = IoPortState::decode(&encoded);
        assert_eq!(decoded, port);
    }

    #[test]
    fn blocking_mode_and_smart_blocking() {
        let inputs = ["minecraft:iron_ingot", "minecraft:coal"];
        // Empty target never blocks
        for mode in [BlockingMode::Default, BlockingMode::All, BlockingMode::Smart] {
            assert!(!should_block_push(mode, &[], &inputs));
        }
        // Same pattern items in target: All & Default block, Smart allows
        assert!(should_block_push(BlockingMode::All, &["minecraft:iron_ingot"], &inputs));
        assert!(should_block_push(BlockingMode::Default, &["minecraft:iron_ingot"], &inputs));
        assert!(!should_block_push(BlockingMode::Smart, &["minecraft:iron_ingot"], &inputs));
        // Unrelated item in target: All & Smart block, Default allows (matches MixinPatternProviderLogic!)
        assert!(should_block_push(BlockingMode::All, &["minecraft:gold_ingot"], &inputs));
        assert!(!should_block_push(BlockingMode::Default, &["minecraft:gold_ingot"], &inputs));
        assert!(should_block_push(BlockingMode::Smart, &["minecraft:gold_ingot"], &inputs));
        // Mixed target (one matching, one unrelated): all three modes block
        assert!(should_block_push(BlockingMode::All, &["minecraft:iron_ingot", "minecraft:gold_ingot"], &inputs));
        assert!(should_block_push(BlockingMode::Default, &["minecraft:iron_ingot", "minecraft:gold_ingot"], &inputs));
        assert!(should_block_push(BlockingMode::Smart, &["minecraft:iron_ingot", "minecraft:gold_ingot"], &inputs));
        // Cycle wraps
        assert_eq!(BlockingMode::Default.next(), BlockingMode::All);
        assert_eq!(BlockingMode::All.next(), BlockingMode::Smart);
        assert_eq!(BlockingMode::Smart.next(), BlockingMode::Default);
        assert!(BlockingMode::Default.description().contains("pattern input"));
        assert!(BlockingMode::Smart.description().contains("same pattern"));
        assert_eq!(PushDirection::ALL_DIRS.len(), 7);
        assert_eq!(PushDirection::All.next(), PushDirection::Down);
        assert_eq!(PushDirection::East.next(), PushDirection::All);
    }

    #[test]
    fn pattern_provider_round_robin_and_roundtrip() {
        let mut pp = PatternProviderState::default();
        assert!(pp.install_auto_complete());
        assert!(!pp.install_auto_complete()); // max 1
        assert_eq!(pp.select_round_robin_target(3, &[false, true, true]), Some(1));
        assert_eq!(pp.select_round_robin_target(3, &[false, true, true]), Some(2));
        assert_eq!(pp.select_round_robin_target(3, &[true, false, false]), Some(0));
        assert_eq!(pp.select_round_robin_target(3, &[false, false, false]), None);
        assert_eq!(pp.pushes_completed, 3);
        assert_eq!(pp.auto_completions, 3);

        pp.blocking_mode = BlockingMode::Smart;
        pp.push_direction = PushDirection::North;
        pp.occupied_slots = 72;
        assert_eq!(PatternProviderState::decode(&pp.encode()), pp);
    }

    #[test]
    fn pattern_scaler_multiply_and_divide_exact_rules() {
        assert_eq!(modify_multiplier(false, false), 1);
        assert_eq!(modify_multiplier(true, false), 2);
        assert_eq!(modify_multiplier(false, true), 8);
        assert_eq!(modify_multiplier(true, true), 16);

        assert_eq!(scale_pattern_amounts(&[1, 2, 4], 8), Some(vec![8, 16, 32]));
        assert_eq!(scale_pattern_amounts(&[8, 16, 32], -8), Some(vec![1, 2, 4]));
        // Non-divisible rejected
        assert_eq!(scale_pattern_amounts(&[8, 3], -2), None);
        // Overflow past i32::MAX rejected
        assert_eq!(scale_pattern_amounts(&[i32::MAX as i64], 2), None);
        // Zero / i32::MIN rejected
        assert_eq!(scale_pattern_amounts(&[1], 0), None);
        assert_eq!(scale_pattern_amounts(&[1], i32::MIN), None);
        // Non-positive stack amount rejected
        assert_eq!(scale_pattern_amounts(&[0, 1], 2), None);
    }

    #[test]
    fn pattern_refiller_caps_at_64() {
        assert_eq!(compute_pattern_refill(64, 100), (0, 64));
        assert_eq!(compute_pattern_refill(10, 100), (54, 64));
        assert_eq!(compute_pattern_refill(10, 20), (20, 30));
        assert_eq!(compute_pattern_refill(0, 0), (0, 0));
    }

    #[test]
    fn controller_validation_size_and_cross_rule() {
        let mut cfg = ControllerConfig::default();
        assert_eq!(cfg.max_controller_size, 7);
        // Valid line of 7
        let line7: Vec<[i32; 3]> = (0..7).map(|x| [x, 0, 0]).collect();
        assert!(validate_controller_shape(&line7, cfg).is_ok());
        // Line of 8 fails default 7
        let line8: Vec<[i32; 3]> = (0..8).map(|x| [x, 0, 0]).collect();
        assert!(validate_controller_shape(&line8, cfg).is_err());
        cfg.set_max_size(12);
        assert!(validate_controller_shape(&line8, cfg).is_ok());

        // Cross shape (center has 2 neighbors on X and 2 on Y)
        let cross = [[0, 0, 0], [-1, 0, 0], [1, 0, 0], [0, -1, 0], [0, 1, 0]];
        assert!(validate_controller_shape(&cross, cfg).is_err());
        cfg.ignore_controller_rules = true;
        assert!(validate_controller_shape(&cross, cfg).is_ok());
    }

    #[test]
    fn colorable_drive_recolor_and_roundtrip() {
        assert_eq!(AeColor::from_dye_item_id("minecraft:cyan_dye"), Some(AeColor::Cyan));
        assert_eq!(AeColor::from_dye_item_id("light_blue_dye"), Some(AeColor::LightBlue));
        assert_eq!(AeColor::from_dye_item_id("minecraft:stick"), None);
        let mut d = ColorableDriveState::default();
        assert_eq!(d.color, AeColor::Transparent);
        assert!(d.recolor(AeColor::Purple));
        assert!(!d.recolor(AeColor::Purple));
        d.cells_installed = 10;
        assert_eq!(ColorableDriveState::decode(&d.encode()), d);
    }

    #[test]
    fn maths_number_format_and_upgrades() {
        assert_eq!(taxicab_distance([1, 2, 3], [4, -1, 3]), 6);
        assert_eq!(clamp_i32(-5, 1, 10), 1);
        assert_eq!(clamp_f64(1.5, 0.0, 1.0), 1.0);
        assert_eq!(format_compact_number(0), "0");
        assert_eq!(format_compact_number(999), "999");
        assert_eq!(format_compact_number(1_000), "1K");
        assert_eq!(format_compact_number(1_500), "1.5K");
        assert_eq!(format_compact_number(4_194_303), "4.19M");
        assert_eq!(format_compact_number(1_000_000_000), "1G");

        let ioport_upgrades = upgrades_for_machine("expandedae:exp_io_port");
        assert_eq!(ioport_upgrades.len(), 3);
        let pp_upgrades = upgrades_for_machine("exp_pattern_provider");
        assert_eq!(pp_upgrades.len(), 1);
        assert_eq!(pp_upgrades[0].card_id, "expandedae:auto_complete_card");
    }

    #[test]
    fn catalog_ids_unique_and_prev_tier_chain_complete() {
        use std::collections::BTreeSet;
        let mut seen = BTreeSet::new();
        for id in ALL_BLOCKS.iter().chain(ALL_ITEMS.iter()) {
            assert!(seen.insert(*id), "duplicate catalog id: {id}");
        }
        assert_eq!(seen.len(), 31);

        // Every CPU tier from 4x to 1M links back to the immediately preceding power-of-two tier
        let mut chain = 0usize;
        for pair in ExpTier::ALL.windows(2).skip(1) {
            assert_eq!(pair[1].prev_tier(), Some(pair[0]));
            assert_eq!(pair[1].threads(), pair[0].threads() * 2);
            chain += 1;
        }
        assert_eq!(chain, 19);
    }

    #[test]
    fn decode_resilience_and_scientific_format_edge_cases() {
        let pp = PatternProviderState::decode("bm=invalid;pd=unknown;ac=bad;occ=250;rr=nope;pc=abc;comp=xyz");
        assert_eq!(pp.blocking_mode, BlockingMode::Default);
        assert_eq!(pp.push_direction, PushDirection::All);
        assert!(!pp.auto_complete_card);
        assert_eq!(pp.occupied_slots, EXP_PATTERN_PROVIDER_SLOTS as u8);

        let port = IoPortState::decode("sc=99;gc=99;rc=true;fm=full;out=99;in=10,20,30,40,50,60,70");
        assert_eq!(port.speed_cards, 5);
        assert_eq!(port.greater_accel_cards, 5);
        assert!(port.redstone_card);
        assert_eq!(port.fullness_mode, FullnessMode::Full);
        assert_eq!(port.output_ready, 6);
        assert_eq!(port.input_bytes, [10, 20, 30, 40, 50, 60]);

        let drive = ColorableDriveState::decode("c=fluix;cells=99");
        assert_eq!(drive.color, AeColor::Transparent);
        assert_eq!(drive.cells_installed, COLORABLE_DRIVE_SLOTS as u8);

        // All 16 standard Minecraft dyes + grey/light_grey aliases resolve
        for dye in [
            "white_dye", "orange_dye", "magenta_dye", "light_blue_dye",
            "yellow_dye", "lime_dye", "pink_dye", "gray_dye", "grey_dye",
            "light_gray_dye", "light_grey_dye", "cyan_dye", "purple_dye",
            "blue_dye", "brown_dye", "green_dye", "red_dye", "black_dye",
        ] {
            assert!(AeColor::from_dye_item_id(dye).is_some(), "missing dye {dye}");
        }

        // Numbers beyond Q (10^30) fall back to scientific notation
        let huge = 1_000_000_000_000_000_000_000_000_000_000_000u128;
        assert!(format_compact_number(huge).contains('e'), "{}", format_compact_number(huge));

        // Controller edge cases
        let mut cfg = ControllerConfig::default();
        cfg.set_max_size(-5);
        assert_eq!(cfg.max_controller_size, 1);
        assert!(validate_controller_shape(&[], cfg).is_ok());
        assert!(validate_controller_shape(&[[0, 0, 0]], cfg).is_ok());
        assert!(validate_controller_shape(&[[0, 0, 0], [1, 0, 0]], cfg).is_err());
    }
}
