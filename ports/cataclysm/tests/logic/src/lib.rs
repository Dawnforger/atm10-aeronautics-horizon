#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_identifier_validation() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id("cataclysm:the_incinerator"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BadId"));
        assert!(!is_valid_id("bad id"));
    }

    #[test]
    fn all_eight_main_bosses_have_exact_stats() {
        let mains: Vec<_> = BOSS_SPECS.iter().filter(|b| b.is_main_boss).collect();
        assert_eq!(mains.len(), 8);
        assert_eq!(BOSS_SPECS.len(), 12);

        let ignis = boss_spec_by_id("cataclysm:ignis").unwrap();
        assert_eq!(ignis.max_health, 450.0);
        assert_eq!(ignis.damage_cap, 20.0);
        assert_eq!(ignis.dps_cap, 14.0);
        assert_eq!(ignis.range_cap, 15.0);
        assert_eq!(ignis.structure_id, Some("cataclysm:burning_arena"));

        let mono = boss_spec_by_id("netherite_monstrosity").unwrap();
        assert_eq!(mono.max_health, 600.0);
        assert_eq!(mono.armor, 12.0);
        assert_eq!(mono.toughness, 5.0);
        assert_eq!(mono.attack_damage, 25.0);

        let eg = boss_spec_by_eye("cataclysm:void_eye").unwrap();
        assert_eq!(eg.kind, BossKind::EnderGuardian);
        assert_eq!(eg.max_health, 333.0);
        assert_eq!(eg.armor, 20.0);
    }

    #[test]
    fn damage_limiter_enforces_hit_cap_and_rolling_dps_cap() {
        let mut limiter = DamageLimiter::new();
        let ignis = boss_spec_by_id("ignis").unwrap();

        // Single huge hit of 100 is capped to per-hit 20, then rolling DPS cap of 14!
        let d1 = limiter.evaluate_hit(42, ignis, 100.0, "minecraft:player_attack", Some(5.0), 450.0, 450.0, 100);
        assert!(d1.hit_capped);
        assert!(d1.dps_capped);
        assert_eq!(d1.final_damage, 14.0);
        assert!(!d1.range_reduced);
        assert!(!d1.entered_phase2);

        // Another hit 5 ticks later within the 20-tick window gets 0 damage.
        let d2 = limiter.evaluate_hit(42, ignis, 10.0, "minecraft:player_attack", Some(5.0), 436.0, 450.0, 105);
        assert!(d2.dps_capped);
        assert_eq!(d2.final_damage, 0.0);

        // Hit at tick 120 (20 ticks later) resets the window!
        let d3 = limiter.evaluate_hit(42, ignis, 10.0, "minecraft:player_attack", Some(5.0), 436.0, 450.0, 120);
        assert!(!d3.dps_capped);
        assert_eq!(d3.final_damage, 10.0);
    }

    #[test]
    fn damage_limiter_range_cap_and_phase2_and_bypass() {
        let mut limiter = DamageLimiter::new();
        let ignis = boss_spec_by_id("ignis").unwrap();

        // Beyond range_cap (15.0): damage halved (10 -> 5).
        let d_far = limiter.evaluate_hit(7, ignis, 10.0, "minecraft:arrow", Some(25.0), 450.0, 450.0, 1);
        assert!(d_far.range_reduced);
        assert_eq!(d_far.final_damage, 5.0);

        // Crossing 50% HP triggers phase 2 exactly once.
        let p2 = limiter.evaluate_hit(7, ignis, 10.0, "minecraft:player_attack", Some(4.0), 230.0, 450.0, 40);
        assert!(p2.entered_phase2);
        assert!(limiter.is_phase2(7));
        let p2_again = limiter.evaluate_hit(7, ignis, 10.0, "minecraft:player_attack", Some(4.0), 210.0, 450.0, 80);
        assert!(!p2_again.entered_phase2);

        // Void/kill bypasses all caps.
        let kill = limiter.evaluate_hit(7, ignis, 1000.0, "minecraft:generic_kill", Some(99.0), 200.0, 450.0, 81);
        assert_eq!(kill.final_damage, 1000.0);
        assert!(!kill.hit_capped && !kill.dps_capped && !kill.range_reduced);

        // Clearing & pruning & post-hit phase check work cleanly.
        assert!(limiter.check_phase2_post(99, 200.0, 450.0));
        assert!(!limiter.check_phase2_post(99, 150.0, 450.0));
        limiter.prune_stale(10_000, 100);
        assert_eq!(limiter.tracked_count(), 0);
        limiter.clear_boss(7);
        assert_eq!(limiter.tracked_count(), 0);
    }

    #[test]
    fn all_twelve_effects_and_modifiers() {
        assert_eq!(EFFECT_SPECS.len(), 12);
        assert_eq!(effect_spec(StatusEffectKind::BlazingBrand).color, 14_423_100);
        assert_eq!(effect_spec(StatusEffectKind::Monstrous).beneficial, true);
        assert_eq!(effect_spec(StatusEffectKind::Wetness).beneficial, false);

        // DoT scaling capped at 8.0.
        assert_eq!(effect_dot_damage(StatusEffectKind::AbyssalBurn, 0), 2.0);
        assert_eq!(effect_dot_damage(StatusEffectKind::AbyssalBurn, 4), 6.0);
        assert_eq!(effect_dot_damage(StatusEffectKind::Stun, 2), 0.0);

        // Heal blocking rules.
        assert_eq!(modify_healing(10.0, true, false, false, true), 0.0);
        assert!((modify_healing(10.0, false, true, false, false) - 6.5).abs() < 1e-4);
        assert!((modify_healing(10.0, false, false, false, true) - 12.5).abs() < 1e-4);

        // Ignis lifesteal scales with Blazing Brand stacks.
        assert!((ignis_lifesteal(10.0, 0, 1.0) - 1.2).abs() < 1e-4);
        assert!((ignis_lifesteal(10.0, 2, 1.0) - 3.6).abs() < 1e-4);
    }

    #[test]
    fn all_eight_fusion_recipes_and_amethyst_bless() {
        assert_eq!(FUSION_RECIPES.len(), 8);
        let (r, swapped) = match_fusion("cataclysm:infernal_forge", "cataclysm:astrape").unwrap();
        assert_eq!(r.result, "cataclysm:brontes");
        assert!(!swapped);

        let (r2, swapped2) = match_fusion("cataclysm:void_core", "cataclysm:infernal_forge").unwrap();
        assert_eq!(r2.result, "cataclysm:void_forge");
        assert!(swapped2);

        let (r3, _) = match_fusion("cataclysm:ignitium_chestplate", "minecraft:elytra").unwrap();
        assert_eq!(r3.result, "cataclysm:ignitium_elytra_chestplate");

        assert!(match_fusion("minecraft:stick", "minecraft:stone").is_none());
        assert_eq!(
            match_amethyst_bless("cataclysm:amethyst_crab_meat"),
            Some(("cataclysm:blessed_amethyst_crab_meat", 120))
        );
    }

    #[test]
    fn station_interactions_and_blessing_queue() {
        assert_eq!(
            resolve_station_interaction("cataclysm:altar_of_fire", "cataclysm:burning_ashes", "minecraft:air"),
            Some(AltarAction::SummonBoss(BossKind::Ignis))
        );
        assert_eq!(
            resolve_station_interaction("cataclysm:altar_of_abyss", "cataclysm:abyssal_sacrifice", "minecraft:air"),
            Some(AltarAction::SummonBoss(BossKind::TheLeviathan))
        );
        assert_eq!(
            resolve_station_interaction("cataclysm:altar_of_void", "cataclysm:void_core", "minecraft:air"),
            Some(AltarAction::SummonBoss(BossKind::EnderGuardian))
        );
        assert_eq!(
            resolve_station_interaction("cataclysm:cursed_tombstone", "cataclysm:cursed_eye", "minecraft:air"),
            Some(AltarAction::SummonBoss(BossKind::Maledictus))
        );
        assert_eq!(
            resolve_station_interaction("cataclysm:door_of_seal", "cataclysm:strange_key", "minecraft:air"),
            Some(AltarAction::UnlockDoorOfSeal)
        );
        assert_eq!(
            resolve_station_interaction("cataclysm:emp", "minecraft:air", "minecraft:air"),
            Some(AltarAction::TriggerEmp)
        );
        assert!(matches!(
            resolve_station_interaction("cataclysm:altar_of_fire", "minecraft:dirt", "minecraft:air"),
            Some(AltarAction::Reject { .. })
        ));

        let mut q = BlessingQueue::new();
        assert!(q.start("minecraft:overworld", [1, 64, 1], "cataclysm:blessed_amethyst_crab_meat", 99, 10, AMETHYST_BLESS_TICKS));
        assert!(!q.start("minecraft:overworld", [1, 64, 1], "cataclysm:blessed_amethyst_crab_meat", 99, 15, AMETHYST_BLESS_TICKS));
        assert_eq!(q.len(), 1);
        assert!(!q.is_empty());
        assert!(q.pop_finished(129).is_empty());
        let done = q.pop_finished(130);
        assert_eq!(done.len(), 1);
        assert!(q.is_empty());
        assert_eq!(done[0].output, "cataclysm:blessed_amethyst_crab_meat");
    }

    #[test]
    fn defense_offense_armor_and_relics() {
        let armor = ArmorSetStatus::from_equipped([
            "cataclysm:ignitium_helmet",
            "cataclysm:ignitium_elytra_chestplate",
            "cataclysm:ignitium_leggings",
            "cataclysm:ignitium_boots",
        ]);
        assert!(armor.full_ignitium());
        assert!(armor.has_ignitium_elytra);

        let relics = RelicBonuses::from_inventory([
            "cataclysm:sturdy_boots",
            "cataclysm:berserker_soul_amulet",
            "cataclysm:belt_of_monstrosity",
        ]);
        assert!((compute_defense_multiplier("minecraft:lava", armor, relics, false, false, None) - 0.23).abs() < 1e-4);
        assert!((compute_defense_multiplier("minecraft:lava", armor, RelicBonuses::default(), false, false, None) - 0.25).abs() < 1e-4);
        assert!((compute_defense_multiplier("minecraft:fall", armor, relics, false, false, None) - 0.46).abs() < 1e-4);
        assert!((compute_defense_multiplier("minecraft:lightning_bolt", ArmorSetStatus::default(), RelicBonuses::default(), true, false, None) - 1.5).abs() < 1e-4);
        assert!((compute_defense_multiplier("minecraft:player_attack", ArmorSetStatus::default(), RelicBonuses::default(), false, true, None) - 0.5).abs() < 1e-4);
        assert!((compute_offense_multiplier(relics, 0.4) - 1.25).abs() < 1e-4);
        assert!((compute_offense_multiplier(relics, 0.8) - 1.0).abs() < 1e-4);

        let cursium = ArmorSetStatus::from_equipped([
            "cataclysm:cursium_helmet",
            "cataclysm:cursium_chestplate",
            "cataclysm:cursium_leggings",
            "cataclysm:cursium_boots",
        ]);
        assert!(cursium.full_cursium());
        assert!(effect_spec_by_id("cataclysm:abyssal_burn").is_some());
    }

    #[test]
    fn weapons_traps_and_cooldowns() {
        assert_eq!(WEAPON_SPECS.len(), 16);
        let inc = weapon_spec_by_id("cataclysm:the_incinerator").unwrap();
        assert_eq!(inc.attack_damage, 14.0);
        assert_eq!(inc.cooldown_ticks, 400);

        assert_eq!(TRAP_SPECS.len(), 8);
        let obs = trap_spec_by_block("cataclysm:obsidian_explosion_trap_bricks").unwrap();
        assert_eq!(obs.damage, 12.0);
        assert_eq!(obs.damage_type, "minecraft:explosion");
        let spear_trap = trap_spec_by_block("cataclysm:sandstone_spear_trap").unwrap();
        assert_eq!(spear_trap.damage, 6.0);
        assert_eq!(spear_trap.damage_type, "minecraft:cactus");
        let spear_blk = trap_spec_by_block("cataclysm:spear_block").unwrap();
        assert_eq!(spear_blk.damage, 5.0);
        let ignite = trap_spec_by_block("cataclysm:sandstone_ignite_trap").unwrap();
        assert_eq!(ignite.damage_type, "minecraft:on_fire");

        let mut cd = CooldownTracker::new();
        assert!(cd.is_ready(1, "the_incinerator", 100));
        cd.trigger(1, "the_incinerator", 100, 400);
        assert!(!cd.is_ready(1, "the_incinerator", 250));
        assert_eq!(cd.remaining(1, "the_incinerator", 250), 250);
        assert!(cd.is_ready(1, "the_incinerator", 500));
        cd.trigger(1, "astrape", 500, 60);
        cd.prune(559);
        assert!(!cd.is_ready(1, "astrape", 510));
        cd.prune(560);
        assert!(cd.is_ready(1, "astrape", 560));
        cd.trigger(1, "astrape", 500, 60);
        cd.clear_player(1);
        assert!(cd.is_ready(1, "astrape", 510));
    }
}
