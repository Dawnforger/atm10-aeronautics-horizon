//! Pure domain rules for Structurize (`structurize`).
//!
//! Zero Horizon types and zero external crates; unit-tested directly in `tests/logic/`.
//! Formulas and defaults match `structurize-1.0.832-1.21.1.jar`.

use std::collections::{BTreeMap, VecDeque};

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "structurize";

// Registered blocks (`ModBlocks`)
pub const BLOCK_SUBSTITUTION: &str = "structurize:blocksubstitution";
pub const BLOCK_SOLID_SUBSTITUTION: &str = "structurize:blocksolidsubstitution";
pub const BLOCK_FLUID_SUBSTITUTION: &str = "structurize:blockfluidsubstitution";
pub const BLOCK_TAG_SUBSTITUTION: &str = "structurize:blocktagsubstitution";

// Registered block entity (`ModBlockEntities`)
pub const BE_TAG_SUBSTITUTION: &str = "structurize:tagsubstitution";

// Registered standalone items (`ModItems`)
pub const ITEM_BUILD_TOOL: &str = "structurize:sceptergold";
pub const ITEM_SHAPE_TOOL: &str = "structurize:shapetool";
pub const ITEM_SCAN_TOOL: &str = "structurize:sceptersteel";
pub const ITEM_TAG_TOOL: &str = "structurize:sceptertag";
pub const ITEM_CALIPER: &str = "structurize:caliper";

/// All active block IDs.
pub const ALL_BLOCKS: [&str; 4] = [
    BLOCK_SUBSTITUTION,
    BLOCK_SOLID_SUBSTITUTION,
    BLOCK_FLUID_SUBSTITUTION,
    BLOCK_TAG_SUBSTITUTION,
];

/// All standalone tool item IDs.
pub const ALL_TOOLS: [&str; 5] = [
    ITEM_BUILD_TOOL,
    ITEM_SHAPE_TOOL,
    ITEM_SCAN_TOOL,
    ITEM_TAG_TOOL,
    ITEM_CALIPER,
];

// Defaults from `com.ldtteam.structurize.config.ServerConfiguration`
pub const DEFAULT_MAX_OPERATIONS_PER_TICK: usize = 1000;
pub const DEFAULT_MAX_CACHED_CHANGES: usize = 50;
pub const DEFAULT_MAX_CACHED_SCHEMATICS: usize = 100;
pub const DEFAULT_MAX_BLOCKS_CHECKED: usize = 1000;
pub const DEFAULT_SCHEMATIC_BLOCK_LIMIT: usize = 100_000;
pub const DEFAULT_TELEPORT_BUILD_DISTANCE: i32 = 3;

/// Max dimensions for a single `/structurize shape` command invocation to guard memory/server ticks.
pub const MAX_SHAPE_DIM: i32 = 64;

/// Validate a namespaced or plain lowercase identifier.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':' | b'/')
        })
}

/// Validate a blueprint / scan name (no whitespace or path traversal).
pub fn is_valid_blueprint_name(name: &str) -> bool {
    !name.is_empty()
        && !name.contains("..")
        && name.len() <= 64
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

/// Validate a tag name stored on a tag anchor block.
pub fn is_valid_tag_name(tag: &str) -> bool {
    let t = tag.trim();
    !t.is_empty()
        && t.len() <= 64
        && t.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

/// Whether `id` is one of Structurize's placeholder/substitution blocks.
pub fn is_substitution_block(id: &str) -> bool {
    matches!(
        id,
        BLOCK_SUBSTITUTION | BLOCK_SOLID_SUBSTITUTION | BLOCK_FLUID_SUBSTITUTION | BLOCK_TAG_SUBSTITUTION
    )
}

/// Determine what block should be placed when applying a blueprint entry over `existing_block`.
///
/// Returns `None` if the existing world block should be left untouched.
pub fn resolve_placeholder<'a>(
    blueprint_block: &'a str,
    existing_block: &str,
    default_solid: &'a str,
    default_fluid: &'a str,
) -> Option<&'a str> {
    match blueprint_block {
        // Light placeholder: preserve whatever already exists in the world.
        BLOCK_SUBSTITUTION => None,
        // Solid placeholder: fill air/liquid/weak space with a default solid block.
        BLOCK_SOLID_SUBSTITUTION => {
            if is_air_or_fluid(existing_block) {
                Some(default_solid)
            } else {
                None
            }
        }
        // Fluid placeholder: fill air or non-fluid with the default fluid block.
        BLOCK_FLUID_SUBSTITUTION => {
            if existing_block == "minecraft:air" || existing_block == "minecraft:cave_air" || existing_block == "minecraft:void_air" {
                Some(default_fluid)
            } else {
                None
            }
        }
        // Tag anchor blocks are placed only if the caller keeps them (handled explicitly in paste).
        _ => Some(blueprint_block),
    }
}

/// Simple air/fluid check matching placeholder replacement behavior.
pub fn is_air_or_fluid(block_id: &str) -> bool {
    matches!(
        block_id,
        "minecraft:air"
            | "minecraft:cave_air"
            | "minecraft:void_air"
            | "minecraft:water"
            | "minecraft:lava"
    )
}

// ============================================================================
// RotationMirror (exact parity with com.ldtteam.structurize.api.RotationMirror)
// ============================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RotationMirror {
    #[default]
    None,
    R90,
    R180,
    R270,
    MirNone,
    MirR90,
    MirR180,
    MirR270,
}

impl RotationMirror {
    pub const ALL: [RotationMirror; 8] = [
        Self::None,
        Self::R90,
        Self::R180,
        Self::R270,
        Self::MirNone,
        Self::MirR90,
        Self::MirR180,
        Self::MirR270,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "NONE",
            Self::R90 => "R90",
            Self::R180 => "R180",
            Self::R270 => "R270",
            Self::MirNone => "MIR_NONE",
            Self::MirR90 => "MIR_R90",
            Self::MirR180 => "MIR_R180",
            Self::MirR270 => "MIR_R270",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_uppercase().as_str() {
            "NONE" | "0" => Some(Self::None),
            "R90" | "90" => Some(Self::R90),
            "R180" | "180" => Some(Self::R180),
            "R270" | "270" => Some(Self::R270),
            "MIR_NONE" => Some(Self::MirNone),
            "MIR_R90" => Some(Self::MirR90),
            "MIR_R180" => Some(Self::MirR180),
            "MIR_R270" => Some(Self::MirR270),
            _ => None,
        }
    }

    /// Whether this transform mirrors across the front-back (X) axis before rotating.
    pub fn is_mirrored(self) -> bool {
        matches!(self, Self::MirNone | Self::MirR90 | Self::MirR180 | Self::MirR270)
    }

    /// Clockwise quarter-turns (0..4).
    pub fn quarter_turns(self) -> u8 {
        match self {
            Self::None | Self::MirNone => 0,
            Self::R90 | Self::MirR90 => 1,
            Self::R180 | Self::MirR180 => 2,
            Self::R270 | Self::MirR270 => 3,
        }
    }

    /// Rotate clockwise by 90 degrees.
    pub fn next_rotate(self) -> Self {
        match self {
            Self::None => Self::R90,
            Self::R90 => Self::R180,
            Self::R180 => Self::R270,
            Self::R270 => Self::None,
            Self::MirNone => Self::MirR90,
            Self::MirR90 => Self::MirR180,
            Self::MirR180 => Self::MirR270,
            Self::MirR270 => Self::MirNone,
        }
    }

    /// Mirror front-back (matches `RotationMirror.mirrorFB` field in bytecode).
    pub fn mirror_fb(self) -> Self {
        match self {
            Self::None => Self::MirNone,
            Self::R90 => Self::MirR270,
            Self::R180 => Self::MirR180,
            Self::R270 => Self::MirR90,
            Self::MirNone => Self::None,
            Self::MirR90 => Self::R270,
            Self::MirR180 => Self::R180,
            Self::MirR270 => Self::R90,
        }
    }

    /// Mirror left-right (matches `RotationMirror.mirrorLR` field in bytecode).
    pub fn mirror_lr(self) -> Self {
        match self {
            Self::None => Self::MirR180,
            Self::R90 => Self::MirR90,
            Self::R180 => Self::MirNone,
            Self::R270 => Self::MirR270,
            Self::MirNone => Self::R180,
            Self::MirR90 => Self::R90,
            Self::MirR180 => Self::None,
            Self::MirR270 => Self::R270,
        }
    }

    /// Transform a relative position `(x, y, z)` around `(0, 0, 0)` using Minecraft mirror + rotation.
    /// Mirror `FRONT_BACK` flips `x -> -x`, then clockwise rotation maps:
    /// - R0:   `(x, z)`
    /// - R90:  `(-z, x)`
    /// - R180: `(-x, -z)`
    /// - R270: `(z, -x)`
    pub fn transform_offset(self, pos: [i32; 3]) -> [i32; 3] {
        let mut x = pos[0];
        let y = pos[1];
        let z = pos[2];
        if self.is_mirrored() {
            x = -x;
        }
        match self.quarter_turns() {
            0 => [x, y, z],
            1 => [-z, y, x],
            2 => [-x, y, -z],
            _ => [z, y, -x],
        }
    }
}

// ============================================================================
// Shape enum & generators (exact parity with Manager.java bytecode)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shape {
    Cube,
    Sphere,
    HalfSphere,
    Bowl,
    Wave,
    Wave3d,
    Diamond,
    Pyramid,
    UpsideDownPyramid,
    Cylinder,
    Cone,
}

impl Shape {
    pub const ALL: [Shape; 11] = [
        Self::Cube,
        Self::Sphere,
        Self::HalfSphere,
        Self::Bowl,
        Self::Wave,
        Self::Wave3d,
        Self::Diamond,
        Self::Pyramid,
        Self::UpsideDownPyramid,
        Self::Cylinder,
        Self::Cone,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cube => "cube",
            Self::Sphere => "sphere",
            Self::HalfSphere => "half_sphere",
            Self::Bowl => "bowl",
            Self::Wave => "wave",
            Self::Wave3d => "wave_3d",
            Self::Diamond => "diamond",
            Self::Pyramid => "pyramid",
            Self::UpsideDownPyramid => "upside_down_pyramid",
            Self::Cylinder => "cylinder",
            Self::Cone => "cone",
        }
    }

    pub fn lang_key(self) -> &'static str {
        match self {
            Self::Cube => "structurize.shapetool.shape.cube",
            Self::Sphere => "structurize.shapetool.shape.sphere",
            Self::HalfSphere => "structurize.shapetool.shape.half_sphere",
            Self::Bowl => "structurize.shapetool.shape.bowl",
            Self::Wave => "structurize.shapetool.shape.wave",
            Self::Wave3d => "structurize.shapetool.shape.wave_3d",
            Self::Diamond => "structurize.shapetool.shape.diamond",
            Self::Pyramid => "structurize.shapetool.shape.pyramid",
            Self::UpsideDownPyramid => "structurize.shapetool.shape.upside_down_pyramid",
            Self::Cylinder => "structurize.shapetool.shape.cylinder",
            Self::Cone => "structurize.shapetool.shape.cone",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "cube" => Some(Self::Cube),
            "sphere" => Some(Self::Sphere),
            "half_sphere" | "halfsphere" | "dome" => Some(Self::HalfSphere),
            "bowl" => Some(Self::Bowl),
            "wave" => Some(Self::Wave),
            "wave_3d" | "wave3d" => Some(Self::Wave3d),
            "diamond" => Some(Self::Diamond),
            "pyramid" => Some(Self::Pyramid),
            "upside_down_pyramid" | "inverted_pyramid" => Some(Self::UpsideDownPyramid),
            "cylinder" => Some(Self::Cylinder),
            "cone" => Some(Self::Cone),
            _ => None,
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&x| x == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShapeParams {
    pub shape: Shape,
    /// Height (maps to `iload_2` in `Manager.getStructureFromFormula`).
    pub height: i32,
    /// Length (maps to `iload_0`).
    pub length: i32,
    /// Width (maps to `iload_1`).
    pub width: i32,
    /// Wave frequency (`iload_3`).
    pub frequency: i32,
    pub hollow: bool,
    pub main_block: String,
    pub fill_block: String,
}

impl Default for ShapeParams {
    fn default() -> Self {
        Self {
            shape: Shape::Cube,
            height: 5,
            length: 5,
            width: 5,
            frequency: 2,
            hollow: false,
            main_block: "minecraft:stone".to_string(),
            fill_block: "minecraft:cobblestone".to_string(),
        }
    }
}

/// Pure-Rust representation of a Structurize blueprint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlueprintData {
    pub name: String,
    pub size: [i32; 3],
    /// Optional anchor relative to blueprint origin `(0, 0, 0)`.
    pub anchor: [i32; 3],
    /// Non-air block placements indexed by `(x, y, z)`.
    pub blocks: BTreeMap<[i32; 3], String>,
    /// Optional tag anchor metadata: relative position from anchor -> tag list.
    pub tags: BTreeMap<[i32; 3], Vec<String>>,
}

impl BlueprintData {
    pub fn new(name: impl Into<String>, size: [i32; 3]) -> Self {
        Self {
            name: name.into(),
            size,
            anchor: [0, 0, 0],
            blocks: BTreeMap::new(),
            tags: BTreeMap::new(),
        }
    }

    /// Add a block only if the position isn't already occupied (matches `Manager.addPosToList`).
    fn add_if_absent(&mut self, pos: [i32; 3], block: &str) {
        self.blocks.entry(pos).or_insert_with(|| block.to_string());
    }

    /// Count occurrences of each block ID across this blueprint.
    pub fn block_counts(&self) -> BTreeMap<String, usize> {
        let mut counts = BTreeMap::new();
        for b in self.blocks.values() {
            *counts.entry(b.clone()).or_insert(0) += 1;
        }
        counts
    }

    /// Replace every instance of `from` with `to`, returning the number of blocks replaced.
    pub fn replace_block(&mut self, from: &str, to: &str) -> usize {
        let mut changed = 0;
        for b in self.blocks.values_mut() {
            if b == from {
                *b = to.to_string();
                changed += 1;
            }
        }
        changed
    }

    /// Remove every instance of `target`, returning the number of blocks removed.
    pub fn remove_block(&mut self, target: &str) -> usize {
        let before = self.blocks.len();
        self.blocks.retain(|_, b| b != target);
        before - self.blocks.len()
    }

    /// Compute transformed world placements anchored at `origin` with `rot_mir`.
    pub fn placed_blocks(&self, origin: [i32; 3], rot_mir: RotationMirror) -> Vec<([i32; 3], String)> {
        let mut out = Vec::with_capacity(self.blocks.len());
        for (&pos, block) in &self.blocks {
            let rel = [pos[0] - self.anchor[0], pos[1] - self.anchor[1], pos[2] - self.anchor[2]];
            let t = rot_mir.transform_offset(rel);
            out.push(([origin[0] + t[0], origin[1] + t[1], origin[2] + t[2]], block.clone()));
        }
        out
    }

    /// Serialize to Structurize Horizon text blueprint format (`.sbp`).
    pub fn to_sbp(&self) -> String {
        let mut palette: Vec<String> = vec!["minecraft:air".to_string()];
        let mut pal_idx: BTreeMap<String, usize> = BTreeMap::new();
        pal_idx.insert("minecraft:air".to_string(), 0);
        for b in self.blocks.values() {
            if !pal_idx.contains_key(b) {
                let idx = palette.len();
                palette.push(b.clone());
                pal_idx.insert(b.clone(), idx);
            }
        }
        let mut lines = Vec::new();
        lines.push(format!("NAME {}", self.name));
        lines.push(format!("SIZE {} {} {}", self.size[0], self.size[1], self.size[2]));
        lines.push(format!("ANCHOR {} {} {}", self.anchor[0], self.anchor[1], self.anchor[2]));
        for (&rel, list) in &self.tags {
            for tag in list {
                lines.push(format!("TAG {} {} {} {}", rel[0], rel[1], rel[2], tag));
            }
        }
        for p in &palette {
            lines.push(format!("PAL {p}"));
        }
        for (&pos, b) in &self.blocks {
            let idx = pal_idx[b];
            if idx != 0 {
                lines.push(format!("BLK {} {} {} {}", pos[0], pos[1], pos[2], idx));
            }
        }
        lines.join("\n") + "\n"
    }

    /// Parse from Structurize Horizon text blueprint format (`.sbp`).
    pub fn from_sbp(text: &str) -> Result<Self, String> {
        let mut name = "unnamed".to_string();
        let mut size = [0i32; 3];
        let mut anchor = [0i32; 3];
        let mut palette: Vec<String> = Vec::new();
        let mut blocks: BTreeMap<[i32; 3], String> = BTreeMap::new();
        let mut tags: BTreeMap<[i32; 3], Vec<String>> = BTreeMap::new();

        for (line_no, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let parts: Vec<&str> = line.split_whitespace().collect();
            match parts[0] {
                "NAME" => {
                    if parts.len() < 2 {
                        return Err(format!("line {}: NAME missing value", line_no + 1));
                    }
                    name = parts[1..].join("_");
                }
                "SIZE" => {
                    if parts.len() != 4 {
                        return Err(format!("line {}: SIZE expects 3 ints", line_no + 1));
                    }
                    size = [parse_i32(parts[1])?, parse_i32(parts[2])?, parse_i32(parts[3])?];
                }
                "ANCHOR" => {
                    if parts.len() != 4 {
                        return Err(format!("line {}: ANCHOR expects 3 ints", line_no + 1));
                    }
                    anchor = [parse_i32(parts[1])?, parse_i32(parts[2])?, parse_i32(parts[3])?];
                }
                "TAG" => {
                    if parts.len() < 5 {
                        return Err(format!("line {}: TAG expects x y z name", line_no + 1));
                    }
                    let pos = [parse_i32(parts[1])?, parse_i32(parts[2])?, parse_i32(parts[3])?];
                    tags.entry(pos).or_default().push(parts[4].to_string());
                }
                "PAL" => {
                    if parts.len() != 2 {
                        return Err(format!("line {}: PAL expects block id", line_no + 1));
                    }
                    palette.push(parts[1].to_string());
                }
                "BLK" => {
                    if parts.len() != 5 {
                        return Err(format!("line {}: BLK expects x y z palette_idx", line_no + 1));
                    }
                    let pos = [parse_i32(parts[1])?, parse_i32(parts[2])?, parse_i32(parts[3])?];
                    let idx_i = parse_i32(parts[4])?;
                    if idx_i < 0 {
                        return Err(format!("line {}: negative palette index {idx_i}", line_no + 1));
                    }
                    let idx = idx_i as usize;
                    let block = palette
                        .get(idx)
                        .ok_or_else(|| format!("line {}: palette index {} out of range", line_no + 1, idx))?;
                    if block != "minecraft:air" {
                        blocks.insert(pos, block.clone());
                    }
                }
                other => return Err(format!("line {}: unknown directive {other}", line_no + 1)),
            }
        }
        Ok(Self {
            name,
            size,
            anchor,
            blocks,
            tags,
        })
    }
}

fn parse_i32(s: &str) -> Result<i32, String> {
    s.parse::<i32>().map_err(|_| format!("invalid integer: {s}"))
}

/// Generate a blueprint matching `com.ldtteam.structurize.management.Manager.getStructureFromFormula`.
pub fn generate_shape(params: &ShapeParams) -> BlueprintData {
    let h = params.height.clamp(1, MAX_SHAPE_DIM);
    let l = params.length.clamp(1, MAX_SHAPE_DIM);
    let w = params.width.clamp(1, MAX_SHAPE_DIM);
    let freq = params.frequency.max(1);
    let main = params.main_block.as_str();
    let fill = params.fill_block.as_str();
    let hollow = params.hollow;

    match params.shape {
        Shape::Sphere | Shape::HalfSphere | Shape::Bowl => {
            generate_sphere((h / 2).max(1), main, fill, hollow, params.shape)
        }
        Shape::Cube => generate_cube(h, l, w, main, fill, hollow),
        Shape::Wave => generate_wave(h, l, w, freq, main, true),
        Shape::Wave3d => generate_wave(h, l, w, freq, main, false),
        Shape::Cylinder => generate_cylinder(h, l, main, fill, hollow),
        Shape::Pyramid | Shape::UpsideDownPyramid | Shape::Diamond => {
            generate_pyramid(h, main, fill, hollow, params.shape)
        }
        Shape::Cone => generate_cone(h, l, main, fill, hollow),
    }
}

fn generate_cube(height: i32, length: i32, width: i32, main: &str, fill: &str, hollow: bool) -> BlueprintData {
    let mut bp = BlueprintData::new("shape_cube", [length, height, width]);
    for y in 0..height {
        for x in 0..length {
            for z in 0..width {
                let on_shell = x == 0
                    || x == length - 1
                    || y == 0
                    || y == height - 1
                    || z == 0
                    || z == width - 1;
                if on_shell {
                    bp.blocks.insert([x, y, z], main.to_string());
                } else if !hollow {
                    bp.blocks.insert([x, y, z], fill.to_string());
                }
            }
        }
    }
    bp
}

fn generate_sphere(radius: i32, main: &str, fill: &str, hollow: bool, shape: Shape) -> BlueprintData {
    let dim = (radius + 2) * 2;
    let mut bp = BlueprintData::new(format!("shape_{}", shape.as_str()), [dim, dim, dim]);
    let r2 = radius * radius;
    let inner2 = r2 - 2 * radius;

    for y in 0..=radius + 1 {
        for x in 0..=radius + 1 {
            for z in 0..=radius + 1 {
                let d2 = x * x + z * z + y * y;
                if d2 >= r2 {
                    continue;
                }
                if hollow && d2 <= inner2 {
                    continue;
                }
                let block = if d2 > inner2 { main } else { fill };
                if matches!(shape, Shape::HalfSphere | Shape::Sphere) {
                    bp.add_if_absent([radius + x, radius + y, radius + z], block);
                    bp.add_if_absent([radius + x, radius + y, radius - z], block);
                    bp.add_if_absent([radius - x, radius + y, radius + z], block);
                    bp.add_if_absent([radius - x, radius + y, radius - z], block);
                }
                if matches!(shape, Shape::Bowl | Shape::Sphere) {
                    bp.add_if_absent([radius + x, radius - y, radius + z], block);
                    bp.add_if_absent([radius + x, radius - y, radius - z], block);
                    bp.add_if_absent([radius - x, radius - y, radius + z], block);
                    bp.add_if_absent([radius - x, radius - y, radius - z], block);
                }
            }
        }
    }
    bp
}

fn generate_cylinder(height: i32, width: i32, main: &str, fill: &str, hollow: bool) -> BlueprintData {
    let mut bp = BlueprintData::new("shape_cylinder", [width * 2, height, width * 2]);
    let r2 = (width * width) / 4;
    let inner2 = r2 - width;

    for x in 0..width {
        for z in 0..width {
            for y in 0..height {
                let d2 = x * x + z * z;
                let on_shell = d2 > inner2;
                if d2 < r2 && (!hollow || on_shell) {
                    let block = if on_shell { main } else { fill };
                    bp.add_if_absent([width + x, y, width + z], block);
                    bp.add_if_absent([width + x, y, width - z], block);
                    bp.add_if_absent([width - x, y, width + z], block);
                    bp.add_if_absent([width - x, y, width - z], block);
                }
            }
        }
    }
    bp
}

fn generate_pyramid(height: i32, main: &str, fill: &str, hollow: bool, shape: Shape) -> BlueprintData {
    let width = if shape == Shape::Diamond { height } else { height * 2 };
    let half = width / 2;
    let out_y = if shape == Shape::Diamond { width } else { height + 2 };
    let mut bp = BlueprintData::new(format!("shape_{}", shape.as_str()), [width, out_y, width]);

    for y in 0..half {
        for x in 0..half {
            for z in 0..half {
                let is_edge = (x == z && x >= y) || (x == y && x >= z);
                let inside = if hollow {
                    y == z && y >= x
                } else {
                    y >= z && y >= x
                };
                if !(is_edge || inside) {
                    continue;
                }
                if x * z > y * y {
                    continue;
                }
                let block = if (x == z && x >= y) || x == y || y == z {
                    main
                } else {
                    fill
                };
                if matches!(shape, Shape::UpsideDownPyramid | Shape::Diamond) {
                    bp.add_if_absent([half + x, y, half + z], block);
                    bp.add_if_absent([half + x, y, half - z], block);
                    bp.add_if_absent([half - x, y, half + z], block);
                    bp.add_if_absent([half - x, y, half - z], block);
                }
                if matches!(shape, Shape::Pyramid | Shape::Diamond) {
                    let y_off = -y + width - if shape == Shape::Diamond { 2 } else { height };
                    bp.add_if_absent([half + x, y_off, half + z], block);
                    bp.add_if_absent([half + x, y_off, half - z], block);
                    bp.add_if_absent([half - x, y_off, half + z], block);
                    bp.add_if_absent([half - x, y_off, half - z], block);
                }
            }
        }
    }
    bp
}

fn generate_cone(height: i32, radius: i32, main: &str, fill: &str, hollow: bool) -> BlueprintData {
    let total_h = height * 2;
    let mut bp = BlueprintData::new("shape_cone", [radius * 2, total_h, radius * 2]);

    for x in 0..radius {
        for z in 0..radius {
            for y in 0..total_h {
                let r_at_y = radius - y;
                if r_at_y <= 0 {
                    continue;
                }
                let d2 = x * x + z * z;
                let max_d2 = (r_at_y * r_at_y) / 4;
                let shell_d2 = max_d2 - r_at_y;
                let on_shell = d2 > shell_d2;
                if d2 < max_d2 && (!hollow || on_shell) {
                    let block = if on_shell { main } else { fill };
                    bp.add_if_absent([radius + x, y, radius + z], block);
                    bp.add_if_absent([radius + x, y, radius - z], block);
                    bp.add_if_absent([radius - x, y, radius + z], block);
                    bp.add_if_absent([radius - x, y, radius - z], block);
                }
            }
        }
    }
    bp
}

fn generate_wave(height: i32, length: i32, width: i32, frequency: i32, main: &str, is_flat: bool) -> BlueprintData {
    let out_y = height * 2 + 1 + if is_flat { 0 } else { length * 2 };
    let mut bp = BlueprintData::new(
        if is_flat { "shape_wave" } else { "shape_wave_3d" },
        [width, out_y, length * 2 + 1],
    );

    for x in 0..width {
        for z in 0..length {
            let base = if is_flat { 0.0 } else { z as f64 };
            let wave = base + (frequency as f64) * ((x as f64) / (height as f64)).sin();
            let y1 = (wave + frequency as f64).floor() as i32;
            let z1 = if is_flat { 0 } else { length } + z;
            bp.add_if_absent([x, y1, z1], main);
            if !is_flat {
                let z2 = length - z;
                let y2 = (wave + length as f64 - 1.0 + frequency as f64).floor() as i32;
                bp.add_if_absent([x, y2, z2], main);
                bp.add_if_absent([x, y2, z + 1], main);
                bp.add_if_absent([x, y2, (length * 2 - 1) - z], main);
            }
        }
    }
    bp
}

// ============================================================================
// Caliper measurement (exact parity with ItemCaliper.handlePlayerMessage)
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaliperMeasurement {
    /// Inclusive lengths (`abs(delta) + 1`) for each non-zero axis, in X, Y, Z order.
    pub dims: Vec<i32>,
}

impl CaliperMeasurement {
    pub fn lang_key(&self) -> &'static str {
        match self.dims.len() {
            0 => "item.caliper.message.0d",
            1 => "item.caliper.message.1d",
            2 => "item.caliper.message.2d",
            _ => "item.caliper.message.3d",
        }
    }

    pub fn format_message(&self) -> String {
        match self.dims.as_slice() {
            [] => "That's the same block!".to_string(),
            [a] => format!("That's a {a} blocks line"),
            [a, b] => format!("That's a {a} by {b} blocks square"),
            [a, b, c] => format!("That's a {a} by {b} by {c} blocks cube"),
            _ => "That's the same block!".to_string(),
        }
    }
}

pub fn measure_caliper(a: [i32; 3], b: [i32; 3]) -> CaliperMeasurement {
    let mut dims = Vec::with_capacity(3);
    for i in 0..3 {
        let d = (b[i] - a[i]).abs();
        if d != 0 {
            dims.push(d + 1);
        }
    }
    CaliperMeasurement { dims }
}

// ============================================================================
// Scan Tool / Area Selection
// ============================================================================

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PosSelection {
    pub pos1: Option<[i32; 3]>,
    pub pos2: Option<[i32; 3]>,
    pub anchor: Option<[i32; 3]>,
    pub name: String,
}

impl PosSelection {
    /// Normalized `(min, max)` inclusive corners if both positions are set.
    pub fn bounds(&self) -> Option<([i32; 3], [i32; 3])> {
        let a = self.pos1?;
        let b = self.pos2?;
        let min = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
        let max = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
        Some((min, max))
    }

    /// Inclusive dimensions `[sx, sy, sz]`.
    pub fn size(&self) -> Option<[i32; 3]> {
        let (min, max) = self.bounds()?;
        Some([max[0] - min[0] + 1, max[1] - min[1] + 1, max[2] - min[2] + 1])
    }

    /// Total block count in the selection box.
    pub fn volume(&self) -> Option<i64> {
        let s = self.size()?;
        Some(i64::from(s[0]) * i64::from(s[1]) * i64::from(s[2]))
    }

    /// Whether the selection volume fits within `limit`.
    pub fn fits_limit(&self, limit: usize) -> bool {
        self.volume().is_some_and(|v| v > 0 && v <= limit as i64)
    }

    /// Record a corner click: alternates setting `pos1` and `pos2` (matches `AbstractItemWithPosSelector`).
    pub fn set_next_corner(&mut self, pos: [i32; 3]) -> &'static str {
        if self.pos1.is_none() || self.pos2.is_some() {
            self.pos1 = Some(pos);
            self.pos2 = None;
            "pos1"
        } else {
            self.pos2 = Some(pos);
            "pos2"
        }
    }
}

/// Multi-slot scan tool data (10 slots matching `ScanToolData`).
#[derive(Clone, Debug)]
pub struct ScanToolState {
    pub active_slot: usize,
    pub slots: Vec<PosSelection>,
}

impl Default for ScanToolState {
    fn default() -> Self {
        Self {
            active_slot: 0,
            slots: vec![PosSelection::default(); 10],
        }
    }
}

impl ScanToolState {
    pub fn current(&self) -> &PosSelection {
        &self.slots[self.active_slot.min(self.slots.len() - 1)]
    }

    pub fn current_mut(&mut self) -> &mut PosSelection {
        let idx = self.active_slot.min(self.slots.len() - 1);
        &mut self.slots[idx]
    }

    pub fn set_slot(&mut self, slot: usize) -> bool {
        if slot < self.slots.len() {
            self.active_slot = slot;
            true
        } else {
            false
        }
    }
}

// ============================================================================
// Tag Anchor Data (matches BlockEntityTagSubstitution / IBlueprintDataProviderBE)
// ============================================================================

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TagAnchorData {
    pub schematic_name: String,
    pub path: String,
    pub corner1: Option<[i32; 3]>,
    pub corner2: Option<[i32; 3]>,
    /// Map of relative `[dx, dy, dz]` from anchor to ordered tag names.
    pub tags: BTreeMap<[i32; 3], Vec<String>>,
}

impl TagAnchorData {
    pub fn rel_pos(anchor: [i32; 3], target: [i32; 3]) -> [i32; 3] {
        [target[0] - anchor[0], target[1] - anchor[1], target[2] - anchor[2]]
    }

    pub fn add_tag(&mut self, anchor: [i32; 3], target: [i32; 3], tag: &str) -> Result<bool, &'static str> {
        let clean = tag.trim();
        if !is_valid_tag_name(clean) {
            return Err("invalid tag name");
        }
        let rel = Self::rel_pos(anchor, target);
        let list = self.tags.entry(rel).or_default();
        if list.iter().any(|t| t == clean) {
            return Ok(false);
        }
        list.push(clean.to_string());
        Ok(true)
    }

    pub fn remove_tag(&mut self, anchor: [i32; 3], target: [i32; 3], tag: &str) -> bool {
        let rel = Self::rel_pos(anchor, target);
        let Some(list) = self.tags.get_mut(&rel) else {
            return false;
        };
        let before = list.len();
        list.retain(|t| t != tag);
        let removed = list.len() != before;
        if list.is_empty() {
            self.tags.remove(&rel);
        }
        removed
    }

    pub fn tags_at(&self, anchor: [i32; 3], target: [i32; 3]) -> &[String] {
        let rel = Self::rel_pos(anchor, target);
        self.tags.get(&rel).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn total_tag_count(&self) -> usize {
        self.tags.values().map(Vec::len).sum()
    }

    /// Encode to compact deterministic string for block entity NBT storage.
    pub fn encode(&self) -> String {
        let mut lines = Vec::new();
        if !self.schematic_name.is_empty() {
            lines.push(format!("S {}", self.schematic_name));
        }
        if !self.path.is_empty() {
            lines.push(format!("P {}", self.path));
        }
        for (&rel, list) in &self.tags {
            for t in list {
                lines.push(format!("T {} {} {} {}", rel[0], rel[1], rel[2], t));
            }
        }
        lines.join("\n")
    }

    /// Decode from block entity NBT string.
    pub fn decode(text: &str) -> Self {
        let mut data = Self::default();
        for line in text.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            match parts.as_slice() {
                ["S", name] => data.schematic_name = (*name).to_string(),
                ["P", path] => data.path = (*path).to_string(),
                ["T", x, y, z, tag] => {
                    if let (Ok(rx), Ok(ry), Ok(rz)) = (x.parse(), y.parse(), z.parse()) {
                        data.tags.entry([rx, ry, rz]).or_default().push((*tag).to_string());
                    }
                }
                _ => {}
            }
        }
        data
    }
}

// ============================================================================
// Ticked Operation Queue & Undo/Redo Cache (matches Manager.java)
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockEdit {
    pub pos: [i32; 3],
    pub new_block: String,
    pub old_block: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeRecord {
    pub id: i32,
    pub player: u128,
    pub dimension: String,
    pub description: String,
    pub entries: Vec<BlockEdit>,
    pub done: bool,
    pub undone: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UndoRedoError {
    NotFound,
    InProgress,
}

#[derive(Clone, Debug)]
struct QueuedOp {
    record_id: i32,
    player: u128,
    dimension: String,
    is_history_replay: bool,
    pending: VecDeque<BlockEdit>,
}

#[derive(Debug)]
pub struct OperationQueue {
    next_id: i32,
    max_ops_per_tick: usize,
    max_cached_changes: usize,
    queue: VecDeque<QueuedOp>,
    history: BTreeMap<u128, Vec<ChangeRecord>>,
}

impl Default for OperationQueue {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_OPERATIONS_PER_TICK, DEFAULT_MAX_CACHED_CHANGES)
    }
}

impl OperationQueue {
    pub fn new(max_ops_per_tick: usize, max_cached_changes: usize) -> Self {
        Self {
            next_id: 1,
            max_ops_per_tick: max_ops_per_tick.max(1),
            max_cached_changes,
            queue: VecDeque::new(),
            history: BTreeMap::new(),
        }
    }

    pub fn pending_blocks(&self) -> usize {
        self.queue.iter().map(|op| op.pending.len()).sum()
    }

    /// Enqueue a new world edit operation and return its assigned operation ID.
    pub fn enqueue(
        &mut self,
        player: u128,
        dimension: impl Into<String>,
        description: impl Into<String>,
        edits: Vec<BlockEdit>,
    ) -> i32 {
        let id = self.next_id;
        self.next_id += 1;
        let dim = dimension.into();
        let desc = description.into();
        self.queue.push_back(QueuedOp {
            record_id: id,
            player,
            dimension: dim.clone(),
            is_history_replay: false,
            pending: edits.into(),
        });
        if self.max_cached_changes > 0 {
            let list = self.history.entry(player).or_default();
            list.insert(
                0,
                ChangeRecord {
                    id,
                    player,
                    dimension: dim,
                    description: desc,
                    entries: Vec::new(),
                    done: false,
                    undone: false,
                },
            );
            list.truncate(self.max_cached_changes);
        }
        id
    }

    fn is_queued(&self, player: u128, op_id: i32) -> bool {
        self.queue
            .iter()
            .any(|op| op.player == player && op.record_id == op_id)
    }

    /// Record the previous world state of an applied edit into the matching change record.
    pub fn record_applied(&mut self, record_id: i32, player: u128, edit: BlockEdit) {
        if let Some(list) = self.history.get_mut(&player)
            && let Some(rec) = list.iter_mut().find(|r| r.id == record_id)
        {
            rec.entries.push(edit);
        }
    }

    /// Advance the queue by up to `max_ops_per_tick` edits.
    /// Returns `(record_id, player, dimension, is_history_replay, edit)` tuples to apply.
    pub fn pop_tick_batch(&mut self) -> Vec<(i32, u128, String, bool, BlockEdit)> {
        let mut batch = Vec::new();
        while batch.len() < self.max_ops_per_tick {
            let Some(front) = self.queue.front_mut() else {
                break;
            };
            if let Some(edit) = front.pending.pop_front() {
                batch.push((
                    front.record_id,
                    front.player,
                    front.dimension.clone(),
                    front.is_history_replay,
                    edit,
                ));
                if front.pending.is_empty() {
                    let finished = self.queue.pop_front().unwrap();
                    self.mark_done(finished.player, finished.record_id);
                }
            } else {
                let finished = self.queue.pop_front().unwrap();
                self.mark_done(finished.player, finished.record_id);
            }
        }
        batch
    }

    fn mark_done(&mut self, player: u128, record_id: i32) {
        if let Some(list) = self.history.get_mut(&player)
            && let Some(rec) = list.iter_mut().find(|r| r.id == record_id)
        {
            rec.done = true;
        }
    }

    /// Schedule an undo for `op_id` (or latest completed non-undone op if `op_id` is `None`).
    pub fn undo(&mut self, player: u128, op_id: Option<i32>) -> Result<i32, UndoRedoError> {
        let target_id = {
            let list = self.history.get(&player).ok_or(UndoRedoError::NotFound)?;
            let rec = match op_id {
                Some(id) => list.iter().find(|r| r.id == id).ok_or(UndoRedoError::NotFound)?,
                None => list
                    .iter()
                    .find(|r| r.done && !r.undone)
                    .ok_or(UndoRedoError::NotFound)?,
            };
            if !rec.done || self.is_queued(player, rec.id) {
                return Err(UndoRedoError::InProgress);
            }
            rec.id
        };
        let list = self.history.get_mut(&player).ok_or(UndoRedoError::NotFound)?;
        let rec = list
            .iter_mut()
            .find(|r| r.id == target_id)
            .ok_or(UndoRedoError::NotFound)?;
        let edits: VecDeque<BlockEdit> = rec
            .entries
            .iter()
            .rev()
            .filter_map(|e| {
                Some(BlockEdit {
                    pos: e.pos,
                    new_block: e.old_block.clone()?,
                    old_block: Some(e.new_block.clone()),
                })
            })
            .collect();
        rec.undone = true;
        let id = rec.id;
        let dim = rec.dimension.clone();
        self.queue.push_back(QueuedOp {
            record_id: id,
            player,
            dimension: dim,
            is_history_replay: true,
            pending: edits,
        });
        Ok(id)
    }

    /// Schedule a redo for `op_id` (or latest undone op if `op_id` is `None`).
    pub fn redo(&mut self, player: u128, op_id: Option<i32>) -> Result<i32, UndoRedoError> {
        let target_id = {
            let list = self.history.get(&player).ok_or(UndoRedoError::NotFound)?;
            let rec = match op_id {
                Some(id) => list.iter().find(|r| r.id == id).ok_or(UndoRedoError::NotFound)?,
                None => list
                    .iter()
                    .find(|r| r.done && r.undone)
                    .ok_or(UndoRedoError::NotFound)?,
            };
            if !rec.done || self.is_queued(player, rec.id) {
                return Err(UndoRedoError::InProgress);
            }
            rec.id
        };
        let list = self.history.get_mut(&player).ok_or(UndoRedoError::NotFound)?;
        let rec = list
            .iter_mut()
            .find(|r| r.id == target_id)
            .ok_or(UndoRedoError::NotFound)?;
        let edits: VecDeque<BlockEdit> = rec
            .entries
            .iter()
            .map(|e| BlockEdit {
                pos: e.pos,
                new_block: e.new_block.clone(),
                old_block: e.old_block.clone(),
            })
            .collect();
        rec.undone = false;
        let id = rec.id;
        let dim = rec.dimension.clone();
        self.queue.push_back(QueuedOp {
            record_id: id,
            player,
            dimension: dim,
            is_history_replay: true,
            pending: edits,
        });
        Ok(id)
    }

    /// Summary list of a player's history: `(id, description, done, undone, block_count)`.
    pub fn history(&self, player: u128) -> Vec<(i32, &str, bool, bool, usize)> {
        self.history
            .get(&player)
            .map(|list| {
                list.iter()
                    .map(|r| (r.id, r.description.as_str(), r.done, r.undone, r.entries.len()))
                    .collect()
            })
            .unwrap_or_default()
    }
}

// ============================================================================
// Blueprint Store (bounded cache matching ServerConfiguration.maxCachedSchematics)
// ============================================================================

#[derive(Debug)]
pub struct BlueprintStore {
    max_cached: usize,
    entries: BTreeMap<String, BlueprintData>,
    order: VecDeque<String>,
}

impl Default for BlueprintStore {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_CACHED_SCHEMATICS)
    }
}

impl BlueprintStore {
    pub fn new(max_cached: usize) -> Self {
        Self {
            max_cached: max_cached.max(1),
            entries: BTreeMap::new(),
            order: VecDeque::new(),
        }
    }

    pub fn save(&mut self, name: impl Into<String>, bp: BlueprintData) {
        let key = name.into();
        if !self.entries.contains_key(&key) {
            while self.entries.len() >= self.max_cached {
                if let Some(oldest) = self.order.pop_front() {
                    self.entries.remove(&oldest);
                } else {
                    break;
                }
            }
            self.order.push_back(key.clone());
        }
        self.entries.insert(key, bp);
    }

    pub fn get(&self, name: &str) -> Option<&BlueprintData> {
        self.entries.get(name)
    }

    pub fn names(&self) -> Vec<&str> {
        self.entries.keys().map(String::as_str).collect()
    }

    pub fn remove(&mut self, name: &str) -> bool {
        self.order.retain(|k| k != name);
        self.entries.remove(name).is_some()
    }
}
