#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::BTreeMap;

    #[test]
    fn mod_id_validation() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(SPEED_MODIFIER_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Invalid Upper"));
    }

    #[test]
    fn teleport_pos_math_and_format() {
        let a = TeleportPos::new("minecraft:overworld", 0.5, 64.0, 0.5, 90.0, 0.0);
        let b = TeleportPos::new("minecraft:overworld", 3.5, 68.0, 0.5, 0.0, 0.0);
        assert!(a.same_dimension(&b));
        assert!((a.distance_to(&b) - 5.0).abs() < 1e-6);
        assert_eq!(a.block_coords(), [0, 64, 0]);
        assert_eq!(a.format_short(), "minecraft:overworld (0, 64, 0)");
    }

    #[test]
    fn wildcard_dimension_filter() {
        assert!(wildcard_matches("*", "minecraft:the_end"));
        assert!(wildcard_matches("minecraft:*", "minecraft:the_nether"));
        assert!(!wildcard_matches("minecraft:*", "ad_astra:moon"));
        assert!(wildcard_matches("*:moon", "ad_astra:moon"));
        assert!(wildcard_matches("a*b*c", "axxxbyyyc"));
        assert!(!wildcard_matches("a*b*c", "axxxcyyyb"));

        let cfg = FtbeConfig::default();
        assert!(!cfg.can_rtp("minecraft:the_end", false));
        assert!(cfg.can_rtp("minecraft:the_end", true));
        assert!(cfg.can_rtp("minecraft:overworld", false));

        let mut restricted = FtbeConfig::default();
        restricted.teleport_blacklist_from = DimensionFilter::new(vec!["custom:*".to_owned()]);
        restricted.teleport_blacklist_to = DimensionFilter::new(vec!["minecraft:the_end".to_owned()]);
        assert!(restricted.can_teleport("custom:prison", "minecraft:overworld", false).is_err());
        assert!(restricted.can_teleport("minecraft:overworld", "minecraft:the_end", false).is_err());
        assert!(restricted.can_teleport("custom:prison", "minecraft:the_end", true).is_ok());
    }

    #[test]
    fn duration_parsing_and_formatting() {
        assert_eq!(DurationSpec::parse("*"), Ok(DurationSpec::Indefinite));
        assert_eq!(DurationSpec::parse("30s"), Ok(DurationSpec::Seconds(30)));
        assert_eq!(DurationSpec::parse("5m"), Ok(DurationSpec::Seconds(300)));
        assert_eq!(DurationSpec::parse("1.5h"), Ok(DurationSpec::Seconds(5400)));
        assert_eq!(DurationSpec::parse("2d"), Ok(DurationSpec::Seconds(172_800)));
        assert_eq!(DurationSpec::parse("1w"), Ok(DurationSpec::Seconds(604_800)));
        assert_eq!(DurationSpec::parse("0s"), Ok(DurationSpec::Seconds(0)));
        assert!(DurationSpec::parse("bad").is_err());
        assert!(DurationSpec::parse("10x").is_err());
        assert!(DurationSpec::parse("-5s").is_err());

        assert_eq!(format_duration_secs(0), "0s");
        assert_eq!(format_duration_secs(45), "45s");
        assert_eq!(format_duration_secs(90_061), "1d 1h 1m 1s");
        assert_eq!(DurationSpec::Indefinite.to_secs_i64(), -1);
    }

    #[test]
    fn cooldown_calculations() {
        assert_eq!(remaining_cooldown_secs(None, 30, 1000), 0);
        assert_eq!(remaining_cooldown_secs(Some(1000), 0, 1000), 0);
        assert_eq!(remaining_cooldown_secs(Some(1000), 10, 1000), 10);
        assert_eq!(remaining_cooldown_secs(Some(1000), 10, 5500), 6);
        assert_eq!(remaining_cooldown_secs(Some(1000), 10, 11_000), 0);
        assert_eq!(remaining_cooldown_secs(Some(1000), 10, 20_000), 0);
    }

    #[test]
    fn homes_and_history_rules() {
        let mut p = PlayerData::default();
        let pos1 = TeleportPos::new("minecraft:overworld", 10.0, 64.0, 20.0, 0.0, 0.0);
        let pos2 = TeleportPos::new("minecraft:overworld", 30.0, -70.0, 40.0, 0.0, 0.0);
        assert!(p.set_home("Base", pos1.clone(), 1, -60).is_ok());
        assert_eq!(p.get_home("base"), Some(&pos1));
        assert!(p.set_home("Second", pos1.clone(), 1, -60).is_err());
        assert!(p.set_home("Base", pos2.clone(), 1, -60).is_err());
        assert!(p.set_home("Base", pos1.clone(), 1, -60).is_ok());
        assert!(p.delete_home("BASE"));
        assert!(!p.delete_home("missing"));

        for i in 0..5 {
            p.push_history(
                TeleportPos::new("minecraft:overworld", i as f64, 64.0, 0.0, 0.0, 0.0),
                3,
            );
        }
        assert_eq!(p.teleport_history.len(), 3);
        assert_eq!(p.pop_history().unwrap().x, 4.0);
        assert_eq!(p.pop_history().unwrap().x, 3.0);
        assert_eq!(p.pop_history().unwrap().x, 2.0);
        assert!(p.pop_history().is_none());
    }

    #[test]
    fn mute_expiry_and_indefinite() {
        let mut p = PlayerData {
            muted: true,
            muted_until_ms: Some(10_000),
            ..Default::default()
        };
        assert_eq!(p.check_muted(5_000), Some(Some(5)));
        assert_eq!(p.check_muted(10_000), None);
        assert!(!p.muted);

        p.muted = true;
        p.muted_until_ms = None;
        assert_eq!(p.check_muted(999_999), Some(None));
    }

    #[test]
    fn warmup_queue_complete_and_move_cancel() {
        let mut q = WarmupQueue::default();
        let start = TeleportPos::new("minecraft:overworld", 0.0, 64.0, 0.0, 0.0, 0.0);
        let dest = TeleportPos::new("minecraft:overworld", 100.0, 64.0, 100.0, 0.0, 0.0);
        q.schedule(WarmupEntry {
            player: 1,
            command_key: "home".to_owned(),
            start_pos: start.clone(),
            start_health: Some(20.0),
            target: dest.clone(),
            ready_at_ms: 5_000,
            pop_history: false,
        });
        q.schedule(WarmupEntry {
            player: 2,
            command_key: "spawn".to_owned(),
            start_pos: start.clone(),
            start_health: Some(20.0),
            target: dest,
            ready_at_ms: 5_000,
            pop_history: false,
        });

        let mut pos = BTreeMap::new();
        pos.insert(1, TeleportPos::new("minecraft:overworld", 0.1, 64.0, 0.0, 0.0, 0.0));
        pos.insert(2, TeleportPos::new("minecraft:overworld", 0.5, 64.0, 0.0, 0.0, 0.0));
        let r1 = q.tick(2_000, &pos, WARMUP_MOVE_THRESHOLD);
        assert!(r1.completed.is_empty());
        assert_eq!(r1.cancelled_moved.len(), 1);
        assert_eq!(r1.cancelled_moved[0].player, 2);

        let r2 = q.tick(5_000, &pos, WARMUP_MOVE_THRESHOLD);
        assert_eq!(r2.completed.len(), 1);
        assert_eq!(r2.completed[0].player, 1);
        assert!(q.is_empty());
    }

    #[test]
    fn tpa_lifecycle_and_expiration() {
        let mut store = TpaStore::default();
        assert!(store.create(1, 1, false, 0).is_err());
        let r1 = store.create(1, 2, false, 1_000).unwrap();
        assert!(store.create(1, 2, true, 2_000).is_err());
        let r2 = store.create(3, 2, true, 3_000).unwrap();

        let taken = store.take_for_target(2, None).unwrap();
        assert_eq!(taken.id, r2.id);
        let expired = store.prune_expired(62_000, TPA_TIMEOUT_MS);
        assert_eq!(expired.len(), 1);
        assert_eq!(expired[0].id, r1.id);
        assert!(store.is_empty());
    }

    #[test]
    fn kit_claim_rules() {
        let one_time = Kit {
            name: "starter".to_owned(),
            items: vec![KitItem {
                id: "minecraft:stone_pickaxe".to_owned(),
                count: 1,
                snbt: None,
            }],
            cooldown_secs: -1,
            autogrant: true,
        };
        let mut p = PlayerData::default();
        assert_eq!(p.check_kit_claim(&one_time, 1_000), KitClaimCheck::Allowed);
        p.mark_kit_claimed("Starter", 1_000);
        assert_eq!(
            p.check_kit_claim(&one_time, 100_000),
            KitClaimCheck::OneTimeAlreadyClaimed
        );
        assert!(p.reset_kit_cooldown("starter"));
        assert_eq!(p.check_kit_claim(&one_time, 100_000), KitClaimCheck::Allowed);

        let timed = Kit {
            name: "daily".to_owned(),
            items: Vec::new(),
            cooldown_secs: 60,
            autogrant: false,
        };
        p.mark_kit_claimed("daily", 5_000);
        assert_eq!(
            p.check_kit_claim(&timed, 35_000),
            KitClaimCheck::OnCooldown { remaining_secs: 30 }
        );
        assert_eq!(p.check_kit_claim(&timed, 65_000), KitClaimCheck::Allowed);
    }

    #[test]
    fn speed_nick_near_rtp_and_leaderboard_helpers() {
        assert_eq!(speed_percent_to_modifier(0), Ok(0.0));
        assert_eq!(speed_percent_to_modifier(100), Ok(1.0));
        assert_eq!(speed_percent_to_modifier(-100), Ok(-1.0));
        assert!(speed_percent_to_modifier(2001).is_err());

        assert_eq!(validate_nickname("  Builder  ", MAX_NICKNAME_LEN), Ok("Builder".to_owned()));
        assert_eq!(validate_nickname("", MAX_NICKNAME_LEN), Ok(String::new()));
        assert!(validate_nickname(&"a".repeat(31), MAX_NICKNAME_LEN).is_err());

        assert_eq!(resolve_near_radius(200, false), (NEAR_NON_OP_MAX_RADIUS, true));
        assert_eq!(resolve_near_radius(200, true), (200, false));
        assert_eq!(resolve_near_radius(10, false), (10, false));

        assert!(is_rtp_unsafe_block("minecraft:oak_leaves"));
        assert!(is_rtp_unsafe_block("minecraft:lava"));
        assert!(is_rtp_unsafe_block("minecraft:bedrock"));
        assert!(!is_rtp_unsafe_block("minecraft:grass_block"));
        assert!(is_rtp_ignored_biome("minecraft:deep_ocean"));
        assert!(!is_rtp_ignored_biome("minecraft:plains"));

        let mut rng = 42u64;
        for _ in 0..50 {
            let (x, z) = pick_rtp_candidate(&mut rng, 100, -50, 500, 1000);
            let d = (((x - 100) as f64).powi(2) + ((z + 50) as f64).powi(2)).sqrt();
            assert!((498.0..=1002.0).contains(&d), "candidate distance {d} out of range");
        }

        assert_eq!(format_leaderboard_time(20 * (3600 + 120 + 5)), "01h 02m 05s");
        assert_eq!(LeaderboardKind::parse("deaths"), Some(LeaderboardKind::Deaths));
        assert_eq!(LeaderboardKind::DistanceWalked.format_value(12345), "123.5m");
    }

    #[test]
    fn world_data_encode_decode_roundtrip() {
        let mut wd = WorldData::default();
        wd.set_warp(
            "hub",
            TeleportPos::new("minecraft:overworld", 0.5, 80.0, -12.5, 180.0, -5.0),
        )
        .unwrap();
        wd.kits.insert(
            "starter".to_owned(),
            Kit {
                name: "starter".to_owned(),
                items: vec![KitItem {
                    id: "minecraft:bread".to_owned(),
                    count: 16,
                    snbt: Some("{id:\"minecraft:bread\",count:16}".to_owned()),
                }],
                cooldown_secs: -1,
                autogrant: true,
            },
        );
        let p = wd.player_mut(0x0123_4567_89ab_cdef_0011_2233_4455_6677);
        p.last_known_name = "Alice".to_owned();
        p.nickname = "Ali\tce\\Best".to_owned();
        p.muted = true;
        p.muted_until_ms = Some(99_000);
        p.fly = true;
        p.god = true;
        p.recording = RecordingStatus::Streaming;
        p.last_seen = Some(TeleportPos::new("minecraft:the_nether", 12.0, 64.0, 8.0, 45.0, 0.0));
        p.homes.insert(
            "home".to_owned(),
            TeleportPos::new("minecraft:overworld", 100.0, 70.0, -200.0, 90.0, 10.0),
        );
        p.push_history(
            TeleportPos::new("minecraft:overworld", 5.0, 64.0, 5.0, 0.0, 0.0),
            10,
        );
        p.cooldowns.insert("home".to_owned(), 42_000);
        p.kit_claims.insert("starter".to_owned(), 1_000);

        let encoded = encode_world_data(&wd);
        let decoded = decode_world_data(&encoded);
        assert_eq!(decoded, wd);
    }

    #[test]
    fn config_encode_decode_roundtrip_and_overrides() {
        let mut cfg = FtbeConfig::default();
        cfg.max_homes = 5;
        cfg.home_min_y = -32;
        cfg.back.warmup_secs = 3;
        cfg.rtp.cooldown_secs = 120;
        cfg.rtp_dimension_whitelist = DimensionFilter::new(vec!["minecraft:overworld".to_owned()]);
        cfg.rtp_dimension_blacklist = DimensionFilter::new(vec!["minecraft:the_end".to_owned(), "custom:*".to_owned()]);
        cfg.teleport_blacklist_from = DimensionFilter::new(vec!["prison:cell".to_owned()]);
        cfg.near_non_op_max_radius = 64;
        cfg.max_nickname_len = 24;
        cfg.god = false;

        let encoded = encode_config(&cfg);
        let decoded = decode_config(&encoded);
        assert_eq!(decoded, cfg);

        // Partial override preserves defaults for unspecified keys and ignores bad values.
        let partial = decode_config("# comment\nhome.max = 3\nnear.enabled = false\nrtp.max_tries = notanint\n");
        assert_eq!(partial.max_homes, 3);
        assert!(!partial.near);
        assert_eq!(partial.rtp_max_tries, FtbeConfig::default().rtp_max_tries);
        assert_eq!(partial.max_back, FtbeConfig::default().max_back);
    }

    #[test]
    fn leaderboard_all_nine_kinds_and_derived_formatting() {
        assert_eq!(LeaderboardKind::ALL.len(), 9);
        assert_eq!(LeaderboardKind::parse("deaths_per_hour"), Some(LeaderboardKind::DeathsPerHour));
        assert_eq!(LeaderboardKind::parse("dph"), Some(LeaderboardKind::DeathsPerHour));
        assert_eq!(LeaderboardKind::parse("time_since_death"), Some(LeaderboardKind::TimeSinceDeath));
        assert_eq!(LeaderboardKind::parse("damage_dealt"), Some(LeaderboardKind::DamageDealt));

        assert_eq!(format_leaderboard_distance(12_345), "123.5m");
        assert_eq!(format_leaderboard_distance(125_000), "1.25km");
        assert_eq!(format_leaderboard_damage(155), "15.50");
        assert_eq!(LeaderboardKind::DamageDealt.format_value(200), "20.00");
        assert_eq!(LeaderboardKind::TimeSinceDeath.format_value(20 * 65), "00h 01m 05s");
        assert_eq!(compute_deaths_per_hour(0, 72_000), None);
        assert_eq!(compute_deaths_per_hour(2, 0), None);
        let (dph, formatted) = compute_deaths_per_hour(3, 36_000).unwrap();
        assert!((dph - 6.0).abs() < 1e-6);
        assert_eq!(formatted, "6.00");
    }

    #[test]
    fn warmup_cancel_on_damage_and_dimension_change() {
        let mut q = WarmupQueue::default();
        let start = TeleportPos::new("minecraft:overworld", 0.0, 64.0, 0.0, 0.0, 0.0);
        let dest = TeleportPos::new("minecraft:overworld", 50.0, 64.0, 50.0, 0.0, 0.0);
        q.schedule(WarmupEntry {
            player: 10,
            command_key: "home".to_owned(),
            start_pos: start.clone(),
            start_health: Some(20.0),
            target: dest.clone(),
            ready_at_ms: 5_000,
            pop_history: true,
        });
        q.schedule(WarmupEntry {
            player: 11,
            command_key: "warp".to_owned(),
            start_pos: start,
            start_health: Some(20.0),
            target: dest,
            ready_at_ms: 5_000,
            pop_history: false,
        });

        let mut positions = BTreeMap::new();
        positions.insert(10, TeleportPos::new("minecraft:overworld", 0.0, 64.0, 0.0, 0.0, 0.0));
        positions.insert(11, TeleportPos::new("minecraft:the_nether", 0.0, 64.0, 0.0, 0.0, 0.0));
        let mut healths = BTreeMap::new();
        healths.insert(10, 18.0);
        healths.insert(11, 20.0);

        let res = q.tick_with_health(2_000, &positions, &healths, WARMUP_MOVE_THRESHOLD);
        assert!(res.completed.is_empty());
        assert_eq!(res.cancelled_damaged.len(), 1);
        assert_eq!(res.cancelled_damaged[0].player, 10);
        assert_eq!(res.cancelled_moved.len(), 1);
        assert_eq!(res.cancelled_moved[0].player, 11);
        assert!(q.is_empty());
    }

    #[test]
    fn tpa_expiry_prune_on_create_and_take() {
        let mut store = TpaStore::default();
        let r1 = store.create(1, 2, false, 1_000).unwrap();
        // Still active: duplicate rejected.
        assert!(store.create(1, 2, false, 10_000).is_err());
        // Past timeout: stale request is pruned automatically and a fresh one succeeds.
        let r2 = store.create(1, 2, true, 1_000 + TPA_TIMEOUT_MS).unwrap();
        assert_ne!(r1.id, r2.id);
        assert!(r2.here);
        // Taking after expiration yields None.
        assert!(store.take_for_target_at(2, None, 1_000 + 2 * TPA_TIMEOUT_MS, TPA_TIMEOUT_MS).is_none());
        assert!(store.is_empty());
    }

    #[test]
    fn kit_name_validation_and_custom_near_radius() {
        assert_eq!(validate_kit_name(" Starter "), Ok("starter".to_owned()));
        assert!(validate_kit_name("   ").is_err());
        assert!(validate_kit_name("bad name").is_err());
        assert_eq!(resolve_near_radius_with_max(100, false, 48), (48, true));
        assert_eq!(resolve_near_radius_with_max(32, false, 48), (32, false));
        assert_eq!(resolve_near_radius_with_max(500, true, 48), (500, false));
    }

    #[test]
    fn unix_times_of_version_1_hold_nobody_back() {
        let mut wd = WorldData::default();
        let p = wd.player_mut(7);
        p.cooldowns.insert("home".to_owned(), 1_767_000_000_000);
        p.mark_kit_claimed("once", 1_767_000_000_000);
        p.mark_kit_claimed("daily", 1_767_000_000_000);
        p.muted = true;
        p.muted_until_ms = Some(1_767_000_060_000);
        let kit = |name: &str, cooldown_secs| Kit {
            name: name.to_owned(),
            items: Vec::new(),
            cooldown_secs,
            autogrant: false,
        };
        let saved = encode_world_data(&wd);
        // The world is two days old.
        let now = 2 * 86_400_000;

        let mut old = decode_world_data(&saved.replacen("FTBE\t2", "FTBE\t1", 1));
        let p = old.player_mut(7);
        assert!(p.cooldowns.is_empty());
        assert_eq!(p.check_kit_claim(&kit("daily", 86_400), now), KitClaimCheck::Allowed);
        assert_eq!(p.check_kit_claim(&kit("once", -1), now), KitClaimCheck::OneTimeAlreadyClaimed);
        assert_eq!(p.check_muted(now), None);

        assert_eq!(decode_world_data(&saved), wd, "version 2 is read as it is");
    }
}
