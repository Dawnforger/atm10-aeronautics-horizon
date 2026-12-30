//! Thin helpers bridging pure `rules` and Horizon host traits.

use crate::rules::{
    self, ConduitCageConfig, EntitySelectionMode, MechanicalConduitState, NBT_AWAKENED_TIME,
    NBT_CONDUIT_EFFECTS, NBT_EFFECT_AMPLIFIERS, NBT_SELECTION_MODE,
};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Cached registry id lookup tables built once on first host access.
struct Names {
    items: HashMap<ItemKey, &'static str>,
    item_keys: HashMap<&'static str, ItemKey>,
    blocks: HashMap<BlockKey, &'static str>,
    entities: HashMap<EntityTypeKey, &'static str>,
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
        let blocks = host
            .block_keys()
            .into_iter()
            .map(|k| (k, leak(k.id(host))))
            .collect();
        let entities = host
            .entity_type_keys()
            .into_iter()
            .map(|k| (k, leak(k.id(host))))
            .collect();
        Names {
            items,
            item_keys,
            blocks,
            entities,
        }
    })
}

/// Item registry id (e.g. `minecraft:water_bucket`).
pub fn item_id(host: &dyn Host, stack: &ItemStack) -> &'static str {
    names(host)
        .items
        .get(&stack.item())
        .copied()
        .unwrap_or("")
}

/// Look up an `ItemKey` by string id.
pub fn item_key(host: &dyn Host, id: &str) -> Option<ItemKey> {
    names(host).item_keys.get(id).copied()
}

/// Create an `ItemStack` of `count` items if `id` exists.
pub fn make_stack(host: &dyn Host, id: &str, count: u32) -> Option<ItemStack> {
    ItemStack::new(item_key(host, id)?, count)
}

/// Block registry id from a `BlockKey`.
pub fn block_id_of(host: &dyn Host, block: Option<BlockKey>) -> &'static str {
    block
        .and_then(|b| names(host).blocks.get(&b).copied())
        .unwrap_or("")
}

/// Entity type registry id from an `EntityTypeKey`.
pub fn entity_type_id(host: &dyn Host, kind: Option<EntityTypeKey>) -> &'static str {
    kind.and_then(|k| names(host).entities.get(&k).copied())
        .unwrap_or("")
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Set a block state by id at `pos`.
#[allow(dead_code)]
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

/// Update the `conduit` blockstate property (`idle` / `awakened`) at `pos`.
pub fn set_conduit_power_state(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    level: rules::ConduitPowerLevel,
) -> bool {
    host.set_block_property(pos, "conduit", level.state_name())
}

/// Read an integer tag from a compound.
pub fn nbt_int(nbt: &Compound, key: &str) -> Option<i32> {
    match nbt.get(&key.into()) {
        Some(Tag::Int(v)) => Some(*v),
        Some(Tag::Short(v)) => Some(i32::from(*v)),
        Some(Tag::Byte(v)) => Some(i32::from(*v)),
        _ => None,
    }
}

/// Read a `String` tag from a compound.
pub fn nbt_string(nbt: &Compound, key: &str) -> Option<String> {
    match nbt.get(&key.into()) {
        Some(Tag::String(v)) => Some(v.to_string_lossy()),
        _ => None,
    }
}

/// Extract `(mob_effect_id, amplifier)` pairs from a `minecraft:potion_contents` compound NBT
/// (supports both named `potion` IDs and `custom_effects`).
pub fn extract_potion_effects_from_nbt(contents: &Compound) -> Vec<(String, i32)> {
    let mut out = Vec::new();
    if let Some(potion_id) = nbt_string(contents, "potion") {
        for (eff, amp) in rules::potion_id_to_effects(&potion_id) {
            out.push(((*eff).to_string(), *amp));
        }
    }
    if let Some(Tag::List(list)) = contents.get(&"custom_effects".into()) {
        for entry in list {
            let Tag::Compound(c) = entry else {
                continue;
            };
            if let Some(id) = nbt_string(c, "id") {
                let amp = nbt_int(c, "amplifier").unwrap_or(0).max(0);
                out.push((id, amp));
            }
        }
    }
    out
}

/// Extract `(mob_effect_id, amplifier)` pairs from a vanilla `minecraft:potion` item stack's
/// `minecraft:potion_contents` component.
pub fn extract_potion_effects(stack: &ItemStack) -> Vec<(String, i32)> {
    let Some(comps) = stack.components() else {
        return Vec::new();
    };
    let Some(Tag::Compound(contents)) = comps.as_nbt().get(&"minecraft:potion_contents".into())
    else {
        return Vec::new();
    };
    extract_potion_effects_from_nbt(contents)
}

/// Read a `MechanicalConduitState` out of a block entity's `Compound` NBT.
pub fn read_conduit_state(nbt: &Compound) -> MechanicalConduitState {
    let mut state = MechanicalConduitState::default();
    if let Some(mode_ord) = nbt_int(nbt, NBT_SELECTION_MODE) {
        state.selection_mode = EntitySelectionMode::from_ordinal(mode_ord);
    }
    let amps = match nbt.get(&NBT_EFFECT_AMPLIFIERS.into()) {
        Some(Tag::Compound(c)) => Some(c),
        _ => None,
    };
    if let Some(Tag::Compound(eff_map)) = nbt.get(&NBT_CONDUIT_EFFECTS.into()) {
        for (k, v) in eff_map.iter() {
            let key = k.to_string_lossy();
            let ticks = match v {
                Tag::Int(i) => *i,
                Tag::Short(s) => i32::from(*s),
                _ => 0,
            };
            let amp = amps
                .and_then(|c| nbt_int(c, &key))
                .unwrap_or(0);
            if ticks > 0 {
                state.set_effect_ticks(&key, ticks, amp);
            }
        }
    }
    if let Some(awakened) = nbt_int(nbt, NBT_AWAKENED_TIME) {
        if state.awakened_ticks == 0 && awakened > 0 {
            state.awakened_ticks = awakened;
        }
    }
    state
}

/// Write a `MechanicalConduitState` back into a block entity's `Compound` NBT.
pub fn write_conduit_state(nbt: &mut Compound, state: &MechanicalConduitState) {
    nbt.insert(NBT_AWAKENED_TIME.into(), Tag::Int(state.awakened_ticks));
    nbt.insert(
        NBT_SELECTION_MODE.into(),
        Tag::Int(state.selection_mode as i32),
    );
    let mut eff_map = Compound::new();
    let mut amp_map = Compound::new();
    for (id, slot) in &state.effects {
        let t = slot.int_ticks();
        if t > 0 {
            eff_map.insert((*id).into(), Tag::Int(t));
            if slot.amplifier > 0 {
                amp_map.insert((*id).into(), Tag::Int(slot.amplifier));
            }
        }
    }
    nbt.insert(NBT_CONDUIT_EFFECTS.into(), Tag::Compound(eff_map));
    nbt.insert(NBT_EFFECT_AMPLIFIERS.into(), Tag::Compound(amp_map));
}

/// Format a Goggle-style status summary for a conduit cage.
pub fn format_conduit_status(
    pos: [i32; 3],
    state: &MechanicalConduitState,
    cfg: ConduitCageConfig,
) -> String {
    let level_label = state.power_level().state_name();
    let active = state.active_effects();
    let mut lines = vec![format!(
        "[Conduit Cage @ {},{},{}] {} | mode={} | range={} | light={}",
        pos[0],
        pos[1],
        pos[2],
        level_label,
        state.selection_mode.display_name(),
        cfg.range,
        state.power_level().light_level()
    )];
    if active.is_empty() {
        lines.push("  (no active effects — right-click with water/lava/milk bucket or run /caa feed)".to_string());
    } else {
        let limit = cfg.awakened_ticks_limit();
        for (def, ticks, amp) in active {
            let short = def
                .id
                .strip_prefix("create_aquatic_ambitions:")
                .unwrap_or(def.id);
            let dur = rules::tick_to_duration(ticks, limit);
            if amp > 0 {
                lines.push(format!("  - {short} (amp {}) : {dur}", amp + 1));
            } else {
                lines.push(format!("  - {short} : {dur}"));
            }
        }
    }
    lines.join("\n")
}

/// Give an `ItemStack` to a player's inventory (or return remainder if full).
pub fn give(host: &mut dyn ServerHost, player: u128, stack: ItemStack) -> Option<ItemStack> {
    let entity = host.player(player)?.entity();
    let items = entity.capability(host, &ENTITY_ITEMS, ())?;
    let resource = ItemResource::of(&stack);
    let count = stack.count();
    let went = host
        .transaction(|host, tx| Ok::<u32, ()>(items.insert_any(host, tx, &resource, count)))
        .unwrap_or(0);
    resource.to_stack(count - went.min(count))
}
