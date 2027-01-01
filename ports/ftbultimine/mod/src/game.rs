//! Thin helpers bridging `rules` and Horizon 0342a42 host traits.
//!
//! Includes:
//! - Safe message / block / tool helpers
//! - Raycast face resolution via `LevelRef::clip`
//! - Stack merging matching `breaking-as-a-player.md`
//! - Server-side multi-block breaking engine with exhaustion, XP, cooldown, and tool-break guard
//! - Server-side right-click engine (crop harvest single+multi, axe strip/scrape/unwax, shovel path, hoe till)
//! - Client-side 3D outer-silhouette wireframe outline builder (`WorldLine`) and HUD badge drawing (`DrawContext`)

use crate::rules::{self, Face, Pos3, ServerConfig, ShapeKind};
use mod_api::*;
use std::collections::{BTreeMap, BTreeSet};

/// Set a block state by id at `pos`.
#[allow(dead_code)]
pub fn set_block(host: &mut dyn ServerHost, level: LevelRef, pos: Pos3, name: &str) -> bool {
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

/// Read the canonical block ID (`"minecraft:stone"`, etc.) at `pos`.
pub fn block_id_at(host: &dyn Host, level: LevelRef, pos: Pos3) -> Option<String> {
    level.block(host, pos).map(|key| key.id(host))
}

/// Convert Horizon's [`BlockFace`] to our pure [`Face`] enum.
pub const fn face_from_block_face(bf: BlockFace) -> Face {
    match bf {
        BlockFace::Down => Face::Down,
        BlockFace::Up => Face::Up,
        BlockFace::North => Face::North,
        BlockFace::South => Face::South,
        BlockFace::West => Face::West,
        BlockFace::East => Face::East,
        _ => Face::North,
    }
}

/// Read the player's currently held main-hand stack (if non-empty).
pub fn main_hand_stack(host: &dyn Host, player: PlayerRef) -> Option<ItemStack> {
    let slot = player.selected_slot(host)? as u32;
    let slots = player.inventory_slots(host)?;
    slots
        .into_iter()
        .find(|(idx, s)| *idx == slot && s.count() > 0)
        .map(|(_, s)| s)
}

/// Read the player's currently held off-hand stack (if non-empty).
pub fn off_hand_stack(host: &dyn Host, player: PlayerRef) -> Option<ItemStack> {
    host.living(player.entity())
        .and_then(|living| living.equipment(host, EquipmentSlot::OffHand))
        .filter(|s| s.count() > 0)
}

/// Swing the player's hand so batch right-click actions match upstream feedback.
pub fn swing_hand(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand) {
    if let Some(living) = host.living(player.entity()) {
        let _ = living.swing(host, hand, true);
    }
}

/// Infer the player's horizontal [`Face`] direction from `EntityRef::direction`.
pub fn player_facing(host: &dyn Host, player: PlayerRef) -> Face {
    match player.entity().direction(host) {
        Some("south") => Face::South,
        Some("east") => Face::East,
        Some("west") => Face::West,
        _ => Face::North,
    }
}

/// Determine the block face a player is targeting at `origin`, via `LevelRef::clip`.
/// Falls back to the opposite of the player's horizontal facing when no hit is available.
pub fn resolve_hit_face(
    host: &dyn Host,
    level: LevelRef,
    player: PlayerRef,
    _origin: Pos3,
) -> Face {
    if let (Some(eye), Some(dir)) = (
        player.entity().eye_position(host),
        player.entity().view_vector(host),
    ) {
        let reach = 6.0;
        let to = [
            eye[0] + dir[0] * reach,
            eye[1] + dir[1] * reach,
            eye[2] + dir[2] * reach,
        ];
        if let Some(hit) = level.clip(host, eye, to, ClipBlock::Outline, ClipFluid::None) {
            return face_from_block_face(hit.face);
        }
    }
    player_facing(host, player).opposite()
}

/// Check if a block is in a data tag (ignoring errors when tag is absent on FakeHost).
pub fn block_in_tag(host: &dyn Host, block_id: &str, tag_id: &str) -> bool {
    let Some(key) = host.block_key(block_id) else {
        return false;
    };
    host.block_in_tag(key, tag_id).unwrap_or(false)
}

/// Check if an item is in a data tag (ignoring errors when tag is absent on FakeHost).
pub fn item_in_tag(host: &dyn Host, item_id: &str, tag_id: &str) -> bool {
    let Ok(id) = Identifier::parse(item_id) else {
        return false;
    };
    let Ok(tag) = Identifier::parse(tag_id) else {
        return false;
    };
    let Some(key) = host.item_key(&id) else {
        return false;
    };
    let Some(tag_key) = host.tags().key(&tag) else {
        return false;
    };
    host.tags().is_in_tag(key, tag_key).unwrap_or(false)
}

/// Check whether `stack` is allowed as an Ultimine tool under `cfg` and tags.
/// Matches `FTBUltimine.canUltimine`: checks `ftbultimine:excluded_tools/strict` on BOTH hands,
/// `ftbultimine:excluded_tools` on main hand, and `require_tool` (damageable or `included_tools`).
pub fn is_allowed_tool(
    host: &dyn Host,
    main_hand: Option<&ItemStack>,
    off_hand: Option<&ItemStack>,
    cfg: &ServerConfig,
) -> bool {
    if let Some(main) = main_hand {
        let main_id = main.item().id(host);
        if item_in_tag(host, &main_id, "ftbultimine:excluded_tools/strict")
            || item_in_tag(host, &main_id, "ftbultimine:excluded_tools")
        {
            return false;
        }
    }
    if let Some(off) = off_hand {
        let off_id = off.item().id(host);
        if item_in_tag(host, &off_id, "ftbultimine:excluded_tools/strict") {
            return false;
        }
    }
    if !cfg.require_tool {
        return true;
    }
    let Some(main) = main_hand else {
        return false;
    };
    let main_id = main.item().id(host);
    ItemResource::of(main).damageable(host)
        || host.max_damage(main.item()).unwrap_or(0) > 0
        || item_in_tag(host, &main_id, "ftbultimine:included_tools")
}

/// Check if a block is allowed by `ftbultimine:block_whitelist` (when non-empty)
/// and not excluded by `ftbultimine:excluded_blocks` (matches `BlockMatcher.check`).
pub fn is_block_allowed(host: &dyn Host, block_id: &str) -> bool {
    if let Ok(wl_id) = Identifier::parse("ftbultimine:block_whitelist")
        && let Some(wl_key) = host.tags().key(&wl_id)
        && let Some(members) = host.tags().blocks(wl_key)
        && !members.is_empty()
        && !block_in_tag(host, block_id, "ftbultimine:block_whitelist")
    {
        return false;
    }
    !block_in_tag(host, block_id, "ftbultimine:excluded_blocks")
}

/// Read the block's true destroy speed (hardness) via `BlockStates::destroy_speed`
/// (`BlockState.getDestroySpeed`: stone 1.5, obsidian 50.0, bedrock -1.0).
/// Returns `None` only when the host does not expose block metadata (e.g. `FakeHost`).
pub fn block_hardness(host: &dyn Host, level: LevelRef, pos: Pos3) -> Option<f32> {
    let state = level.block_state(host, pos)?;
    host.block_states().destroy_speed(state)
}

/// Check whether two blocks match for `shape`, consulting live merged block tags
/// (`merge_tags` / `merge_tags_shaped`) when authoritative tags are loaded, and
/// falling back to [`rules::blocks_match_for_shape`] otherwise.
pub fn blocks_match_live(
    host: &dyn Host,
    origin_id: &str,
    candidate_id: &str,
    shape: ShapeKind,
    is_crop: bool,
    cfg: &ServerConfig,
) -> bool {
    if is_crop {
        return origin_id == candidate_id;
    }
    if origin_id == candidate_id {
        return true;
    }
    let patterns = if shape.is_shaped() {
        &cfg.merge_tags_shaped
    } else {
        &cfg.merge_tags_shapeless
    };
    if patterns.iter().any(|p| p.trim() == "*") {
        return true;
    }
    if patterns.is_empty() {
        return false;
    }
    let tags = host.tags();
    if let (Some(o_key), Some(c_key)) = (host.block_key(origin_id), host.block_key(candidate_id))
        && let (Some(o_tags), Some(c_tags)) = (tags.block_tags(o_key), tags.block_tags(c_key))
    {
        for tag in o_tags {
            if !c_tags.contains(&tag) {
                continue;
            }
            if let Some(name) = tags.name(tag) {
                let name_str = name.to_string();
                if patterns
                    .iter()
                    .any(|p| rules::tag_pattern_matches(p, &name_str))
                {
                    return true;
                }
            }
        }
        return false;
    }
    rules::blocks_match_for_shape(origin_id, candidate_id, shape, is_crop, cfg)
}

/// Merge dropped item stacks preserving order, folding stackable items up to `max_stack_size`.
pub fn merge_stacks(host: &dyn Host, stacks: Vec<ItemStack>) -> Vec<ItemStack> {
    let mut merged: Vec<ItemStack> = Vec::new();
    for mut incoming in stacks {
        // A stack can't be counted down to zero (`set_count(0)` is refused), so what is left is
        // counted here.
        let mut left = incoming.count();
        let max_size = host.max_stack_size(incoming.item()).unwrap_or(64).max(1);
        for existing in &mut merged {
            if left == 0 {
                break;
            }
            let have = existing.count();
            if have < max_size && existing.is_stackable_with(&incoming) {
                let take = (max_size - have).min(left);
                if existing.set_count(have + take).is_ok() {
                    left -= take;
                }
            }
        }
        if left > 0 && incoming.set_count(left).is_ok() {
            merged.push(incoming);
        }
    }
    merged
}

/// Compute matching blocks for `shape` around `origin` on the live level.
pub fn find_matching_blocks(
    host: &dyn Host,
    level: LevelRef,
    player: PlayerRef,
    origin: Pos3,
    origin_id: &str,
    face: Face,
    shape: ShapeKind,
    cfg: &ServerConfig,
) -> Vec<Pos3> {
    let facing = player_facing(host, player);
    let is_crop = rules::crop_max_age(origin_id).is_some();
    let max_blocks = cfg.max_blocks.clamp(1, rules::MAX_BLOCKS_HARD_LIMIT);
    let is_creative = player.is_creative(host).unwrap_or(false);
    let origin_hardness = block_hardness(host, level, origin);
    // One vein or wall is mostly the same few blocks, and a tag comparison asks for every tag of both.
    let mut matches: BTreeMap<String, bool> = BTreeMap::new();

    rules::compute_shape(
        shape,
        origin,
        face,
        facing,
        max_blocks,
        is_crop,
        |pos| {
            let Some(id) = block_id_at(host, level, pos) else {
                return false;
            };
            if id == "minecraft:air" || id == "minecraft:cave_air" || id == "minecraft:void_air" {
                return false;
            }
            let fits = match matches.get(&id) {
                Some(&known) => known,
                None => {
                    let fits = is_block_allowed(host, &id)
                        && blocks_match_live(host, origin_id, &id, shape, is_crop, cfg);
                    matches.insert(id, fits);
                    fits
                }
            };
            if !fits {
                return false;
            }
            if pos != origin
                && let (Some(oh), Some(nh)) = (origin_hardness, block_hardness(host, level, pos))
                && !rules::can_break_neighbor(is_creative, oh, nh)
            {
                return false;
            }
            true
        },
    )
}

/// Compute the mature crop positions around `origin` for right-click multi-harvest.
/// Traverses all blocks of the same crop ID (matching `MATCH_BY_CROP_TYPE`) so BFS bridges
/// across immature crops, then filters the result to mature crops (`age >= max_age`).
pub fn find_mature_crops(
    host: &dyn Host,
    level: LevelRef,
    player: PlayerRef,
    origin: Pos3,
    origin_id: &str,
    face: Face,
    shape: ShapeKind,
    cfg: &ServerConfig,
) -> Vec<Pos3> {
    let Some(max_age) = rules::crop_max_age(origin_id) else {
        return Vec::new();
    };
    let facing = player_facing(host, player);
    let candidates = rules::compute_shape(
        shape,
        origin,
        face,
        facing,
        cfg.max_blocks.clamp(1, rules::MAX_BLOCKS_HARD_LIMIT),
        true,
        |pos| {
            let Some(id) = block_id_at(host, level, pos) else {
                return false;
            };
            if id != origin_id {
                return false;
            }
            is_block_allowed(host, &id)
        },
    );
    candidates
        .into_iter()
        .filter(|&pos| {
            let age = level
                .block_property(host, pos, "age")
                .and_then(|s| s.parse::<i32>().ok())
                .unwrap_or(-1);
            age >= max_age
        })
        .collect()
}

/// Harvest a single mature crop block by resetting its `age` property and popping its drop.
pub fn harvest_single_crop(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    pos: Pos3,
    crop_id: &str,
    drop_at: Pos3,
) -> bool {
    let Some(max_age) = rules::crop_max_age(crop_id) else {
        return false;
    };
    let age = level
        .block_property(host, pos, "age")
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(-1);
    if age < max_age || !may_change(host, player, pos) {
        return false;
    }
    let Some(current_state) = level.block_state(host, pos) else {
        return false;
    };
    let states = host.block_states();
    let replant = rules::crop_replant_age(crop_id).to_string();
    let Ok(new_state) = current_state.with(&states, "age", &replant) else {
        return false;
    };
    // The ripe crop's own loot, with the held tool (Fortune) and the player as the breaker.
    let tool = main_hand_stack(host, player);
    let Ok(Some(mut drops)) =
        level.block_drops(host, pos, tool.as_ref(), Some(player.entity()))
    else {
        return false;
    };
    if rules::crop_replant_age(crop_id) == 0 {
        take_seed(host, &mut drops, crop_id);
    }
    let changed = level
        .set_block(
            host,
            pos,
            new_state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        )
        .unwrap_or(false);
    if changed {
        for stack in drops {
            let _ = level.pop_resource(host, drop_at, stack);
        }
    }
    changed
}

/// Takes the one seed that replants `crop_id` out of its drops.
fn take_seed(host: &dyn Host, drops: &mut Vec<ItemStack>, crop_id: &str) {
    let seed = drops.iter().position(|stack| {
        host.item_block(stack.item())
            .is_some_and(|block| block.id(host) == crop_id)
    });
    if let Some(index) = seed {
        let rest = drops.remove(index).shrink(1);
        drops.extend(rest);
    }
}

/// Whether `player` may change the block at `pos`: the game's own break checks (spectators and
/// adventure players, spawn protection) and every other mod's `break_block` listener, such as a
/// claim's.
fn may_change(host: &mut dyn ServerHost, player: PlayerRef, pos: Pos3) -> bool {
    player.may_build(host) == Some(true)
        && player.may_interact(host, pos) == Some(true)
        && player.break_canceled(host, pos) == Some(false)
}

/// Takes `cost` experience points from `player`, out of their levels too.
pub fn charge_experience(host: &mut dyn ServerHost, player: PlayerRef, cost: i32) {
    if cost <= 0 {
        return;
    }
    let Some(xp) = player.experience(host) else {
        return;
    };
    let (level, points) = rules::xp_split(rules::xp_points(xp.level, xp.progress) - cost);
    player.set_experience_levels(host, level);
    player.set_experience_points(host, points);
}

/// Check if block above `pos` is air (needed for till/flatten actions).
fn is_air_above(host: &dyn Host, level: LevelRef, pos: Pos3) -> bool {
    matches!(
        block_id_at(host, level, [pos[0], pos[1] + 1, pos[2]]).as_deref(),
        Some("minecraft:air" | "minecraft:cave_air" | "minecraft:void_air")
    )
}

/// Whether the tool in `slot` is gone, or so worn that `prevent_tool_break` keeps it.
fn tool_is_spent(
    host: &dyn Host,
    player: PlayerRef,
    slot: EquipmentSlot,
    cfg: &ServerConfig,
) -> bool {
    let tool = host
        .living(player.entity())
        .and_then(|living| living.equipment(host, slot));
    tool.is_none_or(|tool| {
        ItemResource::of(&tool).damageable(host)
            && rules::should_prevent_tool_break(
                cfg.prevent_tool_break,
                tool.damage() as i32,
                host.max_damage(tool.item()).unwrap_or(0) as i32,
            )
    })
}

/// Execute right-click batch transformation for axe/shovel/hoe, one wear of the tool per block.
pub fn apply_right_click_transform<F>(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    hand: Hand,
    positions: &[Pos3],
    require_air_above: bool,
    cfg: &ServerConfig,
    mut transform: F,
) -> usize
where
    F: FnMut(&str) -> Option<&'static str>,
{
    let is_creative = player.is_creative(host).unwrap_or(false);
    let exhaustion = rules::exhaustion_cost_per_block(cfg.exhaustion_per_block);
    let mut changed = 0usize;
    let slot = match hand {
        Hand::Main => EquipmentSlot::MainHand,
        Hand::Off => EquipmentSlot::OffHand,
    };

    for &pos in positions {
        if !is_creative && tool_is_spent(host, player, slot, cfg) {
            break;
        }
        if require_air_above && !is_air_above(host, level, pos) {
            continue;
        }
        let Some(id) = block_id_at(host, level, pos) else {
            continue;
        };
        let Some(target) = transform(&id) else {
            continue;
        };
        if !may_change(host, player, pos) {
            continue;
        }
        let Some(mut target_state) = host.block_state_id(target) else {
            continue;
        };
        let states = host.block_states();
        for &prop in rules::PRESERVED_TRANSFORM_PROPERTIES {
            if let Some(val) = level.block_property(host, pos, prop)
                && let Ok(updated) = target_state.with(&states, prop, &val)
            {
                target_state = updated;
            }
        }
        let ok = level
            .set_block(
                host,
                pos,
                target_state,
                BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
            )
            .unwrap_or(false);
        if !ok {
            continue;
        }
        changed += 1;
        if !is_creative {
            if let Some(living) = host.living(player.entity()) {
                let _ = living.hurt_and_break(host, slot, 1);
            }
            player.add_exhaustion(host, exhaustion);
            if let Some(food) = player.food(host)
                && rules::is_too_exhausted(false, food.level, food.saturation, food.exhaustion)
            {
                break;
            }
        }
    }
    changed
}

/// Build crisp 3D outer-silhouette wireframe [`WorldLine`] segments for selected positions.
pub fn build_outline_lines(positions: &[Pos3], color: u32, max_blocks: usize) -> Vec<WorldLine> {
    let capped = if positions.len() > max_blocks {
        &positions[..max_blocks]
    } else {
        positions
    };
    let edges = rules::merge_shape_edges(capped);
    let eps = 0.002_f64;
    let mut lines = Vec::with_capacity(edges.len());
    for e in edges {
        lines.push(WorldLine::new(
            [e.a[0] as f64 - eps, e.a[1] as f64 - eps, e.a[2] as f64 - eps],
            [e.b[0] as f64 - eps, e.b[1] as f64 - eps, e.b[2] as f64 - eps],
            color,
            2.0,
            WorldDepth::Tested,
        ));
    }
    lines
}

/// Draw the clean-room compact FTB Ultimine HUD badge.
pub fn draw_hud_badge(
    draw: &mut dyn DrawContext,
    active: bool,
    shape: ShapeKind,
    block_count: usize,
    cooldown_frac: f32,
    x: f32,
    y: f32,
) {
    if !active && cooldown_frac >= 1.0 {
        return;
    }
    let title = if active {
        "FTB Ultimine: ACTIVE"
    } else {
        "FTB Ultimine: Cooldown"
    };
    let detail = if active {
        if block_count > 0 {
            format!("{} ({} blocks)", shape.display_name(), block_count)
        } else {
            shape.display_name().to_owned()
        }
    } else {
        format!("Ready: {}%", (cooldown_frac * 100.0).round() as i32)
    };
    let width = (title.len().max(detail.len()) as f32 * 6.2 + 12.0).max(126.0);
    let height = 26.0;
    draw.fill([x, y, width, height], 0x99101418);
    draw.fill(
        [x, y, 2.5, height],
        if active { 0xFF38BDF8 } else { 0xFFF59E0B },
    );
    draw.text(title, [x + 6.0, y + 4.0], 0xFFFFFFFF, true);
    draw.text(&detail, [x + 6.0, y + 14.5], 0xFFCBD5E1, false);
}

/// Active break-batch tracker used to route `block_drops` to the breaking player's collection.
#[derive(Default)]
pub struct ActiveBreak {
    pub busy: bool,
    pub breaker: Option<u128>,
    pub positions: BTreeSet<Pos3>,
    pub drops: Vec<ItemStack>,
    pub experience: u32,
}

impl ActiveBreak {
    pub fn begin(&mut self, breaker: u128, positions: &[Pos3]) {
        self.busy = true;
        self.breaker = Some(breaker);
        self.positions = positions.iter().copied().collect();
        self.drops.clear();
        self.experience = 0;
    }

    pub fn finish(&mut self) -> (Vec<ItemStack>, u32) {
        self.busy = false;
        self.breaker = None;
        self.positions.clear();
        let drops = std::mem::take(&mut self.drops);
        let exp = std::mem::take(&mut self.experience);
        (drops, exp)
    }
}
