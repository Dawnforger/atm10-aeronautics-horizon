//! Thin helpers bridging `rules` and Horizon host traits.

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use mod_api::*;

use crate::rules::{
    self, SubLevelGuardPayloadData, Vec3d, WaystonePositionSnapshotStore, MOD_ID,
    SABLE_TELEPORT_PAYLOAD_ID, SNAPSHOT_FILE_NAME, SUBLEVEL_GUARD_PAYLOAD_ID,
};

/// Payload channel id for `SableTeleportPayload`.
pub fn sable_teleport_channel() -> PayloadId {
    PayloadId(SABLE_TELEPORT_PAYLOAD_ID.into())
}

/// Payload channel id for `SubLevelGuardPayload`.
pub fn sublevel_guard_channel() -> PayloadId {
    PayloadId(SUBLEVEL_GUARD_PAYLOAD_ID.into())
}

/// Current wall-clock timestamp in milliseconds (used on host side; `rules` stays clock-pure).
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Resolve the world-local snapshot storage path (`<world>/waystonessable/waystonessable_position_snapshots.txt`).
pub fn snapshot_path(host: &dyn ServerHost) -> Option<PathBuf> {
    Some(host.world_dir()?.join(MOD_ID).join(SNAPSHOT_FILE_NAME))
}

/// Load snapshots from disk if present; returns an empty store when unavailable.
pub fn load_snapshots(host: &dyn ServerHost) -> WaystonePositionSnapshotStore {
    let Some(path) = snapshot_path(host) else {
        return WaystonePositionSnapshotStore::new();
    };
    fs::read_to_string(path)
        .map(|raw| WaystonePositionSnapshotStore::decode(&raw))
        .unwrap_or_default()
}

/// Flush dirty snapshots to disk atomically (temp file + rename).
pub fn save_snapshots(host: &dyn ServerHost, store: &mut WaystonePositionSnapshotStore) -> bool {
    if !store.is_dirty() {
        return false;
    }
    let Some(path) = snapshot_path(host) else {
        return false;
    };
    if let Some(parent) = path.parent() {
        if fs::create_dir_all(parent).is_err() {
            return false;
        }
    }
    let tmp = path.with_extension("txt.tmp");
    let data = store.encode();
    if fs::write(&tmp, data).is_err() {
        return false;
    }
    if fs::rename(&tmp, &path).is_err() {
        let _ = fs::remove_file(&tmp);
        return false;
    }
    store.mark_clean();
    true
}

/// Send `SubLevelGuardPayload` to a single online player.
pub fn send_sublevel_guard(host: &mut dyn ServerHost, player: PlayerRef, plot_coord: i64) {
    let payload = SubLevelGuardPayloadData {
        protected_plot_coordinate: plot_coord,
    };
    let bytes = PayloadBytes(payload.encode());
    let _ = player.send_payload(host, &sublevel_guard_channel(), bytes);
}

/// Arm the server-side guard entry for `player_uuid`, prune expired entries,
/// and dispatch `SubLevelGuardPayload` if online.
pub fn arm_player_guard(
    guards: &std::sync::Mutex<std::collections::BTreeMap<u128, rules::ClientTeleportGuard>>,
    host: &mut dyn ServerHost,
    player_uuid: u128,
    plot_coord: i64,
    duration_ms: u64,
) {
    let now = now_ms();
    if let Ok(mut map) = guards.lock() {
        map.retain(|_, g| g.should_ignore_stop(now));
        map.entry(player_uuid).or_default().protect(now, duration_ms);
    }
    if let Some(player) = host.player(player_uuid) {
        send_sublevel_guard(host, player, plot_coord);
    }
}

/// Resolve the protected plot coordinate for a world-space position against the configured grid.
pub fn plot_coord_for_pos(grid: &std::sync::Mutex<rules::PlotGrid>, pos: [f64; 3]) -> i64 {
    grid.lock()
        .map(|g| g.get_plot_coordinate_at(Vec3d::new(pos[0], pos[1], pos[2]), false))
        .unwrap_or(rules::INVALID_PLOT_COORDINATE)
}

/// Convert a string key to a deterministic UUID: parses canonical UUID if valid,
/// otherwise derives a stable 128-bit FNV-like hash key so commands stay ergonomic.
pub fn parse_or_derive_uid(raw: &str) -> u128 {
    if let Some(uid) = rules::parse_uuid(raw) {
        return uid;
    }
    let mut hi: u64 = 0xcbf2_9ce4_8422_2325;
    let mut lo: u64 = 0x8422_2325_cbf2_9ce4;
    for b in raw.bytes() {
        hi ^= u64::from(b);
        hi = hi.wrapping_mul(0x0000_0100_0000_01b3);
        lo = lo.wrapping_add(u64::from(b)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }
    (u128::from(hi) << 64) | u128::from(lo)
}

/// Helper to extract a distance threshold check for teleport guard firing.
pub fn should_send_guard_for_jump(from: [f64; 3], to: [f64; 3]) -> bool {
    let a = Vec3d::new(from[0], from[1], from[2]);
    let b = Vec3d::new(to[0], to[1], to[2]);
    a.is_finite() && b.is_finite() && a.distance_to(b) >= 16.0
}
