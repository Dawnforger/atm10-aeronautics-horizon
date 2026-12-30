#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules;

    #[test]
    fn mod_id_and_catalog_valid() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("Bad_ID"));
        assert_eq!(rules::BLOCK_IDS.len(), 3);
        assert_eq!(rules::ITEM_IDS.len(), 22);
        assert_eq!(rules::GLYPHS.len(), 11);
        for id in rules::BLOCK_IDS.iter().chain(rules::ITEM_IDS.iter()) {
            assert!(rules::is_valid_id(id), "invalid id: {id}");
        }
        for g in rules::GLYPHS {
            assert!(rules::is_valid_id(g.id));
            assert!((1..=3).contains(&g.tier));
            assert!(g.mana_cost > 0);
            assert!(!g.schools.is_empty());
        }
    }

    #[test]
    fn experience_gem_values_match_jar() {
        assert_eq!(rules::GREATER_EXPERIENCE_VALUE, 12);
        assert_eq!(rules::GIANT_EXPERIENCE_VALUE, 48);
        assert_eq!(rules::GARGANTUAN_EXPERIENCE_VALUE, 192);
        assert_eq!(rules::experience_gem_value("giant_experience_gem"), Some(48));
        assert_eq!(
            rules::experience_gem_value("ars_technica:gargantuan_experience_gem"),
            Some(192)
        );
        assert_eq!(rules::experience_gem_value("minecraft:emerald"), None);
    }

    #[test]
    fn source_motor_formulas_and_ticks() {
        let mut m = rules::SourceMotorState::new(32, 50);
        assert_eq!(m.speed_rpm, 32);
        assert_eq!(m.stress_units_ratio, 50);
        assert_eq!(m.added_stress_capacity(256.0), 128);
        // abs(32) * 4.0 * 0.5 = 64
        assert_eq!(m.source_cost(4.0), 64);
        assert_eq!(m.generated_speed(), 0); // not fueled yet

        // Clamp bounds
        m.set_speed(999);
        assert_eq!(m.speed_rpm, 256);
        m.set_speed(-999);
        assert_eq!(m.speed_rpm, -256);
        m.set_speed(16);
        m.set_stress_ratio(150);
        assert_eq!(m.stress_units_ratio, 100);

        // Overstressed or zero ratio -> 0 cost
        m.over_stressed = true;
        assert_eq!(m.source_cost(4.0), 0);
        m.over_stressed = false;
        m.set_stress_ratio(0);
        assert_eq!(m.source_cost(4.0), 0);

        // Tiny non-zero cost rounds up to minimum 1
        m.set_speed(1);
        m.set_stress_ratio(1);
        assert_eq!(m.source_cost(0.01), 1);

        // Tick consumption fires on tick 20
        m.set_speed(16);
        m.set_stress_ratio(100); // cost = 64
        for _ in 0..19 {
            let out = m.step_tick(100, 4.0);
            assert_eq!(out.consumed_source, 0);
            assert!(!out.fueled_changed);
        }
        let out = m.step_tick(100, 4.0);
        assert_eq!(out.consumed_source, 64);
        assert!(out.fueled_changed);
        assert!(out.now_fueled);
        assert_eq!(m.generated_speed(), 16);

        // Redstone suppresses output and consumption
        assert!(m.set_powered(true));
        assert_eq!(m.generated_speed(), 0);
        for _ in 0..20 {
            let out = m.step_tick(1000, 4.0);
            assert_eq!(out.consumed_source, 0);
        }
        assert!(m.set_powered(false));
        // Insufficient source unfuels
        for _ in 0..20 {
            m.step_tick(10, 4.0);
        }
        assert!(!m.fueled);
        assert_eq!(m.generated_speed(), 0);
    }

    #[test]
    fn precise_relay_cooldown_and_text() {
        let mut r = rules::PreciseRelayState::default();
        assert_eq!(r.effective_cooldown(), 20);
        assert!((r.animation_speed() - 1.0).abs() < 1e-6);

        assert_eq!(r.adjust_cooldown(5, 5, 600), 25);
        assert_eq!(rules::cooldown_text(r.effective_cooldown()), "1s 5t");
        assert_eq!(r.adjust_cooldown(-100, 5, 600), 5);
        assert_eq!(rules::cooldown_text(5), "5t");
        assert_eq!(r.adjust_cooldown(1000, 5, 600), 600);
        assert_eq!(rules::cooldown_text(600), "30s");
        assert_eq!(rules::cooldown_text(0), "0");
        assert_eq!(rules::cooldown_text(20), "1s");
        assert_eq!(rules::cooldown_text(41), "2s 1t");

        r.custom_cooldown_ticks = 10;
        assert!((r.animation_speed() - 2.0).abs() < 1e-6);
        r.custom_cooldown_ticks = 0;
        assert!((r.animation_speed() - 20.0).abs() < 1e-6);
    }

    #[test]
    fn transmutation_turret_and_obliterate_math() {
        assert_eq!(rules::transmutation_turret_cost(50, 2.0), 100);
        assert_eq!(rules::transmutation_turret_cost(33, 2.0), 66);
        assert_eq!(rules::transmutation_turret_cost(10, 1.5), 15);

        // Fortune 0 -> 1.0
        assert!((rules::obliterate_fortune_multiplier(0, 0.15) - 1.0).abs() < 1e-6);
        // Fortune 1 -> 1 + 2 * 0.15 * 0.5 = 1.15
        assert!((rules::obliterate_fortune_multiplier(1, 0.15) - 1.15).abs() < 1e-6);
        // Fortune 2 -> 1 + 2 * 0.15 * 0.75 = 1.225
        assert!((rules::obliterate_fortune_multiplier(2, 0.15) - 1.225).abs() < 1e-6);
        // Fortune 3 -> 1 + 2 * 0.15 * 0.875 = 1.2625
        assert!((rules::obliterate_fortune_multiplier(3, 0.15) - 1.2625).abs() < 1e-5);
        assert!(rules::is_obliterate_chance_capped(1.0));
        assert!(rules::is_obliterate_chance_capped(1.2));
        assert!(!rules::is_obliterate_chance_capped(0.99));
    }

    #[test]
    fn armor_sets_and_mechanical_damage_mitigation() {
        assert_eq!(rules::armor_tier_of("artificer_cap"), Some(rules::ArmorTier::Light));
        assert_eq!(rules::armor_tier_of("ars_technica:technomancer_helmet"), Some(rules::ArmorTier::Medium));
        assert_eq!(rules::armor_tier_of("machinaguard_chestplate"), Some(rules::ArmorTier::Heavy));
        assert_eq!(rules::armor_tier_of("minecraft:iron_helmet"), None);
        assert!(rules::is_technica_armor("technomancer_boots"));
        assert!(rules::is_full_set_worn(4));
        assert!(!rules::is_full_set_worn(3));
        assert_eq!(rules::armor_max_mana_bonus(4), 400);
        assert_eq!(rules::armor_mana_regen_bonus(4), 16);

        // Manipulation discount: ceil(0.2 * (80 + 10)) = ceil(18.0) = 18
        assert_eq!(rules::manipulation_mana_discount(&[(80, true), (150, false), (10, true)]), 18);
        // ceil(0.2 * 12) = ceil(2.4) = 3
        assert_eq!(rules::manipulation_mana_discount(&[(12, true)]), 3);

        // Mechanical damage sources
        for dmg in [
            "create:crush",
            "create:cuckoo_surprise",
            "create:drill",
            "create:roller",
            "create:saw",
            "create:run_over",
        ] {
            assert!(rules::is_mechanical_damage(dmg), "expected mechanical: {dmg}");
        }
        assert!(!rules::is_mechanical_damage("minecraft:fall"));

        // 0 pieces -> no change
        let r0 = rules::mechanical_damage_mitigation(0, 10.0);
        assert!((r0.final_damage - 10.0).abs() < 1e-6);
        assert_eq!(r0.mana_restored, 0.0);

        // 2 pieces -> 20% reduction, amp 1
        let r2 = rules::mechanical_damage_mitigation(2, 10.0);
        assert!((r2.final_damage - 8.0).abs() < 1e-6);
        assert_eq!(r2.mana_restored, 0.0);
        assert_eq!(r2.mana_regen_duration_ticks, 200);
        assert_eq!(r2.mana_regen_amplifier, 1);

        // 4 pieces -> 80% reduction, 5x mana restored, amp 2
        let r4 = rules::mechanical_damage_mitigation(4, 10.0);
        assert!((r4.final_damage - 2.0).abs() < 1e-5);
        assert!((r4.mana_restored - 50.0).abs() < 1e-5);
        assert_eq!(r4.mana_regen_duration_ticks, 200);
        assert_eq!(r4.mana_regen_amplifier, 2);
    }

    #[test]
    fn press_modes_and_fusion_types() {
        assert_eq!(rules::PressMode::ALL.len(), 5);
        assert_eq!(rules::PressMode::SuperheatedCompacting.id(), "superheated_compacting");
        assert_eq!(rules::FusionType::from_augments(false, false), rules::FusionType::Regular);
        assert_eq!(rules::FusionType::from_augments(false, true), rules::FusionType::Heated);
        assert_eq!(rules::FusionType::from_augments(true, true), rules::FusionType::Super);
        assert_eq!(rules::FusionType::from_augments(true, false), rules::FusionType::Super);
    }

    #[test]
    fn glyph_lookup_and_command_formatters() {
        assert_eq!(rules::find_glyph("glyph_obliterate").unwrap().tier, 3);
        assert_eq!(rules::find_glyph("ars_technica:glyph_superheat").unwrap().mana_cost, 150);
        assert!(rules::is_glyph("glyph_whirl"));
        assert!(!rules::is_glyph("glyph_missing"));

        assert!(rules::format_glyphs_summary().contains("glyph_press"));
        assert!(rules::format_armor_summary().contains("Machinaguard"));
        assert!(rules::format_motor_calc(32, 50).contains("128 SU"));
        assert!(rules::format_obliterate_calc(3).contains("1.263x"));
        assert!(rules::format_damage_calc(4, 10.0).contains("final=2.00"));
        assert_eq!(
            rules::find_glyph("glyph_obliterate").unwrap().schools,
            &["manipulation"]
        );
        assert_eq!(
            rules::armor_stats_of("artificer_cap").unwrap().toughness,
            1.0
        );
        assert_eq!(
            rules::armor_stats_of("technomancer_helmet").unwrap().toughness,
            2.0
        );
        assert_eq!(
            rules::armor_stats_of("machinaguard_helmet").unwrap().toughness,
            4.0
        );
    }

    #[test]
    fn tooltips_and_item_info_cover_all_36_entries() {
        let mut count = 0usize;
        for id in rules::BLOCK_IDS
            .iter()
            .chain(rules::ITEM_IDS.iter())
            .copied()
            .chain(rules::GLYPHS.iter().map(|g| g.id))
        {
            let lines = rules::tooltip_lines(id);
            assert!(!lines.is_empty(), "expected tooltip for {id}");
            let info = rules::format_item_info(&format!("ars_technica:{id}"));
            assert!(info.starts_with(&format!("ars_technica:{id}:")), "bad info: {info}");
            count += 1;
        }
        assert_eq!(count, 36);
        assert!(rules::format_item_info("ars_technica:nope").contains("Unknown ars_technica id"));
        assert_eq!(rules::SIMPLE_DUNGEON_LOOT_TABLE, "minecraft:chests/simple_dungeon");
        assert_eq!(rules::POCKET_FACTORY_ITEM_ID, "ars_technica:pocket_factory");
        assert_eq!(rules::tooltip_lines("pocket_factory").len(), 2);
        assert!(rules::tooltip_lines("giant_experience_gem")[0].contains("+48"));
        assert!(rules::tooltip_lines("gargantuan_experience_gem")[0].contains("+192"));
    }
}
