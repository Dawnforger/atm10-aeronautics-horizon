//! Pure domain rules for WaystonesSable (`waystonessable`).
//!
//! Zero Horizon types — fully unit-tested in `tests/logic`.
//! Mirrors upstream WaystonesSable 1.0.7 (MIT, Shinonome Shakusora):
//! - `ClientTeleportGuard` (5000 ms stop-tracking protection window)
//! - `WaystonePositionSnapshotSavedData` (UUID -> finite Vec3 snapshot store + unload hook)
//! - `SableWaystoneGroups` (`waystonessable:sable` group metadata)
//! - `SableWaystoneCompat` (feet offset, PlotGrid math, Pose3d transform, DoubleBlockHalf
//!   assembly expansion & attachment check, Twinbound Feather target resolution, tracking-point
//!   matching, visible position / fallback projection, menu filtering)
//! - `SableTeleportPayload` & `SubLevelGuardPayload` binary codecs
//! - `WaystonesSableMixinPlugin` fallback decision matrix
//! - `ClientboundStartTrackingSubLevelPacket` / `StopTrackingSubLevelPacket` collision rules
//! - `CreateAttachedCheckCompat` adapter (`Success` / `Pass`)

use std::collections::{BTreeMap, BTreeSet};

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "waystonessable";

/// Waystone group identifier for Sable SubLevels.
pub const SABLE_GROUP_ID: &str = "waystonessable:sable";

/// Waystone group icon sprite path (relocated into own namespace from upstream `waystones:groups/sable`).
pub const SABLE_GROUP_ICON: &str = "waystonessable:groups/sable";

/// Translation key for the Sable SubLevels waystone group label.
pub const SABLE_GROUP_LABEL_KEY: &str = "gui.waystonessable.waystone_group.sable";

/// Default group tint color (`16777215` / `0xFFFFFF`).
pub const SABLE_GROUP_COLOR: u32 = 0x00FF_FFFF;

/// Custom payload ID for `SableTeleportPayload`.
pub const SABLE_TELEPORT_PAYLOAD_ID: &str = "waystonessable:sable_teleport";

/// Custom payload ID for `SubLevelGuardPayload`.
pub const SUBLEVEL_GUARD_PAYLOAD_ID: &str = "waystonessable:sublevel_guard";

/// Upstream `SubLevelGuardPayload.handle` protection duration in milliseconds.
pub const DEFAULT_GUARD_DURATION_MS: u64 = 5_000;

/// Waystone type identifier for the Twinbound Feather.
pub const TWINBOUND_FEATHER_TYPE: &str = "waystones:twinbound_feather";

/// Persistent snapshot file name (upstream SavedData id: `waystonessable_position_snapshots`).
pub const SNAPSHOT_FILE_NAME: &str = "waystonessable_position_snapshots.txt";

/// Sentinel plot coordinate returned when no valid plot is found (`Long.MIN_VALUE`).
pub const INVALID_PLOT_COORDINATE: i64 = i64::MIN;

/// Vertical offset subtracted by `SableWaystoneCompat.getFeetStoragePos`.
pub const FEET_STORAGE_Y_OFFSET: f64 = 0.5;

/// Validates a namespaced or bare identifier against MC resource location rules.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':' | b'/')
        })
}

/// Format a 128-bit UUID as canonical lowercase hyphenated string (`8-4-4-4-12`).
pub fn format_uuid(uuid: u128) -> String {
    let hex = format!("{uuid:032x}");
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

/// Parse a canonical hyphenated UUID string (or 32-char compact hex UUID).
pub fn parse_uuid(input: &str) -> Option<u128> {
    let trimmed = input.trim();
    if trimmed.len() == 36 {
        let bytes = trimmed.as_bytes();
        if bytes[8] != b'-' || bytes[13] != b'-' || bytes[18] != b'-' || bytes[23] != b'-' {
            return None;
        }
        let mut compact = String::with_capacity(32);
        for (i, ch) in trimmed.chars().enumerate() {
            if matches!(i, 8 | 13 | 18 | 23) {
                continue;
            }
            if !ch.is_ascii_hexdigit() {
                return None;
            }
            compact.push(ch);
        }
        u128::from_str_radix(&compact, 16).ok()
    } else if trimmed.len() == 32 && trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        u128::from_str_radix(trimmed, 16).ok()
    } else {
        None
    }
}

/// Immutable integer block coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlockPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl BlockPos {
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    pub const fn above(self) -> Self {
        Self {
            x: self.x,
            y: self.y.saturating_add(1),
            z: self.z,
        }
    }

    pub const fn below(self) -> Self {
        Self {
            x: self.x,
            y: self.y.saturating_sub(1),
            z: self.z,
        }
    }

    pub const fn center(self) -> Vec3d {
        Vec3d {
            x: self.x as f64 + 0.5,
            y: self.y as f64 + 0.5,
            z: self.z as f64 + 0.5,
        }
    }

    pub const fn to_array(self) -> [i32; 3] {
        [self.x, self.y, self.z]
    }
}

/// Double-precision 3D vector matching Minecraft `Vec3` / JOML `Vector3d`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec3d {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3d {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };

    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    /// Mirrors `SableWaystoneCompat.getFeetStoragePos(Vec3)`.
    pub fn feet_storage_pos(self) -> Self {
        Self {
            x: self.x,
            y: self.y - FEET_STORAGE_Y_OFFSET,
            z: self.z,
        }
    }

    /// Mirrors `BlockPos.containing(x, y, z)` (floor each component).
    pub fn containing_block(self) -> BlockPos {
        BlockPos::new(
            self.x.floor() as i32,
            self.y.floor() as i32,
            self.z.floor() as i32,
        )
    }

    pub fn distance_to(self, other: Self) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }

    pub fn to_array(self) -> [f64; 3] {
        [self.x, self.y, self.z]
    }
}

/// Unit quaternion `(x, y, z, w)` matching JOML `Quaterniond`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat4d {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
}

impl Quat4d {
    pub const IDENTITY: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };

    /// Rotation around the Y axis by `radians`.
    pub fn from_y_rotation(radians: f64) -> Self {
        let half = radians * 0.5;
        Self {
            x: 0.0,
            y: half.sin(),
            z: 0.0,
            w: half.cos(),
        }
    }

    pub fn conjugate(self) -> Self {
        Self {
            x: -self.x,
            y: -self.y,
            z: -self.z,
            w: self.w,
        }
    }

    pub fn rotate(self, v: Vec3d) -> Vec3d {
        // q * (v, 0) * q^-1 using the cross-product form.
        let tx = 2.0 * (self.y * v.z - self.z * v.y);
        let ty = 2.0 * (self.z * v.x - self.x * v.z);
        let tz = 2.0 * (self.x * v.y - self.y * v.x);
        Vec3d::new(
            v.x + self.w * tx + (self.y * tz - self.z * ty),
            v.y + self.w * ty + (self.z * tx - self.x * tz),
            v.z + self.w * tz + (self.x * ty - self.y * tx),
        )
    }

    pub fn rotate_inverse(self, v: Vec3d) -> Vec3d {
        let len_sq = self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w;
        if len_sq == 0.0 || !len_sq.is_finite() {
            return v;
        }
        let inv = Self {
            x: -self.x / len_sq,
            y: -self.y / len_sq,
            z: -self.z / len_sq,
            w: self.w / len_sq,
        };
        inv.rotate(v)
    }
}

/// Rigid 3D pose matching Sable's `Pose3d` (`position` + `rotation`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose3d {
    pub position: Vec3d,
    pub rotation: Quat4d,
}

impl Pose3d {
    pub const IDENTITY: Self = Self {
        position: Vec3d::ZERO,
        rotation: Quat4d::IDENTITY,
    };

    pub const fn new(position: Vec3d, rotation: Quat4d) -> Self {
        Self { position, rotation }
    }

    /// Transform a SubLevel-local coordinate into world space.
    pub fn transform_position(self, local: Vec3d) -> Vec3d {
        let r = self.rotation.rotate(local);
        Vec3d::new(r.x + self.position.x, r.y + self.position.y, r.z + self.position.z)
    }

    /// Transform a world-space coordinate into SubLevel-local plot space.
    pub fn transform_position_inverse(self, world: Vec3d) -> Vec3d {
        let shifted = Vec3d::new(
            world.x - self.position.x,
            world.y - self.position.y,
            world.z - self.position.z,
        );
        self.rotation.rotate_inverse(shifted)
    }
}

/// Integer axis-aligned bounding box matching Sable's `BoundingBox3i`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoundingBox3i {
    pub min: BlockPos,
    pub max: BlockPos,
}

impl BoundingBox3i {
    pub const fn from_pos(pos: BlockPos) -> Self {
        Self { min: pos, max: pos }
    }

    pub fn expand_to_include(&mut self, pos: BlockPos) {
        self.min.x = self.min.x.min(pos.x);
        self.min.y = self.min.y.min(pos.y);
        self.min.z = self.min.z.min(pos.z);
        self.max.x = self.max.x.max(pos.x);
        self.max.y = self.max.y.max(pos.y);
        self.max.z = self.max.z.max(pos.z);
    }
}

/// Metadata matching `SableWaystoneGroups.DEFAULT_SABLE_GROUP`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SableWaystoneGroup {
    pub identifier: &'static str,
    pub label_key: &'static str,
    pub icon: &'static str,
    pub color: u32,
    pub inbuilt: bool,
    pub hidden: bool,
    pub sort_index: i32,
}

impl SableWaystoneGroup {
    pub const fn default_group() -> Self {
        Self {
            identifier: SABLE_GROUP_ID,
            label_key: SABLE_GROUP_LABEL_KEY,
            icon: SABLE_GROUP_ICON,
            color: SABLE_GROUP_COLOR,
            inbuilt: true,
            hidden: false,
            sort_index: 0,
        }
    }
}

/// Pure deterministic port of `com.sshakusora.waystonessable.client.ClientTeleportGuard`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClientTeleportGuard {
    expires_at_ms: u64,
}

impl ClientTeleportGuard {
    pub const fn new() -> Self {
        Self { expires_at_ms: 0 }
    }

    pub fn expires_at_ms(&self) -> u64 {
        self.expires_at_ms
    }

    /// Arm protection for `duration_ms` starting from `now_ms`.
    pub fn protect(&mut self, now_ms: u64, duration_ms: u64) {
        self.expires_at_ms = now_ms.saturating_add(duration_ms);
    }

    /// Arm protection for the upstream default 5000 ms window.
    pub fn protect_default(&mut self, now_ms: u64) {
        self.protect(now_ms, DEFAULT_GUARD_DURATION_MS);
    }

    /// Returns `true` if a stop-tracking packet should be ignored at `now_ms`.
    /// Automatically clears an expired window (matching upstream `shouldIgnoreStop`).
    pub fn should_ignore_stop(&mut self, now_ms: u64) -> bool {
        if self.expires_at_ms == 0 {
            return false;
        }
        if now_ms > self.expires_at_ms {
            self.clear();
            return false;
        }
        true
    }

    pub fn clear(&mut self) {
        self.expires_at_ms = 0;
    }
}

/// Sable plot-grid geometry matching `ClientPacketListenerMixin.waystonesSable$isSableManagedPlotChunk`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlotGrid {
    pub origin_x: i32,
    pub origin_z: i32,
    pub log_plot_size: u32,
    pub width: i32,
    pub height: i32,
    occupancy: Vec<bool>,
}

impl PlotGrid {
    pub fn new(origin_x: i32, origin_z: i32, log_plot_size: u32, width: i32, height: i32) -> Self {
        let count = if width > 0 && height > 0 {
            (width as usize).saturating_mul(height as usize)
        } else {
            0
        };
        Self {
            origin_x,
            origin_z,
            log_plot_size: log_plot_size.min(30),
            width: width.max(0),
            height: height.max(0),
            occupancy: vec![false; count],
        }
    }

    pub fn local_plot(&self, chunk_x: i32, chunk_z: i32) -> (i32, i32) {
        let local_x = (chunk_x >> self.log_plot_size) - self.origin_x;
        let local_z = (chunk_z >> self.log_plot_size) - self.origin_z;
        (local_x, local_z)
    }

    pub fn in_bounds(&self, chunk_x: i32, chunk_z: i32) -> bool {
        let (lx, lz) = self.local_plot(chunk_x, chunk_z);
        lx >= 0 && lz >= 0 && lx < self.width && lz < self.height
    }

    pub fn index(&self, local_x: i32, local_z: i32) -> Option<usize> {
        if local_x < 0 || local_z < 0 || local_x >= self.width || local_z >= self.height {
            return None;
        }
        let idx = (local_z as usize)
            .saturating_mul(self.width as usize)
            .saturating_add(local_x as usize);
        (idx < self.occupancy.len()).then_some(idx)
    }

    pub fn set_occupied(&mut self, local_x: i32, local_z: i32, occupied: bool) -> bool {
        if let Some(idx) = self.index(local_x, local_z) {
            self.occupancy[idx] = occupied;
            true
        } else {
            false
        }
    }

    pub fn is_occupied(&self, chunk_x: i32, chunk_z: i32) -> bool {
        let (lx, lz) = self.local_plot(chunk_x, chunk_z);
        self.index(lx, lz)
            .and_then(|idx| self.occupancy.get(idx).copied())
            .unwrap_or(false)
    }

    /// Mirrors `ClientPacketListenerMixin.waystonesSable$isSableManagedPlotChunk`.
    pub fn is_managed_plot_chunk(&self, chunk_x: i32, chunk_z: i32, has_active_plot: bool) -> bool {
        if has_active_plot {
            return true;
        }
        if !self.in_bounds(chunk_x, chunk_z) {
            return false;
        }
        self.is_occupied(chunk_x, chunk_z)
    }

    /// Checks whether a world-space position sits inside the plot grid (`chunk = floor(coord) >> 4`).
    pub fn is_internal_plot_position(&self, x: f64, z: f64) -> bool {
        if !x.is_finite() || !z.is_finite() {
            return false;
        }
        let chunk_x = (x.floor() as i32) >> 4;
        let chunk_z = (z.floor() as i32) >> 4;
        self.in_bounds(chunk_x, chunk_z)
    }

    /// Mirrors `SableWaystoneCompat.getPlotCoordinate(ServerLevel, BlockPos)`.
    /// Returns `INVALID_PLOT_COORDINATE` if out of bounds, negative local plot,
    /// or neither actively loaded nor occupied in the plot grid.
    pub fn get_plot_coordinate(&self, pos: BlockPos, has_active_plot: bool) -> i64 {
        let chunk_x = pos.x >> 4;
        let chunk_z = pos.z >> 4;
        if !self.in_bounds(chunk_x, chunk_z) {
            return INVALID_PLOT_COORDINATE;
        }
        let (local_x, local_z) = self.local_plot(chunk_x, chunk_z);
        if local_x < 0 || local_z < 0 {
            return INVALID_PLOT_COORDINATE;
        }
        let Some(idx) = self.index(local_x, local_z) else {
            return INVALID_PLOT_COORDINATE;
        };
        let occupied = self.occupancy.get(idx).copied().unwrap_or(false);
        if !has_active_plot && !occupied {
            return INVALID_PLOT_COORDINATE;
        }
        Self::pack_plot_coordinate(local_x, local_z)
    }

    /// Convenience wrapper over [`Self::get_plot_coordinate`] for continuous world coordinates.
    pub fn get_plot_coordinate_at(&self, pos: Vec3d, has_active_plot: bool) -> i64 {
        if !pos.is_finite() {
            return INVALID_PLOT_COORDINATE;
        }
        self.get_plot_coordinate(pos.containing_block(), has_active_plot)
    }

    /// Pack `(x, z)` like Minecraft `ChunkPos.asLong(x, z)`.
    pub const fn pack_plot_coordinate(x: i32, z: i32) -> i64 {
        ((x as u32) as i64) | (((z as u32) as i64) << 32)
    }

    /// Unpack `(x, z)` like Minecraft `ChunkPos.getX(long)` / `ChunkPos.getZ(long)`.
    pub const fn unpack_plot_coordinate(coord: i64) -> (i32, i32) {
        (coord as i32, (coord >> 32) as i32)
    }
}

/// Reason a SubLevel was removed from its container.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubLevelRemovalReason {
    Unloaded,
    Removed,
    Discarded,
}

/// Sable tracking point record used by `WaystonePositionSnapshotSavedData`.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackingPoint {
    pub in_sub_level: bool,
    pub sub_level_id: Option<u128>,
    pub persisted: bool,
    pub local_point: Vec3d,
    pub fallback_world_pos: Option<Vec3d>,
}

impl TrackingPoint {
    pub fn matches_sub_level(&self, sub_level_id: u128) -> bool {
        self.in_sub_level && self.sub_level_id == Some(sub_level_id)
    }
}

/// Pure deterministic port of `WaystonePositionSnapshotSavedData`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WaystonePositionSnapshotStore {
    positions: BTreeMap<u128, Vec3d>,
    dirty: bool,
}

impl WaystonePositionSnapshotStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.positions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.positions.is_empty()
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn mark_clean(&mut self) {
        self.dirty = false;
    }

    pub fn get(&self, waystone_uid: u128) -> Option<Vec3d> {
        self.positions.get(&waystone_uid).copied()
    }

    /// Insert or update a snapshot. Non-finite vectors are ignored (matching upstream `isFinite`).
    /// Returns `true` if the stored value changed.
    pub fn put(&mut self, waystone_uid: u128, pos: Vec3d) -> bool {
        if !pos.is_finite() {
            return false;
        }
        let prev = self.positions.insert(waystone_uid, pos);
        if prev != Some(pos) {
            self.dirty = true;
            true
        } else {
            false
        }
    }

    pub fn remove(&mut self, waystone_uid: u128) -> bool {
        let removed = self.positions.remove(&waystone_uid).is_some();
        if removed {
            self.dirty = true;
        }
        removed
    }

    pub fn clear(&mut self) {
        if !self.positions.is_empty() {
            self.positions.clear();
            self.dirty = true;
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (u128, Vec3d)> + '_ {
        self.positions.iter().map(|(&k, &v)| (k, v))
    }

    /// Mirrors `WaystonePositionSnapshotSavedData.onSubLevelRemoved`:
    /// only reacts to `SubLevelRemovalReason::Unloaded`, transforms matching tracking points
    /// through `pose` into world space, records snapshots, and populates `fallback_world_pos`
    /// when `has_serialization_pointer` is `false`.
    /// Returns the number of tracking points snapshotted.
    pub fn on_sub_level_removed(
        &mut self,
        sub_level_id: u128,
        reason: SubLevelRemovalReason,
        pose: Pose3d,
        has_serialization_pointer: bool,
        tracking_points: &mut BTreeMap<u128, TrackingPoint>,
    ) -> usize {
        if reason != SubLevelRemovalReason::Unloaded {
            return 0;
        }
        let mut count = 0usize;
        for (waystone_uid, tp) in tracking_points.iter_mut() {
            if !tp.matches_sub_level(sub_level_id) {
                continue;
            }
            let world_pos = pose.transform_position(tp.local_point);
            if world_pos.is_finite() {
                let _ = self.put(*waystone_uid, world_pos);
                tp.persisted = has_serialization_pointer;
                tp.fallback_world_pos = if has_serialization_pointer {
                    None
                } else {
                    Some(world_pos)
                };
                count += 1;
            }
        }
        count
    }

    /// Deterministic line-based serialization (`<uuid> <x> <y> <z>\n`).
    pub fn encode(&self) -> String {
        let mut out = String::new();
        for (uid, pos) in &self.positions {
            if pos.is_finite() {
                out.push_str(&format!("{} {} {} {}\n", format_uuid(*uid), pos.x, pos.y, pos.z));
            }
        }
        out
    }

    /// Parse encoded snapshots, skipping invalid UUIDs, malformed lines, and non-finite coords.
    pub fn decode(raw: &str) -> Self {
        let mut store = Self::new();
        for line in raw.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut parts = line.split_whitespace();
            let (Some(uid_s), Some(xs), Some(ys), Some(zs), None) =
                (parts.next(), parts.next(), parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            let (Some(uid), Ok(x), Ok(y), Ok(z)) =
                (parse_uuid(uid_s), xs.parse::<f64>(), ys.parse::<f64>(), zs.parse::<f64>())
            else {
                continue;
            };
            let pos = Vec3d::new(x, y, z);
            if pos.is_finite() {
                store.positions.insert(uid, pos);
            }
        }
        store.dirty = false;
        store
    }
}

/// Half of a two-block Waystone structure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DoubleBlockHalf {
    Lower,
    Upper,
}

/// Cardinal direction subset relevant to Waystone attachment checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Down,
    Up,
    North,
    South,
    West,
    East,
}

/// Minimal block description for pure assembly / attachment checks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaystoneHalfState {
    pub block_id: String,
    pub half: DoubleBlockHalf,
}

/// Result matching Create's `BlockMovementChecks.CheckResult`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachedCheckResult {
    Success,
    Pass,
}

/// Mirrors `SableWaystoneCompat.isWaystoneAttachedTowards`.
pub fn is_waystone_attached_towards(
    pos: BlockPos,
    dir: Direction,
    lookup: &dyn Fn(BlockPos) -> Option<WaystoneHalfState>,
) -> bool {
    let Some(current) = lookup(pos) else {
        return false;
    };
    match current.half {
        DoubleBlockHalf::Lower => {
            if dir != Direction::Up {
                return false;
            }
            lookup(pos.above()).is_some_and(|n| {
                n.half == DoubleBlockHalf::Upper && n.block_id == current.block_id
            })
        }
        DoubleBlockHalf::Upper => {
            if dir != Direction::Down {
                return false;
            }
            lookup(pos.below()).is_some_and(|n| {
                n.half == DoubleBlockHalf::Lower && n.block_id == current.block_id
            })
        }
    }
}

/// Mirrors `CreateAttachedCheckCompat` lambda.
pub fn create_attached_check(
    pos: BlockPos,
    dir: Direction,
    lookup: &dyn Fn(BlockPos) -> Option<WaystoneHalfState>,
) -> AttachedCheckResult {
    if is_waystone_attached_towards(pos, dir, lookup) {
        AttachedCheckResult::Success
    } else {
        AttachedCheckResult::Pass
    }
}

/// Result of `collect_waystone_assembly_blocks`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaystoneAssemblyBlocks {
    pub anchor: BlockPos,
    pub blocks: BTreeSet<BlockPos>,
    pub bounds: BoundingBox3i,
}

/// Collect the anchor (`LOWER`) and paired half of a Waystone at `pos`.
pub fn collect_waystone_assembly_blocks(
    pos: BlockPos,
    lookup: &dyn Fn(BlockPos) -> Option<WaystoneHalfState>,
) -> Option<WaystoneAssemblyBlocks> {
    let state = lookup(pos)?;
    let (anchor, partner) = match state.half {
        DoubleBlockHalf::Lower => {
            let up = pos.above();
            let valid_up = lookup(up)
                .filter(|n| n.half == DoubleBlockHalf::Upper && n.block_id == state.block_id)
                .map(|_| up);
            (pos, valid_up)
        }
        DoubleBlockHalf::Upper => {
            let down = pos.below();
            let valid_down = lookup(down)
                .filter(|n| n.half == DoubleBlockHalf::Lower && n.block_id == state.block_id)
                .map(|_| down);
            (down, valid_down)
        }
    };
    let mut blocks = BTreeSet::new();
    blocks.insert(pos);
    let mut bounds = BoundingBox3i::from_pos(pos);
    if let Some(p) = partner {
        blocks.insert(p);
        bounds.expand_to_include(p);
    }
    if state.half == DoubleBlockHalf::Upper && partner.is_some() {
        blocks.insert(anchor);
        bounds.expand_to_include(anchor);
    }
    Some(WaystoneAssemblyBlocks {
        anchor,
        blocks,
        bounds,
    })
}

/// Result of `expand_waystone_assembly_blocks`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpandedWaystoneAssembly {
    pub blocks: Vec<BlockPos>,
    pub bounds: Option<BoundingBox3i>,
    pub original_block_count: usize,
    pub added_waystone_parts: usize,
}

impl ExpandedWaystoneAssembly {
    pub fn changed(&self) -> bool {
        self.added_waystone_parts > 0
    }

    pub fn expanded_block_count(&self) -> usize {
        self.blocks.len()
    }
}

/// Mirrors `SableWaystoneCompat.expandWaystoneAssemblyBlocks`.
pub fn expand_waystone_assembly_blocks(
    initial: &[BlockPos],
    initial_bounds: Option<BoundingBox3i>,
    lookup: &dyn Fn(BlockPos) -> Option<WaystoneHalfState>,
) -> ExpandedWaystoneAssembly {
    let mut set: BTreeSet<BlockPos> = BTreeSet::new();
    let mut original_count = 0usize;
    for &p in initial {
        if set.insert(p) {
            original_count += 1;
        }
    }
    let snapshot: Vec<BlockPos> = set.iter().copied().collect();
    let mut added = 0usize;
    for p in snapshot {
        if let Some(collected) = collect_waystone_assembly_blocks(p, lookup) {
            for part in collected.blocks {
                if set.insert(part) {
                    added += 1;
                }
            }
        }
    }
    let bounds = if set.is_empty() {
        initial_bounds
    } else {
        let mut iter = set.iter().copied();
        let mut bb = initial_bounds.unwrap_or_else(|| BoundingBox3i::from_pos(iter.next().unwrap()));
        for p in set.iter().copied() {
            bb.expand_to_include(p);
        }
        Some(bb)
    };
    ExpandedWaystoneAssembly {
        blocks: set.into_iter().collect(),
        bounds,
        original_block_count: original_count,
        added_waystone_parts: added,
    }
}

/// Mirrors `SableWaystoneCompat.isTwinboundFeather`.
pub fn is_twinbound_feather(waystone_type: &str) -> bool {
    waystone_type == TWINBOUND_FEATHER_TYPE
}

/// Mirrors `SableWaystoneCompat.resolveTwinboundSubLevelTarget`.
/// Returns the SubLevel-local storage block pos if the feather matches dimension,
/// the player is tracking a SubLevel, and the inverse-transformed block pos sits inside `grid`.
pub fn resolve_twinbound_sublevel_target(
    waystone_type: &str,
    waystone_dimension: &str,
    player_dimension: &str,
    player_pos: Vec3d,
    sublevel_pose: Option<Pose3d>,
    grid: &PlotGrid,
) -> Option<BlockPos> {
    if !is_twinbound_feather(waystone_type) || waystone_dimension != player_dimension {
        return None;
    }
    let pose = sublevel_pose?;
    let local = pose.transform_position_inverse(player_pos);
    let block_pos = local.containing_block();
    let center = block_pos.center();
    grid.is_internal_plot_position(center.x, center.z).then_some(block_pos)
}

/// Outcome of `ClientboundStopTrackingSubLevelPacketMixin`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopTrackingDecision {
    IgnoreGuardActive,
    IgnoreNotTracked,
    AllowRemove,
}

pub fn decide_stop_tracking(
    guard: &mut ClientTeleportGuard,
    now_ms: u64,
    is_tracked_at_plot: bool,
) -> StopTrackingDecision {
    if guard.should_ignore_stop(now_ms) {
        return StopTrackingDecision::IgnoreGuardActive;
    }
    if !is_tracked_at_plot {
        return StopTrackingDecision::IgnoreNotTracked;
    }
    StopTrackingDecision::AllowRemove
}

/// Outcome of `ClientboundStartTrackingSubLevelPacketMixin`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartTrackingDecision {
    ReplaceExisting,
    InsertNew,
}

pub const fn decide_start_tracking(already_tracked_at_plot: bool) -> StartTrackingDecision {
    if already_tracked_at_plot {
        StartTrackingDecision::ReplaceExisting
    } else {
        StartTrackingDecision::InsertNew
    }
}

/// Mirrors `WaystonesSableMixinPlugin` fallback decision matrix.
pub const fn should_apply_sable_assembly_fallback(
    sable_helper_compatible: bool,
    create_api_compatible: bool,
    force_mixin: bool,
    disable_mixin: bool,
) -> bool {
    if !sable_helper_compatible {
        return false;
    }
    if force_mixin {
        return true;
    }
    if disable_mixin {
        return false;
    }
    !create_api_compatible
}

pub const fn should_apply_sable_tracking_packet_mixin(
    packet_compatible: bool,
    disable_mixins: bool,
) -> bool {
    packet_compatible && !disable_mixins
}

/// One entry in a waystone selection menu for `filter_and_project_menu_entries`.
#[derive(Clone, Debug, PartialEq)]
pub struct MenuEntry {
    pub waystone_uid: u128,
    pub storage_pos: BlockPos,
    pub is_on_sublevel: bool,
    pub visible_pos: Option<Vec3d>,
}

/// Result of projecting a menu entry onto world coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectedMenuEntry {
    pub waystone_uid: u128,
    pub display_pos: BlockPos,
    pub wrapped_sublevel_delegate: bool,
}

/// Mirrors `SableWaystoneCompat.resolveVisibleTeleportPos`.
/// Projects a teleport target through its active SubLevel pose (or stored SubLevel pose)
/// using [`Vec3d::feet_storage_pos`], or rejects dangling internal plot positions.
pub fn resolve_visible_teleport_pos(
    pos: Vec3d,
    containing_pose: Option<Pose3d>,
    stored_target_pose: Option<Pose3d>,
    grid: &PlotGrid,
) -> Option<Vec3d> {
    if let Some(pose) = containing_pose {
        return Some(pose.transform_position(pos.feet_storage_pos()));
    }
    if let Some(pose) = stored_target_pose {
        return Some(pose.transform_position(pos.feet_storage_pos()));
    }
    if grid.is_internal_plot_position(pos.x, pos.z) {
        return None;
    }
    Some(pos)
}

/// Mirrors `SableWaystoneCompat.resolveVisibleMenuFallbackPos`.
/// Prefers `global_placeholder_pos` when outside the internal plot grid, otherwise falls back
/// to the center of `last_saved_chunk` at `sea_level` when outside the internal plot grid.
pub fn resolve_visible_menu_fallback_pos(
    in_sub_level: bool,
    global_placeholder_pos: Option<Vec3d>,
    last_saved_chunk: Option<(i32, i32)>,
    sea_level: i32,
    grid: &PlotGrid,
) -> Option<Vec3d> {
    if !in_sub_level {
        return None;
    }
    if let Some(placeholder) = global_placeholder_pos {
        return (placeholder.is_finite()
            && !grid.is_internal_plot_position(placeholder.x, placeholder.z))
        .then_some(placeholder);
    }
    let (chunk_x, chunk_z) = last_saved_chunk?;
    let center = BlockPos::new(chunk_x * 16 + 8, sea_level, chunk_z * 16 + 8).center();
    (!grid.is_internal_plot_position(center.x, center.z)).then_some(center)
}

/// Mirrors `SableWaystoneEventHandler.onBuildWaystoneSelectionMenu`.
pub fn filter_and_project_menu_entries(
    entries: &[MenuEntry],
    grid: &PlotGrid,
    snapshots: &WaystonePositionSnapshotStore,
) -> Vec<ProjectedMenuEntry> {
    let mut out = Vec::with_capacity(entries.len());
    for e in entries {
        if !e.is_on_sublevel {
            let center = e.storage_pos.center();
            if grid.is_internal_plot_position(center.x, center.z) {
                continue;
            }
            out.push(ProjectedMenuEntry {
                waystone_uid: e.waystone_uid,
                display_pos: e.storage_pos,
                wrapped_sublevel_delegate: false,
            });
            continue;
        }
        let resolved = e
            .visible_pos
            .filter(|p| p.is_finite() && !grid.is_internal_plot_position(p.x, p.z))
            .or_else(|| {
                snapshots
                    .get(e.waystone_uid)
                    .filter(|p| p.is_finite() && !grid.is_internal_plot_position(p.x, p.z))
            });
        let Some(pos) = resolved else {
            continue;
        };
        let display_pos = pos.containing_block();
        out.push(ProjectedMenuEntry {
            waystone_uid: e.waystone_uid,
            display_pos,
            wrapped_sublevel_delegate: display_pos != e.storage_pos,
        });
    }
    out
}

/// Counts newly activated waystones across players, mirroring `ActivateAllWaystonesCommand`.
pub fn count_new_activations(
    all_waystones: &[u128],
    player_activated: &mut [BTreeSet<u128>],
) -> usize {
    let mut newly = 0usize;
    for set in player_activated.iter_mut() {
        for &uid in all_waystones {
            if set.insert(uid) {
                newly += 1;
            }
        }
    }
    newly
}

/// Binary payload matching upstream `SableTeleportPayload` (`Optional<UUID>`, 3x `f64` BE).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SableTeleportPayloadData {
    pub sub_level_id: Option<u128>,
    pub anchor: Vec3d,
}

impl SableTeleportPayloadData {
    pub fn encode(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(1 + 16 + 24);
        match self.sub_level_id {
            Some(id) => {
                buf.push(1);
                buf.extend_from_slice(&id.to_be_bytes());
            }
            None => buf.push(0),
        }
        buf.extend_from_slice(&self.anchor.x.to_be_bytes());
        buf.extend_from_slice(&self.anchor.y.to_be_bytes());
        buf.extend_from_slice(&self.anchor.z.to_be_bytes());
        buf
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.is_empty() {
            return None;
        }
        let (sub_level_id, offset) = match bytes[0] {
            0 => (None, 1usize),
            1 => {
                if bytes.len() < 1 + 16 + 24 {
                    return None;
                }
                let id_bytes: [u8; 16] = bytes[1..17].try_into().ok()?;
                (Some(u128::from_be_bytes(id_bytes)), 17usize)
            }
            _ => return None,
        };
        if bytes.len() != offset + 24 {
            return None;
        }
        let x = f64::from_be_bytes(bytes[offset..offset + 8].try_into().ok()?);
        let y = f64::from_be_bytes(bytes[offset + 8..offset + 16].try_into().ok()?);
        let z = f64::from_be_bytes(bytes[offset + 16..offset + 24].try_into().ok()?);
        let anchor = Vec3d::new(x, y, z);
        if !anchor.is_finite() {
            return None;
        }
        Some(Self { sub_level_id, anchor })
    }
}

/// Binary payload matching upstream `SubLevelGuardPayload` (VarLong plot coordinate).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubLevelGuardPayloadData {
    pub protected_plot_coordinate: i64,
}

impl SubLevelGuardPayloadData {
    /// Encode as Minecraft VarLong (two's-complement zigzag-free unsigned 7-bit LEB128).
    pub fn encode(&self) -> Vec<u8> {
        let mut value = self.protected_plot_coordinate as u64;
        let mut out = Vec::with_capacity(10);
        loop {
            if (value & !0x7F) == 0 {
                out.push(value as u8);
                break;
            }
            out.push(((value & 0x7F) | 0x80) as u8);
            value >>= 7;
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let mut value = 0u64;
        let mut shift = 0u32;
        for (idx, &b) in bytes.iter().enumerate() {
            if idx >= 10 {
                return None;
            }
            if shift == 63 && (b & !0x01) != 0 {
                return None;
            }
            value |= ((b & 0x7F) as u64) << shift;
            if (b & 0x80) == 0 {
                if idx + 1 != bytes.len() {
                    return None;
                }
                return Some(Self {
                    protected_plot_coordinate: value as i64,
                });
            }
            shift += 7;
        }
        None
    }
}
