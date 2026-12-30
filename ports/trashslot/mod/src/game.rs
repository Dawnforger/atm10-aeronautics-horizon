//! Thin helpers bridging pure TrashSlot rules and Horizon host traits.

use crate::rules::{self, ContentMessage, IconRect, ItemSnapshot};
use mod_api::*;

/// Show a brief action-bar status message to a player.
pub fn action_bar(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.action_bar(host, Text::literal(text.into()));
    }
}

/// Check if `item` belongs to the `#trashslot:cannot_delete` item tag.
pub fn is_in_cannot_delete_tag(host: &dyn Host, item: ItemKey) -> bool {
    let Some(tag_id) = Identifier::parse_namespaced(rules::TAG_CANNOT_DELETE) else {
        return false;
    };
    let tags = host.tags();
    let Some(key) = tags.key(&tag_id) else {
        return false;
    };
    tags.is_in_tag(item, key).unwrap_or(false)
}

/// Convert a Horizon `ItemStack` into a pure `ItemSnapshot`.
pub fn snapshot_of(host: &dyn Host, stack: &ItemStack) -> Option<ItemSnapshot> {
    let count = stack.count();
    if count == 0 {
        return None;
    }
    let id = stack.item().id(host);
    ItemSnapshot::new(id, count)
}

/// Construct a Horizon `ItemStack` from a pure `ItemSnapshot`.
#[allow(dead_code)]
pub fn item_stack_from_snapshot(host: &dyn Host, snap: &ItemSnapshot) -> Option<ItemStack> {
    let ident = Identifier::parse_namespaced(&snap.id)?;
    let key = host.item_key(&ident)?;
    ItemStack::new(key, snap.count)
}

/// Load the player's persisted trash slot `ItemStack` from `player_persistent_data`,
/// preserving full component patches, damage, enchantments, nested contents, and
/// Horizon provenance IDs (matching upstream `TrashHelper.getTrashItem`).
pub fn load_trash_stack(host: &dyn ServerHost, player: PlayerRef) -> Option<ItemStack> {
    let data = player.persistent_data(host)?;
    let Tag::Compound(entry) = data.get(&rules::PERSISTENT_KEY.into())? else {
        return None;
    };
    if let Some(stack) = ItemStack::from_saved_nbt(host, entry) {
        return Some(stack);
    }
    // Backward-compatible fallback for legacy `{id, count}` entries.
    let id = match entry.get(&"id".into()) {
        Some(Tag::String(s)) => s.to_string_lossy(),
        _ => return None,
    };
    let count = match entry.get(&"count".into()) {
        Some(Tag::Int(n)) if *n > 0 => *n as u32,
        Some(Tag::Short(n)) if *n > 0 => *n as u32,
        Some(Tag::Byte(n)) if *n > 0 => *n as u32,
        _ => return None,
    };
    let snap = ItemSnapshot::new(id, count)?;
    item_stack_from_snapshot(host, &snap)
}

/// Load the player's persisted trash slot item summary from `player_persistent_data`.
pub fn load_trash_item(host: &dyn ServerHost, player: PlayerRef) -> Option<ItemSnapshot> {
    let stack = load_trash_stack(host, player)?;
    snapshot_of(host, &stack)
}

/// Save (or clear) the player's trash slot `ItemStack` in `player_persistent_data`,
/// preserving full component patches and Horizon provenance IDs (matching upstream
/// `TrashHelper.setTrashItem`).
pub fn save_trash_stack(host: &mut dyn ServerHost, player: PlayerRef, stack: Option<&ItemStack>) {
    let mut data = player.persistent_data(host).unwrap_or_default();
    let k_root = rules::PERSISTENT_KEY.into();
    match stack {
        Some(st) if st.count() > 0 => {
            if let Some(entry) = st.to_saved_nbt(host) {
                data.insert(k_root, Tag::Compound(entry));
            } else {
                let mut entry = Compound::new();
                let id = st.item().id(host);
                entry.insert("id".into(), Tag::String(id.as_str().into()));
                entry.insert("count".into(), Tag::Int(st.count().min(i32::MAX as u32) as i32));
                data.insert(k_root, Tag::Compound(entry));
            }
        }
        _ => {
            data.remove(&k_root);
        }
    }
    let _ = player.set_persistent_data(host, data);
}

/// Send the current trash slot contents to a player's client via raw payload.
pub fn sync_trash_item(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    item: Option<ItemSnapshot>,
) {
    let msg = ContentMessage { item };
    let Ok(bytes) = msg.encode() else {
        return;
    };
    let channel = PayloadId(rules::PAYLOAD_CONTENT.to_owned());
    let _ = player.send_payload(host, &channel, PayloadBytes(bytes));
}

/// Extract up to `amount` items from a menu slot in an atomic transaction.
pub fn extract_menu_slot(
    host: &mut dyn ServerHost,
    menu: MenuRef,
    slot: usize,
    stack: &ItemStack,
    amount: u32,
) -> u32 {
    if amount == 0 {
        return 0;
    }
    let place = ItemPlace::MenuSlot { menu, slot };
    let resource = ItemResource::of(stack);
    host.transaction::<u32, ()>(|host, tx| {
        let taken = place.extract(host, tx, &resource, amount);
        if taken == amount {
            Ok(taken)
        } else {
            Err(())
        }
    })
    .unwrap_or(0)
}

/// Map a player inventory index (0..36 main/hotbar, 36..40 armor, 40 offhand)
/// to Horizon's `ItemPlace::PlayerSlot` slot numbering.
pub fn player_slot_place(player_uuid: u128, inv_index: i32) -> Option<ItemPlace> {
    let slot = match inv_index {
        0..=35 => inv_index,
        36..=39 => 100 + (inv_index - 36),
        40 => -106,
        _ => return None,
    };
    Some(ItemPlace::PlayerSlot {
        player: player_uuid,
        slot,
    })
}

/// Extract an entire stack from a player's inventory slot atomically.
pub fn extract_player_slot(
    host: &mut dyn ServerHost,
    player_uuid: u128,
    inv_index: i32,
    stack: &ItemStack,
) -> bool {
    let Some(place) = player_slot_place(player_uuid, inv_index) else {
        return false;
    };
    let resource = ItemResource::of(stack);
    let count = stack.count();
    host.transaction::<(), ()>(|host, tx| {
        let taken = place.extract(host, tx, &resource, count);
        if taken == count {
            Ok(())
        } else {
            Err(())
        }
    })
    .is_ok()
}

/// Draw a slice of clean-room procedural icon rectangles anchored at `(ox, oy)`.
pub fn draw_icon_rects(draw: &mut dyn DrawContext, ox: f32, oy: f32, rects: &[IconRect]) {
    for r in rects {
        draw.fill([ox + r.x, oy + r.y, r.w, r.h], r.argb);
    }
}

/// Read the player's current screen panel and menu info if a supported screen is open.
pub fn read_bool_setting(host: &dyn ClientHost, key: &str, default: bool) -> bool {
    host.setting_bool(key).unwrap_or(default)
}

/// Look up the player's configured binding for one of TrashSlot's key mappings.
pub fn keybind_for(host: &dyn ClientHost, id: &str, fallback: &str) -> (String, u32) {
    host.all_keybinds()
        .into_iter()
        .find(|kb| kb.owner == rules::MOD_ID && kb.id == id)
        .map(|kb| (kb.key, kb.modifiers))
        .unwrap_or_else(|| (fallback.to_owned(), 0))
}

/// Send a client message over its matching raw payload channel from a shared screen hook.
pub fn queue_client_message(host: &dyn ClientHost, msg: &rules::ClientMessage) -> bool {
    let Ok(bytes) = msg.encode() else {
        return false;
    };
    let id = PayloadId(msg.channel_id().to_owned());
    host.queue_payload_to_server(&id, PayloadBytes(bytes)).is_ok()
}
