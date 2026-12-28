//! Thin helpers bridging pure rules and Horizon host traits.

use crate::rules::{
    ChemicalStorage, ChemicalStorageVariant, STORAGE_COMPONENT_ID, STORAGE_DATA_KEY,
    STORAGE_VARIANT_KEY,
};
use mod_api::*;

/// A mod-owned data component read/written whole as NBT.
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

/// Returns a stack's canonical namespaced item ID.
pub fn item_id(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host)
}

/// Looks up an `ItemKey` by namespaced ID string.
pub fn find_item(host: &dyn Host, id: &str) -> Option<ItemKey> {
    let ident = Identifier::parse(id).ok()?;
    host.item_key(&ident)
}

/// Looks up the `LivingRef` for a player UUID.
pub fn living(host: &dyn ServerHost, player: u128) -> Option<LivingRef> {
    let entity = host.player(player)?.entity();
    host.living(entity)
}

/// Sends a plain chat message to a player if online.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Reads a `ChemicalStorage` from an `ItemStack`'s custom component, defaulting to empty.
pub fn read_storage(stack: &ItemStack, fallback_variant: ChemicalStorageVariant) -> ChemicalStorage {
    let Some(Tag::Compound(c)) = stack.get(&Nbt(STORAGE_COMPONENT_ID)) else {
        return ChemicalStorage::new(fallback_variant);
    };
    let variant = match c.get(&STORAGE_VARIANT_KEY.into()) {
        Some(Tag::String(s)) => {
            ChemicalStorageVariant::parse(&s.to_string_lossy()).unwrap_or(fallback_variant)
        }
        _ => fallback_variant,
    };
    let encoded = match c.get(&STORAGE_DATA_KEY.into()) {
        Some(Tag::String(s)) => s.to_string_lossy(),
        _ => String::new(),
    };
    ChemicalStorage::decode_contents(variant, &encoded)
}

/// Writes a `ChemicalStorage` into an `ItemStack`'s custom component.
pub fn write_storage(stack: &mut ItemStack, storage: &ChemicalStorage) {
    let mut c = Compound::new();
    c.insert(
        STORAGE_VARIANT_KEY.into(),
        Tag::String(storage.variant().name().into()),
    );
    c.insert(
        STORAGE_DATA_KEY.into(),
        Tag::String(storage.encode_contents().as_str().into()),
    );
    let _ = stack.set(&Nbt(STORAGE_COMPONENT_ID), Tag::Compound(c));
}

/// Gives a stack to a player through the `ENTITY_ITEMS` capability in a transaction.
pub fn give_item_by_id(host: &mut dyn ServerHost, player: u128, id: &str, count: u32) -> bool {
    let Some(key) = find_item(host, id) else {
        return false;
    };
    let Some(stack) = ItemStack::new(key, count) else {
        return false;
    };
    let Some(entity) = host.player(player).map(PlayerRef::entity) else {
        return false;
    };
    let Some(items) = entity.capability(host, &ENTITY_ITEMS, ()) else {
        return false;
    };
    let resource = ItemResource::of(&stack);
    let inserted = host
        .transaction(|host, tx| Ok::<u32, ()>(items.insert_any(host, tx, &resource, count)))
        .unwrap_or(0);
    inserted > 0
}
