//! Thin helpers bridging pure `rules` and Horizon host traits.

use crate::rules::{
    DEFAULT_ENERGY_LIMIT, NBT_DELETED_ITEMS, NBT_ENERGY_LIMIT, NBT_ENERGY_VOIDED_FE,
    NBT_FLUID_FILTER, NBT_FLUID_WHITELIST, NBT_FLUIDS_VOIDED_MB, NBT_ITEM_FILTER,
    NBT_ITEM_WHITELIST, NBT_ITEMS_VOIDED, NBT_USE_ENERGY_LIMIT, TrashCanKind, TrashCanState,
    decode_deleted_items, encode_deleted_items, FilterList,
};
use mod_api::*;

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Reply via command feedback (works for both players and console).
pub fn feedback(host: &mut dyn ServerHost, text: impl Into<String>) {
    let _ = host.commands().feedback(Text::literal(text.into()));
}

/// Resolve the `TrashCanKind` of a loaded block entity, if it is one of ours.
pub fn kind_of_entity(host: &dyn Host, entity: BlockEntityRef) -> Option<TrashCanKind> {
    let key = entity.kind(host)?;
    #[cfg(not(test))]
    let id = key.id(host);
    #[cfg(test)]
    let id = mod_api::__private::block_entity_type_name(key)
        .map(str::to_owned)
        .unwrap_or_else(|| key.id(host));
    TrashCanKind::from_id(&id)
}

/// Resolve a `DimensionKey` to its canonical dimension id.
pub fn dimension_id_of(host: &dyn Host, key: DimensionKey) -> Option<String> {
    #[cfg(not(test))]
    {
        key.id(host)
    }
    #[cfg(test)]
    {
        mod_api::__private::dimension_id(key)
            .map(str::to_owned)
            .or_else(|| key.id(host))
    }
}

/// Read `TrashCanState` from a saved NBT compound.
pub fn read_state(kind: TrashCanKind, nbt: &Compound) -> TrashCanState {
    let mut state = TrashCanState::new(kind);
    if kind.handles_items() {
        let wl = read_bool(nbt, NBT_ITEM_WHITELIST, false);
        let raw = read_string(nbt, NBT_ITEM_FILTER);
        state.item_filter = FilterList::decode(&raw, wl);
        state.deleted_items = decode_deleted_items(&read_string(nbt, NBT_DELETED_ITEMS));
        state.items_voided = read_u64(nbt, NBT_ITEMS_VOIDED, 0);
    }
    if kind.handles_fluids() {
        let wl = read_bool(nbt, NBT_FLUID_WHITELIST, false);
        let raw = read_string(nbt, NBT_FLUID_FILTER);
        state.fluid_filter = FilterList::decode(&raw, wl);
        state.fluids_voided_mb = read_u64(nbt, NBT_FLUIDS_VOIDED_MB, 0);
    }
    if kind.handles_energy() {
        let limit = read_i64(nbt, NBT_ENERGY_LIMIT, i64::from(DEFAULT_ENERGY_LIMIT));
        state.energy.set_limit(limit);
        state.energy.limited = read_bool(nbt, NBT_USE_ENERGY_LIMIT, false);
        state.energy_voided_fe = read_u64(nbt, NBT_ENERGY_VOIDED_FE, 0);
    }
    state
}

/// Serialize `TrashCanState` into an NBT compound suitable for `merge_data`.
pub fn write_state(state: &TrashCanState) -> Compound {
    let mut out = Compound::new();
    if state.kind.handles_items() {
        out.insert(
            NBT_ITEM_WHITELIST.into(),
            Tag::Byte(if state.item_filter.whitelist { 1 } else { 0 }),
        );
        out.insert(NBT_ITEM_FILTER.into(), Tag::String(state.item_filter.encode().as_str().into()));
        out.insert(
            NBT_DELETED_ITEMS.into(),
            Tag::String(encode_deleted_items(&state.deleted_items).as_str().into()),
        );
        out.insert(NBT_ITEMS_VOIDED.into(), Tag::Long(state.items_voided as i64));
    }
    if state.kind.handles_fluids() {
        out.insert(
            NBT_FLUID_WHITELIST.into(),
            Tag::Byte(if state.fluid_filter.whitelist { 1 } else { 0 }),
        );
        out.insert(NBT_FLUID_FILTER.into(), Tag::String(state.fluid_filter.encode().as_str().into()));
        out.insert(
            NBT_FLUIDS_VOIDED_MB.into(),
            Tag::Long(state.fluids_voided_mb as i64),
        );
    }
    if state.kind.handles_energy() {
        out.insert(NBT_ENERGY_LIMIT.into(), Tag::Int(state.energy.limit as i32));
        out.insert(
            NBT_USE_ENERGY_LIMIT.into(),
            Tag::Byte(if state.energy.limited { 1 } else { 0 }),
        );
        out.insert(
            NBT_ENERGY_VOIDED_FE.into(),
            Tag::Long(state.energy_voided_fe as i64),
        );
    }
    out
}

/// Load a trash can's state from a live `BlockEntityRef`.
pub fn load_entity_state(host: &dyn Host, entity: BlockEntityRef, kind: TrashCanKind) -> TrashCanState {
    match entity.data(host) {
        Some(data) => read_state(kind, &data),
        None => TrashCanState::new(kind),
    }
}

/// Persist a trash can's state into its block entity NBT (participates in transactions).
pub fn save_entity_state(host: &mut dyn ServerHost, entity: BlockEntityRef, state: &TrashCanState) -> bool {
    entity.merge_data(host, write_state(state)).is_ok()
}

/// Return a canonical item id for an `ItemResource`.
pub fn item_resource_id(host: &dyn Host, resource: &ItemResource) -> String {
    resource.item().id(host)
}

/// Return a canonical fluid id for a `FluidResource`.
pub fn fluid_resource_id(host: &dyn Host, resource: &FluidResource) -> Option<String> {
    let key = resource.fluid().key()?;
    #[cfg(not(test))]
    let id = key.id(host);
    #[cfg(test)]
    let id = mod_api::__private::fluid_id(key)
        .map(str::to_owned)
        .unwrap_or_else(|| key.id(host));
    (!id.is_empty()).then_some(id)
}

/// Produce a deterministic key for component/damage matching when merging deleted items.
pub fn components_key(stack: &ItemStack) -> String {
    let damage = stack.damage();
    let comp = stack
        .components()
        .map(|c| format!("{:?}", c.as_nbt()))
        .unwrap_or_default();
    if damage == 0 && comp.is_empty() {
        String::new()
    } else {
        format!("d={damage};c={comp}")
    }
}

/// Return an item's max stack size (defaulting to 64 when unavailable).
pub fn max_stack_of(host: &dyn Host, stack: &ItemStack) -> u32 {
    host.max_stack_size(stack.item()).unwrap_or(64).max(1)
}

/// Give `count` of `item_id` to `player` via `ENTITY_ITEMS`. Returns how many fit.
pub fn give_item(host: &mut dyn ServerHost, player: u128, item_id: &str, count: u32) -> u32 {
    if count == 0 {
        return 0;
    }
    let Ok(parsed) = Identifier::parse(item_id) else {
        return 0;
    };
    let Some(item_key) = host.item_key(&parsed) else {
        return 0;
    };
    let Some(stack) = ItemStack::new(item_key, count) else {
        return 0;
    };
    let Some(entity) = host.player(player).map(PlayerRef::entity) else {
        return 0;
    };
    let Some(items) = entity.capability(host, &ENTITY_ITEMS, ()) else {
        return 0;
    };
    let resource = ItemResource::of(&stack);
    host.transaction(|host, tx| Ok::<u32, ()>(items.insert_any(host, tx, &resource, count)))
        .unwrap_or(0)
}

/// Read an integer tag as `i64`.
fn read_i64(nbt: &Compound, key: &str, default: i64) -> i64 {
    match nbt.get(&key.into()) {
        Some(Tag::Long(v)) => *v,
        Some(Tag::Int(v)) => i64::from(*v),
        Some(Tag::Short(v)) => i64::from(*v),
        Some(Tag::Byte(v)) => i64::from(*v),
        _ => default,
    }
}

fn read_u64(nbt: &Compound, key: &str, default: u64) -> u64 {
    u64::try_from(read_i64(nbt, key, default as i64)).unwrap_or(default)
}

fn read_bool(nbt: &Compound, key: &str, default: bool) -> bool {
    match nbt.get(&key.into()) {
        Some(Tag::Byte(v)) => *v != 0,
        Some(Tag::Int(v)) => *v != 0,
        _ => default,
    }
}

fn read_string(nbt: &Compound, key: &str) -> String {
    match nbt.get(&key.into()) {
        Some(Tag::String(s)) => s.to_string_lossy(),
        _ => String::new(),
    }
}
