#[path = "../../../mod/src/rules.rs"]
pub mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    fn approx(a: f64, b: f64, eps: f64) {
        assert!(
            (a - b).abs() <= eps,
            "expected {a} ≈ {b} (diff {}, eps {eps})",
            (a - b).abs()
        );
    }

    #[test]
    fn validates_resource_ids() {
        assert!(is_valid_id("relics"));
        assert!(is_valid_id("relics:leafy_mantle"));
        assert!(is_valid_id("relics:ring_of_the_seven_deadly_sins"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Relics:Bad"));
        assert!(!is_valid_id("relics/bad"));
    }

    #[test]
    fn catalog_has_exact_upstream_counts() {
        assert_eq!(RELICS.len(), 20);
        assert_eq!(MISC_ITEMS.len(), 5);
        assert_eq!(MobEffectKind::ALL.len(), 10);
        // Ensure every relic id is unique and valid
        let mut seen = std::collections::BTreeSet::new();
        for r in RELICS {
            assert!(is_valid_id(&r.item_id()), "invalid id: {}", r.item_id());
            assert!(seen.insert(r.id), "duplicate relic id: {}", r.id);
            assert!(!r.abilities.is_empty(), "relic {} has no abilities", r.id);
            assert!(!r.loot_pools.is_empty(), "relic {} has no loot pools", r.id);
            assert!(r.max_level() > 0, "relic {} has zero max level", r.id);
        }
    }

    #[test]
    fn finds_relic_by_short_and_full_id() {
        let a = find_relic("leafy_mantle").unwrap();
        let b = find_relic("relics:leafy_mantle").unwrap();
        assert_eq!(a.id, b.id);
        assert_eq!(a.slot, RelicSlot::Back);
        assert!(find_relic("relics:nonexistent").is_none());
    }

    #[test]
    fn scaling_models_match_upstream_formulas() {
        approx(ScalingModel::Additive.evaluate(10.0, 2.5, 4), 20.0, 1e-9);
        approx(ScalingModel::MultiplicativeBase.evaluate(10.0, 0.25, 4), 20.0, 1e-9);
        approx(ScalingModel::Exponential.evaluate(10.0, 0.1, 3), 13.31, 1e-9);
        approx(ScalingModel::Logarithmic.evaluate(1.0, 2.0, 0), 1.0, 1e-9);
        approx(
            ScalingModel::Logarithmic.evaluate(1.0, 2.0, 9),
            1.0 + 10.0_f64.ln() * 2.0,
            1e-9,
        );
        approx(ScalingModel::Radical.evaluate(5.0, 3.0, 9), 14.0, 1e-9);
        approx(
            ScalingModel::ExponentialDecay.evaluate(2.0, 10.0, 5),
            2.0 + (1.0 - (-5.0_f64).exp()) * 10.0,
            1e-9,
        );
        approx(
            ScalingModel::ExponentialSaturation.evaluate(2.0, 0.5, 4),
            2.0 + 0.5 * (1.0 - (-2.0_f64).exp()),
            1e-9,
        );
    }

    #[test]
    fn scaling_model_inverse_roundtrips() {
        for model in [
            ScalingModel::Additive,
            ScalingModel::ExponentialDecay,
            ScalingModel::Exponential,
            ScalingModel::Logarithmic,
            ScalingModel::MultiplicativeBase,
            ScalingModel::Radical,
        ] {
            let base = 2.0;
            let target = 12.0;
            let level = 10;
            let m = model.calculate_modifier(base, target, level);
            let evaluated = model.evaluate(base, m, level);
            approx(evaluated, target, 1e-6);
            assert_eq!(model.calculate_modifier(base, target, 0), 0.0);
        }
    }

    #[test]
    fn leveling_xp_curve_matches_leveling_data_bytecode() {
        let spec = find_relic("leafy_mantle").unwrap();
        // Level 0->1: 100; 1->2: 200; 2->3: 300; cumulative: 0, 100, 300, 600
        assert_eq!(spec.total_xp_for_level(0), 0);
        assert_eq!(spec.total_xp_for_level(1), 100);
        assert_eq!(spec.total_xp_for_level(2), 300);
        assert_eq!(spec.total_xp_for_level(3), 600);
        assert_eq!(spec.xp_for_next_level(0), 100);
        assert_eq!(spec.xp_for_next_level(1), 200);
        assert_eq!(spec.xp_for_next_level(2), 300);
    }

    #[test]
    fn relic_state_levels_up_and_caps_at_max() {
        let spec = find_relic("springy_boot").unwrap();
        assert_eq!(spec.max_level(), 10);
        let mut st = RelicState::new_rolled(spec, 123);
        let gained = st.add_experience(spec, 300);
        assert_eq!(gained, 2);
        assert_eq!(st.level, 2);
        assert_eq!(st.points, 2);
        assert_eq!(st.experience, 0);

        // Overflow past max level caps cleanly
        let _ = st.add_experience(spec, 1_000_000);
        assert_eq!(st.level, spec.max_level());
        assert_eq!(st.experience, 0);
        assert_eq!(st.rank(spec), spec.max_rank);
        assert_eq!(st.xp_progress(spec), 1.0);
    }

    #[test]
    fn ability_upgrade_and_reset_refund_points() {
        let spec = find_relic("leafy_mantle").unwrap();
        let mut st = RelicState::new_rolled(spec, 77);
        st.set_level(spec, 4);
        assert_eq!(st.points, 4);
        assert!(st.upgrade_ability(spec, "camouflage"));
        assert!(st.upgrade_ability(spec, "camouflage"));
        assert!(st.upgrade_ability(spec, "revival"));
        assert_eq!(st.points, 1);
        assert!(!st.upgrade_ability(spec, "nonexistent"));

        let refunded = st.reset_abilities();
        assert_eq!(refunded, 3);
        assert_eq!(st.points, 4);
        assert_eq!(st.abilities["camouflage"].level, 0);
        assert_eq!(st.abilities["revival"].level, 0);
    }

    #[test]
    fn reroll_is_deterministic_and_bounded() {
        let spec = find_relic("ring_of_the_seven_deadly_sins").unwrap();
        let mut a = RelicState::new_rolled(spec, 999);
        let mut b = RelicState::new_rolled(spec, 999);
        assert_eq!(a, b);
        assert!(a.quality() <= MAX_QUALITY);
        let q1 = a.reroll_stats(spec, 42);
        let q2 = b.reroll_stats(spec, 42);
        assert_eq!(q1, q2);
        assert_eq!(a, b);
        assert!(q1 <= MAX_QUALITY);
    }

    #[test]
    fn state_codec_roundtrips_all_20_relics() {
        for (idx, spec) in RELICS.iter().enumerate() {
            let mut st = RelicState::new_rolled(spec, 1000 + idx as u64);
            st.add_experience(spec, 450);
            let ab_name = spec.abilities[0].name;
            let _ = st.upgrade_ability(spec, ab_name);
            let raw = st.encode();
            let decoded = RelicState::decode(&raw).expect("failed to decode");
            assert_eq!(decoded, st, "mismatch for {}", spec.id);
        }
        assert!(RelicState::decode("bad|data").is_none());
    }

    #[test]
    fn stat_value_grows_toward_target() {
        let spec = find_relic("leafy_mantle").unwrap();
        let mut st = RelicState::new_rolled(spec, 55);
        st.set_level(spec, 10);
        let v0 = st.stat_value(spec, "camouflage", "heal").unwrap();
        for _ in 0..10 {
            assert!(st.upgrade_ability(spec, "camouflage"));
        }
        let v10 = st.stat_value(spec, "camouflage", "heal").unwrap();
        assert!(v10 > v0, "expected {v10} > {v0}");
        approx(v10, 2.50009, 1e-4);
    }

    #[test]
    fn loot_pools_match_expected_chests() {
        assert!(LootPool::Bastion.matches("minecraft:the_nether", "minecraft:chests/bastion_treasure"));
        assert!(!LootPool::Bastion.matches("minecraft:overworld", "minecraft:chests/village/village_plains"));
        assert!(LootPool::TheEnd.matches("minecraft:the_end", "minecraft:chests/end_city_treasure"));
        assert!(LootPool::Aquatic.matches("minecraft:overworld", "minecraft:chests/shipwreck_treasure"));
        assert!(!LootPool::Wildcard.matches("minecraft:overworld", "minecraft:entities/zombie"));

        let end_relics = eligible_relics_for_loot("minecraft:the_end", "minecraft:chests/end_city_treasure");
        assert!(end_relics.iter().any(|r| r.id == "chorus_staff"));
        assert!(end_relics.iter().any(|r| r.id == "clot_of_time"));
        assert!(end_relics.iter().any(|r| r.id == "midnight_mantle"));
        assert!(end_relics.iter().any(|r| r.id == "experience_disperser"));

        let bastion_relics = eligible_relics_for_loot("minecraft:the_nether", "minecraft:chests/bastion_treasure");
        assert!(bastion_relics.iter().any(|r| r.id == "piglin_mask"));
    }

    #[test]
    fn food_values_and_misc_items_match_upstream() {
        let raw = MISC_ITEMS.iter().find(|i| i.id == "raw_meatball").unwrap();
        let cooked = MISC_ITEMS.iter().find(|i| i.id == "cooked_meatball").unwrap();
        assert_eq!(raw.nutrition, Some(3));
        assert_eq!(raw.saturation_modifier, Some(0.3));
        assert_eq!(cooked.nutrition, Some(8));
        assert_eq!(cooked.saturation_modifier, Some(0.8));
    }

    #[test]
    fn gameplay_effect_math_bounds() {
        for r in 0..50 {
            let orbs = experience_bottle_orbs(r);
            assert!((10..=19).contains(&orbs));
            let xp = experience_bottle_total_xp(r);
            assert!((100..=190).contains(&xp));
        }
        assert_eq!(meatball_use_duration(32, 1.0), 32);
        assert_eq!(meatball_use_duration(32, 2.0), 16);
        assert_eq!(meatball_use_duration(1, 10.0), 1);

        approx(apply_damage_reduction(10.0, 0.25) as f64, 7.5, 1e-5);
        approx(apply_damage_reduction(10.0, 2.0) as f64, 2.5, 1e-5); // clamped at 75%
        approx(hunting_belt_damage(10.0, 4, 0.05) as f64, 8.0, 1e-5);
        approx(reflective_necklace_damage(10.0, 0.5) as f64, 5.0, 1e-5);
        approx(ring_incoming_damage(10.0, 0.8) as f64, 8.0, 1e-5);
        approx(chef_hat_healed_amount(4.0, 4.0) as f64, 5.0, 1e-5);
        assert!(springy_boot_jump_multiplier(1.0) > 1.0);
        assert!(springy_boot_jump_multiplier(100.0) <= 1.46);
        assert_eq!(relic_chest_drop_chance("minecraft:entities/pig"), 0.0);
        assert!(relic_chest_drop_chance("minecraft:chests/bastion_treasure") > relic_chest_drop_chance("minecraft:chests/simple_dungeon"));
        assert!(greed_bonus_drop_chance(0.9) <= 0.5);
    }

    #[test]
    fn command_actions_apply_correctly() {
        assert_eq!(CommandAction::parse("set"), Some(CommandAction::Set));
        assert_eq!(CommandAction::parse("add"), Some(CommandAction::Add));
        assert_eq!(CommandAction::parse("remove"), Some(CommandAction::Remove));
        assert_eq!(CommandAction::parse("bogus"), None);

        assert_eq!(CommandAction::Set.apply_u32(3, 7, 10), 7);
        assert_eq!(CommandAction::Set.apply_u32(3, 99, 10), 10);
        assert_eq!(CommandAction::Add.apply_u32(3, 5, 10), 8);
        assert_eq!(CommandAction::Add.apply_u32(8, 5, 10), 10);
        assert_eq!(CommandAction::Remove.apply_u32(3, 10, 10), 0);
    }

    #[test]
    fn maximize_and_minimize_roundtrip() {
        let spec = find_relic("midnight_mantle").unwrap();
        let mut st = RelicState::new_rolled(spec, 11);
        st.maximize(spec);
        assert_eq!(st.level, spec.max_level());
        assert_eq!(st.points, 0);
        assert_eq!(st.quality(), MAX_QUALITY);
        for ab in spec.abilities {
            assert_eq!(st.abilities[ab.name].level, ab.max_level);
        }
        st.minimize(spec);
        assert_eq!(st.level, 0);
        assert_eq!(st.experience, 0);
        assert_eq!(st.points, 0);
        for ab in spec.abilities {
            assert_eq!(st.abilities[ab.name].level, 0);
        }
    }

    #[test]
    fn new_mechanics_math_bounds() {
        assert!(!is_night_time(0));
        assert!(!is_night_time(6000));
        assert!(is_night_time(13000));
        assert!(is_night_time(18000));
        assert!(!is_night_time(23500));
        assert!(is_night_time(24000 + 15000));

        assert!((relic_fall_multiplier(0.0, 1.0) - 1.0).abs() < 1e-5);
        assert!(relic_fall_multiplier(1.0, 1.0) < 0.5);
        assert!(relic_fall_multiplier(1.0, 0.25) < relic_fall_multiplier(1.0, 1.0));
        assert!(relic_fall_multiplier(100.0, 0.01) >= 0.0);

        approx(outgoing_damage_multiplier(0.0, 0.0, 0.0) as f64, 1.0, 1e-5);
        assert!(outgoing_damage_multiplier(0.1, 0.1, 1.0) > 1.4);
        assert!(outgoing_damage_multiplier(10.0, 10.0, 10.0) <= 2.5001);

        assert_eq!(experience_dispersion_share(0, 0.5), 0);
        assert_eq!(experience_dispersion_share(100, 0.25), 25);
        assert_eq!(experience_dispersion_share(100, 0.0), 0);

        assert!(chorus_blink_height(0.0) >= 2.5);
        assert!(chorus_blink_height(100.0) <= 5.5);

        assert!(!glitchy_dodge_triggers(0.0, 0.0));
        assert!(glitchy_dodge_triggers(0.25, 0.1));
        assert!(!glitchy_dodge_triggers(0.25, 0.3));
        assert!(!glitchy_dodge_triggers(1.0, 0.6)); // clamped to 0.5
    }
}
