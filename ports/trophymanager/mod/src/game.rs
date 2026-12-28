//! Thin helpers bridging pure `rules` and Horizon 0342a42 host traits.

use crate::rules::{
    self, TrophyData, TrophyPose, TrophyType, DEFAULT_BASE_BLOCK, DEFAULT_TROPHY_NAME_KEY,
    TROPHY_BLOCK_ID,
};
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};

/// Recover cleanly from a poisoned mutex rather than panicking a hook.
pub fn lock_or_recover<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Read/write wrapper for `minecraft:custom_data` on an `ItemStack`.
pub struct CustomDataComponent;

impl Component for CustomDataComponent {
    type Value = Compound;

    fn id(&self) -> &str {
        "minecraft:custom_data"
    }

    fn decode(&self, value: &Tag) -> Option<Compound> {
        match value {
            Tag::Compound(c) => Some(c.clone()),
            _ => None,
        }
    }

    fn encode(&self, value: Compound) -> Tag {
        Tag::Compound(value)
    }
}

/// Read a stack's item registry ID (`"ns:path"`).
pub fn stack_item_id(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host)
}

/// Read a block's registry ID (`"ns:path"`).
pub fn block_id(host: &dyn Host, block: BlockKey) -> String {
    block.id(host)
}

/// Build an `ItemStack` from registry ID and count.
pub fn make_stack(host: &dyn Host, id: &str, count: u32) -> Option<ItemStack> {
    let norm = rules::normalize_id(id);
    let key = host
        .item_keys()
        .into_iter()
        .find(|k| k.id(host) == norm)?;
    ItemStack::new(key, count)
}

/// Find a `BlockKey` by registry ID.
pub fn find_block_key(host: &dyn Host, id: &str) -> Option<BlockKey> {
    let norm = rules::normalize_id(id);
    host.block_keys()
        .into_iter()
        .find(|k| k.id(host) == norm)
}

/// Return the level of `minecraft:looting` on `weapon`, if present.
pub fn looting_level(weapon: Option<&ItemStack>) -> u32 {
    let Some(stack) = weapon else { return 0 };
    stack
        .enchantments()
        .into_iter()
        .find_map(|(id, lvl)| (id == "minecraft:looting").then_some(lvl))
        .unwrap_or(0)
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Send multiple lines to a player.
pub fn tell_lines(host: &mut dyn ServerHost, player: u128, lines: impl IntoIterator<Item = String>) {
    for line in lines {
        tell(host, player, line);
    }
}

/// Set a block state by id at `pos`.
#[allow(dead_code)]
pub fn set_block(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], name: &str) -> bool {
    let Some(state) = host.block_state_id(name) else { return false };
    level
        .set_block(
            host,
            pos,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        )
        .unwrap_or(false)
}

/// Give `stack` to `player`, returning any remainder that did not fit.
pub fn give(host: &mut dyn ServerHost, player: u128, stack: ItemStack) -> Option<ItemStack> {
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
    let left = count.saturating_sub(inserted);
    if left == 0 {
        None
    } else {
        resource.to_stack(left)
    }
}

/// Give `stack` to `player`, or drop it at `fallback_pos` if their inventory is full.
pub fn give_or_drop(
    host: &mut dyn ServerHost,
    player: u128,
    dimension: &str,
    fallback_pos: [f64; 3],
    stack: ItemStack,
) -> bool {
    match give(host, player, stack) {
        None => true,
        Some(leftover) => drop_item_at(host, dimension, fallback_pos, leftover),
    }
}

/// Spawn an item entity drop at `at` in `dimension`.
pub fn drop_item_at(host: &mut dyn ServerHost, dimension: &str, at: [f64; 3], stack: ItemStack) -> bool {
    let Some(item_nbt) = stack.to_nbt(host) else {
        return false;
    };
    let mut entity_nbt = Compound::new();
    entity_nbt.insert("Item".into(), Tag::Compound(item_nbt));
    entity_nbt.insert("PickupDelay".into(), Tag::Short(10));
    host.summon(dimension, "minecraft:item", at, entity_nbt).is_some()
}

/// Take 1 item from `player`'s `hand` unless they are in creative mode.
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

/// Read a string key from an NBT compound.
pub fn nbt_str(nbt: &Compound, key: &str) -> Option<String> {
    match nbt.get(&key.into()) {
        Some(Tag::String(s)) => Some(s.to_string_lossy()),
        _ => None,
    }
}

/// Read an integer key from an NBT compound.
pub fn nbt_i32(nbt: &Compound, key: &str) -> Option<i32> {
    match nbt.get(&key.into()) {
        Some(Tag::Int(v)) => Some(*v),
        Some(Tag::Short(v)) => Some(i32::from(*v)),
        Some(Tag::Byte(v)) => Some(i32::from(*v)),
        _ => None,
    }
}

/// Read a boolean key from an NBT compound.
pub fn nbt_bool(nbt: &Compound, key: &str) -> Option<bool> {
    match nbt.get(&key.into()) {
        Some(Tag::Byte(v)) => Some(*v != 0),
        Some(Tag::Int(v)) => Some(*v != 0),
        _ => None,
    }
}

/// Read a float key from an NBT compound.
pub fn nbt_f32(nbt: &Compound, key: &str) -> Option<f32> {
    match nbt.get(&key.into()) {
        Some(Tag::Float(v)) => Some(f32::from_bits(*v)),
        Some(Tag::Double(v)) => Some(f64::from_bits(*v) as f32),
        Some(Tag::Int(v)) => Some(*v as f32),
        _ => None,
    }
}

/// Read a double key from an NBT compound.
pub fn nbt_f64(nbt: &Compound, key: &str) -> Option<f64> {
    match nbt.get(&key.into()) {
        Some(Tag::Double(v)) => Some(f64::from_bits(*v)),
        Some(Tag::Float(v)) => Some(f64::from(f32::from_bits(*v))),
        Some(Tag::Int(v)) => Some(f64::from(*v)),
        _ => None,
    }
}

/// Read a sub-compound key from an NBT compound.
pub fn nbt_compound(nbt: &Compound, key: &str) -> Option<Compound> {
    match nbt.get(&key.into()) {
        Some(Tag::Compound(c)) => Some(c.clone()),
        _ => None,
    }
}

/// Encode `TrophyData` into the upstream `custom_data` / `TrophyData` NBT layout.
pub fn encode_trophy(data: &TrophyData) -> Compound {
    let mut tag = Compound::new();
    tag.insert("TrophyType".into(), Tag::String(data.trophy_type.as_str().into()));
    if !data.subject.is_empty() {
        tag.insert("Subject".into(), Tag::String(data.subject.as_str().into()));
    }
    if !data.name.is_empty() {
        tag.insert("Name".into(), Tag::String(data.name.as_str().into()));
    }
    tag.insert("BaseBlock".into(), Tag::String(data.base_block.as_str().into()));
    tag.insert("OffsetY".into(), Tag::Double(data.offset_y.to_bits()));
    tag.insert("Scale".into(), Tag::Float(data.scale.to_bits()));
    tag.insert("RotX".into(), Tag::Float(data.rot_x.to_bits()));
    tag.insert("RotY".into(), Tag::Float(data.rot_y.to_bits()));
    tag.insert("RotZ".into(), Tag::Float(data.rot_z.to_bits()));
    tag.insert("Spin".into(), Tag::Byte(i8::from(data.spin)));
    if data.is_on_head {
        tag.insert("IsOnHead".into(), Tag::Byte(1));
    }

    match data.trophy_type {
        TrophyType::Entity => {
            let mut entity = Compound::new();
            if let Some(ref et) = data.entity_type {
                entity.insert("entityType".into(), Tag::String(et.as_str().into()));
            }
            entity.insert("PoseType".into(), Tag::String(data.pose.as_str().into()));
            if data.baby {
                entity.insert("Age".into(), Tag::Int(-1));
            }
            if data.suffocating {
                entity.insert("Suffocating".into(), Tag::Byte(1));
            }
            if data.screaming {
                entity.insert("IsScreamingGoat".into(), Tag::Byte(1));
            }
            if let Some(ref cname) = data.custom_name {
                entity.insert("CustomName".into(), Tag::String(cname.as_str().into()));
            }
            if let Some(ref pname) = data.player_name {
                entity.insert("PlayerName".into(), Tag::String(pname.as_str().into()));
            }
            for (k, v) in &data.preserved_nbt {
                entity.insert(k.as_str().into(), Tag::String(v.as_str().into()));
            }
            if data.armor_items.iter().any(Option::is_some) {
                let mut armor = Compound::new();
                for (i, slot) in data.armor_items.iter().enumerate() {
                    if let Some(id) = slot {
                        armor.insert(i.to_string().as_str().into(), Tag::String(id.as_str().into()));
                    }
                }
                entity.insert("ArmorSlots".into(), Tag::Compound(armor));
            }
            if data.hand_items.iter().any(Option::is_some) {
                let mut hands = Compound::new();
                for (i, slot) in data.hand_items.iter().enumerate() {
                    if let Some(id) = slot {
                        hands.insert(i.to_string().as_str().into(), Tag::String(id.as_str().into()));
                    }
                }
                entity.insert("HandSlots".into(), Tag::Compound(hands));
            }
            tag.insert("TrophyEntity".into(), Tag::Compound(entity));
        }
        TrophyType::Item => {
            if let Some(ref item_id) = data.item_id {
                let mut item_tag = Compound::new();
                item_tag.insert("id".into(), Tag::String(item_id.as_str().into()));
                item_tag.insert("count".into(), Tag::Int(1));
                tag.insert("TrophyItem".into(), Tag::Compound(item_tag));
            }
        }
    }
    tag
}

/// Decode `TrophyData` from an upstream `custom_data` / `TrophyData` compound.
pub fn decode_trophy(tag: &Compound) -> TrophyData {
    let trophy_type = nbt_str(tag, "TrophyType")
        .map(|s| TrophyType::from_type_str(&s))
        .unwrap_or(TrophyType::Item);
    let mut data = TrophyData {
        trophy_type,
        subject: nbt_str(tag, "Subject").unwrap_or_default(),
        name: nbt_str(tag, "Name").unwrap_or_else(|| DEFAULT_TROPHY_NAME_KEY.to_owned()),
        base_block: nbt_str(tag, "BaseBlock").unwrap_or_else(|| DEFAULT_BASE_BLOCK.to_owned()),
        offset_y: nbt_f64(tag, "OffsetY").unwrap_or(0.0),
        scale: nbt_f32(tag, "Scale").unwrap_or(1.0),
        rot_x: nbt_f32(tag, "RotX").unwrap_or(0.0),
        rot_y: nbt_f32(tag, "RotY").unwrap_or(0.0),
        rot_z: nbt_f32(tag, "RotZ").unwrap_or(0.0),
        spin: nbt_bool(tag, "Spin").unwrap_or(false),
        is_on_head: nbt_bool(tag, "IsOnHead").unwrap_or(false),
        entity_type: None,
        pose: TrophyPose::Standing,
        baby: false,
        suffocating: false,
        screaming: false,
        custom_name: None,
        player_name: None,
        preserved_nbt: BTreeMap::new(),
        armor_items: [None, None, None, None],
        hand_items: [None, None],
        item_id: None,
    };

    if let Some(ent) = nbt_compound(tag, "TrophyEntity") {
        data.entity_type = nbt_str(&ent, "entityType");
        if let Some(p) = nbt_str(&ent, "PoseType") {
            data.pose = TrophyPose::from_pose_str(&p);
        }
        data.baby = nbt_i32(&ent, "Age").is_some_and(|a| a < 0)
            || nbt_bool(&ent, "IsBaby").unwrap_or(false);
        data.suffocating = nbt_bool(&ent, "Suffocating").unwrap_or(false);
        data.screaming = nbt_bool(&ent, "IsScreamingGoat").unwrap_or(false);
        data.custom_name = nbt_str(&ent, "CustomName");
        data.player_name = nbt_str(&ent, "PlayerName");
        if let Some(ref et) = data.entity_type {
            for &key in rules::preserved_nbt_keys(et) {
                if let Some(val) = nbt_str(&ent, key) {
                    data.preserved_nbt.insert(key.to_owned(), val);
                }
            }
        }
        if let Some(armor) = nbt_compound(&ent, "ArmorSlots") {
            for i in 0..4 {
                data.armor_items[i] = nbt_str(&armor, &i.to_string());
            }
        }
        if let Some(hands) = nbt_compound(&ent, "HandSlots") {
            for i in 0..2 {
                data.hand_items[i] = nbt_str(&hands, &i.to_string());
            }
        }
    }

    if let Some(item) = nbt_compound(tag, "TrophyItem") {
        data.item_id = nbt_str(&item, "id");
    }

    data
}

/// Wrap `TrophyData` inside a block-entity compound under `"TrophyData"`.
pub fn encode_block_entity_nbt(data: &TrophyData) -> Compound {
    let mut root = Compound::new();
    root.insert("TrophyData".into(), Tag::Compound(encode_trophy(data)));
    root
}

/// Extract `TrophyData` from a block-entity compound.
pub fn decode_block_entity_nbt(root: &Compound) -> TrophyData {
    if let Some(inner) = nbt_compound(root, "TrophyData") {
        decode_trophy(&inner)
    } else {
        decode_trophy(root)
    }
}

/// Extract upstream `nbt_map` keys from a dying entity's NBT compound.
pub fn extract_preserved_nbt(entity_nbt: &Compound, entity_type: &str) -> (BTreeMap<String, String>, bool, bool, bool) {
    let mut kept = BTreeMap::new();
    for &key in rules::preserved_nbt_keys(entity_type) {
        if let Some(tag) = entity_nbt.get(&key.into()) {
            let rendered = match tag {
                Tag::String(s) => s.to_string_lossy(),
                Tag::Byte(v) => v.to_string(),
                Tag::Short(v) => v.to_string(),
                Tag::Int(v) => v.to_string(),
                Tag::Long(v) => v.to_string(),
                Tag::Float(v) => v.to_string(),
                Tag::Double(v) => v.to_string(),
                other => format!("{other:?}"),
            };
            kept.insert(key.to_owned(), rendered);
        }
    }
    let baby = nbt_i32(entity_nbt, "Age").is_some_and(|a| a < 0)
        || nbt_bool(entity_nbt, "IsBaby").unwrap_or(false);
    let suffocating = nbt_bool(entity_nbt, "Suffocating").unwrap_or(false);
    let screaming = nbt_bool(entity_nbt, "IsScreamingGoat").unwrap_or(false);
    (kept, baby, suffocating, screaming)
}

/// Create a `trophymanager:trophy` `ItemStack` carrying `data` in `minecraft:custom_data`.
pub fn make_trophy_stack(host: &dyn Host, data: &TrophyData) -> Option<ItemStack> {
    let mut stack = make_stack(host, TROPHY_BLOCK_ID, 1)?;
    write_trophy_to_stack(&mut stack, data);
    Some(stack)
}

/// Read `TrophyData` from an `ItemStack`'s `minecraft:custom_data`.
pub fn read_trophy_from_stack(stack: &ItemStack) -> Option<TrophyData> {
    let compound = stack.get(&CustomDataComponent)?;
    Some(decode_trophy(&compound))
}

/// Write `TrophyData` into an `ItemStack`'s `minecraft:custom_data`.
pub fn write_trophy_to_stack(stack: &mut ItemStack, data: &TrophyData) {
    let _ = stack.set(&CustomDataComponent, encode_trophy(data));
}

/// Build the `ItemStack` component patch preserving `custom_data` on break/drop.
pub fn trophy_component_patch(data: &TrophyData) -> Compound {
    let mut patch = Compound::new();
    patch.insert(
        "minecraft:custom_data".into(),
        Tag::Compound(encode_trophy(data)),
    );
    patch
}
