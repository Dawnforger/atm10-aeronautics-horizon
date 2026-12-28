//! Thin Horizon host glue bridging `rules.rs` and Horizon 26.4.1 traits.

use crate::rules;
use mod_api::*;
use std::sync::{Mutex, MutexGuard};

/// Lock helper that recovers from poisoned mutexes so a panic never cascades.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Check whether `fluid_id` qualifies as a soul-flame source via the merged tag or built-in defaults.
pub fn is_soul_flame_fluid(host: &dyn Host, fluid_id: &str) -> bool {
    let in_tag = host
        .fluid_in_tag(fluid_id, rules::SOUL_FLAME_SOURCE_TAG)
        .unwrap_or(false);
    rules::is_soul_flame_fluid(fluid_id, in_tag)
}

/// Check whether `entity` overlaps a soul-flame source fluid using `AABB.deflate(0.001)`.
pub fn entity_in_soul_flame_fluid(host: &dyn Host, level: LevelRef, entity: EntityRef) -> bool {
    let Some([min, max]) = entity.bounding_box(host) else {
        return false;
    };
    for pos in rules::deflated_aabb_blocks(min, max, rules::AABB_DEFLATE) {
        let Some(fluid_state) = level.fluid_state(host, pos) else {
            continue;
        };
        if fluid_state.is_empty() {
            continue;
        }
        let fluid_id = fluid_state.fluid.id(host);
        if is_soul_flame_fluid(host, &fluid_id) {
            return true;
        }
    }
    false
}

/// Check whether `entity` overlaps a `minecraft:soul_fire` block.
pub fn entity_in_soul_fire(host: &dyn Host, level: LevelRef, entity: EntityRef) -> bool {
    let Some([min, max]) = entity.bounding_box(host) else {
        return false;
    };
    for pos in rules::deflated_aabb_blocks(min, max, rules::AABB_DEFLATE) {
        let Some(block_key) = level.block(host, pos) else {
            continue;
        };
        if rules::is_soul_fire_block(&block_key.id(host)) {
            return true;
        }
    }
    false
}

/// Flush pending `FirePacket`s to all connected players on the negotiated optional channel.
pub fn sync_pending(host: &mut dyn ServerHost, packets: Vec<rules::FirePacket>) {
    if packets.is_empty() {
        return;
    }
    let players = host.players().server_players();
    if players.is_empty() {
        return;
    }
    let channel = PayloadId(rules::FIRE_PACKET_CHANNEL.to_string());
    for pkt in packets {
        let bytes = PayloadBytes(pkt.encode());
        let _ = host.send_payload_to_players(&players, &channel, bytes);
    }
}
