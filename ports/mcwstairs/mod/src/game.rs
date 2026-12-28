//! Thin helpers bridging `mcwstairs` pure rules and Horizon host traits.

use crate::rules::{BalconySides, Facing};
use mod_api::*;

/// Read the `[x, y, z]` coordinates one block behind `pos` opposite `face`.
pub fn neighbor_behind(pos: BlockPos, face: Direction) -> [i32; 3] {
    let (x, y, z) = (pos.x, pos.y, pos.z);
    match face {
        Direction::Down => [x, y + 1, z],
        Direction::Up => [x, y - 1, z],
        Direction::North => [x, y, z + 1],
        Direction::South => [x, y, z - 1],
        Direction::West => [x + 1, y, z],
        Direction::East => [x - 1, y, z],
    }
}

/// Read a single block state property string via `LevelHost`.
pub fn level_prop<'a>(level: &'a dyn LevelHost, state: BlockState, key: &str) -> Option<&'a str> {
    level.state_property(state, key)
}

/// Read a single block state property string via `Host::block_state_nbt`.
pub fn host_prop(host: &dyn Host, state: BlockState, key: &str) -> Option<String> {
    let nbt = host.block_state_nbt(state)?;
    let Tag::Compound(props) = nbt.get(&"Properties".into())? else {
        return None;
    };
    match props.get(&key.into())? {
        Tag::String(s) => Some(s.to_string_lossy()),
        _ => None,
    }
}

/// Read the enabled sides of a `BalconyRailing` block state via `LevelHost`.
pub fn read_balcony_sides_level(level: &dyn LevelHost, state: BlockState) -> BalconySides {
    let flag = |key| level_prop(level, state, key) == Some("true");
    BalconySides {
        east: flag("east"),
        west: flag("west"),
        north: flag("north"),
        south: flag("south"),
    }
}

/// Read the enabled sides of a `BalconyRailing` block state via `Host`.
pub fn read_balcony_sides_host(host: &dyn Host, state: BlockState) -> BalconySides {
    let flag = |key| host_prop(host, state, key).as_deref() == Some("true");
    BalconySides {
        east: flag("east"),
        west: flag("west"),
        north: flag("north"),
        south: flag("south"),
    }
}

/// Consume one item from a player's `hand` unless they are in creative mode.
pub fn consume_one(host: &mut dyn ServerHost, player: u128, hand: Hand) -> bool {
    let Some(p) = host.player(player) else { return false };
    if p.is_creative(host) == Some(true) {
        return true;
    }
    let Some(living) = host.living(p.entity()) else { return false };
    let Some(held) = living.hand_item(host, hand) else { return false };
    let left = held.shrink(1);
    living.set_hand_item(host, hand, left).is_ok_and(|changed| changed)
}

/// Resolve the player's horizontal facing from their entity yaw.
pub fn player_facing(host: &dyn ServerHost, player: u128) -> Option<Facing> {
    let p = host.player(player)?;
    let [yaw, _pitch] = p.entity().rotation(host)?;
    Some(Facing::from_yaw(yaw))
}

/// Update one property on the block at `pos` inside `dimension` (falls back to `ServerHost::set_block_property`).
pub fn set_property(
    host: &mut dyn ServerHost,
    dimension: LevelDimension,
    pos: [i32; 3],
    key: &str,
    value: &str,
) -> bool {
    let dim_id = dimension.key().id();
    if let Some(level) = host.level(dim_id)
        && let Some(cur) = level.block_state(host, pos)
        && let Some(next) = host.block_state_nbt(cur).and_then(|mut nbt| {
            let entry = nbt
                .entry("Properties".into())
                .or_insert_with(|| Tag::Compound(Compound::new()));
            if let Tag::Compound(props) = entry {
                props.insert(key.into(), Tag::String(value.into()));
            }
            host.block_state_from_nbt(&nbt)
        })
    {
        return level
            .set_block(
                host,
                pos,
                next,
                BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
            )
            .unwrap_or(false);
    }
    host.set_block_property(pos, key, value)
}
