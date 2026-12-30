#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{self, ArmorTier, SolarPanelBattery, SolarPanelLevel, SolargenCommand};

    #[test]
    fn mod_id_and_all_identifiers_valid() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("SolarGeneration"));
        for item in rules::COMPONENT_ITEMS {
            assert!(rules::is_valid_id(item), "invalid component id: {item}");
        }
        for tier in SolarPanelLevel::ALL {
            assert!(rules::is_valid_id(tier.panel_id()));
            assert!(rules::is_valid_id(tier.helmet_id()));
            assert!(rules::is_valid_id(tier.core_id()));
            assert_eq!(SolarPanelLevel::from_panel_id(tier.panel_id()), Some(tier));
            assert_eq!(SolarPanelLevel::from_helmet_id(tier.helmet_id()), Some(tier));
            assert_eq!(SolarPanelLevel::from_energy_item_id(tier.panel_id()), Some(tier));
            assert_eq!(SolarPanelLevel::from_energy_item_id(tier.helmet_id()), Some(tier));
            assert_eq!(SolarPanelLevel::from_tier_name(tier.tier_name()), Some(tier));
        }
        assert_eq!(SolarPanelLevel::from_panel_id("solargeneration:missing"), None);
        assert_eq!(SolarPanelLevel::from_energy_item_id("solargeneration:lapis_shard"), None);
    }

    #[test]
    fn tier_progression_matches_java_exact() {
        let expected = [
            (SolarPanelLevel::Leadstone, 1, 2, 1_000, ArmorTier::Iron),
            (SolarPanelLevel::Hardened, 8, 16, 8_000, ArmorTier::Iron),
            (SolarPanelLevel::Redstone, 64, 128, 64_000, ArmorTier::Diamond),
            (SolarPanelLevel::Signalum, 512, 1_024, 512_000, ArmorTier::Diamond),
            (SolarPanelLevel::Resonant, 4_096, 8_192, 4_096_000, ArmorTier::Diamond),
            (SolarPanelLevel::Advanced, 32_768, 65_536, 32_768_000, ArmorTier::Diamond),
            (SolarPanelLevel::Ultimate, 262_144, 524_288, 262_144_000, ArmorTier::Netherite),
        ];
        for (tier, generation, transfer, cap, armor) in expected {
            assert_eq!(tier.energy_generation(), generation, "{tier:?} gen");
            assert_eq!(tier.max_transfer(), transfer, "{tier:?} transfer");
            assert_eq!(tier.capacity(), cap, "{tier:?} cap");
            assert_eq!(tier.armor_tier(), armor, "{tier:?} armor");
            assert!(cap <= i32::MAX as u32, "{tier:?} cap must fit in i32 NBT");
        }
    }

    #[test]
    fn sun_angle_noon_and_midnight() {
        let noon = rules::sun_angle_from_day_time(6_000);
        assert!(noon.abs() < 1e-4, "noon angle should be ~0, got {noon}");
        let midnight = rules::sun_angle_from_day_time(18_000);
        assert!(
            (midnight - core::f32::consts::PI).abs() < 1e-4,
            "midnight angle should be ~PI, got {midnight}"
        );
        // Wraps cleanly over multiple days
        let noon_day5 = rules::sun_angle_from_day_time(6_000 + 24_000 * 5);
        assert!((noon - noon_day5).abs() < 1e-4);
    }

    #[test]
    fn sun_intensity_rules_and_leadstone_quirk() {
        // Blocked from sky -> 0 regardless of time/tier
        assert_eq!(rules::compute_sun_intensity(false, 0.0, SolarPanelLevel::Ultimate, false, false), 0.0);

        // Noon (angle 0): full 1.0 for every tier
        for tier in SolarPanelLevel::ALL {
            assert_eq!(rules::compute_sun_intensity(true, 0.0, tier, false, false), 1.0);
        }

        // Midnight (angle PI): 0.0 for every tier including Leadstone
        for tier in SolarPanelLevel::ALL {
            assert_eq!(rules::compute_sun_intensity(true, core::f32::consts::PI, tier, false, false), 0.0);
        }

        // Low sun angle where 1.5 * cos(angle/1.2) is between 0 and 1
        let dusk_angle = 1.35_f32;
        let expected_hardened = (1.5_f32 * (dusk_angle / 1.2_f32).cos()).clamp(0.0, 1.0);
        assert!(expected_hardened > 0.0 && expected_hardened < 1.0);
        let got_hardened = rules::compute_sun_intensity(true, dusk_angle, SolarPanelLevel::Hardened, false, false);
        assert!((got_hardened - expected_hardened).abs() < 1e-6);

        // Leadstone snaps any positive daytime sun intensity to 1.0 before weather multipliers
        assert_eq!(rules::compute_sun_intensity(true, dusk_angle, SolarPanelLevel::Leadstone, false, false), 1.0);

        // Rain (* 0.4), thunder (* 0.2), both (* 0.08)
        let rain = rules::compute_sun_intensity(true, 0.0, SolarPanelLevel::Resonant, true, false);
        assert!((rain - 0.4).abs() < 1e-6);
        let thunder_only = rules::compute_sun_intensity(true, 0.0, SolarPanelLevel::Resonant, false, true);
        assert!((thunder_only - 0.2).abs() < 1e-6);
        let storm = rules::compute_sun_intensity(true, 0.0, SolarPanelLevel::Resonant, true, true);
        assert!((storm - 0.08).abs() < 1e-6);

        // Leadstone at dusk in rain produces (int)(1 * 0.4) = 0 FE/t
        assert_eq!(rules::current_energy_produced(SolarPanelLevel::Leadstone, true, 6_000, true, false), 0);
        // Ultimate at noon clear = 262_144; in rain = (int)(262144 * 0.4) = 104_857
        assert_eq!(rules::current_energy_produced(SolarPanelLevel::Ultimate, true, 6_000, false, false), 262_144);
        assert_eq!(rules::current_energy_produced(SolarPanelLevel::Ultimate, true, 6_000, true, false), 104_857);
        assert_eq!(rules::current_energy_produced(SolarPanelLevel::Ultimate, true, 6_000, true, true), 20_971);
    }

    #[test]
    fn battery_state_machine() {
        let mut b = SolarPanelBattery::for_level(SolarPanelLevel::Hardened);
        assert!(!b.can_receive());
        assert!(b.can_extract());
        assert_eq!(b.energy(), 0);
        assert_eq!(b.capacity(), 8_000);
        assert_eq!(b.max_transfer(), 16);
        assert_eq!(b.percent(), 0);
        assert!(!b.is_full());

        b.generate_power(100);
        assert_eq!(b.energy(), 100);
        assert_eq!(b.displayed_production(8), 8);

        // Extract clamped by max_transfer (16)
        assert_eq!(b.extract(50), 16);
        assert_eq!(b.energy(), 84);

        // Consume clamped at 0
        b.consume_power(999);
        assert_eq!(b.energy(), 0);

        // Generate clamped at capacity
        b.generate_power(99_999);
        assert_eq!(b.energy(), 8_000);
        assert!(b.is_full());
        assert_eq!(b.percent(), 100);
        assert_eq!(b.displayed_production(8), 0);

        // Set clamped
        b.set_energy(u32::MAX);
        assert_eq!(b.energy(), 8_000);
    }

    #[test]
    fn item_bar_width_and_color_bounds() {
        assert_eq!(rules::item_bar_width(0, 1_000), 0);
        assert_eq!(rules::item_bar_width(500, 0), 0);
        assert_eq!(rules::item_bar_width(1, 1_000), 1);
        assert_eq!(rules::item_bar_width(500, 1_000), 7);
        assert_eq!(rules::item_bar_width(1_000, 1_000), 13);
        assert_eq!(rules::item_bar_width(9_999, 1_000), 13);

        assert_eq!(rules::item_bar_color(0, 1_000), 0xFF0000);
        assert_eq!(rules::item_bar_color(500, 1_000), 0xFFFF00);
        assert_eq!(rules::item_bar_color(1_000, 1_000), 0x00FF00);
    }

    #[test]
    fn tooltip_and_status_formatting() {
        let collapsed_empty = rules::tooltip_lines(SolarPanelLevel::Leadstone, 0, false, false);
        assert_eq!(collapsed_empty.len(), 1);
        assert!(collapsed_empty[0].0.contains("Shift"));

        let collapsed_charged = rules::tooltip_lines(SolarPanelLevel::Leadstone, 250, false, false);
        assert_eq!(collapsed_charged.len(), 2);
        assert!(collapsed_charged[0].0.contains("Ctrl"));

        let expanded = rules::tooltip_lines(SolarPanelLevel::Redstone, 12_345, true, true);
        assert_eq!(expanded.len(), 4);
        assert!(expanded[0].0.contains("12345 FE"));
        assert!(expanded[1].0.contains("64 FE/t"));
        assert!(expanded[2].0.contains("128 FE/t"));
        assert!(expanded[3].0.contains("64000 FE"));

        let status = rules::format_panel_status(SolarPanelLevel::Hardened, 4_000, 8);
        assert!(status.contains("Hardened Solar Panel"));
        assert!(status.contains("50%"));
        assert!(status.contains("4000/8000 FE"));
        assert!(status.contains("8 FE/t"));
    }

    #[test]
    fn helmet_slot_order_and_transfer() {
        let slots = rules::helmet_charge_slots();
        assert_eq!(&slots[..3], &[100, 101, 102]);
        assert_eq!(slots.len(), 39);
        assert!(!slots.contains(&rules::HEAD_ARMOR_SLOT));
        assert_eq!(rules::helmet_transfer_step(500, 128, 300), 128);
        assert_eq!(rules::helmet_transfer_step(50, 128, 300), 50);
        assert_eq!(rules::helmet_transfer_step(500, 128, 40), 40);
    }

    #[test]
    fn solar_panel_shapes_normalized() {
        let boxes = rules::solar_panel_shapes();
        assert_eq!(boxes.len(), 7);
        for b in boxes {
            assert!(b[0] < b[3] && b[1] < b[4] && b[2] < b[5], "degenerate box: {b:?}");
            assert!(b.iter().all(|&v| (0.0..=1.0).contains(&v)), "out of bounds box: {b:?}");
        }
        // Top panel ends at y = 12/16 = 0.75
        assert!((boxes[6][4] - 0.75).abs() < 1e-9);
    }

    #[test]
    fn command_parser() {
        assert_eq!(rules::parse_command("solargen"), Some(SolargenCommand::Info));
        assert_eq!(rules::parse_command("/solargen info"), Some(SolargenCommand::Info));
        assert_eq!(rules::parse_command("solargeneration stats"), Some(SolargenCommand::Stats));
        assert_eq!(rules::parse_command("/solargen sun"), Some(SolargenCommand::Sun));
        assert_eq!(rules::parse_command("solargen panel 10 64 -5"), Some(SolargenCommand::Panel([10, 64, -5])));
        assert_eq!(rules::parse_command("solargen panel nope 1 2"), None);
        assert_eq!(rules::parse_command("solargen unknown"), None);
        assert_eq!(rules::parse_command("other cmd"), None);
        assert_eq!(rules::parse_command("solargen panel -12 100 -34"), Some(SolargenCommand::Panel([-12, 100, -34])));
        assert_eq!(rules::parse_command("solargen panel 1 2"), None);
    }

    #[test]
    fn sun_angle_symmetry_and_dawn_dusk() {
        // Sunrise (0) and sunset (12000) should have symmetric intensity
        let dawn = rules::sun_angle_from_day_time(0);
        let dusk = rules::sun_angle_from_day_time(12_000);
        let i_dawn = rules::compute_sun_intensity(true, dawn, SolarPanelLevel::Hardened, false, false);
        let i_dusk = rules::compute_sun_intensity(true, dusk, SolarPanelLevel::Hardened, false, false);
        assert!((i_dawn - i_dusk).abs() < 1e-4, "dawn={i_dawn} vs dusk={i_dusk}");
        assert!(i_dawn > 0.0);
        // Leadstone snaps dawn/dusk positive angle to 1.0
        assert_eq!(rules::compute_sun_intensity(true, dawn, SolarPanelLevel::Leadstone, false, false), 1.0);
        assert_eq!(rules::compute_sun_intensity(true, dusk, SolarPanelLevel::Leadstone, false, false), 1.0);
        // Negative day_time wraps cleanly
        let noon_neg = rules::sun_angle_from_day_time(6_000 - 24_000 * 3);
        assert!(noon_neg.abs() < 1e-4, "negative wrapped noon={noon_neg}");
    }

    #[test]
    fn item_bar_color_gradient_and_clamping() {
        assert_eq!(rules::item_bar_color(0, 0), 0xFF0000);
        assert_eq!(rules::item_bar_color(250, 1_000), 0xFF8000);
        assert_eq!(rules::item_bar_color(750, 1_000), 0x80FF00);
        assert_eq!(rules::item_bar_color(5_000, 1_000), 0x00FF00);
    }

    #[test]
    fn format_panel_status_full_shows_zero_generation() {
        let status = rules::format_panel_status(SolarPanelLevel::Ultimate, 999_999_999, 262_144);
        assert!(status.contains("Ultimate Solar Panel"));
        assert!(status.contains("100%"));
        assert!(status.contains("262144000/262144000 FE"));
        assert!(status.contains("Generation: 0 FE/t"));
        assert!(status.contains("Transfer: 524288 FE/t"));
    }

    #[test]
    fn all_display_names_and_armor_templates_match_tiers() {
        for tier in SolarPanelLevel::ALL {
            assert!(tier.display_name().ends_with("Solar Panel"));
            assert!(tier.armor_tier().helmet_template().starts_with("minecraft:"));
            assert!(tier.armor_tier().equip_sound().starts_with("minecraft:item.armor.equip_"));
            assert_eq!(tier.max_transfer(), tier.energy_generation() * 2);
            assert_eq!(tier.capacity(), tier.energy_generation() * 1_000);
        }
    }

    #[test]
    fn helmet_transfer_step_edge_cases() {
        assert_eq!(rules::helmet_transfer_step(0, 524_288, 1_000), 0);
        assert_eq!(rules::helmet_transfer_step(1_000, 0, 1_000), 0);
        assert_eq!(rules::helmet_transfer_step(1_000, 524_288, 0), 0);
        assert_eq!(rules::helmet_transfer_step(200, 50, 100), 50);
    }
}
