#[cfg(test)]
#[allow(dead_code)] // Shared rules module also contains constants/methods used by mod/src/game.rs and lib.rs
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn constants_match_upstream_bytecode() {
        assert_eq!(MOD_ID, "ae2importexportcard");
        assert_eq!(ALL_CARD_IDS.len(), 3);
        assert_eq!(SELECTED_INVENTORY_SLOT_COUNT, 40);
        assert_eq!(BASE_FILTER_SLOT_COUNT, 18);
        assert_eq!(FILTER_SLOTS_PER_CAPACITY_CARD, 9);
        assert_eq!(MAX_CAPACITY_CARD_COUNT, 3);
        assert_eq!(MAX_FILTER_SLOT_COUNT, 45);
        assert_eq!(IMPORT_UPGRADE_SLOT_COUNT, 4);
        assert_eq!(EXPORT_UPGRADE_SLOT_COUNT, 5);
        assert_eq!(BLOCK_PICKER_DEFAULT_AMOUNT, 1);
        assert_eq!(BLOCK_PICKER_MAX_AMOUNT, 64);
        assert_eq!(BLOCK_PICKER_AMOUNT_STEPS, [1, 16, 32]);
        assert_eq!(FLUID_BASE_EXPORT_MB, 1_000);
        assert_eq!(FLUID_MAX_EXPORT_MB, 64_000);
        assert_eq!(CURIO_FILTER_MIN, 1);
        assert_eq!(CURIO_FILTER_MAX, 45);
    }

    #[test]
    fn identifier_validation() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(IMPORT_CARD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad:Id"));
        assert!(is_namespaced_id("minecraft:diamond"));
        assert!(is_namespaced_id("ae2:export_bus"));
        assert!(!is_namespaced_id("diamond"));
        assert!(!is_namespaced_id("minecraft:"));
        assert!(!is_namespaced_id(":diamond"));
        assert!(!is_namespaced_id("a:b:c"));
    }

    #[test]
    fn card_kind_and_slot_mapping() {
        assert_eq!(CardKind::from_item_id(IMPORT_CARD_ID), Some(CardKind::Import));
        assert_eq!(CardKind::from_item_id(EXPORT_CARD_ID), Some(CardKind::Export));
        assert_eq!(CardKind::from_item_id(BLOCK_PICKER_CARD_ID), Some(CardKind::BlockPicker));
        assert_eq!(CardKind::from_item_id("minecraft:paper"), None);

        assert_eq!(card_slot_to_inventory_slot(0), Some(0));
        assert_eq!(card_slot_to_inventory_slot(35), Some(35));
        assert_eq!(card_slot_to_inventory_slot(36), Some(100));
        assert_eq!(card_slot_to_inventory_slot(39), Some(103));
        assert_eq!(card_slot_to_inventory_slot(40), None);
    }

    #[test]
    fn upgrade_type_and_compatibility_limits() {
        assert_eq!(UpgradeType::from_id(0), Some(UpgradeType::Import));
        assert_eq!(UpgradeType::from_id(1), Some(UpgradeType::Export));
        assert_eq!(UpgradeType::from_id(2), None);
        assert_eq!(UpgradeType::Import.upgrade_slot_count(), 4);
        assert_eq!(UpgradeType::Export.upgrade_slot_count(), 5);

        let mut imp = CardUpgrades::default();
        assert_eq!(imp.set(UpgradeType::Import, UpgradeKind::Capacity, 5).unwrap(), 3);
        assert_eq!(imp.active_filter_slots(), 45);
        assert_eq!(imp.set(UpgradeType::Import, UpgradeKind::Fuzzy, 2).unwrap(), 1);
        assert_eq!(imp.set(UpgradeType::Import, UpgradeKind::Inverter, 1).unwrap(), 1);
        assert!(imp.is_blacklist());
        assert!(imp.set(UpgradeType::Import, UpgradeKind::Speed, 1).is_err());
        assert!(imp.set(UpgradeType::Import, UpgradeKind::Crafting, 1).is_err());

        let mut exp = CardUpgrades::default();
        assert_eq!(exp.item_export_rate(), 1);
        assert_eq!(exp.fluid_export_rate_mb(), 1_000);
        assert_eq!(exp.set(UpgradeType::Export, UpgradeKind::Speed, 1).unwrap(), 1);
        assert_eq!(exp.item_export_rate(), 64);
        assert_eq!(exp.fluid_export_rate_mb(), 64_000);
        assert_eq!(exp.set(UpgradeType::Export, UpgradeKind::Crafting, 1).unwrap(), 1);
        assert!(exp.set(UpgradeType::Export, UpgradeKind::Inverter, 1).is_err());

        assert_eq!(CardUpgrades::decode(&exp.encode()), exp);
        assert_eq!(CardUpgrades::decode(&imp.encode()), imp);
    }

    #[test]
    fn filter_matching_whitelist_blacklist_and_fuzzy() {
        let filters = vec![FilterKey {
            item_id: "minecraft:iron_pickaxe".into(),
            damage: 0,
            max_damage: 250,
            components_sig: "".into(),
        }];
        let undamaged = FilterKey {
            item_id: "minecraft:iron_pickaxe".into(),
            damage: 0,
            max_damage: 250,
            components_sig: "".into(),
        };
        let half = FilterKey {
            item_id: "minecraft:iron_pickaxe".into(),
            damage: 125,
            max_damage: 250,
            components_sig: "".into(),
        };
        let broken_ish = FilterKey {
            item_id: "minecraft:iron_pickaxe".into(),
            damage: 200,
            max_damage: 250,
            components_sig: "".into(),
        };
        let stone = FilterKey::plain("minecraft:stone");

        // Exact whitelist
        assert!(passes_filter(&undamaged, &filters, FuzzyMode::IgnoreAll, false, false));
        assert!(!passes_filter(&half, &filters, FuzzyMode::IgnoreAll, false, false));
        assert!(!passes_filter(&stone, &filters, FuzzyMode::IgnoreAll, false, false));

        // Exact blacklist (inverted XOR matched)
        assert!(!passes_filter(&undamaged, &filters, FuzzyMode::IgnoreAll, false, true));
        assert!(passes_filter(&half, &filters, FuzzyMode::IgnoreAll, false, true));
        assert!(passes_filter(&stone, &filters, FuzzyMode::IgnoreAll, false, true));

        // Fuzzy ignore all
        assert!(passes_filter(&half, &filters, FuzzyMode::IgnoreAll, true, false));
        assert!(passes_filter(&broken_ish, &filters, FuzzyMode::IgnoreAll, true, false));
        assert!(!passes_filter(&stone, &filters, FuzzyMode::IgnoreAll, true, false));

        // Fuzzy Percent50: filter is 100% (>=0.50); half is 50% (>=0.50); broken_ish is 20% (<0.50)
        assert!(passes_filter(&half, &filters, FuzzyMode::Percent50, true, false));
        assert!(!passes_filter(&broken_ish, &filters, FuzzyMode::Percent50, true, false));
    }

    #[test]
    fn block_picker_clamping_stepping_and_decisions() {
        assert_eq!(clamp_block_picker_amount(-5), 1);
        assert_eq!(clamp_block_picker_amount(0), 1);
        assert_eq!(clamp_block_picker_amount(32), 32);
        assert_eq!(clamp_block_picker_amount(999), 64);

        assert_eq!(step_block_picker_amount(1, 16), 17);
        assert_eq!(step_block_picker_amount(17, 32), 49);
        assert_eq!(step_block_picker_amount(49, 32), 64);
        assert_eq!(step_block_picker_amount(10, -32), 1);

        let mut cfg = ServerConfig::default();
        assert_eq!(
            plan_block_pick(true, "minecraft:stone", false, true, 32, 64, &cfg, 100),
            BlockPickDecision::Extract {
                item_id: "minecraft:stone".into(),
                count: 32,
            }
        );
        // Capped by available amount
        assert_eq!(
            plan_block_pick(true, "minecraft:stone", false, true, 32, 64, &cfg, 12),
            BlockPickDecision::Extract {
                item_id: "minecraft:stone".into(),
                count: 12,
            }
        );
        // Capped by item max stack size (e.g. pearl = 16)
        assert_eq!(
            plan_block_pick(true, "minecraft:ender_pearl", false, true, 64, 16, &cfg, 50),
            BlockPickDecision::Extract {
                item_id: "minecraft:ender_pearl".into(),
                count: 16,
            }
        );
        // Blocked by non-survival, duplicate, no free slot, or server config
        assert_eq!(
            plan_block_pick(false, "minecraft:stone", false, true, 16, 64, &cfg, 50),
            BlockPickDecision::Ignore
        );
        assert_eq!(
            plan_block_pick(true, "minecraft:stone", true, true, 16, 64, &cfg, 50),
            BlockPickDecision::Ignore
        );
        assert_eq!(
            plan_block_pick(true, "minecraft:stone", false, false, 16, 64, &cfg, 50),
            BlockPickDecision::Ignore
        );
        cfg.block_item("minecraft:stone").unwrap();
        assert_eq!(
            plan_block_pick(true, "minecraft:stone", false, true, 16, 64, &cfg, 50),
            BlockPickDecision::Ignore
        );
    }

    #[test]
    fn capacity_gates_filter_count() {
        let mut card = CardConfig::default();
        for i in 0..18 {
            card.add_filter(&format!("minecraft:item_{i}")).unwrap();
        }
        assert!(card.add_filter("minecraft:item_18").is_err());
        card.upgrades.set(UpgradeType::Import, UpgradeKind::Capacity, 1).unwrap();
        assert_eq!(card.upgrades.active_filter_slots(), 27);
        assert!(card.add_filter("minecraft:item_18").unwrap());
        assert_eq!(card.active_filters().len(), 19);

        // Lowering capacity hides filters beyond unlocked slots without deleting them.
        card.upgrades.set(UpgradeType::Import, UpgradeKind::Capacity, 0).unwrap();
        assert_eq!(card.active_filters().len(), 18);
        assert_eq!(card.filters.len(), 19);
    }

    #[test]
    fn import_export_planning_and_buffer_conservation() {
        let mut buf = NetworkBuffer::new();
        buf.insert("minecraft:cobblestone", 20);
        assert_eq!(buf.total_items(), 20);

        let mut import_card = CardConfig::default();
        import_card.add_filter("minecraft:cobblestone").unwrap();
        import_card.set_import_slot(0, true).unwrap();

        assert_eq!(
            plan_import_slot(1, &FilterKey::plain("minecraft:cobblestone"), 16, &import_card),
            16
        );
        assert_eq!(
            plan_import_slot(0, &FilterKey::plain("minecraft:cobblestone"), 16, &import_card),
            0
        );
        assert_eq!(
            plan_import_slot(1, &FilterKey::plain("minecraft:dirt"), 16, &import_card),
            0
        );

        let mut export_card = CardConfig::default();
        export_card.add_filter("minecraft:cobblestone").unwrap();
        export_card.set_export_slot(1, 32).unwrap();
        let server_cfg = ServerConfig::default();

        // Without speed card -> 1 item per step
        assert_eq!(
            plan_export_slot(32, None, 0, 64, &export_card, &server_cfg, |id| buf.amount(id)),
            Some(("minecraft:cobblestone".into(), 1))
        );
        // With speed card -> capped by available buffer (20)
        export_card.upgrades.set(UpgradeType::Export, UpgradeKind::Speed, 1).unwrap();
        assert_eq!(
            plan_export_slot(32, None, 0, 64, &export_card, &server_cfg, |id| buf.amount(id)),
            Some(("minecraft:cobblestone".into(), 20))
        );
        let moved = buf.extract("minecraft:cobblestone", 20);
        assert_eq!(moved, 20);
        assert!(buf.is_empty());
        assert_eq!(
            plan_export_slot(32, None, 0, 64, &export_card, &server_cfg, |id| buf.amount(id)),
            None
        );
    }

    #[test]
    fn server_config_blocklists() {
        let mut cfg = ServerConfig::default();
        assert!(cfg.allows_export_energy());
        cfg.allow_energy_export = false;
        assert!(!cfg.allows_export_energy());

        assert!(cfg.block_item("minecraft:diamond").unwrap());
        assert!(!cfg.block_item("minecraft:diamond").unwrap());
        assert!(cfg.block_item("not_namespaced").is_err());
        assert!(!cfg.allows_export_item("minecraft:diamond"));
        assert!(cfg.allows_export_item("minecraft:stone"));
        assert!(cfg.unblock_item("minecraft:diamond"));
        assert!(cfg.allows_export_item("minecraft:diamond"));

        assert!(cfg.block_fluid("minecraft:lava").unwrap());
        assert!(!cfg.allows_export_fluid("minecraft:lava"));
        assert!(cfg.unblock_fluid("minecraft:lava"));
        assert!(cfg.allows_export_fluid("minecraft:lava"));
    }

    #[test]
    fn filter_and_curio_string_roundtrips() {
        let mut card = CardConfig::default();
        card.add_filter("minecraft:stone").unwrap();
        card.add_filter("minecraft:torch").unwrap();
        card.set_curio_slot("curio:0", 18);
        card.set_curio_slot("ring:1", 99); // clamped to 45
        card.set_curio_slot("belt:0", 0); // ignored

        assert_eq!(
            CardConfig::decode_filters(&card.encode_filters()),
            vec!["minecraft:stone".to_string(), "minecraft:torch".to_string()]
        );
        let decoded_curio = CardConfig::decode_curio_slots(&card.encode_curio_slots());
        assert_eq!(decoded_curio.get("curio:0"), Some(&18));
        assert_eq!(decoded_curio.get("ring:1"), Some(&45));
        assert_eq!(decoded_curio.get("belt:0"), None);
    }

    #[test]
    fn self_import_protection_blocks_all_card_items() {
        let mut blacklist = CardConfig::default();
        blacklist.upgrades.set(UpgradeType::Import, UpgradeKind::Inverter, 1).unwrap();
        assert!(blacklist.upgrades.is_blacklist());
        for id in ALL_CARD_IDS {
            assert!(is_protected_from_import(id));
            assert_eq!(plan_import_slot(1, &FilterKey::plain(id), 1, &blacklist), 0);
        }
        assert!(!is_protected_from_import("minecraft:cobblestone"));
        assert_eq!(
            plan_import_slot(1, &FilterKey::plain("minecraft:cobblestone"), 16, &blacklist),
            16
        );
    }

    #[test]
    fn prune_curio_slots_for_capacity_drops_only_out_of_range() {
        let mut card = CardConfig::default();
        card.upgrades.set(UpgradeType::Export, UpgradeKind::Capacity, 2).unwrap();
        assert_eq!(card.upgrades.active_filter_slots(), 36);
        card.set_curio_slot("curio:0", 18);
        card.set_curio_slot("ring:0", 27);
        card.set_curio_slot("belt:0", 36);

        card.upgrades.set(UpgradeType::Export, UpgradeKind::Capacity, 0).unwrap();
        assert_eq!(card.upgrades.active_filter_slots(), 18);
        let pruned = card.prune_curio_slots_for_capacity();
        assert_eq!(pruned, 2);
        assert_eq!(card.selected_curio_slots.get("curio:0"), Some(&18));
        assert_eq!(card.selected_curio_slots.get("ring:0"), None);
        assert_eq!(card.selected_curio_slots.get("belt:0"), None);
    }

    #[test]
    fn server_config_toml_roundtrips_and_counts_warnings() {
        let mut cfg = ServerConfig::default();
        cfg.allow_energy_export = false;
        cfg.block_item("minecraft:tnt").unwrap();
        cfg.block_item("minecraft:bedrock").unwrap();
        cfg.block_fluid("minecraft:lava").unwrap();

        let toml = cfg.to_toml();
        assert!(toml.contains("allowEnergyExport = false"));
        assert!(toml.contains("blockedItems = [\"minecraft:bedrock\", \"minecraft:tnt\"]"));
        assert!(toml.contains("blockedFluids = [\"minecraft:lava\"]"));

        let (parsed, warnings) = ServerConfig::parse_toml(&toml);
        assert_eq!(warnings, 0);
        assert_eq!(parsed, cfg);

        let (dirty, warn_count) = ServerConfig::parse_toml(
            "allowEnergyExport = maybe\nblockedItems = [\"bad_id\", \"minecraft:stone\"]\nunknownKey = 1\n",
        );
        assert_eq!(warn_count, 3);
        assert!(dirty.allow_energy_export);
        assert_eq!(dirty.blocked_items, vec!["minecraft:stone".to_string()]);
    }

    #[test]
    fn fuzzy_export_matches_buffer_keys_and_respects_blocklist() {
        let mut card = CardConfig::default();
        card.upgrades.set(UpgradeType::Export, UpgradeKind::Fuzzy, 1).unwrap();
        card.upgrades.set(UpgradeType::Export, UpgradeKind::Speed, 1).unwrap();
        card.fuzzy_mode = FuzzyMode::Percent50;
        card.add_filter("minecraft:iron_pickaxe").unwrap();

        let damaged_ok = FilterKey {
            item_id: "minecraft:iron_pickaxe".into(),
            damage: 100,
            max_damage: 250,
            components_sig: "".into(),
        };
        let damaged_low = FilterKey {
            item_id: "minecraft:iron_pickaxe".into(),
            damage: 200,
            max_damage: 250,
            components_sig: "".into(),
        };

        let mut cfg = ServerConfig::default();
        assert_eq!(
            plan_export_slot_with_keys(
                1,
                None,
                0,
                1,
                &card,
                &cfg,
                |id| if id == "minecraft:iron_pickaxe" { 2 } else { 0 },
                &[damaged_low.clone()],
            ),
            None
        );
        assert_eq!(
            plan_export_slot_with_keys(
                1,
                None,
                0,
                1,
                &card,
                &cfg,
                |id| if id == "minecraft:iron_pickaxe" { 2 } else { 0 },
                &[damaged_ok.clone()],
            ),
            Some(("minecraft:iron_pickaxe".into(), 1))
        );
        cfg.block_item("minecraft:iron_pickaxe").unwrap();
        assert_eq!(
            plan_export_slot_with_keys(
                1,
                None,
                0,
                1,
                &card,
                &cfg,
                |_| 2,
                &[damaged_ok],
            ),
            None
        );
    }

    #[test]
    fn conditional_data_pack_files_gate_and_use_mc_26_4_1_schema() {
        assert!(conditional_data_pack_files(false).is_empty());
        let files = conditional_data_pack_files(true);
        assert_eq!(files.len(), 6);
        for (key, bytes) in &files {
            assert!(!key.ends_with(".json"));
            let text = std::str::from_utf8(bytes).unwrap();
            if key.starts_with("recipe/") {
                assert!(text.contains("\"type\": \"minecraft:crafting_shaped\""));
                assert!(text.contains("\"category\": \"misc\""));
                assert!(text.contains("\"R\": \"minecraft:redstone_block\""));
                assert!(!text.contains("{ \"item\":"), "must use flat string keys: {key}");
            } else if key.starts_with("advancement/") {
                assert!(text.contains("\"rewards\""));
                assert!(text.contains("\"recipes\""));
                assert!(text.contains("\"items\": \"minecraft:redstone_block\""));
            } else {
                panic!("unexpected overlay key: {key}");
            }
        }
    }

    #[test]
    fn all_fuzzy_mode_thresholds_behave_as_expected() {
        let full = FilterKey {
            item_id: "minecraft:diamond_sword".into(),
            damage: 0,
            max_damage: 100,
            components_sig: String::new(),
        };
        let p99 = FilterKey { damage: 1, ..full.clone() };
        let p98 = FilterKey { damage: 2, ..full.clone() };
        let p75 = FilterKey { damage: 25, ..full.clone() };
        let p74 = FilterKey { damage: 26, ..full.clone() };
        let p25 = FilterKey { damage: 75, ..full.clone() };
        let p24 = FilterKey { damage: 76, ..full.clone() };

        assert!(full.fuzzy_equals(&p99, FuzzyMode::Percent99));
        assert!(!full.fuzzy_equals(&p98, FuzzyMode::Percent99));
        assert!(full.fuzzy_equals(&p75, FuzzyMode::Percent75));
        assert!(!full.fuzzy_equals(&p74, FuzzyMode::Percent75));
        assert!(full.fuzzy_equals(&p25, FuzzyMode::Percent25));
        assert!(!full.fuzzy_equals(&p24, FuzzyMode::Percent25));
    }
}
