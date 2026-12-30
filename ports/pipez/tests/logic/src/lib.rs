#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_and_item_ids_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Pipez:Item"));
        for id in PIPE_BLOCKS {
            assert!(is_valid_id(id), "invalid block id: {id}");
        }
        for id in UPGRADE_ITEMS {
            assert!(is_valid_id(id), "invalid upgrade id: {id}");
        }
        assert!(is_valid_id(WRENCH));
        assert!(is_valid_id(FILTER_DESTINATION_TOOL));
    }

    #[test]
    fn server_config_default_rates_match_atm10a() {
        // Item pipe speeds (ticks) & amounts
        assert_eq!(PipeKind::Item.speed(None), 20);
        assert_eq!(PipeKind::Item.rate(None), 4);
        assert_eq!(PipeKind::Item.speed(Some(Upgrade::Basic)), 15);
        assert_eq!(PipeKind::Item.rate(Some(Upgrade::Basic)), 8);
        assert_eq!(PipeKind::Item.speed(Some(Upgrade::Improved)), 10);
        assert_eq!(PipeKind::Item.rate(Some(Upgrade::Improved)), 16);
        assert_eq!(PipeKind::Item.speed(Some(Upgrade::Advanced)), 5);
        assert_eq!(PipeKind::Item.rate(Some(Upgrade::Advanced)), 32);
        assert_eq!(PipeKind::Item.speed(Some(Upgrade::Ultimate)), 1);
        assert_eq!(PipeKind::Item.rate(Some(Upgrade::Ultimate)), 64);
        assert_eq!(PipeKind::Item.speed(Some(Upgrade::Infinity)), 1);
        assert_eq!(PipeKind::Item.rate(Some(Upgrade::Infinity)), i32::MAX as u32);

        // Fluid pipe amounts (mB/t)
        assert_eq!(PipeKind::Fluid.rate(None), 50);
        assert_eq!(PipeKind::Fluid.rate(Some(Upgrade::Basic)), 100);
        assert_eq!(PipeKind::Fluid.rate(Some(Upgrade::Improved)), 500);
        assert_eq!(PipeKind::Fluid.rate(Some(Upgrade::Advanced)), 2_000);
        assert_eq!(PipeKind::Fluid.rate(Some(Upgrade::Ultimate)), 10_000);
        assert_eq!(PipeKind::Fluid.rate(Some(Upgrade::Infinity)), i32::MAX as u32);

        // Energy pipe amounts (FE/t)
        assert_eq!(PipeKind::Energy.rate(None), 256);
        assert_eq!(PipeKind::Energy.rate(Some(Upgrade::Basic)), 1_024);
        assert_eq!(PipeKind::Energy.rate(Some(Upgrade::Improved)), 8_192);
        assert_eq!(PipeKind::Energy.rate(Some(Upgrade::Advanced)), 32_768);
        assert_eq!(PipeKind::Energy.rate(Some(Upgrade::Ultimate)), 131_072);
        assert_eq!(PipeKind::Energy.rate(Some(Upgrade::Infinity)), i32::MAX as u32);

        // Gas pipe amounts (mB/t)
        assert_eq!(PipeKind::Gas.rate(None), 200);
        assert_eq!(PipeKind::Gas.rate(Some(Upgrade::Basic)), 400);
        assert_eq!(PipeKind::Gas.rate(Some(Upgrade::Improved)), 2_000);
        assert_eq!(PipeKind::Gas.rate(Some(Upgrade::Advanced)), 8_000);
        assert_eq!(PipeKind::Gas.rate(Some(Upgrade::Ultimate)), 40_000);
        assert_eq!(PipeKind::Gas.rate(Some(Upgrade::Infinity)), i32::MAX as u32);

        // Non-item pipes always tick every tick
        for k in [PipeKind::Fluid, PipeKind::Energy, PipeKind::Gas] {
            assert_eq!(k.speed(None), 1);
            assert_eq!(k.speed(Some(Upgrade::Basic)), 1);
        }
    }

    #[test]
    fn default_distributions_match_pipez() {
        assert_eq!(PipeKind::Item.default_distribution(), Distribution::Nearest);
        assert_eq!(PipeKind::Fluid.default_distribution(), Distribution::RoundRobin);
        assert_eq!(PipeKind::Energy.default_distribution(), Distribution::RoundRobin);
        assert_eq!(PipeKind::Gas.default_distribution(), Distribution::RoundRobin);
    }

    #[test]
    fn upgrade_capability_gating() {
        assert!(!Upgrade::can_change_redstone_mode(None));
        assert!(!Upgrade::can_change_distribution_mode(None));
        assert!(!Upgrade::can_change_filter(None));

        assert!(Upgrade::can_change_redstone_mode(Some(Upgrade::Basic)));
        assert!(!Upgrade::can_change_distribution_mode(Some(Upgrade::Basic)));
        assert!(!Upgrade::can_change_filter(Some(Upgrade::Basic)));

        assert!(Upgrade::can_change_redstone_mode(Some(Upgrade::Improved)));
        assert!(Upgrade::can_change_distribution_mode(Some(Upgrade::Improved)));
        assert!(!Upgrade::can_change_filter(Some(Upgrade::Improved)));

        for u in [Upgrade::Advanced, Upgrade::Ultimate, Upgrade::Infinity] {
            assert!(Upgrade::can_change_redstone_mode(Some(u)));
            assert!(Upgrade::can_change_distribution_mode(Some(u)));
            assert!(Upgrade::can_change_filter(Some(u)));
        }
    }

    #[test]
    fn upgrade_item_roundtrip() {
        for u in Upgrade::ALL {
            assert_eq!(Upgrade::from_item_id(u.item_id()), Some(u));
            assert_eq!(Upgrade::parse(u.name()), Some(u));
            assert_eq!(Upgrade::parse(u.item_id()), Some(u));
        }
        assert_eq!(Upgrade::from_item_id("minecraft:diamond"), None);
    }

    #[test]
    fn redstone_modes_work() {
        assert!(RedstoneMode::Ignored.should_work(false));
        assert!(RedstoneMode::Ignored.should_work(true));
        assert!(RedstoneMode::OffWhenPowered.should_work(false));
        assert!(!RedstoneMode::OffWhenPowered.should_work(true));
        assert!(!RedstoneMode::OnWhenPowered.should_work(false));
        assert!(RedstoneMode::OnWhenPowered.should_work(true));
        assert!(!RedstoneMode::AlwaysOff.should_work(false));
        assert!(!RedstoneMode::AlwaysOff.should_work(true));
        assert!(!RedstoneMode::AlwaysOff.is_enabled());
        assert!(RedstoneMode::OnWhenPowered.is_enabled());
    }

    #[test]
    fn enum_cycles_wrap_cleanly() {
        assert_eq!(FilterMode::Whitelist.cycle().cycle(), FilterMode::Whitelist);
        assert_eq!(
            RedstoneMode::Ignored.cycle().cycle().cycle().cycle(),
            RedstoneMode::Ignored
        );
        assert_eq!(
            Distribution::Nearest.cycle().cycle().cycle().cycle(),
            Distribution::Nearest
        );
    }

    #[test]
    fn direction_math_and_parsing() {
        for d in Dir::ALL {
            assert_eq!(d.opposite().opposite(), d);
            assert_eq!(Dir::from_index(d.index()), Some(d));
            assert_eq!(Dir::parse(d.name()), Some(d));
            let p = [10, 64, -5];
            assert_eq!(d.opposite().step(d.step(p)), p);
        }
    }

    #[test]
    fn wrench_transitions_match_pipe_block() {
        // Non-sneak wrench does nothing
        assert_eq!(wrench_transition(false, false, false, false), None);

        // Neighbor is different block (chest): connect -> extract -> disconnect -> connect
        let t1 = wrench_transition(true, false, false, false).unwrap();
        assert_eq!((t1.extracting, t1.disconnected), (true, false));

        let t2 = wrench_transition(true, false, true, false).unwrap();
        assert_eq!((t2.extracting, t2.disconnected), (false, true));

        let t3 = wrench_transition(true, false, false, true).unwrap();
        assert_eq!((t3.extracting, t3.disconnected), (false, false));

        // Neighbor is same pipe: toggle disconnected
        let p1 = wrench_transition(true, true, false, false).unwrap();
        assert_eq!((p1.extracting, p1.disconnected), (false, true));
        let p2 = wrench_transition(true, true, false, true).unwrap();
        assert_eq!((p2.extracting, p2.disconnected), (false, false));
    }

    #[test]
    fn pipe_connectivity_with_universal_pipe() {
        assert!(PipeKind::blocks_can_connect(ITEM_PIPE, ITEM_PIPE));
        assert!(!PipeKind::blocks_can_connect(ITEM_PIPE, FLUID_PIPE));
        assert!(PipeKind::blocks_can_connect(ITEM_PIPE, UNIVERSAL_PIPE));
        assert!(PipeKind::blocks_can_connect(UNIVERSAL_PIPE, ENERGY_PIPE));
        assert!(PipeKind::blocks_can_connect(UNIVERSAL_PIPE, GAS_PIPE));
        assert!(!PipeKind::blocks_can_connect(ITEM_PIPE, "minecraft:stone"));
        assert_eq!(PipeKind::for_block(UNIVERSAL_PIPE).len(), 4);
        assert_eq!(PipeKind::for_block(ITEM_PIPE), &[PipeKind::Item]);
    }

    #[test]
    fn filter_matching_whitelist_blacklist_invert_and_destination() {
        let p1 = [1, 64, 0];
        let p2 = [2, 64, 0];
        let f_diamond = FilterRule::item("minecraft:diamond");
        let f_logs = FilterRule::item("#minecraft:logs");

        // No Advanced upgrade -> bypasses filters
        assert!(can_insert(
            Some(Upgrade::Improved),
            FilterMode::Whitelist,
            &[f_diamond.clone()],
            "minecraft:dirt",
            &[],
            false,
            p1,
            Dir::West
        ));

        // Whitelist normal
        assert!(can_insert(
            Some(Upgrade::Advanced),
            FilterMode::Whitelist,
            &[f_diamond.clone(), f_logs.clone()],
            "minecraft:diamond",
            &[],
            false,
            p1,
            Dir::West
        ));
        assert!(can_insert(
            Some(Upgrade::Advanced),
            FilterMode::Whitelist,
            &[f_logs.clone()],
            "minecraft:oak_log",
            &["minecraft:logs"],
            false,
            p1,
            Dir::West
        ));
        assert!(!can_insert(
            Some(Upgrade::Advanced),
            FilterMode::Whitelist,
            &[f_diamond.clone()],
            "minecraft:dirt",
            &[],
            false,
            p1,
            Dir::West
        ));

        // Blacklist normal
        assert!(!can_insert(
            Some(Upgrade::Advanced),
            FilterMode::Blacklist,
            &[f_diamond.clone()],
            "minecraft:diamond",
            &[],
            false,
            p1,
            Dir::West
        ));
        assert!(can_insert(
            Some(Upgrade::Advanced),
            FilterMode::Blacklist,
            &[f_diamond.clone()],
            "minecraft:dirt",
            &[],
            false,
            p1,
            Dir::West
        ));

        // Destination-scoped filter matches upstream PipeType.canInsert:
        // normal rules only constrain destinations they apply to; p2 has no rule scoped to it.
        let dst_filter = FilterRule {
            target: "minecraft:iron_ingot".into(),
            invert: false,
            exact_components: false,
            destination: Some((p1, Dir::West)),
        };
        assert!(can_insert(
            Some(Upgrade::Ultimate),
            FilterMode::Whitelist,
            &[dst_filter.clone()],
            "minecraft:iron_ingot",
            &[],
            false,
            p1,
            Dir::West
        ));
        assert!(!can_insert(
            Some(Upgrade::Ultimate),
            FilterMode::Whitelist,
            &[dst_filter.clone()],
            "minecraft:cobblestone",
            &[],
            false,
            p1,
            Dir::West
        ));
        assert!(can_insert(
            Some(Upgrade::Ultimate),
            FilterMode::Whitelist,
            &[dst_filter.clone()],
            "minecraft:iron_ingot",
            &[],
            false,
            p2,
            Dir::West
        ));
        // Inverted destination-scoped filter blocks cobblestone only at p1 in whitelist mode.
        let inv_dst = FilterRule {
            target: "minecraft:cobblestone".into(),
            invert: true,
            exact_components: false,
            destination: Some((p1, Dir::West)),
        };
        assert!(!can_insert(
            Some(Upgrade::Ultimate),
            FilterMode::Whitelist,
            &[inv_dst.clone()],
            "minecraft:cobblestone",
            &[],
            false,
            p1,
            Dir::West
        ));
        assert!(can_insert(
            Some(Upgrade::Ultimate),
            FilterMode::Whitelist,
            &[inv_dst.clone()],
            "minecraft:cobblestone",
            &[],
            false,
            p2,
            Dir::West
        ));
        // Blacklist with normal filter scoped to p1 blocks iron at p1 and also skips p2 (upstream quirk).
        assert!(!can_insert(
            Some(Upgrade::Ultimate),
            FilterMode::Blacklist,
            &[dst_filter.clone()],
            "minecraft:iron_ingot",
            &[],
            false,
            p1,
            Dir::West
        ));
        assert!(can_insert(
            Some(Upgrade::Ultimate),
            FilterMode::Blacklist,
            &[dst_filter],
            "minecraft:gold_ingot",
            &[],
            false,
            p1,
            Dir::West
        ));
        // Blacklist with inverted rule allows the inverted item while blocking others at p1.
        assert!(can_insert(
            Some(Upgrade::Ultimate),
            FilterMode::Blacklist,
            &[inv_dst],
            "minecraft:cobblestone",
            &[],
            false,
            p1,
            Dir::West
        ));

        // Exact components rejects modified stack
        let exact = FilterRule {
            target: "minecraft:sword".into(),
            invert: false,
            exact_components: true,
            destination: None,
        };
        assert!(exact.matches("minecraft:sword", &[], false, p1, Dir::West));
        assert!(!exact.matches("minecraft:sword", &[], true, p1, Dir::West));

        // Inverted rule in whitelist rejects matched item
        let inv = FilterRule {
            target: "minecraft:cobblestone".into(),
            invert: true,
            exact_components: false,
            destination: None,
        };
        assert!(!can_insert(
            Some(Upgrade::Advanced),
            FilterMode::Whitelist,
            &[inv],
            "minecraft:cobblestone",
            &[],
            false,
            p1,
            Dir::West
        ));
    }

    #[test]
    fn bfs_routes_through_universal_pipe_and_respects_disconnect_and_source() {
        // Layout: [src chest (-1,0,0)] <-W-- [item pipe (0,0,0)] --E-> [universal pipe (1,0,0)] --E-> [item pipe (2,0,0)] --E-> [dst chest (3,0,0)]
        // Also disconnected arm to north chest (1,0,-1)
        let (dests, visited) = bfs_destinations(
            [0, 0, 0],
            Dir::West,
            PipeKind::Item,
            64,
            |pos| match pos {
                [0, 0, 0] | [2, 0, 0] => Some(ITEM_PIPE.into()),
                [1, 0, 0] => Some(UNIVERSAL_PIPE.into()),
                _ => None,
            },
            |pos, dir| pos == [1, 0, 0] && dir == Dir::North,
            |pos, dir| pos == [0, 0, 0] && dir == Dir::West,
            |pos, _face, kind| {
                kind == PipeKind::Item
                    && matches!(pos, [-1, 0, 0] | [3, 0, 0] | [1, 0, -1])
            },
        );
        assert_eq!(visited, 3);
        assert_eq!(dests.len(), 1);
        assert_eq!(dests[0].target_pos, [3, 0, 0]);
        assert_eq!(dests[0].access_face, Dir::West);
        assert_eq!(dests[0].distance, 3);
    }

    #[test]
    fn destination_ordering_and_even_split() {
        let dests = vec![
            Destination {
                target_pos: [1, 0, 0],
                access_face: Dir::West,
                distance: 1,
            },
            Destination {
                target_pos: [2, 0, 0],
                access_face: Dir::West,
                distance: 2,
            },
            Destination {
                target_pos: [3, 0, 0],
                access_face: Dir::West,
                distance: 3,
            },
        ];

        let (near, _) = order_destinations(&dests, Distribution::Nearest, 0, 1);
        assert_eq!(near, vec![0, 1, 2]);

        let (far, _) = order_destinations(&dests, Distribution::Furthest, 0, 1);
        assert_eq!(far, vec![2, 1, 0]);

        let (rr0, next0) = order_destinations(&dests, Distribution::RoundRobin, 0, 1);
        assert_eq!(rr0, vec![0, 1, 2]);
        assert_eq!(next0, 1);
        let (rr1, next1) = order_destinations(&dests, Distribution::RoundRobin, next0, 1);
        assert_eq!(rr1, vec![1, 2, 0]);
        assert_eq!(next1, 2);

        let (rnd, _) = order_destinations(&dests, Distribution::Random, 0, 42);
        let mut sorted = rnd.clone();
        sorted.sort();
        assert_eq!(sorted, vec![0, 1, 2]);

        assert_eq!(split_evenly(10, 3), vec![4, 3, 3]);
        assert_eq!(split_evenly(256, 4), vec![64, 64, 64, 64]);
        assert_eq!(split_evenly(0, 3), vec![0, 0, 0]);
        assert_eq!(split_evenly(5, 0), Vec::<u32>::new());
    }

    #[test]
    fn pipe_data_compact_encode_decode_roundtrip() {
        let mut data = PipeData::new_for_block(UNIVERSAL_PIPE);
        data.extracting[Dir::North.index()] = true;
        data.disconnected[Dir::South.index()] = true;
        data.upgrade = Some(Upgrade::Infinity);
        let cfg = data.config_mut(Dir::North, PipeKind::Fluid).unwrap();
        cfg.filter_mode = FilterMode::Blacklist;
        cfg.redstone_mode = RedstoneMode::OffWhenPowered;
        cfg.distribution = Distribution::Furthest;
        cfg.rr_index = 7;
        cfg.filters.push(FilterRule {
            target: "minecraft:water".into(),
            invert: true,
            exact_components: false,
            destination: Some(([4, 70, -9], Dir::Up)),
        });

        let encoded = data.encode_compact();
        let decoded = PipeData::decode_compact(&encoded, UNIVERSAL_PIPE);
        assert_eq!(decoded, data);
        assert!(decoded.has_data());
        assert!(!PipeData::new_for_block(ITEM_PIPE).has_data());
    }

    #[test]
    fn connection_mask_and_formatters_and_effective_modes() {
        let mask = connection_mask(
            [true, true, false, true, false, false],
            [false, true, false, false, false, false],
        );
        assert_eq!(mask, [true, false, false, true, false, false]);

        for k in PipeKind::ALL {
            assert_eq!(k.index(), k as usize);
            let s = format_rates(k);
            assert!(s.contains(k.unit_label()));
        }

        let mut data = PipeData::new_for_block(ITEM_PIPE);
        data.extracting[Dir::West.index()] = true;
        data.upgrade = Some(Upgrade::Basic);
        let cfg = data.config_mut(Dir::West, PipeKind::Item).unwrap();
        cfg.redstone_mode = RedstoneMode::OnWhenPowered;
        cfg.distribution = Distribution::Furthest;
        cfg.filter_mode = FilterMode::Blacklist;
        cfg.filters.push(FilterRule::item("#minecraft:logs"));
        assert!(cfg.filters[0].is_tag());

        let c = data.config(Dir::West, PipeKind::Item).unwrap();
        assert_eq!(c.effective_redstone_mode(data.upgrade), RedstoneMode::OnWhenPowered);
        assert_eq!(c.effective_distribution(data.upgrade), Distribution::Nearest);
        assert_eq!(c.effective_filter_mode(data.upgrade), FilterMode::Whitelist);

        let inspect = format_inspect([1, 64, 2], ITEM_PIPE, &data, 3);
        assert!(inspect.contains("upgrade=basic"));
        assert!(inspect.contains("extracting=[west]"));
        assert!(inspect.contains("net=3"));
    }
}
