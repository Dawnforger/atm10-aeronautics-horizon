//! Thin helpers bridging pure rules and Horizon 0342a42 host traits.

use mod_api::*;

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Read an item stack's namespaced id string.
pub fn item_id(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host)
}

/// Build an `ItemStack` from a namespaced item id string and count.
pub fn make_stack(host: &dyn Host, item_id: &str, count: u32) -> Option<ItemStack> {
    let ident = Identifier::parse(item_id).ok()?;
    let key = host.item_key(&ident)?;
    ItemStack::new(key, count)
}

/// Insert `stack` into `player`'s inventory using Horizon's `ENTITY_ITEMS` transaction.
/// Returns any leftover stack that did not fit.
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
    resource.to_stack(count - went.min(count))
}

/// Give `stack` to `player`, dropping any leftover as an item entity at `pos`.
pub fn give_or_drop(host: &mut dyn ServerHost, player: u128, pos: [i32; 3], stack: ItemStack) {
    if let Some(left) = give(host, player, stack) {
        drop_item_entity(host, pos, [0.0, 0.2, 0.0], &left);
    }
}

/// Summon a dropped item entity at `pos` (block center + slight upward offset).
pub fn drop_item_entity(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    motion: [f64; 3],
    stack: &ItemStack,
) -> Option<u32> {
    let item_tag = stack.to_nbt(host)?;
    let mut nbt = Compound::new();
    nbt.insert("Item".into(), Tag::Compound(item_tag));
    nbt.insert("PickupDelay".into(), Tag::Short(10));
    let mut vel = Vec::with_capacity(3);
    for v in motion {
        vel.push(Tag::Double(v.to_bits()));
    }
    nbt.insert("Motion".into(), Tag::List(vel));
    let at = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.75,
        f64::from(pos[2]) + 0.5,
    ];
    let dim = host.dimension().to_string();
    host.summon(&dim, "minecraft:item", at, nbt)
}

/// Try inserting `stack` into an adjacent container at `target` through `side`.
/// Returns any leftover stack that could not be inserted (or `None` if fully inserted).
pub fn try_insert_adjacent(
    host: &mut dyn ServerHost,
    level: LevelRef,
    target: [i32; 3],
    side: Direction,
    stack: ItemStack,
) -> Option<ItemStack> {
    let Some(items) = level.capability(host, &ITEMS, target, Some(side)) else {
        return Some(stack);
    };
    let resource = ItemResource::of(&stack);
    let count = stack.count();
    let went = host
        .transaction(|host, tx| Ok::<u32, ()>(items.insert_any(host, tx, &resource, count)))
        .unwrap_or(0);
    resource.to_stack(count - went.min(count))
}

/// Insert `stack` into slot `slot` of the block at `pos` through `side`.
/// Returns the number of items inserted.
pub fn insert_slot(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    side: Direction,
    slot: usize,
    stack: &ItemStack,
) -> u32 {
    let Some(items) = level.capability(host, &ITEMS, pos, Some(side)) else {
        return 0;
    };
    let resource = ItemResource::of(stack);
    let count = stack.count();
    host.transaction(|host, tx| Ok::<u32, ()>(items.insert(host, tx, slot, &resource, count)))
        .unwrap_or(0)
}

/// Extract up to `count` items from slot `slot` of the block at `pos` through `side`.
pub fn extract_slot(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    side: Direction,
    slot: usize,
    count: u32,
) -> Option<ItemStack> {
    let items = level.capability(host, &ITEMS, pos, Some(side))?;
    let resource = items.resource(host, slot)?;
    let got = host
        .transaction(|host, tx| Ok::<u32, ()>(items.extract(host, tx, slot, &resource, count)))
        .unwrap_or(0);
    resource.to_stack(got)
}

/// Read a player as a `LivingRef`.
pub fn living(host: &dyn Host, player: u128) -> Option<LivingRef> {
    let entity = host.player(player)?.entity();
    host.living(entity)
}

/// Play a sound at block position `pos`.
pub fn play_block_sound(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    sound_id: &str,
    volume: f32,
) {
    let at = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.5,
        f64::from(pos[2]) + 0.5,
    ];
    let _ = level.play_sound(host, sound_id, at, SoundSource::Blocks, volume, 1.0);
}

/// Read an `i32` from NBT (accepts Int/Short/Byte).
pub fn nbt_i32(nbt: &Compound, key: &str) -> Option<i32> {
    match nbt.get(&key.into()) {
        Some(Tag::Int(v)) => Some(*v),
        Some(Tag::Short(v)) => Some(i32::from(*v)),
        Some(Tag::Byte(v)) => Some(i32::from(*v)),
        _ => None,
    }
}

/// Read an `f32` from NBT (IEEE-754 bits in `Tag::Float(u32)` or `Tag::Double(u64)`).
pub fn nbt_f32(nbt: &Compound, key: &str) -> Option<f32> {
    match nbt.get(&key.into()) {
        Some(Tag::Float(v)) => Some(f32::from_bits(*v)),
        Some(Tag::Double(v)) => Some(f64::from_bits(*v) as f32),
        Some(Tag::Int(v)) => Some(*v as f32),
        _ => None,
    }
}

/// Read a UTF-8 string from NBT.
pub fn nbt_str(nbt: &Compound, key: &str) -> Option<String> {
    match nbt.get(&key.into()) {
        Some(Tag::String(s)) => Some(s.to_string_lossy()),
        _ => None,
    }
}

/// Read a boolean from NBT (`Tag::Byte != 0`).
pub fn nbt_bool(nbt: &Compound, key: &str) -> Option<bool> {
    match nbt.get(&key.into()) {
        Some(Tag::Byte(v)) => Some(*v != 0),
        _ => None,
    }
}

/// Read a named block-state property string via `block_state_nbt`.
pub fn state_prop(host: &dyn Host, state: BlockState, key: &str) -> Option<String> {
    let nbt = host.block_state_nbt(state)?;
    let props = match nbt.get(&"Properties".into()) {
        Some(Tag::Compound(c)) => c,
        _ => return None,
    };
    match props.get(&key.into()) {
        Some(Tag::String(s)) => Some(s.to_string_lossy()),
        _ => None,
    }
}

/// Map `rules::Direction` to Horizon `mod_api::Direction`.
pub fn to_api_dir(dir: crate::rules::Direction) -> Direction {
    match dir {
        crate::rules::Direction::Down => Direction::Down,
        crate::rules::Direction::Up => Direction::Up,
        crate::rules::Direction::North => Direction::North,
        crate::rules::Direction::South => Direction::South,
        crate::rules::Direction::East => Direction::East,
        crate::rules::Direction::West => Direction::West,
    }
}

/// Map Horizon `mod_api::Direction` to `rules::Direction`.
pub fn from_api_dir(dir: Direction) -> crate::rules::Direction {
    match dir {
        Direction::Down => crate::rules::Direction::Down,
        Direction::Up => crate::rules::Direction::Up,
        Direction::North => crate::rules::Direction::North,
        Direction::South => crate::rules::Direction::South,
        Direction::East => crate::rules::Direction::East,
        Direction::West => crate::rules::Direction::West,
    }
}
