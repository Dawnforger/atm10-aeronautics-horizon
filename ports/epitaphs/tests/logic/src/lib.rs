#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_constants_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(GRAVE_BLOCK_ID));
        assert!(is_valid_id(SOULBOUND_ENCHANTMENT));
        assert!(is_valid_id(EXPERIENCE_SOULBOUND_ENCHANTMENT));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad Id!"));
    }

    #[test]
    fn config_defaults_match_epconfig_server() {
        let cfg = ServerConfig::default();
        assert_eq!(cfg.backup_interval_minutes, 10);
        assert_eq!(cfg.max_backups, 10);
        assert_eq!(cfg.max_old_deaths, 5);
        let clamped = ServerConfig {
            backup_interval_minutes: 0,
            max_backups: 0,
            max_old_deaths: 0,
        }
        .normalized();
        assert_eq!(clamped.backup_interval_minutes, 0);
        assert_eq!(clamped.max_backups, 1);
        assert_eq!(clamped.max_old_deaths, 1);
    }

    #[test]
    fn math_utils_split_matches_java() {
        assert_eq!(split_evenly(10, 4), vec![3, 3, 2, 2]);
        assert_eq!(split_evenly(100, 4), vec![25, 25, 25, 25]);
        assert_eq!(split_evenly(1, 4), vec![1, 0, 0, 0]);
        assert_eq!(split_evenly(0, 4), vec![0, 0, 0, 0]);
        assert_eq!(split_evenly(5, 0), Vec::<i32>::new());
    }

    #[test]
    fn soulbound_xp_quarters_exact() {
        assert_eq!(soulbound_xp_to_save(100, 0), 0);
        assert_eq!(soulbound_xp_to_save(100, 1), 25);
        assert_eq!(soulbound_xp_to_save(100, 2), 50);
        assert_eq!(soulbound_xp_to_save(100, 3), 75);
        assert_eq!(soulbound_xp_to_save(100, 4), 100);
        assert_eq!(soulbound_xp_to_save(100, 6), 100);
        assert_eq!(soulbound_xp_to_save(10, 1), 3);
        assert_eq!(soulbound_xp_to_save(10, 2), 6);
        assert_eq!(soulbound_xp_to_save(10, 3), 8);
        assert_eq!(soulbound_xp_to_save(10, 4), 10);
        assert_eq!(soulbound_xp_to_save(-5, 2), 0);
    }

    #[test]
    fn enchantment_checks_and_inventory_partition() {
        assert!(is_soulbound_enchant("epitaphs:soulbound"));
        assert!(is_soulbound_enchant("epitaphs:experience_soulbound"));
        assert!(!is_soulbound_enchant("epitaphs:experience_soulbound") == false);
        assert!(is_xp_soulbound_enchant("epitaphs:experience_soulbound"));
        assert!(!is_xp_soulbound_enchant("epitaphs:soulbound"));
        assert!(!is_soulbound_enchant("minecraft:mending"));

        let items = vec![
            (0u32, "sword"),
            (36u32, "xp_boots"),
            (39u32, "sb_helmet"),
            (5u32, "xp_in_bag"),
        ];
        let xp_armor = count_xp_bound_armor(&items, |name| name.starts_with("xp_"));
        assert_eq!(xp_armor, 1);
        let (kept, grave) = partition_inventory(items, |name| {
            name.starts_with("sb_") || name.starts_with("xp_")
        });
        assert_eq!(kept.len(), 3);
        assert_eq!(grave, vec![(0, "sword")]);
    }

    #[test]
    fn grave_access_control() {
        let owner = 1u128;
        let other = 2u128;
        assert_eq!(
            evaluate_grave_access(owner, 0, owner, "Steve"),
            AccessDecision::Owner
        );
        assert_eq!(
            evaluate_grave_access(owner, 4, owner, "Steve"),
            AccessDecision::Owner
        );
        assert_eq!(
            evaluate_grave_access(other, 2, owner, "Steve"),
            AccessDecision::OpBypass
        );
        assert_eq!(
            evaluate_grave_access(other, 4, owner, "Steve"),
            AccessDecision::OpBypass
        );
        assert_eq!(
            evaluate_grave_access(other, 1, owner, "Steve"),
            AccessDecision::Denied {
                owner_name: "Steve".into()
            }
        );
    }

    #[test]
    fn command_link_helpers_match_upstream() {
        assert_eq!(
            teleport_command("minecraft:the_nether", [12, 64, -8]),
            "/execute in minecraft:the_nether run tp @s 12 64 -8"
        );
        assert_eq!(highlight_latest_command(), "/epitaphs highlight latest");
        assert_eq!(
            recover_command(false, "Steve", 12345),
            "/epitaphs recover player Steve 12345"
        );
        assert_eq!(
            recover_command(true, "00000000-0000-0000-0000-000000000001", 67890),
            "/epitaphs recover uuid 00000000-0000-0000-0000-000000000001 67890"
        );
        assert_eq!(msg_autofill_command(), "Autofill command");
        assert_eq!(msg_copy_to_clipboard(), "Copy to clipboard");
        assert_eq!(
            msg_grave_op_bypass(),
            "You have sufficient permission to bypass this grave's access"
        );
    }

    #[test]
    fn choose_safe_spot_prefers_supported_then_replaceable_then_clamped() {
        let origin = [0, -100, 0];
        let unsupported = SpotCandidate {
            pos: [0, -63, 0],
            replaceable: true,
            below_supported: false,
            in_bounds: true,
        };
        let supported_far = SpotCandidate {
            pos: [2, -62, 0],
            replaceable: true,
            below_supported: true,
            in_bounds: true,
        };
        let out_of_bounds = SpotCandidate {
            pos: [0, -64, 0],
            replaceable: true,
            below_supported: true,
            in_bounds: false,
        };
        assert_eq!(
            choose_safe_spot(origin, -64, 320, &[unsupported, supported_far, out_of_bounds]),
            [2, -62, 0]
        );
        assert_eq!(
            choose_safe_spot(origin, -64, 320, &[unsupported]),
            [0, -63, 0]
        );
        assert_eq!(choose_safe_spot(origin, -64, 320, &[]), [0, -63, 0]);
        assert_eq!(choose_safe_spot([10, 400, 5], -64, 320, &[]), [10, 319, 5]);
    }

    #[test]
    fn backup_interval_and_pruning() {
        assert!(!should_run_backup(0, 1_000_000, 0));
        assert!(should_run_backup(0, 1_000, 10));
        assert!(!should_run_backup(1_000, 1_000 + 599_999, 10));
        assert!(should_run_backup(1_000, 1_000 + 600_000, 10));

        assert_eq!(BackupType::Death.filename(1234), "death_1234.epb");
        assert_eq!(
            BackupType::parse_filename("save_99999.epb"),
            Some((BackupType::Save, 99999))
        );
        assert_eq!(
            BackupType::parse_filename("old_42.epb"),
            Some((BackupType::OldDeath, 42))
        );
        assert_eq!(BackupType::parse_filename("notes.txt"), None);

        let entries = vec![
            (BackupType::Save, 10, "save_10.epb".into()),
            (BackupType::Save, 30, "save_30.epb".into()),
            (BackupType::Save, 20, "save_20.epb".into()),
            (BackupType::Death, 5, "death_5.epb".into()),
        ];
        assert_eq!(
            select_backups_to_prune(&entries, BackupType::Save, 2),
            vec!["save_10.epb".to_owned()]
        );
        assert!(select_backups_to_prune(&entries, BackupType::Death, 1).is_empty());
    }

    #[test]
    fn backup_record_and_location_roundtrip() {
        let uuid = 0x1234_5678_9abc_def0_1122_3344_5566_7788_u128;
        assert_eq!(
            parse_uuid_str(&format_uuid_dashed(uuid)),
            Some(uuid)
        );
        let raw_bytes = vec![0x0a, 0x00, 0x01, 0xff];
        assert_eq!(hex_to_bytes(&bytes_to_hex(&raw_bytes)), Some(raw_bytes));
        assert_eq!(hex_to_bytes("abc"), None);

        let rec = BackupRecord {
            owner_uuid: uuid,
            owner_name: "Steve|The\\Builder".into(),
            timestamp_ms: 1_700_000_000_123,
            kind: BackupType::Death,
            dimension: "minecraft:the_nether".into(),
            pos: [-12, 70, 345],
            total_xp: 420,
            items: vec![
                SavedItem {
                    slot: 0,
                    nbt_hex: "0a00".into(),
                },
                SavedItem {
                    slot: 36,
                    nbt_hex: "deadbeef".into(),
                },
            ],
        };
        let encoded = rec.encode();
        let decoded = BackupRecord::decode(&encoded).expect("valid backup decode");
        assert_eq!(decoded, rec);
        assert!(!decoded.is_empty());

        let mut locs = LocationData::default();
        locs.add(LocationEntry {
            timestamp_ms: 100,
            dimension: "minecraft:overworld".into(),
            pos: [1, 64, 2],
        });
        locs.add(LocationEntry {
            timestamp_ms: 200,
            dimension: "minecraft:the_nether".into(),
            pos: [3, 40, -5],
        });
        let dec_locs = LocationData::decode(&locs.encode());
        assert_eq!(dec_locs.latest().unwrap().timestamp_ms, 200);
        assert_eq!(dec_locs.all().len(), 2);

        let tracked = TrackedLocation {
            dimension: "minecraft:overworld".into(),
            pos: [10, 64, -20],
        };
        assert_eq!(TrackedLocation::decode(&tracked.encode()), Some(tracked.clone()));
        assert!(tracked.matches("minecraft:overworld", [10, 64, -20]));
        assert!(!tracked.matches("minecraft:the_end", [10, 64, -20]));
    }

    #[test]
    fn explosion_filter_retains_non_grave_positions() {
        let mut blocks = vec![[0, 100, 0], [1, 100, 0], [0, 101, 0]];
        filter_non_grave_positions(&mut blocks, |pos| pos == [0, 100, 0]);
        assert_eq!(blocks, vec![[1, 100, 0], [0, 101, 0]]);
    }

    #[test]
    fn message_formatting_matches_en_us_lang() {
        assert_eq!(
            msg_grave_created([1, 64, -5]),
            "Created a grave with your items at [1, 64, -5]"
        );
        assert_eq!(
            msg_grave_no_access("Satherov"),
            "This grave belongs to Satherov. You cannot access it"
        );
        assert_eq!(
            msg_list_latest([10, 20, 30], "minecraft:overworld"),
            "Your latest death was at [10, 20, 30] in minecraft:overworld"
        );
        assert_eq!(
            msg_highlight_invalid("bad"),
            "Invalid death timestamp 'bad'"
        );
        assert_eq!(msg_distance_to_grave(12.34), "Distance to grave: 12.3");
    }
}
