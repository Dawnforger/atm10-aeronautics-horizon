#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn config_defaults_match_upstream() {
        let cfg = TrophyConfig::default();
        assert!(!cfg.drop_from_players);
        assert!(cfg.drop_from_mobs);
        assert!(cfg.apply_looting);
        assert!(cfg.allow_fake_player);
        assert_eq!(cfg.drop_chance_players, 1.0);
        assert_eq!(cfg.drop_chance_boss, 0.2);
        assert_eq!(cfg.drop_chance_mobs, 0.02);
        assert!(cfg.allow_non_op_edit);
        assert_eq!(cfg.max_size, 20.0);
        assert_eq!(cfg.max_y_offset, 2000.0);
        assert_eq!(cfg.default_base_block, "minecraft:smooth_stone_slab");
        assert_eq!(cfg.default_y_offset, 0.5);
        assert_eq!(cfg.default_scale, 0.5);
    }

    #[test]
    fn config_set_field_validates_bounds() {
        let mut cfg = TrophyConfig::default();
        assert!(cfg.set_field("dropFromPlayers", "true").is_ok());
        assert!(cfg.drop_from_players);
        assert!(cfg.set_field("drop_chance_mobs", "0.25").is_ok());
        assert!((cfg.drop_chance_mobs - 0.25).abs() < 1e-9);
        assert!(cfg.set_field("dropChanceBoss", "1.5").is_err());
        assert!(cfg.set_field("maxSize", "-1").is_err());
        assert!(cfg.set_field("defaultBaseBlock", "oak_slab").is_ok());
        assert_eq!(cfg.default_base_block, "minecraft:oak_slab");
        assert!(cfg.set_field("nonexistent", "1").is_err());
        assert_eq!(cfg.summary_lines().len(), 3);
    }

    #[test]
    fn pose_cycle_and_parsing() {
        assert_eq!(TrophyPose::Standing.next(), TrophyPose::Sitting);
        assert_eq!(TrophyPose::Sitting.next(), TrophyPose::Flying);
        assert_eq!(TrophyPose::Flying.next(), TrophyPose::Standing);
        assert_eq!(TrophyPose::Standing.prev(), TrophyPose::Flying);
        assert_eq!(TrophyPose::from_pose_str("FALL_FLYING"), TrophyPose::Flying);
        assert_eq!(TrophyPose::from_pose_str("unknown"), TrophyPose::Standing);
        assert!(TrophyPose::parse_strict("sitting").is_ok());
        assert!(TrophyPose::parse_strict("dancing").is_err());
    }

    #[test]
    fn entity_properties_overrides_match_datamap() {
        let cfg = TrophyConfig::default();
        let dragon = TrophyData::for_entity("minecraft:ender_dragon", None, &cfg, false, false, None);
        assert_eq!(dragon.offset_y, 0.8);
        assert_eq!(dragon.rot_x, 180.0);
        assert_eq!(dragon.scale, 0.1);
        assert_eq!(dragon.display_name(), "Ender Dragon Trophy");

        let ghast = TrophyData::for_entity("ghast", None, &cfg, false, false, None);
        assert_eq!(ghast.offset_y, 1.4);
        assert_eq!(ghast.scale, 0.4);

        let squid = TrophyData::for_entity("minecraft:glow_squid", None, &cfg, false, false, None);
        assert_eq!(squid.offset_y, 0.7);
        assert_eq!(squid.rot_x, 70.0);
        assert_eq!(squid.scale, 0.4);

        let zombie = TrophyData::for_entity("minecraft:zombie", None, &cfg, true, false, None);
        assert_eq!(zombie.offset_y, 0.5);
        assert_eq!(zombie.scale, 0.5);
        assert!(zombie.baby);
    }

    #[test]
    fn player_and_item_trophy_creation() {
        let cfg = TrophyConfig::default();
        let p = TrophyData::for_player("LobsterJonn", &cfg);
        assert_eq!(p.trophy_type, TrophyType::Entity);
        assert_eq!(p.entity_type.as_deref(), Some(PLAYER_ENTITY_TYPE));
        assert_eq!(p.display_name(), "LobsterJonn Trophy");

        let i = TrophyData::for_item("diamond_sword", None, Some("oak_slab"), true, &cfg);
        assert_eq!(i.trophy_type, TrophyType::Item);
        assert_eq!(i.item_id.as_deref(), Some("minecraft:diamond_sword"));
        assert_eq!(i.base_block, "minecraft:oak_slab");
        assert!(i.spin);
        assert_eq!(i.display_name(), "Diamond Sword Trophy");

        let d = TrophyData::default_item();
        assert_eq!(d.display_name(), "Trophy");
    }

    #[test]
    fn edit_clamping_and_permissions() {
        let mut cfg = TrophyConfig::default();
        assert!(TrophyData::can_edit(&cfg, 0));
        cfg.allow_non_op_edit = false;
        assert!(!TrophyData::can_edit(&cfg, 0));
        assert!(TrophyData::can_edit(&cfg, 2));

        let mut t = TrophyData::for_entity("minecraft:pig", None, &cfg, false, false, None);
        assert!(t.apply_edit("scale", "999", &cfg).is_ok());
        assert_eq!(t.scale, 20.0);
        assert!(t.apply_edit("offsetY", "-5", &cfg).is_ok());
        assert_eq!(t.offset_y, 0.0);
        assert!(t.apply_edit("rotY", "-45", &cfg).is_ok());
        assert_eq!(t.rot_y, 315.0);
        assert!(t.apply_edit("pose", "flying", &cfg).is_ok());
        assert_eq!(t.pose, TrophyPose::Flying);
        assert!(t.apply_edit("spin", "true", &cfg).is_ok());
        assert!(t.spin);
        assert!(t.apply_edit("bogus", "1", &cfg).is_err());
    }

    #[test]
    fn equip_armor_and_hands() {
        let cfg = TrophyConfig::default();
        let mut ent = TrophyData::for_entity("minecraft:skeleton", None, &cfg, false, false, None);
        assert_eq!(armor_slot_for_item("minecraft:diamond_boots"), Some(0));
        assert_eq!(armor_slot_for_item("minecraft:iron_leggings"), Some(1));
        assert_eq!(armor_slot_for_item("minecraft:netherite_chestplate"), Some(2));
        assert_eq!(armor_slot_for_item("minecraft:golden_helmet"), Some(3));
        assert_eq!(armor_slot_for_item("minecraft:apple"), None);

        assert_eq!(ent.equip_armor_slot(3, "minecraft:iron_helmet").unwrap(), None);
        assert_eq!(
            ent.equip_armor_slot(3, "minecraft:diamond_helmet").unwrap(),
            Some("minecraft:iron_helmet".to_owned())
        );
        assert_eq!(ent.equip_hand_slot(false, "minecraft:iron_sword").unwrap(), None);
        assert_eq!(ent.equip_hand_slot(true, "minecraft:shield").unwrap(), None);
        assert!(ent.summary_lines().iter().any(|l| l.contains("gear:")));

        let mut item_trophy = TrophyData::default_item();
        assert!(item_trophy.equip_armor_slot(3, "minecraft:iron_helmet").is_err());
        assert!(item_trophy.equip_hand_slot(false, "minecraft:iron_sword").is_err());
    }

    #[test]
    fn drop_chance_and_looting_math_match_upstream() {
        let cfg = TrophyConfig::default();
        assert_eq!(drop_chance_for_entity("minecraft:ender_dragon", false, &cfg), 1.0);
        assert_eq!(drop_chance_for_entity("minecraft:wither", false, &cfg), 0.2);
        assert_eq!(drop_chance_for_entity("minecraft:pig", true, &cfg), 0.2);
        assert_eq!(drop_chance_for_entity("minecraft:pig", false, &cfg), 0.02);

        // No looting => 1 roll.
        let mut rolls = 0;
        let dropped = roll_mob_drop(0.5, false, 3, || {
            rolls += 1;
            0.9
        });
        assert!(!dropped);
        assert_eq!(rolls, 1);

        // Looting III => 1 initial + (1 + 3) = 5 total rolls.
        rolls = 0;
        let dropped = roll_mob_drop(0.5, true, 3, || {
            rolls += 1;
            0.9
        });
        assert!(!dropped);
        assert_eq!(rolls, 5);

        // Succeeds on the final roll.
        let mut idx = 0;
        let dropped = roll_mob_drop(0.1, true, 1, || {
            idx += 1;
            if idx == 3 { 0.05 } else { 0.9 }
        });
        assert!(dropped);
        assert_eq!(idx, 3);

        // Analytical effective probabilities.
        assert!((effective_drop_probability(0.02, false, 0) - 0.02).abs() < 1e-12);
        assert!((effective_drop_probability(0.02, true, 0) - (1.0 - 0.98_f64.powi(2))).abs() < 1e-12);
        assert!((effective_drop_probability(0.02, true, 3) - (1.0 - 0.98_f64.powi(5))).abs() < 1e-12);
        assert_eq!(effective_drop_probability(1.0, true, 3), 1.0);
        assert_eq!(effective_drop_probability(0.0, true, 3), 0.0);
    }

    #[test]
    fn player_kill_drop_rules() {
        let mut cfg = TrophyConfig::default();
        assert!(!should_drop_from_player_kill(&cfg, true, false, || 0.0));
        cfg.drop_from_players = true;
        assert!(should_drop_from_player_kill(&cfg, true, false, || 0.5));
        assert!(!should_drop_from_player_kill(&cfg, true, true, || 0.0));
        assert!(!should_drop_from_player_kill(&cfg, false, false, || 0.0));
    }

    #[test]
    fn redstone_sounds_match_upstream() {
        assert_eq!(
            redstone_sound_for_entity("minecraft:creeper", false, false),
            Some("minecraft:entity.creeper.primed")
        );
        assert_eq!(
            redstone_sound_for_entity("minecraft:ender_dragon", false, false),
            Some("minecraft:entity.ender_dragon.growl")
        );
        assert_eq!(
            redstone_sound_for_entity("minecraft:bee", false, false),
            Some("minecraft:block.beehive.work")
        );
        assert_eq!(
            redstone_sound_for_entity("minecraft:ghast", false, true),
            Some("minecraft:entity.ghast.shoot")
        );
        assert_eq!(
            redstone_sound_for_entity("minecraft:ghast", false, false),
            Some("minecraft:entity.ghast.warn")
        );
        assert_eq!(
            redstone_sound_for_entity("minecraft:goat", true, false),
            Some("minecraft:entity.goat.screaming.ambient")
        );
        assert_eq!(
            redstone_sound_for_entity("minecraft:goat", false, false),
            Some("minecraft:entity.goat.ambient")
        );
        assert_eq!(redstone_sound_for_entity("mod:custom_thing", false, false), None);
    }

    #[test]
    fn item_trophy_recipe_matching() {
        let is_slab = |s: &str| is_slab_id(s);
        let is_nugget = |s: &str| s == "minecraft:iron_nugget";
        let is_dust = |s: &str| s == "minecraft:redstone";

        // 3x2 without spin
        let grid_3x2 = [
            None,
            Some("minecraft:diamond_sword"),
            None,
            Some("minecraft:iron_nugget"),
            Some("minecraft:oak_slab"),
            Some("minecraft:iron_nugget"),
        ];
        let m = match_item_trophy_recipe(3, 2, &grid_3x2, true, true, is_slab, is_nugget, is_dust)
            .expect("3x2 should match");
        assert_eq!(m.subject_item, "minecraft:diamond_sword");
        assert_eq!(m.base_block, "minecraft:oak_slab");
        assert!(!m.spin);

        // 3x3 with spin
        let grid_3x3 = [
            None,
            Some("minecraft:nether_star"),
            None,
            Some("minecraft:iron_nugget"),
            Some("minecraft:smooth_stone_slab"),
            Some("minecraft:iron_nugget"),
            None,
            Some("minecraft:redstone"),
            None,
        ];
        let m = match_item_trophy_recipe(3, 3, &grid_3x3, true, true, is_slab, is_nugget, is_dust)
            .expect("3x3 should match");
        assert!(m.spin);
        assert_eq!(m.subject_item, "minecraft:nether_star");

        // Rejects trophy inside trophy
        let nested = [
            None,
            Some(TROPHY_BLOCK_ID),
            None,
            Some("minecraft:iron_nugget"),
            Some("minecraft:oak_slab"),
            Some("minecraft:iron_nugget"),
        ];
        assert!(match_item_trophy_recipe(3, 2, &nested, true, true, is_slab, is_nugget, is_dust).is_none());

        // Rejects invalid base
        let bad_base = [
            None,
            Some("minecraft:apple"),
            None,
            Some("minecraft:iron_nugget"),
            Some("minecraft:stone"),
            Some("minecraft:iron_nugget"),
        ];
        assert!(match_item_trophy_recipe(3, 2, &bad_base, true, true, is_slab, is_nugget, is_dust).is_none());

        // Untrimmed 3x3 grid with bottom row empty matches as non-spinning!
        let untrimmed_3x3 = [
            None,
            Some("minecraft:emerald"),
            None,
            Some("minecraft:iron_nugget"),
            Some("minecraft:tuff_brick_slab"),
            Some("minecraft:iron_nugget"),
            None,
            None,
            None,
        ];
        let m = match_item_trophy_recipe(3, 3, &untrimmed_3x3, true, true, is_slab, is_nugget, is_dust)
            .expect("untrimmed 3x3 without spin row should match");
        assert!(!m.spin);
        assert_eq!(m.subject_item, "minecraft:emerald");
        assert_eq!(m.base_block, "minecraft:tuff_brick_slab");

        // Narrow (has_side=false) 1x2 and 1x3 inside 3x3 also match.
        let narrow_3x3 = [
            None,
            None,
            Some("minecraft:gold_ingot"),
            None,
            None,
            Some("minecraft:deepslate_tile_slab"),
            None,
            None,
            Some("minecraft:redstone"),
        ];
        let m = match_item_trophy_recipe(3, 3, &narrow_3x3, false, true, is_slab, is_nugget, is_dust)
            .expect("narrow offset 1x3 should match");
        assert!(m.spin);
        assert_eq!(m.base_block, "minecraft:deepslate_tile_slab");
    }

    #[test]
    fn creative_list_and_nbt_map_complete() {
        assert_eq!(CREATIVE_ENTITY_TROPHIES.len(), 78);
        assert!(CREATIVE_ENTITY_TROPHIES.contains(&"breeze"));
        assert!(CREATIVE_ENTITY_TROPHIES.contains(&"sniffer"));
        assert!(CREATIVE_ENTITY_TROPHIES.contains(&"bogged"));
        assert!(preserved_nbt_keys("minecraft:sheep").contains(&"Color"));
        assert!(preserved_nbt_keys("minecraft:goat").contains(&"IsScreamingGoat"));
        assert!(preserved_nbt_keys("minecraft:creeper").contains(&"powered"));
        assert!(preserved_nbt_keys("minecraft:pig").is_empty());
        // Mod-gated entries omitted from vanilla table.
        assert!(preserved_nbt_keys("minecraft:ender_dragon").is_empty());
        assert!(preserved_nbt_keys("minecraft:sniffer").is_empty());
        // Every creative trophy entity with a vanilla ambient/override sound has one (`tadpole` has none in vanilla).
        assert_eq!(redstone_sound_for_entity("minecraft:tadpole", false, false), None);
        for entity in CREATIVE_ENTITY_TROPHIES {
            if *entity == "tadpole" {
                continue;
            }
            assert!(
                redstone_sound_for_entity(entity, false, false).is_some(),
                "missing redstone sound for {entity}"
            );
        }
        assert_eq!(
            redstone_sound_source_for_entity("minecraft:iron_golem"),
            RedstoneSoundSource::Neutral
        );
        assert_eq!(
            redstone_sound_source_for_entity("minecraft:goat"),
            RedstoneSoundSource::Neutral
        );
        assert_eq!(
            redstone_sound_source_for_entity("minecraft:creeper"),
            RedstoneSoundSource::Hostile
        );
        // Complete vanilla slab list has no duplicates and all pass is_slab_id.
        assert!(VANILLA_SLAB_IDS.len() >= 55);
        for (idx, s) in VANILLA_SLAB_IDS.iter().enumerate() {
            assert!(is_slab_id(s), "not a slab id: {s}");
            assert!(!VANILLA_SLAB_IDS[idx + 1..].contains(s), "duplicate slab id: {s}");
        }
    }

    #[test]
    fn json_key_helper_and_grid_trim() {
        assert!(json_has_non_null_key(r#"{"side":{"item":"minecraft:iron_nugget"}}"#, "side"));
        assert!(!json_has_non_null_key(r#"{"side": null}"#, "side"));
        assert!(!json_has_non_null_key(r#"{"base":{"tag":"side"}}"#, "side"));
        assert!(!json_has_non_null_key(r#"{"nested":{"side":1}}"#, "side"));
        let empty: [Option<&str>; 4] = [None, None, None, None];
        assert_eq!(trim_grid_bounds(2, 2, &empty), None);
        let one = [None, None, Some("a"), None];
        assert_eq!(trim_grid_bounds(2, 2, &one), Some((0, 1, 1, 1)));
    }

    #[test]
    fn rng_is_deterministic_and_bounded() {
        let mut a = XorShift64::new(42);
        let mut b = XorShift64::new(42);
        for _ in 0..100 {
            let x = a.next_unit_f64();
            let y = b.next_unit_f64();
            assert_eq!(x, y);
            assert!((0.0..1.0).contains(&x));
        }
    }

    #[test]
    fn classifiers_and_ids() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(TROPHY_BLOCK_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BAD ID"));
        assert!(is_slab_id("minecraft:smooth_stone_slab"));
        assert!(!is_slab_id("minecraft:smooth_stone"));
        assert!(is_shield_id("minecraft:shield"));
        assert!(is_tool_id("minecraft:diamond_pickaxe"));
        assert!(!is_tool_id("minecraft:stick"));
    }
}
