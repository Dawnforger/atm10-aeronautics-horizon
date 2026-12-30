//! Thin helpers bridging pure `rules` and Horizon host traits.

use crate::rules::{
    decode_potion_filter, encode_potion_filter, BlockFilterData, FilterKind, MobFilterData,
    PlayerFilterData, PotionFilterData, PylonConfig, PylonKind, PylonRecord, FILTER_DATA_TAG,
};
use mod_api::*;

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Extract the bare block id (`ns:path`) from a serialized block state string
/// (`minecraft:wheat[age=7]` -> `minecraft:wheat`).
pub fn block_id_from_string(s: &str) -> &str {
    s.split('[').next().unwrap_or(s)
}

/// Look up a block id (`ns:path`) from a `BlockState`.
pub fn block_id_from_state(host: &dyn Host, state: BlockState) -> Option<String> {
    let s = host.block_state_string(state)?;
    Some(block_id_from_string(&s).to_string())
}

/// Look up a block id (`ns:path`) at `pos`.
pub fn block_id_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    let state = level.block_state(host, pos)?;
    block_id_from_state(host, state)
}

/// Look up an item id (`ns:path`) for an `ItemStack`.
pub fn item_id(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host)
}

/// Create a plain `ItemStack` of `count` from a namespaced item id.
pub fn make_stack(host: &dyn Host, id: &str, count: u32) -> Option<ItemStack> {
    let ident = Identifier::parse(id).ok()?;
    let key = host.item_key(&ident)?;
    ItemStack::new(key, count)
}

/// Raw NBT component adapter (matches Occultism's `game::Nbt`).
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

pub fn nbt_str(c: &Compound, key: &str) -> Option<String> {
    match c.get(&key.into()) {
        Some(Tag::String(s)) => Some(s.to_string_lossy()),
        _ => None,
    }
}

pub fn nbt_bool(c: &Compound, key: &str) -> Option<bool> {
    match c.get(&key.into()) {
        Some(Tag::Byte(b)) => Some(*b != 0),
        _ => None,
    }
}

pub fn nbt_i32(c: &Compound, key: &str) -> Option<i32> {
    match c.get(&key.into()) {
        Some(Tag::Int(v)) => Some(*v),
        Some(Tag::Short(v)) => Some(i32::from(*v)),
        Some(Tag::Byte(v)) => Some(i32::from(*v)),
        _ => None,
    }
}

/// Read the `pylons` sub-compound from a stack's `minecraft:custom_data`.
pub fn read_filter_compound(stack: &ItemStack) -> Option<Compound> {
    let root = match stack.get(&NbtComponent("minecraft:custom_data"))? {
        Tag::Compound(c) => c,
        _ => return None,
    };
    match root.get(&FILTER_DATA_TAG.into()) {
        Some(Tag::Compound(sub)) => Some(sub.clone()),
        _ => None,
    }
}

/// Write the `pylons` sub-compound into a stack's `minecraft:custom_data`.
pub fn write_filter_compound(stack: &mut ItemStack, sub: Compound) {
    let mut root = match stack.get(&NbtComponent("minecraft:custom_data")) {
        Some(Tag::Compound(c)) => c,
        _ => Compound::new(),
    };
    root.insert(FILTER_DATA_TAG.into(), Tag::Compound(sub));
    let _ = stack.set(&NbtComponent("minecraft:custom_data"), Tag::Compound(root));
}

pub fn read_player_filter(stack: &ItemStack) -> Option<PlayerFilterData> {
    let c = read_filter_compound(stack)?;
    let uuid = nbt_str(&c, "uuid")?;
    let name = nbt_str(&c, "name").unwrap_or_default();
    if uuid.is_empty() && name.is_empty() {
        return None;
    }
    Some(PlayerFilterData { uuid, name })
}

pub fn write_player_filter(host: &dyn Host, stack: &mut ItemStack, data: &PlayerFilterData) {
    let mut c = Compound::new();
    c.insert("uuid".into(), Tag::String(data.uuid.as_str().into()));
    c.insert("name".into(), Tag::String(data.name.as_str().into()));
    write_filter_compound(stack, c);
    stack.set_glint_override(host, Some(true));
    let lore = [Text::literal(format!("Player: {}", data.name))];
    let _ = stack.set_display(host, None, &lore);
}

pub fn read_mob_filter(stack: &ItemStack) -> Option<MobFilterData> {
    let c = read_filter_compound(stack)?;
    let entity_id = nbt_str(&c, "entity")?;
    if entity_id.is_empty() {
        return None;
    }
    Some(MobFilterData { entity_id })
}

pub fn write_mob_filter(host: &dyn Host, stack: &mut ItemStack, data: &MobFilterData) {
    let mut c = Compound::new();
    c.insert("entity".into(), Tag::String(data.entity_id.as_str().into()));
    write_filter_compound(stack, c);
    stack.set_glint_override(host, Some(true));
    let lore = [Text::literal(format!("Mob: {}", data.entity_id))];
    let _ = stack.set_display(host, None, &lore);
}

pub fn read_block_filter(stack: &ItemStack) -> Option<BlockFilterData> {
    let c = read_filter_compound(stack)?;
    let block_id = nbt_str(&c, "block")?;
    if block_id.is_empty() {
        return None;
    }
    Some(BlockFilterData { block_id })
}

pub fn write_block_filter(host: &dyn Host, stack: &mut ItemStack, data: &BlockFilterData) {
    let mut c = Compound::new();
    c.insert("block".into(), Tag::String(data.block_id.as_str().into()));
    write_filter_compound(stack, c);
    stack.set_glint_override(host, Some(true));
    let lore = [Text::literal(format!("Block: {}", data.block_id))];
    let _ = stack.set_display(host, None, &lore);
}

pub fn read_potion_filter(stack: &ItemStack) -> Option<PotionFilterData> {
    let c = read_filter_compound(stack)?;
    if let Some(enc) = nbt_str(&c, "potion") {
        return decode_potion_filter(&enc);
    }
    let effect_id = nbt_str(&c, "effect")?;
    let amplifier = nbt_i32(&c, "amp").unwrap_or(0).clamp(0, 255) as u8;
    let duration_secs = nbt_i32(&c, "duration").unwrap_or(0).max(0) as u32;
    Some(PotionFilterData { effect_id, amplifier, duration_secs })
}

pub fn write_potion_filter(
    host: &dyn Host,
    stack: &mut ItemStack,
    data: &PotionFilterData,
    config: &PylonConfig,
) {
    let encoded = encode_potion_filter(data);
    let mut c = Compound::new();
    c.insert("potion".into(), Tag::String(encoded.as_str().into()));
    c.insert("effect".into(), Tag::String(data.effect_id.as_str().into()));
    c.insert("amp".into(), Tag::Int(i32::from(data.amplifier)));
    c.insert("duration".into(), Tag::Int(data.duration_secs as i32));
    write_filter_compound(stack, c);
    let activated = data.is_activated(config);
    stack.set_glint_override(host, Some(activated));
    let lore = [Text::literal(data.progress_text(config))];
    let _ = stack.set_display(host, None, &lore);
}

/// Read the `FilterKind` from a held stack.
pub fn filter_kind_of(host: &dyn Host, stack: &ItemStack) -> Option<FilterKind> {
    FilterKind::from_item_id(&item_id(host, stack))
}

/// Serialize a `PylonRecord` into a block entity NBT `Compound`.
pub fn encode_pylon_nbt(record: &PylonRecord) -> Compound {
    let mut c = Compound::new();
    let owner_hex = format!("{:032x}", record.owner);
    c.insert("kind".into(), Tag::String(record.kind.block_id().into()));
    c.insert("owner".into(), Tag::String(owner_hex.as_str().into()));
    c.insert("owner_name".into(), Tag::String(record.owner_name.as_str().into()));
    c.insert("enabled".into(), Tag::Byte(if record.user_enabled { 1 } else { 0 }));
    c.insert("range".into(), Tag::Int(i32::from(record.range.get())));
    c.insert("color".into(), Tag::Int(record.color as i32));
    c.insert("lifeless".into(), Tag::Byte(if record.has_lifeless { 1 } else { 0 }));
    c.insert("energy".into(), Tag::Int(record.energy as i32));

    let players: Vec<Tag> = record
        .player_filters
        .iter()
        .map(|p| {
            let s = format!("{}|{}", p.uuid, p.name);
            Tag::String(s.as_str().into())
        })
        .collect();
    c.insert("player_filters".into(), Tag::List(players));

    let mobs: Vec<Tag> = record
        .mob_filters
        .iter()
        .map(|m| Tag::String(m.entity_id.as_str().into()))
        .collect();
    c.insert("mob_filters".into(), Tag::List(mobs));

    let blocks: Vec<Tag> = record
        .block_filters
        .iter()
        .map(|b| Tag::String(b.block_id.as_str().into()))
        .collect();
    c.insert("block_filters".into(), Tag::List(blocks));

    let potions: Vec<Tag> = record
        .potion_filters
        .iter()
        .map(|p| {
            let s = encode_potion_filter(p);
            Tag::String(s.as_str().into())
        })
        .collect();
    c.insert("potion_filters".into(), Tag::List(potions));

    c
}

/// Deserialize a `PylonRecord` from a block entity NBT `Compound`.
pub fn decode_pylon_nbt(dimension: &str, pos: [i32; 3], fallback_kind: PylonKind, c: &Compound) -> PylonRecord {
    let kind = nbt_str(c, "kind")
        .and_then(|s| PylonKind::from_block_id(&s))
        .unwrap_or(fallback_kind);
    let owner = nbt_str(c, "owner")
        .and_then(|s| u128::from_str_radix(s.trim(), 16).ok())
        .unwrap_or(0);
    let owner_name = nbt_str(c, "owner_name").unwrap_or_default();
    let mut rec = PylonRecord::new(dimension, pos, kind, owner, owner_name);
    if let Some(enabled) = nbt_bool(c, "enabled") {
        rec.user_enabled = enabled;
    }
    if let Some(range_val) = nbt_i32(c, "range") {
        rec.range.set_value(range_val.clamp(1, 255) as u8);
    }
    if let Some(color) = nbt_i32(c, "color") {
        rec.color = (color as u32) & 0x00FF_FFFF;
    }
    if let Some(lifeless) = nbt_bool(c, "lifeless") {
        rec.has_lifeless = lifeless;
    }
    if let Some(energy) = nbt_i32(c, "energy") {
        rec.energy = energy.max(0) as u32;
    }
    if let Some(Tag::List(list)) = c.get(&"player_filters".into()) {
        for tag in list {
            if let Tag::String(s) = tag {
                let s = s.to_string_lossy();
                let mut parts = s.splitn(2, '|');
                let uuid = parts.next().unwrap_or_default().to_string();
                let name = parts.next().unwrap_or_default().to_string();
                if !uuid.is_empty() || !name.is_empty() {
                    rec.player_filters.push(PlayerFilterData { uuid, name });
                }
            }
        }
    }
    if let Some(Tag::List(list)) = c.get(&"mob_filters".into()) {
        for tag in list {
            if let Tag::String(s) = tag {
                let id = s.to_string_lossy();
                if !id.is_empty() {
                    rec.mob_filters.push(MobFilterData { entity_id: id });
                }
            }
        }
    }
    if let Some(Tag::List(list)) = c.get(&"block_filters".into()) {
        for tag in list {
            if let Tag::String(s) = tag {
                let id = s.to_string_lossy();
                if !id.is_empty() {
                    rec.block_filters.push(BlockFilterData { block_id: id });
                }
            }
        }
    }
    if let Some(Tag::List(list)) = c.get(&"potion_filters".into()) {
        for tag in list {
            if let Tag::String(s) = tag {
                if let Some(p) = decode_potion_filter(&s.to_string_lossy()) {
                    rec.potion_filters.push(p);
                }
            }
        }
    }
    rec
}

/// Spawn an `ItemStack` as a `minecraft:item` entity centered at `pos`.
pub fn drop_item_stack(host: &mut dyn ServerHost, dim: &str, pos: [i32; 3], stack: &ItemStack) {
    if let Some(nbt_item) = stack.to_nbt(host) {
        let mut nbt = Compound::new();
        nbt.insert("Item".into(), Tag::Compound(nbt_item));
        nbt.insert("PickupDelay".into(), Tag::Short(10));
        let at = [
            f64::from(pos[0]) + 0.5,
            f64::from(pos[1]) + 0.5,
            f64::from(pos[2]) + 0.5,
        ];
        let _ = host.summon(dim, "minecraft:item", at, nbt);
    }
}

/// Set a block state property (`age=0`) at `pos` in `level` via `block_state_nbt` + `block_state_from_nbt`.
pub fn set_block_property(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], key: &str, value: &str) -> bool {
    let Some(state) = level.block_state(host, pos) else { return false };
    let Some(mut nbt) = host.block_state_nbt(state) else { return false };
    let mut props = match nbt.get(&"Properties".into()) {
        Some(Tag::Compound(c)) => c.clone(),
        _ => Compound::new(),
    };
    props.insert(key.into(), Tag::String(value.into()));
    nbt.insert("Properties".into(), Tag::Compound(props));
    let Some(next) = host.block_state_from_nbt(&nbt) else { return false };
    level
        .set_block(host, pos, next, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS)
        .unwrap_or(false)
}
