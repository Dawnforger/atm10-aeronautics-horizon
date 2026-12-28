//! Thin helpers bridging `rules.rs` and Horizon host traits.

use mod_api::*;

/// Send a plain chat message to a player.
#[allow(dead_code)]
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

/// Convert a Horizon `Direction` to its unit integer step vector.
pub const fn direction_step(dir: Direction) -> [i32; 3] {
    match dir {
        Direction::Down => [0, -1, 0],
        Direction::Up => [0, 1, 0],
        Direction::North => [0, 0, -1],
        Direction::South => [0, 0, 1],
        Direction::West => [-1, 0, 0],
        Direction::East => [1, 0, 0],
    }
}

/// Convert an integer unit step vector back to a Horizon `BlockFace` (for `face_sturdy`).
#[allow(dead_code)]
pub const fn block_face_from_step(step: [i32; 3]) -> Option<BlockFace> {
    match step {
        [0, -1, 0] => Some(BlockFace::Down),
        [0, 1, 0] => Some(BlockFace::Up),
        [0, 0, -1] => Some(BlockFace::North),
        [0, 0, 1] => Some(BlockFace::South),
        [-1, 0, 0] => Some(BlockFace::West),
        [1, 0, 0] => Some(BlockFace::East),
        _ => None,
    }
}

/// Convert `StructureRotation` to quarter turns clockwise (`0..=3`).
pub const fn rotation_quarter_turns(rot: StructureRotation) -> u8 {
    match rot {
        StructureRotation::Clockwise90 => 1,
        StructureRotation::Clockwise180 => 2,
        StructureRotation::Counterclockwise90 => 3,
        _ => 0,
    }
}

/// Convert a `BlockPos` to `[i32; 3]`.
pub const fn pos_array(p: BlockPos) -> [i32; 3] {
    [p.x, p.y, p.z]
}

/// Parse the argument after a command prefix (`xycraft_override <subcmd>`).
#[cfg(test)]
pub fn parse_command_args(raw: &str) -> Vec<&str> {
    let trimmed = raw.trim().strip_prefix('/').unwrap_or(raw.trim());
    trimmed.split_whitespace().collect()
}
