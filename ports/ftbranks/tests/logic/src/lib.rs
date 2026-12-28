#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{
        self, Condition, NODE_CHAT_BOLD, NODE_CHAT_COLOR, NODE_NAME_FORMAT, PermValue,
        PlayerSnapshot, RankStore, TimeUnit, ValueCheck,
    };

    fn snap(uuid: u128, name: &str) -> PlayerSnapshot {
        PlayerSnapshot {
            uuid,
            name: name.to_owned(),
            dimension: "minecraft:overworld".to_owned(),
            spawn_pos: [0, 64, 0],
            spawn_protection_radius: 16,
            ..PlayerSnapshot::default()
        }
    }

    #[test]
    fn rank_name_normalization_matches_ftb_ranks() {
        assert_eq!(rules::normalize_rank_name("Member"), "member");
        assert_eq!(rules::normalize_rank_name("MVP+"), "mvp_plus");
        assert_eq!(rules::normalize_rank_name("Super  Admin!!"), "super_admin_");
        assert_eq!(rules::normalize_rank_name("VIP++"), "vip_plus_plus");
    }

    #[test]
    fn permission_value_parsing_matches_java() {
        assert_eq!(rules::parse_permission_value("true"), PermValue::Bool(true));
        assert_eq!(rules::parse_permission_value("FALSE"), PermValue::Bool(false));
        assert_eq!(rules::parse_permission_value("42"), PermValue::Int(42));
        assert_eq!(rules::parse_permission_value("-7"), PermValue::Int(-7));
        assert_eq!(rules::parse_permission_value("3.5"), PermValue::Float(3.5));
        assert_eq!(
            rules::parse_permission_value("\"true\""),
            PermValue::Str("true".into())
        );
        assert_eq!(
            rules::parse_permission_value("\"&bVIP {name}\""),
            PermValue::Str("&bVIP {name}".into())
        );
        assert_eq!(
            rules::parse_permission_value("aqua"),
            PermValue::Str("aqua".into())
        );
    }

    #[test]
    fn default_ranks_match_ftb_ranks_defaults() {
        let store = RankStore::default();
        assert_eq!(store.rank_count(), 3);
        let sorted: Vec<&str> = store.sorted_ranks().iter().map(|r| r.id.as_str()).collect();
        assert_eq!(sorted, vec!["admin", "vip", "member"]);

        let member = store.get_rank("member").unwrap();
        assert_eq!(member.power, 1);
        assert_eq!(member.condition, Condition::AlwaysActive);

        let vip = store.get_rank("vip").unwrap();
        assert_eq!(vip.power, 50);
        assert_eq!(vip.condition, Condition::Default);
        assert_eq!(
            vip.get_permission(NODE_NAME_FORMAT),
            &PermValue::Str("&bVIP {name}".into())
        );

        let admin = store.get_rank("admin").unwrap();
        assert_eq!(admin.power, 1000);
        assert_eq!(admin.condition, Condition::Op);
        assert_eq!(
            admin.get_permission(NODE_NAME_FORMAT),
            &PermValue::Str("&2{name}".into())
        );
    }

    #[test]
    fn permission_resolution_power_override_and_dot_fallback() {
        let mut store = RankStore::default();
        let uuid = 1u128;
        let p = snap(uuid, "Alice");

        store
            .set_rank_permission("member", "command", PermValue::Bool(false))
            .unwrap();
        store
            .set_rank_permission("member", "command.help", PermValue::Bool(true))
            .unwrap();
        store
            .set_rank_permission("vip", "command.tp", PermValue::Bool(true))
            .unwrap();

        // Non-VIP member: command.help allowed, command.stop falls back to command=false.
        assert_eq!(
            store.get_permission_value(&p, "command.help"),
            PermValue::Bool(true)
        );
        assert_eq!(
            store.get_permission_value(&p, "command.stop"),
            PermValue::Bool(false)
        );
        assert_eq!(
            store.get_permission_value(&p, "command.tp"),
            PermValue::Bool(false)
        );

        // Adding VIP (power 50 > member 1) grants command.tp.
        store.add_player_to_rank(uuid, "Alice", "vip", 10).unwrap();
        assert_eq!(
            store.get_permission_value(&p, "command.tp"),
            PermValue::Bool(true)
        );

        // Direct player override beats all ranks.
        store.set_player_permission(uuid, "Alice", "command.tp", PermValue::Bool(false));
        assert_eq!(
            store.get_permission_value(&p, "command.tp"),
            PermValue::Bool(false)
        );
    }

    #[test]
    fn all_15_conditions_evaluate_accurately() {
        let mut store = RankStore::default();
        let mut p = snap(42, "Tester");

        // 1. default
        store.create_rank("r_default", 10).unwrap();
        assert!(!store.is_rank_active("r_default", &p));
        store.add_player_to_rank(42, "Tester", "r_default", 0).unwrap();
        assert!(store.is_rank_active("r_default", &p));

        // 2. always_active
        assert!(store.is_rank_active("member", &p));

        // 3. op
        assert!(!store.is_rank_active("admin", &p));
        p.op_level = 2;
        assert!(store.is_rank_active("admin", &p));

        // 4. creative_mode
        store.create_rank("r_creative", 10).unwrap();
        store
            .set_rank_condition("r_creative", Condition::CreativeMode)
            .unwrap();
        assert!(!store.is_rank_active("r_creative", &p));
        p.is_creative = true;
        assert!(store.is_rank_active("r_creative", &p));

        // 5. fake_player
        store.create_rank("r_fake", 10).unwrap();
        store
            .set_rank_condition("r_fake", Condition::FakePlayer)
            .unwrap();
        assert!(!store.is_rank_active("r_fake", &p));
        p.is_fake = true;
        assert!(store.is_rank_active("r_fake", &p));

        // 6. spawn
        store.create_rank("r_spawn", 10).unwrap();
        store
            .set_rank_condition("r_spawn", Condition::Spawn)
            .unwrap();
        p.pos = [16.5, 64.0, -16.0];
        assert!(store.is_rank_active("r_spawn", &p));
        p.pos = [17.0, 64.0, 0.0];
        assert!(!store.is_rank_active("r_spawn", &p));

        // 7. dimension
        store.create_rank("r_nether", 10).unwrap();
        store
            .set_rank_condition("r_nether", Condition::Dimension("minecraft:the_nether".into()))
            .unwrap();
        assert!(!store.is_rank_active("r_nether", &p));
        p.dimension = "minecraft:the_nether".into();
        assert!(store.is_rank_active("r_nether", &p));
        assert!(!store.is_rank_active("r_spawn", &p)); // spawn only applies in overworld

        // 8. playtime
        store.create_rank("r_veteran", 10).unwrap();
        store
            .set_rank_condition(
                "r_veteran",
                Condition::Playtime {
                    time: 2,
                    unit: TimeUnit::Hours,
                },
            )
            .unwrap();
        p.playtime_ticks = 143_999;
        assert!(!store.is_rank_active("r_veteran", &p));
        p.playtime_ticks = 144_000;
        assert!(store.is_rank_active("r_veteran", &p));

        // 9. stat
        store.create_rank("r_jumper", 10).unwrap();
        store
            .set_rank_condition(
                "r_jumper",
                Condition::Stat {
                    stat: "minecraft:jump".into(),
                    value: 100,
                    check: ValueCheck::Ge,
                },
            )
            .unwrap();
        p.stats.insert("minecraft:jump".into(), 99);
        assert!(!store.is_rank_active("r_jumper", &p));
        p.stats.insert("minecraft:jump".into(), 100);
        assert!(store.is_rank_active("r_jumper", &p));

        // 10. rank_added
        store.create_rank("r_added", 10).unwrap();
        store
            .set_rank_condition("r_added", Condition::RankAdded("r_default".into()))
            .unwrap();
        assert!(store.is_rank_active("r_added", &p));

        // 11. rank_applies
        store.create_rank("r_applies", 10).unwrap();
        store
            .set_rank_condition("r_applies", Condition::RankApplies("r_nether".into()))
            .unwrap();
        assert!(store.is_rank_active("r_applies", &p));

        // 12-15. not, and, or, xor
        store.create_rank("r_not", 10).unwrap();
        store
            .set_rank_condition("r_not", Condition::Not(Box::new(Condition::FakePlayer)))
            .unwrap();
        assert!(!store.is_rank_active("r_not", &p));

        store.create_rank("r_and", 10).unwrap();
        store
            .set_rank_condition(
                "r_and",
                Condition::And(vec![Condition::Op, Condition::CreativeMode]),
            )
            .unwrap();
        assert!(store.is_rank_active("r_and", &p));

        store.create_rank("r_or", 10).unwrap();
        store
            .set_rank_condition(
                "r_or",
                Condition::Or(vec![Condition::Spawn, Condition::Op]),
            )
            .unwrap();
        assert!(store.is_rank_active("r_or", &p));

        store.create_rank("r_xor", 10).unwrap();
        store
            .set_rank_condition(
                "r_xor",
                Condition::Xor(Box::new(Condition::Op), Box::new(Condition::Spawn)),
            )
            .unwrap();
        assert!(store.is_rank_active("r_xor", &p));
    }

    #[test]
    fn rank_applies_cycle_terminates_safely() {
        let mut store = RankStore::default();
        let p = snap(7, "Looper");
        store.create_rank("a", 10).unwrap();
        store.create_rank("b", 10).unwrap();
        store
            .set_rank_condition("a", Condition::RankApplies("b".into()))
            .unwrap();
        store
            .set_rank_condition("b", Condition::RankApplies("a".into()))
            .unwrap();
        assert!(!store.is_rank_active("a", &p));
        assert!(!store.is_rank_active("b", &p));
    }

    #[test]
    fn condition_json_and_xor_arity_validation() {
        let cond = rules::parse_condition(
            r#"{"type":"and","conditions":["op",{"type":"playtime","time":30,"time_unit":"minutes"}]}"#,
        )
        .unwrap();
        assert_eq!(
            cond,
            Condition::And(vec![
                Condition::Op,
                Condition::Playtime {
                    time: 30,
                    unit: TimeUnit::Minutes
                }
            ])
        );
        let bad_xor = rules::parse_condition(r#"{"type":"xor","conditions":["op"]}"#);
        assert!(bad_xor.is_err());
        let bad_stat = rules::parse_condition(r#"{"type":"stat","stat":"minecraft:jump"}"#);
        assert!(bad_stat.is_err());
    }

    #[test]
    fn formatted_name_and_chat_style_parsing() {
        let spans = rules::parse_formatted_name("&b&lVIP &#ff8800{name}&r!", "Alex").unwrap();
        assert_eq!(rules::spans_plain_text(&spans), "VIP Alex!");
        assert_eq!(spans[0].style.color.as_deref(), Some("aqua"));
        assert_eq!(spans[0].style.bold, Some(true));
        assert_eq!(spans[1].style.color.as_deref(), Some("#ff8800"));
        assert_eq!(spans[2].style.color, None);

        assert!(rules::parse_formatted_name("bad &", "Alex").is_err());
        assert!(rules::parse_formatted_name("bad {a{b}}", "Alex").is_err());
        assert!(rules::parse_formatted_name("bad {", "Alex").is_err());

        let mut store = RankStore::default();
        store
            .set_rank_permission("member", NODE_CHAT_COLOR, PermValue::Str("gold".into()))
            .unwrap();
        store
            .set_rank_permission("member", NODE_CHAT_BOLD, PermValue::Bool(true))
            .unwrap();
        let style = store.chat_style_for(&snap(1, "Alex"));
        assert_eq!(style.color.as_deref(), Some("gold"));
        assert_eq!(style.bold, Some(true));
    }

    #[test]
    fn command_line_gating_stops_at_arguments() {
        let mut store = RankStore::default();
        let p = snap(1, "Alex");
        store
            .set_rank_permission("member", "command.gamemode", PermValue::Bool(false))
            .unwrap();
        assert_eq!(store.check_command_line(&p, "gamemode creative @s"), Some(false));
        assert_eq!(store.check_command_line(&p, "/gamemode survival"), Some(false));
        assert_eq!(store.check_command_line(&p, "help"), None);
        assert!(!store.is_root_command_allowed(&p, "gamemode"));
        assert!(store.is_root_command_allowed(&p, "help"));
    }

    #[test]
    fn ranks_and_players_json_roundtrip() {
        let mut store = RankStore::default();
        store.create_rank("helper", 25).unwrap();
        store
            .set_rank_condition(
                "helper",
                Condition::Stat {
                    stat: "minecraft:play_time".into(),
                    value: 72000,
                    check: ValueCheck::Ge,
                },
            )
            .unwrap();
        store
            .set_rank_permission("helper", "ftbranks.name_format", PermValue::Str("&e[Helper] {name}".into()))
            .unwrap();
        store
            .set_rank_permission("helper", "test.limit", PermValue::Int(12))
            .unwrap();
        store
            .set_rank_permission("helper", "test.flag", PermValue::Bool(true))
            .unwrap();
        let uuid = 0x1234_5678_9abc_def0_0123_4567_89ab_cdef;
        store.add_player_to_rank(uuid, "Sam", "helper", 1_700_000_000).unwrap();
        store.set_player_permission(uuid, "Sam", "custom.note", PermValue::Str("vip".into()));

        let rjson = store.ranks_to_json();
        let pjson = store.players_to_json();

        let mut loaded = RankStore::new_empty();
        assert_eq!(loaded.load_ranks_json(&rjson).unwrap(), 4);
        assert_eq!(loaded.load_players_json(&pjson).unwrap(), 1);
        assert_eq!(loaded.ranks_to_json(), rjson);
        assert_eq!(loaded.players_to_json(), pjson);
    }

    #[test]
    fn readme_lists_sorted_command_nodes() {
        let txt = rules::generate_readme(&["tp".into(), "ftbranks".into(), "help".into(), "tp".into()]);
        assert!(txt.contains("=== FTB Ranks ==="));
        assert!(txt.contains("command.ftbranks\ncommand.help\ncommand.tp"));
        assert!(txt.contains(NODE_NAME_FORMAT));
    }

    #[test]
    fn uuid_format_and_parse_roundtrip() {
        let u = 0x0123_4567_89ab_cdef_fedc_ba98_7654_3210;
        let s = rules::format_uuid(u);
        assert_eq!(s, "01234567-89ab-cdef-fedc-ba9876543210");
        assert_eq!(rules::parse_uuid(&s), Some(u));
    }
}
