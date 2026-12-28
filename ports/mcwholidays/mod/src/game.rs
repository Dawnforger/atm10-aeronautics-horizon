//! Thin helpers bridging `rules` and Horizon host traits.

use crate::rules::{self, ClickedFace, Facing, GarlandShape, PlacementOrient};
use mod_api::*;

/// Convert Horizon's `Direction` to `rules::ClickedFace`.
pub fn to_clicked_face(dir: Direction) -> ClickedFace {
    match dir {
        Direction::Down => ClickedFace::Down,
        Direction::Up => ClickedFace::Up,
        Direction::North => ClickedFace::North,
        Direction::South => ClickedFace::South,
        Direction::West => ClickedFace::West,
        Direction::East => ClickedFace::East,
    }
}

/// Apply placement orientation (`facing`, and optional `face`) onto `state`.
pub fn apply_placement(
    level: &dyn LevelHost,
    state: BlockState,
    orient: PlacementOrient,
    context: &PlacementContext,
) -> Option<BlockState> {
    let (attach, facing) =
        rules::compute_placement(orient, context.yaw, to_clicked_face(context.face));
    let mut out = level.state_with_property(state, "facing", facing.as_str())?;
    if let Some(face) = attach {
        out = level.state_with_property(out, "face", face.as_str())?;
    }
    Some(out)
}

/// Offset a block position by a horizontal `Facing`.
pub fn step_pos(pos: [i32; 3], facing: Facing) -> [i32; 3] {
    let [dx, dy, dz] = facing.step();
    [pos[0] + dx, pos[1] + dy, pos[2] + dz]
}

/// Read a neighboring garland's `facing` if the block at `pos` is a `Garland`.
fn neighbor_garland_facing(level: &dyn LevelHost, pos: [i32; 3]) -> Option<Facing> {
    let state = level.block_state(pos)?;
    let block = level.state_block(state)?;
    if !rules::is_garland(block) {
        return None;
    }
    Facing::parse(level.state_property(state, "facing")?)
}

/// Compute the `GarlandShape` for a garland at `pos` with `facing`.
pub fn garland_shape_at(level: &dyn LevelHost, pos: [i32; 3], facing: Facing) -> GarlandShape {
    let front = neighbor_garland_facing(level, step_pos(pos, facing));
    let back = neighbor_garland_facing(level, step_pos(pos, facing.opposite()));
    rules::compute_garland_shape(facing, front, back)
}

/// Compute the `SlimCane` `part` (`bottom` / `top`) for a matching cane at `pos`.
pub fn candy_part_at(level: &dyn LevelHost, pos: [i32; 3], self_id: &str) -> rules::CandyPart {
    let same_above = level
        .block_state([pos[0], pos[1] + 1, pos[2]])
        .and_then(|s| level.state_block(s))
        == Some(self_id);
    let same_below = level
        .block_state([pos[0], pos[1] - 1, pos[2]])
        .and_then(|s| level.state_block(s))
        == Some(self_id);
    rules::compute_candy_part(same_above, same_below)
}

/// Toggle a ghost, bat, stocking, or string lights block at `pos` in `dimension`.
/// Returns a human-readable summary if toggled, or `None` if the block isn't toggleable.
pub fn toggle_at(host: &mut dyn ServerHost, dimension: &str, pos: [i32; 3]) -> Option<String> {
    let level = host.level(dimension)?;
    let block_key = level.block(host, pos)?;
    let block_id = block_key.id(host);
    let facing = level
        .block_property(host, pos, "facing")
        .and_then(|v| Facing::parse(&v))
        .unwrap_or(Facing::North);

    if let Some(target_id) = rules::toggle_block_target(&block_id) {
        let selector = rules::format_facing_state(target_id, facing);
        let next_state = host
            .block_state_id(&selector)
            .or_else(|| host.block_state_id(target_id))?;
        let changed = level
            .set_block(
                host,
                pos,
                next_state,
                BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
            )
            .unwrap_or(false);
        return changed.then(|| {
            format!(
                "toggled {block_id} -> {target_id} [facing={}]",
                facing.as_str()
            )
        });
    }

    if rules::is_string_light(&block_id) {
        let current_twinkle = level
            .block_property(host, pos, "twinkle")
            .is_some_and(|v| v == "true");
        let next_twinkle = rules::toggle_twinkle(current_twinkle);
        let val = if next_twinkle { "true" } else { "false" };
        let changed = host.set_block_property(pos, "twinkle", val);
        return changed.then(|| format!("toggled {block_id} twinkle={val}"));
    }

    None
}

/// Send plain command feedback without panicking on FakeHost.
pub fn reply(host: &mut dyn ServerHost, text: impl Into<String>) {
    let _ = host.commands().feedback(Text::literal(text.into()));
}
