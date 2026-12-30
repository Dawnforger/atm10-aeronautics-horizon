//! Thin Horizon host helpers bridging pure `rules` and Horizon's mod API traits.

use crate::rules::{
    self, BLOCK_COMPONENT, CAMO_BLACKLIST_TAG, CRAFTING_BLACKLIST_TAG, CamoPosition, CamoStore,
    CamoType, ChunkKey, ChunkSyncPayload, SYNC_CHANNEL,
};
use mod_api::*;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// Lock a mutex, recovering cleanly from poison so hooks never cascade-panic.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Cached registry names for zero-allocation lookups inside hooks and recipes.
pub struct Names {
    items: HashMap<ItemKey, &'static str>,
    item_keys: HashMap<&'static str, ItemKey>,
}

static NAMES: OnceLock<Names> = OnceLock::new();
static CRAFTING_BLACKLIST_TAG_KEY: OnceLock<TagKey> = OnceLock::new();

fn build_names(host: &dyn Host) -> Names {
    let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
    let mut items = HashMap::new();
    let mut item_keys = HashMap::new();
    for k in host.item_keys() {
        let name = leak(k.id(host));
        items.insert(k, name);
        item_keys.insert(name, k);
    }
    Names { items, item_keys }
}

pub fn names(host: &dyn Host) -> &'static Names {
    NAMES.get_or_init(|| build_names(host))
}

/// Warm both the frozen item registry cache and the `#camol:disallowed_camo_blocks` `TagKey`
/// cache so `CraftingRecipeKindV2` (which only receives `LoopContext`) can enforce both item
/// resolution and the crafting blacklist tag. Only caches the tag key once the host resolves it.
pub fn warm_caches(host: &dyn Host) {
    let _ = names(host);
    if CRAFTING_BLACKLIST_TAG_KEY.get().is_none()
        && let Ok(id) = Identifier::parse(CRAFTING_BLACKLIST_TAG)
        && let Some(key) = host.tags().key(&id)
    {
        let _ = CRAFTING_BLACKLIST_TAG_KEY.set(key);
    }
}

/// Return the cached `#camol:disallowed_camo_blocks` `TagKey`, if a host has resolved it yet.
pub fn cached_crafting_blacklist_tag() -> Option<TagKey> {
    CRAFTING_BLACKLIST_TAG_KEY.get().copied()
}

/// Item registry ID (`minecraft:stone`), or `""` if unknown.
pub fn item_name(host: &dyn Host, item: ItemKey) -> &'static str {
    names(host).items.get(&item).copied().unwrap_or("")
}

/// Item registry ID from a stack.
pub fn stack_id(host: &dyn Host, stack: &ItemStack) -> &'static str {
    item_name(host, stack.item())
}

/// Look up an `ItemKey` by ID.
pub fn item_key(host: &dyn Host, id: &str) -> Option<ItemKey> {
    names(host).item_keys.get(id).copied()
}

/// Look up cached item ID without a host (returns `None` before the first host hook populates cache).
pub fn cached_item_name(item: ItemKey) -> Option<&'static str> {
    NAMES.get().and_then(|n| n.items.get(&item).copied())
}

/// Custom NBT data component `camol:block` storing the tuned block identifier.
///
/// Accepts both `Tag::String("minecraft:oak_planks")` (written by this port) and
/// `Tag::Compound { Name: "minecraft:oak_planks" }` (vanilla serialized BlockState form).
pub struct CamoBlockComponent;

impl Component for CamoBlockComponent {
    type Value = String;

    fn id(&self) -> &str {
        BLOCK_COMPONENT
    }

    fn decode(&self, value: &Tag) -> Option<String> {
        match value {
            Tag::String(s) => rules::normalize_id(&s.to_string_lossy()),
            Tag::Compound(c) => match c.get(&"Name".into()) {
                Some(Tag::String(s)) => rules::normalize_id(&s.to_string_lossy()),
                _ => None,
            },
            _ => None,
        }
    }

    fn encode(&self, value: String) -> Tag {
        Tag::String(value.as_str().into())
    }
}

/// Read the tuned block ID (`camol:block`) from a camo stack.
pub fn read_tuned_block(stack: &ItemStack) -> Option<String> {
    stack
        .get(&CamoBlockComponent)
        .filter(|id| id != rules::AIR_BLOCK)
}

/// Write the tuned block ID (`camol:block`) onto a camo stack.
pub fn write_tuned_block(stack: &mut ItemStack, block_id: &str) -> bool {
    if let Some(norm) = rules::normalize_id(block_id) {
        stack.set(&CamoBlockComponent, norm).is_ok()
    } else {
        false
    }
}

/// Build a fresh camo `ItemStack` of the requested mode, optionally tuned to `block_id`.
pub fn make_camo_stack(
    host: &dyn Host,
    camo_type: CamoType,
    tuned_block: Option<&str>,
    count: u32,
) -> Option<ItemStack> {
    let key = item_key(host, camo_type.item_id())?;
    let mut stack = ItemStack::new(key, count)?;
    if let Some(block_id) = tuned_block.filter(|s| !s.is_empty() && *s != rules::AIR_BLOCK) {
        let _ = write_tuned_block(&mut stack, block_id);
    }
    Some(stack)
}

/// Send a plain literal message to a player if online.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// True if `block` is listed in `#camol:disallowed_camoable_blocks`.
pub fn block_is_disallowed(host: &dyn Host, block: BlockKey) -> bool {
    host.block_in_tag(block, CAMO_BLACKLIST_TAG)
        .unwrap_or(false)
}

/// True if `item` is listed in `#camol:disallowed_camo_blocks`.
pub fn item_is_disallowed(host: &dyn Host, item: ItemKey) -> bool {
    let tag_key = if let Some(cached) = CRAFTING_BLACKLIST_TAG_KEY.get().copied() {
        cached
    } else {
        let Ok(id) = Identifier::parse(CRAFTING_BLACKLIST_TAG) else {
            return false;
        };
        let Some(key) = host.tags().key(&id) else {
            return false;
        };
        let _ = CRAFTING_BLACKLIST_TAG_KEY.set(key);
        key
    };
    host.tags().is_in_tag(item, tag_key).unwrap_or(false)
}

/// Insert `stack` into `player`'s inventory; returns any leftover that didn't fit.
pub fn give_to_player(host: &mut dyn ServerHost, player: u128, stack: ItemStack) -> Option<ItemStack> {
    let Some(entity) = host.player(player).map(PlayerRef::entity) else {
        return Some(stack);
    };
    let Some(items) = entity.capability(host, &ENTITY_ITEMS, ()) else {
        return Some(stack);
    };
    let resource = ItemResource::of(&stack);
    let count = stack.count();
    let inserted = host
        .transaction(|host, tx| Ok::<u32, ()>(items.insert_any(host, tx, &resource, count)))
        .unwrap_or(0);
    resource.to_stack(count.saturating_sub(inserted.min(count)))
}

/// Drop `stack` as an item entity at `pos` in `dimension`.
pub fn drop_item_at(host: &mut dyn ServerHost, dimension: &str, pos: [i32; 3], stack: ItemStack) -> bool {
    let Some(item_nbt) = stack.to_nbt(&*host) else {
        return false;
    };
    let mut nbt = Compound::new();
    nbt.insert("Item".into(), Tag::Compound(item_nbt));
    nbt.insert("PickupDelay".into(), Tag::Short(10));
    let at = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.5,
        f64::from(pos[2]) + 0.5,
    ];
    host.summon(dimension, "minecraft:item", at, nbt).is_some()
}

/// Pop/drop a removed camo item at `pos`, falling back to direct inventory insertion if spawn fails.
pub fn pop_camo_drop(
    host: &mut dyn ServerHost,
    dimension: &str,
    pos: [i32; 3],
    player: Option<u128>,
    entry: &CamoPosition,
) {
    let Some(stack) = make_camo_stack(&*host, entry.camo_type, Some(&entry.block_id), 1) else {
        return;
    };
    if !drop_item_at(host, dimension, pos, stack.clone())
        && let Some(uuid) = player
    {
        let _ = give_to_player(host, uuid, stack);
    }
}

/// Consume one item from `player`'s `hand` unless in creative mode.
pub fn consume_one(host: &mut dyn ServerHost, player: u128, hand: Hand) -> bool {
    let Some(player_ref) = host.player(player) else {
        return false;
    };
    if player_ref.is_creative(host) == Some(true) {
        return true;
    }
    let Some(living) = host.living(player_ref.entity()) else {
        return false;
    };
    let Some(held) = living.hand_item(host, hand) else {
        return false;
    };
    let left = held.shrink(1);
    living.set_hand_item(host, hand, left).is_ok_and(|c| c)
}

/// Send the complete camo map for `chunk` in `dimension` to a single player.
pub fn sync_chunk_to_player(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    dimension: &str,
    chunk: ChunkKey,
    entries: Vec<([i32; 3], CamoPosition)>,
) {
    let bytes = rules::encode_chunk_sync(&ChunkSyncPayload {
        dimension: dimension.to_string(),
        chunk,
        entries,
    });
    let _ = player.send_payload(host, &PayloadId(SYNC_CHANNEL.into()), PayloadBytes(bytes));
}

/// Broadcast the complete camo map for `chunk` in `dimension` to all online players in the world.
/// (Horizon's `ServerHost` does not expose per-chunk tracker lists directly; filtering by players
/// keeps sync simple and deterministic.)
pub fn broadcast_chunk_sync(
    host: &mut dyn ServerHost,
    dimension: &str,
    chunk: ChunkKey,
    entries: Vec<([i32; 3], CamoPosition)>,
) {
    let bytes = rules::encode_chunk_sync(&ChunkSyncPayload {
        dimension: dimension.to_string(),
        chunk,
        entries,
    });
    let channel = PayloadId(SYNC_CHANNEL.into());
    let players = host.players().server_players();
    for player in players {
        let _ = player.send_payload(host, &channel, PayloadBytes(bytes.clone()));
    }
}

/// Send `ClearCamoData` to `player` (on dimension change).
pub fn send_clear_to_player(host: &mut dyn ServerHost, player: u128, source: &str) {
    let Some(p) = host.player(player) else {
        return;
    };
    let bytes = rules::encode_clear(source);
    let _ = p.send_payload(
        host,
        &PayloadId(rules::CLEAR_CHANNEL.into()),
        PayloadBytes(bytes),
    );
}

/// Broadcast `ClearCamoData` to all online players (e.g. after `/camol clear_all`).
pub fn broadcast_clear(host: &mut dyn ServerHost, source: &str) {
    let bytes = rules::encode_clear(source);
    let channel = PayloadId(rules::CLEAR_CHANNEL.into());
    let players = host.players().server_players();
    for player in players {
        let _ = player.send_payload(host, &channel, PayloadBytes(bytes.clone()));
    }
}

/// Resolve the world persistence file path (`<world_dir>/data/camol_state.txt`).
pub fn state_file_path(host: &dyn ServerHost) -> Option<PathBuf> {
    host.world_dir().map(|dir| dir.join("data").join("camol_state.txt"))
}

/// Load `CamoStore` from disk if a world directory is available and the file exists.
pub fn load_store(host: &dyn ServerHost) -> Option<CamoStore> {
    let path = state_file_path(host)?;
    let text = std::fs::read_to_string(path).ok()?;
    CamoStore::deserialize_text(&text).ok()
}

/// Persist `CamoStore` to disk if a world directory is available and the store is dirty.
pub fn save_store(host: &dyn ServerHost, store: &mut CamoStore) -> bool {
    let Some(path) = state_file_path(host) else {
        return false;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let text = store.serialize_text();
    if std::fs::write(&path, text).is_ok() {
        store.mark_clean();
        true
    } else {
        false
    }
}
