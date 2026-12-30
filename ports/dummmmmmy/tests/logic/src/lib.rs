#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn identifiers_and_prefix_stripping() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(DUMMY_ITEM_ID));
        assert!(is_valid_id(DUMMY_ENTITY_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad:ID"));
        assert!(!is_valid_id("has space"));
        assert_eq!(strip_minecraft_ns("minecraft:smite"), "smite");
        assert_eq!(strip_minecraft_ns("dummmmmmy:true"), "dummmmmmy:true");
    }

    #[test]
    fn mob_type_classification_and_traits() {
        let undead = DummyMobType::from_head_item("minecraft:zombie_head");
        assert_eq!(undead, DummyMobType::Undead);
        assert!(undead.is_inverted_heal_and_harm());
        assert!(undead.ignores_poison_and_regen());
        assert!(undead.is_vulnerable_to("minecraft:smite"));
        assert!(!undead.is_vulnerable_to("minecraft:bane_of_arthropods"));

        let skel = DummyMobType::from_head_item("minecraft:skeleton_skull");
        let wskel = DummyMobType::from_head_item("minecraft:wither_skeleton_skull");
        assert_eq!(skel, DummyMobType::Undead);
        assert_eq!(wskel, DummyMobType::Undead);

        let aquatic = DummyMobType::from_head_item("minecraft:turtle_helmet");
        assert_eq!(aquatic, DummyMobType::Aquatic);
        assert!(aquatic.is_vulnerable_to("minecraft:impaling"));

        let arthropod = DummyMobType::from_head_item("minecraft:dragon_head");
        assert_eq!(arthropod, DummyMobType::Arthropod);
        assert!(arthropod.is_vulnerable_to("minecraft:bane_of_arthropods"));

        let nether = DummyMobType::from_head_item("minecraft:piglin_head");
        assert_eq!(nether, DummyMobType::NetherMob);
        assert!(nether.freeze_hurts_extra());

        let scarecrow = DummyMobType::from_head_item("minecraft:carved_pumpkin");
        assert_eq!(scarecrow, DummyMobType::Scarecrow);
        assert!(scarecrow.can_scare());
        assert_eq!(
            DummyMobType::from_head_item("minecraft:jack_o_lantern"),
            DummyMobType::Scarecrow
        );

        let decoy = DummyMobType::from_head_item("minecraft:player_head");
        assert_eq!(decoy, DummyMobType::Decoy);
        assert!(decoy.can_attract());

        assert_eq!(
            DummyMobType::from_head_item("minecraft:iron_helmet"),
            DummyMobType::Undefined
        );
    }

    #[test]
    fn item_classification_and_slot_bands() {
        assert_eq!(armor_slot_for_item("minecraft:diamond_helmet"), Some(DummySlot::Head));
        assert_eq!(armor_slot_for_item("minecraft:elytra"), Some(DummySlot::Chest));
        assert_eq!(armor_slot_for_item("minecraft:iron_leggings"), Some(DummySlot::Legs));
        assert_eq!(armor_slot_for_item("minecraft:golden_boots"), Some(DummySlot::Feet));
        assert_eq!(armor_slot_for_item("minecraft:red_banner"), Some(DummySlot::OffHand));
        assert_eq!(armor_slot_for_item("minecraft:shield"), Some(DummySlot::MainHand));
        assert_eq!(armor_slot_for_item("minecraft:stick"), None);

        assert!(is_banner_item("minecraft:white_banner"));
        assert!(!is_banner_item("minecraft:white_wool"));
        assert!(is_shears_item("minecraft:shears"));
        assert!(is_shield_item("minecraft:shield"));
        assert!(is_axe_item("minecraft:netherite_axe"));
        assert!(!is_axe_item("minecraft:diamond_pickaxe"));
        assert!(is_wither_boss_entity("minecraft:wither"));
        assert!(!is_wither_boss_entity("minecraft:wither_skeleton"));
        assert!(is_poison_or_regen_effect("minecraft:poison"));
        assert!(is_poison_or_regen_effect("minecraft:regeneration"));
        assert!(!is_poison_or_regen_effect("minecraft:speed"));

        // Height bands matching TargetDummyEntity.getClickedSlot
        assert_eq!(clicked_slot(0.2, |_| true), DummySlot::Feet);
        assert_eq!(clicked_slot(1.2, |_| true), DummySlot::Chest);
        assert_eq!(clicked_slot(0.7, |_| true), DummySlot::Legs);
        assert_eq!(clicked_slot(1.8, |_| true), DummySlot::Head);
        assert_eq!(clicked_slot(1.8, |s| s == DummySlot::MainHand), DummySlot::MainHand);
        assert_eq!(clicked_slot(1.8, |s| s == DummySlot::OffHand), DummySlot::OffHand);
    }

    #[test]
    fn yaw_snapping_and_custom_hp_parsing() {
        assert_eq!(snap_dummy_yaw(0.0), -180.0);
        assert_eq!(snap_dummy_yaw(180.0), 0.0);
        assert_eq!(snap_dummy_yaw(90.0), -90.0);
        assert_eq!(snap_dummy_yaw(-90.0), 90.0);
        assert_eq!(wrap_degrees(370.0), 10.0);
        assert_eq!(wrap_degrees(-190.0), 170.0);

        assert_eq!(parse_custom_max_health("1"), Some(1));
        assert_eq!(parse_custom_max_health(" 500 "), Some(500));
        assert_eq!(parse_custom_max_health("9999"), Some(9999));
        assert_eq!(parse_custom_max_health("0"), None);
        assert_eq!(parse_custom_max_health("10000"), None);
        assert_eq!(parse_custom_max_health("-5"), None);
        assert_eq!(parse_custom_max_health("Target Dummy"), None);
    }

    #[test]
    fn damage_type_colors_match_client_configs() {
        assert_eq!(damage_type_color("minecraft:generic", false, CritMode::Color), COLOR_GENERIC);
        assert_eq!(damage_type_color("minecraft:generic", true, CritMode::Color), COLOR_CRIT);
        assert_eq!(damage_type_color("minecraft:generic", true, CritMode::Off), COLOR_GENERIC);
        assert_eq!(damage_type_color(TRUE_DAMAGE_ID, false, CritMode::Off), COLOR_TRUE);
        assert_eq!(damage_type_color(CRITICAL_DAMAGE_ID, false, CritMode::Off), COLOR_CRIT);
        assert_eq!(damage_type_color("attributeslib:bleeding", false, CritMode::Off), COLOR_BLEED);
        assert_eq!(damage_type_color("minecraft:trident", false, CritMode::Off), COLOR_TRIDENT);
        assert_eq!(damage_type_color("minecraft:dragon_breath", false, CritMode::Off), COLOR_DRAGON);
        assert_eq!(damage_type_color("minecraft:sonic_boom", false, CritMode::Off), COLOR_WARDEN);
        assert_eq!(damage_type_color("minecraft:wind_charge", false, CritMode::Off), COLOR_WIND);
        assert_eq!(damage_type_color("minecraft:cactus", false, CritMode::Off), COLOR_THORN);
        assert_eq!(damage_type_color("minecraft:on_fire", false, CritMode::Off), COLOR_FIRE);
        assert_eq!(damage_type_color("minecraft:explosion", false, CritMode::Off), COLOR_EXPLOSION);
        assert_eq!(damage_type_color("minecraft:freeze", false, CritMode::Off), COLOR_FREEZING);
        assert_eq!(damage_type_color("minecraft:wither", false, CritMode::Off), COLOR_WITHER);
        assert_eq!(damage_type_color("minecraft:lightning_bolt", false, CritMode::Off), COLOR_LIGHTNING);
        assert_eq!(damage_type_color("minecraft:drown", false, CritMode::Off), COLOR_DROWNING);
        assert_eq!(damage_type_color("minecraft:magic", false, CritMode::Off), COLOR_MAGIC);
    }

    #[test]
    fn crit_packing_and_number_formatting() {
        let packed = CritMode::encode_int_float_to_double(1, 1.5);
        assert_eq!(CritMode::extract_int_part(packed), 1);
        assert_eq!(CritMode::extract_float_part(packed), 1.5);

        assert_eq!(format_decimal(12.0, 2), "12");
        assert_eq!(format_decimal(12.50, 2), "12.5");
        assert_eq!(format_decimal(-0.0, 2), "0");
        assert_eq!(format_decimal(f32::NAN, 2), "0");

        assert_eq!(format_damage_number(8.0, false, None, CritMode::ColorAndMultiplier), "8");
        assert_eq!(format_damage_number(8.0, true, None, CritMode::ColorAndMultiplier), "4");
        assert_eq!(format_damage_number(-6.0, false, None, CritMode::ColorAndMultiplier), "+6");
        assert_eq!(
            format_damage_number(12.0, false, Some(1.5), CritMode::ColorAndMultiplier),
            "12 x1.5"
        );
        assert_eq!(format_damage_number(12.0, false, Some(1.5), CritMode::Color), "12");

        assert_eq!(format_combat_readout("Dummy", 0.0, 0.0), None);
        assert_eq!(
            format_combat_readout("Dummy", 10.5, 0.0).as_deref(),
            Some("Dummy: DPS: 10.5")
        );
        assert_eq!(
            format_combat_readout("Dummy", 0.0, 4.0).as_deref(),
            Some("Dummy: HPS: 4")
        );
        assert_eq!(
            format_combat_readout("Dummy", 10.5, 4.0).as_deref(),
            Some("Dummy: DPS: 10.5 | HPS: 4")
        );
    }

    #[test]
    fn target_power_xp_and_recipients() {
        assert_eq!(target_block_power(10.0, 20.0), 7);
        assert_eq!(target_block_power(100.0, 20.0), 15);
        assert_eq!(target_block_power(0.1, 200.0), 1);
        assert_eq!(target_block_power(5.0, 0.0), 1);

        assert_eq!(xp_drop_amount(10.0, 0.0), 0);
        assert_eq!(xp_drop_amount(10.0, 0.5), 5);
        assert_eq!(xp_drop_amount(7.0, 0.5), 3);

        assert_eq!(damage_number_recipients(NumberDisplayMode::None, true), NumberRecipients::None);
        assert_eq!(
            damage_number_recipients(NumberDisplayMode::AllEntities, false),
            NumberRecipients::AllTracking
        );
        assert_eq!(
            damage_number_recipients(NumberDisplayMode::AllPlayers, false),
            NumberRecipients::None
        );
        assert_eq!(
            damage_number_recipients(NumberDisplayMode::LocalPlayer, true),
            NumberRecipients::AttackerOnly
        );
        assert_eq!(
            healing_number_recipients(NumberDisplayMode::LocalPlayer, true),
            NumberRecipients::AttackerOnly
        );
        assert_eq!(
            healing_number_recipients(NumberDisplayMode::AllPlayers, false),
            NumberRecipients::None
        );
    }

    #[test]
    fn config_updates_and_validation() {
        let mut cfg = DummyConfig::default();
        assert!(apply_config_setting(&mut cfg, "dps_mode", "static").is_ok());
        assert_eq!(cfg.dps_mode, DpsMode::Static);
        assert!(apply_config_setting(&mut cfg, "damage_mode", "local_player").is_ok());
        assert_eq!(cfg.damage_mode, NumberDisplayMode::LocalPlayer);
        assert!(apply_config_setting(&mut cfg, "healing_mode", "all_entities").is_ok());
        assert_eq!(cfg.healing_mode, NumberDisplayMode::AllEntities);
        assert!(apply_config_setting(&mut cfg, "crit_mode", "color").is_ok());
        assert_eq!(cfg.crit_mode, CritMode::Color);
        assert!(apply_config_setting(&mut cfg, "boss_color", "red").is_ok());
        assert_eq!(cfg.boss_health_color, BossColor::Red);
        assert!(apply_config_setting(&mut cfg, "boss_health", "500").is_ok());
        assert_eq!(cfg.boss_health, 500);
        assert!(apply_config_setting(&mut cfg, "show_hearts", "true").is_ok());
        assert!(cfg.show_hearts);
        assert!(apply_config_setting(&mut cfg, "scare_radius", "24").is_ok());
        assert_eq!(cfg.scare_radius, 24);
        assert!(apply_config_setting(&mut cfg, "xp_per_damage", "0.25").is_ok());
        assert_eq!(cfg.xp_per_damage_on_hit, 0.25);

        assert!(apply_config_setting(&mut cfg, "boss_health", "0").is_err());
        assert!(apply_config_setting(&mut cfg, "scare_radius", "101").is_err());
        assert!(apply_config_setting(&mut cfg, "xp_per_damage", "-1").is_err());
        assert!(apply_config_setting(&mut cfg, "unknown_key", "1").is_err());

        let summary = format_config_summary(&cfg);
        assert!(summary.contains("dps_mode=static"));
        assert!(summary.contains("boss_health=500"));
        assert!(summary.contains("boss_color=red"));
    }

    #[test]
    fn dummy_combat_dps_boss_recharge_and_shield_lifecycle() {
        let cfg = DummyConfig::default();
        let mut d = DummyState::new(1, "minecraft:overworld", [0.0, 64.0, 0.0], 100.0);
        assert!(d.has_infinite_health());

        // Normal hit keeps infinite health.
        let hit = d
            .record_hit(10, 20.0, "minecraft:player_attack", None, &cfg)
            .expect("hit recorded");
        assert_eq!(hit.new_health, 100.0);
        assert!(!hit.started_recharge);
        assert_eq!(hit.target_power, 3);

        // Next tick emits dynamic DPS action bar if a player is tracked.
        d.track_player(42);
        let actions = d.tick(11, &cfg);
        assert_eq!(actions.dps_messages.len(), 1);
        assert!(actions.dps_messages[0].1.contains("DPS:"));
        assert!(actions.set_nameplate.is_some());

        // Boss mode with tracked player loses HP and enters 160-tick recharge at 0 HP.
        d.reset();
        d.boss = true;
        d.track_player(99);
        assert!(!d.has_infinite_health());
        let lethal = d
            .record_hit(20, 120.0, "minecraft:player_attack", Some(1.5), &cfg)
            .expect("lethal hit");
        assert!(lethal.started_recharge);
        assert!(d.is_recharging());
        assert_eq!(lethal.new_health, 0.0);
        // Hits during recharge are ignored.
        assert!(d
            .record_hit(21, 10.0, "minecraft:player_attack", None, &cfg)
            .is_none());

        for t in 21..=20 + HEALTH_RECHARGE_TICKS as u64 {
            d.tick(t, &cfg);
        }
        assert!(!d.is_recharging());
        assert_eq!(d.current_health, 100.0);
        assert_eq!(d.total_damage, 0.0);

        // Shield disable countdown.
        assert!(d.is_blocking(true));
        d.disable_shield();
        assert!(!d.is_blocking(true));
        assert_eq!(d.shield_cooldown, SHIELD_COOLDOWN_TICKS);
        for t in 200..200 + SHIELD_COOLDOWN_TICKS as u64 {
            d.tick(t, &cfg);
        }
        assert!(d.is_blocking(true));
    }

    #[test]
    fn scarecrow_filter_and_geometry_helpers() {
        let mut cfg = DummyConfig::default();
        assert!(can_be_scared_by_scarecrow("minecraft:cow", true, &cfg));
        assert!(!can_be_scared_by_scarecrow("minecraft:zombie", false, &cfg));

        cfg.mobs_whitelist.push("minecraft:creeper".to_string());
        cfg.mobs_blacklist.push("minecraft:cow".to_string());
        assert!(can_be_scared_by_scarecrow("minecraft:creeper", false, &cfg));
        assert!(!can_be_scared_by_scarecrow("minecraft:cow", true, &cfg));

        cfg.scarecrow = false;
        assert!(!can_be_scared_by_scarecrow("minecraft:creeper", false, &cfg));

        assert!(is_within_radius([0.0, 0.0, 0.0], [6.0, 8.0, 0.0], 10.0));
        assert!(!is_within_radius([0.0, 0.0, 0.0], [6.0, 8.1, 0.0], 10.0));
        assert_eq!(offset_pos_vec([1, 64, 2], [0, 1, 0]), [1, 65, 2]);
        assert_eq!(offset_pos_vec([1, 64, 2], [0, -1, 0]), [1, 63, 2]);
    }

    #[test]
    fn healing_and_combat_idle_timeout() {
        let mut cfg = DummyConfig::default();
        cfg.dps_mode = DpsMode::Static;
        let mut d = DummyState::new(5, "minecraft:overworld", [0.0, 64.0, 0.0], 100.0);
        d.boss = true;
        d.track_player(7);
        d.record_hit(10, 40.0, "minecraft:player_attack", None, &cfg);
        let heal_text = d.record_heal(15, 10.0, &cfg).expect("heal recorded");
        assert_eq!(heal_text, "+10");
        assert_eq!(d.current_health, 70.0);

        // After COMBAT_IDLE_TICKS without activity, combat ends and emits final Static readout.
        let end_actions = d.tick(15 + COMBAT_IDLE_TICKS + 1, &cfg);
        assert!(end_actions.clear_nameplate);
        assert_eq!(end_actions.dps_messages.len(), 1);
        assert!(end_actions.dps_messages[0].1.contains("HPS:"));
        assert_eq!(d.total_damage, 0.0);
    }

    #[test]
    fn freeze_multiplier_dispense_yaw_and_durability_rules() {
        assert_eq!(freeze_damage_amount(1.0, DummyMobType::NetherMob, "minecraft:freeze"), 5.0);
        assert_eq!(freeze_damage_amount(1.0, DummyMobType::Undead, "minecraft:freeze"), 1.0);
        assert_eq!(freeze_damage_amount(3.0, DummyMobType::NetherMob, "minecraft:on_fire"), 3.0);
        assert_eq!(freeze_damage_amount(0.0, DummyMobType::NetherMob, "minecraft:freeze"), 0.0);

        assert_eq!(dispense_yaw(0, 1), 0.0);
        assert_eq!(dispense_yaw(-1, 0), 90.0);
        assert_eq!(dispense_yaw(0, -1), 180.0);
        assert_eq!(dispense_yaw(1, 0), -90.0);
        assert_eq!(dispense_yaw(0, 0), 0.0);

        let mut cfg = DummyConfig::default();
        assert!(should_cancel_durability(
            &cfg,
            Some((10, "minecraft:diamond_sword")),
            10,
            "minecraft:diamond_sword"
        ));
        assert!(!should_cancel_durability(
            &cfg,
            Some((10, "minecraft:diamond_sword")),
            11,
            "minecraft:diamond_sword"
        ));
        assert!(!should_cancel_durability(
            &cfg,
            Some((10, "minecraft:diamond_sword")),
            10,
            "minecraft:iron_axe"
        ));
        cfg.disable_equipment_damage = false;
        assert!(!should_cancel_durability(
            &cfg,
            Some((10, "minecraft:diamond_sword")),
            10,
            "minecraft:diamond_sword"
        ));
    }

    #[test]
    fn target_block_debounce_and_replaceable_blocks() {
        let cfg = DummyConfig::default();
        let mut d = DummyState::new(9, "minecraft:overworld", [0.0, 64.0, 0.0], 100.0);
        let h1 = d.record_hit(10, 20.0, "minecraft:player_attack", None, &cfg).unwrap();
        assert!(h1.update_target_block);
        let h2 = d.record_hit(12, 50.0, "minecraft:player_attack", None, &cfg).unwrap();
        assert!(!h2.update_target_block);
        let reset = d.tick(10 + TARGET_BLOCK_RESET_TICKS, &cfg);
        assert!(reset.reset_target_block);
        let h3 = d.record_hit(10 + TARGET_BLOCK_RESET_TICKS + 1, 10.0, "minecraft:player_attack", None, &cfg).unwrap();
        assert!(h3.update_target_block);

        assert!(is_replaceable_block_id("minecraft:air"));
        assert!(is_replaceable_block_id("minecraft:dead_bush"));
        assert!(is_replaceable_block_id("minecraft:seagrass"));
        assert!(is_replaceable_block_id("minecraft:vine"));
        assert!(!is_replaceable_block_id("minecraft:stone"));
    }

    #[test]
    fn scarecrow_list_config_updates() {
        let mut cfg = DummyConfig::default();
        assert!(apply_config_setting(&mut cfg, "mobs_whitelist", "minecraft:creeper,minecraft:skeleton").is_ok());
        assert_eq!(cfg.mobs_whitelist, vec!["minecraft:creeper", "minecraft:skeleton"]);
        assert!(can_be_scared_by_scarecrow("minecraft:creeper", false, &cfg));
        assert!(apply_config_setting(&mut cfg, "mobs_blacklist", "minecraft:cow").is_ok());
        assert!(!can_be_scared_by_scarecrow("minecraft:cow", true, &cfg));
        assert!(apply_config_setting(&mut cfg, "mobs_whitelist", "none").is_ok());
        assert!(cfg.mobs_whitelist.is_empty());
        assert!(apply_config_setting(&mut cfg, "mobs_whitelist", "Bad Id").is_err());
        let summary = format_config_summary(&cfg);
        assert!(summary.contains("whitelist=none"));
        assert!(summary.contains("blacklist=minecraft:cow"));
    }
}
