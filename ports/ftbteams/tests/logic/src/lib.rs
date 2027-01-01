#[cfg(test)]
#[allow(dead_code)] // Reuses mod/src/rules.rs directly; game.rs/lib.rs consume the full API.
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{self, *};

    const ALICE: u128 = 0x1111_2222_3333_4444_5555_6666_7777_8888;
    const BOB: u128 = 0x2222_3333_4444_5555_6666_7777_8888_9999;
    const CAROL: u128 = 0x3333_4444_5555_6666_7777_8888_9999_AAAA;
    const DAVE: u128 = 0x4444_5555_6666_7777_8888_9999_AAAA_BBBB;

    #[test]
    fn mod_id_and_uuid_formatting() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("FTBTeams"));
        let s = format_uuid(ALICE);
        assert_eq!(s, "11112222-3333-4444-5555-666677778888");
        assert_eq!(parse_uuid(&s), Some(ALICE));
        assert_eq!(parse_uuid("11112222333344445555666677778888"), Some(ALICE));
        assert_eq!(parse_uuid("not-a-uuid"), None);
    }

    #[test]
    fn color_parsing_and_hsb_conversion() {
        assert_eq!(parse_color("#FF8800"), Some(0xFF8800));
        assert_eq!(parse_color("0x00aaff"), Some(0x00AAFF));
        assert_eq!(parse_color("123456"), Some(0x123456));
        assert_eq!(parse_color("#12345"), None);
        assert_eq!(format_color(0x00AB12), "#00AB12");
        let rgb = hsb_to_rgb(0.0, 0.65, 1.0);
        assert_eq!((rgb >> 16) & 0xFF, 255);
        assert_eq!((rgb >> 8) & 0xFF, 89);
        assert_eq!(rgb & 0xFF, 89);
    }

    #[test]
    fn team_rank_powers_and_is_at_least_exact_semantics() {
        assert_eq!(TeamRank::Enemy.power(), -100);
        assert_eq!(TeamRank::None.power(), 0);
        assert_eq!(TeamRank::Ally.power(), 50);
        assert_eq!(TeamRank::Invited.power(), 75);
        assert_eq!(TeamRank::Member.power(), 100);
        assert_eq!(TeamRank::Officer.power(), 500);
        assert_eq!(TeamRank::Owner.power(), 1000);

        // Positive targets use >=
        assert!(TeamRank::Owner.is_officer_or_better());
        assert!(TeamRank::Officer.is_member_or_better());
        assert!(TeamRank::Member.is_invited_or_better());
        assert!(TeamRank::Invited.is_ally_or_better());
        assert!(TeamRank::Ally.is_none_or_better());
        assert!(!TeamRank::None.is_ally_or_better());
        assert!(!TeamRank::Enemy.is_none_or_better());

        // Negative target (Enemy) uses <=
        assert!(TeamRank::Enemy.is_enemy_or_worse());
        assert!(!TeamRank::None.is_enemy_or_worse());
        assert!(!TeamRank::Owner.is_enemy_or_worse());
    }

    #[test]
    fn privacy_mode_and_team_type_roundtrip() {
        for mode in [PrivacyMode::Allies, PrivacyMode::Private, PrivacyMode::Public] {
            assert_eq!(PrivacyMode::from_str_opt(mode.as_str()), Some(mode));
        }
        assert_eq!(TeamType::Player.color_name(), "gray");
        assert_eq!(TeamType::Party.color_name(), "aqua");
        assert_eq!(TeamType::Server.color_name(), "light_purple");
        for tt in [TeamType::Player, TeamType::Party, TeamType::Server] {
            assert_eq!(TeamType::from_str_opt(tt.as_str()), Some(tt));
        }
    }

    #[test]
    fn short_name_sanitizes_and_truncates_at_50_plus_hash_uuid8() {
        let mut t = Team::new(ALICE, TeamType::Party, ALICE);
        t.properties.display_name = "Alice's Cool Party!".to_owned();
        assert_eq!(t.short_name(), "Alice_s_Cool_Party_#11112222");

        t.properties.display_name = "A".repeat(80);
        let sn = t.short_name();
        assert_eq!(sn, format!("{}#11112222", "A".repeat(50)));
    }

    #[test]
    fn property_validation_and_editability() {
        let mut props = TeamProperties::default();
        assert_eq!(props.max_msg_history_size, 1000);
        assert_eq!(props.color, 0xFFFFFF);
        assert!(!props.free_to_join);

        // display_name minimum length 3
        assert!(matches!(
            props.set_from_str(PROP_DISPLAY_NAME, "ab", false),
            Err(TeamError::InvalidPropertyValue(_))
        ));
        assert_eq!(
            props.set_from_str(PROP_DISPLAY_NAME, "Sky Crew", false).unwrap(),
            "Sky Crew"
        );
        assert_eq!(
            props.set_from_str(PROP_COLOR, "#12ab34", false).unwrap(),
            "#12AB34"
        );
        assert_eq!(
            props.set_from_str(PROP_FREE_TO_JOIN, "true", false).unwrap(),
            "true"
        );
        assert_eq!(
            props.set_from_str(PROP_MAX_MSG_HISTORY_SIZE, "25", false).unwrap(),
            "25"
        );
        assert!(props.set_from_str(PROP_COLOR, "not-a-color", false).is_err());

        // Hidden / not-player-editable properties rejected for non-admins
        assert!(matches!(
            props.set_from_str(PROP_LIVES_REMAINING, "5", false),
            Err(TeamError::PropertyNotEditable(_))
        ));
        assert!(matches!(
            props.set_from_str(PROP_TEAM_STAGES, "s1,s2", false),
            Err(TeamError::PropertyNotEditable(_))
        ));
        assert_eq!(props.set_from_str(PROP_LIVES_REMAINING, "5", true).unwrap(), "5");
        assert_eq!(props.lives_remaining, 5);
        props.set_from_str(PROP_TEAM_STAGES, "alpha, beta", true).unwrap();
        assert!(props.team_stages.contains("alpha"));
        assert!(props.team_stages.contains("beta"));
    }

    #[test]
    fn party_full_lifecycle_invite_join_decline_kick_leave_transfer() {
        let mut mgr = TeamManager::new();
        mgr.player_logged_in(ALICE, "Alice");
        mgr.player_logged_in(BOB, "Bob");
        mgr.player_logged_in(CAROL, "Carol");

        assert!(!mgr.are_players_in_same_team(ALICE, BOB));
        assert_eq!(mgr.default_party_name(ALICE), "Alice's Party");

        // Create party with empty name -> default name
        let (pid, _) = mgr.create_party(ALICE, "Alice", "", None).unwrap();
        assert_eq!(mgr.get_team(pid).unwrap().display_name(), "Alice's Party");
        assert!(mgr.is_in_party(ALICE));
        assert!(matches!(
            mgr.create_party(ALICE, "Alice", "Second", None),
            Err(TeamError::PlayerAlreadyInParty)
        ));

        // Bob cannot join before invite
        assert!(matches!(
            mgr.join_party(BOB, "Bob", pid),
            Err(TeamError::NotInvited)
        ));

        // Invite Bob & Carol
        mgr.invite_to_party(ALICE, &[BOB, CAROL]).unwrap();
        mgr.decline_invitation(CAROL, pid).unwrap();
        assert!(matches!(
            mgr.join_party(CAROL, "Carol", pid),
            Err(TeamError::NotInvited)
        ));
        mgr.join_party(BOB, "Bob", pid).unwrap();
        assert!(mgr.are_players_in_same_team(ALICE, BOB));

        // Owner Alice cannot leave while Bob is still in the party (matches PartyTeam.leave)
        assert!(matches!(
            mgr.leave_party(ALICE),
            Err(TeamError::OwnerCantLeave)
        ));

        // Transfer ownership Alice -> Bob (Alice becomes Officer)
        mgr.transfer_ownership(Some(ALICE), pid, BOB).unwrap();
        let p = mgr.get_team(pid).unwrap();
        assert_eq!(p.owner, BOB);
        assert_eq!(p.rank_for_player(ALICE), TeamRank::Officer);

        // Officer Alice cannot kick Owner Bob
        assert!(matches!(
            mgr.kick_from_party(ALICE, &[BOB]),
            Err(TeamError::CannotKickOwner)
        ));

        // Owner Bob kicks Alice -> Alice back to personal team
        mgr.kick_from_party(BOB, &[ALICE]).unwrap();
        assert_eq!(mgr.get_team_for_player(ALICE).unwrap().team_type, TeamType::Player);

        // Owner Bob leaves as last member -> party disbanded
        let events = mgr.leave_party(BOB).unwrap();
        assert!(events.iter().any(|e| matches!(e, TeamEvent::TeamDeleted { team_id, .. } if *team_id == pid)));
        assert!(mgr.get_team(pid).is_none());
        assert_eq!(mgr.get_team_for_player(BOB).unwrap().team_type, TeamType::Player);
    }

    #[test]
    fn free_to_join_allows_uninvited_join() {
        let mut mgr = TeamManager::new();
        mgr.player_logged_in(ALICE, "Alice");
        mgr.player_logged_in(BOB, "Bob");
        let (pid, _) = mgr.create_party(ALICE, "Alice", "Open Guild", None).unwrap();
        mgr.set_property(pid, PROP_FREE_TO_JOIN, "true", false).unwrap();
        assert_eq!(mgr.get_team(pid).unwrap().rank_for_player(BOB), TeamRank::Invited);
        mgr.join_party(BOB, "Bob", pid).unwrap();
        assert!(mgr.are_players_in_same_team(ALICE, BOB));
    }

    #[test]
    fn allies_and_server_teams_and_team_stages() {
        let mut mgr = TeamManager::new();
        mgr.player_logged_in(ALICE, "Alice");
        mgr.player_logged_in(BOB, "Bob");
        let (pid, _) = mgr.create_party(ALICE, "Alice", "AlliedSquad", None).unwrap();
        mgr.add_ally(ALICE, BOB).unwrap();
        assert_eq!(mgr.get_team(pid).unwrap().allies(), vec![BOB]);
        assert!(mgr.get_team(pid).unwrap().is_ally_or_better(BOB));
        mgr.remove_ally(ALICE, BOB).unwrap();
        assert!(mgr.get_team(pid).unwrap().allies().is_empty());

        // Server teams
        let (sid, _) = mgr.create_server_team("Admins").unwrap();
        assert_eq!(mgr.list_teams(Some(TeamType::Server)).len(), 1);
        assert!(mgr.force_disband_party(sid).is_err());
        mgr.delete_server_team(sid).unwrap();
        assert_eq!(mgr.list_teams(Some(TeamType::Server)).len(), 0);

        // Team stages
        assert!(mgr.add_team_stage(pid, "chapter_1").unwrap());
        assert!(!mgr.add_team_stage(pid, "chapter_1").unwrap());
        assert!(mgr.has_team_stage(pid, "chapter_1"));
        assert!(mgr.remove_team_stage(pid, "chapter_1").unwrap());
        assert!(!mgr.has_team_stage(pid, "chapter_1"));
    }

    #[test]
    fn message_history_enforces_cap_and_chat_redirect() {
        let mut mgr = TeamManager::new();
        mgr.player_logged_in(ALICE, "Alice");
        let (pid, _) = mgr.create_party(ALICE, "Alice", "Chatters", None).unwrap();
        mgr.set_property(pid, PROP_MAX_MSG_HISTORY_SIZE, "3", false).unwrap();
        for i in 1..=5 {
            mgr.send_message(ALICE, pid, &format!("msg {i}"), i as u64 * 100).unwrap();
        }
        let hist: Vec<&str> = mgr
            .get_team(pid)
            .unwrap()
            .message_history
            .iter()
            .map(|m| m.text.as_str())
            .collect();
        assert_eq!(hist, vec!["msg 3", "msg 4", "msg 5"]);

        assert!(!mgr.is_chat_redirected(ALICE));
        assert!(mgr.toggle_chat_redirected(ALICE));
        assert!(mgr.is_chat_redirected(ALICE));
        assert!(!mgr.toggle_chat_redirected(ALICE));
    }

    #[test]
    fn limited_lives_decrements_blocks_invite_promotes_officer_and_disbands() {
        let mut mgr = TeamManager::new();
        mgr.config.limited_lives = 1;
        mgr.player_logged_in(ALICE, "Alice");
        mgr.player_logged_in(BOB, "Bob");
        mgr.player_logged_in(CAROL, "Carol");
        mgr.player_logged_in(DAVE, "Dave");

        let (pid, _) = mgr.create_party(ALICE, "Alice", "ThreeMusketeers", None).unwrap();
        assert_eq!(mgr.get_team(pid).unwrap().properties.lives_remaining, 1);

        mgr.invite_to_party(ALICE, &[BOB, CAROL]).unwrap();
        mgr.join_party(BOB, "Bob", pid).unwrap();
        mgr.join_party(CAROL, "Carol", pid).unwrap();
        // Promote Carol to Officer via API (not raw map mutation)
        mgr.promote_members(ALICE, &[CAROL]).unwrap();

        // First death consumes the 1 remaining life -> 0
        let ev1 = mgr.on_player_death(BOB);
        assert!(matches!(ev1.as_slice(), [TeamEvent::LifeLost { remaining: 0, max_lives: 1, .. }]));

        // Inviting/joining blocked at 0 lives
        assert!(matches!(mgr.invite_to_party(ALICE, &[DAVE]), Err(TeamError::NoLivesRemaining)));
        assert!(matches!(mgr.join_party(DAVE, "Dave", pid), Err(TeamError::NoLivesRemaining)));

        // Owner Alice dies at 0 lives -> Officer Carol promoted, Alice kicked
        let ev2 = mgr.on_player_death(ALICE);
        assert!(ev2.iter().any(|e| matches!(e, TeamEvent::OwnershipTransferred { old_owner: ALICE, new_owner: CAROL, .. })));
        assert!(ev2.iter().any(|e| matches!(e, TeamEvent::KickedNoLives { player_id: ALICE, disbanded: false, .. })));
        assert_eq!(mgr.get_team(pid).unwrap().owner, CAROL);

        // Remaining members die -> last one disbands
        mgr.on_player_death(BOB);
        let ev4 = mgr.on_player_death(CAROL);
        assert!(ev4.iter().any(|e| matches!(e, TeamEvent::KickedNoLives { player_id: CAROL, disbanded: true, .. })));
        assert!(mgr.get_team(pid).is_none());
    }

    #[test]
    fn json_persistence_roundtrip_preserves_all_state() {
        let mut mgr = TeamManager::new();
        mgr.config.limited_lives = 4;
        mgr.player_logged_in(ALICE, "Alice");
        mgr.player_logged_in(BOB, "Bob");
        let (pid, _) = mgr.create_party(ALICE, "Alice", "Orbit \"Alpha\"", Some(0x112233)).unwrap();
        mgr.set_property(pid, PROP_DESCRIPTION, "Line1\nLine2", false).unwrap();
        mgr.set_property(pid, PROP_FREE_TO_JOIN, "true", false).unwrap();
        mgr.add_team_stage(pid, "space_age").unwrap();
        mgr.invite_to_party(ALICE, &[BOB]).unwrap();
        mgr.join_party(BOB, "Bob", pid).unwrap();
        mgr.add_ally(ALICE, CAROL).unwrap();
        mgr.send_message(ALICE, pid, "hello\tworld \"test\"", 123456).unwrap();
        mgr.set_chat_redirected(ALICE, true);
        mgr.create_server_team("SpawnHub").unwrap();
        mgr.extra_data.insert("pack".into(), "atm10a".into());

        let json = mgr.to_json();
        let loaded = TeamManager::from_json(&json).expect("JSON should parse cleanly");

        assert_eq!(loaded.server_id, mgr.server_id);
        assert_ne!(loaded.server_id, UUID_NIL);
        assert_eq!(loaded.config, mgr.config);
        assert_eq!(loaded.next_seed, mgr.next_seed);
        assert_eq!(loaded.chat_redirected, mgr.chat_redirected);
        assert_eq!(loaded.extra_data, mgr.extra_data);
        assert_eq!(loaded.teams, mgr.teams);
        assert_eq!(loaded.known_players.len(), mgr.known_players.len());
        assert_eq!(loaded.get_player_team_id(ALICE), Some(pid));
        assert_eq!(loaded.get_player_team_id(BOB), Some(pid));
        assert!(!loaded.dirty);
        let _ = rules::MOD_ID;
    }

    #[test]
    fn promote_and_demote_enforce_owner_and_exact_rank_semantics() {
        let mut mgr = TeamManager::new();
        mgr.player_logged_in(ALICE, "Alice");
        mgr.player_logged_in(BOB, "Bob");
        mgr.player_logged_in(CAROL, "Carol");
        let (pid, _) = mgr.create_party(ALICE, "Alice", "RankTest", None).unwrap();
        mgr.invite_to_party(ALICE, &[BOB, CAROL]).unwrap();
        mgr.join_party(BOB, "Bob", pid).unwrap();
        mgr.join_party(CAROL, "Carol", pid).unwrap();

        // Non-owner cannot promote or demote
        assert!(matches!(
            mgr.promote_members(BOB, &[CAROL]),
            Err(TeamError::InvalidRank { required: TeamRank::Owner, actual: TeamRank::Member })
        ));
        // Demoting a Member fails with NotOfficer
        assert!(matches!(
            mgr.demote_members(ALICE, &[BOB]),
            Err(TeamError::NotOfficer(_))
        ));
        // Promoting Bob -> Officer succeeds
        let ev = mgr.promote_members(ALICE, &[BOB]).unwrap();
        assert!(matches!(ev.as_slice(), [TeamEvent::MemberPromoted { party_id, player_id: BOB }] if *party_id == pid));
        assert_eq!(mgr.get_team(pid).unwrap().rank_for_player(BOB), TeamRank::Officer);
        // Promoting Bob again fails with NotMember
        assert!(matches!(
            mgr.promote_members(ALICE, &[BOB]),
            Err(TeamError::NotMember(_))
        ));
        // Officer still cannot promote Carol
        assert!(matches!(
            mgr.promote_members(BOB, &[CAROL]),
            Err(TeamError::InvalidRank { required: TeamRank::Owner, actual: TeamRank::Officer })
        ));
        // Demoting Bob -> Member succeeds
        let ev = mgr.demote_members(ALICE, &[BOB]).unwrap();
        assert!(matches!(ev.as_slice(), [TeamEvent::MemberDemoted { party_id, player_id: BOB }] if *party_id == pid));
        assert_eq!(mgr.get_team(pid).unwrap().rank_for_player(BOB), TeamRank::Member);
    }

    #[test]
    fn server_id_backward_compat_without_field_generates_non_nil() {
        let legacy = r#"{"version": 1, "next_seed": 123, "config": {"limited_lives": 0}, "chat_redirected": [], "extra_data": {}, "known_players": {}, "teams": []}"#;
        let mut loaded = TeamManager::from_json(legacy).expect("legacy JSON should load");
        assert_ne!(loaded.server_id(), UUID_NIL);
        let first = loaded.server_id();
        assert_eq!(loaded.server_id(), first);
    }

    #[test]
    fn a_large_save_is_read_in_linear_time() {
        let mut mgr = TeamManager::new();
        mgr.player_logged_in(1, "Alice");
        for n in 0..1000 {
            mgr.send_message(1, 1, &format!("{n}: {}", "a \"quoted\" ümläut \\ ".repeat(40)), 0).unwrap();
        }
        let json = mgr.to_json();
        let start = std::time::Instant::now();
        let read = TeamManager::from_json(&json).unwrap();
        // The whole rest per character was 800 KB x 800 KB.
        assert!(start.elapsed().as_secs() < 5, "{} bytes took {:?}", json.len(), start.elapsed());
        assert_eq!(read.teams, mgr.teams);
    }
}
