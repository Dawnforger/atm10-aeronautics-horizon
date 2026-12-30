#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::HashSet;

    #[test]
    fn mod_and_registry_ids_are_valid() {
        for id in [
            MOD_ID,
            RECIPE_TYPE,
            TAP_ID,
            SAP_COLLECTOR_ID,
            WOODEN_SAP_COLLECTOR_ID,
            CERAMIC_SAP_COLLECTOR_ID,
            TAP_BE_TYPE,
            COLLECTOR_BE_TYPE,
            COLORED_DRIP_PARTICLE_ID,
            TAPPABLE_TAG,
            TAPS_TAG,
            METAL_BUCKETS_TAG,
            WOODEN_BUCKETS_TAG,
            CERAMIC_BUCKETS_TAG,
        ] {
            assert!(is_valid_id(id), "expected valid id: {id}");
        }
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BadId"));
    }

    #[test]
    fn facing_placement_opposite_and_drip_offsets() {
        assert_eq!(Facing::for_tap_placement("north"), Facing::North);
        assert_eq!(Facing::for_tap_placement("east"), Facing::East);
        assert_eq!(Facing::for_tap_placement("south"), Facing::South);
        assert_eq!(Facing::for_tap_placement("west"), Facing::West);
        // Vertical faces fall back to north per TapBlock.getStateForPlacement
        assert_eq!(Facing::for_tap_placement("up"), Facing::North);
        assert_eq!(Facing::for_tap_placement("down"), Facing::North);

        assert_eq!(Facing::North.opposite(), Facing::South);
        assert_eq!(Facing::East.opposite(), Facing::West);
        assert_eq!(Facing::North.opposite().offset([0, 64, 0]), [0, 64, 1]);
        assert_eq!(Facing::East.opposite().offset([0, 64, 0]), [-1, 64, 0]);

        // Exact upstream spout offsets
        assert_eq!(Facing::East.drip_offset(), [0.41, 0.1875, 0.5]);
        assert_eq!(Facing::West.drip_offset(), [0.59, 0.1875, 0.5]);
        assert_eq!(Facing::North.drip_offset(), [0.5, 0.1875, 0.59]);
        assert_eq!(Facing::South.drip_offset(), [0.5, 0.1875, 0.41]);

        // Inner basin bounds match hollow bucket model across all 4 facings
        for f in Facing::ALL {
            let (x0, z0, x1, z1) = f.collector_basin_bounds();
            assert!((x1 - x0 - 9.0 / 16.0).abs() < 1e-6);
            assert!((z1 - z0 - 9.0 / 16.0).abs() < 1e-6);
            assert!(x0 > 0.0 && z0 > 0.0 && x1 < 1.0 && z1 < 1.0);
        }
    }

    #[test]
    fn bucket_to_collector_variant_mapping() {
        assert_eq!(
            CollectorKind::from_bucket("minecraft:bucket", |_| false),
            Some(CollectorKind::Metal)
        );
        assert_eq!(
            CollectorKind::from_bucket("mod:iron_pail", |t| t == METAL_BUCKETS_TAG),
            Some(CollectorKind::Metal)
        );
        assert_eq!(
            CollectorKind::from_bucket("tfc:wooden_bucket", |t| t == WOODEN_BUCKETS_TAG),
            Some(CollectorKind::Wooden)
        );
        assert_eq!(
            CollectorKind::from_bucket("ceramicbucket:ceramic_bucket", |t| t == CERAMIC_BUCKETS_TAG),
            Some(CollectorKind::Ceramic)
        );
        assert_eq!(CollectorKind::from_bucket("minecraft:stick", |_| false), None);

        assert_eq!(CollectorKind::Metal.drop_item(), Some("minecraft:bucket"));
        assert_eq!(CollectorKind::Wooden.drop_item(), None);
        assert_eq!(CollectorKind::Ceramic.drop_item(), None);
    }

    #[test]
    fn recipe_tick_rate_matches_upstream_formula() {
        let mut r = default_recipes().pop().unwrap();
        assert_eq!(r.processing_time, 1200);
        assert_eq!(r.tick_rate(), 12);

        r.processing_time = 2400;
        assert_eq!(r.tick_rate(), 24);

        r.processing_time = 50;
        assert_eq!(r.tick_rate(), 1);

        r.processing_time = 10_000;
        assert_eq!(r.tick_rate(), 10);

        r.processing_time = 25_000;
        assert_eq!(r.tick_rate(), 25);
    }

    #[test]
    fn adjusted_tap_modifier_matches_tree_util_formula() {
        // Upstream: modifier / max(1, count - 1)
        assert!((adjusted_tap_modifier(1.0, 0) - 1.0).abs() < 1e-6);
        assert!((adjusted_tap_modifier(1.0, 1) - 1.0).abs() < 1e-6);
        assert!((adjusted_tap_modifier(1.0, 2) - 1.0).abs() < 1e-6);
        assert!((adjusted_tap_modifier(1.0, 3) - 0.5).abs() < 1e-6);
        assert!((adjusted_tap_modifier(1.0, 4) - (1.0 / 3.0)).abs() < 1e-6);

        assert_eq!(progress_delta(12, 1.0, 1), 12);
        assert_eq!(progress_delta(12, 1.0, 2), 12);
        assert_eq!(progress_delta(12, 1.0, 3), 6);
        assert_eq!(progress_delta(12, 1.0, 4), 4);
    }

    #[test]
    fn collector_progress_and_fluid_level_scaling() {
        let r = default_recipes().pop().unwrap();
        assert_eq!(r.fluid_level_mb(0), 0);
        assert_eq!(r.fluid_level_mb(600), 500);
        assert_eq!(r.fluid_level_mb(1200), 1000);
        assert_eq!(r.fluid_level_mb(9999), 1000);

        assert_eq!(next_collector_progress(0, 1200, 12), 12);
        assert_eq!(next_collector_progress(1195, 1200, 12), 1200);
        assert_eq!(next_collector_progress(1500, 1200, 12), 1200);
    }

    #[test]
    fn harvest_item_and_result_selection() {
        assert!(harvest_item_matches(None, None));
        assert!(!harvest_item_matches(None, Some("minecraft:glass_bottle")));
        assert!(harvest_item_matches(Some("minecraft:glass_bottle"), Some("minecraft:glass_bottle")));
        assert!(!harvest_item_matches(Some("minecraft:glass_bottle"), None));
        assert!(!harvest_item_matches(Some("minecraft:glass_bottle"), Some("minecraft:bucket")));

        let r = TapRecipe {
            id: "treetap:test".to_string(),
            log: LogIngredient::Block("minecraft:oak_log".to_string()),
            result: "minecraft:water_bucket".to_string(),
            result_count: 1,
            wooden_result: Some("tfc:wooden_bucket".to_string()),
            ceramic_result: None,
            harvest_item: None,
            collect_bucket: true,
            processing_time: 1200,
            display_fluid: "minecraft:water".to_string(),
            fluid_color: "#ce9e11".to_string(),
            particle_color: "#6ec9dc".to_string(),
            required_block_count: 6,
            life_cycle: [0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0],
        };
        assert_eq!(r.result_for(CollectorKind::Metal), Some("minecraft:water_bucket"));
        assert_eq!(r.result_for(CollectorKind::Wooden), Some("tfc:wooden_bucket"));
        // Ceramic falls back to metal result when ceramic_result is absent
        assert_eq!(r.result_for(CollectorKind::Ceramic), Some("minecraft:water_bucket"));
        // Drip color prefers particle_color over fluid_color over display_fluid
        assert_eq!(r.drip_color_u32(), 0x6EC9DC);
        assert_eq!(r.fluid_tint_u32(), 0xCE9E11);
    }

    #[test]
    fn trunk_base_log_flood_fill_and_attached_tap_count() {
        let mut logs: HashSet<[i32; 3]> = HashSet::new();
        for y in 64..=69 {
            logs.insert([0, y, 0]);
        }
        // Diagonal branch (26-neighbor connectivity)
        logs.insert([1, 70, 1]);

        let base = find_trunk_base([0, 67, 0], MAX_TRUNK_DESCENT, |p| logs.contains(&p));
        assert_eq!(base, [0, 64, 0]);

        let found = find_connected_logs(base, MAX_LOG_SEARCH, |p| logs.contains(&p));
        assert_eq!(found.len(), 7);

        let attached_taps: HashSet<[i32; 3]> = [[1, 65, 0], [-1, 65, 0], [0, 66, 1]].into_iter().collect();
        assert_eq!(count_attached_taps(&found, |p| attached_taps.contains(&p)), 3);

        // Bounded flood fill stops at max_visit
        let bounded = find_connected_logs(base, 3, |p| logs.contains(&p));
        assert_eq!(bounded.len(), 3);

        assert!(can_tap_survive(true, 6, found.len()));
        assert!(!can_tap_survive(true, 10, found.len()));
        assert!(!can_tap_survive(false, 1, found.len()));
        assert!(can_collector_survive(TAP_ID));
        assert!(!can_collector_survive("minecraft:air"));
    }

    #[test]
    fn json_recipe_parser_handles_active_and_conditional_recipes() {
        let water_json = r#"{
            "type": "treetap:tap_extract",
            "log": { "item": "minecraft:crying_obsidian" },
            "processing_time": 1200,
            "result": { "id": "minecraft:water_bucket" },
            "collect_bucket": true,
            "display_fluid": { "fluid": "minecraft:water" }
        }"#;
        let parsed = parse_recipe_json("treetap:water_from_crying_obsidian", water_json).unwrap();
        assert_eq!(parsed.log, LogIngredient::Block("minecraft:crying_obsidian".into()));
        assert_eq!(parsed.result, "minecraft:water_bucket");
        assert_eq!(parsed.processing_time, 1200);
        assert!(parsed.collect_bucket);
        assert_eq!(parsed.drip_color_u32(), WATER_TINT_RGB);

        // Recipe gated on an unloaded mod is skipped cleanly.
        let gated_json = r#"{
            "type": "treetap:tap_extract",
            "log": { "tag": "integrateddynamics:menril_logs" },
            "result": { "id": "integrateddynamics:bucket_menril_resin" },
            "neoforge:conditions": [
                { "type": "neoforge:mod_loaded", "modid": "integrateddynamics" }
            ]
        }"#;
        assert!(parse_recipe_json("treetap:id_menril", gated_json).is_none());

        // Tag-based unconditional recipe parses properly.
        let tag_json = r##"{
            "type": "treetap:tap_extract",
            "log": { "tag": "minecraft:oak_logs" },
            "result": { "id": "minecraft:honey_bottle", "count": 2 },
            "harvest_item": { "id": "minecraft:glass_bottle" },
            "fluid_color": "#e09911",
            "required_block_count": 4
        }"##;
        let parsed_tag = parse_recipe_json("treetap:test_oak", tag_json).unwrap();
        assert_eq!(parsed_tag.log, LogIngredient::Tag("minecraft:oak_logs".into()));
        assert_eq!(parsed_tag.result_count, 2);
        assert_eq!(parsed_tag.harvest_item.as_deref(), Some("minecraft:glass_bottle"));
        assert_eq!(parsed_tag.required_block_count, 4);
        assert!(!parsed_tag.collect_bucket);
        assert!(parsed_tag.matches_block("minecraft:oak_log", |t| t == "minecraft:oak_logs"));
    }

    #[test]
    fn hex_color_and_formatting_helpers() {
        assert_eq!(parse_hex_u32("#3f76e4"), Some(0x3F76E4));
        assert_eq!(parse_hex_u32("#FF3f76e4"), Some(0x3F76E4));
        assert_eq!(parse_hex_u32("invalid"), None);
        assert_eq!(u32_from_rgb(rgb_from_u32(0x6EC9DC)), 0x6EC9DC);

        let r = default_recipes().pop().unwrap();
        let line = format_recipe_line(&r);
        assert!(line.contains("minecraft:crying_obsidian"));
        assert!(line.contains("minecraft:water_bucket"));
        assert!(line.contains("1200 ticks"));

        let status = format_collector_status(SAP_COLLECTOR_ID, Some(&r), &r.id, 600);
        assert!(status.contains("500 mB"));
        assert!(status.contains("50%"));
    }

    #[test]
    fn progress_fluid_tank_drain_matches_upstream() {
        // 1200-tick recipe: 500 mB costs 600 ticks.
        assert_eq!(drain_progress_cost(1200, 500), 600);
        assert_eq!(drain_progress_cost(1200, 0), 0);
        assert_eq!(drain_progress_cost(0, 500), 0);

        // Partial drain succeeds when progress > cost.
        assert_eq!(try_drain_fluid(800, 1200, 250), (250, 500));
        // Full drain of 500 mB from a 100% collector leaves 600 progress ticks.
        assert_eq!(try_drain_fluid(1200, 1200, 500), (500, 600));
        // Exact upstream quirk: strict `progress > cost` blocks draining when progress == cost.
        assert_eq!(try_drain_fluid(600, 1200, 1000), (0, 600));
        assert_eq!(try_drain_fluid(601, 1200, 1000), (500, 1));
        assert_eq!(try_drain_fluid(0, 1200, 100), (0, 0));
        assert_eq!(try_drain_fluid(500, 1200, 0), (0, 500));
    }

    #[test]
    fn colored_drip_particle_step_tints_and_falls() {
        let mut pos = [0.5, 100.1875, 0.59];
        let mut vel = [0.0, 0.0, 0.0];
        let mut rgba = [1.0, 1.0, 1.0, 1.0];
        let state = [0.4, 0.8, 0.9, 0.75];

        let removed = step_drip_particle(&mut pos, &mut vel, &mut rgba, state, 1);
        assert!(!removed);
        assert_eq!(rgba, [0.4, 0.8, 0.9, 1.0]);
        assert!((vel[1] + DRIP_GRAVITY).abs() < 1e-9);
        assert!(pos[1] < 100.1875);

        // Falls past max_drop eventually -> removed.
        let mut age = 2;
        let mut done = false;
        while age < 30 && !done {
            done = step_drip_particle(&mut pos, &mut vel, &mut rgba, state, age);
            age += 1;
        }
        assert!(done, "expected drip particle to expire after falling past max_drop");

        // Zero RGB falls back to DEFAULT_DRIP_RGB.
        let mut rgba2 = [1.0, 1.0, 1.0, 1.0];
        step_drip_particle(&mut [0.0; 3], &mut [0.0; 3], &mut rgba2, [0.0, 0.0, 0.0, 0.75], 1);
        assert_eq!(rgba2, [DEFAULT_DRIP_RGB[0], DEFAULT_DRIP_RGB[1], DEFAULT_DRIP_RGB[2], 1.0]);
    }
}
