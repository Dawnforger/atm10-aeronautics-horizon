//! Thin helpers bridging `arseng::rules` and Horizon host traits.

use crate::rules::{self, COMP_CELL_AMOUNT, COMP_CELL_ENERGY_CARDS, COMP_CELL_VOID, SourceCell};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// Lock a mutex, recovering cleanly from poison.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Cached registry names read once per process.
struct Names {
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

/// An opaque NBT-backed data component stored on an `ItemStack`.
pub struct NbtComponent(pub &'static str);

impl Component for NbtComponent {
    type Value = Tag;

    fn id(&self) -> &str {
        self.0
    }

    fn decode(&self, value: &Tag) -> Option<Tag> {
        Some(value.clone())
    }

    fn encode(&self, value: Tag) -> Tag {
        value
    }
}

/// Send a plain literal chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Resolve an item stack's namespaced id.
pub fn item_id(host: &dyn Host, stack: &ItemStack) -> &'static str {
    names(host).items.get(&stack.item()).copied().unwrap_or("")
}

/// Build a plain `ItemStack` from a namespaced item ID.
pub fn stack(host: &dyn Host, id: &str, count: u32) -> Option<ItemStack> {
    let key = names(host).item_keys.get(id).copied()?;
    ItemStack::new(key, count)
}

/// A player as a living entity.
pub fn living(host: &dyn Host, player: u128) -> Option<LivingRef> {
    let entity = host.player(player)?.entity();
    host.living(entity)
}

/// Insert `stack` into `player`'s inventory using `ENTITY_ITEMS`. Returns leftover if any.
pub fn give(host: &mut dyn ServerHost, player: u128, stack: ItemStack) -> Option<ItemStack> {
    let Some(entity) = host.player(player).map(PlayerRef::entity) else {
        return Some(stack);
    };
    let Some(items) = entity.capability(host, &ENTITY_ITEMS, ()) else {
        return Some(stack);
    };
    let resource = ItemResource::of(&stack);
    let count = stack.count();
    let went = host
        .transaction(|host, tx| Ok::<u32, ()>(items.insert_any(host, tx, &resource, count)))
        .unwrap_or(0);
    resource.to_stack(count.saturating_sub(went))
}

/// Read the `SourceCell` state persisted in `stack`'s data components.
pub fn read_cell(host: &dyn Host, stack: &ItemStack) -> Option<SourceCell> {
    let id = item_id(host, stack);
    read_cell_with_id(id, stack)
}

/// Read the `SourceCell` state when the item ID is already known (e.g. unit tests without full registry cache).
pub fn read_cell_with_id(id: &str, stack: &ItemStack) -> Option<SourceCell> {
    let amount = match stack.get(&NbtComponent(COMP_CELL_AMOUNT)) {
        Some(Tag::Long(v)) => v,
        Some(Tag::Int(v)) => i64::from(v),
        _ => 0,
    };
    let has_void_card = matches!(stack.get(&NbtComponent(COMP_CELL_VOID)), Some(Tag::Byte(1)));
    let energy_cards = match stack.get(&NbtComponent(COMP_CELL_ENERGY_CARDS)) {
        Some(Tag::Int(v)) if v > 0 => v as u32,
        Some(Tag::Byte(v)) if v > 0 => v as u32,
        _ => 0,
    };
    SourceCell::from_item_id(id, amount, has_void_card, energy_cards)
}

/// Persist a `SourceCell`'s state into `stack`'s data components.
pub fn write_cell(stack: &mut ItemStack, cell: &SourceCell) {
    if cell.amount > 0 {
        let _ = stack.set(&NbtComponent(COMP_CELL_AMOUNT), Tag::Long(cell.amount));
    } else {
        stack.remove(&NbtComponent(COMP_CELL_AMOUNT));
    }
    if cell.has_void_card {
        let _ = stack.set(&NbtComponent(COMP_CELL_VOID), Tag::Byte(1));
    } else {
        stack.remove(&NbtComponent(COMP_CELL_VOID));
    }
    if cell.energy_cards > 0 {
        let _ = stack.set(
            &NbtComponent(COMP_CELL_ENERGY_CARDS),
            Tag::Int(cell.energy_cards as i32),
        );
    } else {
        stack.remove(&NbtComponent(COMP_CELL_ENERGY_CARDS));
    }
}

/// Convert player yaw (degrees) to horizontal facing opposite the player look direction,
/// matching `MESourceJarBlock.getStateForPlacement`.
pub fn facing_from_yaw(yaw: f32) -> rules::Facing {
    let idx = ((yaw / 90.0 + 0.5).floor() as i32).rem_euclid(4);
    match idx {
        0 => rules::Facing::North, // looking south -> jar faces north (toward player)
        1 => rules::Facing::East,  // looking west  -> jar faces east
        2 => rules::Facing::South, // looking north -> jar faces south
        _ => rules::Facing::West,  // looking east  -> jar faces west
    }
}
