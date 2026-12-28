//! Clean-room Aether portal geometry, ignition, and dimension transfer rules.
//! Matches `AetherPortalShape` (width 2..=21, height 3..=21, Glowstone frame, water ignition).
//! Zero Horizon types.

pub const DIMENSION_ID: &str = "aether:the_aether";
pub const OVERWORLD_ID: &str = "minecraft:overworld";
pub const FRAME_BLOCK: &str = "minecraft:glowstone";
pub const PORTAL_BLOCK: &str = "aether:aether_portal";

pub const MIN_WIDTH: i32 = 2;
pub const MAX_WIDTH: i32 = 21;
pub const MIN_HEIGHT: i32 = 3;
pub const MAX_HEIGHT: i32 = 21;

/// Portal fall-out-of-sky safety threshold in The Aether.
pub const FALL_RETURN_Y: f64 = 0.0;
/// Altitude a player arrives at in the Overworld when falling out of The Aether.
pub const OVERWORLD_RETURN_Y: f64 = 256.0;
/// Default safe landing altitude in The Aether when entering from the Overworld.
pub const AETHER_SAFE_Y: f64 = 128.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortalAxis {
    X,
    Z,
}

impl PortalAxis {
    pub const fn step(self) -> [i32; 3] {
        match self {
            PortalAxis::X => [1, 0, 0],
            PortalAxis::Z => [0, 0, 1],
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            PortalAxis::X => "x",
            PortalAxis::Z => "z",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortalFrame {
    pub bottom_left: [i32; 3],
    pub axis: PortalAxis,
    pub width: i32,
    pub height: i32,
}

impl PortalFrame {
    /// Every interior block position that should become `aether:aether_portal`.
    pub fn interior_positions(&self) -> Vec<[i32; 3]> {
        let [dx, _, dz] = self.axis.step();
        let mut out = Vec::with_capacity((self.width * self.height) as usize);
        for h in 0..self.height {
            for w in 0..self.width {
                out.push([
                    self.bottom_left[0] + dx * w,
                    self.bottom_left[1] + h,
                    self.bottom_left[2] + dz * w,
                ]);
            }
        }
        out
    }

    /// Every border block position (excluding corners) that must be `minecraft:glowstone`.
    pub fn border_positions(&self) -> Vec<[i32; 3]> {
        let [dx, _, dz] = self.axis.step();
        let mut out = Vec::with_capacity(((self.width + self.height) * 2) as usize);
        for w in 0..self.width {
            out.push([
                self.bottom_left[0] + dx * w,
                self.bottom_left[1] - 1,
                self.bottom_left[2] + dz * w,
            ]);
            out.push([
                self.bottom_left[0] + dx * w,
                self.bottom_left[1] + self.height,
                self.bottom_left[2] + dz * w,
            ]);
        }
        for h in 0..self.height {
            out.push([
                self.bottom_left[0] - dx,
                self.bottom_left[1] + h,
                self.bottom_left[2] - dz,
            ]);
            out.push([
                self.bottom_left[0] + dx * self.width,
                self.bottom_left[1] + h,
                self.bottom_left[2] + dz * self.width,
            ]);
        }
        out
    }
}

/// Whether a block id is a valid interior block during portal ignition.
pub fn is_replaceable_interior(block_id: &str) -> bool {
    matches!(
        block_id,
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air" | "minecraft:water" | PORTAL_BLOCK
    )
}

/// Whether a block id is a valid portal frame block.
pub fn is_frame_block(block_id: &str) -> bool {
    block_id == FRAME_BLOCK
}

/// Find a valid Aether portal frame containing `origin` along `axis` using `block_at`.
pub fn find_portal_frame_on_axis<F>(origin: [i32; 3], axis: PortalAxis, mut block_at: F) -> Option<PortalFrame>
where
    F: FnMut([i32; 3]) -> String,
{
    if !is_replaceable_interior(&block_at(origin)) {
        return None;
    }
    let [dx, _, dz] = axis.step();

    // Descend to the bottom interior row resting on glowstone.
    let mut bottom_y = origin[1];
    while bottom_y > origin[1] - MAX_HEIGHT && is_replaceable_interior(&block_at([origin[0], bottom_y - 1, origin[2]])) {
        bottom_y -= 1;
    }
    if !is_frame_block(&block_at([origin[0], bottom_y - 1, origin[2]])) {
        return None;
    }

    // Walk left along the bottom row until hitting a glowstone frame pillar.
    let mut left_steps = 0;
    while left_steps < MAX_WIDTH {
        let p = [origin[0] - dx * (left_steps + 1), bottom_y, origin[2] - dz * (left_steps + 1)];
        let b = block_at(p);
        if is_frame_block(&b) {
            break;
        }
        if !is_replaceable_interior(&b) {
            return None;
        }
        left_steps += 1;
    }
    let bottom_left = [origin[0] - dx * left_steps, bottom_y, origin[2] - dz * left_steps];
    if !is_frame_block(&block_at([bottom_left[0] - dx, bottom_left[1], bottom_left[2] - dz])) {
        return None;
    }

    // Measure width across the bottom row.
    let mut width = 0;
    while width <= MAX_WIDTH {
        let p = [bottom_left[0] + dx * width, bottom_y, bottom_left[2] + dz * width];
        let b = block_at(p);
        if is_frame_block(&b) {
            break;
        }
        if !is_replaceable_interior(&b) {
            return None;
        }
        if !is_frame_block(&block_at([p[0], bottom_y - 1, p[2]])) {
            return None;
        }
        width += 1;
    }
    if !(MIN_WIDTH..=MAX_WIDTH).contains(&width) {
        return None;
    }

    // Measure height while validating side pillars and interior.
    let mut height = 0;
    while height <= MAX_HEIGHT {
        let y = bottom_y + height;
        let left_pillar = block_at([bottom_left[0] - dx, y, bottom_left[2] - dz]);
        let right_pillar = block_at([bottom_left[0] + dx * width, y, bottom_left[2] + dz * width]);
        let mut top_all_frame = true;
        for w in 0..width {
            let p = [bottom_left[0] + dx * w, y, bottom_left[2] + dz * w];
            let b = block_at(p);
            if !is_frame_block(&b) {
                top_all_frame = false;
            }
        }
        if height >= MIN_HEIGHT && top_all_frame {
            break;
        }
        if !is_frame_block(&left_pillar) || !is_frame_block(&right_pillar) {
            return None;
        }
        for w in 0..width {
            let p = [bottom_left[0] + dx * w, y, bottom_left[2] + dz * w];
            if !is_replaceable_interior(&block_at(p)) {
                return None;
            }
        }
        height += 1;
    }
    if !(MIN_HEIGHT..=MAX_HEIGHT).contains(&height) {
        return None;
    }

    Some(PortalFrame {
        bottom_left,
        axis,
        width,
        height,
    })
}

/// Find a valid Aether portal frame containing `origin` on either X or Z axis.
pub fn find_portal_frame<F>(origin: [i32; 3], mut block_at: F) -> Option<PortalFrame>
where
    F: FnMut([i32; 3]) -> String,
{
    find_portal_frame_on_axis(origin, PortalAxis::X, &mut block_at)
        .or_else(|| find_portal_frame_on_axis(origin, PortalAxis::Z, &mut block_at))
}

/// Destination dimension and coordinates for stepping through an Aether portal.
/// Coordinate scale between Overworld and The Aether is 1:1.
pub fn portal_destination(current_dim: &str, pos: [f64; 3]) -> (&'static str, [f64; 3]) {
    if current_dim == DIMENSION_ID {
        (OVERWORLD_ID, [pos[0], pos[1].clamp(64.0, 250.0), pos[2]])
    } else {
        (DIMENSION_ID, [pos[0], pos[1].clamp(64.0, 200.0).max(AETHER_SAFE_Y), pos[2]])
    }
}

/// Whether a player in `dim` at `y` has fallen out of the sky and should return to Overworld.
pub fn should_return_from_sky_fall(dim: &str, y: f64) -> bool {
    dim == DIMENSION_ID && y < FALL_RETURN_Y
}

/// Safe Overworld coordinates for a player falling out of The Aether.
pub fn sky_fall_destination(pos: [f64; 3]) -> (&'static str, [f64; 3]) {
    (OVERWORLD_ID, [pos[0], OVERWORLD_RETURN_Y, pos[2]])
}
