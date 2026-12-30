#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_item_ids_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("AE2WTLib"));
        for id in ALL_ITEMS {
            assert!(is_valid_id(id), "invalid id: {id}");
            assert!(id.starts_with("ae2wtlib:"));
        }
        assert!(is_valid_id(COMPONENT_TERMINAL_STATE));
        assert!(is_valid_id(RECIPE_TYPE_COMBINE));
        assert!(is_valid_id(RECIPE_TYPE_UPGRADE));
    }

    #[test]
    fn config_defaults_and_clamping() {
        let mut cfg = WtlibConfig::default();
        assert_eq!(cfg.magnet_card_range, 16.0);
        assert!(!cfg.always_show_terminal_selector);

        assert_eq!(cfg.set_magnet_range(32.0), Some(32.0));
        assert_eq!(cfg.set_magnet_range(-5.0), Some(0.0));
        assert_eq!(cfg.set_magnet_range(500.0), Some(MAX_MAGNET_CARD_RANGE));
        assert_eq!(cfg.set_magnet_range(f64::NAN), None);
        assert_eq!(cfg.set_magnet_range(f64::INFINITY), None);
        assert_eq!(cfg.magnet_card_range, MAX_MAGNET_CARD_RANGE);
    }

    #[test]
    fn magnet_mode_bitmask_and_byte_roundtrip() {
        assert_eq!(MagnetMode::Invalid.id(), -2);
        assert_eq!(MagnetMode::NoCard.id(), -1);
        assert_eq!(MagnetMode::Off.id(), 0);
        assert_eq!(MagnetMode::PickupInventory.id(), 1);
        assert_eq!(MagnetMode::PickupMeNoMagnet.id(), 2);
        assert_eq!(MagnetMode::PickupMe.id(), 3);

        for m in [
            MagnetMode::Invalid,
            MagnetMode::NoCard,
            MagnetMode::Off,
            MagnetMode::PickupInventory,
            MagnetMode::PickupMeNoMagnet,
            MagnetMode::PickupMe,
        ] {
            assert_eq!(MagnetMode::from_byte(m.id()), m);
        }
        assert_eq!(MagnetMode::from_byte(99), MagnetMode::Off);

        assert!(!MagnetMode::Off.magnet() && !MagnetMode::Off.pickup_to_me());
        assert!(MagnetMode::PickupInventory.magnet() && !MagnetMode::PickupInventory.pickup_to_me());
        assert!(!MagnetMode::PickupMeNoMagnet.magnet() && MagnetMode::PickupMeNoMagnet.pickup_to_me());
        assert!(MagnetMode::PickupMe.magnet() && MagnetMode::PickupMe.pickup_to_me());
        assert!(!MagnetMode::NoCard.magnet() && !MagnetMode::NoCard.pickup_to_me());

        assert_eq!(MagnetMode::Off.set(true, false), MagnetMode::PickupInventory);
        assert_eq!(MagnetMode::Off.set(false, true), MagnetMode::PickupMeNoMagnet);
        assert_eq!(MagnetMode::Off.set(true, true), MagnetMode::PickupMe);
        assert_eq!(MagnetMode::PickupMe.set(false, false), MagnetMode::Off);
        assert_eq!(MagnetMode::NoCard.set(true, true), MagnetMode::NoCard);
        assert_eq!(MagnetMode::Invalid.set(true, true), MagnetMode::Invalid);
    }

    #[test]
    fn magnet_hotkey_exact_cycle_order() {
        // Matches MagnetHotkeyAction.java: OFF -> INV -> ME -> ME_NO_MAGNET -> OFF
        let m0 = MagnetMode::Off;
        let m1 = m0.cycle_hotkey();
        let m2 = m1.cycle_hotkey();
        let m3 = m2.cycle_hotkey();
        let m4 = m3.cycle_hotkey();
        assert_eq!(m1, MagnetMode::PickupInventory);
        assert_eq!(m2, MagnetMode::PickupMe);
        assert_eq!(m3, MagnetMode::PickupMeNoMagnet);
        assert_eq!(m4, MagnetMode::Off);
        assert_eq!(MagnetMode::NoCard.cycle_hotkey(), MagnetMode::NoCard);
        assert_eq!(MagnetMode::Invalid.cycle_hotkey(), MagnetMode::Invalid);
    }

    #[test]
    fn magnet_filter_and_scan_skip_rules() {
        let empty: Vec<String> = vec![];
        let items = vec!["minecraft:diamond".to_string(), "minecraft:iron_ingot".to_string()];

        assert!(!matches_filter("minecraft:diamond", &empty, IncludeExclude::Whitelist));
        assert!(matches_filter("minecraft:diamond", &empty, IncludeExclude::Blacklist));
        assert!(matches_filter("minecraft:diamond", &items, IncludeExclude::Whitelist));
        assert!(!matches_filter("minecraft:cobblestone", &items, IncludeExclude::Whitelist));
        assert!(!matches_filter("minecraft:diamond", &items, IncludeExclude::Blacklist));
        assert!(matches_filter("minecraft:cobblestone", &items, IncludeExclude::Blacklist));

        assert!(should_skip_magnet_scan(true, MagnetMode::PickupMe, IncludeExclude::Blacklist, 0));
        assert!(should_skip_magnet_scan(false, MagnetMode::Off, IncludeExclude::Blacklist, 0));
        assert!(should_skip_magnet_scan(
            false,
            MagnetMode::PickupMeNoMagnet,
            IncludeExclude::Blacklist,
            0
        ));
        assert!(should_skip_magnet_scan(
            false,
            MagnetMode::PickupInventory,
            IncludeExclude::Whitelist,
            0
        ));
        assert!(!should_skip_magnet_scan(
            false,
            MagnetMode::PickupInventory,
            IncludeExclude::Whitelist,
            1
        ));
        assert!(!should_skip_magnet_scan(
            false,
            MagnetMode::PickupMe,
            IncludeExclude::Blacklist,
            0
        ));
    }

    #[test]
    fn magnet_bounds_and_range_check() {
        let p = [10.0, 64.0, -20.0];
        let (min, max) = magnet_bounds(p, 16.0);
        assert_eq!(min, [-6.0, 48.0, -36.0]);
        assert_eq!(max, [26.0, 80.0, -4.0]);
        assert!(is_within_magnet_range(p, [26.0, 64.0, -4.0], 16.0));
        assert!(!is_within_magnet_range(p, [26.1, 64.0, -4.0], 16.0));
    }

    #[test]
    fn terminal_set_cycling_forward_and_backwards() {
        let mut set = TerminalSet::empty();
        assert_eq!(set.next_terminal(None, false), None);

        set.insert(TerminalType::Crafting);
        set.insert(TerminalType::PatternEncoding);
        set.insert(TerminalType::PatternAccess);
        assert_eq!(set.count(), 3);
        assert_eq!(
            set.list(),
            vec![
                TerminalType::Crafting,
                TerminalType::PatternEncoding,
                TerminalType::PatternAccess
            ]
        );

        assert_eq!(
            set.next_terminal(Some(TerminalType::Crafting), false),
            Some(TerminalType::PatternEncoding)
        );
        assert_eq!(
            set.next_terminal(Some(TerminalType::PatternAccess), false),
            Some(TerminalType::Crafting)
        );
        assert_eq!(
            set.next_terminal(Some(TerminalType::Crafting), true),
            Some(TerminalType::PatternAccess)
        );
        assert_eq!(
            set.next_terminal(Some(TerminalType::PatternEncoding), true),
            Some(TerminalType::Crafting)
        );
    }

    #[test]
    fn quantum_link_decision_tree_and_power_drain() {
        assert_eq!(
            evaluate_quantum_link(false, Some(42), Some(1), Some(1), true, 100.0),
            LinkStatus::NoUpgrade
        );
        assert_eq!(
            evaluate_quantum_link(true, None, Some(1), Some(1), true, 100.0),
            LinkStatus::NoSingularity
        );
        assert_eq!(
            evaluate_quantum_link(true, Some(42), None, Some(1), true, 100.0),
            LinkStatus::NotLinked
        );
        assert_eq!(
            evaluate_quantum_link(true, Some(42), Some(1), None, true, 100.0),
            LinkStatus::BridgeNotFound
        );
        assert_eq!(
            evaluate_quantum_link(true, Some(42), Some(1), Some(2), true, 100.0),
            LinkStatus::DifferentNetworks
        );
        assert_eq!(
            evaluate_quantum_link(true, Some(42), Some(1), Some(1), false, 100.0),
            LinkStatus::NotPowered
        );
        assert_eq!(
            evaluate_quantum_link(true, Some(42), Some(1), Some(1), true, 0.0),
            LinkStatus::NotPowered
        );
        assert_eq!(
            evaluate_quantum_link(true, Some(42), Some(1), Some(1), true, 100.0),
            LinkStatus::Valid
        );

        assert_eq!(power_drain_per_tick(LinkStatus::Valid), 22.5);
        assert_eq!(power_drain_per_tick(LinkStatus::NotPowered), 22.5);
        assert_eq!(power_drain_per_tick(LinkStatus::NotLinked), 0.5);

        let (e, drawn) = quantum_power_tick(LinkStatus::Valid, 900.0, 1000.0, 500.0);
        assert!((drawn - 100.0).abs() < 1e-6);
        assert!((e - 977.5).abs() < 1e-6);

        let (e2, drawn2) = quantum_power_tick(LinkStatus::Valid, 10.0, 1000.0, 0.0);
        assert_eq!(drawn2, 0.0);
        assert_eq!(e2, 0.0);
    }

    #[test]
    fn angle_helper_matches_upstream_math() {
        assert!((angle::correct_angle(-10.0) - 350.0).abs() < 1e-4);
        assert!((angle::correct_angle(370.0) - 10.0).abs() < 1e-4);
        assert!((angle::get_angle(0.0, -10.0) - 0.0).abs() < 1e-3); // Top = 0 deg
        assert!((angle::get_angle(10.0, 0.0) - 90.0).abs() < 1e-3); // Right = 90 deg
        assert!((angle::get_angle(0.0, 10.0) - 180.0).abs() < 1e-3); // Bottom = 180 deg
        assert!((angle::get_angle(-10.0, 0.0) - 270.0).abs() < 1e-3); // Left = 270 deg

        assert!((angle::get_x(90, 50) - 50.0).abs() < 1e-3);
        assert!((angle::get_y(0, 50) - 50.0).abs() < 1e-3);

        assert_eq!(angle::selected_sector(0.0, 0.0, 3), None);
        assert_eq!(angle::selected_sector(10.0, -10.0, 3), Some(0)); // ~45 deg -> sector 0
        assert_eq!(angle::selected_sector(10.0, 10.0, 3), Some(1)); // ~135 deg -> sector 1
        assert_eq!(angle::selected_sector(-10.0, 0.0, 3), Some(2)); // ~270 deg -> sector 2
    }

    #[test]
    fn restock_and_stow_math() {
        assert_eq!(restock_needed(10, 64, 100, false), 54);
        assert_eq!(restock_needed(10, 64, 20, false), 20);
        assert_eq!(restock_needed(64, 64, 100, false), 0);
        assert_eq!(restock_needed(0, 64, 100, false), 0);
        assert_eq!(restock_needed(10, 64, 100, true), 0);

        assert_eq!(stow_remaining(64, 64), 0);
        assert_eq!(stow_remaining(64, 20), 44);
        assert_eq!(stow_remaining(16, 100), 0);
    }

    #[test]
    fn terminal_state_upgrades_filters_merge_and_codec_roundtrip() {
        // Pattern encoding terminal cannot accept magnet card until crafting is installed.
        let mut wet = TerminalState::new_for_item(ITEM_PATTERN_ENCODING_TERMINAL);
        assert!(!wet.install_upgrade(ITEM_MAGNET_CARD));
        assert!(wet.install_upgrade(ITEM_QUANTUM_BRIDGE_CARD));
        assert!(!wet.install_upgrade(ITEM_QUANTUM_BRIDGE_CARD));
        wet.singularity_id = Some(987654321);

        let mut wct = TerminalState::new_for_item(AE2_WIRELESS_CRAFTING_TERMINAL);
        assert!(wct.install_upgrade(ITEM_MAGNET_CARD));
        assert_eq!(wct.effective_magnet_mode(), MagnetMode::Off);
        assert_eq!(wct.cycle_magnet(), Some(MagnetMode::PickupInventory));
        assert!(wct.add_filter_item(true, "minecraft:diamond"));
        assert!(!wct.add_filter_item(true, "minecraft:diamond"));
        wct.pickup_mode = IncludeExclude::Blacklist;
        wct.copy_pickup_to_insert();
        assert_eq!(wct.insert_mode, IncludeExclude::Blacklist);
        assert_eq!(wct.insert_filter, vec!["minecraft:diamond".to_string()]);
        wct.insert_mode = IncludeExclude::Whitelist;
        wct.switch_filters();
        assert_eq!(wct.pickup_mode, IncludeExclude::Whitelist);
        assert_eq!(wct.insert_mode, IncludeExclude::Blacklist);
        assert!(wct.remove_filter_item(true, "minecraft:diamond"));
        wct.restock = true;
        wct.energy = 800_000.0;

        let mut wut = TerminalState::new_for_item(ITEM_UNIVERSAL_TERMINAL);
        wut.merge_terminal(&wet, TerminalType::PatternEncoding);
        wut.merge_terminal(&wct, TerminalType::Crafting);
        assert!(wut.installed.has(TerminalType::Crafting));
        assert!(wut.installed.has(TerminalType::PatternEncoding));
        assert!(!wut.installed.has(TerminalType::PatternAccess));
        assert!(wut.has_quantum_card);
        assert!(wut.has_magnet_card);
        assert_eq!(wut.upgrade_count(), MAX_UPGRADE_CARDS);
        assert_eq!(wut.singularity_id, Some(987654321));
        assert!(wut.restock);
        assert_eq!(wut.effective_magnet_mode(), MagnetMode::PickupInventory);
        assert_eq!(wut.cycle_terminal(false), Some(TerminalType::Crafting));

        let encoded = wut.encode();
        let decoded = TerminalState::decode(&encoded, ITEM_UNIVERSAL_TERMINAL);
        assert_eq!(decoded, wut);
    }

    #[test]
    fn charge_rate_upgrade_slots_and_merge_energy_match_upstream() {
        assert_eq!(DEFAULT_TERMINAL_CHARGE_RATE, 800.0);
        assert_eq!(UPGRADE_CARD_MAX_STACK, 1);

        let mut wet = TerminalState::new_for_item(ITEM_PATTERN_ENCODING_TERMINAL);
        assert_eq!(wet.upgrade_slot_count(), 2);
        assert!((wet.charge_rate(0) - 1_600.0).abs() < 1e-6); // 800 * (1 + 1 + 0)
        assert!((wet.charge_rate(2) - 3_200.0).abs() < 1e-6); // 800 * (1 + 1 + 2)
        assert!((wet.max_energy_for_cards(1) - 3_200_000.0).abs() < 1e-6);
        wet.energy = 0.0;

        let mut wat = TerminalState::new_for_item(ITEM_PATTERN_ACCESS_TERMINAL);
        wat.energy = 0.0;

        // Combining two empty terminals produces 0 / 3,200,000 AE (never conjures energy).
        let mut empty_wut = TerminalState::new_for_item(ITEM_UNIVERSAL_TERMINAL);
        empty_wut.energy = 0.0;
        empty_wut.max_energy = 0.0;
        empty_wut.merge_terminal(&wet, TerminalType::PatternEncoding);
        empty_wut.merge_terminal(&wat, TerminalType::PatternAccess);
        assert_eq!(empty_wut.energy, 0.0);
        assert_eq!(empty_wut.max_energy, 3_200_000.0);
        assert_eq!(empty_wut.upgrade_slot_count(), 4);
        assert!((empty_wut.charge_rate(0) - 2_400.0).abs() < 1e-6); // 800 * (1 + 2 + 0)

        // Combining two charged terminals sums energy up to scaled max_energy.
        wet.energy = 1_100_000.0;
        wat.energy = 900_000.0;
        let mut charged_wut = TerminalState::new_for_item(ITEM_UNIVERSAL_TERMINAL);
        charged_wut.energy = 0.0;
        charged_wut.max_energy = 0.0;
        charged_wut.merge_terminal(&wet, TerminalType::PatternEncoding);
        charged_wut.merge_terminal(&wat, TerminalType::PatternAccess);
        assert!((charged_wut.energy - 2_000_000.0).abs() < 1e-6);
        assert!((charged_wut.max_energy - 3_200_000.0).abs() < 1e-6);

        // Adding a 3rd terminal scales max_energy to 4,800,000 AE and sums energy.
        let mut wct = TerminalState::new_for_item(AE2_WIRELESS_CRAFTING_TERMINAL);
        wct.energy = 1_500_000.0;
        charged_wut.merge_terminal(&wct, TerminalType::Crafting);
        assert!((charged_wut.max_energy - 4_800_000.0).abs() < 1e-6);
        assert!((charged_wut.energy - 3_500_000.0).abs() < 1e-6);
        assert_eq!(charged_wut.upgrade_slot_count(), 6);
        assert!((charged_wut.charge_rate(1) - 4_000.0).abs() < 1e-6); // 800 * (1 + 3 + 1)
    }

    #[test]
    fn filter_formatting_validation_and_non_quantum_link_status() {
        let mut st = TerminalState::new_for_item(ITEM_UNIVERSAL_TERMINAL);
        assert_eq!(st.format_filter_list(true), "Allow ([empty])");
        assert!(!st.add_filter_item(true, "BAD ID"));
        assert!(st.add_filter_item(true, "minecraft:stone"));
        assert!(st.add_filter_item(true, "ae2:certus_quartz_crystal"));
        assert_eq!(
            st.format_filter_list(true),
            "Allow (ae2:certus_quartz_crystal, minecraft:stone)"
        );
        st.insert_mode = IncludeExclude::Blacklist;
        assert_eq!(st.format_filter_list(false), "Deny ([empty])");

        // Non-quantum link status paths.
        assert_eq!(st.link_status(None, None, true), LinkStatus::NotLinked);
        assert_eq!(st.link_status(Some(7), None, false), LinkStatus::NotPowered);
        assert_eq!(st.link_status(Some(7), None, true), LinkStatus::Valid);
        st.energy = 0.0;
        assert_eq!(st.link_status(Some(7), None, true), LinkStatus::NotPowered);

        // Quantum link status paths via TerminalState helper.
        st.energy = 500.0;
        st.install_upgrade(ITEM_QUANTUM_BRIDGE_CARD);
        assert_eq!(st.link_status(Some(7), Some(7), true), LinkStatus::NoSingularity);
        st.singularity_id = Some(99);
        assert_eq!(st.link_status(Some(7), Some(8), true), LinkStatus::DifferentNetworks);
        assert_eq!(st.link_status(Some(7), None, true), LinkStatus::BridgeNotFound);
        assert_eq!(st.link_status(Some(7), Some(7), true), LinkStatus::Valid);
    }

    #[test]
    fn combine_and_upgrade_recipe_rules() {
        let combine = WutCombineRule {
            terminal_a_item: ITEM_PATTERN_ACCESS_TERMINAL.into(),
            terminal_b_item: ITEM_PATTERN_ENCODING_TERMINAL.into(),
            terminal_a: TerminalType::PatternAccess,
            terminal_b: TerminalType::PatternEncoding,
        };
        assert_eq!(
            combine.match_items(&[ITEM_PATTERN_ACCESS_TERMINAL, ITEM_PATTERN_ENCODING_TERMINAL]),
            Some((0, 1))
        );
        assert_eq!(
            combine.match_items(&[ITEM_PATTERN_ENCODING_TERMINAL, ITEM_PATTERN_ACCESS_TERMINAL]),
            Some((1, 0))
        );
        assert_eq!(combine.match_items(&[ITEM_PATTERN_ACCESS_TERMINAL]), None);
        assert_eq!(
            combine.match_items(&[
                ITEM_PATTERN_ACCESS_TERMINAL,
                ITEM_PATTERN_ENCODING_TERMINAL,
                AE2_WIRELESS_CRAFTING_TERMINAL
            ]),
            None
        );

        let upgrade = WutUpgradeRule {
            terminal_item: ITEM_PATTERN_ACCESS_TERMINAL.into(),
            terminal: TerminalType::PatternAccess,
        };
        let mut without = TerminalSet::single(TerminalType::Crafting);
        assert_eq!(
            upgrade.match_items(&[
                (ITEM_UNIVERSAL_TERMINAL, without),
                (ITEM_PATTERN_ACCESS_TERMINAL, TerminalSet::empty()),
            ]),
            Some((0, 1))
        );
        without.insert(TerminalType::PatternAccess);
        assert_eq!(
            upgrade.match_items(&[
                (ITEM_UNIVERSAL_TERMINAL, without),
                (ITEM_PATTERN_ACCESS_TERMINAL, TerminalSet::empty()),
            ]),
            None
        );
    }
}
