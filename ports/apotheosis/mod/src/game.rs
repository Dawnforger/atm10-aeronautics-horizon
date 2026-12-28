//! Thin helpers bridging Apotheosis pure rules (`rules.rs`) and Horizon host traits.

use crate::rules::{
    self, AffixItemData, AttributeOp, GemData, LootCategory, Purity, Rarity, RolledAffix,
};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

pub const AFFIX_COMPONENT: &str = "apotheosis:affix_data";
pub const GEM_COMPONENT: &str = "apotheosis:gem_data";
pub const CHARM_COMPONENT: &str = "apotheosis:potion_charm";

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Cached registry names for fast id <-> key resolution.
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

pub fn item_name(host: &dyn Host, item: ItemKey) -> &'static str {
    names(host).items.get(&item).copied().unwrap_or("")
}

pub fn known_item_name(item: ItemKey) -> &'static str {
    NAMES
        .get()
        .and_then(|n| n.items.get(&item).copied())
        .unwrap_or("")
}

pub fn stack_id(host: &dyn Host, stack: &ItemStack) -> &'static str {
    item_name(host, stack.item())
}

pub fn item_key(host: &dyn Host, item_id: &str) -> Option<ItemKey> {
    names(host).item_keys.get(item_id).copied()
}

pub fn make_stack(host: &dyn Host, item_id: &str, count: u32) -> Option<ItemStack> {
    ItemStack::new(item_key(host, item_id)?, count)
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Insert `stack` into `player`'s inventory using a transaction. Returns leftover stack if any.
pub fn give(host: &mut dyn ServerHost, player: u128, stack: ItemStack) -> Option<ItemStack> {
    let entity = host.player(player).map(PlayerRef::entity)?;
    let Some(items) = entity.capability(host, &ENTITY_ITEMS, ()) else {
        return Some(stack);
    };
    let resource = ItemResource::of(&stack);
    let count = stack.count();
    let went = host
        .transaction(|host, tx| Ok::<u32, ()>(items.insert_any(host, tx, &resource, count)))
        .unwrap_or(0);
    resource.to_stack(count.saturating_sub(went.min(count)))
}

pub fn living(host: &dyn Host, player: u128) -> Option<LivingRef> {
    let entity = host.player(player)?.entity();
    host.living(entity)
}

pub fn hand_item(host: &dyn Host, player: u128, hand: Hand) -> Option<ItemStack> {
    living(host, player)?.hand_item(host, hand)
}

pub fn set_hand_item(host: &mut dyn ServerHost, player: u128, hand: Hand, stack: Option<ItemStack>) -> bool {
    let Some(liv) = living(host, player) else {
        return false;
    };
    liv.set_hand_item(host, hand, stack).unwrap_or(false)
}

pub fn summon(
    host: &mut dyn ServerHost,
    dimension: &str,
    kind: &str,
    at: [f64; 3],
    nbt: Compound,
) -> Option<u32> {
    host.summon(dimension, kind, at, nbt)
}

/// Generic NBT-backed component wrapper mirroring Occultism's `game::Nbt`.
pub struct Nbt(pub &'static str);

impl Component for Nbt {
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

pub fn get_compound(stack: &ItemStack, key: &'static str) -> Option<Compound> {
    match stack.get(&Nbt(key))? {
        Tag::Compound(c) => Some(c),
        _ => None,
    }
}

pub fn set_compound(stack: &mut ItemStack, key: &'static str, c: Compound) {
    let _ = stack.set(&Nbt(key), Tag::Compound(c));
}

pub fn nbt_str(c: &Compound, k: &str) -> Option<String> {
    match c.get(&k.into()) {
        Some(Tag::String(s)) => Some(s.to_string_lossy()),
        _ => None,
    }
}

pub fn nbt_u32(c: &Compound, k: &str) -> Option<u32> {
    match c.get(&k.into()) {
        Some(Tag::Int(v)) => Some((*v).max(0) as u32),
        Some(Tag::Short(v)) => Some((*v).max(0) as u32),
        Some(Tag::Byte(v)) => Some((*v).max(0) as u32),
        _ => None,
    }
}

pub fn nbt_f32(c: &Compound, k: &str) -> Option<f32> {
    match c.get(&k.into()) {
        Some(Tag::Float(v)) => Some(f32::from_bits(*v)),
        Some(Tag::Double(v)) => Some(f64::from_bits(*v) as f32),
        _ => None,
    }
}

pub fn nbt_bool(c: &Compound, k: &str) -> Option<bool> {
    match c.get(&k.into()) {
        Some(Tag::Byte(v)) => Some(*v != 0),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// AffixItemData & GemData NBT serialization
// ---------------------------------------------------------------------------

pub fn read_affix_data(stack: &ItemStack) -> Option<AffixItemData> {
    let c = get_compound(stack, AFFIX_COMPONENT)?;
    let rarity = Rarity::parse(&nbt_str(&c, "rarity")?)?;
    let name = nbt_str(&c, "name").unwrap_or_else(|| rarity.display_name().to_string());
    let sockets = nbt_u32(&c, "sockets").unwrap_or(0);
    let durability_bonus = nbt_f32(&c, "durability_bonus").unwrap_or(0.0);

    let mut affixes = Vec::new();
    if let Some(Tag::List(list)) = c.get(&"affixes".into()) {
        for tag in list {
            if let Tag::Compound(ac) = tag
                && let Some(id) = nbt_str(ac, "id")
            {
                affixes.push(RolledAffix {
                    id,
                    level: nbt_f32(ac, "level").unwrap_or(0.5),
                });
            }
        }
    }

    let mut socketed_gems = Vec::new();
    if let Some(Tag::List(list)) = c.get(&"gems".into()) {
        for tag in list {
            if let Tag::Compound(gc) = tag
                && let Some(id) = nbt_str(gc, "id")
                && let Some(purity) = nbt_str(gc, "purity").and_then(|s| Purity::parse(&s))
            {
                socketed_gems.push(GemData { id, purity });
            }
        }
    }

    Some(AffixItemData {
        rarity,
        name,
        sockets,
        affixes,
        socketed_gems,
        durability_bonus,
    })
}

pub fn write_affix_data(stack: &mut ItemStack, data: &AffixItemData) {
    let mut c = Compound::new();
    c.insert("rarity".into(), Tag::String(data.rarity.short_id().into()));
    c.insert("name".into(), Tag::String(data.name.as_str().into()));
    c.insert("sockets".into(), Tag::Int(data.sockets as i32));
    c.insert(
        "durability_bonus".into(),
        Tag::Float(data.durability_bonus.to_bits()),
    );

    let affix_tags: Vec<Tag> = data
        .affixes
        .iter()
        .map(|a| {
            let mut ac = Compound::new();
            ac.insert("id".into(), Tag::String(a.id.as_str().into()));
            ac.insert("level".into(), Tag::Float(a.level.to_bits()));
            Tag::Compound(ac)
        })
        .collect();
    c.insert("affixes".into(), Tag::List(affix_tags));

    let gem_tags: Vec<Tag> = data
        .socketed_gems
        .iter()
        .map(|g| {
            let mut gc = Compound::new();
            gc.insert("id".into(), Tag::String(g.id.as_str().into()));
            gc.insert("purity".into(), Tag::String(g.purity.id().into()));
            Tag::Compound(gc)
        })
        .collect();
    c.insert("gems".into(), Tag::List(gem_tags));

    set_compound(stack, AFFIX_COMPONENT, c);
}

pub fn read_gem_data(stack: &ItemStack) -> Option<GemData> {
    let c = get_compound(stack, GEM_COMPONENT)?;
    let id = nbt_str(&c, "id")?;
    let purity = nbt_str(&c, "purity")
        .and_then(|s| Purity::parse(&s))
        .unwrap_or(Purity::Cracked);
    Some(GemData { id, purity })
}

pub fn write_gem_data(stack: &mut ItemStack, gem: &GemData) {
    let mut c = Compound::new();
    c.insert("id".into(), Tag::String(gem.id.as_str().into()));
    c.insert("purity".into(), Tag::String(gem.purity.id().into()));
    set_compound(stack, GEM_COMPONENT, c);
}

pub fn make_gem_stack(host: &dyn Host, gem: &GemData) -> Option<ItemStack> {
    let mut s = make_stack(host, "apotheosis:gem", 1)?;
    write_gem_data(&mut s, gem);
    Some(s)
}

pub fn is_charm_enabled(stack: &ItemStack) -> bool {
    get_compound(stack, CHARM_COMPONENT)
        .and_then(|c| nbt_bool(&c, "enabled"))
        .unwrap_or(false)
}

pub fn set_charm_enabled(stack: &mut ItemStack, enabled: bool) {
    let mut c = get_compound(stack, CHARM_COMPONENT).unwrap_or_default();
    c.insert("enabled".into(), Tag::Byte(i8::from(enabled)));
    if nbt_str(&c, "effect").is_none() {
        c.insert("effect".into(), Tag::String("minecraft:speed".into()));
    }
    set_compound(stack, CHARM_COMPONENT, c);
}

pub fn to_api_op(op: AttributeOp) -> AttributeOperation {
    match op {
        AttributeOp::AddValue => AttributeOperation::AddValue,
        AttributeOp::AddMultipliedBase => AttributeOperation::AddMultipliedBase,
        AttributeOp::AddMultipliedTotal => AttributeOperation::AddMultipliedTotal,
    }
}

pub fn slot_group_for(category: LootCategory) -> EquipmentSlotGroup {
    match category {
        LootCategory::Helmet => EquipmentSlotGroup::Head,
        LootCategory::Chestplate => EquipmentSlotGroup::Chest,
        LootCategory::Leggings => EquipmentSlotGroup::Legs,
        LootCategory::Boots => EquipmentSlotGroup::Feet,
        LootCategory::Shield => EquipmentSlotGroup::OffHand,
        _ => EquipmentSlotGroup::MainHand,
    }
}

/// Choose a clean starter base item ID for rolling dropped affix gear.
pub fn random_base_item_for_rarity(rarity: Rarity, rng: &mut rules::Rng) -> &'static str {
    let pool: &[&str] = match rarity {
        Rarity::Common => &[
            "minecraft:iron_sword",
            "minecraft:iron_axe",
            "minecraft:iron_pickaxe",
            "minecraft:iron_helmet",
            "minecraft:iron_chestplate",
            "minecraft:iron_leggings",
            "minecraft:iron_boots",
            "minecraft:bow",
            "minecraft:shield",
        ],
        Rarity::Uncommon | Rarity::Rare => &[
            "minecraft:iron_sword",
            "minecraft:diamond_sword",
            "minecraft:diamond_axe",
            "minecraft:diamond_pickaxe",
            "minecraft:iron_chestplate",
            "minecraft:diamond_helmet",
            "minecraft:diamond_leggings",
            "minecraft:diamond_boots",
            "minecraft:bow",
            "minecraft:crossbow",
            "minecraft:shield",
        ],
        Rarity::Epic | Rarity::Mythic => &[
            "minecraft:diamond_sword",
            "minecraft:netherite_sword",
            "minecraft:diamond_axe",
            "minecraft:netherite_pickaxe",
            "minecraft:diamond_helmet",
            "minecraft:diamond_chestplate",
            "minecraft:diamond_leggings",
            "minecraft:diamond_boots",
            "minecraft:trident",
            "minecraft:crossbow",
            "minecraft:shield",
        ],
    };
    pool[(rng.next_u64() as usize) % pool.len()]
}
