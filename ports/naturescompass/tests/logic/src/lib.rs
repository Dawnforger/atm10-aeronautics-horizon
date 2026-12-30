#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn config_defaults_match_upstream_jar() {
        let cfg = CompassConfig::default();
        assert!(cfg.allow_teleport);
        assert_eq!(cfg.max_next_searches, 25);
        assert!(cfg.display_coordinates);
        assert_eq!(cfg.radius_modifier, 2_500);
        assert_eq!(cfg.sample_space_modifier, 16);
        assert_eq!(cfg.max_search_radius(BIOME_SIZE), 10_000);
        assert_eq!(cfg.sample_space(BIOME_SIZE), 64);
        assert_eq!(cfg.default_xp_levels, 0);
        assert_eq!(cfg.max_samples, 50_000);
        assert_eq!(cfg.compass_durability, 0);
        assert!(!cfg.has_durability());
        assert_eq!(cfg.overlay_side, OverlaySide::Left);
        assert_eq!(cfg.overlay_line_offset, 1);
        assert!(cfg.display_with_chat_open);
        assert!(!cfg.display_with_f3);
    }

    #[test]
    fn compass_state_round_trips_ids() {
        for (state, id) in [
            (CompassState::Inactive, 0),
            (CompassState::Searching, 1),
            (CompassState::Found, 2),
            (CompassState::NotFound, 3),
        ] {
            assert_eq!(state.id(), id);
            assert_eq!(CompassState::from_id(id), state);
        }
        assert_eq!(CompassState::from_id(99), CompassState::Inactive);
    }

    #[test]
    fn wildcard_matcher_handles_star_and_question() {
        assert!(wildcard_match("minecraft:*ocean*", "minecraft:deep_frozen_ocean"));
        assert!(wildcard_match("minecraft:*ocean*", "minecraft:ocean"));
        assert!(!wildcard_match("minecraft:*ocean*", "minecraft:plains"));
        assert!(wildcard_match("minecraft:end?", "minecraft:end1"));
        assert!(!wildcard_match("minecraft:end?", "minecraft:end"));
        assert!(wildcard_match("*", "anything:at/all"));
        assert!(wildcard_match("minecraft:deep_dark", "minecraft:deep_dark"));
        assert!(!wildcard_match("minecraft:deep_dark", "minecraft:lush_caves"));
        assert!(wildcard_match("a*b*c", "axxbxxc"));
        assert!(!wildcard_match("a*b*c", "axxbxxd"));
    }

    #[test]
    fn blacklist_and_xp_overrides_work() {
        let cfg = CompassConfig {
            default_xp_levels: 1,
            biome_blacklist: vec!["minecraft:desert".into(), "minecraft:*ocean*".into()],
            per_biome_xp_levels: vec![
                "minecraft:deep_dark,3".into(),
                "minecraft:end*,2".into(),
                "minecraft:plains,99".into(),
                "bad_entry_no_comma".into(),
                ",2".into(),
                "minecraft:forest,not_a_number".into(),
            ],
            ..CompassConfig::default()
        };
        assert!(cfg.is_blacklisted("minecraft:desert"));
        assert!(cfg.is_blacklisted("minecraft:warm_ocean"));
        assert!(!cfg.is_blacklisted("minecraft:cherry_grove"));

        assert_eq!(cfg.xp_cost_for_biome("minecraft:deep_dark"), 3);
        assert_eq!(cfg.xp_cost_for_biome("minecraft:end_highlands"), 2);
        assert_eq!(cfg.xp_cost_for_biome("minecraft:plains"), 3); // clamped to 3
        assert_eq!(cfg.xp_cost_for_biome("minecraft:forest"), 1); // falls back to default
    }

    #[test]
    fn teleport_permissions_match_upstream() {
        let mut cfg = CompassConfig::default();
        assert!(cfg.can_teleport(true, 0));
        assert!(cfg.can_teleport(false, 2));
        assert!(cfg.can_teleport(false, 4));
        assert!(!cfg.can_teleport(false, 0));
        assert!(!cfg.can_teleport(false, 1));

        cfg.allow_teleport = false;
        assert!(!cfg.can_teleport(true, 4));
    }

    #[test]
    fn compass_data_lifecycle_durability_and_next_limit() {
        let cfg = CompassConfig {
            compass_durability: 2,
            max_next_searches: 2,
            ..CompassConfig::default()
        };
        let mut data = CompassData::default();
        assert_eq!(data.state, CompassState::Inactive);
        assert!(!data.is_broken(&cfg));
        assert_eq!(data.remaining_durability(&cfg), Some(2));
        assert!(!data.can_search_next(&cfg));

        data.record_found("minecraft:plains", "minecraft:overworld", [100, 64, 200], 5000, 1000, &cfg, true);
        assert_eq!(data.state, CompassState::Found);
        assert_eq!(data.damage, 1);
        assert_eq!(data.remaining_durability(&cfg), Some(1));
        assert_eq!(data.prev_pos, vec![[100, 200]]);
        assert!(data.can_search_next(&cfg));
        assert!(data.in_dimension("minecraft:overworld"));
        assert!(!data.in_dimension("minecraft:the_nether"));
        assert_eq!(data.distance_to(100, 200), 0);
        assert_eq!(data.distance_to(103, 204), 5);

        // Searching same biome appends to prev_pos and increments damage -> broken at 2.
        data.record_found("minecraft:plains", "minecraft:overworld", [500, 64, 600], 5000, 2000, &cfg, true);
        assert_eq!(data.prev_pos.len(), 2);
        assert!(data.is_broken(&cfg));
        assert_eq!(data.remaining_durability(&cfg), Some(0));

        // Searching a different biome resets prev_pos.
        data.record_found("minecraft:desert", "minecraft:overworld", [0, 64, 0], 5000, 500, &cfg, false);
        assert_eq!(data.prev_pos, vec![[0, 0]]);
        assert!(data.is_broken(&cfg)); // damage preserved

        // Reset preserves damage; repair clears it.
        data.reset();
        assert_eq!(data.state, CompassState::Inactive);
        assert!(data.biome_id.is_none());
        assert_eq!(data.damage, 2);
        data.repair();
        assert!(!data.is_broken(&cfg));
        assert_eq!(data.remaining_durability(&cfg), Some(2));
    }

    #[test]
    fn search_plan_never_exceeds_horizon_max_samples() {
        for search_3d in [false, true] {
            for radius_mod in [100, 2_500, 10_000, 50_000] {
                let cfg = CompassConfig {
                    radius_modifier: radius_mod,
                    sample_space_modifier: 16,
                    max_samples: 50_000,
                    ..CompassConfig::default()
                };
                let plan = BiomeSearchPlan::build(&cfg, DEFAULT_BUILD_HEIGHT, search_3d);
                assert!(plan.radius > 0);
                assert!(plan.horizontal_step >= 16);
                assert!(plan.vertical_step > 0);
                assert!(
                    plan.estimated_samples <= HORIZON_MAX_SAMPLES,
                    "plan exceeded MAX_SAMPLES: {plan:?}"
                );
            }
        }
    }

    #[test]
    fn spiral_searcher_expands_clockwise_without_duplicates() {
        let mut s = SpiralSearcher::new(0, 0, 64, 20, 1000);
        let mut seen = std::collections::HashSet::new();
        let mut steps = Vec::new();
        while let Some(pos) = s.next_pos() {
            assert!(seen.insert(pos), "duplicate spiral coord {pos:?}");
            steps.push(pos);
        }
        assert_eq!(steps.len(), 20);
        assert_eq!(steps[0], [0, -64]); // North
        assert_eq!(steps[1], [64, -64]); // East
        assert_eq!(steps[2], [64, 0]); // South
        assert_eq!(steps[3], [64, 64]); // South
    }

    #[test]
    fn next_search_origins_respect_min_separation() {
        let prev = vec![[0, 0], [512, 0]];
        let origins = next_search_origins([0, 64, 0], &prev, 512);
        assert!(!origins.is_empty());
        for o in origins {
            for &[px, pz] in &prev {
                assert!(distance_2d(o[0], o[2], px, pz) >= 512);
            }
        }
        assert!(!is_distinct_location([50, 50], &prev, 64));
        assert!(is_distinct_location([1000, 1000], &prev, 64));
    }

    #[test]
    fn sorting_modes_cycle_and_sort_deterministically() {
        let mut mode = SortMode::Name;
        let expected = [
            SortMode::Source,
            SortMode::Temperature,
            SortMode::Rainfall,
            SortMode::Dimension,
            SortMode::Tags,
            SortMode::Name,
        ];
        for next in expected {
            mode = mode.next();
            assert_eq!(mode, next);
        }

        let mut list = vanilla_biome_catalog();
        assert!(list.len() >= 60);
        sort_biomes(&mut list, SortMode::Name);
        assert_eq!(list[0].id, "minecraft:badlands");

        sort_biomes(&mut list, SortMode::Temperature);
        assert!(list[0].temperature >= list[list.len() - 1].temperature);

        sort_biomes(&mut list, SortMode::Rainfall);
        assert!(list[0].downfall >= list[list.len() - 1].downfall);

        sort_biomes(&mut list, SortMode::Dimension);
        assert_eq!(list[0].dimension, "minecraft:overworld");
        assert_eq!(list.last().unwrap().dimension, "minecraft:the_nether");
    }

    #[test]
    fn biome_helpers_and_classifications() {
        assert_eq!(biome_source_mod("minecraft:cherry_grove"), "minecraft");
        assert_eq!(biome_source_mod("biomesoplenty:maple_woods"), "biomesoplenty");
        assert_eq!(format_biome_name("minecraft:cherry_grove"), "Cherry Grove");
        assert_eq!(format_biome_name("minecraft:the_nether"), "The Nether");
        assert_eq!(climate_label(-0.5), "Cold");
        assert_eq!(climate_label(0.5), "Medium");
        assert_eq!(climate_label(1.2), "Warm");
        assert_eq!(rainfall_label(0.0), "None");
        assert_eq!(rainfall_label(0.1), "Very Low");
        assert_eq!(rainfall_label(0.3), "Low");
        assert_eq!(rainfall_label(0.5), "Average");
        assert_eq!(rainfall_label(0.7), "High");
        assert_eq!(rainfall_label(0.9), "Very High");
        assert_eq!(precipitation_label(false, 2.0), "None");
        assert_eq!(precipitation_label(true, 0.0), "Snow");
        assert_eq!(precipitation_label(true, 0.5), "Rain");
        assert!(should_search_3d("minecraft:deep_dark"));
        assert!(should_search_3d("minecraft:lush_caves"));
        assert!(!should_search_3d("minecraft:plains"));
        assert!(is_valid_biome_id("minecraft:plains"));
        assert!(is_valid_biome_id("terralith:alpha_islands_winter"));
        assert!(!is_valid_biome_id("plains"));
        assert!(!is_valid_biome_id("Minecraft:Plains"));
        assert!(!is_valid_biome_id("a:b:c"));
    }

    #[test]
    fn needle_wobble_and_all_32_frames_map_cleanly() {
        let mut needle = NeedleState::default();
        let cfg = CompassConfig::default();
        let mut data = CompassData::default();
        data.record_found("minecraft:desert", OVERWORLD_ID, [100, 64, 0], 5000, 100, &cfg, false);

        let a1 = needle.property_value(&data, OVERWORLD_ID, [0.0, 64.0, 0.0], 0.0, 1);
        let a2 = needle.property_value(&data, OVERWORLD_ID, [0.0, 64.0, 0.0], 0.0, 2);
        assert!((0.0..1.0).contains(&a1));
        assert!((0.0..1.0).contains(&a2));

        // Verify frame mapping covers every frame 0..=31.
        let mut seen = [false; 32];
        for i in 0..32 {
            let prop = (i as f32) / 32.0;
            let frame = NeedleState::frame_from_property(prop);
            assert!(frame < 32);
            seen[frame] = true;
        }
        assert!(seen.iter().all(|&s| s));
        assert_eq!(NeedleState::frame_from_property(0.0), 16);
        assert_eq!(NeedleState::frame_from_property(0.99), 16);
    }

    #[test]
    fn overlay_and_tooltip_lines_match_state() {
        let cfg = CompassConfig::default();
        let mut data = CompassData::default();
        assert!(overlay_lines(&data, 0, 0, &cfg).is_empty());
        assert!(tooltip_lines(&data, &cfg).iter().any(|l| l.contains("Inactive")));

        data.record_found("minecraft:cherry_grove", OVERWORLD_ID, [300, 110, 400], 10000, 1000, &cfg, false);
        let overlay = overlay_lines(&data, 0, 0, &cfg);
        assert!(overlay.iter().any(|l| l == "Biome: Cherry Grove"));
        assert!(overlay.iter().any(|l| l == "Status: Found"));
        assert!(overlay.iter().any(|l| l == "Coordinates: 300, 110, 400"));
        assert!(overlay.iter().any(|l| l == "Distance: 500"));
        assert!(overlay.iter().any(|l| l == "Dimension: Overworld"));

        let mut hidden_cfg = cfg.clone();
        hidden_cfg.display_coordinates = false;
        let hidden_overlay = overlay_lines(&data, 0, 0, &hidden_cfg);
        assert!(!hidden_overlay.iter().any(|l| l.starts_with("Coordinates:")));
        assert!(!hidden_overlay.iter().any(|l| l.starts_with("Distance:")));

        let mut dur_cfg = cfg;
        dur_cfg.compass_durability = 5;
        let tip = tooltip_lines(&data, &dur_cfg);
        assert!(tip.iter().any(|l| l == "Durability: 5/5"));
    }

    #[test]
    fn smoke_mod_id_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
    }

    #[test]
    fn fix_biome_name_inserts_spaces_in_camelcase() {
        assert_eq!(fix_biome_name("ForestHills"), "Forest Hills");
        assert_eq!(fix_biome_name("Cherry Grove"), "Cherry Grove");
        assert_eq!(fix_biome_name("IceSpikes"), "Ice Spikes");
    }

    #[test]
    fn bar_width_and_color_scales_green_to_red() {
        let mut cfg = CompassConfig::default();
        let mut data = CompassData::default();
        assert_eq!(bar_width_and_color(&data, &cfg), None); // durability disabled

        cfg.compass_durability = 10;
        assert_eq!(bar_width_and_color(&data, &cfg), None); // undamaged

        data.damage = 2;
        let (w_hi, c_hi) = bar_width_and_color(&data, &cfg).unwrap();
        assert_eq!(w_hi, 10);
        // Green channel should dominate over red at 20% damage.
        assert!(((c_hi >> 8) & 0xFF) > ((c_hi >> 16) & 0xFF));

        data.damage = 10;
        let (w_zero, c_red) = bar_width_and_color(&data, &cfg).unwrap();
        assert_eq!(w_zero, 0);
        assert_eq!(c_red, 0xFF0000);
    }

    #[test]
    fn repair_grid_requires_exact_compass_pair() {
        assert!(is_repair_grid([ITEM_ID, "minecraft:compass"]));
        assert!(is_repair_grid(["minecraft:compass", ITEM_ID]));
        assert!(!is_repair_grid([ITEM_ID]));
        assert!(!is_repair_grid([ITEM_ID, ITEM_ID]));
        assert!(!is_repair_grid([ITEM_ID, "minecraft:compass", "minecraft:stick"]));
    }

    #[test]
    fn toml_defaults_round_trip_and_overrides_clamp() {
        let mut cfg = CompassConfig::default();
        cfg.apply_toml(CompassConfig::default_common_toml());
        cfg.apply_toml(CompassConfig::default_client_toml());
        assert_eq!(cfg, CompassConfig::default());

        cfg.apply_toml(
            "# comment\n\
             [General]\n\
             allowTeleport = false # inline comment\n\
             maxNextSearches = 99999\n\
             displayCoordinates = false\n\
             radiusModifier = 4000\n\
             sampleSpaceModifier = 8\n\
             biomeBlacklist = [\"minecraft:desert\", \"minecraft:*ocean*\"]\n\
             defaultXpLevels = 7\n\
             perBiomeXpLevels = [\"minecraft:deep_dark,2\"]\n\
             maxSamples = 100\n\
             compassDurability = -5\n\
             [Client]\n\
             displayWithChatOpen = false\n\
             displayWithF3 = true\n\
             fixBiomeNames = false\n\
             overlayLineOffset = 99\n\
             overlaySide = \"RIGHT\"\n",
        );
        assert!(!cfg.allow_teleport);
        assert_eq!(cfg.max_next_searches, 10_000);
        assert!(!cfg.display_coordinates);
        assert_eq!(cfg.radius_modifier, 4_000);
        assert_eq!(cfg.sample_space_modifier, 8);
        assert_eq!(cfg.biome_blacklist.len(), 2);
        assert_eq!(cfg.default_xp_levels, 3);
        assert_eq!(cfg.per_biome_xp_levels, vec!["minecraft:deep_dark,2"]);
        assert_eq!(cfg.max_samples, 256);
        assert_eq!(cfg.compass_durability, 0);
        assert!(!cfg.display_with_chat_open);
        assert!(cfg.display_with_f3);
        assert!(!cfg.fix_biome_names);
        assert_eq!(cfg.overlay_line_offset, 50);
        assert_eq!(cfg.overlay_side, OverlaySide::Right);

        // Upstream defineInRange(0, 0, 10000) upper bound for compassDurability.
        cfg.apply_toml("[General]\ncompassDurability = 99999\n");
        assert_eq!(cfg.compass_durability, 10_000);
    }

    #[test]
    fn should_draw_overlay_respects_hud_f3_chat_and_other_screens() {
        let mut cfg = CompassConfig::default();
        assert!(should_draw_overlay(&cfg, true, false, None));
        assert!(!should_draw_overlay(&cfg, false, false, None));
        assert!(!should_draw_overlay(&cfg, true, true, None));
        assert!(should_draw_overlay(&cfg, true, false, Some("chat")));
        assert!(!should_draw_overlay(&cfg, true, false, Some("inventory")));
        assert!(!should_draw_overlay(&cfg, true, false, Some("pause")));

        cfg.display_with_chat_open = false;
        assert!(!should_draw_overlay(&cfg, true, false, Some("chat")));

        cfg.display_with_f3 = true;
        assert!(should_draw_overlay(&cfg, true, true, None));
        assert!(!should_draw_overlay(&cfg, false, true, None));
    }

    #[test]
    fn inactive_tooltip_references_registered_command() {
        let cfg = CompassConfig::default();
        let data = CompassData::default();
        let lines = tooltip_lines(&data, &cfg);
        assert!(lines.iter().any(|l| l.contains("/naturescompass search")));
        assert!(!lines.iter().any(|l| l.contains("/nc ")));
    }

    #[test]
    fn overlay_entries_match_searching_found_and_not_found_colors() {
        let cfg = CompassConfig::default();
        let mut data = CompassData::default();
        assert!(overlay_entries(&data, 0, 0, &cfg).is_empty());

        data.state = CompassState::Searching;
        data.biome_id = Some("minecraft:forest".into());
        data.search_radius = 10000;
        let searching = overlay_entries(&data, 0, 0, &cfg);
        assert!(searching.iter().any(|e| e.text == "Status" && e.color == OVERLAY_LABEL_COLOR));
        assert!(searching.iter().any(|e| e.text == "Searching" && e.color == OVERLAY_VALUE_COLOR));
        assert!(searching.iter().any(|e| e.text == "Radius"));

        data.record_not_found("minecraft:badlands", OVERWORLD_ID, 10000, 40401, &cfg);
        let not_found = overlay_entries(&data, 0, 0, &cfg);
        assert!(not_found.iter().any(|e| e.text == "Not Found" && e.color == OVERLAY_VALUE_COLOR));
        assert!(not_found.iter().any(|e| e.text == "Samples"));
        assert!(not_found.iter().any(|e| e.text == "40401"));

        data.record_found("minecraft:cherry_grove", OVERWORLD_ID, [300, 110, 400], 10000, 1000, &cfg, false);
        let found = overlay_entries(&data, 0, 0, &cfg);
        assert!(found.iter().any(|e| e.text == "Found"));
        assert!(found.iter().any(|e| e.text == "Coordinates"));
        assert!(found.iter().any(|e| e.text == "Distance"));
        assert!(found.iter().any(|e| e.text == "500"));
    }
}
