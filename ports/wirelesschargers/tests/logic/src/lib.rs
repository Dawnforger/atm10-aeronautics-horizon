#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::HashSet;

    #[test]
    fn mod_id_and_all_charger_ids_are_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BadCase"));
        for kind in ALL_CHARGERS {
            assert!(is_valid_id(kind.id()));
            assert!(is_valid_id(kind.path()));
            assert_eq!(ChargerKind::from_id(kind.id()), Some(kind));
            assert_eq!(ChargerKind::from_id(kind.path()), Some(kind));
        }
        assert_eq!(ChargerKind::from_id("wirelesschargers:nonexistent"), None);
    }

    #[test]
    fn upstream_default_stats_match_1_0_9a() {
        let bb = ChargerKind::BasicBlock;
        assert!(bb.can_charge_blocks() && !bb.can_charge_players());
        assert_eq!((bb.default_range(), bb.default_area_size()), (2, 5));
        assert_eq!((bb.default_capacity(), bb.default_transfer_rate()), (25_000, 50));
        assert_eq!(bb.max_receive(), 5_000);
        assert_eq!(bb.scan_volume(), 125);

        let ab = ChargerKind::AdvancedBlock;
        assert!(ab.can_charge_blocks() && !ab.can_charge_players());
        assert_eq!((ab.default_range(), ab.default_area_size()), (3, 7));
        assert_eq!((ab.default_capacity(), ab.default_transfer_rate()), (100_000, 200));
        assert_eq!(ab.max_receive(), 20_000);
        assert_eq!(ab.scan_volume(), 343);

        let bp = ChargerKind::BasicPlayer;
        assert!(!bp.can_charge_blocks() && bp.can_charge_players());
        assert_eq!((bp.default_range(), bp.default_area_size()), (4, 9));
        assert_eq!((bp.default_capacity(), bp.default_transfer_rate()), (25_000, 50));
        assert_eq!(bp.max_receive(), 5_000);

        let ap = ChargerKind::AdvancedPlayer;
        assert!(!ap.can_charge_blocks() && ap.can_charge_players());
        assert_eq!((ap.default_range(), ap.default_area_size()), (6, 13));
        assert_eq!((ap.default_capacity(), ap.default_transfer_rate()), (100_000, 200));
        assert_eq!(ap.max_receive(), 20_000);
    }

    #[test]
    fn config_clamping_respects_upstream_bounds() {
        let over = ChargerConfig {
            range: 99,
            capacity: 999_999_999,
            transfer_rate: 999_999,
        };
        let bc = over.clamped(ChargerKind::BasicBlock);
        assert_eq!(bc.range, MAX_BLOCK_RANGE);
        assert_eq!(bc.capacity, MAX_CAPACITY);
        assert_eq!(bc.transfer_rate, MAX_TRANSFER_RATE);

        let pc = over.clamped(ChargerKind::BasicPlayer);
        assert_eq!(pc.range, MAX_PLAYER_RANGE);

        let under = ChargerConfig {
            range: -5,
            capacity: 10,
            transfer_rate: 0,
        };
        let uc = under.clamped(ChargerKind::AdvancedBlock);
        assert_eq!(uc.range, MIN_BLOCK_RANGE);
        assert_eq!(uc.capacity, MIN_CAPACITY);
        assert_eq!(uc.transfer_rate, MIN_TRANSFER_RATE);
    }

    #[test]
    fn redstone_mode_transitions_and_operation() {
        assert_eq!(RedstoneMode::default(), RedstoneMode::Disabled);
        assert_eq!(RedstoneMode::from_index(0), RedstoneMode::High);
        assert_eq!(RedstoneMode::from_index(1), RedstoneMode::Low);
        assert_eq!(RedstoneMode::from_index(2), RedstoneMode::Disabled);
        assert_eq!(RedstoneMode::from_index(99), RedstoneMode::Disabled);
        assert_eq!(RedstoneMode::from_index(-1), RedstoneMode::Disabled);

        assert_eq!(RedstoneMode::High.cycle(), RedstoneMode::Low);
        assert_eq!(RedstoneMode::Low.cycle(), RedstoneMode::Disabled);
        assert_eq!(RedstoneMode::Disabled.cycle(), RedstoneMode::High);

        assert!(RedstoneMode::Disabled.can_operate(false));
        assert!(RedstoneMode::Disabled.can_operate(true));
        assert!(!RedstoneMode::High.can_operate(false));
        assert!(RedstoneMode::High.can_operate(true));
        assert!(RedstoneMode::Low.can_operate(false));
        assert!(!RedstoneMode::Low.can_operate(true));
    }

    #[test]
    fn search_cursor_visits_entire_cube_once_without_origin() {
        let range = 2; // 5x5x5 = 125 positions (124 non-origin)
        let mut cursor = SearchCursor {
            x: -range,
            y: -range,
            z: -range,
        };
        let mut seen = HashSet::new();
        let mut steps = 0;
        while steps < 125 {
            let offsets = cursor.next_non_origin_offsets(range, SEARCH_BLOCKS_PER_TICK);
            for off in offsets {
                assert_ne!(off, [0, 0, 0]);
                assert!(off.iter().all(|&c| (-range..=range).contains(&c)));
                assert!(seen.insert(off), "duplicate offset {off:?}");
            }
            steps += SEARCH_BLOCKS_PER_TICK;
        }
        assert_eq!(seen.len(), 124);
        // After full cycle, cursor is back at (-r, -r, -r)
        assert_eq!(cursor, SearchCursor { x: -2, y: -2, z: -2 });
    }

    #[test]
    fn cached_target_codec_round_trips_and_skips_origin() {
        let input = vec![
            CachedTarget { offset: [1, 0, 0], direction: 4 },
            CachedTarget { offset: [-2, 3, 1], direction: -1 },
        ];
        let mut raw = CachedTarget::encode_all(&input);
        assert_eq!(raw.len(), 8);
        // Append origin (should be dropped) and invalid dir (becomes -1) and partial tail
        raw.extend_from_slice(&[0, 0, 0, 1, 2, 2, 2, 99, 7, 8]);
        let decoded = CachedTarget::decode_all(&raw);
        assert_eq!(decoded.len(), 3);
        assert_eq!(decoded[0], input[0]);
        assert_eq!(decoded[1], input[1]);
        assert_eq!(decoded[2], CachedTarget { offset: [2, 2, 2], direction: -1 });
    }

    #[test]
    fn receive_and_consume_energy_enforce_caps_and_simulate() {
        let mut cs = ChargerState::new(ChargerKind::BasicBlock);
        assert_eq!(cs.receive_energy(-100, false), 0);
        assert_eq!(cs.receive_energy(0, false), 0);
        // Simulate doesn't mutate energy
        assert_eq!(cs.receive_energy(999_999, true), 5_000);
        assert_eq!(cs.energy, 0);
        // Real insert capped at transfer_rate * 100 = 5,000
        assert_eq!(cs.receive_energy(999_999, false), 5_000);
        assert_eq!(cs.energy, 5_000);
        // Fill remaining capacity
        for _ in 0..4 {
            assert_eq!(cs.receive_energy(10_000, false), 5_000);
        }
        assert_eq!(cs.energy, 25_000);
        assert_eq!(cs.receive_energy(100, false), 0);
        assert!((cs.energy_fill_percentage() - 1.0).abs() < 1e-6);

        // Consume respects stored amount
        assert_eq!(cs.consume_energy(50), 50);
        assert_eq!(cs.energy, 24_950);
        assert_eq!(cs.consume_energy(999_999), 24_950);
        assert_eq!(cs.energy, 0);
    }

    #[test]
    fn offers_and_budgets_respect_kind_energy_and_redstone() {
        let mut block = ChargerState::new(ChargerKind::BasicBlock);
        assert_eq!(block.block_charge_offer(), 0);
        assert_eq!(block.player_charge_budget(), 0);
        block.receive_energy(30, false);
        assert_eq!(block.block_charge_offer(), 30);
        assert_eq!(block.player_charge_budget(), 0);
        block.receive_energy(5_000, false);
        assert_eq!(block.block_charge_offer(), 50);

        block.redstone_mode = RedstoneMode::High;
        block.is_redstone_powered = false;
        assert_eq!(block.block_charge_offer(), 0);
        block.is_redstone_powered = true;
        assert_eq!(block.block_charge_offer(), 50);

        let mut player = ChargerState::new(ChargerKind::AdvancedPlayer);
        player.receive_energy(500, false);
        assert_eq!(player.block_charge_offer(), 0);
        assert_eq!(player.player_charge_budget(), 200);
    }

    #[test]
    fn player_range_matches_aabb_inflate() {
        let cs = ChargerState::new(ChargerKind::BasicPlayer); // range = 4
        let origin = [10, 64, 20];
        assert!(cs.is_within_range(origin, [10.5, 64.5, 20.5]));
        assert!(cs.is_within_range(origin, [6.0, 60.0, 16.0]));
        assert!(cs.is_within_range(origin, [15.0, 69.0, 25.0]));
        assert!(!cs.is_within_range(origin, [5.99, 64.5, 20.5]));
        assert!(!cs.is_within_range(origin, [15.01, 64.5, 20.5]));
    }

    #[test]
    fn client_tick_ramps_rotation_speed_up_and_down() {
        let mut cs = ChargerState::new(ChargerKind::BasicBlock);
        // BasicBlock max receive is 5,000 FE per call; insert 12,500 FE in 3 calls (50% fill).
        assert_eq!(cs.receive_energy(5_000, false), 5_000);
        assert_eq!(cs.receive_energy(5_000, false), 5_000);
        assert_eq!(cs.receive_energy(2_500, false), 2_500);
        assert!((cs.energy_fill_percentage() - 0.5).abs() < 1e-6);
        assert!((cs.particle_chance() - 0.5).abs() < 1e-6);
        for _ in 0..50 {
            cs.client_tick();
        }
        assert!((cs.rendering_rotation_speed - 0.5).abs() < 1e-5);
        assert!(cs.rendering_rotation > 0.0);

        // Pause via redstone -> decelerates smoothly to 0
        cs.redstone_mode = RedstoneMode::High;
        cs.is_redstone_powered = false;
        for _ in 0..50 {
            cs.client_tick();
        }
        assert_eq!(cs.rendering_rotation_speed, 0.0);

        // Highlight toggle & target cache helpers
        assert!(cs.toggle_highlight_area());
        assert!(!cs.toggle_highlight_area());
        cs.record_chargeable([1, 0, 0], 4);
        cs.record_chargeable([0, 0, 0], 1); // ignored
        assert_eq!(cs.chargeable_blocks.len(), 1);
        cs.record_chargeable([1, 0, 0], 5); // updated
        assert_eq!(cs.chargeable_blocks.len(), 1);
        assert_eq!(cs.chargeable_blocks[0].direction, 5);
        cs.remove_chargeable([1, 0, 0]);
        assert!(cs.chargeable_blocks.is_empty());
    }

    #[test]
    fn item_persistence_and_comparator_signal() {
        let mut cs = ChargerState::new(ChargerKind::BasicBlock);
        assert!(!cs.should_persist_item_data());
        assert_eq!(cs.comparator_signal(), 0);

        cs.receive_energy(1, false);
        assert!(cs.should_persist_item_data());
        assert_eq!(cs.comparator_signal(), 1);

        cs.receive_energy(5_000, false);
        cs.receive_energy(5_000, false);
        cs.receive_energy(5_000, false);
        cs.receive_energy(5_000, false);
        cs.receive_energy(5_000, false);
        assert_eq!(cs.energy, 25_000);
        assert_eq!(cs.comparator_signal(), 15);

        cs.consume_energy(25_000);
        cs.cycle_redstone_mode(); // Disabled -> High
        assert!(cs.should_persist_item_data());
    }

    #[test]
    fn particle_position_and_energy_formatting() {
        let center = particle_position([0, 64, 0], [0.5, 0.5, 0.5]);
        assert!((center[0] - 0.5).abs() < 1e-6);
        assert!((center[1] - 64.7).abs() < 1e-6);
        assert!((center[2] - 0.5).abs() < 1e-6);

        assert_eq!(format_energy(0), "0 FE");
        assert_eq!(format_energy(50), "50 FE");
        assert_eq!(format_energy(25_000), "25,000 FE");
        assert_eq!(format_energy(100_000), "100,000 FE");
        assert_eq!(format_energy(10_000_000), "10,000,000 FE");
    }

    #[test]
    fn search_cursor_visits_advanced_cube_once_without_origin() {
        let range = 3; // 7x7x7 = 343 positions (342 non-origin)
        let mut cursor = SearchCursor {
            x: -range,
            y: -range,
            z: -range,
        };
        let mut seen = HashSet::new();
        let mut steps = 0;
        while steps < 343 {
            let batch = SEARCH_BLOCKS_PER_TICK.min(343 - steps);
            let offsets = cursor.next_non_origin_offsets(range, batch);
            for off in offsets {
                assert_ne!(off, [0, 0, 0]);
                assert!(off.iter().all(|&c| (-range..=range).contains(&c)));
                assert!(seen.insert(off), "duplicate offset {off:?}");
            }
            steps += batch;
        }
        assert_eq!(seen.len(), 342);
        assert_eq!(cursor, SearchCursor { x: -3, y: -3, z: -3 });
    }

    #[test]
    fn search_cursor_clamps_out_of_bounds_state() {
        let mut cursor = SearchCursor {
            x: 99,
            y: -99,
            z: 50,
        };
        let first = cursor.step(2);
        assert_eq!(first, [2, -2, 2]);
        assert_eq!(cursor, SearchCursor { x: -2, y: -1, z: -2 });
    }

    #[test]
    fn comparator_and_fill_pct_handle_zero_capacity_and_clamping() {
        let mut cs = ChargerState::new(ChargerKind::BasicBlock);
        cs.config.capacity = 0;
        assert_eq!(cs.energy_fill_percentage(), 0.0);
        assert_eq!(cs.comparator_signal(), 0);

        let mut full = ChargerState::new(ChargerKind::AdvancedPlayer);
        full.energy = 150_000; // over capacity
        assert_eq!(full.energy_fill_percentage(), 1.0);
        assert_eq!(full.comparator_signal(), 15);
        assert_eq!(full.consume_energy(-10), 0);
        assert_eq!(full.consume_energy(0), 0);
    }

    #[test]
    fn client_tick_respects_empty_charger_and_caps_at_fill_pct() {
        let mut cs = ChargerState::new(ChargerKind::BasicPlayer);
        for _ in 0..20 {
            cs.client_tick();
        }
        assert_eq!(cs.rendering_rotation_speed, 0.0);
        assert_eq!(cs.rendering_rotation, 0.0);
        assert_eq!(cs.rendering_tick_count, 20);

        cs.receive_energy(2_500, false); // 10% of 25,000
        for _ in 0..20 {
            cs.client_tick();
        }
        assert!((cs.rendering_rotation_speed - 0.1).abs() < 1e-6);
    }
}
