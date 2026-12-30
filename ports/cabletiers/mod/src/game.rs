//! Thin helpers bridging pure `rules` and Horizon 26.4.1 host traits.

use crate::rules;
use mod_api::*;
use std::collections::{BTreeSet, HashMap};
use std::sync::{Mutex, MutexGuard};

/// Lock a mutex without propagating poison panics across mod hooks.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Convert a [`rules::Direction`] into Horizon's [`Direction`].
pub fn to_horizon_dir(dir: rules::Direction) -> Direction {
    match dir {
        rules::Direction::North => Direction::North,
        rules::Direction::South => Direction::South,
        rules::Direction::East => Direction::East,
        rules::Direction::West => Direction::West,
        rules::Direction::Up => Direction::Up,
        rules::Direction::Down => Direction::Down,
    }
}

/// Resolve a dimension ID string into a live [`LevelRef`].
pub fn level_for_dimension(host: &dyn ServerHost, dim: &str) -> Option<LevelRef> {
    host.level(dim)
}

/// Set a block state by id at `pos`.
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

/// Set a Cable Tiers block with its declared `active` / `direction` properties when present.
pub fn set_cable_block(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    node: &rules::NodeState,
) -> bool {
    let base = node.block_id();
    let mut props = Vec::new();
    if node.cable_type.has_active_property() {
        props.push(format!("active={}", node.active));
    }
    if node.cable_type.has_direction_property() {
        props.push(format!("direction={}", node.facing.as_str()));
    }
    if !props.is_empty() {
        let with_props = format!("{base}[{}]", props.join(","));
        if set_block(host, level, pos, &with_props) {
            return true;
        }
    }
    set_block(host, level, pos, &base)
}

/// Parse the base block ID (stripping `[prop=val,...]`) from a block state string.
pub fn base_block_id(state_str: &str) -> &str {
    state_str.split('[').next().unwrap_or(state_str)
}

/// Extract a named property value from a block state string like `cabletiers:foo[active=true,direction=east]`.
pub fn state_property<'a>(state_str: &'a str, key: &str) -> Option<&'a str> {
    let inner = state_str.split_once('[')?.1.strip_suffix(']')?;
    for pair in inner.split(',') {
        let (k, v) = pair.split_once('=')?;
        if k == key {
            return Some(v);
        }
    }
    None
}

/// Build a lookup map from `ItemKey` to string ID once per tick to avoid O(N_items) scans per slot.
pub fn build_item_id_map(host: &dyn ServerHost) -> HashMap<ItemKey, String> {
    let mut map = HashMap::new();
    for id in host.item_ids() {
        if let Some(key) = host.item_key(&id) {
            map.insert(key, id.to_string());
        }
    }
    map
}

/// Read an item key's string registry ID via `host.item_ids()` / `host.item_key()`.
pub fn item_key_id(host: &dyn ServerHost, key: ItemKey) -> Option<String> {
    host.item_ids()
        .into_iter()
        .find(|id| host.item_key(id) == Some(key))
        .map(|id| id.to_string())
}

/// Read an item stack's string registry ID.
pub fn stack_item_id(host: &dyn ServerHost, stack: &ItemStack) -> Option<String> {
    item_key_id(host, stack.item())
}

/// Move up to `max_items` matching items atomically between two block item handlers.
///
/// Uses Horizon 26.4.1's `level.capability(host, &ITEMS, ...)` + `host.transaction` API so any
/// partial/failed move returns leftovers or rolls back cleanly. Returns the number of items transferred.
#[allow(clippy::too_many_arguments)]
pub fn transfer_items(
    host: &mut dyn ServerHost,
    level: LevelRef,
    item_ids: &HashMap<ItemKey, String>,
    src_pos: [i32; 3],
    src_side: Option<Direction>,
    dst_pos: [i32; 3],
    dst_side: Option<Direction>,
    max_items: u64,
    filter: &rules::AdvancedFilter,
    scheduling: rules::SchedulingMode,
    cursor: &mut usize,
    seed: &mut u64,
) -> u64 {
    if max_items == 0 {
        return 0;
    }
    let Some(src) = level.capability(host, &ITEMS, src_pos, src_side) else {
        return 0;
    };
    let Some(dst) = level.capability(host, &ITEMS, dst_pos, dst_side) else {
        return 0;
    };
    let src_slots = src.size(host);
    if src_slots == 0 {
        return 0;
    }

    // Collect non-empty source slots that pass the node's AdvancedFilter.
    let mut candidates: Vec<(usize, ItemResource, u32)> = Vec::new();
    let empty_tags = BTreeSet::new();
    for slot in 0..src_slots {
        let Some(resource) = src.resource(host, slot) else {
            continue;
        };
        let available = src.amount(host, slot);
        if available == 0 {
            continue;
        }
        let Some(item_id) = item_ids.get(&resource.item()) else {
            continue;
        };
        if !filter.matches(item_id, &empty_tags) {
            continue;
        }
        candidates.push((slot, resource, available));
    }
    if candidates.is_empty() {
        return 0;
    }

    let mut remaining = max_items;
    let mut moved_total = 0u64;
    let start_idx = filter
        .pick_index(candidates.len(), scheduling, cursor, seed)
        .unwrap_or(0);

    let res: Result<u64, ()> = host.transaction(|host, tx| {
        for offset in 0..candidates.len() {
            if remaining == 0 {
                break;
            }
            let (slot, ref resource, available) = candidates[(start_idx + offset) % candidates.len()];
            let want = remaining.min(available as u64).min(u32::MAX as u64) as u32;
            if want == 0 {
                continue;
            }
            let got = src.extract(host, tx, slot, resource, want);
            if got == 0 {
                continue;
            }
            let inserted = dst.insert_any(host, tx, resource, got);
            if inserted < got {
                let leftover = got - inserted;
                let returned = src.insert(host, tx, slot, resource, leftover);
                if returned < leftover {
                    // Roll back so items are never voided when destination is full.
                    return Err(());
                }
            }
            remaining -= inserted as u64;
            moved_total += inserted as u64;
            if inserted < got {
                break;
            }
        }
        Ok(moved_total)
    });

    res.unwrap_or(0)
}
