#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    const ALICE: u128 = 0x1111_2222_3333_4444_5555_6666_7777_8888;
    const BOB: u128 = 0xaaaa_bbbb_cccc_dddd_eeee_ffff_0000_1111;
    const CHARLIE: u128 = 0x9999_8888_7777_6666_5555_4444_3333_2222;
    const OW: &str = "minecraft:overworld";
    const NETHER: &str = "minecraft:the_nether";

    #[test]
    fn mod_id_and_identifier_validation() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id("minecraft:crafting_table"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad:Id"));
        assert!(!is_valid_id("has space"));
    }

    #[test]
    fn chunk_pos_math_negative_coords_and_regions() {
        assert_eq!(ChunkPos::from_block_pos([0, 64, 0]), ChunkPos::new(0, 0));
        assert_eq!(ChunkPos::from_block_pos([15, 64, 15]), ChunkPos::new(0, 0));
        assert_eq!(ChunkPos::from_block_pos([16, 64, 0]), ChunkPos::new(1, 0));
        assert_eq!(ChunkPos::from_block_pos([-1, 64, -1]), ChunkPos::new(-1, -1));
        assert_eq!(ChunkPos::from_block_pos([-16, 64, -17]), ChunkPos::new(-1, -2));
        assert_eq!(ChunkPos::from_entity_pos([-0.1, 64.0, 15.9]), ChunkPos::new(-1, 0));
        assert_eq!(ChunkPos::new(-1, 32).region_pos(), (-1, 1));
    }

    #[test]
    fn chunks_in_radius_zero_and_positive() {
        assert_eq!(chunks_in_radius([8, 64, 8], 0), vec![ChunkPos::new(0, 0)]);
        let r16 = chunks_in_radius([8, 64, 8], 16);
        assert!(r16.contains(&ChunkPos::new(0, 0)));
        assert!(r16.contains(&ChunkPos::new(1, 0)));
        assert!(r16.contains(&ChunkPos::new(-1, 0)));
        assert!(r16.contains(&ChunkPos::new(0, 1)));
        assert!(r16.contains(&ChunkPos::new(0, -1)));
        assert_eq!(r16.len(), 9); // center + 4 cardinals + 4 corners touch within 16 blocks of (8,8)
        // Radius > MAX_RADIUS_BLOCKS clamps cleanly.
        let r_big = chunks_in_radius([0, 64, 0], 9999);
        assert!(!r_big.is_empty());
    }

    #[test]
    fn dimension_filter_whitelist_blacklist_and_wildcards() {
        assert!(wildcard_matches("minecraft:*", "minecraft:overworld"));
        assert!(!wildcard_matches("minecraft:*", "ae2:spatial_storage"));
        assert!(wildcard_matches("*nether", "minecraft:the_nether"));
        assert!(wildcard_matches("a*c", "abc"));
        assert!(!wildcard_matches("a*c", "abd"));

        let mut cfg = WorldConfig::default();
        assert!(is_dimension_allowed(&cfg, OW));
        cfg.claim_dimension_blacklist.push("minecraft:the_end".to_owned());
        assert!(!is_dimension_allowed(&cfg, "minecraft:the_end"));
        assert!(is_dimension_allowed(&cfg, OW));
        cfg.claim_dimension_whitelist.push("minecraft:overworld".to_owned());
        assert!(is_dimension_allowed(&cfg, OW));
        assert!(!is_dimension_allowed(&cfg, NETHER));
    }

    #[test]
    fn default_world_config_matches_ftbchunks() {
        let cfg = WorldConfig::default();
        assert!(!cfg.disable_protection);
        assert_eq!(cfg.ally_mode, AllyMode::Default);
        assert_eq!(cfg.pvp_mode, PvPMode::Always);
        assert_eq!(cfg.max_claimed_chunks, 500);
        assert_eq!(cfg.max_force_loaded_chunks, 25);
        assert_eq!(cfg.party_limit_mode, PartyLimitMode::Largest);
        assert_eq!(cfg.force_load_mode, ForceLoadMode::Default);
        assert!(cfg.piston_protection);
        assert!(!cfg.flowing_fluid_protection);
        assert!(!cfg.fire_spread_protection);
        assert_eq!(cfg.long_range_tracker_interval, 20);
        assert!(cfg.protect_unknown_explosions);
        assert_eq!(cfg.max_idle_days_before_unclaim, 0.0);
        assert_eq!(cfg.max_idle_days_before_unforce, 0.0);
        assert!(cfg.block_interact_whitelist.contains("minecraft:crafting_table"));
        assert!(cfg.block_interact_whitelist.contains("minecraft:bell"));
        assert!(cfg.item_right_click_blacklist.contains("minecraft:bucket"));
        assert!(cfg.item_right_click_whitelist.contains("minecraft:shield"));
        assert!(cfg.entity_mob_griefing_blacklist.contains("minecraft:enderman"));
    }

    #[test]
    fn claim_unclaim_and_ownership_rules() {
        let mut mgr = ChunkManager::default();
        let alice_team = mgr.ensure_player_team(ALICE, "Alice", 10);
        let bob_team = mgr.ensure_player_team(BOB, "Bob", 10);
        let p = DimChunkPos::new(OW, ChunkPos::new(2, -3));

        assert_eq!(mgr.claim(&alice_team, p.clone(), 100, false), Ok(p.clone()));
        assert_eq!(
            mgr.claim(&bob_team, p.clone(), 101, false),
            Err(ClaimProblem::AlreadyClaimed)
        );
        assert_eq!(mgr.unclaim(&bob_team, &p, false), Err(ClaimProblem::NotOwner));
        assert_eq!(mgr.unclaim(&alice_team, &p, false), Ok((p.clone(), false)));
        assert_eq!(mgr.unclaim(&alice_team, &p, false), Err(ClaimProblem::NotClaimed));
    }

    #[test]
    fn claim_limit_and_dimension_forbidden() {
        let mut cfg = WorldConfig::default();
        cfg.max_claimed_chunks = 2;
        cfg.claim_dimension_blacklist.push(NETHER.to_owned());
        let mut mgr = ChunkManager::new(cfg);
        let tid = mgr.ensure_player_team(ALICE, "Alice", 0);

        assert_eq!(
            mgr.claim(&tid, DimChunkPos::new(NETHER, ChunkPos::new(0, 0)), 0, false),
            Err(ClaimProblem::DimensionForbidden)
        );
        assert!(mgr.claim(&tid, DimChunkPos::new(OW, ChunkPos::new(0, 0)), 0, false).is_ok());
        assert!(mgr.claim(&tid, DimChunkPos::new(OW, ChunkPos::new(1, 0)), 0, false).is_ok());
        assert_eq!(
            mgr.claim(&tid, DimChunkPos::new(OW, ChunkPos::new(2, 0)), 0, false),
            Err(ClaimProblem::NotEnoughPower)
        );
        // Admin ignore_limits bypasses both limit and dimension blacklist.
        assert!(mgr.claim(&tid, DimChunkPos::new(NETHER, ChunkPos::new(0, 0)), 0, true).is_ok());
    }

    #[test]
    fn party_limit_modes_and_hard_caps() {
        let mut mgr = ChunkManager::default();
        mgr.config.max_claimed_chunks = 10;
        let tid = mgr.ensure_player_team(ALICE, "Party", 0);
        mgr.teams.get_mut(&tid).unwrap().members.insert(BOB);
        mgr.player_team.insert(BOB, tid.clone());
        mgr.set_extra_claim_chunks(ALICE, 2); // owner: 12
        mgr.set_extra_claim_chunks(BOB, 10); // member: 20

        mgr.config.party_limit_mode = PartyLimitMode::Largest;
        assert_eq!(mgr.max_claim_chunks_for_team(&tid), 20);
        mgr.config.party_limit_mode = PartyLimitMode::Owner;
        assert_eq!(mgr.max_claim_chunks_for_team(&tid), 12);
        mgr.config.party_limit_mode = PartyLimitMode::Sum;
        assert_eq!(mgr.max_claim_chunks_for_team(&tid), 32);
        mgr.config.party_limit_mode = PartyLimitMode::Average;
        assert_eq!(mgr.max_claim_chunks_for_team(&tid), 16);

        mgr.config.party_limit_mode = PartyLimitMode::Sum;
        mgr.config.hard_team_claim_limit = 25;
        assert_eq!(mgr.max_claim_chunks_for_team(&tid), 25);
    }

    #[test]
    fn force_load_modes_and_limits() {
        let mut mgr = ChunkManager::default();
        mgr.config.max_force_loaded_chunks = 1;
        let tid = mgr.ensure_player_team(ALICE, "Alice", 0);
        let p1 = DimChunkPos::new(OW, ChunkPos::new(0, 0));
        let p2 = DimChunkPos::new(OW, ChunkPos::new(1, 0));
        mgr.claim(&tid, p1.clone(), 0, false).unwrap();
        mgr.claim(&tid, p2.clone(), 0, false).unwrap();

        assert!(mgr.force_load(&tid, &p1, 10, false).is_ok());
        assert_eq!(mgr.force_load(&tid, &p1, 11, false), Err(ClaimProblem::AlreadyLoaded));
        assert_eq!(mgr.force_load(&tid, &p2, 12, false), Err(ClaimProblem::NotEnoughPower));

        // Offline under Default mode -> ticket inactive.
        let c1 = mgr.claims.get(&p1).unwrap();
        assert!(!mgr.should_ticket_be_active(c1));
        mgr.online_players.insert(ALICE);
        assert!(mgr.should_ticket_be_active(mgr.claims.get(&p1).unwrap()));
        mgr.online_players.clear();
        mgr.config.force_load_mode = ForceLoadMode::Always;
        assert!(mgr.should_ticket_be_active(mgr.claims.get(&p1).unwrap()));
        mgr.config.force_load_mode = ForceLoadMode::Never;
        assert!(!mgr.should_ticket_be_active(mgr.claims.get(&p1).unwrap()));
    }

    #[test]
    fn unclaim_all_dimension_and_everything() {
        let mut mgr = ChunkManager::default();
        let tid = mgr.ensure_player_team(ALICE, "Alice", 0);
        let ow1 = DimChunkPos::new(OW, ChunkPos::new(0, 0));
        let ne1 = DimChunkPos::new(NETHER, ChunkPos::new(0, 0));
        mgr.claim(&tid, ow1.clone(), 0, false).unwrap();
        mgr.claim(&tid, ne1.clone(), 0, false).unwrap();
        mgr.force_load(&tid, &ow1, 0, false).unwrap();

        let (removed, unforced) = mgr.unclaim_dimension(OW);
        assert_eq!(removed, 1);
        assert_eq!(unforced, vec![ow1]);
        assert_eq!(mgr.claims.len(), 1);

        let (removed_all, _) = mgr.unclaim_everything();
        assert_eq!(removed_all, 1);
        assert!(mgr.claims.is_empty());
    }

    #[test]
    fn protection_policies_for_owner_ally_stranger_and_bypass() {
        let mut mgr = ChunkManager::default();
        let tid = mgr.ensure_player_team(ALICE, "Alice", 0);
        mgr.claim(&tid, DimChunkPos::from_block_pos(OW, [4, 64, 4]), 0, false).unwrap();

        // Owner allowed.
        assert_eq!(
            mgr.check_player_protection(ALICE, OW, [4, 64, 4], ProtectionKind::EditBlock, None),
            ProtectionPolicy::Allow
        );
        // Stranger denied.
        assert_eq!(
            mgr.check_player_protection(BOB, OW, [4, 64, 4], ProtectionKind::EditBlock, None),
            ProtectionPolicy::Deny
        );
        // Add BOB as ally -> allowed under Allies mode.
        assert!(mgr.add_ally(ALICE, "Alice", BOB, 0));
        assert_eq!(
            mgr.check_player_protection(BOB, OW, [4, 64, 4], ProtectionKind::EditBlock, None),
            ProtectionPolicy::Allow
        );
        // ForcedNone overrides ally list.
        mgr.config.ally_mode = AllyMode::ForcedNone;
        assert_eq!(
            mgr.check_player_protection(BOB, OW, [4, 64, 4], ProtectionKind::EditBlock, None),
            ProtectionPolicy::Deny
        );
        // Bypass allows CHARLIE.
        assert!(mgr.toggle_bypass_protection(CHARLIE));
        assert_eq!(
            mgr.check_player_protection(CHARLIE, OW, [4, 64, 4], ProtectionKind::EditBlock, None),
            ProtectionPolicy::Allow
        );
        // Disable protection allows everyone.
        mgr.config.disable_protection = true;
        assert_eq!(
            mgr.check_player_protection(BOB, OW, [4, 64, 4], ProtectionKind::EditBlock, None),
            ProtectionPolicy::Allow
        );
    }

    #[test]
    fn whitelists_blacklists_and_no_wilderness() {
        let mut mgr = ChunkManager::default();
        let tid = mgr.ensure_player_team(ALICE, "Alice", 0);
        mgr.claim(&tid, DimChunkPos::from_block_pos(OW, [0, 64, 0]), 0, false).unwrap();

        assert_eq!(
            mgr.check_player_protection(
                BOB,
                OW,
                [0, 64, 0],
                ProtectionKind::InteractBlock,
                Some("minecraft:crafting_table")
            ),
            ProtectionPolicy::Allow
        );
        assert_eq!(
            mgr.check_player_protection(
                BOB,
                OW,
                [0, 64, 0],
                ProtectionKind::InteractBlock,
                Some("minecraft:chest")
            ),
            ProtectionPolicy::Deny
        );
        assert_eq!(
            mgr.check_player_protection(
                BOB,
                OW,
                [0, 64, 0],
                ProtectionKind::RightClickItem,
                Some("minecraft:shield")
            ),
            ProtectionPolicy::Allow
        );
        assert_eq!(
            mgr.check_player_protection(
                BOB,
                OW,
                [0, 64, 0],
                ProtectionKind::RightClickItem,
                Some("minecraft:lava_bucket")
            ),
            ProtectionPolicy::Deny
        );
        assert_eq!(
            mgr.check_player_protection(
                BOB,
                OW,
                [0, 64, 0],
                ProtectionKind::RightClickItem,
                Some("minecraft:stick")
            ),
            ProtectionPolicy::Check
        );

        mgr.config.no_wilderness = true;
        assert_eq!(
            mgr.check_player_protection(BOB, OW, [500, 64, 500], ProtectionKind::EditBlock, None),
            ProtectionPolicy::Deny
        );
    }

    #[test]
    fn explosion_piston_spread_fire_and_pvp_protection() {
        let mut mgr = ChunkManager::default();
        let tid = mgr.ensure_player_team(ALICE, "Alice", 0);
        mgr.claim(&tid, DimChunkPos::from_block_pos(OW, [0, 64, 0]), 0, false).unwrap();

        // Explosions (upstream protects unknown explosions by default).
        assert!(!mgr.can_explosion_affect(OW, [0, 64, 0], Some(BOB)));
        assert!(mgr.can_explosion_affect(OW, [0, 64, 0], Some(ALICE)));
        assert!(!mgr.can_explosion_affect(OW, [0, 64, 0], None));
        mgr.config.protect_unknown_explosions = false;
        assert!(mgr.can_explosion_affect(OW, [0, 64, 0], None));
        mgr.config.protect_unknown_explosions = true;

        // Pistons.
        assert!(!mgr.can_piston_move(OW, [-1, 64, 0], &[[0, 64, 0]], &[]));
        assert!(mgr.can_piston_move(OW, [1, 64, 0], &[[2, 64, 0]], &[]));

        // Spread (off by default, blocks cross-claim when enabled).
        assert!(mgr.can_block_spread(OW, [-1, 64, 0], [0, 64, 0], true));
        mgr.config.fire_spread_protection = true;
        mgr.config.flowing_fluid_protection = true;
        assert!(!mgr.can_block_spread(OW, [-1, 64, 0], [0, 64, 0], true));
        assert!(!mgr.can_block_spread(OW, [-1, 64, 0], [0, 64, 0], false));
        assert!(mgr.can_block_spread(OW, [1, 64, 0], [2, 64, 0], true));

        // PvP modes (upstream Never protects claimed chunks, wilderness remains unprotected).
        assert!(mgr.can_pvp(OW, [0, 64, 0], BOB, ALICE));
        mgr.config.pvp_mode = PvPMode::Never;
        assert!(!mgr.can_pvp(OW, [0, 64, 0], BOB, ALICE));
        assert!(mgr.can_pvp(OW, [500, 64, 500], BOB, ALICE)); // wilderness allowed
        mgr.config.pvp_mode = PvPMode::PerTeam;
        assert!(mgr.can_pvp(OW, [0, 64, 0], BOB, ALICE)); // default allow_pvp = true
        mgr.set_team_property(&tid, "allow_pvp", "false").unwrap();
        assert!(!mgr.can_pvp(OW, [0, 64, 0], BOB, ALICE));
        assert!(mgr.can_pvp(OW, [500, 64, 500], BOB, ALICE)); // wilderness allowed
    }

    #[test]
    fn mob_griefing_blacklist_matches_upstream() {
        let mut mgr = ChunkManager::default();
        let tid = mgr.ensure_player_team(ALICE, "Alice", 0);
        mgr.claim(&tid, DimChunkPos::from_block_pos(OW, [0, 64, 0]), 0, false).unwrap();

        // Default blacklist protects against enderman, not non-blacklisted mobs.
        assert!(!mgr.can_mob_grief(OW, [0, 64, 0], "minecraft:enderman"));
        assert!(mgr.can_mob_grief(OW, [0, 64, 0], "minecraft:sheep"));
        // Wilderness always allows.
        assert!(mgr.can_mob_grief(OW, [500, 64, 500], "minecraft:enderman"));
        // Team opting in allows enderman griefing.
        mgr.set_team_property(&tid, "allow_mob_griefing", "true").unwrap();
        assert!(mgr.can_mob_grief(OW, [0, 64, 0], "minecraft:enderman"));
    }

    #[test]
    fn piston_public_claim_and_same_team_allowed() {
        let mut mgr = ChunkManager::default();
        let tid = mgr.ensure_player_team(ALICE, "Alice", 0);
        mgr.claim(&tid, DimChunkPos::from_block_pos(OW, [0, 64, 0]), 0, false).unwrap();
        // Default allies privacy blocks cross-claim push from wilderness.
        assert!(!mgr.can_piston_move(OW, [-1, 64, 0], &[[0, 64, 0]], &[]));
        // Setting block_edit_mode to public allows piston pushes across claim boundary.
        mgr.set_team_property(&tid, "block_edit_mode", "public").unwrap();
        assert!(mgr.can_piston_move(OW, [-1, 64, 0], &[[0, 64, 0]], &[]));
    }

    #[test]
    fn pvp_between_attacker_and_victim_chunks() {
        let mut mgr = ChunkManager::default();
        mgr.config.pvp_mode = PvPMode::PerTeam;
        let tid = mgr.ensure_player_team(ALICE, "Alice", 0);
        mgr.claim(&tid, DimChunkPos::from_block_pos(OW, [0, 64, 0]), 0, false).unwrap();
        mgr.set_team_property(&tid, "allow_pvp", "false").unwrap();

        // Attacker in protected claim shooting victim in wilderness -> blocked.
        assert!(!mgr.can_pvp_between(OW, [0, 64, 0], OW, [500, 64, 500], ALICE, BOB));
        // Attacker in wilderness shooting victim in protected claim -> blocked.
        assert!(!mgr.can_pvp_between(OW, [500, 64, 500], OW, [0, 64, 0], BOB, ALICE));
        // Both in wilderness -> allowed.
        assert!(mgr.can_pvp_between(OW, [500, 64, 500], OW, [520, 64, 520], BOB, ALICE));
    }

    #[test]
    fn expire_idle_claims_with_owners_and_touch_login() {
        let mut mgr = ChunkManager::default();
        mgr.config.max_idle_days_before_unforce = 5.0;
        let tid = mgr.ensure_player_team(ALICE, "Alice", 0);
        let p = DimChunkPos::new(OW, ChunkPos::new(2, 2));
        mgr.claim(&tid, p.clone(), 0, false).unwrap();
        mgr.force_load(&tid, &p, 0, false).unwrap();

        mgr.touch_team_login(ALICE, 4 * SECONDS_PER_DAY);
        let (_, uf_early) = mgr.expire_idle_claims_with_owners(6 * SECONDS_PER_DAY);
        assert!(uf_early.is_empty());

        let (_, uf_late) = mgr.expire_idle_claims_with_owners(10 * SECONDS_PER_DAY);
        assert_eq!(uf_late, vec![(tid, p)]);
    }

    #[test]
    fn force_loaded_queries_and_team_property_fake_players_by_id() {
        let mut mgr = ChunkManager::default();
        let tid = mgr.ensure_player_team(ALICE, "Alice", 0);
        let ow = DimChunkPos::new(OW, ChunkPos::new(0, 0));
        let ne = DimChunkPos::new(NETHER, ChunkPos::new(1, 0));
        mgr.claim(&tid, ow.clone(), 0, false).unwrap();
        mgr.claim(&tid, ne.clone(), 0, false).unwrap();
        mgr.force_load(&tid, &ow, 0, false).unwrap();
        mgr.force_load(&tid, &ne, 0, false).unwrap();

        assert_eq!(mgr.force_loaded_in_dimension(OW), vec![(tid.clone(), ow)]);
        assert_eq!(mgr.all_force_loaded().len(), 2);

        mgr.set_team_property(&tid, "allow_fake_players_by_id", "false").unwrap();
        assert!(!mgr.teams.get(&tid).unwrap().properties.allow_fake_players_by_id);
        assert!(mgr.set_team_property(&tid, "nonexistent", "true").is_err());
    }

    #[test]
    fn idle_claim_and_forceload_expiration() {
        let mut mgr = ChunkManager::default();
        mgr.config.max_idle_days_before_unforce = 7.0;
        mgr.config.max_idle_days_before_unclaim = 30.0;
        let tid = mgr.ensure_player_team(ALICE, "Alice", 0);
        let p = DimChunkPos::new(OW, ChunkPos::new(0, 0));
        mgr.claim(&tid, p.clone(), 0, false).unwrap();
        mgr.force_load(&tid, &p, 0, false).unwrap();

        // Day 5: untouched.
        let (uc, uf) = mgr.expire_idle_claims(5 * SECONDS_PER_DAY);
        assert!(uc.is_empty() && uf.is_empty());

        // Day 10: unforced but still claimed.
        let (uc, uf) = mgr.expire_idle_claims(10 * SECONDS_PER_DAY);
        assert!(uc.is_empty());
        assert_eq!(uf, vec![p.clone()]);
        assert!(mgr.claims.contains_key(&p));
        assert!(!mgr.claims.get(&p).unwrap().is_force_loaded());

        // Day 35: unclaimed.
        let (uc, _) = mgr.expire_idle_claims(35 * SECONDS_PER_DAY);
        assert_eq!(uc, vec![p]);
        assert!(mgr.claims.is_empty());
    }

    #[test]
    fn waypoints_death_replacement_and_sharing() {
        let mut mgr = ChunkManager::default();
        let home = mgr.add_waypoint(ALICE, "My Base", OW, [10, 64, -20], 0x00FF00, WaypointKind::Default);
        assert!(mgr.share_waypoint(ALICE, home, BOB));
        assert_eq!(mgr.list_waypoints(BOB).len(), 1);

        let d1 = mgr.record_death_waypoint(ALICE, OW, [1, 2, 3]);
        let d2 = mgr.record_death_waypoint(ALICE, NETHER, [4, 5, 6]);
        assert_ne!(d1, d2);
        let alice_wps = mgr.list_waypoints(ALICE);
        assert_eq!(alice_wps.len(), 2); // Home + latest death only
        assert!(alice_wps.iter().any(|w| w.id == d2 && w.dimension == NETHER));
        assert!(mgr.remove_waypoint(ALICE, home));
        assert_eq!(mgr.list_waypoints(BOB).len(), 0);
    }

    #[test]
    fn zone_change_notifications() {
        let mut mgr = ChunkManager::default();
        let tid = mgr.ensure_player_team(ALICE, "Alice", 0);
        mgr.claim(&tid, DimChunkPos::new(OW, ChunkPos::new(0, 0)), 0, false).unwrap();

        // First seen in wilderness -> silent.
        assert_eq!(mgr.check_player_zone_change(BOB, OW, [32.0, 64.0, 0.0]), None);
        // Walks into Alice's claim.
        assert_eq!(
            mgr.check_player_zone_change(BOB, OW, [4.0, 64.0, 4.0]),
            Some(ZoneChange::Claimed {
                team_id: tid.clone(),
                team_name: "Alice".to_owned(),
            })
        );
        // Stays inside -> no repeat.
        assert_eq!(mgr.check_player_zone_change(BOB, OW, [8.0, 64.0, 8.0]), None);
        // Walks back out to wilderness.
        assert_eq!(
            mgr.check_player_zone_change(BOB, OW, [-1.0, 64.0, 0.0]),
            Some(ZoneChange::Wilderness)
        );
    }

    #[test]
    fn encode_decode_round_trip_preserves_full_state() {
        let mut mgr = ChunkManager::default();
        let tid = mgr.ensure_player_team(ALICE, "Team Alpha", 123456);
        mgr.add_ally(ALICE, "Team Alpha", BOB, 123456);
        mgr.set_team_property(&tid, "allow_explosions", "true").unwrap();
        mgr.set_team_property(&tid, "block_edit_mode", "private").unwrap();
        mgr.set_extra_claim_chunks(ALICE, 42);
        mgr.set_extra_force_load_chunks(ALICE, 7);
        mgr.toggle_bypass_protection(CHARLIE);

        let p = DimChunkPos::new(OW, ChunkPos::new(-5, 9));
        mgr.claim(&tid, p.clone(), 500, false).unwrap();
        mgr.force_load(&tid, &p, 550, false).unwrap();
        let wp = mgr.add_waypoint(ALICE, "Secret Base!", OW, [-80, 70, 144], 0x123456, WaypointKind::Default);
        mgr.share_waypoint(ALICE, wp, BOB);

        let encoded = mgr.encode_state();
        let mut loaded = ChunkManager::default();
        loaded.decode_state(&encoded);

        assert_eq!(loaded.teams, mgr.teams);
        assert_eq!(loaded.player_team, mgr.player_team);
        assert_eq!(loaded.claims, mgr.claims);
        assert_eq!(loaded.bypass_protection, mgr.bypass_protection);
        assert_eq!(loaded.player_extra_claim_chunks, mgr.player_extra_claim_chunks);
        assert_eq!(loaded.player_extra_force_load_chunks, mgr.player_extra_force_load_chunks);
        assert_eq!(loaded.waypoints, mgr.waypoints);
        assert_eq!(loaded.next_waypoint_id, mgr.next_waypoint_id);
        assert!(!loaded.dirty);
    }
}
