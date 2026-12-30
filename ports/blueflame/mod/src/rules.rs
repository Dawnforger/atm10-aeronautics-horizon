//! Pure domain rules for Blue Flame Burning (`blueflame`).
//!
//! Zero Horizon types — unit-tested directly in `tests/logic/`.
//! Clean-room Rust implementation matching the mechanics of `blueflame-1.21.1-1.1.1`.

use std::borrow::Cow;
use std::collections::{BTreeSet, VecDeque};

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "blueflame";

/// Fluid tag defining fluids that ignite entities with blue soul flame.
pub const SOUL_FLAME_SOURCE_TAG: &str = "blueflame:soul_flame_source";

/// Vanilla soul fire block id.
pub const SOUL_FIRE_BLOCK: &str = "minecraft:soul_fire";

/// Vanilla lava damage type id.
pub const LAVA_DAMAGE_TYPE: &str = "minecraft:lava";

/// Atlas sprite ids used by the upstream mod for blue fire rendering.
pub const SOUL_FIRE_SPRITE_0: &str = "block/soul_fire_0";
pub const SOUL_FIRE_SPRITE_1: &str = "block/soul_fire_1";

/// Vanilla particle emitted as a blue-flame client cue on burning entities.
pub const SOUL_FIRE_PARTICLE: &str = "minecraft:soul_fire_flame";

/// Play-to-client sync payload channel and version.
pub const FIRE_PACKET_CHANNEL: &str = "blueflame:fire_packet";
pub const FIRE_PACKET_VERSION: &str = "1";

/// Serializable attachment namespace, name, and NBT boolean key matching `BlueFlameHandler`.
pub const ATTACHMENT_NAME: &str = "blue_flame_handler";
pub const NBT_IS_ON_FIRE_KEY: &str = "isOnFire";

/// Vanilla soul fire ignition duration (8 seconds = 160 ticks).
pub const SOUL_FIRE_IGNITE_TICKS: i32 = 160;

/// Exact AABB deflation used when scanning overlapping fluids during `lavaHurt`.
pub const AABB_DEFLATE: f64 = 0.001;

/// Safety cap on scanned block volume per AABB check to guard against corrupt boxes.
pub const MAX_SCAN_BLOCKS: usize = 4096;

/// Default fluid IDs included in `#blueflame:soul_flame_source` (functional compatibility IDs).
pub const DEFAULT_SOUL_FLAME_FLUIDS: &[&str] = &[
    "allthemodium:soul_lava",
    "allthemodium:flowing_soul_lava",
];

/// Vanilla zombie-family entity types matching Java `instanceof Zombie`.
pub const ZOMBIE_TYPES: &[&str] = &[
    "minecraft:zombie",
    "minecraft:husk",
    "minecraft:drowned",
    "minecraft:zombified_piglin",
    "minecraft:zombie_villager",
];

/// Vanilla melee damage types emitted by `Zombie.doHurtTarget`.
pub const MOB_ATTACK_DAMAGE_TYPES: &[&str] = &[
    "minecraft:mob_attack",
    "minecraft:mob_attack_no_knockback",
];

/// Vanilla arrow-family projectile types matching Java `AbstractArrow`.
pub const ARROW_TYPES: &[&str] = &[
    "minecraft:arrow",
    "minecraft:spectral_arrow",
    "minecraft:trident",
];

/// How often (in client ticks) a burning entity emits a subtle `soul_fire_flame` cue.
pub const PARTICLE_INTERVAL_TICKS: u64 = 4;

/// Maximum number of client-side blue-flame cue particles emitted per tick.
pub const MAX_PARTICLES_PER_TICK: usize = 32;

/// Validate a Horizon identifier string.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase()
                || b.is_ascii_digit()
                || matches!(b, b'_' | b'-' | b'.' | b':' | b'/')
        })
}

/// Normalize an identifier by prepending `minecraft:` when no namespace separator is present.
pub fn normalize_id(id: &str) -> Cow<'_, str> {
    if id.contains(':') {
        Cow::Borrowed(id)
    } else {
        Cow::Owned(format!("minecraft:{id}"))
    }
}

/// True when `block_id` is `minecraft:soul_fire` (or unqualified `soul_fire`).
pub fn is_soul_fire_block(block_id: &str) -> bool {
    normalize_id(block_id) == SOUL_FIRE_BLOCK
}

/// True when `damage_type` is `minecraft:lava` (or unqualified `lava`).
pub fn is_lava_damage(damage_type: &str) -> bool {
    normalize_id(damage_type) == LAVA_DAMAGE_TYPE
}

/// True when `damage_type` is a direct melee mob attack (`Zombie.doHurtTarget`).
pub fn is_mob_attack_damage(damage_type: &str) -> bool {
    let norm = normalize_id(damage_type);
    MOB_ATTACK_DAMAGE_TYPES.contains(&norm.as_ref())
}

/// True when `entity_kind` belongs to the zombie family (`instanceof Zombie`).
pub fn is_zombie_type(entity_kind: &str) -> bool {
    let norm = normalize_id(entity_kind);
    ZOMBIE_TYPES.contains(&norm.as_ref())
}

/// True when `entity_kind` belongs to the arrow family (`AbstractArrow`).
pub fn is_arrow_type(entity_kind: &str) -> bool {
    let norm = normalize_id(entity_kind);
    ARROW_TYPES.contains(&norm.as_ref())
}

/// True when `fluid_id` is one of the built-in soul-flame source fluids.
pub fn is_default_soul_flame_fluid(fluid_id: &str) -> bool {
    let norm = normalize_id(fluid_id);
    DEFAULT_SOUL_FLAME_FLUIDS.contains(&norm.as_ref())
}

/// True when a fluid should ignite entities with blue soul flame, considering both
/// the merged `#blueflame:soul_flame_source` tag and built-in ATM10 defaults.
pub fn is_soul_flame_fluid(fluid_id: &str, in_tag: bool) -> bool {
    in_tag || is_default_soul_flame_fluid(fluid_id)
}

/// Compute the integer block coordinates overlapped by `[min, max]` deflated by `deflate`
/// on every axis, matching `AABB.deflate(0.001)` + `[Mth.floor(min), Mth.ceil(max))`.
///
/// Returns an empty list for non-finite, inverted, or excessively large boxes.
pub fn deflated_aabb_blocks(min: [f64; 3], max: [f64; 3], deflate: f64) -> Vec<[i32; 3]> {
    if !deflate.is_finite() || deflate < 0.0 {
        return Vec::new();
    }
    let mut lo = [0i32; 3];
    let mut hi = [0i32; 3];
    let mut total: usize = 1;
    for axis in 0..3 {
        let a = min[axis];
        let b = max[axis];
        if !a.is_finite() || !b.is_finite() {
            return Vec::new();
        }
        let d_min = a + deflate;
        let d_max = b - deflate;
        if d_min >= d_max {
            return Vec::new();
        }
        let f = d_min.floor();
        let c = d_max.ceil();
        if f < f64::from(i32::MIN) || c > f64::from(i32::MAX) {
            return Vec::new();
        }
        lo[axis] = f as i32;
        hi[axis] = c as i32;
        let span = hi[axis].saturating_sub(lo[axis]);
        if span <= 0 {
            return Vec::new();
        }
        total = match total.checked_mul(span as usize) {
            Some(n) if n <= MAX_SCAN_BLOCKS => n,
            _ => return Vec::new(),
        };
    }

    let mut out = Vec::with_capacity(total);
    for x in lo[0]..hi[0] {
        for y in lo[1]..hi[1] {
            for z in lo[2]..hi[2] {
                out.push([x, y, z]);
            }
        }
    }
    out
}

/// Server-to-client sync packet mirroring `cy.jdkdigital.blueflame.network.FirePacket`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FirePacket {
    /// Network entity id.
    pub entity_id: u32,
    /// Whether this entity currently burns with blue soul flame.
    pub is_on_fire: bool,
}

impl FirePacket {
    /// Wire size in bytes: `entity_id` (4-byte LE) + `is_on_fire` (1 byte).
    pub const WIRE_LEN: usize = 5;

    /// Encode this packet into a compact 5-byte little-endian payload.
    pub fn encode(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(Self::WIRE_LEN);
        buf.extend_from_slice(&self.entity_id.to_le_bytes());
        buf.push(u8::from(self.is_on_fire));
        buf
    }

    /// Decode a 5-byte little-endian payload, rejecting malformed lengths or flag bytes.
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != Self::WIRE_LEN {
            return None;
        }
        let id = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        let is_on_fire = match bytes[4] {
            0 => false,
            1 => true,
            _ => return None,
        };
        Some(Self {
            entity_id: id,
            is_on_fire,
        })
    }
}

/// Per-entity blue flame attachment state and pending sync queue.
///
/// Matches `BlueFlameHandler` semantics:
/// - `set_on_fire` marks an entity as burning with blue flame and queues a sync packet.
/// - `unset_on_fire` clears the mark and queues a sync packet.
/// - `apply_sync` updates a client-side mirror without queuing outbound packets.
#[derive(Default, Debug)]
pub struct BlueFlameState {
    burning: BTreeSet<u32>,
    pending: VecDeque<FirePacket>,
    /// Entities explicitly enabled via `/blueflame set on` when the host refused ignition
    /// (e.g. cold creative player) so idle ticks don't immediately wipe the admin toggle.
    /// Automatically cleared as soon as the entity actually catches fire (`fire_ticks > 0`),
    /// is toggled off, respawns, or leaves the level.
    pinned: BTreeSet<u32>,
    /// Entities recently hurt by `minecraft:lava` awaiting full-host fluid-tag check.
    pending_lava_checks: BTreeSet<u32>,
    /// Entities recently hit by a blue-burning zombie awaiting `is_on_fire()` verification.
    pending_zombie_checks: BTreeSet<u32>,
    /// Entities whose blue-flame state changed inside a `LevelRandomHost` hook and still need
    /// persistent attachment writeback on the next `ServerHost` tick.
    pending_persist_updates: VecDeque<(u32, bool)>,
}

impl BlueFlameState {
    /// Create an empty state store.
    pub fn new() -> Self {
        Self::default()
    }

    /// True if `entity_id` is currently marked as burning with blue flame.
    pub fn is_on_fire(&self, entity_id: u32) -> bool {
        self.burning.contains(&entity_id)
    }

    /// Mark `entity_id` as blue-burning. Returns `true` and queues sync if state changed.
    pub fn set_on_fire(&mut self, entity_id: u32) -> bool {
        if self.burning.insert(entity_id) {
            self.pending.push_back(FirePacket {
                entity_id,
                is_on_fire: true,
            });
            true
        } else {
            false
        }
    }

    /// Clear `entity_id`'s blue-burning state. Returns `true` and queues sync if state changed.
    pub fn unset_on_fire(&mut self, entity_id: u32) -> bool {
        self.pinned.remove(&entity_id);
        if self.burning.remove(&entity_id) {
            self.pending.push_back(FirePacket {
                entity_id,
                is_on_fire: false,
            });
            true
        } else {
            false
        }
    }

    /// Pin an entity's manually enabled blue-flame flag against idle-tick clearing.
    pub fn pin(&mut self, entity_id: u32) {
        if self.burning.contains(&entity_id) {
            self.pinned.insert(entity_id);
        }
    }

    /// Remove any manual-enable pin for `entity_id` (called once real fire ticks are active).
    pub fn unpin(&mut self, entity_id: u32) {
        self.pinned.remove(&entity_id);
    }

    /// True if `entity_id` has a manual-enable pin active.
    pub fn is_pinned(&self, entity_id: u32) -> bool {
        self.pinned.contains(&entity_id)
    }

    /// Queue a deferred lava-source fluid check for `entity_id` (used from `LevelRandomHost` hooks).
    pub fn queue_lava_check(&mut self, entity_id: u32) {
        if !self.burning.contains(&entity_id) {
            self.pending_lava_checks.insert(entity_id);
        }
    }

    /// Drain all entities queued for lava-source fluid checks.
    pub fn drain_lava_checks(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.pending_lava_checks)
            .into_iter()
            .collect()
    }

    /// Queue a deferred zombie-transfer `is_on_fire()` check for `target_id`.
    pub fn queue_zombie_check(&mut self, target_id: u32) {
        if !self.burning.contains(&target_id) {
            self.pending_zombie_checks.insert(target_id);
        }
    }

    /// Drain all entities queued for zombie-transfer checks.
    pub fn drain_zombie_checks(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.pending_zombie_checks)
            .into_iter()
            .collect()
    }

    /// Queue a deferred persistent attachment write for `entity_id` (used from `LevelRandomHost` hooks).
    pub fn queue_persist(&mut self, entity_id: u32, is_on_fire: bool) {
        self.pending_persist_updates.push_back((entity_id, is_on_fire));
    }

    /// Drain all queued persistent attachment writes in FIFO order.
    pub fn drain_persist_updates(&mut self) -> Vec<(u32, bool)> {
        self.pending_persist_updates.drain(..).collect()
    }

    /// Remove an entity that left the level. Drops local state and queues a client-side clear
    /// packet when it was burning so reused network entity IDs never inherit stale blue fire.
    pub fn remove(&mut self, entity_id: u32) -> bool {
        self.pinned.remove(&entity_id);
        self.pending_lava_checks.remove(&entity_id);
        self.pending_zombie_checks.remove(&entity_id);
        if self.burning.remove(&entity_id) {
            self.pending.push_back(FirePacket {
                entity_id,
                is_on_fire: false,
            });
            true
        } else {
            false
        }
    }

    /// Mark an entity blue-burning from disk without queuing a redundant writeback.
    pub fn load_on_fire(&mut self, entity_id: u32) -> bool {
        self.set_on_fire(entity_id)
    }

    /// Apply a sync packet received on the client mirror without re-queueing.
    pub fn apply_sync(&mut self, packet: FirePacket) {
        if packet.is_on_fire {
            self.burning.insert(packet.entity_id);
        } else {
            self.burning.remove(&packet.entity_id);
        }
    }

    /// Drain all pending outbound `FirePacket`s in FIFO order.
    pub fn drain_pending(&mut self) -> Vec<FirePacket> {
        self.pending.drain(..).collect()
    }

    /// Snapshot of currently blue-burning entity IDs in deterministic ascending order.
    pub fn active_entities(&self) -> Vec<u32> {
        self.burning.iter().copied().collect()
    }

    /// Number of currently blue-burning entities.
    pub fn count(&self) -> usize {
        self.burning.len()
    }

    /// Reset all tracked state and queued work.
    pub fn clear(&mut self) {
        self.burning.clear();
        self.pinned.clear();
        self.pending.clear();
        self.pending_lava_checks.clear();
        self.pending_zombie_checks.clear();
        self.pending_persist_updates.clear();
    }
}

/// Whether a zombie attacking a target transfers blue flame (`MixinZombie.doHurtTarget`).
pub fn should_zombie_transfer(
    attacker_kind: &str,
    attacker_blue_burning: bool,
    target_on_fire: bool,
) -> bool {
    attacker_blue_burning && target_on_fire && is_zombie_type(attacker_kind)
}

/// Whether a projectile hitting an entity transfers blue flame (`MixinAbstractArrow.igniteTarget`).
pub fn should_arrow_transfer(
    projectile_kind: &str,
    projectile_blue_burning: bool,
    hit_entity: bool,
) -> bool {
    hit_entity && projectile_blue_burning && is_arrow_type(projectile_kind)
}

/// Whether a blue-burning entity should lose its blue flame flag (`MixinEntity.setRemainingFireTicks`).
pub fn should_extinguish(remaining_fire_ticks: Option<i32>, is_on_fire_flag: Option<bool>) -> bool {
    match (remaining_fire_ticks, is_on_fire_flag) {
        (Some(ticks), _) => ticks <= 0,
        (None, Some(on_fire)) => !on_fire,
        (None, None) => false,
    }
}

/// Two crossed camera-space fire overlay quads matching vanilla `ScreenEffectRenderer.renderFire`.
///
/// Each entry is `(corners, uv)` for `CameraDrawContext::sprite("block/soul_fire_1", ...)`.
pub fn screen_fire_quads() -> [([[f32; 3]; 4], [[f32; 2]; 4]); 2] {
    let uv = [[1.0, 1.0], [0.0, 1.0], [0.0, 0.0], [1.0, 0.0]];
    // Slightly tilted left and right panels matching vanilla's dual ±20° fire sheets at z ≈ -0.5.
    let left = [
        [-0.08, -0.58, -0.46],
        [-0.86, -0.58, -0.64],
        [-0.86, 0.22, -0.64],
        [-0.08, 0.22, -0.46],
    ];
    let right = [
        [0.86, -0.58, -0.64],
        [0.08, -0.58, -0.46],
        [0.08, 0.22, -0.46],
        [0.86, 0.22, -0.64],
    ];
    [(left, uv), (right, uv)]
}

/// Compute a deterministic particle position for the client-side `soul_fire_flame` cue.
///
/// Returns `None` on ticks when this entity should not emit a particle.
pub fn cue_particle_position(
    entity_id: u32,
    tick: u64,
    pos: [f64; 3],
    box_min: [f64; 3],
    box_max: [f64; 3],
) -> Option<[f64; 3]> {
    if !tick.wrapping_add(u64::from(entity_id)).is_multiple_of(PARTICLE_INTERVAL_TICKS) {
        return None;
    }
    let width_x = (box_max[0] - box_min[0]).max(0.2);
    let height = (box_max[1] - box_min[1]).max(0.5);
    let width_z = (box_max[2] - box_min[2]).max(0.2);
    // Simple deterministic LCG hash from entity id and tick.
    let mut seed = tick
        .wrapping_mul(6364136223846793005)
        .wrapping_add(u64::from(entity_id).wrapping_mul(1442695040888963407))
        .wrapping_add(1);
    let mut next_unit = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((seed >> 33) as f64) / f64::from(u32::MAX)
    };
    let rx = next_unit() - 0.5;
    let ry = next_unit();
    let rz = next_unit() - 0.5;
    Some([
        pos[0] + rx * width_x,
        pos[1] + ry * height,
        pos[2] + rz * width_z,
    ])
}

/// Parsed `/blueflame` subcommand action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandAction {
    /// Report active tracked entities and tag status.
    Status,
    /// Check whether the invoking entity is burning with blue flame.
    Check,
    /// Toggle the invoking entity's blue flame flag explicitly.
    Set(bool),
}

/// Parse `/blueflame ...` literal tokens into a [`CommandAction`].
pub fn parse_command(literals: &[&str]) -> Option<CommandAction> {
    match literals {
        ["blueflame"] | ["blueflame", "status"] => Some(CommandAction::Status),
        ["blueflame", "check"] => Some(CommandAction::Check),
        ["blueflame", "set", "on"] | ["blueflame", "set", "true"] | ["blueflame", "set", "blue"] => {
            Some(CommandAction::Set(true))
        }
        ["blueflame", "set", "off"]
        | ["blueflame", "set", "false"]
        | ["blueflame", "set", "normal"] => Some(CommandAction::Set(false)),
        _ => None,
    }
}
