#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_ids_valid() {
        for id in [
            MOD_ID,
            ALTAR_BLOCK,
            ALTAR_BLOCK_ENTITY,
            ALTAR_MENU,
            FILTER_CHANNEL,
            GOLDEN_SACRIFICIAL_BOWL,
            SOURCE_JAR_BLOCK,
            MOB_JAR_BLOCK,
            SOUL_GEM_ITEM,
            TRINITY_GEM_ITEM,
            FRAGILE_SOUL_GEM_ITEM,
            TAG_JAR_RELEASE_BLACKLIST,
            TAG_JAR_BLACKLIST,
            TAG_JAR_WHITELIST,
            TAG_SOUL_GEM_DENY_LIST,
            TAG_SOUL_GEM_DENY_LIST_HORIZON,
            TAG_TRINITY_GEM_DENY_LIST,
            TAG_TRINITY_GEM_DENY_LIST_HORIZON,
        ] {
            assert!(is_valid_id(id), "expected valid id: {id}");
        }
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Ars_Ocultas"));
        assert!(!is_valid_id("ars ocultas"));
    }

    #[test]
    fn altar_tick_cadence_matches_upstream_300_ticks() {
        assert!(altar_should_tick(0));
        assert!(!altar_should_tick(1));
        assert!(!altar_should_tick(299));
        assert!(altar_should_tick(300));
        assert!(altar_should_tick(600));
    }

    #[test]
    fn altar_search_box_centered_above_3_with_10_6_10_extents() {
        let altar = [10, 64, -5];
        assert_eq!(altar_bowl_pos(altar), [10, 65, -5]);
        assert_eq!(altar_search_center(altar), [10, 67, -5]);

        // Inside center & exact boundary corners
        assert!(in_altar_search_box(altar, [10, 67, -5]));
        assert!(in_altar_search_box(altar, [20, 73, 5]));
        assert!(in_altar_search_box(altar, [0, 61, -15]));
        assert_eq!(altar_search_distance(altar, [20, 73, 5]), 26);

        // Just outside each axis
        assert!(!in_altar_search_box(altar, [21, 67, -5]));
        assert!(!in_altar_search_box(altar, [10, 74, -5]));
        assert!(!in_altar_search_box(altar, [10, 60, -5]));
        assert!(!in_altar_search_box(altar, [10, 67, 6]));
    }

    #[test]
    fn altar_source_radius_is_10() {
        let altar = [0, 64, 0];
        assert!(in_source_radius(altar, [10, 74, -10]));
        assert!(!in_source_radius(altar, [11, 64, 0]));
        assert!(!in_source_radius(altar, [0, 75, 0]));
    }

    #[test]
    fn altar_decide_action_prioritizes_sacrifice_then_item_use() {
        // Off-cadence tick -> Idle
        assert_eq!(
            decide_altar_action(150, true, false, false, Some([1, 67, 0]), Some(0), 5000),
            AltarAction::Idle
        );
        // No active ritual -> Idle
        assert_eq!(
            decide_altar_action(300, false, false, false, Some([1, 67, 0]), Some(0), 5000),
            AltarAction::Idle
        );
        // Insufficient source (< 5000) -> Idle
        assert_eq!(
            decide_altar_action(300, true, false, false, Some([1, 67, 0]), Some(0), 4999),
            AltarAction::Idle
        );
        // Sacrifice needed and jar + source present -> FulfillSacrifice
        assert_eq!(
            decide_altar_action(300, true, false, false, Some([2, 68, -1]), Some(3), 5000),
            AltarAction::FulfillSacrifice {
                jar_pos: [2, 68, -1],
                source_cost: 5000,
            }
        );
        // Sacrifice fulfilled, item use needed -> FulfillItemUse
        assert_eq!(
            decide_altar_action(600, true, true, false, None, Some(4), 6000),
            AltarAction::FulfillItemUse {
                slot: 4,
                source_cost: 5000,
            }
        );
        // Out-of-bounds slot ignored
        assert_eq!(
            decide_altar_action(600, true, true, false, None, Some(27), 6000),
            AltarAction::Idle
        );
        // Both fulfilled -> Idle
        assert_eq!(
            decide_altar_action(900, true, true, true, Some([1, 67, 0]), Some(0), 10000),
            AltarAction::Idle
        );
    }

    #[test]
    fn altar_status_data_and_inventory_rules() {
        assert_eq!(altar_status_data(false, false, false, false, 1200), [0, 1200]);
        assert_eq!(altar_status_data(true, false, false, false, 0), [1, 0]);
        assert_eq!(altar_status_data(true, true, true, false, 5000), [2, 5000]);
        assert_eq!(altar_status_data(true, true, true, true, -10), [3, 0]);

        assert_eq!(altar_slot_rule(0), (true, 1));
        assert_eq!(altar_slot_rule(26), (true, 1));
        assert_eq!(altar_slot_rule(27), (false, 0));

        let mut slots: [Option<String>; ALTAR_CONTAINER_SIZE] = std::array::from_fn(|_| None);
        for i in 0..ALTAR_CONTAINER_SIZE {
            assert_eq!(insert_single_item(&mut slots, "minecraft:diamond"), Some(i));
        }
        assert_eq!(insert_single_item(&mut slots, "minecraft:diamond"), None);
        assert_eq!(count_occupied_slots(&slots), 27);

        let refs: Vec<Option<&str>> = slots.iter().map(|s| s.as_deref()).collect();
        assert_eq!(find_matching_altar_slot(&refs, "minecraft:diamond"), Some(0));
        assert_eq!(find_matching_altar_slot(&refs, "minecraft:gold_ingot"), None);
    }

    #[test]
    fn spirit_jar_supported_entities_pickup_and_filter() {
        for spirit in SUPPORTED_SPIRITS {
            assert!(is_supported_spirit(spirit));
        }
        assert!(!is_supported_spirit("minecraft:pig"));
        assert!(!is_supported_spirit("occultism:familiar_dragon"));

        assert!(spirit_jar_should_pickup(0));
        assert!(!spirit_jar_should_pickup(20));
        assert!(spirit_jar_should_pickup(40));

        let jar = [5, 64, 5];
        // AABB(5,64,5).inflate(3.0) => [2..=9, 61..=68, 2..=9]
        assert!(in_spirit_jar_pickup_box(jar, [2.0, 61.0, 2.0]));
        assert!(in_spirit_jar_pickup_box(jar, [9.0, 68.0, 9.0]));
        assert!(!in_spirit_jar_pickup_box(jar, [1.99, 64.5, 5.5]));
        assert!(!in_spirit_jar_pickup_box(jar, [5.5, 68.01, 5.5]));

        let filters = vec!["minecraft:raw_iron".to_owned(), "minecraft:raw_gold".to_owned()];
        // Whitelist mode
        assert!(spirit_filter_accepts("minecraft:raw_iron", &filters, false, true));
        assert!(!spirit_filter_accepts("minecraft:cobblestone", &filters, false, true));
        // Blacklist mode
        assert!(!spirit_filter_accepts("minecraft:raw_iron", &filters, true, true));
        assert!(spirit_filter_accepts("minecraft:cobblestone", &filters, true, true));
        // Empty filter accepts any item accepted by job
        assert!(spirit_filter_accepts("minecraft:raw_copper", &[], true, true));
        assert!(!spirit_filter_accepts("minecraft:raw_copper", &[], false, false));

        assert_eq!(
            format_spirit_job_translation_key("occultism:crush_tier1").as_deref(),
            Some("gui.occultism.spirit.job.occultism.crush_tier1")
        );
        assert_eq!(format_spirit_job_translation_key("   "), None);

        assert!(SpiritJobKind::from_job_id("occultism:crush_tier2").pushes_to_adjacent());
        assert!(SpiritJobKind::from_job_id("occultism:smelt_tier1").pushes_to_adjacent());
        assert!(SpiritJobKind::from_job_id("occultism:crystallize_tier3").pushes_to_adjacent());
        assert!(SpiritJobKind::from_job_id("occultism:trade_otherstone_t1").pushes_to_adjacent());
        assert!(SpiritJobKind::from_job_id("occultism:clean").pushes_to_adjacent());
        assert!(!SpiritJobKind::from_job_id("occultism:lumberjack").pushes_to_adjacent());
    }

    #[test]
    fn spirit_filter_packet_codec_round_trip_and_validation() {
        let pkt = SpiritFilterPacket {
            is_blacklist_filter: true,
            block_pos: [-123, 64, 98765],
        };
        let bytes = pkt.encode();
        assert_eq!(bytes.len(), SpiritFilterPacket::WIRE_LEN);
        assert_eq!(SpiritFilterPacket::decode(&bytes), Ok(pkt));

        assert!(SpiritFilterPacket::decode(&bytes[..12]).is_err());
        let mut with_trailing = bytes.to_vec();
        with_trailing.push(0);
        assert!(SpiritFilterPacket::decode(&with_trailing).is_err());
        let mut bad_bool = bytes;
        bad_bool[0] = 2;
        assert!(SpiritFilterPacket::decode(&bad_bool).is_err());
        let false_pkt = SpiritFilterPacket {
            is_blacklist_filter: false,
            block_pos: [0, -64, 0],
        };
        assert_eq!(SpiritFilterPacket::decode(&false_pkt.encode()), Ok(false_pkt));
    }

    #[test]
    fn soul_gem_jar_interaction_matrix() {
        let cfg = ServerConfig::default();
        let clean = EntityTagFlags::default();

        // Pickup into empty standard gem
        assert_eq!(
            decide_soul_gem_jar_interaction(
                cfg,
                SoulGemKind::Standard,
                None,
                Some("minecraft:cow"),
                clean
            ),
            SoulGemAction::PickupToGem {
                entity_id: "minecraft:cow".into()
            }
        );

        // Pickup disabled by config
        let no_pickup = ServerConfig {
            containment_jar_soul_gem_pickup: false,
            ..cfg
        };
        assert_eq!(
            decide_soul_gem_jar_interaction(
                no_pickup,
                SoulGemKind::Standard,
                None,
                Some("minecraft:cow"),
                clean
            ),
            SoulGemAction::Denied(SoulGemDenyReason::DisabledByConfig)
        );

        // Jar blacklist overridden by whitelist
        let bl_and_wl = EntityTagFlags {
            jar_blacklist: true,
            jar_whitelist: true,
            ..clean
        };
        assert!(matches!(
            decide_soul_gem_jar_interaction(
                cfg,
                SoulGemKind::Standard,
                None,
                Some("minecraft:villager"),
                bl_and_wl
            ),
            SoulGemAction::PickupToGem { .. }
        ));

        // Soul gem deny list only blocks Standard, not Trinity or Fragile
        let sg_deny = EntityTagFlags {
            soul_gem_deny_list: true,
            ..clean
        };
        assert_eq!(
            decide_soul_gem_jar_interaction(
                cfg,
                SoulGemKind::Standard,
                None,
                Some("minecraft:warden"),
                sg_deny
            ),
            SoulGemAction::Denied(SoulGemDenyReason::SoulGemDenyList)
        );
        assert!(matches!(
            decide_soul_gem_jar_interaction(
                cfg,
                SoulGemKind::Trinity,
                None,
                Some("minecraft:warden"),
                sg_deny
            ),
            SoulGemAction::PickupToGem { .. }
        ));

        // Trinity gem deny list blocks Trinity
        let tg_deny = EntityTagFlags {
            trinity_gem_deny_list: true,
            ..clean
        };
        assert_eq!(
            decide_soul_gem_jar_interaction(
                cfg,
                SoulGemKind::Trinity,
                Some("minecraft:ender_dragon"),
                None,
                tg_deny
            ),
            SoulGemAction::Denied(SoulGemDenyReason::TrinityGemDenyList)
        );

        // Jar blacklist blocks placement (fixes upstream missing return)
        let jar_bl = EntityTagFlags {
            jar_blacklist: true,
            ..clean
        };
        assert_eq!(
            decide_soul_gem_jar_interaction(
                cfg,
                SoulGemKind::Standard,
                Some("minecraft:wither"),
                None,
                jar_bl
            ),
            SoulGemAction::Denied(SoulGemDenyReason::JarBlacklist)
        );

        // Fragile soul gem shatters on placement
        assert_eq!(
            decide_soul_gem_jar_interaction(
                cfg,
                SoulGemKind::Fragile,
                Some("minecraft:sheep"),
                None,
                clean
            ),
            SoulGemAction::PlaceIntoJar {
                entity_id: "minecraft:sheep".into(),
                shatter_gem: true,
                pitch_base: 1.0,
                pitch_jitter: 0.5,
            }
        );
        assert!((fragile_shatter_pitch(0.0) - 1.0).abs() < 1e-6);
        assert!((fragile_shatter_pitch(1.0) - 1.5).abs() < 1e-6);
        assert!((fragile_shatter_pitch(2.0) - 1.5).abs() < 1e-6);

        // Both empty or both filled -> Ignore
        assert_eq!(
            decide_soul_gem_jar_interaction(cfg, SoulGemKind::Standard, None, None, clean),
            SoulGemAction::Ignore
        );
        assert_eq!(
            decide_soul_gem_jar_interaction(
                cfg,
                SoulGemKind::Standard,
                Some("minecraft:cow"),
                Some("minecraft:pig"),
                clean
            ),
            SoulGemAction::Ignore
        );

        // Place disabled -> Ignore (matching upstream)
        let no_place = ServerConfig {
            containment_jar_soul_gem_place: false,
            ..cfg
        };
        assert_eq!(
            decide_soul_gem_jar_interaction(
                no_place,
                SoulGemKind::Standard,
                Some("minecraft:cow"),
                None,
                clean
            ),
            SoulGemAction::Ignore
        );
    }

    #[test]
    fn soul_gem_kind_round_trip_and_format_config() {
        assert_eq!(SoulGemKind::from_item_id(SOUL_GEM_ITEM), Some(SoulGemKind::Standard));
        assert_eq!(SoulGemKind::from_item_id(TRINITY_GEM_ITEM), Some(SoulGemKind::Trinity));
        assert_eq!(
            SoulGemKind::from_item_id(FRAGILE_SOUL_GEM_ITEM),
            Some(SoulGemKind::Fragile)
        );
        assert_eq!(SoulGemKind::from_item_id("minecraft:diamond"), None);
        assert_eq!(SoulGemKind::Standard.item_id(), SOUL_GEM_ITEM);
        assert_eq!(SoulGemKind::Trinity.item_id(), TRINITY_GEM_ITEM);
        assert_eq!(SoulGemKind::Fragile.item_id(), FRAGILE_SOUL_GEM_ITEM);

        let cfg_text = format_config(ServerConfig {
            containment_jar_soul_gem_pickup: true,
            containment_jar_soul_gem_place: false,
        });
        assert!(cfg_text.contains("pickup=true"));
        assert!(cfg_text.contains("place=false"));
    }

    #[test]
    fn recipes_and_commands_complete() {
        assert_eq!(UPSTREAM_RECIPES.len(), 5);
        assert_eq!(UPSTREAM_RECIPES[0].id, "ars_ocultas:altar");
        assert_eq!(UPSTREAM_RECIPES[0].source_cost, 5000);
        assert_eq!(UPSTREAM_RECIPES[4].duration_ticks, 240);

        assert_eq!(parse_command("/ars_ocultas"), Some(CommandAction::Status));
        assert_eq!(parse_command("ars_ocultas status"), Some(CommandAction::Status));
        assert_eq!(parse_command("/ars_ocultas config"), Some(CommandAction::ShowConfig));
        assert_eq!(
            parse_command("/ars_ocultas config pickup false"),
            Some(CommandAction::SetPickup(false))
        );
        assert_eq!(
            parse_command("/ars_ocultas config place true"),
            Some(CommandAction::SetPlace(true))
        );
        assert_eq!(parse_command("/ars_ocultas recipes"), Some(CommandAction::Recipes));
        assert_eq!(parse_command("/ars_ocultas altar"), Some(CommandAction::InspectAltar));
        assert_eq!(parse_command("/ars_ocultas config pickup maybe"), None);
        assert_eq!(parse_command("/ars_ocultas bogus"), None);
        assert_eq!(parse_command("/other status"), None);

        let status = format_status(ServerConfig::default());
        assert!(status.contains("altar_cost=5000"));
        assert!(status.contains("recipes=5"));
        let lines = format_recipes();
        assert_eq!(lines.len(), 6);
        assert!(lines[1].contains("ars_ocultas:altar"));
        assert!(lines[5].contains("craft_stabilizer_tier4"));
    }

    #[test]
    fn soul_gem_release_blacklist_and_fragile_edge_cases() {
        let cfg = ServerConfig::default();
        let clean = EntityTagFlags::default();

        // jar_release_blacklist blocks pickup even when jar_whitelist is set
        let release_bl = EntityTagFlags {
            jar_release_blacklist: true,
            jar_whitelist: true,
            ..clean
        };
        assert_eq!(
            decide_soul_gem_jar_interaction(
                cfg,
                SoulGemKind::Standard,
                None,
                Some("minecraft:boss"),
                release_bl
            ),
            SoulGemAction::Denied(SoulGemDenyReason::JarBlacklist)
        );
        // jar_release_blacklist does not block placement
        assert!(matches!(
            decide_soul_gem_jar_interaction(
                cfg,
                SoulGemKind::Standard,
                Some("minecraft:cow"),
                None,
                EntityTagFlags {
                    jar_release_blacklist: true,
                    ..clean
                }
            ),
            SoulGemAction::PlaceIntoJar { shatter_gem: false, .. }
        ));
        // Fragile gem ignores soul_gem_deny_list and trinity_gem_deny_list
        let both_deny = EntityTagFlags {
            soul_gem_deny_list: true,
            trinity_gem_deny_list: true,
            ..clean
        };
        assert!(matches!(
            decide_soul_gem_jar_interaction(
                cfg,
                SoulGemKind::Fragile,
                Some("minecraft:warden"),
                None,
                both_deny
            ),
            SoulGemAction::PlaceIntoJar { shatter_gem: true, .. }
        ));
        // Standard gem ignores trinity_gem_deny_list
        assert!(matches!(
            decide_soul_gem_jar_interaction(
                cfg,
                SoulGemKind::Standard,
                None,
                Some("minecraft:warden"),
                EntityTagFlags {
                    trinity_gem_deny_list: true,
                    ..clean
                }
            ),
            SoulGemAction::PickupToGem { .. }
        ));
        // Fragile shatter pitch clamps below 0.0
        assert!((fragile_shatter_pitch(-1.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn recipe_catalog_ids_and_types_match_upstream() {
        for entry in UPSTREAM_RECIPES {
            assert!(is_valid_id(entry.id), "bad recipe id: {}", entry.id);
            assert!(is_valid_id(entry.recipe_type), "bad type: {}", entry.recipe_type);
            assert!(is_valid_id(entry.input_or_reagent), "bad input: {}", entry.input_or_reagent);
            assert!(is_valid_id(entry.output_id), "bad output: {}", entry.output_id);
        }
        assert_eq!(UPSTREAM_RECIPES[1].output_id, "occultism:spirit_attuned_gem");
        assert_eq!(UPSTREAM_RECIPES[2].output_id, "minecraft:gold_ingot");
        assert_eq!(UPSTREAM_RECIPES[3].output_id, "occultism:silver_ingot");
        assert_eq!(UPSTREAM_RECIPES[4].output_id, "occultism:storage_stabilizer_tier4");
    }
}
