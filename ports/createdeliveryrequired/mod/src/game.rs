//! Thin helpers bridging pure domain rules and Horizon host traits.

use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Cached registry id <-> key mapping (keys stay stable for a session).
pub struct Names {
    items: HashMap<ItemKey, &'static str>,
    item_keys: HashMap<&'static str, ItemKey>,
}

static NAMES: OnceLock<Names> = OnceLock::new();

fn names(host: &dyn Host) -> &'static Names {
    NAMES.get_or_init(|| {
        let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
        let items: HashMap<ItemKey, &'static str> = host
            .item_keys()
            .into_iter()
            .map(|k| (k, leak(k.id(host))))
            .collect();
        let item_keys = items.iter().map(|(k, n)| (*n, *k)).collect();
        Names { items, item_keys }
    })
}

/// Item registry id (`namespace:path`), or `""` if unknown.
pub fn item_name(host: &dyn Host, item: ItemKey) -> &'static str {
    names(host).items.get(&item).copied().unwrap_or("")
}

/// Item registry id for a stack.
pub fn stack_id(host: &dyn Host, stack: &ItemStack) -> &'static str {
    item_name(host, stack.item())
}

/// Look up an `ItemKey` by id string.
pub fn item_key(host: &dyn Host, id: &str) -> Option<ItemKey> {
    names(host).item_keys.get(id).copied()
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Read the string form of a `<name:id>` or `<name:word>` command argument.
pub fn arg_str(cmd: &CommandInvocation, name: &str) -> Option<String> {
    match cmd.argument(name)? {
        CommandArgumentValue::Id(id) => Some(id.to_string()),
        CommandArgumentValue::String(s) => Some(s.clone()),
        _ => None,
    }
}

/// Read an integer command argument.
pub fn arg_int(cmd: &CommandInvocation, name: &str) -> Option<i32> {
    match cmd.argument(name)? {
        CommandArgumentValue::Integer(v) => Some(*v),
        _ => None,
    }
}

/// Read a player command argument.
pub fn arg_player(cmd: &CommandInvocation, name: &str) -> Option<PlayerRef> {
    match cmd.argument(name)? {
        CommandArgumentValue::Player(p) => Some(*p),
        _ => None,
    }
}

/// Extract the acting player's UUID from a `CommandSource`, if run by a player.
pub fn source_player_uuid(source: &CommandSource) -> Option<u128> {
    match source {
        CommandSource::Player { player, .. } => Some(player.uuid()),
        _ => None,
    }
}

/// Check if a `CommandSource` has operator permission (level >= 2).
pub fn source_is_admin(source: &CommandSource) -> bool {
    match source {
        CommandSource::Console { permission } => *permission >= PermissionLevel::Gamemasters,
        CommandSource::Player { permission, .. } => *permission >= PermissionLevel::Gamemasters,
        _ => false,
    }
}

/// Try to consume up to `max_take` matching items from `player`'s inventory.
/// Returns the actual number of items consumed.
pub fn take_player_items(host: &mut dyn ServerHost, player: u128, item_id: &str, max_take: i32) -> i32 {
    if max_take <= 0 {
        return 0;
    }
    let Some(target_key) = item_key(host, item_id) else {
        return 0;
    };
    let Some(entity) = host.player(player).map(PlayerRef::entity) else {
        return 0;
    };
    let Some(items) = entity.capability(host, &ENTITY_ITEMS, ()) else {
        return 0;
    };
    let Some(resource) = ItemStack::new(target_key, 1).map(|s| ItemResource::of(&s)) else {
        return 0;
    };
    let want = max_take as u32;
    let took = host
        .transaction(|host, tx| {
            let mut remaining = want;
            let slots = items.size(host);
            for slot in 0..slots {
                if remaining == 0 {
                    break;
                }
                if let Some(res) = items.resource(host, slot) {
                    if res == resource {
                        let got = items.extract(host, tx, slot, &res, remaining);
                        remaining = remaining.saturating_sub(got);
                    }
                }
            }
            Ok::<u32, ()>(want - remaining)
        })
        .unwrap_or(0);
    took as i32
}

/// Give `count` of `item_id` to `player`. Returns count inserted.
pub fn give_player_items(host: &mut dyn ServerHost, player: u128, item_id: &str, count: i32) -> i32 {
    if count <= 0 {
        return 0;
    }
    let Some(key) = item_key(host, item_id) else {
        return 0;
    };
    let Some(stack) = ItemStack::new(key, count as u32) else {
        return 0;
    };
    let Some(entity) = host.player(player).map(PlayerRef::entity) else {
        return 0;
    };
    let Some(items) = entity.capability(host, &ENTITY_ITEMS, ()) else {
        return 0;
    };
    let resource = ItemResource::of(&stack);
    let want = stack.count();
    let inserted = host
        .transaction(|host, tx| Ok::<u32, ()>(items.insert_any(host, tx, &resource, want)))
        .unwrap_or(0);
    inserted as i32
}

/// Floor float coordinates into a block position.
pub fn block_pos(pos: [f64; 3]) -> [i32; 3] {
    [pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32]
}
