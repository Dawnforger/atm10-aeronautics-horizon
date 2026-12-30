//! Thin helpers bridging pure Clean Swing rules to Horizon 26.4.1 host traits.

use mod_api::*;

use crate::rules;

/// Check whether `state` has an empty collision shape as seen with an empty context.
///
/// Returns `(collision_known, is_empty)`. `StateCollision::Positional` and `None` return
/// `(false, false)` so we never mistakenly swing through a block whose collision shape
/// depends on position or block entity state.
pub fn collision_shape_info(host: &dyn Host, state: BlockState) -> (bool, bool) {
    match host.block_states().collision(state) {
        Some(StateCollision::Fixed(boxes)) | Some(StateCollision::Contextual(boxes)) => {
            (true, boxes.is_empty())
        }
        Some(StateCollision::Positional) | Some(_) | None => (false, false),
    }
}

/// Check whether `state` at `pos` is a valid non-colliding, non-ignored block with a
/// non-empty outline shape, returning its world-space outline AABB if so.
pub fn eligible_block_world_aabb(
    host: &dyn Host,
    pos: [i32; 3],
    state: BlockState,
) -> Option<rules::Aabb> {
    let (collision_known, collision_empty) = collision_shape_info(host, state);
    if !rules::is_collision_empty(collision_known, collision_empty) {
        return None;
    }

    let block_key = state.block();
    let block_id = block_key.id(host);
    let in_ignore_tag = host.block_in_tag(block_key, rules::IGNORE_BLOCK_TAG);
    if rules::is_block_ignored(&block_id, in_ignore_tag) {
        return None;
    }

    let outline_boxes = host.state_outline(state)?;
    rules::eligible_block_aabb(
        pos,
        &block_id,
        collision_known,
        collision_empty,
        in_ignore_tag,
        &outline_boxes,
    )
}

/// Determine whether the held item stack can sweep (matches `#minecraft:swords` /
/// NeoForge `ItemAbilities.SWORD_SWEEP`).
pub fn is_sword_stack(host: &dyn Host, stack: Option<&ItemStack>) -> bool {
    let Some(stack) = stack else {
        return false;
    };
    if stack.count() == 0 {
        return false;
    }
    let item_key = stack.item();
    let tags = host.tags();
    let in_swords_tag = Identifier::parse(rules::SWORDS_ITEM_TAG)
        .ok()
        .and_then(|id| tags.key(&id))
        .and_then(|tag| tags.is_in_tag(item_key, tag));
    let item_id = in_swords_tag.is_none().then(|| item_key.id(host));
    rules::is_sword_item(in_swords_tag, item_id.as_deref())
}

/// Collect eligible server-side target entity IDs inside `aabb` for `player`.
pub fn collect_server_targets(
    host: &dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    aabb: rules::Aabb,
    can_sweep: bool,
) -> Vec<u32> {
    let Some(entities) = level.entities_in(host, aabb.min, aabb.max) else {
        return Vec::new();
    };
    if entities.is_empty() {
        return Vec::new();
    }

    let player_entity_id = player.entity().id();
    let player_uuid = Some(player.uuid());
    let attacker_is_creative = player.is_creative(host).unwrap_or(false);
    let mut selected = Vec::new();

    for entity in entities {
        let Some(living) = host.living(entity) else {
            continue;
        };
        let is_alive = living.alive(host).unwrap_or(false);
        let is_spectator = entity.spectator(host).unwrap_or(false);
        let is_permanently_invulnerable = entity.permanently_invulnerable(host).unwrap_or(false);
        let kind = entity
            .kind(host)
            .map(|k| k.id(host))
            .unwrap_or_default();
        let is_marker_armor_stand = rules::is_armor_stand_id(&kind)
            && entity.armor_stand_flags(host).is_some_and(|f| f.marker);
        let uuid = entity.known_uuid(host);
        let owner_uuid = living.owner(host);

        let candidate = rules::CandidateTarget {
            entity_id: entity.id(),
            is_living: true,
            is_alive,
            is_spectator,
            is_permanently_invulnerable,
            is_marker_armor_stand,
            kind: &kind,
            uuid,
            owner_uuid,
            is_tamed_client_unknown_owner: false,
        };
        if rules::is_eligible_target(
            player_entity_id,
            player_uuid,
            attacker_is_creative,
            &candidate,
        ) && !selected.contains(&entity.id())
        {
            selected.push(entity.id());
            if !can_sweep || selected.len() >= rules::MAX_TARGETS_PER_SWING {
                break;
            }
        }
    }

    selected
}

/// Execute deferred server-side Clean Swing attacks safely during `level_tick_post`
/// (outside `as_guest`, so `player.attack` does not refuse with `AttackRefused::Busy`).
pub fn flush_pending_attacks(
    host: &mut dyn ServerHost,
    level: LevelRef,
    swings: Vec<rules::PendingSwing>,
) {
    for entry in swings {
        let Some(player) = host.player(entry.player_uuid) else {
            continue;
        };
        if player.is_fake(host) == Some(true) {
            continue;
        }
        if player.level(host) != Some(level) {
            continue;
        }

        let player_entity = player.entity();
        if player.is_spectator(host) == Some(true)
            || player_entity.spectator(host) == Some(true)
            || host
                .living(player_entity)
                .and_then(|l| l.alive(host))
                == Some(false)
        {
            continue;
        }
        if let Some(player_pos) = player_entity.position(host)
            && !rules::is_within_flush_range(player_pos, entry.block_pos)
        {
            continue;
        }

        let player_entity_id = player_entity.id();
        let player_uuid = Some(player.uuid());
        let attacker_is_creative = player.is_creative(host).unwrap_or(false);
        let mut attacked_any = false;

        for target_id in entry.target_ids {
            let Some(target) = host.entity(target_id) else {
                continue;
            };
            let Some(target_living) = host.living(target) else {
                continue;
            };
            let kind = target
                .kind(host)
                .map(|k| k.id(host))
                .unwrap_or_default();
            let is_marker_armor_stand = rules::is_armor_stand_id(&kind)
                && target.armor_stand_flags(host).is_some_and(|f| f.marker);
            let candidate = rules::CandidateTarget {
                entity_id: target.id(),
                is_living: true,
                is_alive: target_living.alive(host).unwrap_or(false),
                is_spectator: target.spectator(host).unwrap_or(false),
                is_permanently_invulnerable: target.permanently_invulnerable(host).unwrap_or(false),
                is_marker_armor_stand,
                kind: &kind,
                uuid: target.known_uuid(host),
                owner_uuid: target_living.owner(host),
                is_tamed_client_unknown_owner: false,
            };
            if !rules::is_eligible_target(
                player_entity_id,
                player_uuid,
                attacker_is_creative,
                &candidate,
            ) {
                continue;
            }
            if matches!(player.attack(host, target), Ok(true)) {
                attacked_any = true;
            }
        }

        if attacked_any && let Some(player_living) = host.living(player_entity) {
            let _ = player_living.swing(host, Hand::Main, true);
        }
    }
}

/// Collect eligible client-side target entities inside the clicked block's outline AABB.
///
/// Mirrors Clean Swing's filter conservatively: because `living_owner`, `entity_spectator`,
/// and `entity_permanently_invulnerable` are server-only in Horizon 0342a42, tamed entities
/// (`snapshot.tamed == Some(true)`) are skipped on the client so the authoritative server
/// `left_click_block` path can check `living_owner`.
pub fn collect_client_targets(
    host: &dyn ClientHost,
    pos: [i32; 3],
    state: BlockState,
) -> Vec<EntityRef> {
    let Some(aabb) = eligible_block_world_aabb(host, pos, state) else {
        return Vec::new();
    };
    let dim = host.dimension();
    let Some(level) = host.level(dim) else {
        return Vec::new();
    };
    let Some(entities) = level.entities_in(host, aabb.min, aabb.max) else {
        return Vec::new();
    };
    if entities.is_empty() {
        return Vec::new();
    }

    let local_player = host.local_player();
    let local_id = local_player
        .map(|p| p.entity().id())
        .or_else(|| host.camera_entity().map(|e| e.id()))
        .unwrap_or(u32::MAX);
    let local_uuid = local_player.map(|p| p.uuid());
    let attacker_is_creative = local_player
        .and_then(|p| p.is_creative(host))
        .unwrap_or(false);
    let held = host.local_held_stack(Hand::Main);
    let can_sweep = is_sword_stack(host, held.as_ref());
    let mut selected = Vec::new();

    for entity in entities {
        let Some(snap) = host.client_living_snapshot(entity) else {
            continue;
        };
        let kind = snap
            .kind
            .or_else(|| entity.kind(host))
            .map(|k| k.id(host))
            .unwrap_or_default();
        let is_marker_armor_stand = rules::is_armor_stand_id(&kind)
            && entity.armor_stand_flags(host).is_some_and(|f| f.marker);
        let candidate = rules::CandidateTarget {
            entity_id: entity.id(),
            is_living: true,
            is_alive: snap.alive.unwrap_or(false),
            is_spectator: false,
            is_permanently_invulnerable: false,
            is_marker_armor_stand,
            kind: &kind,
            uuid: entity.known_uuid(host),
            owner_uuid: None,
            is_tamed_client_unknown_owner: snap.tamed == Some(true),
        };
        if rules::is_eligible_target(local_id, local_uuid, attacker_is_creative, &candidate)
            && !selected.iter().any(|e: &EntityRef| e.id() == entity.id())
        {
            selected.push(entity);
            if !can_sweep || selected.len() >= rules::MAX_TARGETS_PER_SWING {
                break;
            }
        }
    }

    selected
}
