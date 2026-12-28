//! Thin helpers bridging Chipped domain rules and Horizon host traits.
use mod_api::*;

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Read the namespaced id of a `BlockKey`.
pub fn block_id(host: &dyn Host, key: BlockKey) -> String {
    key.id(host)
}

/// Read the namespaced id of an `ItemStack`.
pub fn stack_id(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host)
}

/// Create a plain `ItemStack` of `count` items by namespaced id.
pub fn make_stack(host: &dyn Host, id: &str, count: u32) -> Option<ItemStack> {
    let ident = Identifier::parse(id).ok()?;
    let key = host.item_key(&ident)?;
    ItemStack::new(key, count)
}

/// Return a player's main-hand stack if non-empty.
pub fn main_hand_stack(host: &dyn Host, player: u128) -> Option<ItemStack> {
    let entity = host.player(player)?.entity();
    let living = host.living(entity)?;
    living.hand_item(host, Hand::Main)
}

/// Replace the player's main-hand stack, or return false if unavailable.
pub fn set_main_hand(host: &mut dyn ServerHost, player: u128, stack: Option<ItemStack>) -> bool {
    let Some(entity) = host.player(player).map(PlayerRef::entity) else {
        return false;
    };
    let Some(living) = host.living(entity) else {
        return false;
    };
    living.set_hand_item(host, Hand::Main, stack).unwrap_or(false)
}

/// Give `stack` to a player via the `ENTITY_ITEMS` capability transaction; returns leftovers.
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
    resource.to_stack(count - inserted.min(count))
}

/// Replace ALL stacks matching `source_id` across a player's inventory with `target_id`.
/// Returns the total number of items converted.
pub fn replace_all_matching(
    host: &mut dyn ServerHost,
    player: u128,
    source_id: &str,
    target_id: &str,
) -> u32 {
    let Ok(target_ident) = Identifier::parse(target_id) else {
        return 0;
    };
    let Some(target_key) = host.item_key(&target_ident) else {
        return 0;
    };
    let Some(target_stack) = ItemStack::new(target_key, 1) else {
        return 0;
    };
    let Some(entity) = host.player(player).map(PlayerRef::entity) else {
        return 0;
    };
    let Some(items) = entity.capability(host, &ENTITY_ITEMS, ()) else {
        return 0;
    };
    let target_res = ItemResource::of(&target_stack);
    let mut converted: u32 = 0;
    let slot_count = items.size(host);
    for slot in 0..slot_count {
        let Some(res) = items.resource(host, slot) else {
            continue;
        };
        if res.item().id(host) != source_id {
            continue;
        }
        let amount = items.amount(host, slot);
        if amount == 0 {
            continue;
        }
        let done = host
            .transaction(|host, tx| {
                let taken = items.extract(host, tx, slot, &res, amount);
                if taken == 0 {
                    return Ok::<u32, ()>(0);
                }
                let put = items.insert(host, tx, slot, &target_res, taken);
                if put < taken {
                    // Refund any remainder that couldn't fit into the slot.
                    let _ = items.insert_any(host, tx, &target_res, taken - put);
                }
                Ok(taken)
            })
            .unwrap_or(0);
        converted = converted.saturating_add(done);
    }
    converted
}

/// Set a block state by id at `pos`.
pub fn set_block(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], name: &str) -> bool {
    let Some(state) = host.block_state_id(name) else {
        return false;
    };
    level
        .set_block(
            host,
            pos,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        )
        .unwrap_or(false)
}
