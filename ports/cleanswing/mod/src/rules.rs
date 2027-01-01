//! Pure domain rules for Clean Swing (`cleanswing`).
//!
//! Zero Horizon types — unit-tested directly in `tests/logic/`.
//! Clean-room Rust rewrite matching `com.ldtteam.cleanswing.CleanSwing` (1.10 / MC 1.21.1).

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "cleanswing";

/// Block tag controlling non-colliding blocks that Clean Swing must ignore
/// (upstream default: `["minecraft:torch"]`).
pub const IGNORE_BLOCK_TAG: &str = "cleanswing:ignore_block";

/// Vanilla item tag used as the Horizon equivalent of NeoForge's
/// `ItemAbilities.SWORD_SWEEP` check.
pub const SWORDS_ITEM_TAG: &str = "minecraft:swords";

/// Default ignored block IDs when the merged block tag service is unavailable.
pub const DEFAULT_IGNORED_BLOCKS: &[&str] = &["minecraft:torch"];

/// Entity type excluded from Clean Swing redirection (upstream `instanceof Villager`).
pub const VILLAGER_ENTITY_ID: &str = "minecraft:villager";

/// Armor stand entity ID (non-marker armor stands are attackable living entities in vanilla;
/// marker stands are skipped because they are invisible non-pickable holograms).
pub const ARMOR_STAND_ENTITY_ID: &str = "minecraft:armor_stand";

/// Upper bound on queued server-tick attack batches to prevent unbounded growth.
pub const MAX_PENDING_SWINGS: usize = 64;

/// Maximum number of entity targets per queued swing batch.
pub const MAX_TARGETS_PER_SWING: usize = 64;

/// Maximum squared distance (in blocks^2) between player position and clicked block center
/// allowed when flushing deferred attacks on `level_tick_post`. Prevents attacking across the
/// world if a player teleported in the same tick (`player.attack` omits packet reach checks).
pub const MAX_FLUSH_DISTANCE_SQ: f64 = 16.0 * 16.0;

/// Vanilla swords recognised as a clean-room fallback when item tag metadata
/// is unavailable (mirrors `#minecraft:swords` / `ItemAbilities.SWORD_SWEEP`).
pub const FALLBACK_SWORD_ITEMS: &[&str] = &[
    "minecraft:wooden_sword",
    "minecraft:stone_sword",
    "minecraft:copper_sword",
    "minecraft:iron_sword",
    "minecraft:golden_sword",
    "minecraft:diamond_sword",
    "minecraft:netherite_sword",
];

/// Validate a Horizon namespace / identifier string.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Axis-aligned bounding box in world coordinates (`[min_x, min_y, min_z]` to `[max_x, max_y, max_z]`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

impl Aabb {
    /// Returns true if all coordinates are finite and every axis has positive extent.
    pub fn is_valid(self) -> bool {
        (0..3).all(|i| {
            self.min[i].is_finite() && self.max[i].is_finite() && self.min[i] < self.max[i]
        })
    }
}

/// Compute the world-space bounding box of a block's outline shape (`VoxelShape.bounds().move(pos)`).
///
/// Each input box is `[min_x, min_y, min_z, max_x, max_y, max_z]` in block-local space.
/// Returns `None` if there are no valid finite, positive-extent outline boxes.
pub fn outline_world_aabb(pos: [i32; 3], outline_boxes: &[[f64; 6]]) -> Option<Aabb> {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    let mut any = false;

    for b in outline_boxes {
        if !b.iter().all(|v| v.is_finite()) {
            continue;
        }
        let lo = [b[0].min(b[3]), b[1].min(b[4]), b[2].min(b[5])];
        let hi = [b[0].max(b[3]), b[1].max(b[4]), b[2].max(b[5])];
        if (0..3).any(|i| lo[i] >= hi[i]) {
            continue;
        }
        for i in 0..3 {
            min[i] = min[i].min(lo[i]);
            max[i] = max[i].max(hi[i]);
        }
        any = true;
    }

    if !any {
        return None;
    }

    let aabb = Aabb {
        min: [
            min[0] + pos[0] as f64,
            min[1] + pos[1] as f64,
            min[2] + pos[2] as f64,
        ],
        max: [
            max[0] + pos[0] as f64,
            max[1] + pos[1] as f64,
            max[2] + pos[2] as f64,
        ],
    };
    aabb.is_valid().then_some(aabb)
}

/// Whether a block's collision shape is known and empty (`getCollisionShape(...).isEmpty()`).
pub fn is_collision_empty(collision_known: bool, collision_boxes_empty: bool) -> bool {
    collision_known && collision_boxes_empty
}

/// Whether `block_id` should be ignored by Clean Swing according to `cleanswing:ignore_block`.
///
/// Honors explicit tag answers (`Some(true)` / `Some(false)`) so datapacks can both add blocks
/// and remove `minecraft:torch` via `"replace": true`. Falls back to `DEFAULT_IGNORED_BLOCKS`
/// only when the merged tag service is unavailable (`None`).
pub fn is_block_ignored(block_id: &str, in_ignore_tag: Option<bool>) -> bool {
    match in_ignore_tag {
        Some(flag) => flag,
        None => {
            let norm = normalize_minecraft_id(block_id);
            DEFAULT_IGNORED_BLOCKS.iter().any(|&b| b == norm)
        }
    }
}

/// Decide whether Clean Swing may swing through the clicked block, returning its world-space
/// outline AABB if eligible.
pub fn eligible_block_aabb(
    pos: [i32; 3],
    block_id: &str,
    collision_known: bool,
    collision_boxes_empty: bool,
    in_ignore_tag: Option<bool>,
    outline_boxes: &[[f64; 6]],
) -> Option<Aabb> {
    if !is_collision_empty(collision_known, collision_boxes_empty) {
        return None;
    }
    if is_block_ignored(block_id, in_ignore_tag) {
        return None;
    }
    outline_world_aabb(pos, outline_boxes)
}

/// Determine whether a held item can sweep multiple entities inside the block shape
/// (mirrors `ItemStack.canPerformAction(ItemAbilities.SWORD_SWEEP)`).
pub fn is_sword_item(in_swords_tag: Option<bool>, item_id: Option<&str>) -> bool {
    match in_swords_tag {
        Some(flag) => flag,
        None => item_id.is_some_and(|id| {
            let norm = normalize_minecraft_id(id);
            FALLBACK_SWORD_ITEMS.iter().any(|&s| s == norm)
        }),
    }
}

/// Snapshot of the properties needed to test one entity against Clean Swing's filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CandidateTarget<'a> {
    pub entity_id: u32,
    pub is_living: bool,
    pub is_alive: bool,
    pub is_spectator: bool,
    pub is_permanently_invulnerable: bool,
    /// True when the entity is an armor stand with the `Marker` flag set (`ArmorStand.isMarker`).
    /// Normal (non-marker) armor stands remain attackable living entities, matching upstream.
    pub is_marker_armor_stand: bool,
    pub kind: &'a str,
    pub uuid: Option<u128>,
    pub owner_uuid: Option<u128>,
}

/// Whether `kind` names `minecraft:armor_stand` (with or without namespace).
pub fn is_armor_stand_id(kind: &str) -> bool {
    normalize_minecraft_id(kind) == ARMOR_STAND_ENTITY_ID
}

/// Whether `player_pos` is still within [`MAX_FLUSH_DISTANCE_SQ`] of `block_pos`'s center.
pub fn is_within_flush_range(player_pos: [f64; 3], block_pos: [i32; 3]) -> bool {
    if !player_pos.iter().all(|v| v.is_finite()) {
        return false;
    }
    let dx = player_pos[0] - (block_pos[0] as f64 + 0.5);
    let dy = player_pos[1] - (block_pos[1] as f64 + 0.5);
    let dz = player_pos[2] - (block_pos[2] as f64 + 0.5);
    dx * dx + dy * dy + dz * dz <= MAX_FLUSH_DISTANCE_SQ
}

/// Exact entity eligibility check matching `CleanSwing.onBlock`:
/// - `LivingEntity` and alive
/// - attackable (not spectator, not a marker armor stand, and not permanently invulnerable
///   unless the attacker is in creative mode)
/// - not the attacking player
/// - not an `OwnableEntity` owned by the attacking player
/// - not a `Villager` (wandering traders remain eligible, matching `instanceof Villager`)
pub fn is_eligible_target(
    player_entity_id: u32,
    player_uuid: Option<u128>,
    attacker_is_creative: bool,
    candidate: &CandidateTarget<'_>,
) -> bool {
    if !candidate.is_living || !candidate.is_alive {
        return false;
    }
    if candidate.is_spectator || candidate.is_marker_armor_stand {
        return false;
    }
    if candidate.is_permanently_invulnerable && !attacker_is_creative {
        return false;
    }
    if candidate.entity_id == player_entity_id {
        return false;
    }
    if let (Some(pu), Some(eu)) = (player_uuid, candidate.uuid)
        && pu == eu
    {
        return false;
    }
    if let (Some(pu), Some(owner)) = (player_uuid, candidate.owner_uuid)
        && pu == owner
    {
        return false;
    }
    if normalize_minecraft_id(candidate.kind) == VILLAGER_ENTITY_ID {
        return false;
    }
    true
}

/// Select entity targets from candidate list order.
///
/// When `can_sweep` is true (holding a sword), all eligible targets are returned (deduplicated).
/// When `can_sweep` is false, only the first eligible target is returned.
pub fn select_targets(
    player_entity_id: u32,
    player_uuid: Option<u128>,
    attacker_is_creative: bool,
    candidates: &[CandidateTarget<'_>],
    can_sweep: bool,
) -> Vec<u32> {
    let mut selected = Vec::new();
    for candidate in candidates {
        if !is_eligible_target(
            player_entity_id,
            player_uuid,
            attacker_is_creative,
            candidate,
        ) {
            continue;
        }
        if !selected.contains(&candidate.entity_id) {
            selected.push(candidate.entity_id);
        }
        if !can_sweep || selected.len() >= MAX_TARGETS_PER_SWING {
            break;
        }
    }
    selected
}

/// Normalize an entity/block/item id without namespace by prefixing `minecraft:`.
fn normalize_minecraft_id(id: &str) -> std::borrow::Cow<'_, str> {
    if id.contains(':') {
        std::borrow::Cow::Borrowed(id)
    } else {
        std::borrow::Cow::Owned(format!("minecraft:{id}"))
    }
}

/// One player's deferred Clean Swing attack batch to run on `level_tick_post`
/// (outside `as_guest`, where `player_attack` would otherwise refuse with `AttackRefused::Busy`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingSwing {
    pub player_uuid: u128,
    pub dimension: String,
    /// Clicked block coordinates used as a same-tick teleport guard before flushing attacks.
    pub block_pos: [i32; 3],
    pub target_ids: Vec<u32>,
    /// The player's attack strength ticker at the click. The arm swing's packet follows the click
    /// and resets it before the batch runs, which would leave a charged weapon a fifth of its damage.
    pub attack_ticks: Option<i32>,
    /// Remaining ticks before a stuck entry (e.g. player disconnected/teleported) is dropped.
    pub ttl_ticks: u8,
}

/// Default TTL in ticks for a queued swing batch before expiry.
pub const DEFAULT_SWING_TTL_TICKS: u8 = 4;

/// Bounded, deduplicating queue of pending server-side Clean Swing attacks.
#[derive(Default, Debug)]
pub struct PendingQueue {
    entries: Vec<PendingSwing>,
}

impl PendingQueue {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Queue targets for `(player_uuid, dimension)`.
    ///
    /// Repeated clicks in the same tick merge into the existing batch with deduplicated target IDs
    /// and refresh `block_pos` to the most recent click; the first click's `attack_ticks` stay.
    pub fn enqueue(
        &mut self,
        player_uuid: u128,
        dimension: String,
        block_pos: [i32; 3],
        target_ids: Vec<u32>,
        attack_ticks: Option<i32>,
    ) {
        if target_ids.is_empty() {
            return;
        }
        if let Some(existing) = self
            .entries
            .iter_mut()
            .find(|e| e.player_uuid == player_uuid && e.dimension == dimension)
        {
            for id in target_ids {
                if !existing.target_ids.contains(&id)
                    && existing.target_ids.len() < MAX_TARGETS_PER_SWING
                {
                    existing.target_ids.push(id);
                }
            }
            existing.block_pos = block_pos;
            existing.ttl_ticks = DEFAULT_SWING_TTL_TICKS;
            return;
        }
        if self.entries.len() >= MAX_PENDING_SWINGS {
            self.entries.remove(0);
        }
        let mut deduped = Vec::with_capacity(target_ids.len().min(MAX_TARGETS_PER_SWING));
        for id in target_ids {
            if !deduped.contains(&id) && deduped.len() < MAX_TARGETS_PER_SWING {
                deduped.push(id);
            }
        }
        self.entries.push(PendingSwing {
            player_uuid,
            dimension,
            block_pos,
            target_ids: deduped,
            attack_ticks,
            ttl_ticks: DEFAULT_SWING_TTL_TICKS,
        });
    }

    /// Extract all entries belonging to `dimension`, decrementing TTL on remaining entries
    /// and discarding any that expire.
    pub fn take_for_dimension(&mut self, dimension: &str) -> Vec<PendingSwing> {
        let mut ready = Vec::new();
        let mut kept = Vec::new();
        for mut entry in self.entries.drain(..) {
            if entry.dimension == dimension {
                ready.push(entry);
            } else if entry.ttl_ticks > 1 {
                entry.ttl_ticks -= 1;
                kept.push(entry);
            }
        }
        self.entries = kept;
        ready
    }

    /// Clear all queued swings (e.g. on world unload / server stopping).
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}
