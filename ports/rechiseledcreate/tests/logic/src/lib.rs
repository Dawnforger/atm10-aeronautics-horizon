#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{self, catalog, BlockShape, ChiselState, ChiselTickEvent, Direction};

    #[test]
    fn mod_id_and_catalog_counts_match_upstream_jar() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("BadId!"));

        assert_eq!(catalog::ALL_BLOCKS.len(), 242);
        assert_eq!(catalog::WINDOW_BLOCKS.len(), 146);
        assert_eq!(catalog::FULL_BLOCKS.len(), 39);
        assert_eq!(catalog::SLAB_BLOCKS.len(), 28);
        assert_eq!(catalog::STAIR_BLOCKS.len(), 28);
        assert_eq!(
            catalog::WINDOW_BLOCKS.len()
                + catalog::FULL_BLOCKS.len()
                + catalog::SLAB_BLOCKS.len()
                + catalog::STAIR_BLOCKS.len()
                + 1,
            catalog::ALL_BLOCKS.len()
        );
        assert!(catalog::ALL_BLOCKS.contains(&rules::MECHANICAL_CHISEL_ID));
        assert_eq!(catalog::CHISELING_FAMILIES.len(), 25);
        assert!((rules::STRESS_IMPACT_PER_RPM - 3.0).abs() < f64::EPSILON);
    }

    #[test]
    fn every_catalog_block_id_is_valid_and_unique() {
        let mut seen = std::collections::BTreeSet::new();
        for id in catalog::ALL_BLOCKS {
            assert!(rules::is_valid_id(id), "invalid block id: {id}");
            assert!(id.starts_with("rechiseledcreate:"), "unexpected namespace: {id}");
            assert!(seen.insert(*id), "duplicate block id: {id}");
        }
    }

    #[test]
    fn worth_conversion_is_exact_in_half_units() {
        // 1 block (worth 2) -> 2 slabs (worth 1)
        let r = rules::convert_worth(1, 2, 1);
        assert_eq!(r.result, 2);
        assert_eq!(r.leftover, 0);

        // 2 slabs (worth 1) -> 1 block (worth 2)
        let r2 = rules::convert_worth(2, 1, 2);
        assert_eq!(r2.result, 1);
        assert_eq!(r2.leftover, 0);

        // 1 slab (worth 1) -> block (worth 2): indivisible, leftover > 0
        let r3 = rules::convert_worth(1, 1, 2);
        assert_eq!(r3.result, 0);
        assert_eq!(r3.leftover, 1);

        // 1 block -> 1 block
        let r4 = rules::convert_worth(5, 2, 2);
        assert_eq!(r4.result, 5);
        assert_eq!(r4.leftover, 0);
    }

    #[test]
    fn unfiltered_recipe_lookup_preserves_shape_and_connecting_flag() {
        // Connecting rose quartz bricks -> only connecting full blocks.
        let conn = rules::resolve_recipes("rechiseledcreate:rose_quartz_bricks_connecting", None);
        assert!(conn.len() >= 5);
        assert!(conn.iter().all(|o| o.count == 1));
        assert!(conn.iter().all(|o| o.item.ends_with("_connecting")));

        // Regular rose quartz bricks -> only non-connecting full blocks.
        let reg = rules::resolve_recipes("rechiseledcreate:rose_quartz_bricks", None);
        assert!(reg.len() >= 5);
        assert!(reg.iter().all(|o| !o.item.ends_with("_connecting")));

        // Slab input -> slab outputs only when unfiltered.
        let slabs = rules::resolve_recipes("rechiseledcreate:andesite_cut_polished_slab_connecting", None);
        assert!(!slabs.is_empty());
        assert!(slabs.iter().all(|o| o.item.contains("_slab")));
    }

    #[test]
    fn filtered_recipe_lookup_allows_cross_shape_and_worth_conversion() {
        // Full block -> slab with filter yields 2 slabs per block!
        let out = rules::resolve_recipes(
            "create:cut_andesite",
            Some("rechiseledcreate:andesite_cut_polished_slab_connecting"),
        );
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].item, "rechiseledcreate:andesite_cut_polished_slab_connecting");
        assert_eq!(out[0].count, 2);

        // Single slab -> full block with filter is rejected (leftover != 0).
        let impossible = rules::resolve_recipes(
            "rechiseledcreate:andesite_cut_polished_slab_connecting",
            Some("create:cut_andesite"),
        );
        assert!(impossible.is_empty());

        // Cross regular <-> connecting works with filter.
        let cross = rules::resolve_recipes(
            "rechiseledcreate:rose_quartz_bricks",
            Some("rechiseledcreate:rose_quartz_chiseled_connecting"),
        );
        assert_eq!(cross.len(), 1);
        assert_eq!(cross[0].count, 1);
    }

    #[test]
    fn mechanical_chisel_speed_step_and_duration_match_bytecode() {
        assert!((rules::speed_step(0.0) - 1.0).abs() < f32::EPSILON);
        assert!((rules::speed_step(12.0) - 1.0).abs() < f32::EPSILON);
        assert!((rules::speed_step(24.0) - 1.0).abs() < f32::EPSILON);
        assert!((rules::speed_step(48.0) - 2.0).abs() < f32::EPSILON);
        assert!((rules::speed_step(-96.0) - 4.0).abs() < f32::EPSILON);
        assert!((rules::speed_step(9999.0) - 128.0).abs() < f32::EPSILON);

        // 50 * max(1, count / 5)
        assert!((rules::start_duration(1) - 50.0).abs() < f32::EPSILON);
        assert!((rules::start_duration(4) - 50.0).abs() < f32::EPSILON);
        assert!((rules::start_duration(5) - 50.0).abs() < f32::EPSILON);
        assert!((rules::start_duration(10) - 100.0).abs() < f32::EPSILON);
        assert!((rules::start_duration(64) - 600.0).abs() < f32::EPSILON);
    }

    #[test]
    fn movement_vector_placement_and_capability_rules() {
        assert_eq!(rules::item_movement_vec(false, 32.0), [1, 0, 0]);
        assert_eq!(rules::item_movement_vec(false, -32.0), [-1, 0, 0]);
        assert_eq!(rules::item_movement_vec(true, 32.0), [0, 0, -1]);
        assert_eq!(rules::item_movement_vec(true, -32.0), [0, 0, 1]);

        assert_eq!(rules::movement_direction(false, 32.0), Direction::East);
        assert_eq!(rules::movement_direction(false, -32.0), Direction::West);
        assert_eq!(rules::movement_direction(true, 32.0), Direction::North);
        assert_eq!(rules::movement_direction(true, -32.0), Direction::South);

        assert!(rules::placement_axis_along_first(Direction::East));
        assert!(rules::placement_axis_along_first(Direction::West));
        assert!(!rules::placement_axis_along_first(Direction::North));
        assert!(!rules::placement_axis_along_first(Direction::South));

        assert!(!rules::can_insert_from(Direction::Down));
        for side in [
            Direction::Up,
            Direction::North,
            Direction::South,
            Direction::East,
            Direction::West,
        ] {
            assert!(rules::can_insert_from(side));
        }

        assert!(rules::is_wood_sound("rechiseledcreate:acacia_window_covered"));
        assert!(!rules::is_wood_sound("rechiseledcreate:rose_quartz_bricks"));
    }

    #[test]
    fn pick_recipe_index_skips_input_item() {
        let recipes = rules::resolve_recipes("rechiseledcreate:rose_quartz_bricks", None);
        for seed in 0..recipes.len() {
            let idx = rules::pick_recipe_index(&recipes, "rechiseledcreate:rose_quartz_bricks", seed);
            assert_ne!(recipes[idx].item, "rechiseledcreate:rose_quartz_bricks");
        }
    }

    #[test]
    fn state_machine_runs_full_start_process_apply_eject_cycle() {
        let mut s = ChiselState {
            speed_rpm: 48.0, // step = 2.0/tick
            filter: Some("rechiseledcreate:rose_quartz_chiseled".to_string()),
            ..Default::default()
        };
        assert!(s.can_process());
        assert!(s.insert_input("rechiseledcreate:rose_quartz_bricks", 4));
        assert!(!s.insert_input("rechiseledcreate:rose_quartz_bricks", 1)); // occupied

        // Tick 1: starts with duration 50.
        match s.tick() {
            ChiselTickEvent::Started { duration_ticks, .. } => assert_eq!(duration_ticks, 50),
            other => panic!("expected Started, got {other:?}"),
        }

        // Advance until Applied (50 -> <5 at step 2/tick = 23 ticks).
        let mut applied = None;
        let mut ejected = None;
        for _ in 0..60 {
            match s.tick() {
                ChiselTickEvent::Applied {
                    output,
                    overflow,
                    wood_sound,
                } => {
                    assert!(!wood_sound);
                    assert!(overflow.is_none());
                    applied = Some(output);
                }
                ChiselTickEvent::Ejected { output, direction } => {
                    ejected = Some((output, direction));
                    break;
                }
                _ => {}
            }
        }
        let app = applied.expect("should have applied recipe");
        assert_eq!(app.item, "rechiseledcreate:rose_quartz_chiseled");
        assert_eq!(app.count, 4);

        let (ej, dir) = ejected.expect("should have ejected output");
        assert_eq!(ej, app);
        assert_eq!(dir, Direction::East);
        assert!(s.is_empty());
    }

    #[test]
    fn state_machine_respects_facing_zero_speed_and_take_all() {
        let mut s = ChiselState {
            facing: Direction::North,
            ..Default::default()
        };
        assert!(!s.can_process());
        assert!(!s.insert_input("rechiseledcreate:rose_quartz_bricks", 1));

        s.facing = Direction::Up;
        s.speed_rpm = 0.0;
        assert!(s.insert_input("rechiseledcreate:rose_quartz_bricks", 3));
        assert_eq!(s.tick(), ChiselTickEvent::Idle);

        let taken = s.take_all();
        assert_eq!(taken.len(), 1);
        assert_eq!(taken[0].count, 3);
        assert!(s.is_empty());
    }

    #[test]
    fn state_machine_waits_on_unknown_item() {
        let mut s = ChiselState::default();
        assert!(s.insert_input("minecraft:dirt", 1));
        assert_eq!(s.tick(), ChiselTickEvent::NoRecipeWait);
        assert!((s.remaining_time - rules::NO_RECIPE_DURATION_TICKS).abs() < f32::EPSILON);
    }

    #[test]
    fn window_blocks_use_wood_sound_and_exist_in_families() {
        let mut s = ChiselState {
            speed_rpm: 24.0,
            filter: Some("rechiseledcreate:acacia_window_diagonal".to_string()),
            ..Default::default()
        };
        assert!(s.insert_input("rechiseledcreate:acacia_window_covered", 2));
        let _ = s.tick(); // Started
        let mut saw_wood = false;
        for _ in 0..80 {
            if let ChiselTickEvent::Applied {
                wood_sound,
                output,
                overflow,
            } = s.tick()
            {
                assert!(wood_sound);
                assert!(overflow.is_none());
                assert_eq!(output.item, "rechiseledcreate:acacia_window_diagonal");
                assert_eq!(output.count, 2);
                saw_wood = true;
                break;
            }
        }
        assert!(saw_wood);
    }

    #[test]
    fn analog_output_signal_bounds() {
        assert_eq!(rules::analog_output_signal(0, 0, 64), 0);
        assert_eq!(rules::analog_output_signal(1, 0, 64), 1);
        assert_eq!(rules::analog_output_signal(64, 64, 64), 15);
    }

    #[test]
    fn block_shape_all_covers_three_shapes() {
        assert_eq!(BlockShape::ALL.len(), 3);
        assert!(rules::all_variants("rechiseledcreate:rose_quartz_bricks").len() >= 10);
        assert!(rules::all_variants("minecraft:barrier").is_empty());
    }

    #[test]
    fn direction_helpers_and_slot_constants() {
        assert_eq!(rules::SLOT_INPUT, 0);
        assert_eq!(rules::SLOT_OUTPUT, 1);
        assert_eq!(rules::SLOT_COUNT, 2);
        assert_eq!(Direction::ALL.len(), 6);
        for d in Direction::ALL {
            assert_eq!(Direction::parse(d.as_str()), Some(d));
            assert_eq!(d.opposite().opposite(), d);
            let [dx, dy, dz] = d.offset();
            let [ox, oy, oz] = d.opposite().offset();
            assert_eq!([dx + ox, dy + oy, dz + oz], [0, 0, 0]);
        }
        assert_eq!(Direction::parse("invalid"), None);
        assert_eq!(rules::axis_for_face(Direction::East), "x");
        assert_eq!(rules::axis_for_face(Direction::West), "x");
        assert_eq!(rules::axis_for_face(Direction::North), "z");
        assert_eq!(rules::axis_for_face(Direction::South), "z");
        assert_eq!(rules::axis_for_face(Direction::Up), "y");
        assert_eq!(rules::axis_for_face(Direction::Down), "y");
    }

    #[test]
    fn family_lookup_preview_and_summary() {
        let fam = rules::family_for_item("rechiseledcreate:rose_quartz_bricks")
            .expect("should find rose_quartz family");
        assert_eq!(fam.id, "rechiseledcreate:polished_rose_quartz");

        let (out, cnt) = rules::preview_chisel("rechiseledcreate:rose_quartz_bricks", 4, None)
            .expect("should preview conversion");
        assert_ne!(out, "rechiseledcreate:rose_quartz_bricks");
        assert_eq!(cnt, 4);
        assert_eq!(rules::preview_chisel("rechiseledcreate:rose_quartz_bricks", 0, None), None);
        assert_eq!(rules::preview_chisel("minecraft:barrier", 1, None), None);

        let summary = rules::catalog_summary();
        assert!(summary.contains("242 blocks"));
        assert!(summary.contains("146 windows"));
        assert!(summary.contains("25 chiseling families"));
    }

    #[test]
    fn horizontal_direction_from_yaw_and_placement_flipped_match_bytecode() {
        assert_eq!(rules::horizontal_direction_from_yaw(0.0), Direction::South);
        assert_eq!(rules::horizontal_direction_from_yaw(90.0), Direction::West);
        assert_eq!(rules::horizontal_direction_from_yaw(180.0), Direction::North);
        assert_eq!(rules::horizontal_direction_from_yaw(-90.0), Direction::East);
        assert_eq!(rules::horizontal_direction_from_yaw(270.0), Direction::East);
        assert_eq!(rules::horizontal_direction_from_yaw(360.0), Direction::South);

        // Create MechanicalChiselBlock: flipped = axisDirection == POSITIVE (South, East)
        assert!(rules::placement_flipped(Direction::South));
        assert!(rules::placement_flipped(Direction::East));
        assert!(!rules::placement_flipped(Direction::North));
        assert!(!rules::placement_flipped(Direction::West));
    }

    #[test]
    fn overflow_output_splits_cleanly_at_stack_limit() {
        // 40 full blocks filtered to slabs -> 80 slabs = 64 kept + 16 overflow (zero item loss).
        let mut s = ChiselState {
            speed_rpm: 256.0,
            filter: Some("rechiseledcreate:andesite_cut_polished_slab_connecting".to_string()),
            ..Default::default()
        };
        assert!(s.insert_input("create:cut_andesite", 40));
        let _ = s.tick(); // Started
        let mut saw_applied = false;
        for _ in 0..80 {
            if let ChiselTickEvent::Applied {
                output,
                overflow,
                wood_sound,
            } = s.tick()
            {
                assert!(!wood_sound);
                assert_eq!(output.count, rules::MAX_STACK_SIZE);
                let extra = overflow.expect("expected 16 overflow slabs");
                assert_eq!(extra.item, output.item);
                assert_eq!(extra.count, 16);
                saw_applied = true;
                break;
            }
        }
        assert!(saw_applied);
    }

    #[test]
    fn negative_rpm_reverses_ejection_direction_and_all_decorative_blocks_are_in_families() {
        let mut s = ChiselState {
            axis_along_first: true,
            speed_rpm: -96.0,
            filter: Some("rechiseledcreate:rose_quartz_squares".to_string()),
            ..Default::default()
        };
        assert!(s.insert_input("rechiseledcreate:rose_quartz_bricks", 1));
        let _ = s.tick();
        let mut ejected_dir = None;
        for _ in 0..40 {
            if let ChiselTickEvent::Ejected { direction, .. } = s.tick() {
                ejected_dir = Some(direction);
                break;
            }
        }
        assert_eq!(ejected_dir, Some(Direction::South));

        for id in catalog::ALL_BLOCKS {
            if *id == rules::MECHANICAL_CHISEL_ID {
                continue;
            }
            assert!(
                rules::family_for_item(id).is_some(),
                "decorative block missing from chiseling families: {id}"
            );
        }
    }
}
