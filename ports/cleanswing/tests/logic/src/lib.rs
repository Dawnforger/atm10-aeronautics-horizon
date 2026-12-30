#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    fn target(id: u32, kind: &'static str) -> CandidateTarget<'static> {
        CandidateTarget {
            entity_id: id,
            is_living: true,
            is_alive: true,
            is_spectator: false,
            is_permanently_invulnerable: false,
            is_marker_armor_stand: false,
            kind,
            uuid: Some(id as u128 + 1000),
            owner_uuid: None,
            is_tamed_client_unknown_owner: false,
        }
    }

    #[test]
    fn valid_mod_id_and_constants() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(IGNORE_BLOCK_TAG));
        assert!(is_valid_id(SWORDS_ITEM_TAG));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("CleanSwing"));
        assert!(DEFAULT_IGNORED_BLOCKS.contains(&"minecraft:torch"));
    }

    #[test]
    fn outline_world_aabb_translates_and_unions_boxes() {
        let aabb = outline_world_aabb(
            [10, 64, -5],
            &[
                [0.125, 0.0, 0.125, 0.5, 0.5, 0.5],
                [0.4, 0.25, 0.2, 0.875, 0.8125, 0.875],
            ],
        )
        .expect("valid union");
        assert_eq!(aabb.min, [10.125, 64.0, -4.875]);
        assert_eq!(aabb.max, [10.875, 64.8125, -4.125]);
        assert!(aabb.is_valid());
    }

    #[test]
    fn outline_world_aabb_rejects_empty_degenerate_and_non_finite() {
        assert!(outline_world_aabb([0, 0, 0], &[]).is_none());
        assert!(outline_world_aabb([0, 0, 0], &[[0.5, 0.0, 0.0, 0.5, 1.0, 1.0]]).is_none());
        assert!(outline_world_aabb([0, 0, 0], &[[f64::NAN, 0.0, 0.0, 1.0, 1.0, 1.0]]).is_none());
        assert!(outline_world_aabb([0, 0, 0], &[[0.0, 0.0, 0.0, f64::INFINITY, 1.0, 1.0]]).is_none());
    }

    #[test]
    fn outline_world_aabb_normalizes_reversed_corners() {
        let aabb = outline_world_aabb([1, 2, 3], &[[0.75, 0.8, 0.9, 0.25, 0.1, 0.4]]).unwrap();
        assert_eq!(aabb.min, [1.25, 2.1, 3.4]);
        assert_eq!(aabb.max, [1.75, 2.8, 3.9]);
    }

    #[test]
    fn block_eligibility_respects_collision_ignore_tag_and_outline() {
        let grass_outline = [[0.125, 0.0, 0.125, 0.875, 0.8125, 0.875]];
        // Short grass, tall grass, cobweb, vine, fern: empty collision, not ignored -> eligible
        for block in [
            "minecraft:short_grass",
            "minecraft:tall_grass",
            "minecraft:cobweb",
            "minecraft:vine",
            "minecraft:fern",
            "minecraft:dead_bush",
            "minecraft:wall_torch",
        ] {
            assert!(
                eligible_block_aabb([0, 64, 0], block, true, true, Some(false), &grass_outline)
                    .is_some(),
                "{block} should be eligible"
            );
        }
        // Solid block (stone): non-empty collision -> rejected
        assert!(eligible_block_aabb([0, 64, 0], "minecraft:stone", true, false, Some(false), &grass_outline).is_none());
        // Unknown/positional collision (bamboo/shulker): rejected conservatively
        assert!(eligible_block_aabb([0, 64, 0], "minecraft:bamboo", false, true, Some(false), &grass_outline).is_none());
        // Tag-ignored block (torch or custom datapack entry) -> rejected
        assert!(eligible_block_aabb([0, 64, 0], "minecraft:torch", true, true, Some(true), &grass_outline).is_none());
        // Datapack explicitly removes torch from tag (Some(false)) -> eligible!
        assert!(eligible_block_aabb([0, 64, 0], "minecraft:torch", true, true, Some(false), &grass_outline).is_some());
        // Tag service unavailable (None) -> falls back to DEFAULT_IGNORED_BLOCKS
        assert!(eligible_block_aabb([0, 64, 0], "minecraft:torch", true, true, None, &grass_outline).is_none());
        assert!(eligible_block_aabb([0, 64, 0], "torch", true, true, None, &grass_outline).is_none());
        assert!(eligible_block_aabb([0, 64, 0], "minecraft:short_grass", true, true, None, &grass_outline).is_some());
        // Empty outline (air/water/lava) -> rejected
        assert!(eligible_block_aabb([0, 64, 0], "minecraft:water", true, true, Some(false), &[]).is_none());
    }

    #[test]
    fn sword_sweep_detection_uses_tag_with_vanilla_fallback() {
        assert!(is_sword_item(Some(true), Some("custom:blade")));
        assert!(!is_sword_item(Some(false), Some("minecraft:diamond_sword")));
        assert!(is_sword_item(None, Some("minecraft:diamond_sword")));
        assert!(is_sword_item(None, Some("netherite_sword")));
        assert!(is_sword_item(None, Some("minecraft:copper_sword")));
        assert!(!is_sword_item(None, Some("minecraft:iron_axe")));
        assert!(!is_sword_item(None, None));
    }

    #[test]
    fn entity_eligibility_excludes_self_owned_pets_villagers_and_non_living() {
        let player_id = 10;
        let player_uuid = Some(0xCAFE_u128);

        // Regular hostile mob -> eligible
        assert!(is_eligible_target(player_id, player_uuid, false, &target(20, "minecraft:creeper")));
        // Non-living / dead / spectator -> excluded
        let mut t = target(21, "minecraft:item");
        t.is_living = false;
        assert!(!is_eligible_target(player_id, player_uuid, false, &t));

        let mut t = target(22, "minecraft:zombie");
        t.is_alive = false;
        assert!(!is_eligible_target(player_id, player_uuid, false, &t));

        let mut t = target(23, "minecraft:player");
        t.is_spectator = true;
        assert!(!is_eligible_target(player_id, player_uuid, false, &t));

        // Self by id or UUID -> excluded
        assert!(!is_eligible_target(player_id, player_uuid, false, &target(player_id, "minecraft:player")));
        let mut same_uuid = target(25, "minecraft:player");
        same_uuid.uuid = player_uuid;
        assert!(!is_eligible_target(player_id, player_uuid, false, &same_uuid));

        // Owned pet: own excluded, another player's pet eligible
        let mut own_wolf = target(26, "minecraft:wolf");
        own_wolf.owner_uuid = player_uuid;
        assert!(!is_eligible_target(player_id, player_uuid, false, &own_wolf));
        let mut other_wolf = target(27, "minecraft:wolf");
        other_wolf.owner_uuid = Some(0xBEEF);
        assert!(is_eligible_target(player_id, player_uuid, false, &other_wolf));

        // Client conservative guard when owner UUID cannot be read
        let mut client_tamed = target(28, "minecraft:cat");
        client_tamed.is_tamed_client_unknown_owner = true;
        assert!(!is_eligible_target(player_id, player_uuid, false, &client_tamed));

        // Villager excluded (with or without namespace), wandering trader eligible (instanceof Villager)
        assert!(!is_eligible_target(player_id, player_uuid, false, &target(29, "minecraft:villager")));
        assert!(!is_eligible_target(player_id, player_uuid, false, &target(30, "villager")));
        assert!(is_eligible_target(player_id, player_uuid, false, &target(31, "minecraft:wandering_trader")));
    }

    #[test]
    fn normal_armor_stand_eligible_and_marker_excluded() {
        let player_id = 10;
        let player_uuid = Some(0xCAFE_u128);
        assert!(is_armor_stand_id("minecraft:armor_stand"));
        assert!(is_armor_stand_id("armor_stand"));
        assert!(!is_armor_stand_id("minecraft:creeper"));

        assert!(is_eligible_target(
            player_id,
            player_uuid,
            false,
            &target(40, "minecraft:armor_stand")
        ));
        let mut marker = target(41, "minecraft:armor_stand");
        marker.is_marker_armor_stand = true;
        assert!(!is_eligible_target(player_id, player_uuid, false, &marker));
        assert!(!is_eligible_target(player_id, player_uuid, true, &marker));
    }

    #[test]
    fn invulnerable_entity_allowed_for_creative_skipped_for_survival() {
        let player_id = 10;
        let player_uuid = Some(0xCAFE_u128);
        let mut invuln = target(50, "minecraft:creeper");
        invuln.is_permanently_invulnerable = true;
        assert!(!is_eligible_target(player_id, player_uuid, false, &invuln));
        assert!(is_eligible_target(player_id, player_uuid, true, &invuln));
    }

    #[test]
    fn flush_range_check_accepts_nearby_and_rejects_teleport_or_non_finite() {
        assert!(is_within_flush_range([0.5, 64.5, 0.5], [0, 64, 0]));
        assert!(is_within_flush_range([6.0, 64.5, 0.5], [0, 64, 0]));
        assert!(!is_within_flush_range([100.0, 64.5, 0.5], [0, 64, 0]));
        assert!(!is_within_flush_range([f64::NAN, 64.5, 0.5], [0, 64, 0]));
        assert!(!is_within_flush_range([0.5, f64::INFINITY, 0.5], [0, 64, 0]));
    }

    #[test]
    fn select_targets_sweeps_with_sword_and_picks_first_otherwise() {
        let player_id = 1;
        let player_uuid = Some(999);
        let mut own_cat = target(11, "minecraft:cat");
        own_cat.owner_uuid = player_uuid;
        let mut marker_stand = target(14, "minecraft:armor_stand");
        marker_stand.is_marker_armor_stand = true;
        let candidates = vec![
            target(10, "minecraft:villager"),
            own_cat,
            marker_stand,
            target(12, "minecraft:creeper"),
            target(13, "minecraft:skeleton"),
            target(15, "minecraft:armor_stand"),
            target(12, "minecraft:creeper"), // duplicate
        ];

        assert_eq!(select_targets(player_id, player_uuid, false, &candidates, false), vec![12]);
        assert_eq!(select_targets(player_id, player_uuid, false, &candidates, true), vec![12, 13, 15]);
    }

    #[test]
    fn select_targets_caps_at_max_targets_per_swing() {
        let candidates: Vec<_> = (10..(10 + MAX_TARGETS_PER_SWING as u32 + 20))
            .map(|id| target(id, "minecraft:zombie"))
            .collect();
        let selected = select_targets(1, Some(1), false, &candidates, true);
        assert_eq!(selected.len(), MAX_TARGETS_PER_SWING);
    }

    #[test]
    fn pending_queue_dedups_merges_and_expires_other_dimensions() {
        let mut q = PendingQueue::new();
        q.enqueue(1, "minecraft:overworld".into(), [1, 64, 1], vec![10, 11, 10]);
        q.enqueue(1, "minecraft:overworld".into(), [2, 64, 3], vec![11, 12]);
        q.enqueue(2, "minecraft:the_nether".into(), [5, 70, 5], vec![20]);
        assert_eq!(q.len(), 2);

        let ow = q.take_for_dimension("minecraft:overworld");
        assert_eq!(ow.len(), 1);
        assert_eq!(ow[0].target_ids, vec![10, 11, 12]);
        assert_eq!(ow[0].block_pos, [2, 64, 3]);
        assert_eq!(q.len(), 1);

        // Drain unrelated dimension until TTL expires
        for _ in 0..DEFAULT_SWING_TTL_TICKS {
            assert!(q.take_for_dimension("minecraft:the_end").is_empty());
        }
        assert!(q.is_empty());
    }

    #[test]
    fn pending_queue_enforces_capacity_bound() {
        let mut q = PendingQueue::new();
        for i in 0..(MAX_PENDING_SWINGS as u128 + 10) {
            q.enqueue(i, "minecraft:overworld".into(), [i as i32, 64, 0], vec![i as u32]);
        }
        assert_eq!(q.len(), MAX_PENDING_SWINGS);
        let ready = q.take_for_dimension("minecraft:overworld");
        assert_eq!(ready[0].player_uuid, 10);
        q.enqueue(99, "minecraft:overworld".into(), [0, 64, 0], vec![1]);
        assert!(!q.is_empty());
        q.clear();
        assert!(q.is_empty());
    }
}
