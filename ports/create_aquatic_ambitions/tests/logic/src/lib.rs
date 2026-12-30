#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_config_defaults_match_java() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BAD ID!"));

        let cfg = ConduitCageConfig::default();
        assert_eq!(cfg.range, 32);
        assert_eq!(cfg.water_conversion_sec, 20);
        assert_eq!(cfg.potion_conversion_sec, 300);
        assert_eq!(cfg.fluid_conversion_sec, 60);
        assert_eq!(cfg.awakened_time_limit_sec, 7200);
        assert_eq!(cfg.awakened_ticks_limit(), 144_000);
        assert_eq!(cfg.fluid_capacity_mb, 1000);

        let clamped = ConduitCageConfig {
            range: 999,
            water_conversion_sec: 1,
            potion_conversion_sec: 99999,
            fluid_conversion_sec: 0,
            awakened_time_limit_sec: 50000,
            fluid_capacity_mb: 10,
        }
        .clamped();
        assert_eq!(clamped.range, 96);
        assert_eq!(clamped.water_conversion_sec, 5);
        assert_eq!(clamped.potion_conversion_sec, 3600);
        assert_eq!(clamped.fluid_conversion_sec, 5);
        assert_eq!(clamped.awakened_time_limit_sec, 12000);
        assert_eq!(clamped.fluid_capacity_mb, 1000);
    }

    #[test]
    fn light_levels_and_power_state_match_java() {
        assert_eq!(ConduitPowerLevel::Idle.light_level(), 8);
        assert_eq!(ConduitPowerLevel::Idle.state_name(), "idle");
        assert!(!ConduitPowerLevel::Idle.is_awakened());

        assert_eq!(ConduitPowerLevel::Awakened.light_level(), 15);
        assert_eq!(ConduitPowerLevel::Awakened.state_name(), "awakened");
        assert!(ConduitPowerLevel::Awakened.is_awakened());
    }

    #[test]
    fn all_24_conduit_effects_present_and_well_formed() {
        assert_eq!(CONDUIT_EFFECTS.len(), 24);
        assert_eq!(
            find_effect_def("burning").unwrap().behavior,
            EffectBehavior::SetOnFire
        );
        assert_eq!(
            find_effect_def("clear").unwrap().behavior,
            EffectBehavior::ClearEffects
        );
        assert_eq!(
            find_effect_def("create_aquatic_ambitions:conduit_power")
                .unwrap()
                .mob_effect,
            Some("minecraft:conduit_power")
        );
        assert_eq!(
            find_effect_def("haste").unwrap().bound_fluids,
            &["create:tea"]
        );
        assert_eq!(
            find_effect_def("saturation").unwrap().bound_fluids,
            &["create:honey", "create:chocolate"]
        );
    }

    #[test]
    fn conversion_rates_and_fluid_feeding() {
        let cfg = ConduitCageConfig::default();
        assert!((MechanicalConduitState::conversion_rate("minecraft:water", cfg) - 0.4).abs() < 1e-6);
        assert!((MechanicalConduitState::conversion_rate("create:potion", cfg) - 6.0).abs() < 1e-6);
        assert!((MechanicalConduitState::conversion_rate("minecraft:lava", cfg) - 1.2).abs() < 1e-6);
        assert!((MechanicalConduitState::conversion_rate("minecraft:milk", cfg) - 1.2).abs() < 1e-6);

        let mut state = MechanicalConduitState::default();
        assert_eq!(state.power_level(), ConduitPowerLevel::Idle);

        // 1 bucket water = 20s = 400 ticks conduit_power
        assert_eq!(state.feed_fluid("minecraft:water", 1000, &[], cfg), 1);
        assert_eq!(state.power_level(), ConduitPowerLevel::Awakened);
        assert_eq!(state.awakened_ticks, 400);

        // 1 bucket lava = 60s = 1200 ticks burning
        assert_eq!(state.feed_fluid("minecraft:lava", 1000, &[], cfg), 1);
        assert_eq!(state.awakened_ticks, 1200);

        // 1 bucket milk = 60s = 1200 ticks clear
        assert_eq!(state.feed_fluid("minecraft:milk", 1000, &[], cfg), 1);

        // 1 bucket potion with Strength II (amp 1) = 300s = 6000 ticks
        assert_eq!(
            state.feed_fluid("create:potion", 1000, &[("minecraft:strength", 1)], cfg),
            1
        );
        assert_eq!(state.awakened_ticks, 6000);
        assert_eq!(
            state
                .effects
                .get("create_aquatic_ambitions:strength")
                .unwrap()
                .amplifier,
            1
        );

        // Feeding lower amplifier does not downgrade active higher amplifier
        state.feed_fluid("create:potion", 1000, &[("minecraft:strength", 0)], cfg);
        assert_eq!(
            state
                .effects
                .get("create_aquatic_ambitions:strength")
                .unwrap()
                .amplifier,
            1
        );
        assert_eq!(state.awakened_ticks, 12000);
    }

    #[test]
    fn tick_decay_cap_and_amplifier_reset() {
        let cfg = ConduitCageConfig {
            awakened_time_limit_sec: 1, // 20 ticks cap
            ..ConduitCageConfig::default()
        };
        let mut state = MechanicalConduitState::default();
        state.feed_fluid("create:potion", 1000, &[("minecraft:speed", 2)], cfg);
        assert_eq!(state.awakened_ticks, 20);
        assert!(state.insertion_forbidden);

        let actions = state.tick(cfg);
        assert!(actions.contains(&ConduitAction::ApplyEffect {
            mob_effect: "minecraft:speed",
            amplifier: 2
        }));
        assert_eq!(state.awakened_ticks, 19);
        assert!(!state.insertion_forbidden);

        for _ in 0..20 {
            let _ = state.tick(cfg);
        }
        assert_eq!(state.awakened_ticks, 0);
        assert_eq!(state.power_level(), ConduitPowerLevel::Idle);
        // Amplifier resets once expired
        assert_eq!(
            state
                .effects
                .get("create_aquatic_ambitions:speed")
                .unwrap()
                .amplifier,
            0
        );
    }

    #[test]
    fn tick_emits_clear_and_fire_actions() {
        let cfg = ConduitCageConfig::default();
        let mut state = MechanicalConduitState::default();
        state.feed_fluid("minecraft:lava", 1000, &[], cfg);
        state.feed_fluid("minecraft:milk", 1000, &[], cfg);

        let actions = state.tick(cfg);
        assert!(actions.contains(&ConduitAction::SetOnFire));
        assert!(actions.contains(&ConduitAction::ClearEffects));
    }

    #[test]
    fn entity_selection_modes_match_java_instanceof() {
        assert!(EntitySelectionMode::Everyone.matches(EntityKind::PLAYER));
        assert!(EntitySelectionMode::Everyone.matches(EntityKind::FRIENDLY_MOB));
        assert!(EntitySelectionMode::Everyone.matches(EntityKind::MONSTER));
        assert!(EntitySelectionMode::Everyone.matches(EntityKind::NON_MONSTER_ENEMY));
        assert!(EntitySelectionMode::Everyone.matches(EntityKind::OTHER_LIVING));

        assert!(EntitySelectionMode::Players.matches(EntityKind::PLAYER));
        assert!(!EntitySelectionMode::Players.matches(EntityKind::FRIENDLY_MOB));
        assert!(!EntitySelectionMode::Players.matches(EntityKind::MONSTER));

        assert!(EntitySelectionMode::FriendlyMobs.matches(EntityKind::FRIENDLY_MOB));
        assert!(!EntitySelectionMode::FriendlyMobs.matches(EntityKind::PLAYER));
        assert!(!EntitySelectionMode::FriendlyMobs.matches(EntityKind::MONSTER));
        assert!(!EntitySelectionMode::FriendlyMobs.matches(EntityKind::OTHER_LIVING));

        assert!(EntitySelectionMode::PlayersFriendlyMobs.matches(EntityKind::PLAYER));
        assert!(EntitySelectionMode::PlayersFriendlyMobs.matches(EntityKind::FRIENDLY_MOB));
        assert!(!EntitySelectionMode::PlayersFriendlyMobs.matches(EntityKind::MONSTER));

        assert!(EntitySelectionMode::Monsters.matches(EntityKind::MONSTER));
        assert!(EntitySelectionMode::Monsters.matches(EntityKind::NON_MONSTER_ENEMY));
        assert!(!EntitySelectionMode::Monsters.matches(EntityKind::PLAYER));
        assert!(!EntitySelectionMode::Monsters.matches(EntityKind::FRIENDLY_MOB));

        // Cycling loops cleanly through all 5 modes
        let mut m = EntitySelectionMode::Everyone;
        for _ in 0..5 {
            m = m.next();
        }
        assert_eq!(m, EntitySelectionMode::Everyone);

        // Parse variants
        assert_eq!(EntitySelectionMode::parse("monsters"), Some(EntitySelectionMode::Monsters));
        assert_eq!(EntitySelectionMode::parse("3"), Some(EntitySelectionMode::PlayersFriendlyMobs));
        assert_eq!(EntitySelectionMode::parse("unknown"), None);
    }

    #[test]
    fn entity_type_classification() {
        assert_eq!(EntityKind::classify_id("minecraft:player"), EntityKind::PLAYER);
        assert_eq!(EntityKind::classify_id("minecraft:zombie"), EntityKind::MONSTER);
        assert_eq!(EntityKind::classify_id("minecraft:slime"), EntityKind::NON_MONSTER_ENEMY);
        assert_eq!(EntityKind::classify_id("minecraft:cow"), EntityKind::FRIENDLY_MOB);
        assert_eq!(EntityKind::classify_id("minecraft:armor_stand"), EntityKind::OTHER_LIVING);
    }

    #[test]
    fn range_refresh_and_duration_formatting() {
        assert!(is_within_range([0, 0, 0], [31, 0, 0], 32));
        assert!(!is_within_range([0, 0, 0], [32, 0, 0], 32));
        assert!(is_within_range([10, 64, 10], [10, 64, 10], 32));

        assert!(should_refresh_effect(None));
        assert!(should_refresh_effect(Some(209)));
        assert!(!should_refresh_effect(Some(210)));
        assert!(!should_refresh_effect(Some(260)));

        assert_eq!(tick_to_duration(143_990, 144_000), "∞");
        assert_eq!(tick_to_duration(144_000, 144_000), "∞");
        assert_eq!(tick_to_duration(400, 144_000), "00:20");
        assert_eq!(tick_to_duration(1200, 144_000), "01:00");
        assert_eq!(tick_to_duration(72_000, 144_000), "01:00:00");
    }

    #[test]
    fn bucket_mapping() {
        assert_eq!(
            bucket_to_fluid("minecraft:water_bucket"),
            Some(("minecraft:water", "minecraft:bucket"))
        );
        assert_eq!(
            bucket_to_fluid("minecraft:lava_bucket"),
            Some(("minecraft:lava", "minecraft:bucket"))
        );
        assert_eq!(
            bucket_to_fluid("minecraft:milk_bucket"),
            Some(("minecraft:milk", "minecraft:bucket"))
        );
        assert_eq!(bucket_to_fluid("minecraft:bucket"), None);
    }

    #[test]
    fn all_47_channeling_recipes_and_rolls() {
        assert_eq!(CHANNELING_RECIPES.len(), 47);

        let heart = find_channeling_recipe("minecraft:ender_eye").unwrap();
        assert_eq!(roll_channeling_outputs(heart, || 0.99), vec![("minecraft:heart_of_the_sea", 1)]);

        let coral = find_channeling_recipe("minecraft:dead_brain_coral").unwrap();
        assert_eq!(
            roll_channeling_outputs(coral, || 0.1),
            vec![("minecraft:brain_coral", 1), ("minecraft:brain_coral", 1)]
        );
        assert_eq!(
            roll_channeling_outputs(coral, || 0.5),
            vec![("minecraft:brain_coral", 1)]
        );

        let sus = find_channeling_recipe("create_aquatic_ambitions:suspicious_rock").unwrap();
        assert_eq!(
            roll_channeling_outputs(sus, || 0.05),
            vec![
                ("create_aquatic_ambitions:spiky_shell", 1),
                ("minecraft:nautilus_shell", 1)
            ]
        );
        assert_eq!(roll_channeling_outputs(sus, || 0.99), vec![]);

        let flint = find_channeling_recipe("minecraft:flint").unwrap();
        assert_eq!(
            roll_channeling_outputs(flint, || 0.2),
            vec![("minecraft:prismarine_shard", 1)]
        );
        assert_eq!(roll_channeling_outputs(flint, || 0.5), vec![]);
    }

    #[test]
    fn all_20_silkless_coral_drops() {
        assert_eq!(SILKLESS_CORAL_DROPS.len(), 20);
        for coral in SILKLESS_CORAL_DROPS {
            assert_eq!(silkless_coral_drop(coral), Some(*coral));
        }
        assert_eq!(silkless_coral_drop("minecraft:stone"), None);
        assert_eq!(silkless_coral_drop("minecraft:brain_coral_wall_fan"), None);
    }

    #[test]
    fn potion_bottle_mapping_and_feeding() {
        assert_eq!(POTION_BOTTLE_MB, 250);
        assert_eq!(
            potion_id_to_effects("minecraft:strength"),
            &[("minecraft:strength", 0)]
        );
        assert_eq!(
            potion_id_to_effects("minecraft:strong_strength"),
            &[("minecraft:strength", 1)]
        );
        assert_eq!(
            potion_id_to_effects("minecraft:long_night_vision"),
            &[("minecraft:night_vision", 0)]
        );
        assert_eq!(
            potion_id_to_effects("minecraft:strong_turtle_master"),
            &[("minecraft:slowness", 5), ("minecraft:resistance", 3)]
        );
        assert_eq!(potion_id_to_effects("minecraft:water"), &[]);
        assert_eq!(potion_id_to_effects("minecraft:healing"), &[]);
        assert_eq!(potion_id_to_effects("unknown:elixir"), &[]);

        // Feeding a 250mB bottle of strong turtle master adds 75s (1500 ticks) of both effects
        let cfg = ConduitCageConfig::default();
        let mut state = MechanicalConduitState::default();
        let matched = state.feed_fluid(
            "minecraft:potion",
            POTION_BOTTLE_MB,
            potion_id_to_effects("minecraft:strong_turtle_master"),
            cfg,
        );
        assert_eq!(matched, 2);
        assert_eq!(state.awakened_ticks, 1500);
        assert_eq!(
            state
                .effects
                .get("create_aquatic_ambitions:resistance")
                .unwrap()
                .amplifier,
            3
        );
        assert_eq!(
            state
                .effects
                .get("create_aquatic_ambitions:slowness")
                .unwrap()
                .amplifier,
            5
        );
    }

    #[test]
    fn all_channeling_recipe_ids_and_effect_ids_unique() {
        let mut eff_ids = std::collections::BTreeSet::new();
        for def in CONDUIT_EFFECTS {
            assert!(is_valid_id(def.id), "invalid effect id {}", def.id);
            assert!(eff_ids.insert(def.id), "duplicate effect id {}", def.id);
        }
        let mut rec_ids = std::collections::BTreeSet::new();
        for r in CHANNELING_RECIPES {
            assert!(is_valid_id(r.id), "invalid recipe id {}", r.id);
            assert!(is_valid_id(r.input), "invalid input id {}", r.input);
            assert!(rec_ids.insert(r.id), "duplicate recipe id {}", r.id);
            assert!(!r.outputs.is_empty(), "empty outputs for {}", r.id);
            for o in r.outputs {
                assert!(is_valid_id(o.item_id), "invalid output id {}", o.item_id);
                assert!(o.count > 0);
                assert!(o.chance > 0.0 && o.chance <= 1.0);
            }
        }
    }
}
