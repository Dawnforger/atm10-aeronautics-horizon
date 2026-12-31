//! Thin Horizon host helpers for Lumen Lance.

use mod_api::*;
use std::sync::{Mutex, MutexGuard, PoisonError};

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn dim_id(dim: LevelDimension) -> String {
    String::from(&dim.key())
}

pub fn dim_key_str(host: &dyn Host, key: DimensionKey) -> String {
    if key == DimensionKey::OVERWORLD {
        return "minecraft:overworld".to_owned();
    }
    if key == DimensionKey::NETHER {
        return "minecraft:the_nether".to_owned();
    }
    if key == DimensionKey::END {
        return "minecraft:the_end".to_owned();
    }
    key.id(host).unwrap_or_else(|| "minecraft:overworld".to_owned())
}

pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

pub fn block_id_at(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    let key = level.block(host, pos)?;
    let bs = host.block_states();
    let name = bs.name(key).ok()?;
    Some(name.to_owned())
}

pub fn block_id_from_state(host: &dyn LevelHost, state: BlockState) -> String {
    let bs = host.block_states();
    bs.name(state.block())
        .map(str::to_owned)
        .unwrap_or_default()
}

pub fn prop_from_server(host: &dyn ServerHost, state: BlockState, name: &str) -> Option<String> {
    let bs = host.block_states();
    state.property(&bs, name).ok().flatten().map(str::to_owned)
}

pub fn prop_from_level(host: &dyn LevelHost, state: BlockState, name: &str) -> Option<String> {
    let bs = host.block_states();
    state.property(&bs, name).ok().flatten().map(str::to_owned)
}

pub fn set_block(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], name: &str) -> bool {
    let Some(state) = host.block_state_id(name) else {
        return false;
    };
    level
        .set_block(
            host,
            pos,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        )
        .unwrap_or(false)
}
