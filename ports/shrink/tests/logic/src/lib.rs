#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn valid_identifiers() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(SHRINKING_DEVICE_ID));
        assert!(is_valid_id(SHRINK_BOTTLE_ID));
        assert!(is_valid_id(SCALE_MODIFIER_ID));
        assert!(is_valid_id(COMPONENT_SCALE));
        assert!(is_valid_id(COMPONENT_ENTITY_NAME));
        assert!(is_valid_id(COMPONENT_ENERGY));
        assert_eq!(COMPONENT_SCALE, "shrink:scale");
        assert_eq!(COMPONENT_ENTITY_NAME, "shrink:entity_name");
        assert_eq!(
            SCALE_MODIFIER_ID,
            "shrink:e4388c41-4cf8-4631-98b4-b26eeaedcbdc"
        );
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Shrink:Bad"));
        assert!(!is_valid_id("bad space"));
    }

    #[test]
    fn config_defaults_match_upstream() {
        let cfg = ShrinkConfig::default();
        assert_eq!(cfg.shrinking_device_capacity, 100_000);
        assert_eq!(cfg.shrinking_device_cost, 100);
        assert_eq!(cfg.max_size, 10.0);
        assert_eq!(cfg.min_size, -1.0);
    }

    #[test]
    fn scale_clamping_and_stepping() {
        let cfg = ShrinkConfig::default();
        assert_eq!(cfg.clamp_scale(-5.0), -1.0);
        assert_eq!(cfg.clamp_scale(42.0), 10.0);
        assert_eq!(cfg.clamp_scale(f64::NAN), 0.0);
        assert_eq!(cfg.clamp_scale(f64::INFINITY), 0.0);

        // No float drift on repeated 0.1 steps
        let mut s = 0.0;
        for _ in 0..3 {
            s = cfg.step_scale(s, true, false);
        }
        assert_eq!(s, 0.3);
        assert_eq!(format_scale(s), "0.30");

        let mut down = 0.0;
        for _ in 0..5 {
            down = cfg.step_scale(down, false, false);
        }
        assert_eq!(down, -0.5);
        assert_eq!(format_scale(down), "-0.50");

        assert_eq!(cfg.step_scale(-0.5, false, true), -1.0);
        assert_eq!(cfg.step_scale(9.5, true, true), 10.0);
        assert_eq!(cfg.step_scale(0.1, false, false), 0.0);
        assert_eq!(format_scale(-0.0), "0.00");
    }

    #[test]
    fn effective_scale_clamps_to_minecraft_bounds() {
        assert_eq!(effective_scale(1.0, 0.0), 1.0);
        assert_eq!(effective_scale(1.0, -0.5), 0.5);
        assert_eq!(effective_scale(1.0, -1.0), 0.0625);
        assert_eq!(effective_scale(1.0, 20.0), 16.0);
        assert_eq!(effective_scale(f64::NAN, 1.0), 1.0);
    }

    #[test]
    fn energy_and_bar_math() {
        let cfg = ShrinkConfig::default();
        assert!(cfg.has_power(true, 0));
        assert!(!cfg.has_power(false, 0));
        assert!(!cfg.has_power(false, 99));
        assert!(cfg.has_power(false, 100));
        assert!(cfg.has_power(false, 100_000));

        assert_eq!(cfg.consume_power(true, 500), 500);
        assert_eq!(cfg.consume_power(false, 500), 400);
        assert_eq!(cfg.consume_power(false, 50), 0);
        assert_eq!(cfg.clamp_energy(999_999), 100_000);
        assert_eq!(cfg.clamp_energy(-10), 0);

        assert!(!bar_visible(100_000, 100_000));
        assert!(bar_visible(99_999, 100_000));
        assert!(bar_visible(0, 100_000));
        assert!(!bar_visible(0, 0));

        assert_eq!(bar_width(0, 100_000), 0);
        assert_eq!(bar_width(50_000, 100_000), 6);
        assert_eq!(bar_width(100_000, 100_000), 13);
        assert_eq!(bar_width(200_000, 100_000), 13);
        assert_eq!(bar_width(-5, 100_000), 0);

        assert_eq!(bar_color(10_000, 100_000), BAR_COLOR_LOW);
        assert_eq!(bar_color(50_000, 100_000), BAR_COLOR_HIGH);
        assert_eq!(format_energy_tooltip(25_000, 100_000), "25000 / 100000 RF");
        assert_eq!(format_energy_tooltip(-5, 100_000), "0 / 100000 RF");
    }

    #[test]
    fn self_use_state_machine() {
        assert_eq!(
            decide_self_use(false, false, false, true),
            SelfUseAction::MissingAttribute
        );
        assert_eq!(
            decide_self_use(false, true, true, true),
            SelfUseAction::MissingAttribute
        );
        assert_eq!(
            decide_self_use(true, false, true, false),
            SelfUseAction::NotEnoughPower
        );
        assert_eq!(
            decide_self_use(true, false, true, true),
            SelfUseAction::ApplyShrink
        );
        assert_eq!(
            decide_self_use(true, true, true, true),
            SelfUseAction::RemoveShrink
        );
        assert_eq!(
            decide_self_use(true, false, false, false),
            SelfUseAction::OpenMenu
        );
        assert_eq!(
            decide_self_use(true, true, false, true),
            SelfUseAction::AlreadyShrunk
        );
    }

    #[test]
    fn entity_device_and_capture_rules() {
        assert_eq!(
            decide_entity_device(false, false, true),
            EntityDeviceAction::Ignore
        );
        assert_eq!(
            decide_entity_device(true, false, false),
            EntityDeviceAction::Ignore
        );
        assert_eq!(
            decide_entity_device(true, false, true),
            EntityDeviceAction::ApplyShrink
        );
        assert_eq!(
            decide_entity_device(true, true, true),
            EntityDeviceAction::RemoveShrink
        );

        assert!(can_capture_entity(false, true, true, false));
        assert!(!can_capture_entity(true, true, true, false));
        assert!(!can_capture_entity(false, false, true, false));
        assert!(!can_capture_entity(false, true, false, false));
        assert!(!can_capture_entity(false, true, true, true));
    }

    #[test]
    fn ignored_entity_tags_match_upstream() {
        for k in [
            "Pos",
            "SleepingX",
            "SleepingY",
            "SleepingZ",
            "Passengers",
            "leash",
            "Motion",
            "Rotation",
            "FallDistance",
            "Fire",
            "Air",
        ] {
            assert!(is_ignored_entity_tag(k), "expected {k} to be ignored");
        }
        assert!(!is_ignored_entity_tag("id"));
        assert!(!is_ignored_entity_tag("Health"));
        assert!(!is_ignored_entity_tag("CustomName"));
    }

    #[test]
    fn bottle_tooltip_formatting() {
        assert_eq!(
            format_bottle_tooltip(None, None),
            "Right-click on a shrunken entity with a glass bottle to capture"
        );
        assert_eq!(format_bottle_tooltip(Some("Pig"), None), "Contains : Pig");
        assert_eq!(
            format_bottle_tooltip(Some("Pig"), Some("")),
            "Contains : Pig"
        );
        // Matches upstream ItemShrinkBottle.appendHoverText arg order: (customName, entityName)
        assert_eq!(
            format_bottle_tooltip(Some("Pig"), Some("Wilbur")),
            "Contains : Wilbur (Pig)"
        );
    }

    #[test]
    fn gui_buttons_hit_test_and_apply() {
        let cfg = ShrinkConfig::default();
        let center = |r: [f32; 4]| (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
        for (rect, expected_btn) in [
            (BTN_RECT_INC_SMALL, BTN_INC_SMALL),
            (BTN_RECT_DEC_SMALL, BTN_DEC_SMALL),
            (BTN_RECT_INC_LARGE, BTN_INC_LARGE),
            (BTN_RECT_DEC_LARGE, BTN_DEC_LARGE),
            (BTN_RECT_RESET, BTN_RESET),
        ] {
            let (cx, cy) = center(rect);
            assert_eq!(hit_test_button(cx, cy), Some(expected_btn));
            assert!(button_tooltip(cx, cy).is_some());
        }
        assert_eq!(hit_test_button(0.0, 0.0), None);
        assert_eq!(button_tooltip(0.0, 0.0), None);

        assert_eq!(apply_button(0.0, BTN_INC_SMALL, cfg), Some(0.1));
        assert_eq!(apply_button(0.0, BTN_DEC_SMALL, cfg), Some(-0.1));
        assert_eq!(apply_button(0.0, BTN_INC_LARGE, cfg), Some(1.0));
        assert_eq!(apply_button(0.0, BTN_DEC_LARGE, cfg), Some(-1.0));
        assert_eq!(apply_button(3.5, BTN_RESET, cfg), Some(0.0));
        assert_eq!(apply_button(0.0, 99, cfg), None);
    }

    #[test]
    fn menu_extra_roundtrip() {
        let bytes = encode_menu_extra(-0.75, 42_500);
        assert_eq!(bytes.len(), 16);
        assert_eq!(decode_menu_extra(&bytes), Some((-0.75, 42_500)));
        assert_eq!(decode_menu_extra(&[0, 1, 2]), None);
    }

    #[test]
    fn bar_color_boundary_and_energy_tooltip_clamp() {
        assert_eq!(bar_color(24_999, 100_000), BAR_COLOR_LOW);
        assert_eq!(bar_color(25_000, 100_000), BAR_COLOR_HIGH);
        assert_eq!(bar_color(0, 0), BAR_COLOR_LOW);
        assert_eq!(bar_width(0, 0), 0);
        assert_eq!(bar_width(99_999, 100_000), 12);
        assert_eq!(format_energy_tooltip(100, -5), "100 / 0 RF");
    }

    #[test]
    fn scale_step_and_format_edge_cases() {
        let cfg = ShrinkConfig::default();
        assert_eq!(cfg.clamp_scale(f64::NEG_INFINITY), 0.0);
        assert_eq!(format_scale(f64::NAN), "0.00");
        assert_eq!(format_scale(f64::INFINITY), "0.00");
        assert_eq!(cfg.step_scale(10.0, true, false), 10.0);
        assert_eq!(cfg.step_scale(-1.0, false, false), -1.0);
        assert_eq!(cfg.consume_power(true, 0), 0);
        assert_eq!(cfg.consume_power(false, 100), 0);
        assert_eq!(effective_scale(1.0, -0.95), 0.0625);
        assert_eq!(effective_scale(1.0, 15.0), 16.0);
    }
}
