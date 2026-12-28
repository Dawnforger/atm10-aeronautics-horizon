#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules;

    #[test]
    fn config_defaults_match_upstream() {
        assert_eq!(rules::MOD_ID, "apothic_attributes");
        assert!((rules::DEFAULT_KNOWLEDGE_MULTIPLIER - 4.0).abs() < 1e-6);
        assert!((rules::DEFAULT_NEGATIVE_ARMOR_FACTOR - 0.015).abs() < 1e-6);
        assert!(rules::DEFAULT_ENABLE_ATTRIBUTES_GUI);
        assert!(rules::DEFAULT_ENABLE_POTION_TOOLTIPS);
        assert_eq!(rules::DEFAULT_BLOCKED_ATTRIBUTES.len(), 4);
        assert_eq!(rules::ModOp::AddValue.as_str(), "add_value");
        assert_eq!(rules::AttrSentiment::Negative, rules::AttrSentiment::Negative);
        assert_eq!(rules::AttrSentiment::Neutral, rules::AttrSentiment::Neutral);
        let r = rules::crit_roll_from_context(1, 2, 10.0, 0);
        assert!((0.0..1.0).contains(&r));
    }

    #[test]
    fn all_22_attributes_present_and_valid() {
        assert_eq!(rules::ATTRIBUTES.len(), 22);
        for def in rules::ATTRIBUTES {
            assert!(rules::is_valid_id(def.id), "invalid id: {}", def.id);
            assert!(def.id.starts_with("apothic_attributes:"));
            assert!(def.min <= def.default && def.default <= def.max);
            assert!(def.syncable);
            assert_eq!(rules::sanitize_attribute_value(def, f64::NAN), def.min);
            assert_eq!(rules::sanitize_attribute_value(def, def.max + 999.0), def.max);
            assert_eq!(rules::sanitize_attribute_value(def, def.min - 999.0), def.min);
        }
        assert!(rules::find_attribute("crit_chance").is_some());
        assert!(rules::find_attribute("apothic_attributes:elytra_flight").is_some());
        assert!(rules::find_attribute("missing_attr").is_none());
    }

    #[test]
    fn armor_formula_matches_upstream_bytecode() {
        assert!((rules::get_a_value(10.0) - 10.0).abs() < 1e-6);
        assert!((rules::get_a_value(20.0) - 10.0).abs() < 1e-6);
        assert!((rules::get_a_value(40.0) - 20.0).abs() < 1e-6);

        // 10 armor vs <20 dmg: 10 / (10 + 10) = 0.5 reduction multiplier
        assert!((rules::get_armor_damage_reduction(10.0, 10.0, 0.0) - 0.5).abs() < 1e-6);

        // Bypass resistance capped at 0.6
        assert!((rules::get_bypass_resistance(10.0) - 0.2).abs() < 1e-6);
        assert!((rules::get_bypass_resistance(100.0) - 0.6).abs() < 1e-6);

        // Negative armor amplifies damage by 0.015 per point below zero
        let amp = rules::get_damage_after_armor(10.0, 0.0, 0.0, 0.0, 10.0, 0.015);
        assert!((amp - 11.5).abs() < 1e-5);

        // Armor shred + pierce reduced by toughness bypass resistance
        let reduced = rules::get_damage_after_armor(10.0, 20.0, 10.0, 0.5, 4.0, 0.015);
        // bypass_res = 0.2 -> eff_shred = 0.4 -> armor = 12; eff_pierce = 3.2 -> armor = 8.8
        // dmg = 10 * (10 / 18.8)
        let expected = 10.0 * (10.0 / 18.8);
        assert!((reduced - expected).abs() < 1e-4, "got {reduced}, expected {expected}");
    }

    #[test]
    fn protection_formula_matches_upstream_bytecode() {
        assert!((rules::get_prot_damage_reduction(0.0) - 1.0).abs() < 1e-6);
        assert!((rules::get_prot_damage_reduction(16.0) - 0.6).abs() < 1e-6);
        // Capped at 85% reduction (0.15x multiplier)
        assert!((rules::get_prot_damage_reduction(100.0) - 0.15).abs() < 1e-6);

        // Prot shred 50% + prot pierce 2 on 20 prot -> 20*0.5 - 2 = 8 -> 1 - 0.2 = 0.8
        let dmg = rules::get_damage_after_protection(10.0, 20.0, 0.5, 2.0);
        assert!((dmg - 8.0).abs() < 1e-5);
    }

    #[test]
    fn multi_crit_loop_matches_upstream_bytecode() {
        // Single crit at 1.5x
        let mut rolls = [0.0_f32, 0.99].into_iter();
        let (dmg, crits) = rules::apply_apoth_crit(10.0, 0.5, 1.5, || rolls.next().unwrap_or(1.0));
        assert_eq!(crits, 1);
        assert!((dmg - 15.0).abs() < 1e-5);

        // Double crit: 200% crit chance, 2.0x crit damage
        // First crit: +10 * (2.0 - 1.0) = +10 -> 20; next crit_dmg = 1.7
        // Second crit: +10 * (1.7 - 1.0) = +7 -> 27; next crit_dmg = 1.445
        let (dmg2, crits2) = rules::apply_apoth_crit(10.0, 2.0, 2.0, || 0.0);
        assert_eq!(crits2, 3); // rolls 0.0 <= 2.0, <= 1.0, <= 0.0
        assert!((dmg2 - 31.45).abs() < 1e-3);

        // Vanilla crit floor
        assert!((rules::vanilla_crit_multiplier(1.5, 2.2) - 2.2).abs() < 1e-6);
        assert!((rules::vanilla_crit_multiplier(1.8, 1.2) - 1.8).abs() < 1e-6);
    }

    #[test]
    fn life_steal_and_overheal_match_upstream() {
        assert!((rules::life_steal_amount(20.0, 10.0, 0.2) - 2.0).abs() < 1e-6);
        assert_eq!(rules::life_steal_amount(10.0, 10.0, 0.0005), 0.0);

        // Cap is 50% of max health = 10.0
        assert!((rules::overheal_cap(20.0) - 10.0).abs() < 1e-6);
        assert!((rules::overheal_gain(10.0, 10.0, 0.5, 8.0, 20.0) - 2.0).abs() < 1e-6);
        assert_eq!(rules::overheal_gain(10.0, 10.0, 0.5, 10.0, 20.0), 0.0);
    }

    #[test]
    fn dodge_seed_and_roll_are_deterministic() {
        let s1 = rules::compute_dodge_seed(100, 42);
        let s2 = rules::compute_dodge_seed(100, 42);
        assert_eq!(s1, s2);
        let r = rules::dodge_roll_from_seed(s1);
        assert!((0.0..1.0).contains(&r));
        assert!(!rules::is_dodging(0.0, 0.0));
        assert!(rules::is_dodging(1.0, 0.99));
        assert!(!rules::is_dodging(0.25, 0.5));
    }

    #[test]
    fn aux_effects_and_mob_effects() {
        assert_eq!(rules::aux_fire_ticks(3.5), 35);
        assert_eq!(rules::aux_cold_slowness(20.0), (150, 2)); // round(4)=4 -> log2(4)=2
        assert_eq!(rules::aux_cold_slowness(2.0), (30, 0));
        assert!((rules::aux_current_hp_damage(100.0, 0.08) - 8.0).abs() < 1e-5);

        assert!(rules::bleeding_should_tick(80));
        assert!(!rules::bleeding_should_tick(79));
        assert!((rules::bleeding_damage(0) - 1.0).abs() < 1e-6);
        assert!((rules::bleeding_damage(2) - 3.0).abs() < 1e-6);

        assert!((rules::detonation_damage(140, 0) - 10.0).abs() < 1e-5);
        assert!((rules::detonation_damage(140, 1) - 20.0).abs() < 1e-5);

        assert!((rules::sundering_damage_multiplier(0) - 1.2).abs() < 1e-6);
        assert!((rules::sundering_damage_multiplier(1) - 1.4).abs() < 1e-6);

        assert!((rules::knowledge_xp_bonus_modifier(4.0, 0) - 3.0).abs() < 1e-6);
        assert!((rules::knowledge_xp_bonus_modifier(4.0, 1) - 7.0).abs() < 1e-6);
    }

    #[test]
    fn draw_speed_and_scaling_helpers() {
        assert_eq!(rules::draw_speed_duration_delta(1.0, 0), 0);
        assert!(rules::draw_speed_duration_delta(2.0, 0) < 0);
        assert!(rules::draw_speed_duration_delta(0.5, 0) > 0);
        assert!(rules::can_benefit_from_draw_speed("minecraft:bow"));
        assert!(rules::can_benefit_from_draw_speed("minecraft:crossbow"));
        assert!(rules::can_benefit_from_draw_speed("minecraft:trident"));
        assert!(!rules::can_benefit_from_draw_speed("minecraft:diamond_sword"));

        assert_eq!(rules::scale_experience(10, 4.0), 40);
        assert!((rules::scale_break_speed(2.0, 1.5) - 3.0).abs() < 1e-6);
        assert!((rules::scale_healing(4.0, 0.6) - 2.4).abs() < 1e-5);
        assert!((rules::scale_projectile_damage(8.0, 1.25) - 10.0).abs() < 1e-5);
    }

    #[test]
    fn damage_type_classification_and_command_parser() {
        assert!(rules::is_physical_damage_type("minecraft:player_attack"));
        assert!(rules::is_physical_damage_type("apothic_attributes:current_hp_damage"));
        assert!(!rules::is_physical_damage_type("apothic_attributes:fire_damage"));
        assert!(!rules::can_crit_damage_type("apothic_attributes:current_hp_damage"));
        assert!(rules::can_crit_damage_type("minecraft:player_attack"));
        assert!(rules::is_projectile_damage_type("minecraft:arrow"));
        assert!(!rules::is_projectile_damage_type("minecraft:player_attack"));

        let ok = rules::parse_bonus_modifier_args(&["armor_pierce", "add_value", "5.0"]).unwrap();
        assert_eq!(ok.attribute, "apothic_attributes:armor_pierce");
        assert_eq!(ok.slot, "any");
        assert!(rules::parse_bonus_modifier_args(&["a", "bad_op", "1.0"]).is_err());
        assert!(rules::parse_bonus_modifier_args(&["a", "add_value", "NaN"]).is_err());
    }

    #[test]
    fn formatting_helpers() {
        let crit = rules::find_attribute("crit_chance").unwrap();
        assert_eq!(rules::format_attribute_value(crit, 0.05), "5.0%");
        let elytra = rules::find_attribute("elytra_flight").unwrap();
        assert_eq!(rules::format_attribute_value(elytra, 0.0), "disabled");
        assert_eq!(rules::format_attribute_value(elytra, 1.0), "enabled");
        let pierce = rules::find_attribute("armor_pierce").unwrap();
        assert_eq!(rules::format_attribute_value(pierce, 4.5), "4.50");
    }
}
