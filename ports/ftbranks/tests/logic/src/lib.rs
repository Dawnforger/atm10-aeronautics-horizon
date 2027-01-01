#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{
        parse_json, parse_condition,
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

    #[test]
    fn reserved_rank_fields_rejected_on_set_permission() {
        let mut store = RankStore::default();
        let err_cond = store
            .set_rank_permission("member", "condition", PermValue::Str("op".into()))
            .unwrap_err();
        assert!(err_cond.contains("/ftbranks condition"));
        assert!(
            store
                .set_rank_permission("member", "name", PermValue::Str("Bad".into()))
                .is_err()
        );
        assert!(
            store
                .set_rank_permission("member", "power", PermValue::Int(999))
                .is_err()
        );
        assert!(
            store
                .set_rank_permission("member", ".*", PermValue::Bool(true))
                .is_err()
        );
        assert!(
            store
                .set_rank_permission("member", "", PermValue::Bool(true))
                .is_err()
        );
        // Existing rank metadata remains uncorrupted.
        let m = store.get_rank("member").unwrap();
        assert_eq!(m.name, "Member");
        assert_eq!(m.power, 1);
        assert_eq!(m.condition, Condition::AlwaysActive);
    }

    #[test]
    fn wildcard_star_suffix_stripped_on_load_and_marks_dirty() {
        let ranks_json = r#"{
            "member": {
                "name": "Member",
                "power": 1,
                "condition": "always_active",
                "command.help.*": true,
                "ftb.home.*.*": 5,
                ".*": true
            }
        }"#;
        let mut store = RankStore::new_empty();
        assert_eq!(store.load_ranks_json(ranks_json).unwrap(), 1);
        assert!(store.is_ranks_dirty());
        let member = store.get_rank("member").unwrap();
        assert_eq!(member.get_permission("command.help"), &PermValue::Bool(true));
        assert_eq!(member.get_permission("ftb.home"), &PermValue::Int(5));
        assert_eq!(member.get_permission("command.help.*"), &PermValue::Missing);
        assert_eq!(member.get_permission(""), &PermValue::Missing);

        let players_json = r#"{
            "01234567-89ab-cdef-0123-456789abcdef": {
                "name": "Alex",
                "ranks": {"VIP": 42},
                "permissions": {"command.tp.*": true}
            }
        }"#;
        assert_eq!(store.load_players_json(players_json).unwrap(), 1);
        assert!(store.is_players_dirty());
        let uuid = rules::parse_uuid("01234567-89ab-cdef-0123-456789abcdef").unwrap();
        let pdata = store.get_player(uuid).unwrap();
        assert_eq!(pdata.added_ranks.get("vip"), Some(&42));
        assert_eq!(pdata.get_permission("command.tp"), &PermValue::Bool(true));
        assert_eq!(pdata.get_permission("command.tp.*"), &PermValue::Missing);
    }

    #[test]
    fn formatted_name_backslash_escapes_and_hex_preserves_style() {
        let spans =
            rules::parse_formatted_name(r"&l&#ff8800VIP \& \{name\} \\ {name}&r", "Alex").unwrap();
        assert_eq!(rules::spans_plain_text(&spans), "VIP & {name} \\ Alex");
        assert_eq!(spans[0].style.color.as_deref(), Some("#ff8800"));
        assert_eq!(spans[0].style.bold, Some(true));

        // Legacy color code resets bold/italic.
        let legacy = rules::parse_formatted_name("&l&bVIP {name}", "Alex").unwrap();
        assert_eq!(legacy[0].style.color.as_deref(), Some("aqua"));
        assert_eq!(legacy[0].style.bold, None);
    }

    #[test]
    fn command_star_replaced_with_all_and_is_rank_active_normalizes() {
        let mut store = RankStore::default();
        store.create_rank("MVP+", 100).unwrap();
        store
            .set_rank_condition("mvp_plus", Condition::AlwaysActive)
            .unwrap();
        store
            .set_rank_permission("MVP+", "command.xp.all", PermValue::Bool(false))
            .unwrap();
        let p = snap(99, "Alex");
        assert!(store.is_rank_active("MVP+", &p));
        assert_eq!(store.check_command_line(&p, "/xp *"), Some(false));
        assert!(!store.is_root_command_allowed(&p, "xp.*"));

        let txt = rules::generate_readme(&["xp.*".into(), "xp.all".into()]);
        assert!(txt.contains("command.xp.all"));
        assert!(!txt.contains("command.xp.*"));
    }

    #[test]
    fn playtime_and_stat_defaults_and_all_operators() {
        let pt = rules::parse_condition(r#"{"type":"playtime","time":100}"#).unwrap();
        assert_eq!(
            pt,
            Condition::Playtime {
                time: 100,
                unit: TimeUnit::Ticks
            }
        );
        assert_eq!(TimeUnit::Seconds.ticks_multiplier(), 20);
        assert_eq!(TimeUnit::Minutes.ticks_multiplier(), 1_200);
        assert_eq!(TimeUnit::Hours.ticks_multiplier(), 72_000);
        assert_eq!(TimeUnit::Days.ticks_multiplier(), 1_728_000);
        assert_eq!(TimeUnit::Weeks.ticks_multiplier(), 12_096_000);

        let st = rules::parse_condition(r#"{"type":"stat","stat":"minecraft:deaths","value":3}"#)
            .unwrap();
        assert_eq!(
            st,
            Condition::Stat {
                stat: "minecraft:deaths".into(),
                value: 3,
                check: ValueCheck::Eq
            }
        );
        assert!(ValueCheck::Eq.matches(5, 5));
        assert!(ValueCheck::Ne.matches(5, 4));
        assert!(ValueCheck::Gt.matches(6, 5));
        assert!(ValueCheck::Ge.matches(5, 5));
        assert!(ValueCheck::Lt.matches(4, 5));
        assert!(ValueCheck::Le.matches(5, 5));
        assert_eq!(ValueCheck::parse("greater_or_equal"), Some(ValueCheck::Ge));
        assert_eq!(ValueCheck::parse("lesser_or_equal"), Some(ValueCheck::Le));
        assert_eq!(ValueCheck::parse("not_equals"), Some(ValueCheck::Ne));
    }

    #[test]
    fn create_duplicate_and_delete_cleans_player_ranks() {
        let mut store = RankStore::default();
        assert!(store.create_rank("member", 5).is_err());
        assert!(store.create_rank("vip", 10).is_err());
        store.create_rank("Mod", 500).unwrap();
        let uuid = 0x5555u128;
        store.add_player_to_rank(uuid, "Sam", "Mod", 100).unwrap();
        store.clear_players_dirty();
        assert_eq!(store.list_players_with("mod").unwrap().len(), 1);
        store.delete_rank("Mod").unwrap();
        assert!(store.is_players_dirty());
        assert!(store.list_ranks_of(uuid).is_empty());
        assert!(store.delete_rank("nonexistent").is_err());
    }

    #[test]
    fn load_invalid_json_returns_err_without_clobbering_store() {
        let mut store = RankStore::default();
        let before = store.ranks_to_json();
        assert!(store.load_ranks_json("{not valid json").is_err());
        assert_eq!(store.ranks_to_json(), before);
        assert!(store.load_players_json("[]").is_err());
    }

    #[test]
    fn chat_style_supports_hex_color_and_all_decorations() {
        let mut store = RankStore::default();
        let p = snap(1, "Alex");
        store
            .set_rank_permission("member", NODE_CHAT_COLOR, PermValue::Str("#AA55FF".into()))
            .unwrap();
        store
            .set_rank_permission(
                "member",
                rules::NODE_CHAT_ITALIC,
                PermValue::Bool(true),
            )
            .unwrap();
        store
            .set_rank_permission(
                "member",
                rules::NODE_CHAT_UNDERLINED,
                PermValue::Bool(true),
            )
            .unwrap();
        store
            .set_rank_permission(
                "member",
                rules::NODE_CHAT_STRIKETHROUGH,
                PermValue::Bool(false),
            )
            .unwrap();
        let style = store.chat_style_for(&p);
        assert_eq!(style.color.as_deref(), Some("#aa55ff"));
        assert_eq!(style.italic, Some(true));
        assert_eq!(style.underlined, Some(true));
        assert_eq!(style.strikethrough, Some(false));
    }

    #[test]
    fn large_statistics_are_read_in_linear_time() {
        let entries: Vec<String> = (0..20_000).map(|n| format!("\"somemod:block_{n}\": {n}")).collect();
        let json = format!("{{\"stats\": {{\"minecraft:mined\": {{{}}}}}}}", entries.join(","));
        let start = std::time::Instant::now();
        let root = parse_json(&json).unwrap();
        // The whole rest per character was 400 KB x 500 KB.
        assert!(start.elapsed().as_secs() < 5, "{} bytes took {:?}", json.len(), start.elapsed());
        let mined = root.as_object().unwrap()["stats"].as_object().unwrap()["minecraft:mined"].as_object().unwrap();
        assert_eq!((mined.len(), mined["somemod:block_19999"].as_i64()), (20_000, Some(19_999)));
        assert_eq!(parse_json("\"ü \\\" \\u00e4 x\"").unwrap().as_str(), Some("ü \" ä x"));
    }

    #[test]
    fn only_a_stat_condition_reads_the_statistics() {
        let mut store = RankStore::default();
        assert!(!store.reads_stats());
        let stat = r#"{"type":"not","condition":{"type":"stat","stat":"minecraft:jump","value":5,"value_check":">="}}"#;
        store.set_rank_condition("vip", parse_condition(stat).unwrap()).unwrap();
        assert!(store.reads_stats());
    }
}
