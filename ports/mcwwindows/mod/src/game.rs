//! Horizon host glue and `BlockPart` / `ItemPart` implementations for Macaw's Windows.
//!
//! All state transitions, connection math, hinge calculations, and flood-fill
//! neighbor tables live in [`crate::rules`] with zero Horizon types.

use std::collections::{HashSet, VecDeque};

use mod_api::*;

use crate::catalog;
use crate::rules::{
    self, BlindsState, ConnectionStatus, ExtendablePart, Facing, GaragePart, ParapetFlower,
    ShutterHinge, TiedEnum, WindowPart, WindowState,
};

/// Convert a `BlockPos` into `[i32; 3]`.
const fn arr(pos: BlockPos) -> [i32; 3] {
    [pos.x, pos.y, pos.z]
}

/// Read the namespaced item ID of a held stack, if any.
fn held_item_id(host: &dyn ServerHost, stack: Option<&ItemStack>) -> Option<String> {
    Some(stack?.item().id(host))
}

/// Whether the block under this click takes it ([`rules::block_takes_click`]), as the clicking
/// client sees it. A spectator's click and one that uses the item while sneaking are not ours.
pub fn block_takes_click(host: &dyn Host, click: &BlockClick<'_>) -> bool {
    let asked = || {
        let level = host.level(click.dimension.key().id())?;
        let states = host.block_states();
        let block = states.name(level.block_state(host, click.pos)?.block()).ok()?;
        let kind = block.starts_with("mcwwindows:").then(|| catalog::block_kind(block))??;
        let player = host.player(click.player)?;
        let full = |hand| host.living(player.entity()).and_then(|living| living.hand_item(host, hand)).is_some();
        if player.is_spectator(host) == Some(true)
            || player.entity().is_shift_key_down(host) == Some(true) && (full(Hand::Main) || full(Hand::Off))
        {
            return None;
        }
        let held = click.stack.map(|stack| stack.item().id(host));
        let locked = level.block_property(host, click.pos, "windowstate").as_deref() == Some("locked");
        Some(rules::block_takes_click(kind, block, held.as_deref(), locked))
    };
    asked().unwrap_or(false)
}

/// Play one of Macaw's Windows interaction sounds at the block center.
fn play_block_sound(host: &mut dyn ServerHost, pos: [i32; 3], sound: &str) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let at = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.5,
        f64::from(pos[2]) + 0.5,
    ];
    let _ = level.play_sound(host, sound, at, SoundSource::Blocks, rules::SOUND_VOLUME, rules::interaction_pitch(0.5));
}

/// Read a block state property as an owned string via `LevelHost`.
fn prop_str(level: &dyn LevelHost, state: BlockState, key: &str) -> Option<String> {
    level.state_property(state, key).map(str::to_owned)
}

/// Read whether the neighbor at `pos` is the exact same block ID as `block_id`.
fn is_same_block(level: &dyn LevelHost, pos: [i32; 3], block_id: &str) -> bool {
    level
        .block_state(pos)
        .and_then(|st| level.state_block(st))
        .is_some_and(|id| id == block_id)
}

/// Read a block's ID at `pos` on the server level.
fn server_block_id(host: &dyn ServerHost, pos: [i32; 3]) -> Option<String> {
    let level = host.level(host.dimension())?;
    let st = level.block_state(host, pos)?;
    let full = host.block_state_string(st)?;
    Some(full.split('[').next()?.to_owned())
}

/// Read a block's property at `pos` on the server level.
fn server_block_prop(host: &dyn ServerHost, pos: [i32; 3], key: &str) -> Option<String> {
    let level = host.level(host.dimension())?;
    level.block_property(host, pos, key)
}

/// Compute `Facing` from placement yaw.
fn place_facing(ctx: &PlacementContext) -> Facing {
    Facing::from_yaw(ctx.yaw)
}

/// Step a block position by `(dx, dy, dz)`.
const fn offset(pos: [i32; 3], dx: i32, dy: i32, dz: i32) -> [i32; 3] {
    [pos[0] + dx, pos[1] + dy, pos[2] + dz]
}

/// Simple clean-room check for potted plants when `block_in_tag` is unavailable on `LevelHost`.
fn is_flower_pot_block(level: &dyn LevelHost, block_id: &str) -> bool {
    let _ = level;
    block_id == "minecraft:flower_pot" || block_id.starts_with("minecraft:potted_")
}

/// Shared click-toggle logic for `WindowBarred` (`*_window2`, `*_four_window`)
/// and `Window` (`*_pane_window`).
fn handle_window_use(
    host: &mut dyn ServerHost,
    event: &UseItemOnEvent<'_>,
) -> Option<InteractionResult> {
    let pos = event.click.pos;
    let block_id = server_block_id(host, pos)?;

    let held = held_item_id(host, event.click.stack);
    let facing = server_block_prop(host, pos, "facing")
        .and_then(|s| Facing::parse(&s))
        .unwrap_or(Facing::North);
    let current = server_block_prop(host, pos, "windowstate")
        .and_then(|s| WindowState::parse(&s))
        .unwrap_or(WindowState::Closed);

    // Key locks/unlocks connected same-block, same-facing windows (BFS up to 1000).
    if held.as_deref() == Some(rules::KEY_ITEM) {
        let target = current.toggle_lock();
        flood_set_window_state(
            host,
            pos,
            &block_id,
            facing,
            target.as_str(),
            rules::WINDOW_LOCK_MAX_DEPTH,
            true,
        );
        play_block_sound(host, pos, rules::SOUND_LOCK_TOGGLE);
        return Some(InteractionResult::Success);
    }

    // Do not intercept when locked or when holding the same window item (allows placement).
    if current == WindowState::Locked || held.as_deref() == Some(block_id.as_str()) {
        return Some(InteractionResult::Pass);
    }

    let dx = event.click.hit.point[0] - f64::from(pos[0]);
    let dz = event.click.hit.point[2] - f64::from(pos[2]);
    let (next, opening) = current.toggle_open(facing, dx, dz)?;
    flood_set_window_state(
        host,
        pos,
        &block_id,
        facing,
        next.as_str(),
        rules::WINDOW_TOGGLE_MAX_DEPTH,
        false,
    );
    let sound = if opening {
        rules::SOUND_WINDOW_OPEN
    } else {
        rules::SOUND_WINDOW_CLOSE
    };
    play_block_sound(host, pos, sound);
    Some(InteractionResult::Success)
}

/// Bounded BFS updating `windowstate` across matching adjacent windows.
fn flood_set_window_state(
    host: &mut dyn ServerHost,
    start: [i32; 3],
    block_id: &str,
    facing: Facing,
    target_state: &str,
    max_depth: usize,
    horizontal_and_vertical: bool,
) {
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back((start, 0usize));
    visited.insert(start);

    while let Some((pos, depth)) = queue.pop_front() {
        if depth > max_depth {
            continue;
        }
        if server_block_id(host, pos).as_deref() != Some(block_id) {
            continue;
        }
        let f_ok = server_block_prop(host, pos, "facing").and_then(|s| Facing::parse(&s))
            == Some(facing);
        if !f_ok {
            continue;
        }
        if pos != start
            && server_block_prop(host, pos, "windowstate").as_deref() == Some(target_state)
        {
            continue;
        }
        host.set_block_property(pos, "windowstate", target_state);

        if horizontal_and_vertical {
            for nb in rules::window_lock_neighbors(pos, facing) {
                if visited.insert(nb) {
                    queue.push_back((nb, depth + 1));
                }
            }
        } else {
            for nb in rules::window_toggle_neighbors(pos) {
                if visited.insert(nb) {
                    queue.push_back((nb, depth + 1));
                }
            }
        }
    }
}

/// Behavior for `WindowBarred` (`*_window2`, `*_four_window`).
#[derive(Clone, Copy)]
pub struct WindowBarredPart;

#[mod_api::horizon_part]
impl BlockPart for WindowBarredPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = place_facing(event.context);
        let next = level.state_with_property(event.state, "facing", facing.as_str())?;
        Some(Some(next))
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        handle_window_use(host, event)
    }
}

/// Behavior for `Window` (`*_pane_window`): lock/open/close + vertical `part`.
#[derive(Clone, Copy)]
pub struct WindowPanePart;

#[mod_api::horizon_part]
impl BlockPart for WindowPanePart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let block_id = level.state_block(event.state)?.to_owned();
        let facing = place_facing(event.context);
        let pos = arr(event.context.pos);
        let has_above = is_same_block(level, offset(pos, 0, 1, 0), &block_id);
        let has_below = is_same_block(level, offset(pos, 0, -1, 0), &block_id);
        let part = ExtendablePart::compute(has_above, has_below);
        let s1 = level.state_with_property(event.state, "facing", facing.as_str())?;
        let s2 = level.state_with_property(s1, "part", part.as_str())?;
        Some(Some(s2))
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let block_id = level.state_block(event.state)?.to_owned();
        let pos = arr(event.pos);
        let has_above = is_same_block(level, offset(pos, 0, 1, 0), &block_id);
        let has_below = is_same_block(level, offset(pos, 0, -1, 0), &block_id);
        let part = ExtendablePart::compute(has_above, has_below);
        level.state_with_property(event.state, "part", part.as_str())
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        handle_window_use(host, event)
    }
}

/// Behavior for `ConnectedWindow` (`*_window`): 16-state auto-connect + Hammer/Shears cycle.
#[derive(Clone, Copy)]
pub struct ConnectedWindowPart;

#[mod_api::horizon_part]
impl BlockPart for ConnectedWindowPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let block_id = level.state_block(event.state)?.to_owned();
        let facing = place_facing(event.context).clamp_connected();
        let pos = arr(event.context.pos);
        let status = ConnectionStatus::compute(
            facing,
            is_same_block(level, offset(pos, 0, 1, 0), &block_id),
            is_same_block(level, offset(pos, 0, -1, 0), &block_id),
            is_same_block(level, offset(pos, 0, 0, -1), &block_id),
            is_same_block(level, offset(pos, 1, 0, 0), &block_id),
            is_same_block(level, offset(pos, 0, 0, 1), &block_id),
            is_same_block(level, offset(pos, -1, 0, 0), &block_id),
        );
        let s1 = level.state_with_property(event.state, "facing", facing.as_str())?;
        let s2 = level.state_with_property(s1, "part", status.as_str())?;
        Some(Some(s2))
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let block_id = level.state_block(event.state)?.to_owned();
        let facing = prop_str(level, event.state, "facing")
            .and_then(|s| Facing::parse(&s))
            .unwrap_or(Facing::North);
        let pos = arr(event.pos);
        let status = ConnectionStatus::compute(
            facing,
            is_same_block(level, offset(pos, 0, 1, 0), &block_id),
            is_same_block(level, offset(pos, 0, -1, 0), &block_id),
            is_same_block(level, offset(pos, 0, 0, -1), &block_id),
            is_same_block(level, offset(pos, 1, 0, 0), &block_id),
            is_same_block(level, offset(pos, 0, 0, 1), &block_id),
            is_same_block(level, offset(pos, -1, 0, 0), &block_id),
        );
        level.state_with_property(event.state, "part", status.as_str())
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = held_item_id(host, event.click.stack)?;
        if held != rules::HAMMER_ITEM && held != rules::VANILLA_SHEARS {
            return Some(InteractionResult::Pass);
        }
        let pos = event.click.pos;
        let cur = server_block_prop(host, pos, "part")
            .and_then(|s| ConnectionStatus::parse(&s))
            .unwrap_or(ConnectionStatus::Base);
        host.set_block_property(pos, "part", cur.cycle().as_str());
        Some(InteractionResult::Success)
    }
}

/// Behavior for `Blinds`: 3-state cycle (`closed -> open -> raised`) with 6-neighbor flood fill.
#[derive(Clone, Copy)]
pub struct BlindsPart;

#[mod_api::horizon_part]
impl BlockPart for BlindsPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let block_id = level.state_block(event.state)?.to_owned();
        let facing = rules::blinds_placement_facing(place_facing(event.context));
        let has_above = is_same_block(level, offset(arr(event.context.pos), 0, 1, 0), &block_id);
        let part = GaragePart::compute(has_above);
        let s1 = level.state_with_property(event.state, "facing", facing.as_str())?;
        let s2 = level.state_with_property(s1, "part", part.as_str())?;
        Some(Some(s2))
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let block_id = level.state_block(event.state)?.to_owned();
        let has_above = is_same_block(level, offset(arr(event.pos), 0, 1, 0), &block_id);
        let part = GaragePart::compute(has_above);
        level.state_with_property(event.state, "part", part.as_str())
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let block_id = server_block_id(host, pos)?;
        if held_item_id(host, event.click.stack).as_deref() == Some(block_id.as_str()) {
            return Some(InteractionResult::Pass);
        }
        let cur = server_block_prop(host, pos, "blindsstate")
            .and_then(|s| BlindsState::parse(&s))
            .unwrap_or(BlindsState::Open);
        let next = cur.cycle();
        let next_str = next.as_str();

        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        queue.push_back((pos, 0usize));
        visited.insert(pos);
        while let Some((p, depth)) = queue.pop_front() {
            if depth > rules::BLINDS_TOGGLE_MAX_DEPTH {
                continue;
            }
            if server_block_id(host, p).as_deref() != Some(block_id.as_str()) {
                continue;
            }
            if p != pos && server_block_prop(host, p, "blindsstate").as_deref() == Some(next_str) {
                continue;
            }
            host.set_block_property(p, "blindsstate", next_str);
            for nb in rules::blinds_toggle_neighbors(p) {
                if visited.insert(nb) {
                    queue.push_back((nb, depth + 1));
                }
            }
        }
        let sound = if next == BlindsState::Closed {
            rules::SOUND_BLINDS_CLOSE
        } else {
            rules::SOUND_BLINDS_OPEN
        };
        play_block_sound(host, pos, sound);
        Some(InteractionResult::Success)
    }
}

/// Behavior for `Shutter`: hinge detection + flood-fill open/close toggle.
#[derive(Clone, Copy)]
pub struct ShutterPart;

#[mod_api::horizon_part]
impl BlockPart for ShutterPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let look = place_facing(event.context);
        let facing = rules::shutter_placement_facing(look);
        let pos = arr(event.context.pos);
        let dx = event.context.hit[0] - f64::from(pos[0]);
        let dz = event.context.hit[2] - f64::from(pos[2]);
        let hinge = ShutterHinge::compute(look, dx, dz);
        let s1 = level.state_with_property(event.state, "facing", facing.as_str())?;
        let s2 = level.state_with_property(s1, "hinge", hinge.as_str())?;
        Some(Some(s2))
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let block_id = server_block_id(host, pos)?;
        if held_item_id(host, event.click.stack).as_deref() == Some(block_id.as_str()) {
            return Some(InteractionResult::Pass);
        }
        let facing = server_block_prop(host, pos, "facing")
            .and_then(|s| Facing::parse(&s))
            .unwrap_or(Facing::North);
        let is_open = server_block_prop(host, pos, "open").is_some_and(|s| s == "true");
        let target = if is_open { "false" } else { "true" };

        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        queue.push_back((pos, rules::SHUTTER_TOGGLE_MAX_BUDGET));
        visited.insert(pos);
        while let Some((p, budget)) = queue.pop_front() {
            if budget == 0 {
                continue;
            }
            if server_block_id(host, p).as_deref() != Some(block_id.as_str()) {
                continue;
            }
            if server_block_prop(host, p, "facing").and_then(|s| Facing::parse(&s)) != Some(facing) {
                continue;
            }
            if p != pos && server_block_prop(host, p, "open").as_deref() == Some(target) {
                continue;
            }
            host.set_block_property(p, "open", target);
            let next_budget = budget.saturating_sub(rules::SHUTTER_STEP_COST);
            for nb in rules::shutter_toggle_neighbors(p) {
                if visited.insert(nb) {
                    queue.push_back((nb, next_budget));
                }
            }
        }
        play_block_sound(
            host,
            pos,
            if is_open {
                rules::SOUND_WINDOW_CLOSE
            } else {
                rules::SOUND_WINDOW_OPEN
            },
        );
        Some(InteractionResult::Success)
    }
}

/// Behavior for `Curtain`: cycles 13 `tied` variants forward (standing) or backward (crouching).
#[derive(Clone, Copy)]
pub struct CurtainPart;

#[mod_api::horizon_part]
impl BlockPart for CurtainPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = rules::curtain_placement_facing(place_facing(event.context));
        let next = level.state_with_property(event.state, "facing", facing.as_str())?;
        Some(Some(next))
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let block_id = server_block_id(host, pos)?;
        if held_item_id(host, event.click.stack).as_deref() == Some(block_id.as_str()) {
            return Some(InteractionResult::Pass);
        }
        let crouching = host
            .player(event.click.player)
            .and_then(|p| p.is_secondary_use_active(host))
            .unwrap_or(false);
        let cur = server_block_prop(host, pos, "tied")
            .and_then(|s| TiedEnum::parse(&s))
            .unwrap_or(TiedEnum::None);
        host.set_block_property(pos, "tied", cur.cycle(crouching).as_str());
        Some(InteractionResult::Success)
    }
}

/// Behavior for `OneWayPane`: sets horizontal `facing` (`getHorizontalDirection()`).
#[derive(Clone, Copy)]
pub struct HorizontalFacingPart;

#[mod_api::horizon_part]
impl BlockPart for HorizontalFacingPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = rules::one_way_pane_placement_facing(place_facing(event.context));
        let next = level.state_with_property(event.state, "facing", facing.as_str())?;
        Some(Some(next))
    }
}

/// Behavior for `CurtainRod`: sets opposite horizontal `facing` (`getOpposite()`).
#[derive(Clone, Copy)]
pub struct OppositeFacingPart;

#[mod_api::horizon_part]
impl BlockPart for OppositeFacingPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = rules::curtain_rod_placement_facing(place_facing(event.context));
        let next = level.state_with_property(event.state, "facing", facing.as_str())?;
        Some(Some(next))
    }
}

/// Behavior for `OneWayGlass`: sets CCW horizontal `facing` (`getCounterClockWise()`).
#[derive(Clone, Copy)]
pub struct CounterClockwiseFacingPart;

#[mod_api::horizon_part]
impl BlockPart for CounterClockwiseFacingPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = rules::one_way_glass_placement_facing(place_facing(event.context));
        let next = level.state_with_property(event.state, "facing", facing.as_str())?;
        Some(Some(next))
    }
}

/// Behavior for `ArrowSill`: sets CCW `facing` (from `WindowBase`) and auto-connects vertical `part`.
#[derive(Clone, Copy)]
pub struct ArrowSillPart;

#[mod_api::horizon_part]
impl BlockPart for ArrowSillPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let block_id = level.state_block(event.state)?.to_owned();
        let facing = rules::arrow_slit_placement_facing(place_facing(event.context));
        let pos = arr(event.context.pos);
        let part = WindowPart::compute(
            is_same_block(level, offset(pos, 0, 1, 0), &block_id),
            is_same_block(level, offset(pos, 0, -1, 0), &block_id),
        );
        let s1 = level.state_with_property(event.state, "facing", facing.as_str())?;
        let s2 = level.state_with_property(s1, "part", part.as_str())?;
        Some(Some(s2))
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let block_id = level.state_block(event.state)?.to_owned();
        let pos = arr(event.pos);
        let part = WindowPart::compute(
            is_same_block(level, offset(pos, 0, 1, 0), &block_id),
            is_same_block(level, offset(pos, 0, -1, 0), &block_id),
        );
        level.state_with_property(event.state, "part", part.as_str())
    }
}

/// Behavior for `GothicWindow`: vertical `part`, Hammer cycle, and open/close flood fill.
#[derive(Clone, Copy)]
pub struct GothicWindowPart;

#[mod_api::horizon_part]
impl BlockPart for GothicWindowPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let block_id = level.state_block(event.state)?.to_owned();
        let facing = rules::gothic_placement_facing(place_facing(event.context));
        let pos = arr(event.context.pos);
        let part = WindowPart::compute(
            is_same_block(level, offset(pos, 0, 1, 0), &block_id),
            is_same_block(level, offset(pos, 0, -1, 0), &block_id),
        );
        let s1 = level.state_with_property(event.state, "facing", facing.as_str())?;
        let s2 = level.state_with_property(s1, "part", part.as_str())?;
        Some(Some(s2))
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let block_id = level.state_block(event.state)?.to_owned();
        let pos = arr(event.pos);
        let part = WindowPart::compute(
            is_same_block(level, offset(pos, 0, 1, 0), &block_id),
            is_same_block(level, offset(pos, 0, -1, 0), &block_id),
        );
        level.state_with_property(event.state, "part", part.as_str())
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let block_id = server_block_id(host, pos)?;
        let held = held_item_id(host, event.click.stack);
        if held.as_deref() == Some(block_id.as_str()) {
            return Some(InteractionResult::Pass);
        }
        if held.as_deref() == Some(rules::HAMMER_ITEM) {
            let cur = server_block_prop(host, pos, "part")
                .and_then(|s| WindowPart::parse(&s))
                .unwrap_or(WindowPart::Base);
            host.set_block_property(pos, "part", cur.cycle().as_str());
            return Some(InteractionResult::Success);
        }

        let facing = server_block_prop(host, pos, "facing")
            .and_then(|s| Facing::parse(&s))
            .unwrap_or(Facing::North);
        let is_open = server_block_prop(host, pos, "open").is_some_and(|s| s == "true");
        let target = if is_open { "false" } else { "true" };

        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        queue.push_back((pos, 0usize));
        visited.insert(pos);
        while let Some((p, depth)) = queue.pop_front() {
            if depth > rules::GOTHIC_TOGGLE_MAX_DEPTH {
                continue;
            }
            if server_block_id(host, p).as_deref() != Some(block_id.as_str()) {
                continue;
            }
            if server_block_prop(host, p, "facing").and_then(|s| Facing::parse(&s)) != Some(facing) {
                continue;
            }
            if p != pos && server_block_prop(host, p, "open").as_deref() == Some(target) {
                continue;
            }
            host.set_block_property(p, "open", target);
            for nb in rules::window_lock_neighbors(p, facing) {
                if visited.insert(nb) {
                    queue.push_back((nb, depth + 1));
                }
            }
        }
        play_block_sound(
            host,
            pos,
            if is_open {
                rules::SOUND_BARS_CLOSE
            } else {
                rules::SOUND_BARS_OPEN
            },
        );
        Some(InteractionResult::Success)
    }
}

/// Behavior for `MosaicBlock`: vertical `part` (`base`/`top`/`middle`/`bottom`).
#[derive(Clone, Copy)]
pub struct MosaicBlockPart;

#[mod_api::horizon_part]
impl BlockPart for MosaicBlockPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let block_id = level.state_block(event.state)?.to_owned();
        let pos = arr(event.context.pos);
        let part = WindowPart::compute(
            is_same_block(level, offset(pos, 0, 1, 0), &block_id),
            is_same_block(level, offset(pos, 0, -1, 0), &block_id),
        );
        let next = level.state_with_property(event.state, "part", part.as_str())?;
        Some(Some(next))
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let block_id = level.state_block(event.state)?.to_owned();
        let pos = arr(event.pos);
        let part = WindowPart::compute(
            is_same_block(level, offset(pos, 0, 1, 0), &block_id),
            is_same_block(level, offset(pos, 0, -1, 0), &block_id),
        );
        level.state_with_property(event.state, "part", part.as_str())
    }
}

/// Behavior for `Parapet`: clockwise facing + flower pot detection (`part=flower|empty`).
#[derive(Clone, Copy)]
pub struct ParapetPart;

#[mod_api::horizon_part]
impl BlockPart for ParapetPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = rules::parapet_placement_facing(place_facing(event.context));
        let above_pos = offset(arr(event.context.pos), 0, 1, 0);
        let is_pot = level
            .block_state(above_pos)
            .and_then(|st| level.state_block(st))
            .is_some_and(|bid| is_flower_pot_block(level, bid));
        let flower = ParapetFlower::from_flower_pot(is_pot);
        let s1 = level.state_with_property(event.state, "facing", facing.as_str())?;
        let s2 = level.state_with_property(s1, "part", flower.as_str())?;
        Some(Some(s2))
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        if event.direction != Direction::Up {
            return None;
        }
        let is_pot = level
            .state_block(event.neighbour)
            .is_some_and(|bid| is_flower_pot_block(level, bid));
        let flower = ParapetFlower::from_flower_pot(is_pot);
        level.state_with_property(event.state, "part", flower.as_str())
    }
}

/// Client-side item tooltip part matching `Hammer`, `Key`, and `ToolTip` items.
pub struct DescriptionTooltipPart {
    pub key: &'static str,
    pub fallback: &'static str,
}

#[mod_api::horizon_part]
impl ItemPart for DescriptionTooltipPart {
    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let line = host
            .translate(self.key)
            .unwrap_or_else(|| self.fallback.to_owned());
        event.lines.push((Text::literal(line), 0xFFAA_AAAA));
    }
}
