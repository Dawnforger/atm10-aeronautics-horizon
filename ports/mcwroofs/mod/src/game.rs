//! Thin helpers bridging pure `rules` and Horizon host traits.

use crate::catalog;
use crate::rules::{self, Facing, Half, RoofKind, RoofPart, StairsShape};
use mod_api::*;
use std::collections::HashMap;
use std::sync::OnceLock;

/// Cached lookup from bare block path (`oak_roof`) to its catalog index.
fn catalog_index() -> &'static HashMap<&'static str, usize> {
    static IDX: OnceLock<HashMap<&'static str, usize>> = OnceLock::new();
    IDX.get_or_init(|| catalog::BLOCKS.iter().enumerate().map(|(i, b)| (b.id, i)).collect())
}

/// Look up a `mcwroofs` block spec by bare or namespaced identifier.
pub fn block_spec(id: &str) -> Option<&'static rules::BlockSpec> {
    let bare = rules::strip_mod_prefix(id);
    catalog_index().get(bare).map(|&i| &catalog::BLOCKS[i])
}

/// Look up the `RoofKind` of a block state via a read-only `LevelHost`.
pub fn state_kind(level: &dyn LevelHost, state: BlockState) -> Option<RoofKind> {
    let name = level.state_block(state)?;
    block_spec(name).map(|b| b.kind)
}

/// Parse a property value from a serialized blockstate string (`ns:id[k=v,...]`).
pub fn prop_from_state_str<'a>(state_str: &'a str, key: &str) -> Option<&'a str> {
    let start = state_str.find('[')?;
    let end = state_str.rfind(']')?;
    for pair in state_str[start + 1..end].split(',') {
        let (k, v) = pair.split_once('=')?;
        if k == key {
            return Some(v);
        }
    }
    None
}

/// Read a property from a block state via `ServerHost::block_state_string`.
pub fn server_state_prop(host: &dyn ServerHost, state: BlockState, key: &str) -> Option<String> {
    let serialized = host.block_state_string(state)?;
    prop_from_state_str(&serialized, key).map(str::to_owned)
}

/// Cached item-key lookup for fast item ID comparison without repeated allocations.
pub struct ItemNames {
    by_key: HashMap<ItemKey, &'static str>,
    by_id: HashMap<&'static str, ItemKey>,
}

fn item_names(host: &dyn Host) -> &'static ItemNames {
    static NAMES: OnceLock<ItemNames> = OnceLock::new();
    NAMES.get_or_init(|| {
        let mut by_key = HashMap::new();
        let mut by_id = HashMap::new();
        for key in host.item_keys() {
            let leaked: &'static str = Box::leak(key.id(host).into_boxed_str());
            by_key.insert(key, leaked);
            by_id.insert(leaked, key);
        }
        ItemNames { by_key, by_id }
    })
}

/// Resolve an `ItemKey` to its namespaced string id.
pub fn item_name(host: &dyn Host, key: ItemKey) -> Option<&'static str> {
    item_names(host).by_key.get(&key).copied()
}

/// Resolve a namespaced string id to its `ItemKey`.
pub fn item_key(host: &dyn Host, id: &str) -> Option<ItemKey> {
    item_names(host).by_id.get(id).copied()
}

/// Create a plain `ItemStack` of `item_id` with `count`.
pub fn stack(host: &dyn Host, item_id: &str, count: u32) -> Option<ItemStack> {
    ItemStack::new(item_key(host, item_id)?, count)
}

/// Check whether a potion stack is a plain water bottle (`minecraft:water`).
pub fn is_water_potion(stack: &ItemStack) -> bool {
    let Some(comps) = stack.components() else { return false };
    let nbt = comps.as_nbt();
    let Some(Tag::Compound(contents)) = nbt.get(&"minecraft:potion_contents".into()) else {
        return false;
    };
    matches!(
        contents.get(&"potion".into()),
        Some(Tag::String(s)) if s.to_string_lossy() == "minecraft:water"
    )
}

/// Build a plain water bottle `ItemStack`.
pub fn water_bottle(host: &dyn Host) -> Option<ItemStack> {
    let mut s = stack(host, "minecraft:potion", 1)?;
    let mut contents = Compound::new();
    contents.insert("potion".into(), Tag::String("minecraft:water".into()));
    let mut patch = Compound::new();
    patch.insert("minecraft:potion_contents".into(), Tag::Compound(contents));
    let _ = s.set_components(patch);
    Some(s)
}

/// Convert `BlockPos` to `[i32; 3]`.
pub const fn pos_arr(pos: BlockPos) -> [i32; 3] {
    [pos.x, pos.y, pos.z]
}

/// Read the `facing` property from a state via `LevelHost`.
pub fn read_facing(level: &dyn LevelHost, state: BlockState) -> Facing {
    level.state_property(state, "facing").and_then(Facing::parse).unwrap_or(Facing::North)
}

/// Read the `half` property from a state via `LevelHost`.
pub fn read_half(level: &dyn LevelHost, state: BlockState) -> Half {
    level.state_property(state, "half").and_then(Half::parse).unwrap_or(Half::Bottom)
}

/// Read a boolean property from a state via `LevelHost`.
pub fn read_bool(level: &dyn LevelHost, state: BlockState, key: &str) -> bool {
    level.state_property(state, key) == Some("true")
}

/// Add a block position and an offset vector.
pub const fn offset_pos(pos: [i32; 3], delta: [i32; 3]) -> [i32; 3] {
    [pos[0] + delta[0], pos[1] + delta[1], pos[2] + delta[2]]
}

/// Convert `StructureRotation` to pure `rules::Turn`.
pub const fn to_turn(r: StructureRotation) -> rules::Turn {
    match r {
        StructureRotation::None => rules::Turn::None,
        StructureRotation::Clockwise90 => rules::Turn::Cw90,
        StructureRotation::Clockwise180 => rules::Turn::Cw180,
        StructureRotation::Counterclockwise90 => rules::Turn::Ccw90,
        _ => rules::Turn::None,
    }
}

/// Convert `StructureMirror` to pure `rules::Flip`.
pub const fn to_flip(m: StructureMirror) -> rules::Flip {
    match m {
        StructureMirror::None => rules::Flip::None,
        StructureMirror::LeftRight => rules::Flip::LeftRight,
        StructureMirror::FrontBack => rules::Flip::FrontBack,
        _ => rules::Flip::None,
    }
}

/// Determine placement horizontal facing from a `PlacementContext`.
pub fn placement_facing(ctx: &PlacementContext) -> Facing {
    match ctx.placer() {
        PlacementSource::Player { yaw, .. } => Facing::from_yaw(yaw),
        PlacementSource::Directional { direction } => match direction {
            Direction::North => Facing::North,
            Direction::East => Facing::East,
            Direction::South => Facing::South,
            Direction::West => Facing::West,
            _ => Facing::North,
        },
        _ => Facing::North,
    }
}

/// Replace the item in `player`'s `hand`.
pub fn replace_hand_item(
    host: &mut dyn ServerHost,
    player: u128,
    hand: Hand,
    replacement: Option<ItemStack>,
) {
    let Some(entity) = host.player(player).map(PlayerRef::entity) else { return };
    let Some(living) = host.living(entity) else { return };
    let _ = living.set_hand_item(host, hand, replacement);
}

/// Consume one item from `player`'s `hand` unless in creative mode.
pub fn consume_one_in_hand(host: &mut dyn ServerHost, player: u128, hand: Hand, held: &ItemStack) {
    if host.player(player).and_then(|p| p.is_creative(host)) == Some(true) {
        return;
    }
    replace_hand_item(host, player, hand, held.clone().shrink(1));
}

/// Replace the block at `pos` with `target_state` and standard client update flag.
pub fn set_state(host: &mut dyn ServerHost, dimension: LevelDimension, pos: [i32; 3], state: BlockState) {
    let Some(level) = host.level(dimension.key().id()) else { return };
    let _ = level.set_block(host, pos, state, BlockUpdateFlags::CLIENTS);
}

/// Play a sound at the center of `pos` on the Blocks sound source.
pub fn play_block_sound(
    host: &mut dyn ServerHost,
    dimension: LevelDimension,
    pos: [i32; 3],
    sound: &str,
    volume: f32,
    pitch: f32,
) {
    let Some(level) = host.level(dimension.key().id()) else { return };
    let at = [f64::from(pos[0]) + 0.5, f64::from(pos[1]) + 0.5, f64::from(pos[2]) + 0.5];
    let _ = level.play_sound(host, sound, at, SoundSource::Blocks, volume, pitch);
}

/// Schedule water spread/clear checks on the 4 horizontal neighbor gutters of the same block.
pub fn schedule_gutter_neighbors(
    level: &mut dyn LevelTicksHost,
    pos: [i32; 3],
    block_name: &str,
    target_water: bool,
) {
    let Some(block_state) = level.block_state_id(block_name) else { return };
    let block_key = block_state.block();
    for dir in Facing::ALL {
        let npos = offset_pos(pos, dir.offset());
        let Some(nstate) = level.block_state(npos) else { continue };
        if level.state_block(nstate) != Some(block_name) {
            continue;
        }
        let has_water = read_bool(level, nstate, "water");
        if has_water != target_water {
            let _ = level.schedule_block_tick(npos, block_key, rules::GUTTER_SPREAD_DELAY_TICKS);
        }
    }
}

/// Unused-helper guard so rules remain linked cleanly.
#[allow(dead_code)]
pub fn _keep_rules_used(_: RoofPart, _: StairsShape) {}
