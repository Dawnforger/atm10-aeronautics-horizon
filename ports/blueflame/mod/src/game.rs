//! Thin Horizon host glue bridging `rules.rs` and Horizon 26.4.1 traits.

use crate::rules;
use mod_api::*;
use std::sync::{Mutex, MutexGuard};

fn encode_blue_flame(is_on_fire: &bool) -> Result<Compound, AttachmentError> {
    let mut c = Compound::new();
    c.insert(
        rules::NBT_IS_ON_FIRE_KEY.into(),
        Tag::Byte(i8::from(*is_on_fire)),
    );
    Ok(c)
}

fn decode_blue_flame(c: &Compound) -> Result<bool, AttachmentError> {
    match c.get(&rules::NBT_IS_ON_FIRE_KEY.into()) {
        Some(Tag::Byte(b)) => Ok(*b != 0),
        None => Ok(false),
        Some(_) => Err(AttachmentError::Decode),
    }
}

/// Serializable entity/player attachment matching upstream `BlueFlame.BLUE_FLAME_HANDLER`.
///
/// Uses `sync: false` because this port syncs via the optional `blueflame:fire_packet` channel
/// (matching upstream `BlueFlame.payloadHandler`), avoiding duplicate network traffic.
/// `copy_on_death` is `false` to match upstream's `AttachmentType.serializable(...).build()`.
pub const BLUE_FLAME_ATTACHMENT: AttachmentType<bool> = AttachmentType {
    namespace: rules::MOD_ID,
    name: rules::ATTACHMENT_NAME,
    default: || false,
    codec: Some(AttachmentCodec {
        encode: encode_blue_flame,
        decode: decode_blue_flame,
    }),
    copy_on_death: false,
    sync: false,
};

/// Lock helper that recovers from poisoned mutexes so a panic never cascades.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Resolve the Horizon attachment [`Holder`] for `entity_id`.
///
/// Players are keyed by `Holder::Player(uuid)` so data persists in player saves;
/// all other entities are keyed by `Holder::Entity(entity_id)`.
pub fn entity_holder(host: &mut dyn ServerHost, entity_id: u32) -> Holder {
    if let Some(player) = host
        .players()
        .server_players()
        .into_iter()
        .find(|p| p.entity().id() == entity_id)
    {
        return Holder::Player(player.uuid());
    }
    Holder::Entity(entity_id)
}

/// Persist an entity's blue-flame flag to its serializable Horizon attachment.
///
/// Silently skips unsupported, temporarily busy, read-only, or already-missing holders;
/// those entities still work in memory for their loaded lifetime.
pub fn persist_blue_flame(host: &mut dyn ServerHost, entity_id: u32, is_on_fire: bool) {
    let holder = entity_holder(host, entity_id);
    persist_holder_blue_flame(host, holder, is_on_fire);
}

/// Persist a blue-flame flag directly to a known [`Holder`].
pub fn persist_holder_blue_flame(host: &mut dyn ServerHost, holder: Holder, is_on_fire: bool) {
    if is_on_fire {
        let _ = BLUE_FLAME_ATTACHMENT.set(host.attachments(), holder, true);
    } else {
        let _ = BLUE_FLAME_ATTACHMENT.remove(host.attachments(), holder);
    }
}

/// Read an entity's persisted blue-flame flag from its Horizon attachment.
pub fn load_blue_flame(host: &mut dyn ServerHost, entity_id: u32) -> bool {
    let holder = entity_holder(host, entity_id);
    load_holder_blue_flame(host, holder)
}

/// Read a persisted blue-flame flag directly from a known [`Holder`].
pub fn load_holder_blue_flame(host: &mut dyn ServerHost, holder: Holder) -> bool {
    matches!(
        BLUE_FLAME_ATTACHMENT.get_existing(host.attachments(), holder),
        Ok(Some(true))
    )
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

/// Send a single `FirePacket` directly to one player.
pub fn send_packet_to_player(
    host: &mut dyn ServerHost,
    player_uuid: u128,
    packet: rules::FirePacket,
) {
    let Some(player) = host.player(player_uuid) else {
        return;
    };
    let channel = PayloadId(rules::FIRE_PACKET_CHANNEL.to_string());
    let bytes = PayloadBytes(packet.encode());
    let _ = host.send_payload_to_players(&[player], &channel, bytes);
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
