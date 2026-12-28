#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_and_dimension_id_validation() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Upper"));
        assert!(is_valid_dimension_id(DIM_OVERWORLD));
        assert!(is_valid_dimension_id(DIM_NETHER));
        assert!(is_valid_dimension_id("twilightforest:twilight_forest"));
        assert!(!is_valid_dimension_id("overworld"));
        assert!(!is_valid_dimension_id("a:b:c"));
        assert_eq!(normalize_dimension("nether"), DIM_NETHER);
        assert_eq!(normalize_dimension("-1"), DIM_NETHER);
        assert_eq!(normalize_dimension("0"), DIM_OVERWORLD);
        assert_eq!(normalize_dimension("1"), DIM_END);
        assert_eq!(short_dimension_name(DIM_NETHER), "the_nether");
    }

    #[test]
    fn minimap_config_defaults_match_journeymap() {
        let mut cfg = MinimapConfig::default();
        assert!(cfg.enabled);
        assert_eq!(cfg.corner, MinimapCorner::TopRight);
        assert!(cfg.round);
        assert!(!cfg.rotate_with_player);
        assert_eq!(cfg.size_percent, 30);
        assert_eq!(cfg.zoom_level, 1);
        assert_eq!(cfg.blocks_per_pixel(), 1.0);
        assert!(cfg.gui_size_px() >= 64.0 && cfg.gui_size_px() <= 220.0);

        assert!(cfg.zoom_in());
        assert_eq!(cfg.blocks_per_pixel(), 0.5);
        assert!(!cfg.zoom_in()); // clamped at 0

        for _ in 0..10 {
            cfg.zoom_out();
        }
        assert_eq!(cfg.zoom_level, MinimapConfig::MAX_ZOOM_LEVEL);
        assert_eq!(cfg.blocks_per_pixel(), 16.0);

        cfg.set_size_percent(5);
        assert_eq!(cfg.size_percent, MinimapConfig::MIN_SIZE_PERCENT);
        cfg.set_size_percent(250);
        assert_eq!(cfg.size_percent, MinimapConfig::MAX_SIZE_PERCENT);
    }

    #[test]
    fn corner_roundtrip_and_cycle() {
        assert_eq!(MinimapCorner::ALL.len(), 4);
        assert_eq!(MinimapCorner::from_index(0), MinimapCorner::TopLeft);
        assert_eq!(MinimapCorner::from_index(99), MinimapCorner::TopRight);
        let mut c = MinimapCorner::TopLeft;
        for expected in [
            MinimapCorner::TopRight,
            MinimapCorner::BottomRight,
            MinimapCorner::BottomLeft,
            MinimapCorner::TopLeft,
        ] {
            c = c.next();
            assert_eq!(c, expected);
            assert_eq!(MinimapCorner::from_name(c.as_str()), Some(c));
        }
    }

    #[test]
    fn helpers_and_waypoint_accessors() {
        let mut cfg = MinimapConfig::default();
        cfg.set_zoom_level(99);
        assert_eq!(cfg.zoom_level, MinimapConfig::MAX_ZOOM_LEVEL);
        cfg.set_zoom_level(-5);
        assert_eq!(cfg.zoom_level, 0);
        assert_eq!(WaypointConfig::clamp_distance(1), 2);
        assert_eq!(WaypointConfig::clamp_distance(100), 64);

        let mut store = WaypointStore::new();
        assert!(store.is_empty());
        let wp = store.add(1, "Portal", [16, 64, -32], DIM_OVERWORLD, None, WaypointGroup::Default, "cmd", 0);
        assert_eq!(wp.block_pos(), [16, 64, -32]);
        assert_eq!(wp.group.display_name(), "Default");
        assert_eq!(wp.converted_coords(), Some((DIM_NETHER.to_owned(), 2, -4)));
        assert_eq!(store.get(wp.id).unwrap().name, "Portal");
        store.mark_clean();
        assert!(!store.is_dirty());
    }

    #[test]
    fn color_parsing_and_formatting() {
        assert_eq!(parse_color("red"), Some(0xFF_5555));
        assert_eq!(parse_color("GREEN"), Some(0x55_FF55));
        assert_eq!(parse_color("#12abEF"), Some(0x12_ABEF));
        assert_eq!(parse_color("0x00ff00"), Some(0x00_FF00));
        assert_eq!(parse_color("ffaa00"), Some(0xFF_AA00));
        assert_eq!(parse_color("not_a_color"), None);
        assert_eq!(parse_color("#1234"), None);
        assert_eq!(format_hex_color(0x00_AB12), "#00ab12");
        assert_eq!(default_color_for_name("Base"), default_color_for_name("Base"));
    }

    #[test]
    fn nether_overworld_coordinate_scaling() {
        assert_eq!(
            convert_nether_overworld(800, -1600, DIM_OVERWORLD),
            Some((DIM_NETHER.to_owned(), 100, -200))
        );
        // Negative floor division matches Minecraft portal math
        assert_eq!(
            convert_nether_overworld(-1, -9, "overworld"),
            Some((DIM_NETHER.to_owned(), -1, -2))
        );
        assert_eq!(
            convert_nether_overworld(10, -20, DIM_NETHER),
            Some((DIM_OVERWORLD.to_owned(), 80, -160))
        );
        assert_eq!(convert_nether_overworld(0, 0, DIM_END), None);
    }

    #[test]
    fn waypoint_share_format_and_parser() {
        let mut store = WaypointStore::new();
        let wp = store.add(
            42,
            "Main Base",
            [120, 64, -340],
            DIM_OVERWORLD,
            Some(0x55_FF55),
            WaypointGroup::Default,
            "test",
            100,
        );
        let shared = wp.format_share_string();
        assert_eq!(
            shared,
            "[name:\"Main Base\", x:120, y:64, z:-340, dim:minecraft:overworld, color:#55ff55]"
        );

        let parsed = parse_waypoint_string(&format!("hey look {shared}!")).unwrap();
        assert_eq!(parsed.name, "Main Base");
        assert_eq!((parsed.x, parsed.y, parsed.z), (120, 64, -340));
        assert_eq!(parsed.dimension, DIM_OVERWORLD);
        assert_eq!(parsed.color, Some(0x55_FF55));

        let xaero = "xaero-waypoint:NetherHub:N:12:120:-45:12:false:0:Internal-nether-waypoints";
        let px = parse_waypoint_string(xaero).unwrap();
        assert_eq!(px.name, "NetherHub");
        assert_eq!((px.x, px.y, px.z), (12, 120, -45));
        assert_eq!(px.dimension, DIM_NETHER);

        assert!(parse_waypoint_string("ordinary chat message").is_none());
    }

    #[test]
    fn waypoint_store_crud_and_deathpoints() {
        let mut store = WaypointStore::new();
        let alice = 0xAAu128;
        let bob = 0xBBu128;

        store.add(alice, "Home", [0, 64, 0], DIM_OVERWORLD, Some(0x00_FF00), WaypointGroup::Default, "cmd", 1);
        store.add(GLOBAL_OWNER, "Spawn", [10, 70, 10], DIM_OVERWORLD, None, WaypointGroup::Global, "srv", 2);
        let d1 = store.record_death(alice, [-50, 12, 80], DIM_NETHER, Some("lava"), 500);
        assert_eq!(d1.color, DEATHPOINT_COLOR);
        assert_eq!(d1.group, WaypointGroup::Death);
        assert!(d1.group.clamp_to_edge());

        // Alice sees Home + Spawn + Death_1; Bob sees only Spawn
        assert_eq!(store.list_visible(alice, None).len(), 3);
        assert_eq!(store.list_visible(bob, None).len(), 1);
        assert_eq!(store.list_visible(alice, Some(DIM_NETHER)).len(), 1);

        // Toggle & remove
        let (_, enabled) = store.toggle_enabled(alice, "home").unwrap();
        assert!(!enabled);
        assert!(store.remove_owned(bob, d1.id).is_none());
        assert!(store.remove_by_name(alice, "home", None).is_some());
        assert_eq!(store.clear_group(alice, &WaypointGroup::Death), 1);
        assert_eq!(store.list_global().len(), 1);
    }

    #[test]
    fn auto_remove_temp_and_optional_deathpoints() {
        let mut store = WaypointStore::new();
        let p = 1u128;
        store.add(p, "Temp1", [10, 64, 10], DIM_OVERWORLD, None, WaypointGroup::Temp, "cmd", 1);
        store.add(p, "TempFar", [100, 64, 100], DIM_OVERWORLD, None, WaypointGroup::Temp, "cmd", 1);
        store.record_death(p, [10, 64, 10], DIM_OVERWORLD, None, 2);

        let mut cfg = WaypointConfig::default();
        assert!(!cfg.auto_remove_deathpoints);
        let removed = store.remove_reached_auto_points(p, DIM_OVERWORLD, [10.5, 64.0, 10.5], &cfg);
        assert_eq!(removed.len(), 1);
        assert_eq!(removed[0].name, "Temp1");

        cfg.auto_remove_deathpoints = true;
        cfg.auto_remove_deathpoint_distance = 5;
        let removed2 = store.remove_reached_auto_points(p, DIM_OVERWORLD, [12.0, 64.0, 10.0], &cfg);
        assert_eq!(removed2.len(), 1);
        assert_eq!(removed2[0].group, WaypointGroup::Death);
    }

    #[test]
    fn minimap_candidates_respect_cap_and_priority() {
        let mut store = WaypointStore::new();
        let p = 7u128;
        for i in 0..300 {
            store.add(
                p,
                format!("wp_{i}"),
                [i * 10, 64, 0],
                DIM_OVERWORLD,
                None,
                WaypointGroup::Default,
                "gen",
                i as u64,
            );
        }
        store.record_death(p, [9999, 64, 9999], DIM_OVERWORLD, None, 500);
        let cfg = WaypointConfig::default();
        let cands = store.minimap_candidates(p, DIM_OVERWORLD, [0.0, 64.0, 0.0], &cfg);
        assert_eq!(cands.len(), MAX_MINIMAP_MARKERS);
        assert_eq!(cands[0].group, WaypointGroup::Death);

        let long = "a_very_long_waypoint_name_exceeding_twenty_four_chars";
        assert_eq!(truncate_marker_label(long).chars().count(), MAX_MARKER_LABEL_CHARS);
    }

    #[test]
    fn teleport_validation_enforces_privilege_and_bounds() {
        let mut store = WaypointStore::new();
        let wp = store.add(1, "Town", [10, 70, -20], DIM_OVERWORLD, None, WaypointGroup::Default, "cmd", 0);
        let mut cfg = WaypointConfig::default();

        assert!(matches!(validate_teleport(&wp, 0, false, &cfg), TeleportDecision::Deny(_)));
        assert_eq!(
            validate_teleport(&wp, 2, false, &cfg),
            TeleportDecision::Allow {
                dimension: DIM_OVERWORLD.to_owned(),
                pos: [10.5, 70.0, -19.5],
            }
        );
        cfg.whole_number_teleport = true;
        assert_eq!(
            validate_teleport(&wp, 0, true, &cfg),
            TeleportDecision::Allow {
                dimension: DIM_OVERWORLD.to_owned(),
                pos: [10.0, 70.0, -20.0],
            }
        );

        let oob = store.add(1, "OOB", [MAX_WORLD_COORD + 100, 64, 0], DIM_OVERWORLD, None, WaypointGroup::Default, "cmd", 0);
        assert!(matches!(validate_teleport(&oob, 4, true, &cfg), TeleportDecision::Deny(_)));
    }

    #[test]
    fn serialize_roundtrip_skips_temp_and_escapes_fields() {
        let mut store = WaypointStore::new();
        store.add(
            0x0123_4567_89ab_cdef,
            "Tab\tName\\Test",
            [-123, 64, 456],
            DIM_OVERWORLD,
            Some(0xAA_BBCC),
            WaypointGroup::Custom("Bases".into()),
            "import\nline",
            777,
        );
        store.add(1, "Ephemeral", [0, 0, 0], DIM_OVERWORLD, None, WaypointGroup::Temp, "cmd", 5);
        store.add(GLOBAL_OWNER, "Hub", [0, 80, 0], DIM_NETHER, Some(GLOBAL_COLOR), WaypointGroup::Global, "srv", 99);

        let raw = store.serialize();
        assert!(raw.starts_with(STORE_FORMAT_HEADER));
        assert!(!raw.contains("Ephemeral"));

        let loaded = WaypointStore::deserialize(&raw).unwrap();
        assert_eq!(loaded.len(), 2);
        assert!(!loaded.is_dirty());
        let wp = loaded.find_by_name(0x0123_4567_89ab_cdef, "Tab\tName\\Test", None).unwrap();
        assert_eq!((wp.x, wp.y, wp.z), (-123, 64, 456));
        assert_eq!(wp.color, 0xAA_BBCC);
        assert_eq!(wp.origin, "import\nline");
        assert_eq!(wp.group, WaypointGroup::Custom("bases".into()));

        assert!(WaypointStore::deserialize("BAD_HEADER\n").is_err());
    }
}
