#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::BTreeSet;

    #[test]
    fn smoke_mod_id_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("CableTiers"));
    }

    #[test]
    fn enumerates_and_roundtrips_all_388_blocks() {
        let paths = all_block_paths();
        assert_eq!(paths.len(), TOTAL_BLOCKS);
        assert_eq!(paths.len(), 388);

        let unique: BTreeSet<&String> = paths.iter().collect();
        assert_eq!(unique.len(), 388, "duplicate block paths generated");

        for path in &paths {
            let full = format!("{MOD_ID}:{path}");
            let (tier, ctype, color) = parse_block_id(&full)
                .unwrap_or_else(|| panic!("failed to parse block id {full}"));
            assert_eq!(block_id(tier, ctype, color), full);
            assert!(is_valid_id(&full));
        }

        // Reject invalid/foreign IDs
        assert!(parse_block_id("refinedstorage:elite_exporter").is_none());
        assert!(parse_block_id("cabletiers:gray_elite_exporter").is_none()); // gray is default
        assert!(parse_block_id("cabletiers:light_blue_elite_autocrafter").is_none()); // light_blue is default
        assert!(parse_block_id("cabletiers:red_elite_interface").is_none()); // interface not colorable
    }

    #[test]
    fn exact_default_config_energy_and_speed() {
        // USAGE_MAP
        assert_eq!(energy_usage(Tier::Elite, CableType::Importer), 4);
        assert_eq!(energy_usage(Tier::Elite, CableType::Exporter), 4);
        assert_eq!(energy_usage(Tier::Elite, CableType::Destructor), 5);
        assert_eq!(energy_usage(Tier::Elite, CableType::Constructor), 5);
        assert_eq!(energy_usage(Tier::Elite, CableType::DiskInterface), 7);
        assert_eq!(energy_usage(Tier::Elite, CableType::Autocrafter), 5);
        assert_eq!(energy_usage(Tier::Elite, CableType::Interface), 5);

        assert_eq!(energy_usage(Tier::Ultra, CableType::Importer), 8);
        assert_eq!(energy_usage(Tier::Ultra, CableType::DiskInterface), 11);
        assert_eq!(energy_usage(Tier::Ultra, CableType::Autocrafter), 9);

        assert_eq!(energy_usage(Tier::Mega, CableType::Exporter), 16);
        assert_eq!(energy_usage(Tier::Mega, CableType::DiskInterface), 19);
        assert_eq!(energy_usage(Tier::Mega, CableType::Interface), 17);

        for ctype in CableType::ALL {
            assert_eq!(energy_usage(Tier::Creative, ctype), 0);
        }

        // SPEED_MAP
        assert_eq!(speed(Tier::Elite, CableType::Importer), 2);
        assert_eq!(speed(Tier::Ultra, CableType::Exporter), 5);
        assert_eq!(speed(Tier::Mega, CableType::Constructor), 8);
        assert_eq!(speed(Tier::Creative, CableType::Destructor), 15_000);
        assert_eq!(speed(Tier::Creative, CableType::Autocrafter), 100);
        assert_eq!(speed(Tier::Mega, CableType::DiskInterface), 0);
        assert_eq!(speed(Tier::Mega, CableType::Interface), 0);
    }

    #[test]
    fn exact_slot_counts_and_stack_upgrades() {
        assert_eq!(Tier::Elite.filter_slots_count(), 18);
        assert_eq!(Tier::Ultra.filter_slots_count(), 36);
        assert_eq!(Tier::Mega.filter_slots_count(), 54);
        assert_eq!(Tier::Creative.filter_slots_count(), 54);

        assert_eq!(Tier::Elite.interface_slots_count(), 18);
        assert_eq!(Tier::Ultra.interface_slots_count(), 27);
        assert_eq!(Tier::Mega.interface_slots_count(), 27);
        assert_eq!(Tier::Creative.interface_slots_count(), 27);

        assert_eq!(Tier::Elite.player_inventory_y(), 73);
        assert_eq!(Tier::Ultra.player_inventory_y(), 109);
        assert_eq!(Tier::Mega.player_inventory_y(), 145);

        assert!(!has_stack_upgrade_integrated(Tier::Elite, CableType::Importer));
        assert!(has_stack_upgrade_integrated(Tier::Ultra, CableType::Importer));
        assert!(has_stack_upgrade_integrated(Tier::Mega, CableType::Exporter));
        assert!(has_stack_upgrade_integrated(Tier::Mega, CableType::Constructor));
        assert!(has_stack_upgrade_integrated(Tier::Mega, CableType::DiskInterface));
        assert!(!has_stack_upgrade_integrated(Tier::Mega, CableType::Destructor));
    }

    #[test]
    fn interface_transfer_quota_matches_upstream() {
        assert_eq!(transfer_quota_multiplier(Tier::Elite), 50);
        assert_eq!(transfer_quota_multiplier(Tier::Ultra), 100);
        assert_eq!(transfer_quota_multiplier(Tier::Mega), 200);
        assert_eq!(transfer_quota_multiplier(Tier::Creative), i64::MAX as u64);

        assert_eq!(interface_transfer_quota(Tier::Elite, 64), 3200);
        assert_eq!(interface_transfer_quota(Tier::Ultra, 64), 6400);
        assert_eq!(interface_transfer_quota(Tier::Mega, 64), 12800);
        assert_eq!(interface_transfer_quota(Tier::Creative, 64), i64::MAX as u64);
    }

    #[test]
    fn autocrafter_tick_rate_matches_upstream() {
        // Elite speed=2: [10,8,6,4,2,0] / 2 = [5,4,3,2,1,0]
        assert_eq!(autocrafter_tick_rate(0, Tier::Elite), 5);
        assert_eq!(autocrafter_tick_rate(1, Tier::Elite), 4);
        assert_eq!(autocrafter_tick_rate(2, Tier::Elite), 3);
        assert_eq!(autocrafter_tick_rate(3, Tier::Elite), 2);
        assert_eq!(autocrafter_tick_rate(4, Tier::Elite), 1);
        assert_eq!(autocrafter_tick_rate(5, Tier::Elite), 0);

        // Ultra speed=5: [2,1,1,0,0,0]
        assert_eq!(autocrafter_tick_rate(0, Tier::Ultra), 2);
        assert_eq!(autocrafter_tick_rate(1, Tier::Ultra), 1);
        assert_eq!(autocrafter_tick_rate(3, Tier::Ultra), 0);

        // Mega speed=8: [1,1,0,0,0,0]
        assert_eq!(autocrafter_tick_rate(0, Tier::Mega), 1);
        assert_eq!(autocrafter_tick_rate(2, Tier::Mega), 0);

        // Creative speed=100: instant (0) at all upgrade counts
        for u in 0..=4 {
            assert_eq!(autocrafter_tick_rate(u, Tier::Creative), 0);
        }
    }

    #[test]
    fn effective_transfer_rates_scale_with_tier_and_upgrades() {
        let elite_base = effective_items_per_cycle(Tier::Elite, CableType::Exporter, 0, false);
        let elite_stack = effective_items_per_cycle(Tier::Elite, CableType::Exporter, 0, true);
        let ultra_base = effective_items_per_cycle(Tier::Ultra, CableType::Exporter, 0, false);
        let mega_max = effective_items_per_cycle(Tier::Mega, CableType::Exporter, 4, false);
        assert_eq!(elite_base, 2);
        assert_eq!(elite_stack, 128);
        assert_eq!(ultra_base, 320); // 64 (integrated stack) * 5
        assert_eq!(mega_max, 64 * 8 * 5);
    }

    #[test]
    fn recoloring_handles_default_and_non_colorable_blocks() {
        assert_eq!(
            recolored_block_id("cabletiers:elite_exporter", "minecraft:red_dye").as_deref(),
            Some("cabletiers:red_elite_exporter")
        );
        // Recoloring back to default color (gray for exporter) omits prefix
        assert_eq!(
            recolored_block_id("cabletiers:red_elite_exporter", "minecraft:gray_dye").as_deref(),
            Some("cabletiers:elite_exporter")
        );
        // Same color returns None
        assert!(recolored_block_id("cabletiers:elite_exporter", "minecraft:gray_dye").is_none());
        // Autocrafter default is light_blue
        assert_eq!(
            recolored_block_id("cabletiers:blue_mega_autocrafter", "minecraft:light_blue_dye").as_deref(),
            Some("cabletiers:mega_autocrafter")
        );
        // Interface cannot be recolored
        assert!(recolored_block_id("cabletiers:ultra_interface", "minecraft:red_dye").is_none());
        // Non-dye item returns None
        assert!(recolored_block_id("cabletiers:elite_exporter", "minecraft:iron_ingot").is_none());
    }

    #[test]
    fn import_mode_evaluates_all_five_modes() {
        assert!(!ImportMode::DontImport.should_import(true, true, true));
        assert!(ImportMode::ImportEverything.should_import(false, false, false));
        assert!(ImportMode::ImportPatternOutputs.should_import(true, false, false));
        assert!(!ImportMode::ImportPatternOutputs.should_import(false, true, true));
        assert!(ImportMode::ImportRequestedResources.should_import(false, true, false));
        assert!(!ImportMode::ImportRequestedResources.should_import(false, false, true));
        assert!(ImportMode::ImportRequestedResourcesDeep.should_import(false, false, true));
        assert!(!ImportMode::ImportRequestedResourcesDeep.should_import(true, false, false));

        // Cycling covers all 5 variants and wraps back
        let mut mode = ImportMode::DontImport;
        for _ in 0..5 {
            mode = mode.next();
        }
        assert_eq!(mode, ImportMode::DontImport);
    }

    #[test]
    fn advanced_filter_supports_tags_fuzzy_capacity_and_modes() {
        let mut f = AdvancedFilter::new(Tier::Elite);
        assert_eq!(f.max_slots, 18);
        assert!(f.add(FilterEntry::Tag("c:ingots".into())));
        assert!(!f.add(FilterEntry::Tag("c:ingots".into()))); // dedup
        assert!(f.add(FilterEntry::Item("minecraft:diamond".into())));

        let mut tags = BTreeSet::new();
        tags.insert("c:ingots".to_string());
        assert!(f.matches("minecraft:iron_ingot", &tags));
        assert!(f.matches("minecraft:diamond", &BTreeSet::new()));
        assert!(!f.matches("minecraft:cobblestone", &BTreeSet::new()));

        f.mode = FilterMode::Blocklist;
        assert!(!f.matches("minecraft:iron_ingot", &tags));
        assert!(f.matches("minecraft:cobblestone", &BTreeSet::new()));

        // Enforce tier slot cap
        f.clear();
        for i in 0..25 {
            f.add(FilterEntry::Item(format!("minecraft:item_{i}")));
        }
        assert_eq!(f.entries.len(), 18);

        // Scheduling modes
        let mut cursor = 0;
        let mut seed = 1;
        assert_eq!(f.pick_index(4, SchedulingMode::Default, &mut cursor, &mut seed), Some(0));
        assert_eq!(
            (0..5)
                .map(|_| f.pick_index(4, SchedulingMode::RoundRobin, &mut cursor, &mut seed).unwrap())
                .collect::<Vec<_>>(),
            vec![0, 1, 2, 3, 0]
        );
        let r1 = f.pick_index(10, SchedulingMode::Random, &mut cursor, &mut seed).unwrap();
        assert!(r1 < 10);
    }

    #[test]
    fn sided_input_config_overrides_and_defaults() {
        let mut cfg = SidedInputConfig::default();
        assert_eq!(cfg.resolve(0, Direction::North), Direction::North);
        cfg.set(0, Some(Direction::Up));
        cfg.set(2, Some(Direction::West));
        assert_eq!(cfg.resolve(0, Direction::North), Direction::Up);
        assert_eq!(cfg.resolve(1, Direction::North), Direction::North);
        assert_eq!(cfg.resolve(2, Direction::North), Direction::West);
        cfg.set(0, None);
        assert_eq!(cfg.resolve(0, Direction::North), Direction::North);
    }

    #[test]
    fn node_state_tick_and_mode_cycling() {
        let mut node = NodeState::new(Tier::Mega, CableType::Autocrafter, None, Direction::East);
        assert!(node.step_tick()); // Mega autocrafter rate=1t
        node.locked = true;
        assert!(!node.step_tick());
        node.locked = false;
        assert!(node.cycle_mode().contains("import_pattern_outputs"));
        assert!(node.summary([10, 64, -5]).contains("mega_autocrafter"));
        assert!(node.summary([10, 64, -5]).contains("patterns=54"));
    }

    #[test]
    fn direction_offsets_and_opposites() {
        for d in Direction::ALL {
            assert_eq!(d.opposite().opposite(), d);
            assert_eq!(d.opposite().step(d.step([3, 4, 5])), [3, 4, 5]);
        }
    }

    #[test]
    fn filter_entry_parses_slash_tags_and_rejects_malformed() {
        assert_eq!(
            FilterEntry::parse("#c:ingots/iron"),
            Some(FilterEntry::Tag("c:ingots/iron".into()))
        );
        assert_eq!(
            FilterEntry::parse("#minecraft:logs_that_burn"),
            Some(FilterEntry::Tag("minecraft:logs_that_burn".into()))
        );
        assert_eq!(
            FilterEntry::parse("cabletiers:mega_exporter"),
            Some(FilterEntry::Item("cabletiers:mega_exporter".into()))
        );
        assert!(FilterEntry::parse("").is_none());
        assert!(FilterEntry::parse("#").is_none());
        assert!(FilterEntry::parse("#c:/bad").is_none());
        assert!(FilterEntry::parse("#c:bad/").is_none());
        assert!(FilterEntry::parse("#c:a//b").is_none());
        assert!(FilterEntry::parse("UPPER:item").is_none());
        assert!(FilterEntry::parse("a:b:c").is_none());
    }

    #[test]
    fn disk_interface_and_interface_state_properties_match_registry() {
        for ct in CableType::ALL {
            match ct {
                CableType::DiskInterface => {
                    assert!(!ct.has_active_property());
                    assert!(!ct.has_direction_property());
                    assert_eq!(ct.default_color(), Some(Color::LightBlue));
                }
                CableType::Interface => {
                    assert!(ct.has_active_property());
                    assert!(!ct.has_direction_property());
                    assert_eq!(ct.default_color(), None);
                }
                CableType::Autocrafter => {
                    assert!(ct.has_active_property());
                    assert!(ct.has_direction_property());
                    assert_eq!(ct.default_color(), Some(Color::LightBlue));
                }
                CableType::Constructor | CableType::Destructor => {
                    assert!(ct.has_active_property());
                    assert!(ct.has_direction_property());
                    assert_eq!(ct.default_color(), Some(Color::Gray));
                }
                CableType::Importer | CableType::Exporter => {
                    assert!(!ct.has_active_property());
                    assert!(ct.has_direction_property());
                    assert_eq!(ct.default_color(), Some(Color::Gray));
                }
            }
        }
    }
}
