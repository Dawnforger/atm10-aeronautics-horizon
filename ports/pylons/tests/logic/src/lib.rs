#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn ids_and_normalization() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad:ID"));
        assert_eq!(normalize_id("wheat", "minecraft"), "minecraft:wheat");
        assert_eq!(normalize_id("Pylons:Expulsion_Pylon", "minecraft"), "pylons:expulsion_pylon");
    }

    #[test]
    fn pylon_and_filter_catalog_matches_upstream() {
        assert_eq!(PylonKind::ALL.len(), 5);
        assert_eq!(FilterKind::ALL.len(), 5);
        for k in PylonKind::ALL {
            assert_eq!(PylonKind::from_block_id(k.block_id()), Some(k));
        }
        for f in FilterKind::ALL {
            assert_eq!(FilterKind::from_item_id(f.item_id()), Some(f));
        }
        assert!(PylonKind::Expulsion.accepts_filter(FilterKind::Player));
        assert!(!PylonKind::Expulsion.accepts_filter(FilterKind::Mob));
        assert!(PylonKind::Infusion.accepts_filter(FilterKind::Potion));
        assert!(PylonKind::Interdiction.accepts_filter(FilterKind::Mob));
        assert!(PylonKind::Interdiction.accepts_filter(FilterKind::Lifeless));
        assert!(PylonKind::Protection.accepts_filter(FilterKind::Mob));
        assert!(PylonKind::Protection.accepts_filter(FilterKind::Block));
        assert!(!PylonKind::Harvester.accepts_filter(FilterKind::Block));
    }

    #[test]
    fn config_defaults_match_pylons_542() {
        let cfg = PylonConfig::default();
        assert!(cfg.team_support_enabled);
        assert_eq!(cfg.expulsion_allowed_dimensions, vec!["minecraft:overworld"]);
        assert_eq!(cfg.expulsion_world_spawn_radius, 1);
        assert!(!cfg.expulsion_pylon_can_explode);
        assert_eq!(cfg.expulsion_pylon_max_radius, 2);
        assert_eq!(cfg.infusion_minimum_duration, 60);
        assert_eq!(cfg.infusion_required_duration, 3600);
        assert_eq!(cfg.infusion_applied_duration, 20);
        assert!(cfg.infusion_chunkloads);
        assert_eq!(cfg.infusion_maximum_potency, 3);
        assert!(cfg.infusion_denied_effects.contains(&"minecraft:absorption".into()));
        assert!(cfg.infusion_denied_effects.contains(&"tombstone:ghostly_shape".into()));
        assert_eq!(cfg.harvester_work_delay, 60);
        assert!(cfg.harvester_requires_tool);
        assert!(!cfg.harvester_requires_power);
        assert_eq!(cfg.harvester_power_cost, 5);
        assert_eq!(cfg.harvester_power_buffer, 1000);
    }

    #[test]
    fn range_cycles_and_radius_math() {
        let mut r = PylonKind::Expulsion.default_range();
        assert_eq!(r.values(), &[1, 3, 5]);
        assert_eq!(r.get(), 1);
        assert_eq!(r.to_radius(), 0);
        assert_eq!(r.next(), 3);
        assert_eq!(r.to_radius(), 1);
        assert_eq!(r.next(), 5);
        assert_eq!(r.to_radius(), 2);
        assert_eq!(r.next(), 1);
        assert_eq!(r.max(), 5);

        let mut h = PylonKind::Harvester.default_range();
        assert_eq!(h.values(), &[3, 5, 7, 9]);
        assert_eq!(h.next(), 5);
        assert_eq!(h.next(), 7);
        assert_eq!(h.next(), 9);
        assert_eq!(h.next(), 3);
    }

    #[test]
    fn chunk_bounds_and_expulsion_destination() {
        assert_eq!(chunk_coords([0, 64, 0]), [0, 0]);
        assert_eq!(chunk_coords([-1, 64, -17]), [-1, -2]);
        assert!(in_chunk_range([0, 64, 0], [15.9, 64.0, 15.9], 1));
        assert!(!in_chunk_range([0, 64, 0], [16.1, 64.0, 0.0], 1));
        assert!(in_chunk_range([0, 64, 0], [16.1, 64.0, 0.0], 3));
        assert!(!in_chunk_range([0, 64, 0], [32.1, 64.0, 0.0], 3));
        assert!(in_chunk_range([0, 64, 0], [192.0, 64.0, 0.0], LIFELESS_CHUNK_RANGE));

        let cfg = PylonConfig::default();
        let dest = expulsion_destination([8, 64, 8], [1.0, 64.0, 8.0], 1, &cfg);
        assert!(!in_chunk_range([8, 64, 8], dest, 1));
        assert!(dest[0] < 0.0);

        assert!(is_too_close_to_world_spawn([10, 64, 10], [0, 64, 0], 16));
        assert!(!is_too_close_to_world_spawn([20, 64, 0], [0, 64, 0], 16));
    }

    #[test]
    fn expulsion_whitelist_op_and_dimensions() {
        let mut reg = PylonRegistry::new(PylonConfig::default());
        let mut p = PylonRecord::new("minecraft:overworld", [8, 64, 8], PylonKind::Expulsion, 1, "Owner");
        p.add_player_filter(PlayerFilterData {
            uuid: format!("{:032x}", 2u128),
            name: "Friend".into(),
        })
        .unwrap();
        reg.insert(p);

        // Owner, OP, and whitelisted friend stay.
        assert!(reg.check_expulsion("minecraft:overworld", 1, "Owner", 0, [5.0, 64.0, 5.0]).is_none());
        assert!(reg.check_expulsion("minecraft:overworld", 2, "Friend", 0, [5.0, 64.0, 5.0]).is_none());
        assert!(reg.check_expulsion("minecraft:overworld", 3, "Admin", 2, [5.0, 64.0, 5.0]).is_none());
        // Stranger gets expelled!
        let expelled = reg.check_expulsion("minecraft:overworld", 4, "Stranger", 0, [5.0, 64.0, 5.0]);
        assert!(expelled.is_some());
        let (msg, dest) = expelled.unwrap();
        assert!(msg.contains("Owner"));
        assert!(!in_chunk_range([8, 64, 8], dest, 1));

        // Disallowed dimension does not expel.
        let mut nether_p = PylonRecord::new("minecraft:the_nether", [8, 64, 8], PylonKind::Expulsion, 1, "Owner");
        nether_p.user_enabled = true;
        reg.insert(nether_p);
        assert!(reg.check_expulsion("minecraft:the_nether", 4, "Stranger", 0, [5.0, 64.0, 5.0]).is_none());
    }

    #[test]
    fn potion_filter_extract_combine_deny_and_cap() {
        let cfg = PylonConfig::default();
        assert!(is_effect_allowed("minecraft:speed", &cfg));
        assert!(!is_effect_allowed("minecraft:absorption", &cfg));
        assert!(!is_effect_allowed("tombstone:ghostly_shape", &cfg));

        let mut allowed_cfg = cfg.clone();
        allowed_cfg.infusion_allowed_effects = vec!["minecraft".into()];
        assert!(is_effect_allowed("minecraft:strength", &allowed_cfg));
        assert!(!is_effect_allowed("minecraft:absorption", &allowed_cfg)); // deny overrides allow
        assert!(!is_effect_allowed("othermod:fly", &allowed_cfg));

        assert_eq!(
            extract_potion_effect(None, "minecraft:speed", 1, 30, &cfg),
            ExtractOutcome::TooShort { min_secs: 60, got_secs: 30 }
        );
        assert_eq!(
            extract_potion_effect(None, "minecraft:absorption", 0, 120, &cfg),
            ExtractOutcome::Denied
        );

        let ExtractOutcome::Updated(card1, added1) =
            extract_potion_effect(None, "minecraft:speed", 1, 2000, &cfg)
        else {
            panic!("expected Updated");
        };
        assert_eq!(added1, 2000);
        assert!(!card1.is_activated(&cfg));

        let ExtractOutcome::Updated(card2, added2) =
            extract_potion_effect(Some(&card1), "minecraft:speed", 1, 2500, &cfg)
        else {
            panic!("expected Updated");
        };
        assert_eq!(added2, 1600);
        assert!(card2.is_activated(&cfg));
        assert_eq!(card2.duration_secs, 3600);

        // Combine two cards with leftover.
        let main = PotionFilterData { effect_id: "minecraft:haste".into(), amplifier: 0, duration_secs: 3000 };
        let off = PotionFilterData { effect_id: "minecraft:haste".into(), amplifier: 0, duration_secs: 1000 };
        let CombineOutcome::Combined { main: m2, off: o2 } = combine_potion_filters(&main, &off, &cfg) else {
            panic!("expected Combined");
        };
        assert_eq!(m2.duration_secs, 3600);
        assert_eq!(o2.unwrap().duration_secs, 400);

        // Encode/decode roundtrip.
        assert_eq!(decode_potion_filter(&encode_potion_filter(&m2)), Some(m2));
    }

    #[test]
    fn interdiction_mob_and_lifeless_rules() {
        let mut reg = PylonRegistry::new(PylonConfig::default());
        let mut p = PylonRecord::new("minecraft:overworld", [0, 64, 0], PylonKind::Interdiction, 1, "Alice");
        p.add_mob_filter(MobFilterData { entity_id: "minecraft:creeper".into() }).unwrap();
        reg.insert(p);

        assert!(reg.should_block_spawn("minecraft:overworld", "minecraft:creeper", [4.0, 64.0, 4.0], true));
        assert!(reg.should_block_spawn("minecraft:overworld", "minecraft:creeper", [4.0, 64.0, 4.0], false));
        assert!(!reg.should_block_spawn("minecraft:overworld", "minecraft:zombie", [4.0, 64.0, 4.0], true));

        // Redstone disables pylon.
        reg.get_mut("minecraft:overworld", [0, 64, 0]).unwrap().redstone_powered = true;
        assert!(!reg.should_block_spawn("minecraft:overworld", "minecraft:creeper", [4.0, 64.0, 4.0], true));

        // Lifeless blocks ALL natural spawns in 25x25 chunks, ignores forced spawns, disables mob filters.
        let rec = reg.get_mut("minecraft:overworld", [0, 64, 0]).unwrap();
        rec.redstone_powered = false;
        rec.add_lifeless_filter().unwrap();
        assert!(reg.should_block_spawn("minecraft:overworld", "minecraft:skeleton", [150.0, 64.0, 150.0], true));
        assert!(!reg.should_block_spawn("minecraft:overworld", "minecraft:creeper", [4.0, 64.0, 4.0], false));
    }

    #[test]
    fn protection_infusion_chunkload_and_harvester_rules() {
        let mut reg = PylonRegistry::new(PylonConfig::default());
        let mut prot = PylonRecord::new("minecraft:overworld", [0, 64, 0], PylonKind::Protection, 10, "Bob");
        prot.add_block_filter(BlockFilterData { block_id: "minecraft:spawner".into() }).unwrap();
        prot.add_mob_filter(MobFilterData { entity_id: "minecraft:iron_golem".into() }).unwrap();
        reg.insert(prot);
        assert!(reg.should_protect_block("minecraft:overworld", 10, "minecraft:spawner", [5, 64, 5]));
        assert!(!reg.should_protect_block("minecraft:overworld", 11, "minecraft:spawner", [5, 64, 5]));
        assert!(reg.should_protect_entity("minecraft:overworld", 10, "minecraft:iron_golem", [5.0, 64.0, 5.0]));

        // Two infusion pylons: only one chunkloads per player, effects merge with max potency capped.
        let cfg = reg.config.clone();
        let mut inf1 = PylonRecord::new("minecraft:overworld", [0, 64, 0], PylonKind::Infusion, 10, "Bob");
        inf1.add_potion_filter(PotionFilterData { effect_id: "minecraft:resistance".into(), amplifier: 6, duration_secs: 3600 }, &cfg).unwrap();
        let mut inf2 = PylonRecord::new("minecraft:overworld", [64, 64, 64], PylonKind::Infusion, 10, "Bob");
        inf2.add_potion_filter(PotionFilterData { effect_id: "minecraft:speed".into(), amplifier: 1, duration_secs: 3600 }, &cfg).unwrap();
        reg.insert(inf1);
        reg.insert(inf2);
        assert_eq!(reg.chunkload_target(10), Some(("minecraft:overworld".into(), [0, 0])));
        let effs = reg.active_infusion_effects(10);
        assert_eq!(effs, vec![
            ("minecraft:resistance".into(), 3, 400), // capped to max potency 3
            ("minecraft:speed".into(), 1, 400),
        ]);

        // Harvester scan skips center block (3x3 => 8 positions, 9x9 => 80 positions).
        assert_eq!(harvester_scan_positions([0, 64, 0], 3).len(), 8);
        assert_eq!(harvester_scan_positions([0, 64, 0], 9).len(), 80);
        assert!(is_hoe_item("minecraft:diamond_hoe"));
        assert!(!is_hoe_item("minecraft:diamond_pickaxe"));
        assert_eq!(dye_color_from_item("minecraft:red_dye"), Some(0xB02E26));
        assert!(find_crop_rule(&default_crop_rules(), "minecraft:nether_wart").is_some());
        assert!(find_crop_rule(&default_crop_rules(), "minecraft:sweet_berry_bush").is_some());
    }

    #[test]
    fn explosion_protection_respects_config() {
        let mut reg = PylonRegistry::new(PylonConfig::default());
        reg.insert(PylonRecord::new("minecraft:overworld", [0, 64, 0], PylonKind::Expulsion, 1, "Alice"));
        reg.insert(PylonRecord::new("minecraft:overworld", [2, 64, 0], PylonKind::Harvester, 1, "Alice"));
        assert!(reg.protects_from_explosion("minecraft:overworld", [0, 64, 0]));
        assert!(!reg.protects_from_explosion("minecraft:overworld", [2, 64, 0]));
        reg.config.expulsion_pylon_can_explode = true;
        assert!(!reg.protects_from_explosion("minecraft:overworld", [0, 64, 0]));
    }

    #[test]
    fn harvester_waterlogged_and_power_disables_tool() {
        let mut cfg = PylonConfig::default();
        assert!(effective_requires_tool(&cfg));
        cfg.harvester_requires_power = true;
        assert!(!effective_requires_tool(&cfg)); // upstream requiresTool() returns false in power mode

        assert_eq!(harvester_scan_y(64, false), 64);
        assert_eq!(harvester_scan_y(64, true), 65);

        let dry = harvester_scan_positions_for_state([0, 64, 0], 3, false);
        assert_eq!(dry.len(), 8);
        assert!(dry.iter().all(|p| p[1] == 64 && !(p[0] == 0 && p[2] == 0)));

        let wet = harvester_scan_positions_for_state([0, 64, 0], 3, true);
        assert_eq!(wet.len(), 9); // includes block directly above waterlogged pylon
        assert!(wet.iter().all(|p| p[1] == 65));
        assert!(wet.contains(&[0, 65, 0]));
    }

    #[test]
    fn expulsion_respects_world_spawn_intersection() {
        let cfg = PylonConfig::default();
        // Pylon at chunk (0, 0) overlaps spawn at (0, 64, 0) with radius 10.
        assert!(expulsion_area_intersects_spawn([8, 64, 8], 1, [0, 64, 0], 10, &cfg));
        // Pylon at (64, 64, 64) with range 1 (chunk 4,4 -> blocks 64..80) does not overlap spawn.
        assert!(!expulsion_area_intersects_spawn([64, 64, 64], 1, [0, 64, 0], 10, &cfg));
        // Farther pylon at (32, 64, 0) (chunk 2,0 -> blocks 32..48) misses spawn at range 1, hits at range 5 (chunks 0..4).
        assert!(!expulsion_area_intersects_spawn([32, 64, 0], 1, [0, 64, 0], 10, &cfg));
        assert!(expulsion_area_intersects_spawn([32, 64, 0], 5, [0, 64, 0], 10, &cfg));

        let mut reg = PylonRegistry::new(cfg);
        reg.insert(PylonRecord::new("minecraft:overworld", [8, 64, 8], PylonKind::Expulsion, 1, "Owner"));
        // Inside spawn protection -> no expulsion.
        assert!(reg
            .check_expulsion_with_spawn("minecraft:overworld", 4, "Stranger", 0, [5.0, 64.0, 5.0], Some(([0, 64, 0], 10)))
            .is_none());
        // With spawn far away -> expels normally.
        assert!(reg
            .check_expulsion_with_spawn("minecraft:overworld", 4, "Stranger", 0, [5.0, 64.0, 5.0], Some(([500, 64, 500], 10)))
            .is_some());
    }

    #[test]
    fn filter_limits_duplicates_and_clear() {
        let mut prot = PylonRecord::new("minecraft:overworld", [0, 64, 0], PylonKind::Protection, 1, "Alice");
        assert!(prot.add_player_filter(PlayerFilterData { uuid: "1".into(), name: "Bob".into() }).is_err());
        assert!(prot.add_lifeless_filter().is_err());
        for i in 0..9 {
            assert!(prot.add_block_filter(BlockFilterData { block_id: format!("minecraft:stone_{i}") }).is_ok());
        }
        assert!(prot.add_block_filter(BlockFilterData { block_id: "minecraft:chest".into() }).is_err());
        assert_eq!(prot.filter_count(), 9);
        prot.clear_filters();
        assert_eq!(prot.filter_count(), 0);
        assert!(prot.add_block_filter(BlockFilterData { block_id: "minecraft:chest".into() }).is_ok());
        assert!(prot.add_block_filter(BlockFilterData { block_id: "minecraft:chest".into() }).is_err());
    }

    #[test]
    fn hyphenated_uuid_whitelist_and_invalid_potion_decode() {
        let uuid: u128 = 0x01234567_89ab_cdef_0123_456789abcdef;
        let hyph = format_uuid_hyphenated(uuid);
        assert_eq!(hyph, "01234567-89ab-cdef-0123-456789abcdef");
        assert!(is_expulsion_whitelisted(99, uuid, "Bob", 0, &[PlayerFilterData { uuid: hyph, name: String::new() }]));

        assert_eq!(decode_potion_filter(""), None);
        assert_eq!(decode_potion_filter("minecraft:speed|notanumber|60"), None);
        assert_eq!(decode_potion_filter("minecraft:speed|1"), None);
        let cfg = PylonConfig::default();
        let data = PotionFilterData { effect_id: "minecraft:speed".into(), amplifier: 5, duration_secs: 3600 };
        assert_eq!(data.capped_amplifier(&cfg), 3);
        assert!(data.progress_text(&cfg).contains("Activated"));
    }
}
