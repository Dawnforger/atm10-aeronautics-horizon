//! Thin helpers bridging pure `rules` and Horizon `mod_api` host traits.

use crate::rules::{
    self, Dir, Distribution, FilterMode, PipeData, PipeKind, RedstoneMode, Upgrade,
};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// Lock a mutex recovering cleanly from poison.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Cached bidirectional item registry name lookups.
pub struct Names {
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

/// Look up an item's namespaced id string (empty if unknown).
pub fn item_name(host: &dyn Host, item: ItemKey) -> &'static str {
    names(host).items.get(&item).copied().unwrap_or("")
}

/// Look up a stack's item id string.
pub fn stack_id(host: &dyn Host, stack: &ItemStack) -> &'static str {
    item_name(host, stack.item())
}

/// Create a plain stack of `count` items by id.
pub fn make_stack(host: &dyn Host, item_id: &str, count: u32) -> Option<ItemStack> {
    let key = names(host).item_keys.get(item_id).copied()?;
    ItemStack::new(key, count)
}

/// Convert `rules::Dir` to `mod_api::Direction`.
pub const fn to_api_dir(d: Dir) -> Direction {
    match d {
        Dir::Down => Direction::Down,
        Dir::Up => Direction::Up,
        Dir::North => Direction::North,
        Dir::South => Direction::South,
        Dir::West => Direction::West,
        Dir::East => Direction::East,
    }
}

/// Convert a `[i32; 3]` hit face normal vector to `rules::Dir`.
pub const fn dir_from_normal(n: [i32; 3]) -> Dir {
    match n {
        [0, -1, 0] => Dir::Down,
        [0, 1, 0] => Dir::Up,
        [0, 0, -1] => Dir::North,
        [0, 0, 1] => Dir::South,
        [-1, 0, 0] => Dir::West,
        [1, 0, 0] => Dir::East,
        _ => Dir::Up,
    }
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Give an item stack to a player via `ENTITY_ITEMS` (best-effort).
pub fn give_player(host: &mut dyn ServerHost, player: u128, stack: ItemStack) -> bool {
    let Some(entity) = host.player(player).map(PlayerRef::entity) else {
        return false;
    };
    let Some(items) = entity.capability(host, &ENTITY_ITEMS, ()) else {
        return false;
    };
    let resource = ItemResource::of(&stack);
    let count = stack.count();
    let went = host
        .transaction(|host, tx| Ok::<u32, ()>(items.insert_any(host, tx, &resource, count)))
        .unwrap_or(0);
    went > 0
}

/// Read the block ID at `pos` in the current level.
pub fn block_id_at(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    let state = level.block_state(host, pos)?;
    let full = host.block_state_string(state)?;
    let base = full.split('[').next().unwrap_or(&full);
    if base.is_empty() {
        None
    } else {
        Some(base.to_owned())
    }
}

/// Update one boolean block state property at `pos`.
pub fn set_bool_prop(host: &mut dyn ServerHost, pos: [i32; 3], key: &str, value: bool) {
    let _ = host.set_block_property(pos, key, if value { "true" } else { "false" });
}

/// Check if a block at `pos` exposes any capability compatible with the given pipe block.
pub fn neighbor_has_any_cap(
    host: &mut dyn ServerHost,
    level: LevelRef,
    neighbor_pos: [i32; 3],
    access_face: Dir,
    pipe_block_id: &str,
) -> bool {
    let face = Some(to_api_dir(access_face));
    for &kind in PipeKind::for_block(pipe_block_id) {
        if has_capability_for(host, level, neighbor_pos, face, kind) {
            return true;
        }
    }
    false
}

/// Check whether `(pos, face)` exposes the Horizon capability for `kind`.
pub fn has_capability_for(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    face: Option<Direction>,
    kind: PipeKind,
) -> bool {
    match kind {
        PipeKind::Item => level.capability(host, &ITEMS, pos, face).is_some(),
        PipeKind::Fluid => level.capability(host, &FLUIDS, pos, face).is_some(),
        PipeKind::Energy => level.capability(host, &ENERGY, pos, face).is_some(),
        // Horizon 0342a42 has no built-in chemical/gas capability yet (Mekanism gap).
        PipeKind::Gas => false,
    }
}

/// Persist `PipeData` into a block entity NBT compound under key `"pipez_data"`.
pub fn write_pipe_nbt(nbt: &mut Compound, data: &PipeData) {
    nbt.insert(
        "pipez_data".into(),
        Tag::String(data.encode_compact().as_str().into()),
    );
}

/// Restore `PipeData` from a block entity NBT compound, or return defaults.
pub fn read_pipe_nbt(nbt: &Compound, block_id: &str) -> PipeData {
    match nbt.get(&"pipez_data".into()) {
        Some(Tag::String(s)) => PipeData::decode_compact(&s.to_string_lossy(), block_id),
        _ => PipeData::new_for_block(block_id),
    }
}

/// Execute one item transfer step from `(source_pos, source_access)` to ordered `dests`.
pub fn transfer_items(
    host: &mut dyn ServerHost,
    level: LevelRef,
    source_pos: [i32; 3],
    source_access: Dir,
    max_amount: u32,
    upgrade: Option<Upgrade>,
    filter_mode: FilterMode,
    filters: &[rules::FilterRule],
    dests: &[rules::Destination],
    order: &[usize],
) -> u32 {
    if max_amount == 0 || order.is_empty() {
        return 0;
    }
    let Some(src) = level.capability(host, &ITEMS, source_pos, Some(to_api_dir(source_access)))
    else {
        return 0;
    };
    let slots = src.size(host);
    let mut moved_total = 0u32;

    for slot in 0..slots {
        if moved_total >= max_amount {
            break;
        }
        let Some(res) = src.resource(host, slot) else {
            continue;
        };
        let avail = src.amount(host, slot);
        if avail == 0 {
            continue;
        }
        let item_id = stack_id(host, res.as_stack()).to_owned();
        let has_extra = res
            .as_stack()
            .components()
            .is_some_and(|c| !c.as_nbt().is_empty())
            || res.as_stack().damage() > 0;
        let item_key = res.as_stack().item();

        // Collect matching tags lazily only when a tag filter exists.
        let tag_strings: Vec<String> = {
            let tags = host.tags();
            filters
                .iter()
                .filter_map(|f| f.target.strip_prefix('#'))
                .filter(|tag| {
                    Identifier::parse(tag)
                        .ok()
                        .and_then(|id| tags.key(&id))
                        .and_then(|tk| tags.is_in_tag(item_key, tk))
                        .unwrap_or(false)
                })
                .map(str::to_owned)
                .collect()
        };
        let tag_refs: Vec<&str> = tag_strings.iter().map(String::as_str).collect();

        for &idx in order {
            if moved_total >= max_amount {
                break;
            }
            let dest = dests[idx];
            if !rules::can_insert(
                upgrade,
                filter_mode,
                filters,
                &item_id,
                &tag_refs,
                has_extra,
                dest.target_pos,
                dest.access_face,
            ) {
                continue;
            }
            let Some(dst) =
                level.capability(host, &ITEMS, dest.target_pos, Some(to_api_dir(dest.access_face)))
            else {
                continue;
            };
            let want = (max_amount - moved_total).min(avail);
            let moved = host
                .transaction(|host, tx| {
                    let taken = src.extract(host, tx, slot, &res, want);
                    if taken == 0 {
                        return Ok(0u32);
                    }
                    let put = dst.insert_any(host, tx, &res, taken);
                    if put < taken {
                        // Put back whatever couldn't fit so nothing is lost.
                        let _ = src.insert(host, tx, slot, &res, taken - put);
                    }
                    Ok::<u32, ()>(put)
                })
                .unwrap_or(0);
            moved_total = moved_total.saturating_add(moved);
            if moved > 0 {
                break;
            }
        }
    }
    moved_total
}

/// Execute one fluid transfer step from `(source_pos, source_access)` to ordered `dests`.
pub fn transfer_fluids(
    host: &mut dyn ServerHost,
    level: LevelRef,
    source_pos: [i32; 3],
    source_access: Dir,
    max_amount: u32,
    upgrade: Option<Upgrade>,
    filter_mode: FilterMode,
    filters: &[rules::FilterRule],
    dests: &[rules::Destination],
    order: &[usize],
) -> u32 {
    if max_amount == 0 || order.is_empty() {
        return 0;
    }
    let Some(src) = level.capability(host, &FLUIDS, source_pos, Some(to_api_dir(source_access)))
    else {
        return 0;
    };
    let tanks = src.size(host);
    let mut moved_total = 0u32;

    for tank in 0..tanks {
        if moved_total >= max_amount {
            break;
        }
        let Some(res) = src.resource(host, tank) else {
            continue;
        };
        let avail = src.amount(host, tank);
        if avail == 0 {
            continue;
        }
        let fluid_id = res
            .to_stack(1)
            .fluid
            .key()
            .map(|k| k.id(host))
            .unwrap_or_default();
        let has_extra = false;
        let empty_tags: [&str; 0] = [];

        for &idx in order {
            if moved_total >= max_amount {
                break;
            }
            let dest = dests[idx];
            if !rules::can_insert(
                upgrade,
                filter_mode,
                filters,
                &fluid_id,
                &empty_tags,
                has_extra,
                dest.target_pos,
                dest.access_face,
            ) {
                continue;
            }
            let Some(dst) =
                level.capability(host, &FLUIDS, dest.target_pos, Some(to_api_dir(dest.access_face)))
            else {
                continue;
            };
            let want = (max_amount - moved_total).min(avail);
            let moved = host
                .transaction(|host, tx| {
                    let taken = src.extract(host, tx, tank, &res, want);
                    if taken == 0 {
                        return Ok(0u32);
                    }
                    let put = dst.insert_any(host, tx, &res, taken);
                    if put < taken {
                        let _ = src.insert(host, tx, tank, &res, taken - put);
                    }
                    Ok::<u32, ()>(put)
                })
                .unwrap_or(0);
            moved_total = moved_total.saturating_add(moved);
        }
    }
    moved_total
}

/// Execute one energy transfer step from `(source_pos, source_access)` to ordered `dests`.
pub fn transfer_energy(
    host: &mut dyn ServerHost,
    level: LevelRef,
    source_pos: [i32; 3],
    source_access: Dir,
    max_amount: u32,
    distribution: Distribution,
    dests: &[rules::Destination],
    order: &[usize],
) -> u32 {
    if max_amount == 0 || order.is_empty() {
        return 0;
    }
    let Some(src) = level.capability(host, &ENERGY, source_pos, Some(to_api_dir(source_access)))
    else {
        return 0;
    };
    let avail = src.amount(host).min(max_amount);
    if avail == 0 {
        return 0;
    }
    let quotas = if distribution == Distribution::RoundRobin && order.len() > 1 {
        rules::split_evenly(avail, order.len())
    } else {
        vec![avail; order.len()]
    };
    let mut moved_total = 0u32;
    for (qi, &idx) in order.iter().enumerate() {
        if moved_total >= max_amount {
            break;
        }
        let dest = dests[idx];
        let Some(dst) =
            level.capability(host, &ENERGY, dest.target_pos, Some(to_api_dir(dest.access_face)))
        else {
            continue;
        };
        let want = quotas[qi].min(max_amount - moved_total);
        if want == 0 {
            continue;
        }
        let moved = host
            .transaction(|host, tx| move_energy(host, &src, &dst, want, tx))
            .unwrap_or(0);
        moved_total = moved_total.saturating_add(moved);
    }
    moved_total
}

/// Apply a mode setting update (`redstone`, `distribution`, `filter_mode`) respecting upgrade gating.
pub fn apply_mode_setting(
    data: &mut PipeData,
    side: Dir,
    setting: &str,
    value: &str,
) -> Result<String, String> {
    let upgrade = data.upgrade;
    match setting.to_ascii_lowercase().as_str() {
        "redstone" | "rs" => {
            if !Upgrade::can_change_redstone_mode(upgrade) {
                return Err("Requires Basic Upgrade or higher to change redstone mode.".into());
            }
            let mode = RedstoneMode::parse(value)
                .ok_or_else(|| format!("Unknown redstone mode '{value}'."))?;
            for cfg in &mut data.configs[side.index()] {
                cfg.redstone_mode = mode;
            }
            Ok(format!("Set {} redstone mode to {}.", side.name(), mode.name()))
        }
        "distribution" | "dist" => {
            if !Upgrade::can_change_distribution_mode(upgrade) {
                return Err(
                    "Requires Improved Upgrade or higher to change distribution mode.".into(),
                );
            }
            let mode = Distribution::parse(value)
                .ok_or_else(|| format!("Unknown distribution mode '{value}'."))?;
            for cfg in &mut data.configs[side.index()] {
                cfg.distribution = mode;
            }
            Ok(format!(
                "Set {} distribution mode to {}.",
                side.name(),
                mode.name()
            ))
        }
        "filter_mode" | "filter" | "fm" => {
            if !Upgrade::can_change_filter(upgrade) {
                return Err("Requires Advanced Upgrade or higher to change filter mode.".into());
            }
            let mode = FilterMode::parse(value)
                .ok_or_else(|| format!("Unknown filter mode '{value}'."))?;
            for cfg in &mut data.configs[side.index()] {
                cfg.filter_mode = mode;
            }
            Ok(format!("Set {} filter mode to {}.", side.name(), mode.name()))
        }
        _ => Err(format!(
            "Unknown setting '{setting}'. Use redstone, distribution, or filter_mode."
        )),
    }
}
