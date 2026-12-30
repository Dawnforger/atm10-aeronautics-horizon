#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::BTreeMap;

    #[test]
    fn ids_and_counts_match_source_jar() {
        assert_eq!(MOD_ID, "logisticsnetworks");
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert_eq!(BLOCK_IDS.len(), 2);
        assert_eq!(ITEM_IDS.len(), 23);
        assert_eq!(FILTER_IDS.len(), 10);
        assert_eq!(UPGRADE_IDS.len(), 8);
        assert_eq!(CHANNELS_PER_NODE, 9);
        assert_eq!(UPGRADE_SLOTS_PER_NODE, 4);
        assert_eq!(FILTER_SLOTS_PER_CHANNEL, 6);
        assert_eq!(SERVER_RACK_ROWS, 3);
        assert_eq!(BASE_FILTER_SLOT_COUNT, 45);
    }

    #[test]
    fn upgrade_limits_match_json_table() {
        assert_eq!(UpgradeTier::None.min_ticks(), 20);
        assert_eq!(UpgradeTier::None.batch_limit(ChannelType::Item), 8);
        assert_eq!(UpgradeTier::None.batch_limit(ChannelType::Fluid), 500);
        assert_eq!(UpgradeTier::None.batch_limit(ChannelType::Energy), 2_000);

        assert_eq!(UpgradeTier::Iron.min_ticks(), 10);
        assert_eq!(UpgradeTier::Iron.batch_limit(ChannelType::Item), 16);
        assert_eq!(UpgradeTier::Iron.batch_limit(ChannelType::Fluid), 1_000);
        assert_eq!(UpgradeTier::Iron.batch_limit(ChannelType::Energy), 10_000);

        assert_eq!(UpgradeTier::Gold.min_ticks(), 5);
        assert_eq!(UpgradeTier::Gold.batch_limit(ChannelType::Item), 32);
        assert_eq!(UpgradeTier::Gold.batch_limit(ChannelType::Fluid), 5_000);
        assert_eq!(UpgradeTier::Gold.batch_limit(ChannelType::Energy), 50_000);

        assert_eq!(UpgradeTier::Diamond.min_ticks(), 1);
        assert_eq!(UpgradeTier::Diamond.batch_limit(ChannelType::Item), 64);
        assert_eq!(UpgradeTier::Diamond.batch_limit(ChannelType::Fluid), 20_000);
        assert_eq!(UpgradeTier::Diamond.batch_limit(ChannelType::Energy), 250_000);

        assert_eq!(UpgradeTier::Netherite.min_ticks(), 1);
        assert_eq!(UpgradeTier::Netherite.batch_limit(ChannelType::Item), 10_000);
        assert_eq!(UpgradeTier::Netherite.batch_limit(ChannelType::Fluid), 1_000_000);
        assert_eq!(UpgradeTier::Netherite.batch_limit(ChannelType::Energy), i32::MAX);
    }

    #[test]
    fn upgrade_loadout_upgrades_tier_in_place_and_rejects_downgrade() {
        let mut load = UpgradeLoadout::default();
        assert_eq!(load.tier(), UpgradeTier::None);
        assert!(load.install("iron_upgrade").is_ok());
        assert_eq!(load.tier(), UpgradeTier::Iron);
        assert!(load.install("iron_upgrade").is_err());
        assert!(load.install("diamond_upgrade").is_ok());
        assert_eq!(load.tier(), UpgradeTier::Diamond);
        assert!(load.install("gold_upgrade").is_err());
        assert!(load.install("dimensional_upgrade").is_ok());
        assert!(load.has_dimensional());
        assert!(load.install("mekanism_chemical_upgrade").is_ok());
        assert!(load.has_chemical());
        assert!(load.install("ars_source_upgrade").is_ok());
        assert!(load.has_source());
        assert!(load.install("network_upgrade").is_err(), "4 slots full");
    }

    #[test]
    fn redstone_mode_gates_signals() {
        assert!(RedstoneMode::Ignored.allows(0));
        assert!(RedstoneMode::Ignored.allows(15));
        assert!(!RedstoneMode::High.allows(0));
        assert!(RedstoneMode::High.allows(1));
        assert!(RedstoneMode::Low.allows(0));
        assert!(!RedstoneMode::Low.allows(7));
    }

    #[test]
    fn filter_rules_cover_all_predicates() {
        let stone = FilterCandidate {
            id: "minecraft:stone",
            display_name: "Smooth Stone",
            tags: &["c:stones"],
            durability_ratio: Some(0.5),
            source_slot: Some(2),
            nbt_pairs: &[("tier", "alpha")],
        };

        assert!(FilterRule::ItemList {
            blacklist: false,
            items: vec!["minecraft:stone".into()],
        }
        .matches(&stone));
        assert!(!FilterRule::ItemList {
            blacklist: true,
            items: vec!["minecraft:stone".into()],
        }
        .matches(&stone));

        assert!(FilterRule::Mod {
            blacklist: false,
            namespaces: vec!["minecraft".into()],
        }
        .matches(&stone));
        assert!(!FilterRule::Mod {
            blacklist: false,
            namespaces: vec!["ae2".into()],
        }
        .matches(&stone));

        assert!(FilterRule::Tag {
            blacklist: false,
            tags: vec!["c:stones".into()],
        }
        .matches(&stone));
        assert!(FilterRule::Name {
            blacklist: false,
            substring: "smooth".into(),
            scope: NameMatchScope::Name,
        }
        .matches(&stone));
        assert!(FilterRule::Durability {
            blacklist: false,
            min_ratio: 0.25,
            max_ratio: 0.75,
        }
        .matches(&stone));
        assert!(FilterRule::Slot { slots: vec![1, 2, 3] }.matches(&stone));
        assert!(FilterRule::Nbt {
            blacklist: false,
            match_all: true,
            rules: vec![("tier".into(), "alpha".into())],
        }
        .matches(&stone));

        let rules = vec![
            FilterRule::Mod {
                blacklist: false,
                namespaces: vec!["minecraft".into()],
            },
            FilterRule::Slot { slots: vec![9] },
        ];
        assert!(filters_match(FilterMode::MatchAny, &rules, &stone));
        assert!(!filters_match(FilterMode::MatchAll, &rules, &stone));
        assert!(filters_match(FilterMode::MatchAll, &[], &stone));
    }

    #[test]
    fn stock_limit_and_amount_cap() {
        assert_eq!(compute_stock_allowed(10, 16, 8), 6);
        assert_eq!(compute_stock_allowed(20, 16, 8), 0);
        assert_eq!(compute_stock_allowed(0, 0, 8), 8);

        let mut ch = ChannelConfig::default();
        ch.batch_size = 64;
        ch.filters.push(FilterRule::Amount {
            min_batch: None,
            max_batch: Some(12),
            stock_target: None,
        });
        assert_eq!(ch.effective_batch(UpgradeTier::Diamond), 12);
    }

    #[test]
    fn backoff_ramps_on_failure_and_decays_on_success() {
        let mut b = BackoffState::default();
        assert!(b.is_ready(20, 20));
        b.record_attempt(20, ChannelType::Item, 20, UpgradeTier::None, false, true, 40);
        assert!(b.backoff_ticks > 20.0);
        let first = b.backoff_ticks;
        b.record_attempt(50, ChannelType::Item, 20, UpgradeTier::None, false, true, 40);
        assert!(b.backoff_ticks > first);
        assert!(b.backoff_ticks <= 40.0);

        // Energy backoff is capped at 5.0
        let mut e = BackoffState::default();
        for i in 0..10 {
            e.record_attempt(i * 10, ChannelType::Energy, 1, UpgradeTier::None, false, true, 40);
        }
        assert!(e.backoff_ticks <= BACKOFF_MAX_TICKS_ENERGY);

        // Success decays back toward base delay
        b.backoff_ticks = 39.0;
        b.record_attempt(100, ChannelType::Item, 20, UpgradeTier::None, true, true, 40);
        assert!((b.backoff_ticks - 20.0).abs() < 0.001);
    }

    #[test]
    fn distribution_modes_order_targets_deterministically() {
        let mk = |id, pos, prio| TargetCandidate {
            node_id: id,
            pos,
            dimension: "minecraft:overworld".into(),
            priority: prio,
            io_side: Side::Up,
            channel_index: 0,
        };
        let list = vec![
            mk(1, [10, 64, 0], 5),
            mk(2, [2, 64, 0], 5),
            mk(3, [5, 64, 0], 10),
        ];

        let prio = order_targets(list.clone(), [0, 64, 0], DistributionMode::Priority, 0);
        assert_eq!(prio.iter().map(|t| t.node_id).collect::<Vec<_>>(), vec![3, 1, 2]);

        let near = order_targets(list.clone(), [0, 64, 0], DistributionMode::NearestFirst, 0);
        assert_eq!(near.iter().map(|t| t.node_id).collect::<Vec<_>>(), vec![2, 3, 1]);

        let far = order_targets(list.clone(), [0, 64, 0], DistributionMode::FarthestFirst, 0);
        assert_eq!(far.iter().map(|t| t.node_id).collect::<Vec<_>>(), vec![1, 3, 2]);

        let rr = order_targets(list.clone(), [0, 64, 0], DistributionMode::RoundRobin, 1);
        assert_eq!(rr.iter().map(|t| t.node_id).collect::<Vec<_>>(), vec![2, 3, 1]);

        let pr0 = order_targets(list.clone(), [0, 64, 0], DistributionMode::PriorityRobin, 0);
        let pr1 = order_targets(list, [0, 64, 0], DistributionMode::PriorityRobin, 1);
        assert_eq!(pr0.iter().map(|t| t.node_id).collect::<Vec<_>>(), vec![3, 1, 2]);
        assert_eq!(pr1.iter().map(|t| t.node_id).collect::<Vec<_>>(), vec![3, 2, 1]);
    }

    #[test]
    fn world_bridges_racks_and_checks_dimensional_upgrade() {
        let mut w = LogisticsWorld::new();
        w.create_network("left", Some(1)).unwrap();
        w.create_network("right", Some(1)).unwrap();

        let src = NodePos::new("minecraft:overworld", [0, 64, 0]);
        let dst_same = NodePos::new("minecraft:overworld", [10, 64, 0]);
        let dst_nether = NodePos::new("minecraft:the_nether", [10, 64, 0]);

        w.attach_node("left", src.clone(), Side::Up, Some(1)).unwrap();
        w.attach_node("right", dst_same.clone(), Side::Up, Some(1)).unwrap();
        w.attach_node("left", dst_nether.clone(), Side::Up, Some(1)).unwrap();

        w.configure_channel(&src, 0, ChannelMode::Export, ChannelType::Item, 0, 8, 1)
            .unwrap();
        w.configure_channel(&dst_same, 0, ChannelMode::Import, ChannelType::Item, 5, 8, 1)
            .unwrap();
        w.configure_channel(&dst_nether, 0, ChannelMode::Import, ChannelType::Item, 10, 8, 1)
            .unwrap();

        // Unbridged and no dimensional upgrade -> zero targets
        assert!(w.plan_transfers(20, &BTreeMap::new()).is_empty());

        // Bridge left <-> right via server rack
        w.set_rack_bridge(NodePos::new("minecraft:overworld", [5, 64, 0]), "left", "right")
            .unwrap();
        let jobs = w.plan_transfers(20, &BTreeMap::new());
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].targets.len(), 1);
        assert_eq!(jobs[0].targets[0].pos, dst_same.pos);

        // Install dimensional upgrade -> now nether node is reachable too (and higher prio!)
        w.install_upgrade(&src, "dimensional_upgrade").unwrap();
        let jobs = w.plan_transfers(20, &BTreeMap::new());
        assert_eq!(jobs[0].targets.len(), 2);
        assert_eq!(jobs[0].targets[0].dimension, "minecraft:the_nether");

        // Redstone gating blocks export when signal is 0 and mode is HIGH
        w.nodes.get_mut(&src).unwrap().channels[0].redstone = RedstoneMode::High;
        assert!(w.plan_transfers(20, &BTreeMap::new()).is_empty());
        let mut sigs = BTreeMap::new();
        sigs.insert(src.clone(), 15);
        assert_eq!(w.plan_transfers(20, &sigs).len(), 1);
    }

    #[test]
    fn wrench_modes_clipboard_colors_and_access_mode() {
        assert_eq!(WrenchMode::Wrench.next(), WrenchMode::CopyPaste);
        assert_eq!(WrenchMode::CopyPaste.next(), WrenchMode::MassPlacement);
        assert_eq!(WrenchMode::MassPlacement.next(), WrenchMode::Wrench);
        assert_eq!(WrenchMode::Wrench.prev(), WrenchMode::MassPlacement);

        assert_eq!(format_hex_color(0x33B5E5), "#33B5E5");
        assert_eq!(parse_hex_color("#ff00aa", 0), 0xFF00AA);
        assert_eq!(parse_hex_color("invalid", 0x123456), 0x123456);

        assert!(NodeAccessMode::All.allows(false, false));
        assert!(!NodeAccessMode::Teams.allows(false, true));
        assert!(NodeAccessMode::Allies.allows(false, true));

        let mut w = LogisticsWorld::new();
        let a = NodePos::new("minecraft:overworld", [1, 64, 1]);
        let b = NodePos::new("minecraft:overworld", [2, 64, 1]);
        w.attach_node("net1", a.clone(), Side::North, Some(7)).unwrap();
        w.attach_node("net1", b.clone(), Side::South, Some(7)).unwrap();
        w.configure_channel(&a, 2, ChannelMode::Export, ChannelType::Fluid, 42, 500, 10)
            .unwrap();
        w.copy_node_config(7, &a).unwrap();
        w.paste_node_config(7, &b).unwrap();
        assert_eq!(w.nodes[&b].channels[2].kind, ChannelType::Fluid);
        assert_eq!(w.nodes[&b].channels[2].priority, 42);
    }

    #[test]
    fn two_cell_partner_positions_match_upstream_blocks() {
        // Computer extends counter-clockwise from facing.
        assert_eq!(
            two_cell_partner_pos([2, 100, 2], Side::North, true, false),
            [1, 100, 2]
        );
        assert_eq!(
            two_cell_partner_pos([1, 100, 2], Side::North, false, false),
            [2, 100, 2]
        );
        assert_eq!(
            two_cell_partner_pos([2, 100, 2], Side::South, true, false),
            [3, 100, 2]
        );
        assert_eq!(
            two_cell_partner_pos([2, 100, 2], Side::East, true, false),
            [2, 100, 1]
        );
        assert_eq!(
            two_cell_partner_pos([2, 100, 2], Side::West, true, false),
            [2, 100, 3]
        );

        // Server rack extends vertically upward.
        assert_eq!(
            two_cell_partner_pos([4, 100, 2], Side::North, true, true),
            [4, 101, 2]
        );
        assert_eq!(
            two_cell_partner_pos([4, 101, 2], Side::North, false, true),
            [4, 100, 2]
        );
    }

    #[test]
    fn match_all_special_upgrades_and_priority_clamping() {
        let mut c = FilterCandidate::simple("minecraft:diamond_pickaxe");
        c.tags = &["c:tools"];
        c.durability_ratio = Some(0.5);
        let rules = vec![
            FilterRule::Tag {
                blacklist: false,
                tags: vec!["#c:tools".into()],
            },
            FilterRule::Durability {
                blacklist: false,
                min_ratio: 0.25,
                max_ratio: 0.75,
            },
        ];
        assert!(filters_match(FilterMode::MatchAll, &rules, &c));
        c.durability_ratio = Some(0.95);
        assert!(!filters_match(FilterMode::MatchAll, &rules, &c));

        let mut loadout = UpgradeLoadout::default();
        assert_eq!(loadout.install("logisticsnetworks:dimensional_upgrade"), Ok(0));
        assert_eq!(loadout.install("logisticsnetworks:mekanism_chemical_upgrade"), Ok(1));
        assert_eq!(loadout.install("logisticsnetworks:ars_source_upgrade"), Ok(2));
        assert_eq!(loadout.install("logisticsnetworks:network_upgrade"), Ok(3));
        assert!(loadout.has_dimensional());
        assert!(loadout.has_chemical());
        assert!(loadout.has_source());
        assert!(loadout.has_network_bridge());
        assert!(loadout.install("logisticsnetworks:iron_upgrade").is_err());

        let mut ch = ChannelConfig::default();
        ch.set_priority(999);
        assert_eq!(ch.priority, PRIORITY_MAX);
        ch.set_priority(-999);
        assert_eq!(ch.priority, PRIORITY_MIN);

        assert!(is_valid_network_name("alpha_1-beta.2:net"));
        assert!(!is_valid_network_name("has space"));
        assert!(!is_valid_network_name(""));
    }
}
