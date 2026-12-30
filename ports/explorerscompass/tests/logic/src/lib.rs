#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::f64::consts::TAU;

    #[test]
    fn ids_and_normalization() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(ITEM_ID));
        assert!(is_valid_id("minecraft:village_plains"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad:ID"));
        assert_eq!(normalize_structure_id("village_plains"), "minecraft:village_plains");
        assert_eq!(normalize_structure_id("  MOD:Tower  "), "mod:tower");
    }

    #[test]
    fn config_defaults_match_upstream_mod_config_spec() {
        let cfg = Config::default();
        assert!(cfg.allow_teleport);
        assert_eq!(cfg.max_next_searches, 100);
        assert!(cfg.display_coordinates);
        assert_eq!(cfg.max_radius, 10_000);
        assert!(cfg.structure_blacklist.is_empty());
        assert_eq!(cfg.default_xp_levels, 0);
        assert!(cfg.xp_level_overrides.is_empty());
        assert_eq!(cfg.max_samples, 100_000);
        assert_eq!(cfg.compass_durability, 0);
        assert!(cfg.display_with_chat_open);
        assert!(cfg.translate_structure_names);
        assert_eq!(cfg.overlay_side, OverlaySide::Left);
        assert_eq!(cfg.overlay_line_offset, 1);

        let extreme = Config {
            max_next_searches: 99_999,
            max_radius: -5,
            default_xp_levels: 99,
            max_samples: -1,
            compass_durability: 50_000,
            overlay_line_offset: 90,
            ..Default::default()
        }
        .clamped();
        assert_eq!(extreme.max_next_searches, 10_000);
        assert_eq!(extreme.max_radius, 0);
        assert_eq!(extreme.default_xp_levels, 3);
        assert_eq!(extreme.max_samples, 0);
        assert_eq!(extreme.compass_durability, 10_000);
        assert_eq!(extreme.overlay_line_offset, 50);
    }

    #[test]
    fn compass_state_roundtrip() {
        for (id, state) in [
            (0, CompassState::Inactive),
            (1, CompassState::Searching),
            (2, CompassState::Found),
            (3, CompassState::NotFound),
        ] {
            assert_eq!(state.id(), id);
            assert_eq!(CompassState::from_id(id), state);
        }
        assert_eq!(CompassState::from_id(-42), CompassState::Inactive);
        assert_eq!(CompassState::from_id(99), CompassState::Inactive);
    }

    #[test]
    fn wildcard_blacklist_matches_upstream_examples() {
        let blacklist = vec![
            "minecraft:buried_treasure".to_string(),
            "minecraft:end*".to_string(),
            "minecraft:*village*".to_string(),
            "mod:tier_?".to_string(),
        ];
        assert!(!is_structure_allowed("minecraft:buried_treasure", &blacklist));
        assert!(!is_structure_allowed("minecraft:end_city", &blacklist));
        assert!(!is_structure_allowed("minecraft:village_plains", &blacklist));
        assert!(!is_structure_allowed("mod:tier_1", &blacklist));
        assert!(is_structure_allowed("mod:tier_10", &blacklist));
        assert!(is_structure_allowed("minecraft:desert_pyramid", &blacklist));
        assert!(wildcard_matches("a*b*c", "axxxbyyyc"));
        assert!(!wildcard_matches("a*b", "abx"));
    }

    #[test]
    fn xp_level_overrides_clamp_and_first_match_wins() {
        let overrides = vec![
            "malformed".to_string(),
            "minecraft:stronghold,5".to_string(),
            "minecraft:village_*,2".to_string(),
            "minecraft:village_plains,1".to_string(),
            "minecraft:igloo,-2".to_string(),
        ];
        assert_eq!(xp_levels_for_structure("minecraft:stronghold", 0, &overrides), 3);
        assert_eq!(xp_levels_for_structure("minecraft:village_plains", 0, &overrides), 2);
        assert_eq!(xp_levels_for_structure("minecraft:igloo", 1, &overrides), 0);
        assert_eq!(xp_levels_for_structure("minecraft:mansion", 1, &overrides), 1);
        assert_eq!(xp_levels_for_structure("minecraft:mansion", 9, &[]), 3);
    }

    #[test]
    fn distance_and_radius_rounding() {
        assert_eq!(horizontal_distance(0, 0, 3, 4), 5);
        assert_eq!(horizontal_distance(-10, -20, -13, -24), 5);
        assert_eq!(horizontal_distance(100, 100, 100, 100), 0);
        assert_eq!(round_radius(0, 250), 0);
        assert_eq!(round_radius(124, 250), 0);
        assert_eq!(round_radius(125, 250), 250);
        assert_eq!(round_radius(300, 250), 250);
        assert_eq!(round_radius(499, 250), 500);
    }

    #[test]
    fn pretty_names_and_sources() {
        assert_eq!(pretty_structure_name("minecraft:desert_pyramid", true), "Desert Pyramid");
        assert_eq!(pretty_structure_name("minecraft:village_plains", true), "Village Plains");
        assert_eq!(pretty_structure_name("custom:ancient_tower", true), "Ancient Tower");
        assert_eq!(pretty_structure_name("minecraft:end_city", false), "End City");
        assert_eq!(structure_source("minecraft:igloo"), "Minecraft");
        assert_eq!(structure_source("dungeons_arise:thornborn_towers"), "Dungeons_arise");
    }

    #[test]
    fn filter_and_sort_all_modes() {
        let entries = vec![
            StructureEntry {
                id: "minecraft:village_plains".into(),
                group: "surface".into(),
                dimension: "minecraft:overworld".into(),
                xp_levels: 1,
            },
            StructureEntry {
                id: "minecraft:fortress".into(),
                group: "nether".into(),
                dimension: "minecraft:the_nether".into(),
                xp_levels: 3,
            },
            StructureEntry {
                id: "custom:alpha_keep".into(),
                group: "dungeon".into(),
                dimension: "minecraft:overworld".into(),
                xp_levels: 0,
            },
        ];

        let by_name = filter_and_sort(&entries, "", SortMode::Name, true);
        assert_eq!(by_name[0].id, "custom:alpha_keep");
        assert_eq!(by_name[1].id, "minecraft:fortress");
        assert_eq!(by_name[2].id, "minecraft:village_plains");

        let by_xp = filter_and_sort(&entries, "", SortMode::XpLevels, true);
        assert_eq!(by_xp.iter().map(|e| e.xp_levels).collect::<Vec<_>>(), vec![0, 1, 3]);

        let by_source = filter_and_sort(&entries, "", SortMode::Source, true);
        assert_eq!(by_source[0].source(), "Custom");

        let by_group = filter_and_sort(&entries, "", SortMode::Group, true);
        assert_eq!(by_group[0].group, "dungeon");

        let by_dim = filter_and_sort(&entries, "", SortMode::Dimension, true);
        assert_eq!(by_dim[2].dimension, "minecraft:the_nether");

        let queried = filter_and_sort(&entries, "fort", SortMode::Name, true);
        assert_eq!(queried.len(), 1);
        assert_eq!(queried[0].id, "minecraft:fortress");
    }

    #[test]
    fn compass_data_lifecycle_durability_and_prev_pos_cap() {
        let mut data = CompassData::default();
        assert_eq!(data.state, CompassState::Inactive);
        assert!(!data.is_broken(0));
        assert!(!data.is_bar_visible(0));

        data.begin_search("minecraft:village_plains".into(), false, true);
        assert_eq!(data.state, CompassState::Searching);

        data.record_found("minecraft:village_plains".into(), 120, -340, 250, 12, false, true, 3, 2);
        assert_eq!(data.state, CompassState::Found);
        assert_eq!(data.damage, 1);
        assert!(data.is_bar_visible(3));
        assert_eq!(data.bar_width(3), 9);
        assert_eq!(data.prev_pos, vec![[120, -340]]);

        // Duplicate pos does not bloat prev_pos
        data.record_found("minecraft:village_plains".into(), 120, -340, 250, 12, false, true, 3, 2);
        assert_eq!(data.prev_pos.len(), 1);

        // Two more distinct positions enforce max_next_searches=2
        data.record_found("minecraft:village_plains".into(), 500, 500, 500, 24, false, true, 3, 2);
        data.record_found("minecraft:village_plains".into(), 900, 900, 750, 36, false, true, 3, 2);
        assert_eq!(data.prev_pos, vec![[500, 500], [900, 900]]);
        assert!(data.is_broken(3));
        assert_eq!(data.bar_width(3), 0);
        assert_eq!(data.bar_color(3), 0xFF0000);

        data.repair();
        assert!(!data.is_broken(3));
        assert_eq!(data.bar_width(3), 13);
        assert_eq!(data.bar_color(3), 0x00FF00);

        // Switching target clears prev_pos
        data.begin_search("minecraft:stronghold".into(), false, true);
        assert!(data.prev_pos.is_empty());

        data.record_not_found("minecraft:stronghold".into(), 1000, 99, false, true);
        assert_eq!(data.state, CompassState::NotFound);

        data.reset();
        assert_eq!(data.state, CompassState::Inactive);
        assert!(data.structure_id.is_none());
    }

    #[test]
    fn prev_pos_serialization_roundtrip() {
        let pts = vec![[0, 0], [-128, 256], [10000, -9999]];
        let enc = format_prev_pos(&pts);
        assert_eq!(enc, "0,0;-128,256;10000,-9999");
        assert_eq!(parse_prev_pos(&enc), pts);
        assert_eq!(parse_prev_pos("bad;;10,20;x,y"), vec![[10, 20]]);
    }

    #[test]
    fn safe_teleport_y_expands_from_sea_level() {
        // Sea level 63 solid, 66 valid -> picks 66
        let y = find_safe_y(63, -64, 319, |y| y == 66);
        assert_eq!(y, 66);
        // Sea level 63 invalid, 60 valid -> picks 60 before 67
        let y2 = find_safe_y(63, -64, 319, |y| y == 60 || y == 67);
        assert_eq!(y2, 60);
        // None valid -> falls back to clamped sea level
        let y3 = find_safe_y(63, -64, 319, |_| false);
        assert_eq!(y3, 63);
    }

    #[test]
    fn teleport_permission_rules() {
        assert!(can_teleport(true, true, 0, false));
        assert!(can_teleport(true, false, 2, false));
        assert!(can_teleport(true, false, 0, true));
        assert!(!can_teleport(true, false, 0, false));
        assert!(!can_teleport(false, true, 4, true));
    }

    #[test]
    fn compass_needle_angle_and_frames() {
        let north_target = compass_angle_01(180.0, 0.0, 0.0, 0, -100);
        let south_target = compass_angle_01(180.0, 0.0, 0.0, 0, 100);
        assert!((0.0..1.0).contains(&north_target));
        assert!((0.0..1.0).contains(&south_target));
        // Opposite targets are 0.5 apart
        let diff = (north_target - south_target).abs();
        assert!((diff - 0.5).abs() < 1e-6);

        assert_eq!(compass_frame(0.0), 16);
        assert_eq!(compass_frame(0.5), 0);
        assert_eq!(compass_frame(0.999), 16);
        for k in 0..32 {
            let f = compass_frame(k as f64 / 32.0);
            assert!(f < 32);
        }

        let mut wobble = CompassWobble::default();
        let a1 = wobble.step(1, 1.0);
        let a2 = wobble.step(1, 2.0); // same tick does not advance
        assert_eq!(a1, a2);
        let a3 = wobble.step(2, 1.0);
        assert!(a3 > a1 && a3 < TAU);
    }

    #[test]
    fn hud_and_tooltip_lines() {
        let mut data = CompassData::default();
        assert!(hud_lines(&data, 0, 0, true, true).is_empty());

        data.record_found("minecraft:stronghold".into(), 300, 400, 500, 25, false, true, 10, 10);
        let lines = hud_lines(&data, 0, 0, true, true);
        assert!(lines.iter().any(|(t, _)| t == "Found"));
        assert!(lines.iter().any(|(t, _)| t == "Stronghold"));
        assert!(lines.iter().any(|(t, _)| t == "300, 400"));
        assert!(lines.iter().any(|(t, _)| t == "500"));

        let no_coords = hud_lines(&data, 0, 0, true, false);
        assert!(!no_coords.iter().any(|(t, _)| t == "Coordinates"));

        let tip = tooltip_lines(&data, 10, true);
        assert!(tip.iter().any(|(t, _)| t.contains("Stronghold")));
        assert!(tip.iter().any(|(t, _)| t.contains("9/10")));
    }

    #[test]
    fn payload_codecs_roundtrip_and_reject_corrupt() {
        for req in [
            ClientRequest::OpenCatalog,
            ClientRequest::Search {
                structure_id: "minecraft:bastion_remnant".into(),
                is_group: false,
            },
            ClientRequest::SearchForNext,
            ClientRequest::Teleport,
            ClientRequest::Reset,
        ] {
            let bytes = req.encode();
            assert_eq!(ClientRequest::decode(&bytes), Some(req));
        }
        assert!(ClientRequest::decode(&[]).is_none());
        assert!(ClientRequest::decode(&[1, 0, 10, 0, 65]).is_none());
        assert!(ClientRequest::decode(&[99]).is_none());

        let sync = SyncCatalog {
            can_teleport: true,
            display_coordinates: true,
            max_next_searches: 100,
            entries: vec![
                StructureEntry {
                    id: "minecraft:village_plains".into(),
                    group: "surface".into(),
                    dimension: "minecraft:overworld".into(),
                    xp_levels: 2,
                },
                StructureEntry {
                    id: "minecraft:end_city".into(),
                    group: "end".into(),
                    dimension: "minecraft:the_end".into(),
                    xp_levels: 0,
                },
            ],
        };
        let bytes = sync.encode();
        assert_eq!(SyncCatalog::decode(&bytes), Some(sync));
        assert!(SyncCatalog::decode(&bytes[..bytes.len() - 1]).is_none());
    }

    #[test]
    fn next_search_origins_expands_outward() {
        let origins = next_search_origins([10, 64, -20], 500, 2);
        assert_eq!(origins[0], [10, 64, -20]);
        assert_eq!(origins.len(), 1 + 8 + 8);
        assert!(origins.contains(&[510, 64, -20]));
        assert!(origins.contains(&[-990, 64, -1020]));
    }

    #[test]
    fn teleport_free_block_matches_upstream_rules() {
        for free in [
            "minecraft:air",
            "minecraft:cave_air",
            "minecraft:void_air",
            "minecraft:water",
            "minecraft:lava",
            "minecraft:fire",
            "minecraft:soul_fire",
            "minecraft:short_grass",
            "minecraft:tall_grass",
            "minecraft:fern",
            "minecraft:snow",
            "minecraft:vine",
            "minecraft:seagrass",
        ] {
            assert!(is_teleport_free_block(free), "expected free: {free}");
        }
        for solid in [
            "minecraft:stone",
            "minecraft:grass_block",
            "minecraft:cobblestone",
            "minecraft:oak_planks",
            "minecraft:obsidian",
            "minecraft:bedrock",
            "minecraft:snow_block",
        ] {
            assert!(!is_teleport_free_block(solid), "expected solid: {solid}");
        }
    }

    #[test]
    fn hud_and_tooltip_cover_all_states_and_broken() {
        let mut data = CompassData::default();
        let inactive_tip = tooltip_lines(&data, 0, true);
        assert_eq!(inactive_tip.len(), 1);
        assert!(inactive_tip[0].0.contains("Right-click"));

        data.begin_search("minecraft:monument".into(), false, true);
        let searching_hud = hud_lines(&data, 0, 0, true, true);
        assert!(searching_hud.iter().any(|(t, _)| t == "Searching"));
        assert!(searching_hud.iter().any(|(t, _)| t == "Monument"));
        let searching_tip = tooltip_lines(&data, 5, true);
        assert!(searching_tip.iter().any(|(t, _)| t.contains("Searching")));
        assert!(searching_tip.iter().any(|(t, _)| t.contains("5/5")));

        data.record_not_found("minecraft:monument".into(), 1000, 12, false, true);
        let nf_hud = hud_lines(&data, 0, 0, true, true);
        assert!(nf_hud.iter().any(|(t, _)| t == "Not Found"));
        assert!(nf_hud.iter().any(|(t, _)| t == "1000"));
        let nf_tip = tooltip_lines(&data, 5, true);
        assert!(nf_tip.iter().any(|(t, _)| t.contains("Not Found")));
        assert_eq!(nf_tip[1].1, 0xFFFF5555);

        data.damage = 5;
        let broken_tip = tooltip_lines(&data, 5, true);
        assert!(broken_tip.iter().any(|(t, c)| t == "Uses: 0/5" && *c == 0xFFFF5555));
    }

    #[test]
    fn compass_frame_covers_all_32_buckets() {
        let mut seen = [false; 32];
        for k in 0..32 {
            let f = compass_frame(k as f64 / 32.0);
            seen[f] = true;
        }
        assert!(seen.iter().all(|&b| b), "expected all 32 compass frames reachable");
    }
}
