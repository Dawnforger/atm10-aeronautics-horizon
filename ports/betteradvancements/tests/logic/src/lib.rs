#[cfg(test)]
#[allow(dead_code)] // rules.rs is shared with mod/src/game.rs; only pure-domain items are exercised here.
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{
        self, BetterAdvancementsConfig, BetterDisplayInfo, CriteriaDetail, CriterionGrid,
        LineMode, ProgressSnapshot, ScreenLayout, TabType, color, keys,
    };

    #[test]
    fn mod_id_and_keys_are_valid() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
        for k in keys::ALL {
            assert!(rules::is_valid_id(k), "invalid setting key: {k}");
        }
        assert_eq!(keys::ALL.len(), 16);
    }

    #[test]
    fn color_helper_matches_java_semantics() {
        assert_eq!(color::rgb(0xDB, 0xA2, 0x13), 0xFFDBA213);
        assert_eq!(color::rgba(0x04, 0x89, 0xC1, 0x80), 0x800489C1);
        assert_eq!(color::from_hex("#DBA213"), Ok(0xFFDBA213));
        assert_eq!(color::from_hex("#0489c1"), Ok(0xFF0489C1));
        assert_eq!(color::as_rgb_string(0xFF0489C1), "#0489C1");
        assert_eq!(color::as_rgb_string(0x00DBA213), "#DBA213");
        assert_eq!(color::from_rgb_f32(1.0, 1.0, 1.0), 0xFFFFFFFF);
        assert_eq!(color::from_rgba_f32(0.0, 0.0, 0.0, 0.5), 0x7F000000);
        assert!(color::from_hex("DBA213").is_err());
        assert!(color::from_hex("#FFF").is_err());
        assert!(color::from_hex("#ZZZZZZ").is_err());
    }

    #[test]
    fn criteria_detail_variants_and_flags() {
        assert!(!CriteriaDetail::Off.show_obtained());
        assert!(!CriteriaDetail::Off.show_unobtained());
        assert!(CriteriaDetail::Default.show_obtained());
        assert!(!CriteriaDetail::Default.show_unobtained());
        assert!(!CriteriaDetail::Spoiler.show_obtained());
        assert!(CriteriaDetail::Spoiler.show_unobtained());
        assert!(CriteriaDetail::All.show_obtained());
        assert!(CriteriaDetail::All.show_unobtained());

        assert_eq!(CriteriaDetail::from_name("Spoiler"), CriteriaDetail::Spoiler);
        assert_eq!(CriteriaDetail::from_name("all"), CriteriaDetail::All);
        assert_eq!(CriteriaDetail::from_name("unknown"), CriteriaDetail::Default);
        assert!(CriteriaDetail::parse_strict("invalid").is_none());

        assert_eq!(CriteriaDetail::Off.next(), CriteriaDetail::Default);
        assert_eq!(CriteriaDetail::Default.next(), CriteriaDetail::Spoiler);
        assert_eq!(CriteriaDetail::Spoiler.next(), CriteriaDetail::All);
        assert_eq!(CriteriaDetail::All.next(), CriteriaDetail::Off);
    }

    #[test]
    fn config_defaults_match_upstream_config_values() {
        let cfg = BetterAdvancementsConfig::default();
        assert_eq!(color::as_rgb_string(cfg.default_uncompleted_icon_color), "#FFFFFF");
        assert_eq!(color::as_rgb_string(cfg.default_uncompleted_title_color), "#0489C1");
        assert_eq!(color::as_rgb_string(cfg.default_completed_icon_color), "#DBA213");
        assert_eq!(color::as_rgb_string(cfg.default_completed_title_color), "#DBA213");
        assert_eq!(color::as_rgb_string(cfg.default_completed_line_color), "#FFFFFF");
        assert_eq!(color::as_rgb_string(cfg.default_uncompleted_line_color), "#FFFFFF");
        assert!(cfg.do_fade);
        assert!(!cfg.show_debug_coordinates);
        assert!(!cfg.order_tabs_alphabetically);
        assert_eq!(cfg.ui_scaling, 100);
        assert_eq!(cfg.detail_level, CriteriaDetail::Default);
        assert!(!cfg.requires_shift);
        assert!(!cfg.add_to_inventory);
        assert!(!cfg.default_draw_direct_lines);
        assert!(!cfg.default_hide_lines);
        assert!(!cfg.only_use_above_tabs);
        assert_eq!(cfg.line_mode(), LineMode::Elbow);
    }

    #[test]
    fn config_set_and_get_by_snake_and_camel_keys() {
        let mut cfg = BetterAdvancementsConfig::default();
        assert_eq!(cfg.set_by_key("uiScaling", "60"), Ok("60".into()));
        assert_eq!(cfg.ui_scaling, 60);
        assert!(cfg.set_by_key("ui_scaling", "0").is_err());
        assert!(cfg.set_by_key("ui_scaling", "101").is_err());

        assert_eq!(cfg.set_by_key("criteriaDetail", "All"), Ok("All".into()));
        assert_eq!(cfg.detail_level, CriteriaDetail::All);

        assert_eq!(
            cfg.set_by_key("defaultCompletedLineColor", "00FF88"),
            Ok("#00FF88".into())
        );
        assert_eq!(
            cfg.get_by_key(keys::DEFAULT_COMPLETED_LINE_COLOR),
            Some("#00FF88".into())
        );

        assert_eq!(cfg.set_by_key("defaultDrawDirectLines", "true"), Ok("true".into()));
        assert_eq!(cfg.line_mode(), LineMode::Direct);
        assert_eq!(cfg.set_by_key("defaultHideLines", "yes"), Ok("true".into()));
        assert_eq!(cfg.line_mode(), LineMode::Hidden);
        assert!(cfg.set_by_key("nonexistent", "1").is_err());
    }

    #[test]
    fn better_display_info_defaults_and_json_overrides() {
        let cfg = BetterAdvancementsConfig::default();
        let mut info = BetterDisplayInfo::from_config("test:adv", &cfg);
        assert!(!info.has_custom_icon_color());
        assert!(!info.has_custom_title_color());
        assert_eq!(info.icon_y_multiplier(true), 0);
        assert_eq!(info.icon_y_multiplier(false), 1);

        info.apply_better_display_json(
            r##"{
                "completed_icon_color": "#00FF00",
                "uncompleted_title_color": "#FF00AA",
                "draw_direct_lines": true,
                "hide_lines": false,
                "pos_x": 42,
                "pos_y": -10,
                "completed_line_color": "#112233"
            }"##,
        )
        .unwrap();

        assert!(info.has_custom_icon_color());
        assert!(info.has_custom_title_color());
        assert_eq!(info.icon_y_multiplier(true), 2);
        assert_eq!(info.title_y_multiplier(false), 3);
        assert_eq!(info.icon_color(true), 0xFF00FF00);
        assert_eq!(info.title_color(false), 0xFFFF00AA);
        assert_eq!(info.line_color(true), 0xFF112233);
        assert!(info.draw_direct_lines);
        assert!(!info.hide_lines);
        assert_eq!(info.pos_x, Some(42));
        assert_eq!(info.pos_y, Some(-10));
    }

    #[test]
    fn tab_type_layout_matches_better_advancements() {
        // Window 320x160 -> Above: 10, Right: 5, Left: 5 -> total 20 (BELOW excluded).
        assert_eq!(TabType::Above.max_for_size(320, 160), 10);
        assert_eq!(TabType::Right.max_for_size(320, 160), 5);
        assert_eq!(TabType::Left.max_for_size(320, 160), 5);
        assert_eq!(TabType::max_tabs(320, 160, false), 20);
        assert_eq!(TabType::max_tabs(320, 160, true), 10);

        assert_eq!(TabType::tab_type_for_index(320, 160, 0, false), (TabType::Above, 0));
        assert_eq!(TabType::tab_type_for_index(320, 160, 10, false), (TabType::Right, 0));
        assert_eq!(TabType::tab_type_for_index(320, 160, 15, false), (TabType::Left, 0));
        assert_eq!(TabType::tab_type_for_index(320, 160, 12, true), (TabType::Above, 2));

        assert_eq!(TabType::Above.get_x(2, 320, 160), 64);
        assert_eq!(TabType::Above.get_y(2, 320, 160), -28);
        assert_eq!(TabType::Left.get_x(1, 320, 160), -28);
        assert_eq!(TabType::Right.get_x(1, 320, 160), 316);

        assert!(TabType::Above.is_mouse_over(100, 100, 0, 320, 160, 110.0, 80.0));
        assert!(!TabType::Above.is_mouse_over(100, 100, 0, 320, 160, 50.0, 80.0));
    }

    #[test]
    fn criterion_grid_packing_and_modes() {
        let criteria = vec![
            ("alpha".to_string(), true),
            ("beta".to_string(), true),
            ("gamma".to_string(), false),
            ("delta".to_string(), false),
        ];

        // Off or done or single-criterion returns empty.
        assert!(CriterionGrid::find_optimal(false, &criteria, CriteriaDetail::Off, 200, |_| 40).is_empty());
        assert!(CriterionGrid::find_optimal(true, &criteria, CriteriaDetail::All, 200, |_| 40).is_empty());
        assert!(CriterionGrid::find_optimal(false, &[criteria[0].clone()], CriteriaDetail::All, 200, |_| 40).is_empty());

        // Default shows 2 obtained + 1 "2 remaining" summary cell = 3 cells.
        let def = CriterionGrid::find_optimal(false, &criteria, CriteriaDetail::Default, 200, |s| (s.len() * 6) as i32);
        let flat_def: Vec<_> = def.columns.iter().flat_map(|c| &c.cells).collect();
        assert_eq!(flat_def.len(), 3);
        assert_eq!(flat_def.iter().filter(|c| c.obtained).count(), 2);
        assert!(flat_def.iter().any(|c| c.is_remaining_summary && c.text == "2 remaining"));

        // Spoiler shows 2 unobtained only (no remaining summary).
        let sp = CriterionGrid::find_optimal(false, &criteria, CriteriaDetail::Spoiler, 200, |s| (s.len() * 6) as i32);
        let flat_sp: Vec<_> = sp.columns.iter().flat_map(|c| &c.cells).collect();
        assert_eq!(flat_sp.len(), 2);
        assert!(flat_sp.iter().all(|c| !c.obtained && !c.is_remaining_summary));

        // All shows all 4 criteria.
        let all = CriterionGrid::find_optimal(false, &criteria, CriteriaDetail::All, 200, |s| (s.len() * 6) as i32);
        let flat_all: Vec<_> = all.columns.iter().flat_map(|c| &c.cells).collect();
        assert_eq!(flat_all.len(), 4);

        // Shift gating.
        assert!(!CriterionGrid::should_display(CriteriaDetail::Default, true, false));
        assert!(CriterionGrid::should_display(CriteriaDetail::Default, true, true));
        assert!(CriterionGrid::should_display(CriteriaDetail::Default, false, false));
        assert!(!CriterionGrid::should_display(CriteriaDetail::Off, false, true));
    }

    #[test]
    fn screen_layout_zoom_and_scroll_clamping() {
        let layout = ScreenLayout::compute(640, 360, 100, 1.5);
        assert_eq!(layout.internal_width, 640);
        assert_eq!(layout.internal_height, 360);
        // Exact upstream margins: SIDE=30 (left+right=60), TOP=40, BOTTOM=30.
        assert_eq!(layout.window_w, 640 - rules::SIDE * 2);
        assert_eq!(layout.window_h, 360 - rules::TOP - rules::BOTTOM);
        assert_eq!(layout.window_x, rules::SIDE);
        assert_eq!(layout.window_y, rules::TOP);
        assert_eq!(layout.zoom, 1.5);

        // Scaled viewport centers inside (640, 360): offset = (160, 90).
        let scaled = ScreenLayout::compute(640, 360, 50, 9.9);
        assert_eq!(scaled.internal_width, 320);
        assert_eq!(scaled.internal_height, 180);
        assert_eq!(scaled.window_w, 320 - rules::SIDE * 2);
        assert_eq!(scaled.window_h, 180 - rules::TOP - rules::BOTTOM);
        assert_eq!(scaled.window_x, 160 + rules::SIDE);
        assert_eq!(scaled.window_y, 90 + rules::TOP);
        assert_eq!(scaled.zoom, rules::MAX_ZOOM);

        assert_eq!(rules::step_zoom(1.0, 1), 1.2);
        assert_eq!(rules::step_zoom(1.2, 1), 1.4);
        assert_eq!(rules::step_zoom(1.0, -5), 1.0);
        assert_eq!(rules::step_zoom(1.8, 3), 2.0);

        // Content wider than viewport clamps to [viewport - max, -min].
        assert_eq!(rules::clamp_scroll(500, 0, 400, 200), 0);
        assert_eq!(rules::clamp_scroll(-500, 0, 400, 200), -200);
        assert_eq!(rules::clamp_scroll(-50, 0, 400, 200), -50);
    }

    #[test]
    fn tab_pagination_and_direct_line_thickness() {
        // 320x160 -> Above: 10, Right: 5, Left: 5 -> 20 per page.
        let p0 = rules::compute_tab_pages(45, 320, 160, false, 0);
        assert_eq!((p0.page, p0.max_page, p0.per_page, p0.start, p0.end), (0, 2, 20, 0, 20));
        let p2 = rules::compute_tab_pages(45, 320, 160, false, 99);
        assert_eq!((p2.page, p2.max_page, p2.per_page, p2.start, p2.end), (2, 2, 20, 40, 45));
        let above = rules::compute_tab_pages(25, 320, 160, true, 1);
        assert_eq!((above.page, above.max_page, above.per_page, above.start, above.end), (1, 2, 10, 10, 20));
        let empty = rules::compute_tab_pages(0, 320, 160, false, 3);
        assert_eq!((empty.page, empty.max_page, empty.start, empty.end), (0, 0, 0, 0));

        // Exact upstream tableswitch(screenScale) values from BetterAdvancementWidget.drawConnection.
        assert_eq!(rules::direct_line_thickness(1, true), 1.5);
        assert_eq!(rules::direct_line_thickness(1, false), 0.5);
        assert_eq!(rules::direct_line_thickness(2, true), 2.25);
        assert_eq!(rules::direct_line_thickness(2, false), 0.75);
        assert_eq!(rules::direct_line_thickness(3, true), 2.0);
        assert!((rules::direct_line_thickness(3, false) - 0.666_666_7).abs() < 1e-6);
        assert_eq!(rules::direct_line_thickness(4, true), 2.125);
        assert_eq!(rules::direct_line_thickness(4, false), 0.625);
        assert_eq!(rules::direct_line_thickness(5, true), 3.0);
        assert_eq!(rules::direct_line_thickness(5, false), 1.0);
    }

    #[test]
    fn merge_json_snapshot_and_hidden_recipe_reporting() {
        let mut snap = ProgressSnapshot::default();
        snap.record_criterion(
            "minecraft:story/upgrade_tools",
            vec!["stone".into()],
            vec!["iron".into()],
            false,
        );
        snap.record_done("minecraft:recipes/misc/stick");

        let parsed = rules::parse_advancements_json(
            r#"{
                "minecraft:story/upgrade_tools": {
                    "criteria": {"stone": "2026-12-28", "iron": "2026-12-28"},
                    "done": true
                },
                "minecraft:story/root": {
                    "criteria": {"crafting_table": "2026-12-28"},
                    "done": true
                }
            }"#,
        );
        snap.merge_json_snapshot(parsed);

        let up = snap.entries.get("minecraft:story/upgrade_tools").unwrap();
        assert!(up.done);
        assert_eq!(up.obtained_criteria.len(), 2);
        assert!(up.unobtained_criteria.is_empty());
        assert_eq!(snap.recipe_count(), 1);
        assert!(snap.entries.contains_key("minecraft:story/root"));

        // Preserves unobtained_criteria when JSON snapshot doesn't have the new criterion yet.
        snap.record_criterion(
            "minecraft:adventure/biomes",
            vec!["plains".into()],
            vec!["desert".into()],
            false,
        );
        let stale = rules::parse_advancements_json(
            r#"{"minecraft:adventure/biomes": {"criteria": {"plains": "2026-12-28"}, "done": false}}"#,
        );
        snap.merge_json_snapshot(stale);
        assert_eq!(
            snap.entries.get("minecraft:adventure/biomes").unwrap().unobtained_criteria,
            vec!["desert".to_string()]
        );

        let report_hidden = rules::format_progress_report(&ProgressSnapshot {
            entries: snap.entries.iter().filter(|(k, _)| k.contains(":recipes/")).map(|(k, v)| (k.clone(), v.clone())).collect(),
        }, CriteriaDetail::Default, None);
        assert!(report_hidden[0].contains("recipes_hidden=1"));

        let report_recipes = rules::format_progress_report(&snap, CriteriaDetail::Default, Some("recipes"));
        assert!(report_recipes.iter().any(|l| l.contains("minecraft:recipes/misc/stick")));
    }

    #[test]
    fn config_round_trip_all_16_keys() {
        let cfg = BetterAdvancementsConfig::default();
        assert_eq!(cfg.config_lines().len(), 16);
        let mut copy = BetterAdvancementsConfig::default();
        for key in keys::ALL {
            let val = cfg.get_by_key(key).expect("key must exist");
            assert!(copy.set_by_key(key, &val).is_ok(), "failed round-trip for {key}={val}");
        }
        assert_eq!(cfg, copy);
    }

    #[test]
    fn connection_segments_respect_line_modes() {
        let c = 0xFF00FF00;
        assert!(rules::compute_connection_segments(0.0, 0.0, 100.0, 50.0, LineMode::Hidden, c).is_empty());

        let direct = rules::compute_connection_segments(0.0, 0.0, 100.0, 50.0, LineMode::Direct, c);
        assert_eq!(direct.len(), 1);
        assert_eq!(direct[0].x2, 100.0);
        assert_eq!(direct[0].y2, 50.0);

        let elbow = rules::compute_connection_segments(0.0, 0.0, 100.0, 50.0, LineMode::Elbow, c);
        assert_eq!(elbow.len(), 3);
        assert_eq!(elbow[0].x2, 50.0);
        assert_eq!(elbow[1].y2, 50.0);

        let flat = rules::compute_connection_segments(0.0, 20.0, 100.0, 20.0, LineMode::Elbow, c);
        assert_eq!(flat.len(), 1);
    }

    #[test]
    fn alphabetical_tab_sorting() {
        let mut tabs = vec![
            ("Nether", "minecraft:nether/root"),
            ("adventure", "minecraft:adventure/root"),
            ("End", "minecraft:end/root"),
            ("Husbandry", "minecraft:husbandry/root"),
        ];
        rules::sort_tabs_alphabetically(&mut tabs, |t| t.0, |t| t.1);
        let names: Vec<&str> = tabs.iter().map(|t| t.0).collect();
        assert_eq!(names, vec!["adventure", "End", "Husbandry", "Nether"]);
    }

    #[test]
    fn parse_advancements_json_and_format_report() {
        let json = r#"{
            "minecraft:story/root": {
                "criteria": {"crafting_table": "2026-12-27 12:00:00 +0000"},
                "done": true
            },
            "minecraft:adventure/adventuring_time": {
                "criteria": {"minecraft:plains": "2026-12-27 12:01:00 +0000"},
                "done": false
            },
            "minecraft:recipes/misc/stick": {
                "criteria": {"has_planks": "2026-12-27 12:00:00 +0000"},
                "done": true
            },
            "DataVersion": 4189
        }"#;

        let mut snap = rules::parse_advancements_json(json);
        assert_eq!(snap.completed_count(), 2);
        assert_eq!(snap.in_progress_count(), 1);
        assert_eq!(snap.total_criteria_obtained(), 3);
        assert_eq!(snap.filtered(None, false).len(), 2);
        assert_eq!(snap.filtered(Some("story"), false).len(), 1);

        // Record unobtained criterion and check report formatting.
        snap.record_criterion(
            "minecraft:adventure/adventuring_time",
            vec!["minecraft:plains".into()],
            vec!["minecraft:desert".into()],
            false,
        );
        let report_default = rules::format_progress_report(&snap, CriteriaDetail::Default, Some("adventuring"));
        assert!(report_default.iter().any(|l| l.contains("+minecraft:plains") && l.contains("1 remaining")));
        let report_spoiler = rules::format_progress_report(&snap, CriteriaDetail::Spoiler, Some("adventuring"));
        assert!(report_spoiler.iter().any(|l| l.contains("xminecraft:desert")));
        let report_empty = rules::format_progress_report(&ProgressSnapshot::default(), CriteriaDetail::All, None);
        assert!(report_empty[0].contains("0 matching"));
    }

    #[test]
    fn parse_done_array_json_format() {
        let json = r#"{"done": ["minecraft:story/root", "minecraft:nether/root"]}"#;
        let snap = rules::parse_advancements_json(json);
        assert_eq!(snap.completed_count(), 2);
        assert!(snap.entries.contains_key("minecraft:nether/root"));
    }
}
