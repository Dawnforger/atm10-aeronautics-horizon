#[path = "../../../mod/src/config.rs"]
pub mod config;
#[path = "../../../mod/src/layout.rs"]
pub mod layout;

#[cfg(test)]
mod tests {
    use super::config::*;
    use super::layout::*;
    use std::collections::BTreeSet;

    fn eff(id: &str, name: &str, kind: EffectKind, dur: i32, max: i32, inf: bool) -> EffectView {
        EffectView {
            id: id.to_owned(),
            name: name.to_owned(),
            kind,
            amplifier: 0,
            duration: dur,
            max_duration: max,
            infinite: inf,
            ambient: false,
            show_icon: true,
        }
    }

    #[test]
    fn config_json_roundtrip() {
        let mut cfg = EffectGridConfig::default();
        cfg.enabled = false;
        cfg.hide_vanilla_hud = false;
        cfg.anchor = Anchor::BottomLeft;
        cfg.offset_x = 12;
        cfg.offset_y = -18;
        cfg.scale = 1.5;
        cfg.columns = 4;
        cfg.cell_width = 50;
        cfg.grouping = Grouping::HarmfulFirst;
        cfg.sort = SortMode::Name;
        cfg.amplifier_style = AmplifierStyle::InName;
        cfg.duration_style = DurationStyle::TextBelow;
        cfg.duration_format = DurationFormat::Clock;
        cfg.radial_opacity = 0.75;
        cfg.radial_shade_remaining = true;
        cfg.warn_seconds = 15;

        let json = cfg.to_json();
        let parsed = EffectGridConfig::from_json(&json);
        assert_eq!(parsed.enabled, false);
        assert_eq!(parsed.hide_vanilla_hud, false);
        assert_eq!(parsed.anchor, Anchor::BottomLeft);
        assert_eq!(parsed.offset_x, 12);
        assert_eq!(parsed.offset_y, -18);
        assert!((parsed.scale - 1.5).abs() < 1e-3);
        assert_eq!(parsed.columns, 4);
        assert_eq!(parsed.cell_width, 50);
        assert_eq!(parsed.grouping, Grouping::HarmfulFirst);
        assert_eq!(parsed.sort, SortMode::Name);
        assert_eq!(parsed.amplifier_style, AmplifierStyle::InName);
        assert_eq!(parsed.duration_style, DurationStyle::TextBelow);
        assert_eq!(parsed.duration_format, DurationFormat::Clock);
        assert!((parsed.radial_opacity - 0.75).abs() < 1e-3);
        assert!(parsed.radial_shade_remaining);
        assert_eq!(parsed.warn_seconds, 15);
    }

    #[test]
    fn config_sanitize_clamps_out_of_range() {
        let mut cfg = EffectGridConfig::default();
        cfg.scale = 99.0;
        cfg.columns = -5;
        cfg.cell_width = 500;
        cfg.spacing_x = -2;
        cfg.radial_opacity = f32::NAN;
        cfg.warn_seconds = 120;
        cfg.sanitize();
        assert_eq!(cfg.scale, 4.0);
        assert_eq!(cfg.columns, 1);
        assert_eq!(cfg.cell_width, 120);
        assert_eq!(cfg.spacing_x, 0);
        assert_eq!(cfg.radial_opacity, 0.6);
        assert_eq!(cfg.warn_seconds, 60);
    }

    #[test]
    fn duration_tracker_tracks_reapplication_and_retains() {
        let mut tr = DurationTracker::new();
        assert_eq!(tr.max_for("minecraft:speed", 600), 600);
        assert_eq!(tr.max_for("minecraft:speed", 400), 600);
        assert_eq!(tr.max_for("minecraft:speed", 1200), 1200);
        assert_eq!(tr.max_for("minecraft:night_vision", -1), -1);
        let mut active = BTreeSet::new();
        active.insert("minecraft:speed".to_owned());
        tr.retain_only(&active);
        assert_eq!(tr.len(), 1);
        tr.clear();
        assert!(tr.is_empty());
    }

    #[test]
    fn format_duration_compact_and_clock() {
        assert_eq!(format_duration(900, false, DurationFormat::Compact), "45s");
        assert_eq!(format_duration(3600, false, DurationFormat::Compact), "3m");
        assert_eq!(format_duration(72000, false, DurationFormat::Compact), "1h");
        assert_eq!(format_duration(900, false, DurationFormat::Clock), "0:45");
        assert_eq!(format_duration(3840, false, DurationFormat::Clock), "3:12");
        assert_eq!(format_duration(74400, false, DurationFormat::Clock), "1:02:00");
        assert_eq!(format_duration(-1, true, DurationFormat::Clock), "∞");
    }

    #[test]
    fn roman_numerals_match_expected() {
        assert_eq!(roman(1), "I");
        assert_eq!(roman(2), "II");
        assert_eq!(roman(4), "IV");
        assert_eq!(roman(9), "IX");
        assert_eq!(roman(14), "XIV");
        assert_eq!(roman(39), "XXXIX");
        assert_eq!(roman(40), "40");
    }

    #[test]
    fn radial_triangles_hit_corners_for_full_square() {
        let full = radial_triangles(0.0, 0.0, 18.0, 0.0, 1.0);
        // Full square sweeps past all 4 corners -> 5 triangles.
        assert_eq!(full.len(), 5);
        for tri in &full {
            assert_eq!(tri[0], [9.0, 9.0]);
            for p in &tri[1..] {
                assert!(p[0] >= -0.01 && p[0] <= 18.01);
                assert!(p[1] >= -0.01 && p[1] <= 18.01);
            }
        }
        assert!(radial_triangles(0.0, 0.0, 18.0, 0.5, 0.5).is_empty());
        let quarter = radial_triangles(0.0, 0.0, 18.0, 0.0, 0.25);
        assert_eq!(quarter.len(), 2); // crosses top-right corner (-45 deg)
    }

    #[test]
    fn separate_rows_puts_buffs_and_debuffs_on_separate_rows() {
        let effects = vec![
            eff("minecraft:speed", "Speed", EffectKind::Beneficial, 600, 600, false),
            eff("minecraft:poison", "Poison", EffectKind::Harmful, 200, 200, false),
            eff("minecraft:glowing", "Glowing", EffectKind::Neutral, 300, 300, false),
        ];
        let mut cfg = EffectGridConfig::default();
        cfg.grouping = Grouping::SeparateRows;
        cfg.columns = 6;
        let lay = compute_layout(&effects, &cfg, 640.0, 360.0).unwrap();
        assert_eq!(lay.rows, 3);
        assert_eq!(lay.cells[0].effect.id, "minecraft:speed");
        assert_eq!(lay.cells[0].row, 0);
        assert_eq!(lay.cells[1].effect.id, "minecraft:glowing");
        assert_eq!(lay.cells[1].row, 1);
        assert_eq!(lay.cells[2].effect.id, "minecraft:poison");
        assert_eq!(lay.cells[2].row, 2);
    }

    #[test]
    fn harmful_first_and_sort_asc() {
        let effects = vec![
            eff("minecraft:speed", "Speed", EffectKind::Beneficial, 600, 600, false),
            eff("minecraft:poison", "Poison", EffectKind::Harmful, 400, 400, false),
            eff("minecraft:slowness", "Slowness", EffectKind::Harmful, 100, 100, false),
        ];
        let mut cfg = EffectGridConfig::default();
        cfg.grouping = Grouping::HarmfulFirst;
        cfg.sort = SortMode::DurationAsc;
        let lay = compute_layout(&effects, &cfg, 640.0, 360.0).unwrap();
        assert_eq!(lay.rows, 1);
        assert_eq!(lay.cells[0].effect.id, "minecraft:slowness");
        assert_eq!(lay.cells[1].effect.id, "minecraft:poison");
        assert_eq!(lay.cells[2].effect.id, "minecraft:speed");
    }

    #[test]
    fn anchor_snapping_all_nine_regions() {
        assert_eq!(Anchor::nearest(0.1, 0.1), Anchor::TopLeft);
        assert_eq!(Anchor::nearest(0.5, 0.1), Anchor::TopCenter);
        assert_eq!(Anchor::nearest(0.9, 0.1), Anchor::TopRight);
        assert_eq!(Anchor::nearest(0.1, 0.5), Anchor::CenterLeft);
        assert_eq!(Anchor::nearest(0.5, 0.5), Anchor::Center);
        assert_eq!(Anchor::nearest(0.9, 0.5), Anchor::CenterRight);
        assert_eq!(Anchor::nearest(0.1, 0.9), Anchor::BottomLeft);
        assert_eq!(Anchor::nearest(0.5, 0.9), Anchor::BottomCenter);
        assert_eq!(Anchor::nearest(0.9, 0.9), Anchor::BottomRight);

        let (a, ox, oy) = snap_anchor(4.0, 4.0, 100.0, 40.0, 640.0, 360.0);
        assert_eq!(a, Anchor::TopLeft);
        assert_eq!((ox, oy), (4, 4));
    }

    #[test]
    fn icon_alpha_blinks_below_warn_seconds() {
        assert_eq!(icon_alpha(400, false, 10, 1000), 1.0);
        assert_eq!(icon_alpha(-1, true, 10, 1000), 1.0);
        let a = icon_alpha(60, false, 10, 500);
        assert!(a >= 0.09 && a <= 1.01);
    }

    #[test]
    fn sample_effects_and_pretty_names() {
        let samples = sample_effects(1000);
        assert_eq!(samples.len(), 9);
        assert!(samples.iter().any(|e| e.infinite));
        assert_eq!(pretty_effect_name("minecraft:fire_resistance"), "Fire Resistance");
        assert_eq!(pretty_effect_name("mod:custom_aura"), "Custom Aura");
    }

    #[test]
    fn sprite_name_resolves_minecraft_and_modded() {
        let s1 = eff("minecraft:speed", "Speed", EffectKind::Beneficial, 100, 100, false);
        assert_eq!(s1.sprite_name(), "minecraft:mob_effect/speed");
        let s2 = eff("ars_nouveau:mana_regen", "Mana Regen", EffectKind::Beneficial, 100, 100, false);
        assert_eq!(s2.sprite_name(), "ars_nouveau:mob_effect/mana_regen");
    }

    #[test]
    fn rtl_and_upward_cell_origins() {
        let effects = vec![
            eff("minecraft:speed", "Speed", EffectKind::Beneficial, 600, 600, false),
            eff("minecraft:poison", "Poison", EffectKind::Harmful, 200, 200, false),
        ];
        let mut cfg = EffectGridConfig::default();
        cfg.flow_right_to_left = false;
        cfg.rows_upward = true;
        let lay = compute_layout(&effects, &cfg, 640.0, 360.0).unwrap();
        let (_, y0) = lay.cell_origin(&lay.cells[0], &cfg);
        let (_, y1) = lay.cell_origin(&lay.cells[1], &cfg);
        assert!(y0 > y1, "upward rows should place row 0 below row 1");
    }

    #[test]
    fn set_field_handles_cli_snake_and_camel() {
        let mut cfg = EffectGridConfig::default();
        cfg.set_field("hide_vanilla_hud", "false").unwrap();
        assert!(!cfg.hide_vanilla_hud);
        cfg.set_field("durationStyle", "TEXT_BELOW").unwrap();
        assert_eq!(cfg.duration_style, DurationStyle::TextBelow);
        assert!(cfg.set_field("nope", "1").is_err());
    }

    #[test]
    fn bounds_clamps_to_screen() {
        let effects = vec![eff("minecraft:speed", "Speed", EffectKind::Beneficial, 600, 600, false)];
        let mut cfg = EffectGridConfig::default();
        cfg.offset_x = 9999;
        cfg.offset_y = -9999;
        let lay = compute_layout(&effects, &cfg, 640.0, 360.0).unwrap();
        assert!(lay.bounds.x <= 640.0 - lay.bounds.width + 0.01);
        assert!(lay.bounds.y >= 0.0);
    }
}
