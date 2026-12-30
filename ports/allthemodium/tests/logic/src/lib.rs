#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_identifier_validation() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id("allthemodium:teleport_pad"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("AllTheModium"));
        assert!(!is_valid_id("allthemodium/ore"));
    }

    #[test]
    fn tier_stats_match_upstream_atm_tier() {
        assert_eq!(Tier::Allthemodium.tool_speed(), 15.0);
        assert_eq!(Tier::Allthemodium.tool_uses(), 9001);
        assert_eq!(Tier::Allthemodium.attack_damage_bonus(), 12.0);
        assert_eq!(Tier::Allthemodium.tool_enchantability(), 85);
        assert_eq!(Tier::Allthemodium.ore_blast_resistance(), 1500.0);

        assert_eq!(Tier::Vibranium.tool_speed(), 16.0);
        assert_eq!(Tier::Vibranium.attack_damage_bonus(), 25.0);
        assert_eq!(Tier::Vibranium.tool_enchantability(), 100);
        assert_eq!(Tier::Vibranium.ore_blast_resistance(), 2500.0);

        assert_eq!(Tier::Unobtainium.tool_speed(), 18.0);
        assert_eq!(Tier::Unobtainium.attack_damage_bonus(), 35.0);
        assert_eq!(Tier::Unobtainium.tool_enchantability(), 125);
        assert_eq!(Tier::Unobtainium.ore_blast_resistance(), 5000.0);

        assert_eq!(Tier::Alloy.tool_speed(), 35.0);
        assert_eq!(Tier::Alloy.attack_damage_bonus(), 65.0);
        assert_eq!(Tier::Alloy.tool_enchantability(), 200);
    }

    #[test]
    fn armor_stats_match_upstream_armor_registries() {
        let atm = armor_stats(Tier::Allthemodium).unwrap();
        assert_eq!((atm.helmet, atm.chestplate, atm.leggings, atm.boots, atm.body), (4, 9, 7, 4, 8));
        assert_eq!(atm.defense_for(ArmorPiece::Helmet), 4);
        assert_eq!(atm.defense_for(ArmorPiece::Chestplate), 9);
        assert_eq!(atm.defense_for(ArmorPiece::Leggings), 7);
        assert_eq!(atm.defense_for(ArmorPiece::Boots), 4);
        assert_eq!(atm.total_defense(), 24);
        assert_eq!(atm.toughness, 5.0);
        assert_eq!(atm.knockback_resistance, 0.5);
        assert_eq!(atm.enchantability, 85);

        let vib = armor_stats(Tier::Vibranium).unwrap();
        assert_eq!((vib.helmet, vib.chestplate, vib.leggings, vib.boots, vib.body), (6, 11, 9, 6, 10));
        assert_eq!(vib.total_defense(), 32);
        assert_eq!(vib.toughness, 9.0);
        assert_eq!(vib.knockback_resistance, 0.8);
        assert_eq!(vib.enchantability, 105);

        let unob = armor_stats(Tier::Unobtainium).unwrap();
        assert_eq!((unob.helmet, unob.chestplate, unob.leggings, unob.boots, unob.body), (8, 13, 11, 8, 12));
        assert_eq!(unob.total_defense(), 40);
        assert_eq!(unob.toughness, 15.0);
        assert_eq!(unob.knockback_resistance, 1.0);
        assert_eq!(unob.enchantability, 125);

        assert!(armor_stats(Tier::Alloy).is_none());
    }

    #[test]
    fn damage_immunities_and_magic_scaling() {
        let none = EquippedAtmArmor::default();
        assert_eq!(evaluate_armor_damage(none, "minecraft:fall"), DamageDecision::Unchanged);
        assert_eq!(evaluate_armor_damage(none, "minecraft:magic"), DamageDecision::Unchanged);

        let boots = EquippedAtmArmor { boots: Some(Tier::Allthemodium), ..none };
        assert_eq!(evaluate_armor_damage(boots, "minecraft:fall"), DamageDecision::Cancel);
        assert_eq!(evaluate_armor_damage(boots, "fall"), DamageDecision::Cancel);
        assert_eq!(evaluate_armor_damage(boots, "minecraft:lava"), DamageDecision::Unchanged);

        let atm_chest = EquippedAtmArmor { chestplate: Some(Tier::Allthemodium), ..none };
        assert_eq!(evaluate_armor_damage(atm_chest, "minecraft:magic"), DamageDecision::Scale(0.5));
        assert_eq!(evaluate_armor_damage(atm_chest, "minecraft:in_fire"), DamageDecision::CancelAndClearFire);
        assert_eq!(evaluate_armor_damage(atm_chest, "minecraft:on_fire"), DamageDecision::CancelAndClearFire);
        assert_eq!(evaluate_armor_damage(atm_chest, "minecraft:lava"), DamageDecision::CancelAndClearFire);
        assert_eq!(evaluate_armor_damage(atm_chest, "minecraft:hot_floor"), DamageDecision::CancelAndClearFire);
        assert_eq!(evaluate_armor_damage(atm_chest, "minecraft:out_of_world"), DamageDecision::Unchanged);

        let vib_chest = EquippedAtmArmor { chestplate: Some(Tier::Vibranium), ..none };
        assert_eq!(evaluate_armor_damage(vib_chest, "minecraft:magic"), DamageDecision::Scale(0.25));
        assert_eq!(evaluate_armor_damage(vib_chest, "minecraft:out_of_world"), DamageDecision::Unchanged);

        let unob_chest = EquippedAtmArmor { chestplate: Some(Tier::Unobtainium), ..none };
        assert_eq!(evaluate_armor_damage(unob_chest, "minecraft:magic"), DamageDecision::Scale(0.1));
        assert_eq!(evaluate_armor_damage(unob_chest, "minecraft:out_of_world"), DamageDecision::Cancel);

        let helmet = EquippedAtmArmor { helmet: Some(Tier::Vibranium), ..none };
        assert_eq!(evaluate_armor_damage(helmet, "minecraft:fly_into_wall"), DamageDecision::Cancel);
        assert_eq!(evaluate_armor_damage(helmet, "minecraft:drown"), DamageDecision::CancelAndRefillAir);
    }

    #[test]
    fn armor_inventory_tick_perks() {
        // Wrong slot never triggers perks.
        assert_eq!(armor_tick_actions(ArmorPiece::Helmet, 0, true, true, true), ArmorTickActions::default());

        let helm_water = armor_tick_actions(ArmorPiece::Helmet, SLOT_HEAD, true, false, false);
        assert!(helm_water.refill_air && helm_water.remove_darkness);

        let helm_dry = armor_tick_actions(ArmorPiece::Helmet, SLOT_HEAD, false, false, false);
        assert!(!helm_dry.refill_air && helm_dry.remove_darkness);

        let chest_fire = armor_tick_actions(ArmorPiece::Chestplate, SLOT_CHEST, false, false, true);
        assert!(chest_fire.clear_fire);

        let legs_water = armor_tick_actions(ArmorPiece::Leggings, SLOT_LEGS, true, false, false);
        assert!(legs_water.remove_wither && legs_water.grant_dolphins_grace);

        let boots_lava = armor_tick_actions(ArmorPiece::Boots, SLOT_FEET, false, true, true);
        assert!(boots_lava.lift_out_of_lava && boots_lava.clear_fire);

        assert_eq!(SOUL_LAVA_FIRE_TICKS, 400);
        assert_eq!(LAVA_BOOTS_LIFT_Y, 0.2);
        assert_eq!(HELMET_WATER_AIR_SUPPLY, 300);
        assert_eq!(LEGGINGS_DOLPHINS_GRACE_TICKS, 100);
        assert_eq!(STRIPPABLE_LOGS.len(), 8);
    }

    #[test]
    fn food_specs_match_mod_foods_and_item_classes() {
        let apple = food_spec("allthemodium:allthemodium_apple").unwrap();
        assert_eq!(apple.nutrition, 20);
        assert_eq!(apple.saturation_modifier, 2.0);
        assert!(apple.always_edible && apple.fast);
        assert_eq!(apple.effects.len(), 2);
        assert_eq!(apple.effects[0].effect_id, "minecraft:regeneration");
        assert_eq!(apple.effects[0].duration_ticks, 600);
        assert_eq!(apple.effects[0].amplifier, 1);

        let carrot = food_spec("allthemodium:allthemodium_carrot").unwrap();
        assert_eq!(carrot.nutrition, 40);
        assert_eq!(carrot.saturation_modifier, 4.0);
        assert_eq!(carrot.effects[0].amplifier, 2);

        let berries = food_spec("allthemodium:ancient_soulberries").unwrap();
        assert_eq!(berries.nutrition, 5);
        assert_eq!(berries.saturation_modifier, 4.0);
        assert_eq!(berries.effects[0].effect_id, "minecraft:night_vision");
        assert_eq!(berries.effects[0].duration_ticks, 1200);
        assert_eq!(berries.effects[0].amplifier, 2);

        assert!(food_spec("minecraft:apple").is_none());
    }

    #[test]
    fn ore_mining_and_teleport_pad_rules() {
        assert!((ore_destroy_progress(true, 10.0) - 0.02).abs() < 1e-6);
        assert!((ore_destroy_progress(false, 10.0) - (5.0 / 1500.0)).abs() < 1e-6);
        assert_eq!(ore_destroy_progress(true, 0.0), 0.0);
        assert_eq!(ore_destroy_progress(true, f32::NAN), 0.0);

        assert!(can_break_ore(true, true, false));
        assert!(can_break_ore(false, false, true));
        assert!(!can_break_ore(false, true, true));
        assert!(!can_break_ore(false, false, false));

        assert!(can_harvest_teleport_pad(false));
        assert!(!can_harvest_teleport_pad(true));

        assert!(should_teleport_pad(true, true, true));
        assert!(!should_teleport_pad(false, true, true));
        assert!(!should_teleport_pad(true, false, true));
        assert!(!should_teleport_pad(true, true, false));

        assert_eq!(teleport_partner("minecraft:overworld"), Some("allthemodium:mining"));
        assert_eq!(teleport_partner("allthemodium:mining"), Some("minecraft:overworld"));
        assert_eq!(teleport_partner("minecraft:the_nether"), Some("allthemodium:the_other"));
        assert_eq!(teleport_partner("allthemodium:the_other"), Some("minecraft:the_nether"));
        assert_eq!(teleport_partner("minecraft:the_end"), Some("allthemodium:the_beyond"));
        assert_eq!(teleport_partner("allthemodium:the_beyond"), Some("minecraft:the_end"));
        assert_eq!(teleport_partner("minecraft:unknown"), None);
    }

    #[test]
    fn log_stripping_and_item_classification() {
        assert_eq!(stripped_log_id("allthemodium:ancient_log_0"), Some("allthemodium:stripped_ancient_log"));
        assert_eq!(stripped_log_id("allthemodium:ancient_log_2"), Some("allthemodium:stripped_ancient_log"));
        assert_eq!(stripped_log_id("allthemodium:demonic_log"), Some("allthemodium:stripped_demonic_log"));
        assert_eq!(stripped_log_id("allthemodium:soul_log"), Some("allthemodium:stripped_soul_log"));
        assert_eq!(stripped_log_id("allthemodium:soul_log_1"), Some("allthemodium:stripped_soul_log"));
        assert_eq!(stripped_log_id("minecraft:oak_log"), None);

        assert_eq!(ARMOR_ITEMS.len(), 12);
        for id in ARMOR_ITEMS {
            assert!(parse_armor_item(id).is_some(), "missing armor parse for {id}");
            assert!(is_indestructible_item(id), "missing indestructible for {id}");
        }
        assert!(is_indestructible_item("allthemodium:alloy_paxel"));
        assert!(is_indestructible_item("allthemodium:unobtainium_pickaxe"));
        assert!(!is_indestructible_item("minecraft:diamond_pickaxe"));

        assert_eq!(ORE_BLOCKS.len(), 5);
        for id in ORE_BLOCKS {
            assert!(is_atm_ore(id), "missing ore check for {id}");
        }
        assert!(!is_atm_ore("minecraft:diamond_ore"));
    }

    #[test]
    fn piglich_stats_and_commands() {
        assert_eq!(PIGLICH_STATS.max_health, 9999.0);
        assert_eq!(PIGLICH_STATS.attack_damage, 12.0);
        assert_eq!(PIGLICH_STATS.armor, 24.0);
        assert_eq!(PIGLICH_STATS.armor_toughness, 24.0);

        assert!(format_command(&["info"]).contains("Allthemodium"));
        assert!(format_command(&["tier", "unobtainium"]).contains("total 40"));
        assert!(format_command(&["tier", "alloy"]).contains("tools only"));
        assert!(format_command(&["tier", "invalid"]).contains("Unknown tier"));
        assert!(format_command(&["dimensions"]).contains("allthemodium:mining"));
        assert!(format_command(&["ores"]).contains("Deep Dark"));
        assert!(format_command(&["armor"]).contains("Piglins neutral"));
    }

    #[test]
    fn tier_aliases_edge_speeds_and_id_lists() {
        assert_eq!(Tier::parse("atm"), Some(Tier::Allthemodium));
        assert_eq!(Tier::parse("VIB"), Some(Tier::Vibranium));
        assert_eq!(Tier::parse(" unob "), Some(Tier::Unobtainium));
        assert_eq!(Tier::parse("alloy"), Some(Tier::Alloy));
        assert_eq!(Tier::parse("netherite"), None);

        assert_eq!(ore_destroy_progress(true, 0.0), 0.0);
        assert_eq!(ore_destroy_progress(true, -5.0), 0.0);
        assert_eq!(ore_destroy_progress(true, f32::NAN), 0.0);
        assert_eq!(ore_destroy_progress(true, f32::INFINITY), 0.0);
        assert!((ore_destroy_progress(true, 20.0) - (10.0 / 250.0)).abs() < 1e-6);
        assert!((ore_destroy_progress(false, 20.0) - (10.0 / 1500.0)).abs() < 1e-6);

        assert_eq!(TOOL_ITEMS.len(), 30);
        assert_eq!(STRIPPABLE_LOGS.len(), 8);
        for id in TOOL_ITEMS
            .iter()
            .chain(ARMOR_ITEMS.iter())
            .chain(ORE_BLOCKS.iter())
            .chain(STRIPPABLE_LOGS.iter())
        {
            assert!(is_valid_id(id), "invalid id {id}");
        }
        assert_eq!(Tier::Allthemodium.chestplate_magic_multiplier(), 0.5);
        assert_eq!(Tier::Vibranium.chestplate_magic_multiplier(), 0.25);
        assert_eq!(Tier::Unobtainium.chestplate_magic_multiplier(), 0.1);
    }
}
