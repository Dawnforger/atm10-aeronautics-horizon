//! Thin helpers bridging pure CDP rules and Horizon host traits.

use mod_api::*;

/// Set a block state by id string (`"create_dragons_plus:dragon_breath_cauldron[level=1]"`) at `pos`.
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

/// Build an `ItemStack` of `count` plain items by registry id.
pub fn stack(host: &dyn Host, item_id: &str, count: u32) -> Option<ItemStack> {
    let ident = Identifier::parse_namespaced(item_id)?;
    let key = host.item_key(&ident)?;
    ItemStack::new(key, count)
}

/// Return the registry id of an `ItemStack`, if resolved.
pub fn item_id(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host).to_owned()
}

/// Look up a player's `LivingRef`.
pub fn living(host: &dyn Host, player: u128) -> Option<LivingRef> {
    let entity = host.player(player)?.entity();
    host.living(entity)
}

/// Whether `player` is currently crouching/sneaking.
pub fn is_sneaking(host: &dyn Host, player: u128) -> bool {
    host.player(player)
        .and_then(|p| p.entity().is_crouching(host))
        .unwrap_or(false)
}

/// Give `item` to `player`.
pub fn give_or_ignore(host: &mut dyn ServerHost, player: u128, item: ItemStack) {
    if let Some(p) = host.player(player) {
        let _ = p.give_stack(host, item);
    }
}

/// Exchange one held item in `hand` for `replacement` (respects creative mode).
pub fn exchange_one(
    host: &mut dyn ServerHost,
    player: u128,
    hand: Hand,
    held: &ItemStack,
    replacement: ItemStack,
) -> bool {
    let is_creative = host
        .player(player)
        .and_then(|p| p.is_creative(host))
        .unwrap_or(false);
    if is_creative {
        return true;
    }
    let Some(liv) = living(host, player) else {
        return false;
    };
    if held.count() <= 1 {
        liv.set_hand_item(host, hand, Some(replacement))
            .is_ok_and(|changed| changed)
    } else {
        let left = held.clone().shrink(1);
        let ok = liv
            .set_hand_item(host, hand, left)
            .is_ok_and(|changed| changed);
        if ok {
            give_or_ignore(host, player, replacement);
        }
        ok
    }
}

/// Parse a Horizon `Direction` from a cardinal horizontal facing string.
pub fn parse_direction(name: &str) -> Option<Direction> {
    match name {
        "north" => Some(Direction::North),
        "south" => Some(Direction::South),
        "west" => Some(Direction::West),
        "east" => Some(Direction::East),
        "up" => Some(Direction::Up),
        "down" => Some(Direction::Down),
        _ => None,
    }
}

/// Convert a face normal `[dx, dy, dz]` from `BlockHit::face` to a `Direction`.
pub fn face_to_direction(face: [i32; 3]) -> Option<Direction> {
    match face {
        [0, -1, 0] => Some(Direction::Down),
        [0, 1, 0] => Some(Direction::Up),
        [0, 0, -1] => Some(Direction::North),
        [0, 0, 1] => Some(Direction::South),
        [-1, 0, 0] => Some(Direction::West),
        [1, 0, 0] => Some(Direction::East),
        _ => None,
    }
}

/// Attempt to transfer fluid between `player`'s `hand` item and the block handler at `target_pos`
/// on `target_side`, honoring Create: Dragons Plus's Fluid Hatch sneak priority:
/// - normal click: empty item -> tank first, else fill item <- tank
/// - sneak click: fill item <- tank first, else empty item -> tank
pub fn interact_hatch_with_tank(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    hand: Hand,
    level: LevelRef,
    target_pos: [i32; 3],
    target_side: Option<Direction>,
    sneaking: bool,
) -> bool {
    let Some(tank) = level.capability(host, &FLUIDS, target_pos, target_side) else {
        return false;
    };
    let place = ItemPlace::PlayerHand { player: player.uuid(), hand };
    let Some(item_handler) = place.capability(host, &ITEM_FLUIDS) else {
        return false;
    };

    let try_empty = |host: &mut dyn ServerHost| -> bool {
        let amt = item_handler.amount(host, 0);
        if amt == 0 {
            return false;
        }
        let moved = host
            .transaction(|host, tx| {
                move_resources(host, &item_handler, &tank, |_| true, amt, tx)
            })
            .unwrap_or(0);
        moved > 0
    };

    let try_fill = |host: &mut dyn ServerHost| -> bool {
        let tank_slots = tank.size(host);
        for slot in 0..tank_slots {
            let amt = tank.amount(host, slot);
            if amt == 0 {
                continue;
            }
            let moved = host
                .transaction(|host, tx| {
                    move_resources(host, &tank, &item_handler, |_| true, amt, tx)
                })
                .unwrap_or(0);
            if moved > 0 {
                return true;
            }
        }
        false
    };

    if sneaking {
        try_fill(host) || try_empty(host)
    } else {
        try_empty(host) || try_fill(host)
    }
}
