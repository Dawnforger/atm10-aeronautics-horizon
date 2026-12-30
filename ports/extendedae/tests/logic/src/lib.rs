#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_block_ids_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("ExtendedAE"));
        assert_eq!(BLOCK_IDS.len(), 35);
        for id in BLOCK_IDS {
            assert!(is_valid_id(id), "invalid block id: {id}");
        }
    }

    #[test]
    fn config_defaults_and_clamping() {
        let cfg = Config::default();
        assert_eq!(cfg.ex_bus_speed, 8);
        assert!((cfg.inf_cell_cost - 8.0).abs() < 1e-9);
        assert!((cfg.wireless_max_range - 1000.0).abs() < 1e-9);
        assert!((cfg.wireless_power_multiplier - 1.0).abs() < 1e-9);
        assert_eq!(cfg.modifier_multipliers, [2, 3, 5, 7]);
        assert_eq!(cfg.oversize_multiplier, 16);
        assert!(cfg.allow_assembler_circuits);
        assert_eq!(cfg.assembler_matrix_size, 6);
        assert_eq!(cfg.oversize_slot_limit(64), 1024);
        assert_eq!(cfg.pattern_modifier_number(2), 5);
        assert_eq!(cfg.pattern_modifier_number(99), 2);

        let extreme = Config {
            ex_bus_speed: 999,
            inf_cell_cost: 0.0,
            wireless_max_range: 1.0,
            wireless_power_multiplier: 500.0,
            modifier_multipliers: [2, 3, 5, 7],
            oversize_multiplier: 1,
            allow_assembler_circuits: false,
            assembler_matrix_size: 40,
        }
        .clamped();
        assert_eq!(extreme.ex_bus_speed, 128);
        assert!((extreme.inf_cell_cost - 0.1).abs() < 1e-9);
        assert!((extreme.wireless_max_range - 10.0).abs() < 1e-9);
        assert!((extreme.wireless_power_multiplier - 100.0).abs() < 1e-9);
        assert_eq!(extreme.oversize_multiplier, 2);
        assert_eq!(extreme.assembler_matrix_size, 16);
    }

    #[test]
    fn speed_card_map_matches_fcutil_exact() {
        assert_eq!(speed_card_map(0, 1), 2);
        assert_eq!(speed_card_map(1, 1), 3);
        assert_eq!(speed_card_map(2, 1), 5);
        assert_eq!(speed_card_map(3, 1), 10);
        assert_eq!(speed_card_map(4, 1), 50);
        assert_eq!(speed_card_map(9, 2), 100);

        assert_eq!(ticks_for_machine(200, 0), 100);
        assert_eq!(ticks_for_machine(200, 1), 67);
        assert_eq!(ticks_for_machine(200, 2), 40);
        assert_eq!(ticks_for_machine(200, 3), 20);
        assert_eq!(ticks_for_machine(200, 4), 4);
    }

    #[test]
    fn entro_budding_growth_and_decay_chains() {
        assert_eq!(
            degrade_entro_budding("extendedae:entro_budding_fully"),
            Some("extendedae:entro_budding_mostly")
        );
        assert_eq!(
            degrade_entro_budding("extendedae:entro_budding_mostly"),
            Some("extendedae:entro_budding_half")
        );
        assert_eq!(
            degrade_entro_budding("extendedae:entro_budding_half"),
            Some("extendedae:entro_budding_hardly")
        );
        assert_eq!(
            degrade_entro_budding("extendedae:entro_budding_hardly"),
            Some("minecraft:quartz_block")
        );
        assert_eq!(degrade_entro_budding("minecraft:stone"), None);

        assert_eq!(
            next_entro_cluster_stage("minecraft:air"),
            Some("extendedae:entro_cluster_small")
        );
        assert_eq!(
            next_entro_cluster_stage("minecraft:water"),
            Some("extendedae:entro_cluster_small")
        );
        assert_eq!(
            next_entro_cluster_stage("extendedae:entro_cluster_small"),
            Some("extendedae:entro_cluster_medium")
        );
        assert_eq!(
            next_entro_cluster_stage("extendedae:entro_cluster_medium"),
            Some("extendedae:entro_cluster_large")
        );
        assert_eq!(
            next_entro_cluster_stage("extendedae:entro_cluster_large"),
            Some("extendedae:entro_cluster")
        );
        assert_eq!(next_entro_cluster_stage("extendedae:entro_cluster"), None);
        assert_eq!(next_entro_cluster_stage("minecraft:stone"), None);

        // No growth on failed roll
        let skip = evaluate_entro_random_tick("extendedae:entro_budding_fully", "minecraft:air", 1, 1, 0);
        assert_eq!(skip.new_cluster_block, None);
        assert_eq!(skip.degraded_self, None);

        // Growth without decay
        let grow = evaluate_entro_random_tick("extendedae:entro_budding_fully", "minecraft:air", 0, 1, 3);
        assert_eq!(grow.grow_dir, Some(1));
        assert_eq!(grow.new_cluster_block, Some("extendedae:entro_cluster_small"));
        assert_eq!(grow.degraded_self, None);

        // Growth with decay
        let decay = evaluate_entro_random_tick(
            "extendedae:entro_budding_half",
            "extendedae:entro_cluster_medium",
            0,
            4,
            0,
        );
        assert_eq!(decay.new_cluster_block, Some("extendedae:entro_cluster_large"));
        assert_eq!(decay.degraded_self, Some("extendedae:entro_budding_hardly"));
    }

    #[test]
    fn crystal_fixer_state_machine_and_recipes() {
        assert_eq!(FIXER_RECIPES.len(), 6);
        assert_eq!(find_fixer_recipe("ae2:flawed_budding_quartz").unwrap().chance, 500);
        assert_eq!(find_fixer_recipe("extendedae:entro_budding_half").unwrap().chance, 7000);
        assert!(find_fixer_recipe("minecraft:cobblestone").is_none());

        let mut fixer = CrystalFixerState {
            progress: 0,
            energy: CRYSTAL_FIXER_POWER_MAX,
            fuel_count: 2,
        };
        assert_eq!(
            fixer.tick("extendedae:entro_budding_hardly", 40, 0),
            FixerTickResult::Working { progress: 40 }
        );
        assert_eq!(
            fixer.tick("extendedae:entro_budding_hardly", 60, 6999),
            FixerTickResult::Succeeded {
                output: "extendedae:entro_budding_half"
            }
        );
        assert_eq!(fixer.fuel_count, 1);
        assert_eq!(fixer.progress, 0);

        // Failure still consumes fuel
        assert_eq!(
            fixer.tick("extendedae:entro_budding_half", 100, 7000),
            FixerTickResult::Failed
        );
        assert_eq!(fixer.fuel_count, 0);
        assert_eq!(
            fixer.tick("extendedae:entro_budding_half", 100, 0),
            FixerTickResult::Idle
        );
    }

    #[test]
    fn wireless_power_and_hub_ports() {
        let d = block_distance([0, 0, 0], [3, 4, 0]);
        assert!((d - 5.0).abs() < 1e-9);

        // Exact formula: max(1, d * ln(d) * (1 - disc)) * mult
        let p0 = wireless_link_power(100.0, 0, 0, 1.0);
        let expected = 100.0 * 100.0_f64.ln();
        assert!((p0 - expected).abs() < 1e-6);

        // 4 energy cards = 40% discount
        let p4 = wireless_link_power(100.0, 4, 0, 1.0);
        assert!((p4 - expected * 0.6).abs() < 1e-6);

        // 100% discount clamps at 1.0 * multiplier
        let p_min = wireless_link_power(100.0, 10, 0, 2.5);
        assert!((p_min - 2.5).abs() < 1e-9);

        // Validation
        assert_eq!(
            validate_wireless_link("minecraft:overworld", [0, 0, 0], "minecraft:the_nether", [0, 0, 0], 1000.0),
            Err(WirelessLinkError::DifferentDimension)
        );
        assert_eq!(
            validate_wireless_link("minecraft:overworld", [1, 2, 3], "minecraft:overworld", [1, 2, 3], 1000.0),
            Err(WirelessLinkError::SamePosition)
        );
        assert!(matches!(
            validate_wireless_link("minecraft:overworld", [0, 0, 0], "minecraft:overworld", [2000, 0, 0], 1000.0),
            Err(WirelessLinkError::OutOfRange { .. })
        ));
        assert!((validate_wireless_link("minecraft:overworld", [0, 0, 0], "minecraft:overworld", [6, 8, 0], 1000.0).unwrap() - 10.0).abs() < 1e-9);

        // Hub supports exactly 8 ports
        let mut hub = WirelessHubState::default();
        assert!((hub.total_power_usage([0, 0, 0], 1.5) - 1.5).abs() < 1e-9);
        for i in 0..8 {
            assert_eq!(hub.allocate_port("minecraft:overworld".into(), [10 + i, 0, 0]), Ok(i as usize));
        }
        assert_eq!(hub.connected_count(), 8);
        assert_eq!(
            hub.allocate_port("minecraft:overworld".into(), [99, 0, 0]),
            Err(WirelessLinkError::HubFull)
        );
        assert!(hub.kill_port(3).is_some());
        assert_eq!(hub.connected_count(), 7);
        assert_eq!(hub.allocate_port("minecraft:overworld".into(), [50, 0, 0]), Ok(3));
        assert!(hub.total_power_usage([0, 0, 0], 1.0) > 8.0);

        assert_eq!(ae_color_name(0), "white");
        assert_eq!(ae_color_name(15), "green");
        assert_eq!(ae_color_name(16), "fluix");
    }

    #[test]
    fn assembler_matrix_multiblock_validation() {
        assert!(!check_matrix_scale([0, 0, 0], [1, 2, 2], 6)); // too small
        assert!(check_matrix_scale([0, 0, 0], [2, 2, 2], 6)); // 3x3x3
        assert!(check_matrix_scale([0, 0, 0], [6, 6, 6], 6)); // 7x7x7
        assert!(!check_matrix_scale([0, 0, 0], [7, 2, 2], 6)); // too large

        // Valid 3x3x3 matrix with 1 crafter core at center
        let summary = validate_matrix([0, 0, 0], [2, 2, 2], 6, |p| {
            let id = match matrix_cell_role(p, [0, 0, 0], [2, 2, 2]) {
                MatrixCellRole::Edge => "extendedae:assembler_matrix_frame",
                MatrixCellRole::Face => {
                    if p[1] == 2 {
                        "extendedae:assembler_matrix_glass"
                    } else {
                        "extendedae:assembler_matrix_wall"
                    }
                }
                MatrixCellRole::Interior => "extendedae:assembler_matrix_crafter",
            };
            Some(id.to_string())
        })
        .unwrap();
        assert_eq!(summary.dimensions(), [3, 3, 3]);
        assert_eq!(summary.crafters, 1);
        assert_eq!(summary.total_threads(), 8);
        assert_eq!(summary.patterns, 0);
        assert_eq!(summary.total_pattern_slots(), 0);

        // Invalid edge block
        let err = validate_matrix([0, 0, 0], [2, 2, 2], 6, |p| {
            if p == [0, 0, 0] {
                Some("minecraft:stone".into())
            } else {
                Some(match matrix_cell_role(p, [0, 0, 0], [2, 2, 2]) {
                    MatrixCellRole::Edge => "extendedae:assembler_matrix_frame".into(),
                    MatrixCellRole::Face => "extendedae:assembler_matrix_wall".into(),
                    MatrixCellRole::Interior => "extendedae:assembler_matrix_pattern".into(),
                })
            }
        });
        assert!(err.is_err());

        // 4x4x4 with mixed cores: interior is 2x2x2 = 8 blocks
        let m4 = validate_matrix([0, 0, 0], [3, 3, 3], 6, |p| {
            Some(match matrix_cell_role(p, [0, 0, 0], [3, 3, 3]) {
                MatrixCellRole::Edge => "extendedae:assembler_matrix_frame".into(),
                MatrixCellRole::Face => "extendedae:assembler_matrix_glass".into(),
                MatrixCellRole::Interior => {
                    if p[0] == 1 && p[1] == 1 {
                        "extendedae:assembler_matrix_crafter".into()
                    } else if p[0] == 2 && p[1] == 1 {
                        "extendedae:assembler_matrix_pattern".into()
                    } else {
                        "extendedae:assembler_matrix_speed".into()
                    }
                }
            })
        })
        .unwrap();
        assert_eq!(m4.crafters, 2);
        assert_eq!(m4.patterns, 2);
        assert_eq!(m4.speed_cores, 4);
        assert_eq!(m4.total_threads(), 16);
        assert_eq!(m4.total_pattern_slots(), 72);
    }

    #[test]
    fn machine_progress_and_comparator() {
        let mut m = MachineProgress::crystal_assembler();
        assert_eq!(m.analog_output(), 0);
        m.speed_cards = 4; // 50 progress/tick -> 4 ticks for 200
        assert!(!m.tick(true));
        assert_eq!(m.progress, 50);
        assert!(m.analog_output() > 0 && m.analog_output() <= 15);
        assert!(!m.tick(true));
        assert!(!m.tick(true));
        assert!(m.tick(true));
        assert_eq!(m.progress, 0);
        assert!(!m.tick(false));
        assert_eq!(m.analog_output(), 0);
    }

    #[test]
    fn void_cell_pattern_modifier_cutter_and_tape() {
        let mut mode = VoidMode::Trash;
        assert_eq!(mode.absorb(0, 500), (0, 0));
        mode = mode.next();
        assert_eq!(mode, VoidMode::MatterBalls);
        assert_eq!(mode.output_item(), Some("ae2:matter_ball"));
        assert_eq!(mode.absorb(100, 500), (2, 88));
        mode = mode.next();
        assert_eq!(mode, VoidMode::Singularity);
        assert_eq!(mode.output_item(), Some("ae2:singularity"));
        assert_eq!(mode.absorb(0, 256_005), (1, 5));
        assert_eq!(mode.next(), VoidMode::Trash);

        assert_eq!(scale_pattern_amount(4, 3, true), Some(12));
        assert_eq!(scale_pattern_amount(10, 5, false), Some(2));
        assert_eq!(scale_pattern_amount(10, 3, false), None);
        assert_eq!(scale_pattern_amount(10, 0, true), None);

        assert_eq!(CUTTER_RECIPES.len(), 7);
        assert_eq!(find_cutter_recipe("ae2:quartz_block").unwrap().count, 4);
        assert_eq!(find_cutter_recipe("extendedae:entro_block").unwrap().count, 4);
        assert_eq!(find_cutter_recipe("extendedae:fishbig").unwrap().output, "minecraft:pufferfish");
        assert_eq!(find_cutter_recipe("extendedae:mddyue").unwrap().output, "minecraft:egg");
        assert!(find_cutter_recipe("minecraft:dirt").is_none());

        assert!(is_packable_device("extendedae:crystal_assembler"));
        assert!(is_packable_device("extendedae:wireless_hub"));
        assert!(!is_packable_device("minecraft:stone"));
    }

    #[test]
    fn entro_budding_cave_and_void_air_and_matrix_errors() {
        assert_eq!(
            next_entro_cluster_stage("minecraft:cave_air"),
            Some("extendedae:entro_cluster_small")
        );
        assert_eq!(
            next_entro_cluster_stage("minecraft:void_air"),
            Some("extendedae:entro_cluster_small")
        );
        // Unloaded block inside matrix fails cleanly
        assert!(validate_matrix([0, 0, 0], [2, 2, 2], 6, |_| None).is_err());
        // Wrong face block fails cleanly
        let bad_face = validate_matrix([0, 0, 0], [2, 2, 2], 6, |p| {
            Some(match matrix_cell_role(p, [0, 0, 0], [2, 2, 2]) {
                MatrixCellRole::Edge => "extendedae:assembler_matrix_frame".into(),
                MatrixCellRole::Face => "minecraft:glass".into(),
                MatrixCellRole::Interior => "extendedae:assembler_matrix_speed".into(),
            })
        });
        assert!(bad_face.is_err());
        // Wrong interior block fails cleanly
        let bad_core = validate_matrix([0, 0, 0], [2, 2, 2], 6, |p| {
            Some(match matrix_cell_role(p, [0, 0, 0], [2, 2, 2]) {
                MatrixCellRole::Edge => "extendedae:assembler_matrix_frame".into(),
                MatrixCellRole::Face => "extendedae:assembler_matrix_wall".into(),
                MatrixCellRole::Interior => "minecraft:air".into(),
            })
        });
        assert!(bad_core.is_err());
    }

    #[test]
    fn crystal_fixer_all_recipes_and_idle_on_zero_fuel() {
        for r in FIXER_RECIPES {
            assert_eq!(find_fixer_recipe(r.input), Some(r));
            let mut st = CrystalFixerState {
                progress: 0,
                energy: CRYSTAL_FIXER_POWER_MAX,
                fuel_count: 0,
            };
            assert_eq!(st.tick(r.input, 50, 0), FixerTickResult::Idle);
        }
        // Unknown target resets partial progress
        let mut st = CrystalFixerState {
            progress: 42,
            energy: 100,
            fuel_count: 3,
        };
        assert_eq!(st.tick("minecraft:stone", 10, 0), FixerTickResult::Idle);
        assert_eq!(st.progress, 0);
        assert_eq!(st.fuel_count, 3);
    }

    #[test]
    fn wireless_greater_cards_and_hub_power() {
        let base = wireless_link_power(100.0, 0, 0, 1.0);
        let greater = wireless_link_power(100.0, 0, 2, 1.0); // 40% discount
        assert!((greater - base * 0.6).abs() < 1e-6);

        let mut hub = WirelessHubState {
            energy_cards: 2,
            greater_energy_cards: 1, // 40% discount
            ..Default::default()
        };
        hub.allocate_port("minecraft:overworld".into(), [100, 0, 0]).unwrap();
        hub.allocate_port("minecraft:overworld".into(), [0, 0, 100]).unwrap();
        assert!((hub.total_power_usage([0, 0, 0], 1.0) - base * 0.6 * 2.0).abs() < 1e-5);
        assert!(hub.kill_port(99).is_none());
    }
}
