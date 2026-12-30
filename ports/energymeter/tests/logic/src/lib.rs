#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_constants_match_upstream() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(METER_ID));
        assert!(is_valid_id(MONITOR_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("EnergyMeter"));
        assert_eq!(DEFAULT_INTERVAL, 5);
        assert_eq!(MIN_INTERVAL, 5);
        assert_eq!(MIN_TOLERANCE, 5);
        assert_eq!(MAX_PRIORITY, 4);
        assert_eq!(GRAPH_HISTORY_SIZE, 11);
        assert_eq!(DEFAULT_MAX_WIDTH, 32);
        assert_eq!(DEFAULT_MAX_HEIGHT, 18);
        assert!(!DEFAULT_ALLOW_METER_CONNECTIONS);
    }

    #[test]
    fn config_clamping_respects_ranges() {
        let cfg = EnergyMeterConfig {
            default_interval: 1,
            allow_meter_connections: true,
            max_width: 0,
            max_height: 999,
        }
        .clamped();
        assert_eq!(cfg.default_interval, 5);
        assert!(cfg.allow_meter_connections);
        assert_eq!(cfg.max_width, 1);
        assert_eq!(cfg.max_height, 128);
    }

    #[test]
    fn direction_relative_side_round_trip() {
        for facing in Direction::ALL {
            for world in Direction::ALL {
                let side = Direction::relative_side(facing, world);
                assert_eq!(Direction::world_dir(facing, side), world);
            }
        }
    }

    #[test]
    fn io_config_priority_ordering_and_compact_codec() {
        let mut cfg = IoConfig::default();
        assert!(!cfg.has_input());
        assert!(!cfg.has_output());
        assert!(cfg.set(Direction::North, IoSettingWithPriority::IN));
        assert!(cfg.set(Direction::East, IoSettingWithPriority::out(2)));
        assert!(cfg.set(Direction::South, IoSettingWithPriority::out(4)));
        assert!(cfg.set(Direction::West, IoSettingWithPriority::out(4)));
        assert!(cfg.set(Direction::Up, IoSettingWithPriority::out(1)));
        assert!(cfg.has_input());
        assert!(cfg.has_output());

        let ordered = cfg.outputs_by_priority_desc();
        assert_eq!(
            ordered,
            vec![
                (Direction::South, 4),
                (Direction::West, 4),
                (Direction::East, 2),
                (Direction::Up, 1),
            ]
        );

        let encoded = cfg.encode_compact();
        let decoded = IoConfig::decode_compact(&encoded);
        assert_eq!(decoded, cfg);
    }

    #[test]
    fn io_config_guards_front_face_and_consume_mode() {
        let mut cfg = IoConfig::default();
        assert!(cfg
            .set_respecting_front(Direction::North, Direction::North, TransferMode::Split, IoSettingWithPriority::IN)
            .is_err());
        assert!(cfg
            .set_respecting_front(Direction::North, Direction::South, TransferMode::Consume, IoSettingWithPriority::out(1))
            .is_err());
        assert_eq!(
            cfg.set_respecting_front(Direction::North, Direction::South, TransferMode::Consume, IoSettingWithPriority::IN),
            Ok(true)
        );
    }

    #[test]
    fn split_energy_water_fills_and_is_deterministic() {
        // Equal split with even division.
        assert_eq!(split_energy(&[100, 100, 100], 90, 42), vec![30, 30, 30]);
        // Water-filling when one output caps early: 10 + redistribute 80 -> 40, 40.
        assert_eq!(split_energy(&[10, 100, 100], 90, 42), vec![10, 40, 40]);
        // Remainder distribution sums exactly to input and is deterministic for a given seed.
        let a = split_energy(&[100, 100, 100], 10, 777);
        let b = split_energy(&[100, 100, 100], 10, 777);
        assert_eq!(a, b);
        assert_eq!(a.iter().sum::<i32>(), 10);
        assert!(a.iter().all(|&x| x == 3 || x == 4));
        // More outputs than energy.
        let tiny = split_energy(&[50, 50, 50, 50], 2, 123);
        assert_eq!(tiny.iter().sum::<i32>(), 2);
        assert!(tiny.iter().all(|&x| x == 0 || x == 1));
    }

    #[test]
    fn transfer_energy_fills_in_priority_order() {
        assert_eq!(transfer_energy(&[40, 100, 100], 70), vec![40, 30, 0]);
        assert_eq!(transfer_energy(&[100, 100], 50), vec![50, 0]);
        assert_eq!(transfer_energy(&[10, 20], 100), vec![10, 20]);
    }

    #[test]
    fn energy_handler_instant_and_smoothed_formulas() {
        let mut h = EnergyHandlerState::default();
        h.energy_per_interval = 500;
        let m1 = h.calculate_and_restart_cycle(5, false);
        assert_eq!(m1.total_in_interval, 500);
        assert!((m1.average_rate - 100.0).abs() < 1e-9);

        // Smoothed: (energy_per_interval + last_interval_average) / (interval + 1)
        h.energy_per_interval = 500;
        let m2 = h.calculate_and_restart_cycle(5, true);
        let expected = (500.0 + 100.0) / 6.0;
        assert!((m2.average_rate - expected).abs() < 1e-9);

        h.energy_per_interval = 0;
        let m3 = h.calculate_and_restart_cycle(5, true);
        assert!((m3.average_rate - expected / 6.0).abs() < 1e-9);
    }

    #[test]
    fn energy_handler_zero_tolerance_is_inclusive() {
        let mut h = EnergyHandlerState::default();
        h.energy_per_interval = 1000;
        for _ in 0..5 {
            assert!(h.tick(5, 20).is_none());
        }
        // 6th silent tick triggers early reset!
        let early = h.tick(5, 20).expect("6th silent tick must reset interval");
        assert_eq!(early.total_in_interval, 0);
        assert_eq!(early.average_rate, 0.0);
    }

    #[test]
    fn energy_handler_respects_transfer_limit_and_consume_mode() {
        let mut h = EnergyHandlerState::default();
        // Global limit 250 FE/t across multiple calls in one tick.
        let (acc1, _) = h.forward_energy(TransferMode::Split, 250, 200, &[500, 500], false, 1);
        assert_eq!(acc1, 200);
        let (acc2, _) = h.forward_energy(TransferMode::Split, 250, 200, &[500, 500], false, 1);
        assert_eq!(acc2, 50);
        let (acc3, _) = h.forward_energy(TransferMode::Split, 250, 200, &[500, 500], false, 1);
        assert_eq!(acc3, 0);

        // Simulate does not mutate accumulators.
        let mut hs = EnergyHandlerState::default();
        let (sim, _) = hs.forward_energy(TransferMode::Consume, 10, 999, &[], true, 1);
        assert_eq!(sim, 999);
        assert_eq!(hs.energy_per_interval, 0);
        // Consume mode deletes all incoming energy.
        let (cons, _) = hs.forward_energy(TransferMode::Consume, 10, 999, &[], false, 1);
        assert_eq!(cons, 999);
        assert_eq!(hs.energy_per_interval, 999);
    }

    #[test]
    fn number_formatter_matches_upstream_truncation_and_prefixes() {
        assert_eq!(format_energy(0.0).energy_with_unit(), "0.0 FE/t");
        assert_eq!(format_energy(123.4).energy_with_unit(), "123.4 FE/t");
        assert_eq!(format_energy(1500.0).energy_with_unit(), "1.5 kFE/t");
        // Truncates DOWN, never rounds up.
        assert_eq!(format_energy(1999.9999).energy_with_unit(), "1.999 kFE/t");
        assert_eq!(format_energy(2_500_000.0).energy_with_unit(), "2.5 MFE/t");
        assert_eq!(format_energy(1_000_000_000.0).energy_with_unit(), "1.0 GFE/t");
        assert_eq!(format_energy(1.0e12).energy_with_unit(), "1.0 TFE/t");
    }

    #[test]
    fn graph_handler_keeps_11_samples_with_10pct_headroom() {
        let mut g = GraphHandler::default();
        g.track_rate(100.0);
        g.tick(10, 5);
        assert_eq!(g.history_len(), 1);
        assert_eq!(g.points().len(), 1);
        assert!((g.points()[0].x - 0.5).abs() < 1e-6);
        assert!((g.points()[0].y - (1.0 / 1.1)).abs() < 1e-5);
        assert_eq!(g.y_label(), "110.0 FE/t");

        for i in 1..=15 {
            g.track_rate(i as f64 * 10.0);
        }
        assert_eq!(g.history_len(), GRAPH_HISTORY_SIZE);
        g.tick(20, 5);
        assert_eq!(g.points().len(), 11);
        assert_eq!(g.points()[0].x, 0.0);
        assert!((g.points()[10].x - 1.0).abs() < 1e-6);

        // Pause freezes snapshot recomputation.
        g.toggle_pause();
        assert!(g.paused);
        g.track_rate(9999.0);
        g.tick(25, 5);
        assert_eq!(g.y_label(), "165.0 FE/t");
    }

    #[test]
    fn math_expression_parser_handles_ops_precedence_and_errors() {
        assert_eq!(eval_math_expression("2 + 3 * 4"), Ok(14));
        assert_eq!(eval_math_expression("(2 + 3) * 4"), Ok(20));
        assert_eq!(eval_math_expression("2 ^ 10"), Ok(1024));
        assert_eq!(eval_math_expression("10 / 4"), Ok(3)); // rounds 2.5 -> 3
        assert_eq!(eval_math_expression("-5 + 8"), Ok(3));
        assert_eq!(eval_math_expression("1,000 + 2_500"), Ok(3500));
        assert_eq!(eval_math_expression("2^3^2"), Ok(512)); // right-associative
        assert_eq!(eval_math_expression("1 / 0"), Err(MathError::DivisionByZero));
        assert_eq!(eval_math_expression("(1 + 2"), Err(MathError::UnmatchedParen));
        assert_eq!(eval_math_expression(""), Err(MathError::Empty));
        assert_eq!(eval_math_expression("abc"), Err(MathError::UnexpectedChar('a')));
    }

    #[test]
    fn monitor_multiblock_detects_1x1_1x3_and_3x3_layouts() {
        let cfg = EnergyMeterConfig::default();

        // Single 1x1 block -> normal.
        let r1 = find_monitor_rectangle([0, 64, 0], Direction::North, Direction::Down, cfg, |p| {
            p == [0, 64, 0]
        });
        assert_eq!((r1.width, r1.height), (1, 1));
        assert_eq!(r1.cells[0].1, MultiblockType::Normal);
        assert!(r1.cells[0].2);

        // 3x3 wall facing North (right = West, up = Up).
        let is_3x3 = |p: [i32; 3]| p[2] == 0 && (0..3).contains(&p[0]) && (64..67).contains(&p[1]);
        let r3 = find_monitor_rectangle([1, 65, 0], Direction::North, Direction::Down, cfg, is_3x3);
        assert_eq!((r3.width, r3.height), (3, 3));
        assert_eq!(r3.controller, [2, 64, 0]); // bottom-left looking north
        assert_eq!(r3.cells.len(), 9);
        assert_eq!(compute_multiblock_type(1, 1, 3, 3), MultiblockType::Middle);
        assert_eq!(compute_multiblock_type(0, 0, 3, 3), MultiblockType::CornerDL);
        assert_eq!(compute_multiblock_type(2, 0, 3, 3), MultiblockType::CornerDR);
        assert_eq!(compute_multiblock_type(0, 2, 3, 3), MultiblockType::CornerUL);
        assert_eq!(compute_multiblock_type(2, 2, 3, 3), MultiblockType::CornerUR);
        assert_eq!(compute_multiblock_type(1, 2, 3, 3), MultiblockType::SideU);
        assert_eq!(compute_multiblock_type(1, 0, 3, 3), MultiblockType::SideD);
        assert_eq!(compute_multiblock_type(0, 1, 3, 3), MultiblockType::SideL);
        assert_eq!(compute_multiblock_type(2, 1, 3, 3), MultiblockType::SideR);

        // 3x1 horizontal bar and 1x3 vertical bar.
        assert_eq!(compute_multiblock_type(1, 0, 3, 1), MultiblockType::Horizontal);
        assert_eq!(compute_multiblock_type(0, 1, 1, 3), MultiblockType::Vertical);
    }

    #[test]
    fn meter_state_tick_and_status_transitions() {
        let mut m = MeterState::default();
        assert_eq!(m.connection_status, ConnectionStatus::Disconnected);
        assert_eq!(m.analog_signal(), 0);

        m.io_config.set(Direction::North, IoSettingWithPriority::IN);
        assert_eq!(m.update_connection_status(), false); // still needs output in Split mode
        m.set_transfer_mode(TransferMode::Consume);
        assert_eq!(m.connection_status, ConnectionStatus::Idle);

        let (acc, _) = m.inject(500, false, &[], 0);
        assert_eq!(acc, 500);
        assert_eq!(m.connection_status, ConnectionStatus::Consuming);

        assert!(m.tick(5));
        assert!((m.energy_rate - 100.0).abs() < 1e-9);
        assert_eq!(m.total_energy, 500);
        assert!(m.analog_signal() > 0);
    }

    #[test]
    fn command_parser_handles_all_subcommands() {
        assert_eq!(
            parse_command("/energymeter status 1 64 -2"),
            Some(MeterCommand::Status { pos: [1, 64, -2] })
        );
        assert_eq!(
            parse_command("energymeter io 0 70 0 east out 4"),
            Some(MeterCommand::Io {
                pos: [0, 70, 0],
                dir: Direction::East,
                setting: IoSetting::Out,
                priority: 4,
            })
        );
        assert_eq!(
            parse_command("energymeter set 0 70 0 limit 2^10"),
            Some(MeterCommand::Set {
                pos: [0, 70, 0],
                key: "limit".into(),
                value: "2^10".into(),
            })
        );
        assert_eq!(
            parse_command("energymeter inject 0 70 0 1000"),
            Some(MeterCommand::Inject { pos: [0, 70, 0], amount: 1000 })
        );
        assert_eq!(
            parse_command("energymeter calc (5 + 5) * 3"),
            Some(MeterCommand::Calc { expr: "(5 + 5) * 3".into() })
        );
        assert_eq!(
            parse_command("energymeter format 1250000"),
            Some(MeterCommand::Format { value: "1250000".into() })
        );
        assert_eq!(parse_command("say hello"), None);
    }

    #[test]
    fn monitor_cells_in_rect_matches_find_monitor_rectangle() {
        let cfg = EnergyMeterConfig::default();
        let is_wall = |p: [i32; 3]| p[2] == 0 && (1..=3).contains(&p[0]) && (100..=101).contains(&p[1]);
        let rect = find_monitor_rectangle([2, 100, 0], Direction::North, Direction::Down, cfg, is_wall);
        assert_eq!((rect.width, rect.height), (3, 2));
        let cells = monitor_cells_in_rect(rect.controller, rect.width, rect.height, Direction::North, Direction::Down);
        assert_eq!(cells.len(), 6);
        let expected: Vec<[i32; 3]> = rect.cells.iter().map(|(p, _, _)| *p).collect();
        assert_eq!(cells, expected);
        assert!(monitor_cells_in_rect([0, 100, 0], 0, 2, Direction::North, Direction::Down).is_empty());
    }

    #[test]
    fn inject_and_tick_never_double_count_total_energy() {
        let mut m = MeterState::default();
        m.io_config.set(Direction::South, IoSettingWithPriority::IN);
        m.io_config.set(Direction::East, IoSettingWithPriority::out(4));
        m.set_transfer_limit(2000);

        let (acc, alloc) = m.inject(5000, false, &[5000], 42);
        assert_eq!(acc, 2000);
        assert_eq!(alloc, vec![2000]);
        assert_eq!(m.total_energy, 0);
        assert!(m.format_status_line().contains("Pending: 2.0 kFE"));

        assert!(m.tick(5));
        assert_eq!(m.total_energy, 2000);
        assert!((m.energy_rate - 400.0).abs() < 1e-9);
        assert!(!m.format_status_line().contains("Pending:"));

        // Subsequent silent interval commits 0 additional energy.
        assert!(m.tick(10));
        assert_eq!(m.total_energy, 2000);
        assert!((m.energy_rate - 0.0).abs() < 1e-9);
    }

    #[test]
    fn format_energy_handles_edge_cases_and_high_si_prefixes() {
        assert_eq!(format_energy(-1500.0).energy_with_unit(), "-1.5 kFE/t");
        assert_eq!(format_energy(f64::NAN).energy_with_unit(), "0.0 FE/t");
        assert_eq!(format_energy(f64::INFINITY).energy_with_unit(), "0.0 FE/t");
        assert_eq!(format_energy(1.0e15).energy_with_unit(), "1.0 PFE/t");
        assert_eq!(format_energy(1.0e18).energy_with_unit(), "1.0 EFE/t");
        assert_eq!(format_energy(1.0e21).energy_with_unit(), "1.0 ZFE/t");
        assert_eq!(format_energy(1.0e24).energy_with_unit(), "1.0 YFE/t");
    }

    #[test]
    fn placement_orientation_matches_facing_entity_block() {
        // Horizontal look toward player from South (+Z) -> facing South, bottom Down.
        assert_eq!(Direction::from_look_toward_player(0.0, 0.0, 1.0), (Direction::South, Direction::Down));
        // Looking downward from South (vector toward player points +Y, +Z) -> facing Up, bottom South.
        assert_eq!(Direction::from_look_toward_player(0.0, 0.9, 0.3), (Direction::Up, Direction::South));
        // Looking upward from South (vector toward player points -Y, +Z) -> facing Down, bottom North.
        assert_eq!(Direction::from_look_toward_player(0.0, -0.9, 0.3), (Direction::Down, Direction::North));
    }

    #[test]
    fn math_parser_rejects_trailing_garbage_and_handles_nested_unary() {
        assert_eq!(eval_math_expression("--5 + -(2 + 1)"), Ok(2));
        assert_eq!(eval_math_expression("12 34"), Err(MathError::UnexpectedToken));
        assert_eq!(eval_math_expression("1 + (2 * (3 + 4))"), Ok(15));
    }

    #[test]
    fn io_config_front_face_guard_applies_to_all_facings() {
        for facing in Direction::ALL {
            let mut cfg = IoConfig::default();
            assert!(cfg
                .set_respecting_front(facing, facing, TransferMode::Split, IoSettingWithPriority::IN)
                .is_err());
            assert_eq!(
                cfg.set_respecting_front(facing, facing.opposite(), TransferMode::Split, IoSettingWithPriority::IN),
                Ok(true)
            );
        }
    }
}
