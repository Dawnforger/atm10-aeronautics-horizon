// Compiled standalone without `lib.rs`, so constants/methods only used by Horizon hooks appear unused here.
#[allow(dead_code)]
#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{self, config, AlkahestryTomeState, AltarState, AltarTickResult, BulletType, EnderStaffMode, HandgunState, PlayerRelicState, RendingGaleMode};

    #[test]
    fn mod_id_and_normalization() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("Reliquary!"));
        assert_eq!(rules::normalize_item_id("diamond"), "minecraft:diamond");
        assert_eq!(rules::normalize_item_id("reliquary:handgun"), "reliquary:handgun");
        assert_eq!(rules::DYE_COLORS.len(), 16);
    }

    #[test]
    fn damage_and_entity_classifiers() {
        assert!(rules::is_undead("minecraft:zombie"));
        assert!(rules::is_undead("minecraft:wither_skeleton"));
        assert!(rules::is_undead("minecraft:drowned"));
        assert!(!rules::is_undead("minecraft:creeper"));

        assert!(rules::is_fire_damage("minecraft:lava"));
        assert!(rules::is_fire_damage("minecraft:in_fire"));
        assert!(rules::is_fire_projectile("minecraft:fireball"));
        assert!(!rules::is_fire_projectile("minecraft:lava"));
        assert!(rules::is_drowning_damage("minecraft:drown"));
        assert!(rules::is_wither_damage("minecraft:wither"));
        assert!(rules::is_fall_damage("minecraft:fall"));
    }

    #[test]
    fn alkahestry_tome_charge_craft_drain() {
        let mut tome = AlkahestryTomeState::default();
        assert_eq!(tome.charge_with_item("minecraft:redstone", 4), Some(4));
        assert_eq!(tome.charge_with_item("minecraft:redstone_block", 10), Some(90));
        assert_eq!(tome.charge_with_item("minecraft:glowstone", 5), Some(20));
        assert_eq!(tome.charge_with_item("minecraft:dirt", 1), None);
        assert_eq!(tome.charge, 114);

        let diamond = tome.craft("minecraft:diamond").unwrap();
        assert_eq!(diamond.charge_cost, 64);
        assert_eq!(diamond.result_count, 2);
        assert_eq!(tome.charge, 50);

        // Cannot craft nether star (costs 256)
        assert!(tome.craft("minecraft:nether_star").is_err());

        // Drain redstone
        assert_eq!(tome.drain_redstone(10), 10);
        assert_eq!(tome.charge, 40);

        // Cap at TOME_CHARGE_LIMIT (1000)
        assert_eq!(tome.add_charge(5000), 960);
        assert_eq!(tome.charge, config::TOME_CHARGE_LIMIT);
    }

    #[test]
    fn infernal_tear_exact_values() {
        assert_eq!(rules::infernal_tear_xp("minecraft:nether_star"), Some(192));
        assert_eq!(rules::infernal_tear_xp("minecraft:netherite_scrap"), Some(96));
        assert_eq!(rules::infernal_tear_xp("diamond"), Some(32));
        assert_eq!(rules::infernal_tear_xp("minecraft:emerald"), Some(16));
        assert_eq!(rules::infernal_tear_xp("minecraft:wither_skeleton_skull"), Some(16));
        assert_eq!(rules::infernal_tear_xp("minecraft:shulker_shell"), Some(10));
        assert_eq!(rules::infernal_tear_xp("minecraft:ghast_tear"), Some(8));
        assert_eq!(rules::infernal_tear_xp("minecraft:iron_ingot"), Some(6));
        assert_eq!(rules::infernal_tear_xp("minecraft:copper_ingot"), Some(5));
        assert_eq!(rules::infernal_tear_xp("minecraft:blaze_rod"), Some(4));
        assert_eq!(rules::infernal_tear_xp("minecraft:slime_ball"), Some(1));
        assert_eq!(rules::infernal_tear_xp("minecraft:dirt"), None);
    }

    #[test]
    fn alkahestry_altar_activation_and_countdown() {
        let mut altar = AltarState::new("minecraft:overworld", [10, 64, -5]);
        assert!(!altar.active);
        assert!(!altar.insert_redstone(123));
        assert!(!altar.insert_redstone(123));
        assert!(altar.insert_redstone(0)); // 3rd redstone activates
        assert!(altar.active);
        assert_eq!(altar.total_ticks, config::ALTAR_BASE_TICKS);

        // Already active: ignores extra redstone
        assert!(!altar.insert_redstone(999));

        assert_eq!(altar.tick(12_000), AltarTickResult::CountingDown { ticks_remaining: 12_000 });
        assert_eq!(altar.progress_pct(), 50);
        assert_eq!(altar.tick(12_000), AltarTickResult::Completed);
        assert!(!altar.active);
        assert_eq!(altar.tick(1), AltarTickResult::Idle);
    }

    #[test]
    fn lilypad_growth_potency_ranges() {
        assert_eq!(rules::lilypad_growth_potency(0, 0), 0);
        assert_eq!(rules::lilypad_growth_potency(1, 0), 3);
        assert_eq!(rules::lilypad_growth_potency(1, 1), 3);
        assert_eq!(rules::lilypad_growth_potency(2, 0), 2);
        assert_eq!(rules::lilypad_growth_potency(4, 2), 1);
        assert_eq!(rules::lilypad_growth_potency(5, 0), 0);
    }

    #[test]
    fn interdiction_torch_and_fortune_coin_vectors() {
        let push = rules::interdiction_push_vector([0.0, 64.0, 0.0], [2.0, 64.0, 0.0]).unwrap();
        assert!(push[0] > 0.0);
        assert!(push[1] >= 0.04);
        assert!(rules::interdiction_push_vector([0.0, 64.0, 0.0], [6.0, 64.0, 0.0]).is_none());

        let pull = rules::fortune_coin_pull_vector([0.0, 64.0, 0.0], [4.0, 64.0, 0.0], false).unwrap();
        assert!(pull[0] < 0.0);
        assert!(rules::fortune_coin_pull_vector([0.0, 64.0, 0.0], [10.0, 64.0, 0.0], false).is_none());
        assert!(rules::fortune_coin_pull_vector([0.0, 64.0, 0.0], [10.0, 64.0, 0.0], true).is_some());
    }

    #[test]
    fn handgun_magazines_firing_and_skill_scaling() {
        assert_eq!(rules::handgun_cooldown_ticks(0), config::HANDGUN_BASE_COOLDOWN_TICKS);
        assert_eq!(rules::handgun_cooldown_ticks(20), config::HANDGUN_MIN_COOLDOWN_TICKS);
        assert_eq!(rules::handgun_cooldown_ticks(99), config::HANDGUN_MIN_COOLDOWN_TICKS);
        assert_eq!(rules::handgun_reload_ticks(0), config::HANDGUN_BASE_RELOAD_TICKS);
        assert_eq!(rules::handgun_reload_ticks(20), config::HANDGUN_MIN_RELOAD_TICKS);

        assert_eq!(BulletType::from_magazine_item("reliquary:exorcism_magazine"), Some(BulletType::Exorcism));
        assert_eq!(BulletType::Exorcism.damage_against("minecraft:zombie"), 20.0);
        assert_eq!(BulletType::Exorcism.damage_against("minecraft:creeper"), 8.0);

        let mut gun = HandgunState::default();
        assert!(gun.try_fire(0).is_none());
        gun.load_magazine(BulletType::Blaze, 20);
        assert_eq!(gun.rounds, 8);
        assert!(gun.try_fire(20).is_none()); // still reloading
        for _ in 0..16 {
            gun.tick();
        }
        assert_eq!(gun.try_fire(20), Some(BulletType::Blaze));
        assert_eq!(gun.rounds, 7);
    }

    #[test]
    fn melee_relics_and_protection_math() {
        assert_eq!(rules::mercy_cross_damage_multiplier("minecraft:skeleton"), 2.0);
        assert_eq!(rules::mercy_cross_damage_multiplier("minecraft:pig"), 1.0);
        assert_eq!(rules::magicbane_bonus_damage(3), 6.0);
        assert_eq!(rules::angelheart_heal_amount(20.0), 5.0);
        assert_eq!(rules::angelic_feather_hunger_cost(10.0), 5.0);
        assert!(rules::twilight_cloak_active(4));
        assert!(!rules::twilight_cloak_active(5));
    }

    #[test]
    fn mob_charms_and_drop_rolls() {
        assert_eq!(rules::MOB_CHARMS.len(), 14);
        assert_eq!(rules::mob_charm_for_entity("minecraft:zombie").unwrap().charm_id, "zombie");
        assert_eq!(rules::mob_charm_for_entity("minecraft:elder_guardian").unwrap().charm_id, "guardian");
        assert!(rules::mob_charm_for_entity("minecraft:villager").is_none());

        let stray = rules::mob_drops_for_entity("minecraft:stray");
        assert_eq!(stray.len(), 2);
        assert!(rules::should_drop_mob_item(stray[0], 0, 0));
        assert!(!rules::should_drop_mob_item(stray[0], 0, 99));
        assert!(rules::should_drop_mob_item(stray[0], 20, 99));
    }

    #[test]
    fn player_relic_state_transitions() {
        let mut p = PlayerRelicState::default();
        assert_eq!(p.add_ender_pearls(300), config::ENDER_STAFF_PEARL_LIMIT);
        assert_eq!(p.consume_ender_staff_cost(), Ok(EnderStaffMode::Cast));
        p.ender_staff_mode = EnderStaffMode::NodeWarp;
        assert!(p.consume_ender_staff_cost().is_err());
        p.bound_wraith_node = Some(("minecraft:overworld".into(), [1, 70, 1]));
        assert_eq!(p.consume_ender_staff_cost(), Ok(EnderStaffMode::NodeWarp));

        p.deposit_medallion_xp(100);
        assert_eq!(p.withdraw_medallion_xp(40), 40);
        assert_eq!(p.hero_medallion_xp, 60);

        assert_eq!(p.add_rending_gale_feathers(5), config::RENDING_GALE_CHARGE_LIMIT);
        p.rending_gale_mode = RendingGaleMode::Bolt;
        assert_eq!(p.consume_rending_gale(), Ok(RendingGaleMode::Bolt));
        assert_eq!(p.rending_gale_charge, 200);

        assert_eq!(p.void_tear_store("cobblestone", 64), Ok(64));
        assert!(p.void_tear_store("dirt", 1).is_err());
        assert_eq!(p.void_tear_extract(64), 64);
        assert!(p.void_tear_item.is_none());
        assert_eq!(p.void_tear_store("dirt", 12), Ok(12));
    }

    #[test]
    fn all_alkahestry_recipes_and_charge_items_consistent() {
        assert_eq!(rules::ALKAHESTRY_RECIPES.len(), 19);
        assert_eq!(rules::alkahestry_charge_value("minecraft:redstone"), Some(1));
        assert_eq!(rules::alkahestry_charge_value("minecraft:glowstone_dust"), Some(1));
        assert_eq!(rules::alkahestry_charge_value("minecraft:glowstone"), Some(4));
        assert_eq!(rules::alkahestry_charge_value("minecraft:redstone_block"), Some(9));
        for r in rules::ALKAHESTRY_RECIPES {
            assert!(r.item_id.starts_with("minecraft:"), "bad recipe id {}", r.item_id);
            assert!(r.charge_cost > 0 && r.charge_cost <= config::TOME_CHARGE_LIMIT);
            assert!(r.result_count >= 2);
            assert_eq!(rules::find_alkahestry_recipe(r.item_id), Some(*r));
        }
        assert!(rules::find_alkahestry_recipe("minecraft:diamond_block").is_none());
        assert!(rules::find_alkahestry_recipe("minecraft:emerald_block").is_none());
    }

    #[test]
    fn all_ten_bullet_types_and_infernal_tear_table_complete() {
        let mags = [
            "reliquary:neutral_magazine",
            "reliquary:sand_magazine",
            "reliquary:storm_magazine",
            "reliquary:blaze_magazine",
            "reliquary:ender_magazine",
            "reliquary:concussive_magazine",
            "reliquary:buster_magazine",
            "reliquary:seeker_magazine",
            "reliquary:exorcism_magazine",
            "reliquary:potion_magazine",
        ];
        for m in mags {
            let b = BulletType::from_magazine_item(m).expect(m);
            assert!(b.base_damage() > 0.0);
        }
        assert!(BulletType::from_magazine_item("reliquary:empty_magazine").is_none());

        // Verify all 32 Infernal Tear entries match Reliquary 2.0.81 values.
        let expected: &[(&str, u32)] = &[
            ("minecraft:nether_star", 192),
            ("minecraft:netherite_scrap", 96),
            ("minecraft:diamond", 32),
            ("minecraft:emerald", 16),
            ("minecraft:wither_skeleton_skull", 16),
            ("minecraft:shulker_shell", 10),
            ("minecraft:ghast_tear", 8),
            ("minecraft:gold_ingot", 6),
            ("minecraft:iron_ingot", 6),
            ("minecraft:copper_ingot", 5),
            ("minecraft:quartz", 5),
            ("minecraft:blaze_rod", 4),
            ("minecraft:clay", 4),
            ("minecraft:gunpowder", 4),
            ("minecraft:lapis_lazuli", 4),
            ("minecraft:obsidian", 4),
            ("minecraft:prismarine_crystals", 4),
            ("minecraft:honeycomb", 3),
            ("minecraft:magma_cream", 3),
            ("minecraft:phantom_membrane", 3),
            ("minecraft:charcoal", 2),
            ("minecraft:chorus_fruit", 2),
            ("minecraft:ender_pearl", 2),
            ("minecraft:flint", 2),
            ("minecraft:soul_sand", 2),
            ("minecraft:end_stone", 1),
            ("minecraft:gravel", 1),
            ("minecraft:netherrack", 1),
            ("minecraft:prismarine_shard", 1),
            ("minecraft:sandstone", 1),
            ("minecraft:slime_ball", 1),
            ("minecraft:spider_eye", 1),
        ];
        assert_eq!(expected.len(), 32);
        for (item, xp) in expected {
            assert_eq!(rules::infernal_tear_xp(item), Some(*xp), "mismatch for {item}");
        }
    }
}
