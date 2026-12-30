#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/catalog.rs"]
mod catalog;

#[cfg(test)]
mod tests {
    use super::catalog::{self, RelicCategory};
    use super::rules;
    use std::collections::HashSet;

    #[test]
    fn mod_and_tag_ids_valid() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id(rules::MIMI_DUST_ID));
        assert!(rules::is_valid_id(rules::TAG_MIMIC_LOOT));
        assert!(rules::is_valid_id(rules::TAG_MIMIFICABLE));
        assert!(rules::is_valid_id(rules::TAG_ANGLERS_VALUABLES));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("Invalid Upper"));
    }

    #[test]
    fn catalog_contains_exact_48_unique_relics() {
        assert_eq!(catalog::RELICS.len(), 48);
        let mut ids = HashSet::new();
        let mut item_ids = HashSet::new();
        for r in catalog::RELICS {
            assert!(ids.insert(r.id), "duplicate relic id: {}", r.id);
            assert!(item_ids.insert(r.item_id), "duplicate item id: {}", r.item_id);
            assert!(r.item_id.starts_with("artifacts:"), "expected artifacts:* item_id for {}", r.id);
            assert!(!r.abilities.is_empty(), "relic {} has no abilities", r.id);
            assert!(catalog::is_mimificable(r.item_id));
            assert!(catalog::find_relic(r.id).is_some());
            assert!(catalog::find_relic(r.item_id).is_some());
        }
        assert!(!catalog::is_mimificable("minecraft:diamond"));
    }

    #[test]
    fn catalog_category_counts_match_jar() {
        assert_eq!(catalog::relics_in_category(RelicCategory::Held).count(), 3);
        assert_eq!(catalog::relics_in_category(RelicCategory::Bracelet).count(), 2);
        assert_eq!(catalog::relics_in_category(RelicCategory::Charm).count(), 8);
        assert_eq!(catalog::relics_in_category(RelicCategory::Feet).count(), 9);
        assert_eq!(catalog::relics_in_category(RelicCategory::Hands).count(), 8);
        assert_eq!(catalog::relics_in_category(RelicCategory::Hat).count(), 9);
        assert_eq!(catalog::relics_in_category(RelicCategory::Necklace).count(), 9);
        assert_eq!(RelicCategory::parse("Charm"), Some(RelicCategory::Charm));
        assert_eq!(RelicCategory::parse("unknown"), None);
    }

    #[test]
    fn stat_scaling_and_rank_unlocks_work() {
        let ch = catalog::find_relic("crystal_heart").unwrap();
        let heart = &ch.abilities[0];
        let bonus_hp = heart.stats.iter().find(|s| s.id == "bonus_health").unwrap();
        assert!((bonus_hp.init_mid() - 4.0).abs() < 1e-6);
        assert!((bonus_hp.value_at(4.0, 0, 10) - 4.0).abs() < 1e-6);
        assert!((bonus_hp.value_at(4.0, 5, 10) - 12.0035).abs() < 1e-4);
        assert!((bonus_hp.value_at(4.0, 10, 10) - 20.007).abs() < 1e-4);
        // Clamping beyond bounds
        assert!((bonus_hp.value_at(999.0, 0, 10) - 6.0).abs() < 1e-6);
        assert!((bonus_hp.value_at(-5.0, 0, 10) - 2.0).abs() < 1e-6);
        assert!((bonus_hp.value_at(4.0, 99, 10) - 20.007).abs() < 1e-4);

        // Inverted initial range (e.g. cooldown 30 -> 25 -> 4.9975)
        let steak = catalog::find_relic("eternal_steak").unwrap();
        let regen = steak.abilities[0].stats.iter().find(|s| s.id == "regeneration").unwrap();
        assert!((regen.value_at(100.0, 0, 10) - 30.0).abs() < 1e-6);
        assert!((regen.value_at(0.0, 0, 10) - 25.0).abs() < 1e-6);

        assert!(catalog::unlocked_ranks(heart, 0).is_empty());
        assert_eq!(catalog::unlocked_ranks(heart, 1), vec!["bastion"]);
        assert_eq!(catalog::unlocked_ranks(heart, 3), vec!["bastion", "recuperation"]);
        assert_eq!(catalog::unlocked_ranks(heart, 5), vec!["bastion", "recuperation", "survival"]);

        // Normalized minecraft:* prefix lookup for Horizon <relic:id> args.
        assert_eq!(catalog::find_relic("minecraft:crystal_heart").map(|r| r.id), Some("crystal_heart"));
    }

    #[test]
    fn everlasting_beef_and_eternal_steak_match_upstream_bytecode() {
        let beef = catalog::find_relic("everlasting_beef").unwrap();
        let b_stats = beef.abilities[0].stats;
        let b_regen = b_stats.iter().find(|s| s.id == "regeneration").unwrap();
        let b_heal = b_stats.iter().find(|s| s.id == "healing").unwrap();
        let b_dur = b_stats.iter().find(|s| s.id == "durability").unwrap();
        assert!((b_regen.target_val - 10.0025).abs() < 1e-6);
        assert!((b_heal.target_val - 5.0025).abs() < 1e-6);
        assert!((b_dur.init_min - 1.0).abs() < 1e-6 && (b_dur.init_max - 3.0).abs() < 1e-6);
        assert!((b_dur.target_val - 4.995).abs() < 1e-6);

        let steak = catalog::find_relic("eternal_steak").unwrap();
        let s_stats = steak.abilities[0].stats;
        let s_regen = s_stats.iter().find(|s| s.id == "regeneration").unwrap();
        let s_heal = s_stats.iter().find(|s| s.id == "healing").unwrap();
        let s_speed = s_stats.iter().find(|s| s.id == "consume_speed").unwrap();
        let s_dur = s_stats.iter().find(|s| s.id == "durability").unwrap();
        assert!((s_regen.target_val - 4.9975).abs() < 1e-6);
        assert!((s_heal.target_val - 9.99875).abs() < 1e-6);
        assert!((s_speed.target_val - 0.7505).abs() < 1e-6);
        assert!((s_dur.init_min - 1.0).abs() < 1e-6 && (s_dur.init_max - 3.0).abs() < 1e-6);
        assert!((s_dur.target_val - 10.00035).abs() < 1e-6);
    }

    #[test]
    fn chest_block_and_mimic_drop_count_match_upstream() {
        assert!(rules::is_chest_block("minecraft:chest"));
        assert!(!rules::is_chest_block("minecraft:trapped_chest"));
        assert!(!rules::is_chest_block("minecraft:barrel"));
        assert_eq!(rules::mimic_drop_count(0), 1);
        assert_eq!(rules::mimic_drop_count(1), 1);
        assert_eq!(rules::mimic_drop_count(7), 7);
    }

    #[test]
    fn mimic_stats_follow_power_1_7_formula() {
        assert!(rules::compute_mimic_stats(0).is_none());
        let s1 = rules::compute_mimic_stats(1).unwrap();
        assert!((s1.max_health_bonus - 1.0).abs() < 1e-5);
        assert!((s1.attack_damage_bonus - 1.0).abs() < 1e-5);

        let s4 = rules::compute_mimic_stats(4).unwrap();
        let expected = (4.0_f64).powf(1.7) as f32;
        assert!((s4.max_health_bonus - expected).abs() < 1e-4);
        assert!((s4.attack_damage_bonus - expected).abs() < 1e-4);
        assert!(s4.max_health_bonus > 10.5 && s4.max_health_bonus < 10.6);

        let rgb = rules::mimi_dust_spark_rgb(7, 19, 49);
        assert_eq!(rgb, [207, 69, 249]);
        let rgb_wrap = rules::mimi_dust_spark_rgb(50, 100, 150);
        assert_eq!(rgb_wrap, [200, 50, 200]);
        assert!((rules::mimi_dust_spawn_pitch(0.0) - 0.75).abs() < 1e-6);
        assert!((rules::mimi_dust_spawn_pitch(1.5) - 1.75).abs() < 1e-6);
    }

    #[test]
    fn knockback_helper_matches_upstream_math() {
        let v = [1.0, 0.0, 0.0];
        assert_eq!(rules::compute_knockback_delta(v, [3.0, 0.0, 0.0], 0.0), v);
        assert_eq!(rules::compute_knockback_delta(v, [0.0, 0.0, 0.0], 2.0), v);
        assert_eq!(rules::compute_knockback_delta(v, [1e-4, 0.0, 0.0], 2.0), v);
        let out = rules::compute_knockback_delta([0.5, 0.0, 0.0], [3.0, 4.0, 0.0], 1.0);
        assert!((out[0] - (0.5 - 0.6)).abs() < 1e-6);
        assert!((out[1] - (-0.8)).abs() < 1e-6);
        assert!((out[2] - 0.0).abs() < 1e-6);
    }

    #[test]
    fn deterministic_rng_and_loot_picker() {
        let pool: Vec<&str> = catalog::RELICS.iter().map(|r| r.item_id).collect();
        let a = rules::pick_mimic_loot(&pool, 5, 42);
        let b = rules::pick_mimic_loot(&pool, 5, 42);
        let c = rules::pick_mimic_loot(&pool, 5, 99);
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert_eq!(a.len(), 5);
        assert!(a.iter().all(|id| catalog::is_mimificable(id)));
        assert!(rules::pick_mimic_loot(&[], 5, 42).is_empty());
        assert!(rules::pick_mimic_loot(&pool, 0, 42).is_empty());
    }

    #[test]
    fn ability_progress_levels_and_caps() {
        let mut p = rules::AbilityProgress::new(3);
        assert_eq!(p.xp_for_next(), 100);
        assert_eq!(p.add_xp(50), 0);
        assert_eq!(p.xp, 50);
        assert_eq!(p.add_xp(50), 1);
        assert_eq!(p.level, 1);
        assert_eq!(p.xp_for_next(), 150);
        assert_eq!(p.add_xp(10_000), 2);
        assert_eq!(p.level, 3);
        assert_eq!(p.xp, 0);
        assert_eq!(p.xp_for_next(), 0);
    }

    #[test]
    fn combat_and_effect_formulas() {
        assert!((rules::vampiric_lifesteal(10.0, 0.2, 5, 0.02, 3) - 2.6).abs() < 1e-5);
        assert!((rules::thorn_reflect_damage(10.0, 0.35) - 3.5).abs() < 1e-5);
        assert!((rules::crystal_heart_damage_after(10.0, true, 0.25) - 7.5).abs() < 1e-5);
        assert!((rules::crystal_heart_damage_after(10.0, false, 0.25) - 10.0).abs() < 1e-5);
        assert!((rules::kitty_fall_damage_after(10.0, 0.5) - 5.0).abs() < 1e-5);
        assert_eq!(rules::antidote_duration_ticks(200, 0.25), 150);
        assert_eq!(rules::antidote_duration_ticks(0, 0.25), 0);
        assert!((rules::golem_guard_reduction(5, 0.1, 0.25) - 0.25).abs() < 1e-5);
        assert_eq!(rules::everlasting_food_cooldown_ticks(12.5), 250);
        assert!((rules::running_shoes_speed_bonus(30, 60, 0.3) - 0.15).abs() < 1e-5);
        assert!((rules::running_shoes_speed_bonus(99, 60, 0.3) - 0.3).abs() < 1e-5);
    }
}
