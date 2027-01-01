//! Pure domain rules for FTB Ultimine (zero Horizon types; unit-tested in `tests/logic`).
//!
//! Clean-room Rust implementation matching FTB Ultimine 2101.1.15 (ATM10 Aeronautics)
//! mechanics: 6 built-in mining shapes, outer-edge outline merging, server/client TOML
//! configs, exhaustion/experience/cooldown/tool-protection rules, crop harvesting, and
//! vanilla log stripping / copper scraping & unwaxing / hoe tilling / shovel flattening.

use std::collections::{BTreeSet, VecDeque};

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "ftbultimine";

/// Default maximum number of blocks broken/affected in one ultimine action.
pub const DEFAULT_MAX_BLOCKS: usize = 64;
/// Hard upper bound accepted by config / commands (matches `FTBUltimineServerConfig`).
pub const MAX_BLOCKS_HARD_LIMIT: usize = 32_768;
/// Warning threshold in upstream config handler.
pub const WARN_MAX_BLOCKS: usize = 8_192;

/// Default hunger exhaustion multiplier per block ultimined.
/// Actual exhaustion added per block is `exhaustion_per_block * 0.005` (matching bytecode).
pub const DEFAULT_EXHAUSTION_PER_BLOCK: f64 = 20.0;
/// Vanilla base exhaustion constant multiplied by `exhaustion_per_block`.
pub const EXHAUSTION_BASE_FACTOR: f64 = 0.005;

/// Default experience cost per block ultimined (applied to `broken - 1` blocks).
pub const DEFAULT_EXPERIENCE_PER_BLOCK: f64 = 0.0;

/// Default cooldown in ticks between ultimine uses.
pub const DEFAULT_COOLDOWN_TICKS: u64 = 0;

/// Default minimum remaining durability to preserve (0 = disabled).
pub const DEFAULT_PREVENT_TOOL_BREAK: i32 = 0;

/// Default shape merge tags in shapeless mode.
pub const DEFAULT_MERGE_TAGS_SHAPELESS: &[&str] = &[
    "minecraft:base_stone_overworld",
    "c:ores/*",
    "forge:ores/*",
];

/// Default shape merge tags in shaped modes.
pub const DEFAULT_MERGE_TAGS_SHAPED: &[&str] = &["*"];

/// 3D integer block position `[x, y, z]`.
pub type Pos3 = [i32; 3];

/// Validate a Horizon identifier or namespace.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase()
                || b.is_ascii_digit()
                || matches!(b, b'_' | b'-' | b'.' | b':' | b'/')
        })
}

/// Cardinal block face / direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    Down,
    Up,
    North,
    South,
    West,
    East,
}

impl Face {
    /// Unit step vector `[dx, dy, dz]`.
    pub const fn step(self) -> Pos3 {
        match self {
            Self::Down => [0, -1, 0],
            Self::Up => [0, 1, 0],
            Self::North => [0, 0, -1],
            Self::South => [0, 0, 1],
            Self::West => [-1, 0, 0],
            Self::East => [1, 0, 0],
        }
    }

    /// Opposite face.
    pub const fn opposite(self) -> Self {
        match self {
            Self::Down => Self::Up,
            Self::Up => Self::Down,
            Self::North => Self::South,
            Self::South => Self::North,
            Self::West => Self::East,
            Self::East => Self::West,
        }
    }

    /// Whether this face points along the Y axis.
    pub const fn is_vertical(self) -> bool {
        matches!(self, Self::Down | Self::Up)
    }

    /// Convert a `[dx, dy, dz]` step vector into a [`Face`].
    pub const fn from_step(step: Pos3) -> Self {
        match step {
            [0, -1, 0] => Self::Down,
            [0, 1, 0] => Self::Up,
            [0, 0, -1] => Self::North,
            [0, 0, 1] => Self::South,
            [-1, 0, 0] => Self::West,
            [1, 0, 0] => Self::East,
            _ => Self::North,
        }
    }

    /// Infer horizontal facing from player yaw (degrees, Minecraft convention: 0=south, 90=west).
    pub fn from_yaw(yaw_deg: f32) -> Self {
        let norm = yaw_deg.rem_euclid(360.0);
        if (45.0..135.0).contains(&norm) {
            Self::West
        } else if (135.0..225.0).contains(&norm) {
            Self::North
        } else if (225.0..315.0).contains(&norm) {
            Self::East
        } else {
            Self::South
        }
    }
}

/// Built-in mining shapes in exact FTB Ultimine registration order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum ShapeKind {
    #[default]
    Shapeless = 0,
    SmallTunnel = 1,
    SmallSquare = 2,
    LargeTunnel = 3,
    MiningTunnel = 4,
    EscapeTunnel = 5,
}

impl ShapeKind {
    /// All built-in shapes in registration order.
    pub const ALL: [Self; 6] = [
        Self::Shapeless,
        Self::SmallTunnel,
        Self::SmallSquare,
        Self::LargeTunnel,
        Self::MiningTunnel,
        Self::EscapeTunnel,
    ];

    /// Total number of registered shapes.
    pub const COUNT: usize = Self::ALL.len();

    /// Zero-based index in registration order.
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Namespaced ID (`ftbultimine:<slug>`).
    pub const fn id(self) -> &'static str {
        match self {
            Self::Shapeless => "ftbultimine:shapeless",
            Self::SmallTunnel => "ftbultimine:small_tunnel",
            Self::SmallSquare => "ftbultimine:small_square",
            Self::LargeTunnel => "ftbultimine:large_tunnel",
            Self::MiningTunnel => "ftbultimine:mining_tunnel",
            Self::EscapeTunnel => "ftbultimine:escape_tunnel",
        }
    }

    /// Short slug without namespace.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Shapeless => "shapeless",
            Self::SmallTunnel => "small_tunnel",
            Self::SmallSquare => "small_square",
            Self::LargeTunnel => "large_tunnel",
            Self::MiningTunnel => "mining_tunnel",
            Self::EscapeTunnel => "escape_tunnel",
        }
    }

    /// Clean-room human-readable label for HUD/chat.
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Shapeless => "Shapeless",
            Self::SmallTunnel => "Small Tunnel",
            Self::SmallSquare => "Small Square (3x3)",
            Self::LargeTunnel => "Large Tunnel (3x3)",
            Self::MiningTunnel => "Mining Tunnel (Stairs Down)",
            Self::EscapeTunnel => "Escape Tunnel (Stairs Up)",
        }
    }

    /// Whether this is the default shape (`shapeless`).
    pub const fn is_default(self) -> bool {
        matches!(self, Self::Shapeless)
    }

    /// Whether this shape is indeterminate (`shapeless`), matching upstream `Shape.isIndeterminateShape`.
    pub const fn is_indeterminate(self) -> bool {
        matches!(self, Self::Shapeless)
    }

    /// Whether this shape is a shaped mining pattern (uses `merge_tags_shaped`).
    pub const fn is_shaped(self) -> bool {
        !self.is_indeterminate()
    }

    /// Wrap an arbitrary index into `0..COUNT`, matching `ShapeRegistry.getShape`.
    pub fn from_index(index: i32) -> Self {
        let len = Self::COUNT as i32;
        let wrapped = index.rem_euclid(len) as usize;
        Self::ALL[wrapped]
    }

    /// Cycle forward (`+1`) or backward (`-1`) with wraparound.
    pub fn cycle(self, delta: i32) -> Self {
        Self::from_index(self.index() as i32 + delta)
    }

    /// Parse a shape ID with or without the `ftbultimine:` (or Brigadier-default `minecraft:`) prefix.
    pub fn from_id(raw: &str) -> Option<Self> {
        let slug = raw
            .strip_prefix("ftbultimine:")
            .or_else(|| raw.strip_prefix("minecraft:"))
            .unwrap_or(raw);
        match slug {
            "shapeless" => Some(Self::Shapeless),
            "small_tunnel" => Some(Self::SmallTunnel),
            "small_square" => Some(Self::SmallSquare),
            "large_tunnel" => Some(Self::LargeTunnel),
            "mining_tunnel" => Some(Self::MiningTunnel),
            "escape_tunnel" => Some(Self::EscapeTunnel),
            _ => None,
        }
    }
}

/// 26 3D neighbor offsets matching `ShapelessShape.NEIGHBOR_POSITIONS`.
pub fn neighbor_offsets_3d() -> Vec<Pos3> {
    let mut out = Vec::with_capacity(26);
    for dx in -1..=1 {
        for dy in -1..=1 {
            for dz in -1..=1 {
                if dx != 0 || dy != 0 || dz != 0 {
                    out.push([dx, dy, dz]);
                }
            }
        }
    }
    out
}

/// 26 plant/crop neighbor offsets matching `ShapelessShape.NEIGHBOR_POSITIONS_PLANT`:
/// 5x5 horizontal ring excluding origin, plus `(0, 1, 0)` and `(0, -1, 0)`.
pub fn neighbor_offsets_plant() -> Vec<Pos3> {
    let mut out = Vec::with_capacity(26);
    for dx in -2..=2 {
        for dz in -2..=2 {
            if dx != 0 || dz != 0 {
                out.push([dx, 0, dz]);
            }
        }
    }
    out.push([0, 1, 0]);
    out.push([0, -1, 0]);
    out
}

/// Squared Euclidean distance between two block positions.
#[inline]
pub fn dist_sq(a: Pos3, b: Pos3) -> i64 {
    let dx = (a[0] as i64) - (b[0] as i64);
    let dy = (a[1] as i64) - (b[1] as i64);
    let dz = (a[2] as i64) - (b[2] as i64);
    dx * dx + dy * dy + dz * dz
}

/// Offset a block position by `[dx, dy, dz]`.
#[inline]
pub fn offset(pos: Pos3, d: Pos3) -> Pos3 {
    [
        pos[0].saturating_add(d[0]),
        pos[1].saturating_add(d[1]),
        pos[2].saturating_add(d[2]),
    ]
}

/// Compute the ordered list of block positions matched by `shape`.
///
/// Mirrors the exact algorithms of all 6 shapes in FTB Ultimine 2101.1.15.
/// `matcher(pos)` returns `true` if the block at `pos` is eligible to be included.
pub fn compute_shape<F>(
    shape: ShapeKind,
    origin: Pos3,
    face: Face,
    player_facing: Face,
    max_blocks: usize,
    is_crop: bool,
    mut matcher: F,
) -> Vec<Pos3>
where
    F: FnMut(Pos3) -> bool,
{
    if max_blocks == 0 {
        return Vec::new();
    }
    match shape {
        ShapeKind::Shapeless => compute_shapeless(origin, max_blocks, is_crop, &mut matcher),
        ShapeKind::SmallTunnel => compute_small_tunnel(origin, face, max_blocks, &mut matcher),
        ShapeKind::SmallSquare => {
            compute_large_tunnel_with_depth(origin, face, max_blocks, 1, &mut matcher)
        }
        ShapeKind::LargeTunnel => {
            compute_large_tunnel_with_depth(origin, face, max_blocks, usize::MAX, &mut matcher)
        }
        ShapeKind::MiningTunnel => {
            compute_diagonal_tunnel(origin, face, player_facing, -1, max_blocks, &mut matcher)
        }
        ShapeKind::EscapeTunnel => {
            compute_diagonal_tunnel(origin, face, player_facing, 1, max_blocks, &mut matcher)
        }
    }
}

fn compute_shapeless<F: FnMut(Pos3) -> bool>(
    origin: Pos3,
    max_blocks: usize,
    is_crop: bool,
    matcher: &mut F,
) -> Vec<Pos3> {
    let neighbors = if is_crop {
        neighbor_offsets_plant()
    } else {
        neighbor_offsets_3d()
    };
    let mut visited = BTreeSet::new();
    let mut found = BTreeSet::new();
    let mut queue = VecDeque::new();

    queue.push_back(origin);
    visited.insert(origin);

    while let Some(pos) = queue.pop_front() {
        if !matcher(pos) {
            continue;
        }
        if !found.insert(pos) {
            continue;
        }
        if found.len() >= max_blocks {
            break;
        }
        for d in &neighbors {
            let next = offset(pos, *d);
            if visited.insert(next) {
                queue.push_back(next);
            }
        }
    }

    let mut out: Vec<Pos3> = found.into_iter().collect();
    out.sort_by_key(|p| (dist_sq(origin, *p), *p));
    out.truncate(max_blocks);
    out
}

fn compute_small_tunnel<F: FnMut(Pos3) -> bool>(
    origin: Pos3,
    face: Face,
    max_blocks: usize,
    matcher: &mut F,
) -> Vec<Pos3> {
    let opp = face.opposite().step();
    let mut out = Vec::with_capacity(max_blocks.min(64));
    for i in 0..max_blocks {
        let d = i as i32;
        let pos = [
            origin[0].saturating_add(opp[0].saturating_mul(d)),
            origin[1].saturating_add(opp[1].saturating_mul(d)),
            origin[2].saturating_add(opp[2].saturating_mul(d)),
        ];
        if !matcher(pos) {
            break;
        }
        out.push(pos);
    }
    out
}

fn compute_large_tunnel_with_depth<F: FnMut(Pos3) -> bool>(
    origin: Pos3,
    face: Face,
    max_blocks: usize,
    max_depth: usize,
    matcher: &mut F,
) -> Vec<Pos3> {
    let mut out = Vec::with_capacity(9.min(max_blocks));
    out.push(origin);
    let mut layer_center = origin;
    let opp = face.opposite().step();

    for depth in 0..max_depth {
        if out.len() >= max_blocks {
            break;
        }
        let start_len = out.len();
        'plane: for a in -1..=1 {
            for b in -1..=1 {
                if depth == 0 && a == 0 && b == 0 {
                    continue;
                }
                let pos = match face {
                    Face::West | Face::East => offset(layer_center, [0, a, b]),
                    Face::Down | Face::Up => offset(layer_center, [a, 0, b]),
                    Face::North | Face::South => offset(layer_center, [a, b, 0]),
                };
                if matcher(pos) {
                    out.push(pos);
                    if out.len() >= max_blocks {
                        break 'plane;
                    }
                }
            }
        }
        if out.len() == start_len {
            break;
        }
        layer_center = offset(layer_center, opp);
    }
    out
}

fn compute_diagonal_tunnel<F: FnMut(Pos3) -> bool>(
    origin: Pos3,
    face: Face,
    player_facing: Face,
    y_dir: i32,
    max_blocks: usize,
    matcher: &mut F,
) -> Vec<Pos3> {
    let eff = if face.is_vertical() {
        player_facing.opposite()
    } else {
        face
    };
    let step = eff.step();
    let mut out = Vec::with_capacity(max_blocks.min(64));
    for i in 0..max_blocks {
        let d = i as i32;
        let pos = [
            origin[0].saturating_add((-step[0]).saturating_mul(d)),
            origin[1].saturating_add(y_dir.saturating_mul(d)),
            origin[2].saturating_add((-step[2]).saturating_mul(d)),
        ];
        if !matcher(pos) {
            break;
        }
        out.push(pos);
    }
    out
}

/// An undirected unit edge between two block-corner vertices, used to draw crisp outlines.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Edge {
    pub a: Pos3,
    pub b: Pos3,
}

impl Edge {
    /// Canonical undirected edge ordering.
    pub fn new(p1: Pos3, p2: Pos3) -> Self {
        if p1 <= p2 {
            Self { a: p1, b: p2 }
        } else {
            Self { a: p2, b: p1 }
        }
    }
}

/// Compute outer silhouette wireframe edges for a set of selected blocks.
///
/// Mirrors `ShapeMerger`: an edge between two corners is emitted when an odd number of
/// incident faces or only boundary faces share it (specifically: emit edges of each exposed
/// face where the two faces sharing that edge are perpendicular, skipping flat coplanar
/// internal seams so the outline wraps cleanly around the whole vein).
pub fn merge_shape_edges(positions: &[Pos3]) -> Vec<Edge> {
    let set: BTreeSet<Pos3> = positions.iter().copied().collect();
    if set.is_empty() {
        return Vec::new();
    }

    // For each unit cube edge, record which of the 4 adjacent face normals are exposed.
    // Encode the 4 neighbor slots for each axis-aligned edge:
    // - X-aligned edge at (x, y, z) -> (x+1, y, z): adjacent voxels in YZ plane
    // - Y-aligned edge at (x, y, z) -> (x, y+1, z): adjacent voxels in XZ plane
    // - Z-aligned edge at (x, y, z) -> (x, y, z+1): adjacent voxels in XY plane
    let mut candidate_edges: BTreeSet<Edge> = BTreeSet::new();
    for &p in &set {
        let [x, y, z] = p;
        // 12 edges of unit cube [x..x+1, y..y+1, z..z+1]
        let edges = [
            // X-aligned
            ([x, y, z], [x + 1, y, z]),
            ([x, y + 1, z], [x + 1, y + 1, z]),
            ([x, y, z + 1], [x + 1, y, z + 1]),
            ([x, y + 1, z + 1], [x + 1, y + 1, z + 1]),
            // Y-aligned
            ([x, y, z], [x, y + 1, z]),
            ([x + 1, y, z], [x + 1, y + 1, z]),
            ([x, y, z + 1], [x, y + 1, z + 1]),
            ([x + 1, y, z + 1], [x + 1, y + 1, z + 1]),
            // Z-aligned
            ([x, y, z], [x, y, z + 1]),
            ([x + 1, y, z], [x + 1, y, z + 1]),
            ([x, y + 1, z], [x, y + 1, z + 1]),
            ([x + 1, y + 1, z], [x + 1, y + 1, z + 1]),
        ];
        for (a, b) in edges {
            candidate_edges.insert(Edge::new(a, b));
        }
    }

    let mut out = Vec::new();
    for edge in candidate_edges {
        let [x, y, z] = edge.a;
        let dx = edge.b[0] - edge.a[0];
        let dy = edge.b[1] - edge.a[1];
        let dz = edge.b[2] - edge.a[2];
        // The 4 voxels sharing this edge:
        let occ: [bool; 4] = if dx == 1 {
            [
                set.contains(&[x, y - 1, z - 1]),
                set.contains(&[x, y, z - 1]),
                set.contains(&[x, y - 1, z]),
                set.contains(&[x, y, z]),
            ]
        } else if dy == 1 {
            [
                set.contains(&[x - 1, y, z - 1]),
                set.contains(&[x, y, z - 1]),
                set.contains(&[x - 1, y, z]),
                set.contains(&[x, y, z]),
            ]
        } else if dz == 1 {
            [
                set.contains(&[x - 1, y - 1, z]),
                set.contains(&[x, y - 1, z]),
                set.contains(&[x - 1, y, z]),
                set.contains(&[x, y, z]),
            ]
        } else {
            continue;
        };
        let count = occ.iter().filter(|&&b| b).count();
        // 1 occupied = convex outer corner; 3 occupied = concave inner corner;
        // 2 diagonal occupied (0&3 or 1&2) = touching corners.
        // 2 adjacent occupied = flat face seam (skip!); 4 occupied = interior (skip!).
        let is_silhouette =
            count == 1 || count == 3 || (count == 2 && (occ[0] == occ[3] && occ[1] == occ[2]));
        if is_silhouette {
            out.push(edge);
        }
    }
    out
}

/// Server configuration matching `FTBUltimineServerConfig`.
#[derive(Clone, Debug, PartialEq)]
pub struct ServerConfig {
    pub right_click_axe: bool,
    pub right_click_shovel: bool,
    pub right_click_hoe: bool,
    pub right_click_harvesting: bool,
    pub right_click_crystals: bool,
    pub single_crop_harvesting: bool,
    pub max_blocks: usize,
    pub exhaustion_per_block: f64,
    pub experience_per_block: f64,
    pub require_tool: bool,
    pub require_valid_tool_for_block: bool,
    pub ultimine_cooldown: u64,
    pub merge_tags_shapeless: Vec<String>,
    pub merge_tags_shaped: Vec<String>,
    pub prevent_tool_break: i32,
    pub cancel_on_block_break_fail: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            right_click_axe: true,
            right_click_shovel: true,
            right_click_hoe: true,
            right_click_harvesting: true,
            right_click_crystals: true,
            single_crop_harvesting: true,
            max_blocks: DEFAULT_MAX_BLOCKS,
            exhaustion_per_block: DEFAULT_EXHAUSTION_PER_BLOCK,
            experience_per_block: DEFAULT_EXPERIENCE_PER_BLOCK,
            require_tool: false,
            require_valid_tool_for_block: false,
            ultimine_cooldown: DEFAULT_COOLDOWN_TICKS,
            merge_tags_shapeless: DEFAULT_MERGE_TAGS_SHAPELESS
                .iter()
                .map(|s| (*s).to_owned())
                .collect(),
            merge_tags_shaped: DEFAULT_MERGE_TAGS_SHAPED
                .iter()
                .map(|s| (*s).to_owned())
                .collect(),
            prevent_tool_break: DEFAULT_PREVENT_TOOL_BREAK,
            cancel_on_block_break_fail: false,
        }
    }
}

impl ServerConfig {
    /// Serialize default/current config as clean TOML for Horizon's `register_configs`.
    pub fn to_toml(&self) -> String {
        let fmt_list = |items: &[String]| {
            items
                .iter()
                .map(|s| format!("\"{s}\""))
                .collect::<Vec<_>>()
                .join(", ")
        };
        format!(
            "# FTB Ultimine server configuration (Horizon clean-room port)\n\
             [features]\n\
             right_click_axe = {}\n\
             right_click_shovel = {}\n\
             right_click_hoe = {}\n\
             right_click_harvesting = {}\n\
             right_click_crystals = {}\n\
             single_crop_harvesting = {}\n\
             \n\
             [costs_limits]\n\
             max_blocks = {}\n\
             exhaustion_per_block = {:.1}\n\
             experience_per_block = {:.1}\n\
             require_tool = {}\n\
             require_valid_tool_for_block = {}\n\
             ultimine_cooldown = {}\n\
             \n\
             [misc]\n\
             merge_tags = [{}]\n\
             merge_tags_shaped = [{}]\n\
             prevent_tool_break = {}\n\
             cancel_on_block_break_fail = {}\n",
            self.right_click_axe,
            self.right_click_shovel,
            self.right_click_hoe,
            self.right_click_harvesting,
            self.right_click_crystals,
            self.single_crop_harvesting,
            self.max_blocks,
            self.exhaustion_per_block,
            self.experience_per_block,
            self.require_tool,
            self.require_valid_tool_for_block,
            self.ultimine_cooldown,
            fmt_list(&self.merge_tags_shapeless),
            fmt_list(&self.merge_tags_shaped),
            self.prevent_tool_break,
            self.cancel_on_block_break_fail,
        )
    }

    /// Parse a simple TOML config string, preserving defaults for missing or invalid fields.
    pub fn from_toml(text: &str) -> Self {
        let mut cfg = Self::default();
        let mut lines = text
            .lines()
            .map(|raw| raw.split('#').next().unwrap_or("").trim());
        while let Some(first) = lines.next() {
            // A list may go on over several lines.
            let mut line = first.to_owned();
            while line.contains("= [") && !line.ends_with(']') {
                let Some(next) = lines.next() else { break };
                line.push_str(next);
            }
            if line.is_empty() || line.starts_with('[') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = v.trim();
            match key {
                "right_click_axe" => {
                    if let Some(b) = parse_bool(val) {
                        cfg.right_click_axe = b;
                    }
                }
                "right_click_shovel" => {
                    if let Some(b) = parse_bool(val) {
                        cfg.right_click_shovel = b;
                    }
                }
                "right_click_hoe" => {
                    if let Some(b) = parse_bool(val) {
                        cfg.right_click_hoe = b;
                    }
                }
                "right_click_harvesting" => {
                    if let Some(b) = parse_bool(val) {
                        cfg.right_click_harvesting = b;
                    }
                }
                "right_click_crystals" => {
                    if let Some(b) = parse_bool(val) {
                        cfg.right_click_crystals = b;
                    }
                }
                "single_crop_harvesting" => {
                    if let Some(b) = parse_bool(val) {
                        cfg.single_crop_harvesting = b;
                    }
                }
                "max_blocks" => {
                    if let Ok(n) = val.parse::<usize>() {
                        cfg.max_blocks = n.clamp(1, MAX_BLOCKS_HARD_LIMIT);
                    }
                }
                "exhaustion_per_block" => {
                    if let Ok(n) = val.parse::<f64>()
                        && n.is_finite()
                    {
                        cfg.exhaustion_per_block = n.clamp(0.0, 10_000.0);
                    }
                }
                "experience_per_block" => {
                    if let Ok(n) = val.parse::<f64>()
                        && n.is_finite()
                    {
                        cfg.experience_per_block = n.clamp(0.0, 20_000.0);
                    }
                }
                "require_tool" => {
                    if let Some(b) = parse_bool(val) {
                        cfg.require_tool = b;
                    }
                }
                "require_valid_tool_for_block" => {
                    if let Some(b) = parse_bool(val) {
                        cfg.require_valid_tool_for_block = b;
                    }
                }
                "ultimine_cooldown" => {
                    if let Ok(n) = val.parse::<u64>() {
                        cfg.ultimine_cooldown = n;
                    }
                }
                "prevent_tool_break" => {
                    if let Ok(n) = val.parse::<i32>() {
                        cfg.prevent_tool_break = n.clamp(0, 100);
                    }
                }
                "cancel_on_block_break_fail" => {
                    if let Some(b) = parse_bool(val) {
                        cfg.cancel_on_block_break_fail = b;
                    }
                }
                "merge_tags" => {
                    if let Some(list) = parse_string_list(val) {
                        cfg.merge_tags_shapeless = list;
                    }
                }
                "merge_tags_shaped" => {
                    if let Some(list) = parse_string_list(val) {
                        cfg.merge_tags_shaped = list;
                    }
                }
                _ => {}
            }
        }
        cfg
    }
}

fn parse_bool(val: &str) -> Option<bool> {
    match val {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

fn parse_string_list(val: &str) -> Option<Vec<String>> {
    let inner = val.strip_prefix('[')?.strip_suffix(']')?.trim();
    if inner.is_empty() {
        return Some(Vec::new());
    }
    let mut out = Vec::new();
    for item in inner.split(',') {
        let s = item.trim().trim_matches('"').trim_matches('\'');
        if !s.is_empty() {
            out.push(s.to_owned());
        }
    }
    Some(out)
}

/// Client config defaults matching `FTBUltimineClientConfig`.
#[derive(Clone, Debug, PartialEq)]
pub struct ClientConfig {
    pub render_outline: bool,
    pub overlay_enabled: bool,
    pub overlay_x: i32,
    pub overlay_y: i32,
    pub max_outline_blocks: usize,
    pub outline_color: u32,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            render_outline: true,
            overlay_enabled: true,
            overlay_x: 6,
            overlay_y: 6,
            max_outline_blocks: 256,
            outline_color: 0xCCFFFFFF,
        }
    }
}

/// Exhaustion added per block broken during ultimine (`exhaustion_per_block * 0.005`).
#[inline]
pub fn exhaustion_cost_per_block(exhaustion_per_block: f64) -> f32 {
    (exhaustion_per_block.max(0.0) * EXHAUSTION_BASE_FACTOR) as f32
}

/// Exact port of `FTBUltimineAPI.isTooExhausted`.
#[inline]
pub fn is_too_exhausted(
    is_creative: bool,
    food_level: i32,
    saturation: f32,
    exhaustion: f32,
) -> bool {
    if is_creative {
        return false;
    }
    exhaustion / 4.0 > saturation + (food_level as f32)
}

/// Exact port of `FTBUltimine.canUltimine` / `blockRightClick` hunger gate:
/// non-creative players need `food_level > 0` and must not already be exhausted.
#[inline]
pub fn can_start_with_food(
    is_creative: bool,
    food_level: i32,
    saturation: f32,
    exhaustion: f32,
) -> bool {
    if is_creative {
        return true;
    }
    food_level > 0 && !is_too_exhausted(false, food_level, saturation, exhaustion)
}

/// Exact port of `FTBUltimine.blockBroken`'s prevent-tool-break check.
#[inline]
pub fn should_prevent_tool_break(prevent_tool_break: i32, damage: i32, max_damage: i32) -> bool {
    if prevent_tool_break <= 0 || max_damage <= 0 {
        return false;
    }
    damage >= max_damage - prevent_tool_break
}

/// Check whether breaking should stop after a block break because the player's tool broke
/// or crossed the `prevent_tool_break` remaining-durability threshold.
#[inline]
pub fn should_stop_on_tool_change(
    had_tool: bool,
    has_tool_now: bool,
    damageable: bool,
    prevent_tool_break: i32,
    damage: i32,
    max_damage: i32,
) -> bool {
    if had_tool && !has_tool_now {
        return true;
    }
    if had_tool && damageable {
        return should_prevent_tool_break(prevent_tool_break, damage, max_damage);
    }
    false
}

/// Match a tag identifier (e.g. `"c:ores/iron"`) against a `merge_tags` pattern
/// (exact match, `"*"`, or wildcard suffix like `"c:ores/*"`).
pub fn tag_pattern_matches(pattern: &str, tag_id: &str) -> bool {
    let mut parts = pattern.trim().split('*');
    let Some(mut rest) = tag_id.strip_prefix(parts.next().unwrap_or_default()) else {
        return false;
    };
    let mut parts = parts.peekable();
    if parts.peek().is_none() {
        return rest.is_empty();
    }
    while let Some(part) = parts.next() {
        if parts.peek().is_none() {
            return rest.ends_with(part);
        }
        let Some(at) = rest.find(part) else {
            return false;
        };
        rest = &rest[at + part.len()..];
    }
    true
}

/// Whether a player is currently on cooldown using game tick counter (1 tick = 50ms).
#[inline]
pub fn is_on_cooldown(current_tick: u64, last_used_tick: Option<u64>, cooldown_ticks: u64) -> bool {
    if cooldown_ticks == 0 {
        return false;
    }
    let Some(last) = last_used_tick else {
        return false;
    };
    current_tick < last.saturating_add(cooldown_ticks)
}

/// Remaining cooldown progress in `[0.0, 1.0]` where `1.0` means ready (matches upstream).
#[inline]
pub fn cooldown_ready_fraction(
    current_tick: u64,
    last_used_tick: Option<u64>,
    cooldown_ticks: u64,
) -> f32 {
    if cooldown_ticks == 0 {
        return 1.0;
    }
    let Some(last) = last_used_tick else {
        return 1.0;
    };
    let elapsed = current_tick.saturating_sub(last);
    ((elapsed as f32) / (cooldown_ticks as f32)).clamp(0.0, 1.0)
}

/// Accumulate fractional XP cost across extra blocks broken (`blocks_broken - 1`).
pub fn consume_pending_xp_cost(
    extra_blocks: usize,
    experience_per_block: f64,
    remainder: &mut f64,
) -> i32 {
    if extra_blocks == 0 || experience_per_block <= 0.0 {
        return 0;
    }
    let total = *remainder + (extra_blocks as f64) * experience_per_block;
    let whole = total.floor();
    *remainder = total - whole;
    whole as i32
}

/// Check whether a neighbor block can be broken alongside the origin block.
/// Matches `FTBUltimine.blockBroken`: skips unbreakable (`< 0.0`) and harder blocks.
#[inline]
pub fn can_break_neighbor(is_creative: bool, origin_hardness: f32, neighbor_hardness: f32) -> bool {
    if is_creative {
        return true;
    }
    neighbor_hardness >= 0.0 && neighbor_hardness <= origin_hardness
}

/// Per-player server-side Ultimine state.
#[derive(Clone, Debug, Default)]
pub struct PlayerUltimineState {
    pub pressed: bool,
    pub shape: ShapeKind,
    pub xp_remainder: f64,
    pub last_used_tick: Option<u64>,
    pub cached_positions: Vec<Pos3>,
}

impl PlayerUltimineState {
    pub fn cycle_shape(&mut self, delta: i32) -> ShapeKind {
        self.shape = self.shape.cycle(delta);
        self.cached_positions.clear();
        self.shape
    }

    pub fn set_shape(&mut self, shape: ShapeKind) {
        self.shape = shape;
        self.cached_positions.clear();
    }
}

/// Whether `item_id` is considered a vanilla axe.
pub fn is_axe_item(item_id: &str) -> bool {
    item_id.ends_with("_axe")
}

/// Whether `item_id` is considered a vanilla shovel.
pub fn is_shovel_item(item_id: &str) -> bool {
    item_id.ends_with("_shovel")
}

/// Whether `item_id` is considered a vanilla hoe.
pub fn is_hoe_item(item_id: &str) -> bool {
    item_id.ends_with("_hoe")
}

/// Vanilla axe right-click block transformation (stripping logs, scraping/unwaxing copper).
pub fn axe_transform_target(block_id: &str) -> Option<&'static str> {
    match block_id {
        // Logs & woods
        "minecraft:oak_log" => Some("minecraft:stripped_oak_log"),
        "minecraft:oak_wood" => Some("minecraft:stripped_oak_wood"),
        "minecraft:spruce_log" => Some("minecraft:stripped_spruce_log"),
        "minecraft:spruce_wood" => Some("minecraft:stripped_spruce_wood"),
        "minecraft:birch_log" => Some("minecraft:stripped_birch_log"),
        "minecraft:birch_wood" => Some("minecraft:stripped_birch_wood"),
        "minecraft:jungle_log" => Some("minecraft:stripped_jungle_log"),
        "minecraft:jungle_wood" => Some("minecraft:stripped_jungle_wood"),
        "minecraft:acacia_log" => Some("minecraft:stripped_acacia_log"),
        "minecraft:acacia_wood" => Some("minecraft:stripped_acacia_wood"),
        "minecraft:dark_oak_log" => Some("minecraft:stripped_dark_oak_log"),
        "minecraft:dark_oak_wood" => Some("minecraft:stripped_dark_oak_wood"),
        "minecraft:mangrove_log" => Some("minecraft:stripped_mangrove_log"),
        "minecraft:mangrove_wood" => Some("minecraft:stripped_mangrove_wood"),
        "minecraft:cherry_log" => Some("minecraft:stripped_cherry_log"),
        "minecraft:cherry_wood" => Some("minecraft:stripped_cherry_wood"),
        "minecraft:pale_oak_log" => Some("minecraft:stripped_pale_oak_log"),
        "minecraft:pale_oak_wood" => Some("minecraft:stripped_pale_oak_wood"),
        "minecraft:bamboo_block" => Some("minecraft:stripped_bamboo_block"),
        "minecraft:crimson_stem" => Some("minecraft:stripped_crimson_stem"),
        "minecraft:crimson_hyphae" => Some("minecraft:stripped_crimson_hyphae"),
        "minecraft:warped_stem" => Some("minecraft:stripped_warped_stem"),
        "minecraft:warped_hyphae" => Some("minecraft:stripped_warped_hyphae"),
        // Waxed copper -> unwaxed
        "minecraft:waxed_copper_block" => Some("minecraft:copper_block"),
        "minecraft:waxed_exposed_copper" => Some("minecraft:exposed_copper"),
        "minecraft:waxed_weathered_copper" => Some("minecraft:weathered_copper"),
        "minecraft:waxed_oxidized_copper" => Some("minecraft:oxidized_copper"),
        "minecraft:waxed_cut_copper" => Some("minecraft:cut_copper"),
        "minecraft:waxed_exposed_cut_copper" => Some("minecraft:exposed_cut_copper"),
        "minecraft:waxed_weathered_cut_copper" => Some("minecraft:weathered_cut_copper"),
        "minecraft:waxed_oxidized_cut_copper" => Some("minecraft:oxidized_cut_copper"),
        "minecraft:waxed_chiseled_copper" => Some("minecraft:chiseled_copper"),
        "minecraft:waxed_exposed_chiseled_copper" => Some("minecraft:exposed_chiseled_copper"),
        "minecraft:waxed_weathered_chiseled_copper" => Some("minecraft:weathered_chiseled_copper"),
        "minecraft:waxed_oxidized_chiseled_copper" => Some("minecraft:oxidized_chiseled_copper"),
        "minecraft:waxed_cut_copper_slab" => Some("minecraft:cut_copper_slab"),
        "minecraft:waxed_exposed_cut_copper_slab" => Some("minecraft:exposed_cut_copper_slab"),
        "minecraft:waxed_weathered_cut_copper_slab" => Some("minecraft:weathered_cut_copper_slab"),
        "minecraft:waxed_oxidized_cut_copper_slab" => Some("minecraft:oxidized_cut_copper_slab"),
        "minecraft:waxed_cut_copper_stairs" => Some("minecraft:cut_copper_stairs"),
        "minecraft:waxed_exposed_cut_copper_stairs" => Some("minecraft:exposed_cut_copper_stairs"),
        "minecraft:waxed_weathered_cut_copper_stairs" => {
            Some("minecraft:weathered_cut_copper_stairs")
        }
        "minecraft:waxed_oxidized_cut_copper_stairs" => {
            Some("minecraft:oxidized_cut_copper_stairs")
        }
        "minecraft:waxed_copper_grate" => Some("minecraft:copper_grate"),
        "minecraft:waxed_exposed_copper_grate" => Some("minecraft:exposed_copper_grate"),
        "minecraft:waxed_weathered_copper_grate" => Some("minecraft:weathered_copper_grate"),
        "minecraft:waxed_oxidized_copper_grate" => Some("minecraft:oxidized_copper_grate"),
        "minecraft:waxed_copper_bulb" => Some("minecraft:copper_bulb"),
        "minecraft:waxed_exposed_copper_bulb" => Some("minecraft:exposed_copper_bulb"),
        "minecraft:waxed_weathered_copper_bulb" => Some("minecraft:weathered_copper_bulb"),
        "minecraft:waxed_oxidized_copper_bulb" => Some("minecraft:oxidized_copper_bulb"),
        "minecraft:waxed_copper_door" => Some("minecraft:copper_door"),
        "minecraft:waxed_exposed_copper_door" => Some("minecraft:exposed_copper_door"),
        "minecraft:waxed_weathered_copper_door" => Some("minecraft:weathered_copper_door"),
        "minecraft:waxed_oxidized_copper_door" => Some("minecraft:oxidized_copper_door"),
        "minecraft:waxed_copper_trapdoor" => Some("minecraft:copper_trapdoor"),
        "minecraft:waxed_exposed_copper_trapdoor" => Some("minecraft:exposed_copper_trapdoor"),
        "minecraft:waxed_weathered_copper_trapdoor" => Some("minecraft:weathered_copper_trapdoor"),
        "minecraft:waxed_oxidized_copper_trapdoor" => Some("minecraft:oxidized_copper_trapdoor"),
        // Oxidized copper -> scrape one stage
        "minecraft:oxidized_copper" => Some("minecraft:weathered_copper"),
        "minecraft:weathered_copper" => Some("minecraft:exposed_copper"),
        "minecraft:exposed_copper" => Some("minecraft:copper_block"),
        "minecraft:oxidized_cut_copper" => Some("minecraft:weathered_cut_copper"),
        "minecraft:weathered_cut_copper" => Some("minecraft:exposed_cut_copper"),
        "minecraft:exposed_cut_copper" => Some("minecraft:cut_copper"),
        "minecraft:oxidized_chiseled_copper" => Some("minecraft:weathered_chiseled_copper"),
        "minecraft:weathered_chiseled_copper" => Some("minecraft:exposed_chiseled_copper"),
        "minecraft:exposed_chiseled_copper" => Some("minecraft:chiseled_copper"),
        "minecraft:oxidized_cut_copper_slab" => Some("minecraft:weathered_cut_copper_slab"),
        "minecraft:weathered_cut_copper_slab" => Some("minecraft:exposed_cut_copper_slab"),
        "minecraft:exposed_cut_copper_slab" => Some("minecraft:cut_copper_slab"),
        "minecraft:oxidized_cut_copper_stairs" => Some("minecraft:weathered_cut_copper_stairs"),
        "minecraft:weathered_cut_copper_stairs" => Some("minecraft:exposed_cut_copper_stairs"),
        "minecraft:exposed_cut_copper_stairs" => Some("minecraft:cut_copper_stairs"),
        "minecraft:oxidized_copper_grate" => Some("minecraft:weathered_copper_grate"),
        "minecraft:weathered_copper_grate" => Some("minecraft:exposed_copper_grate"),
        "minecraft:exposed_copper_grate" => Some("minecraft:copper_grate"),
        "minecraft:oxidized_copper_bulb" => Some("minecraft:weathered_copper_bulb"),
        "minecraft:weathered_copper_bulb" => Some("minecraft:exposed_copper_bulb"),
        "minecraft:exposed_copper_bulb" => Some("minecraft:copper_bulb"),
        "minecraft:oxidized_copper_door" => Some("minecraft:weathered_copper_door"),
        "minecraft:weathered_copper_door" => Some("minecraft:exposed_copper_door"),
        "minecraft:exposed_copper_door" => Some("minecraft:copper_door"),
        "minecraft:oxidized_copper_trapdoor" => Some("minecraft:weathered_copper_trapdoor"),
        "minecraft:weathered_copper_trapdoor" => Some("minecraft:exposed_copper_trapdoor"),
        "minecraft:exposed_copper_trapdoor" => Some("minecraft:copper_trapdoor"),
        _ => None,
    }
}

/// Blockstate property keys to preserve across axe stripping / copper scraping / unwaxing.
pub const PRESERVED_TRANSFORM_PROPERTIES: &[&str] = &[
    "axis",
    "facing",
    "half",
    "hinge",
    "open",
    "powered",
    "lit",
    "shape",
    "type",
    "waterlogged",
];

/// Vanilla shovel right-click flattening target (`minecraft:dirt_path`).
pub fn shovel_flatten_target(block_id: &str) -> Option<&'static str> {
    match block_id {
        "minecraft:grass_block"
        | "minecraft:dirt"
        | "minecraft:podzol"
        | "minecraft:coarse_dirt"
        | "minecraft:mycelium"
        | "minecraft:rooted_dirt" => Some("minecraft:dirt_path"),
        _ => None,
    }
}

/// Vanilla hoe right-click tilling target (`minecraft:farmland` / `minecraft:dirt`).
pub fn hoe_till_target(block_id: &str) -> Option<&'static str> {
    match block_id {
        "minecraft:grass_block" | "minecraft:dirt_path" | "minecraft:dirt" => {
            Some("minecraft:farmland")
        }
        "minecraft:coarse_dirt" | "minecraft:rooted_dirt" => Some("minecraft:dirt"),
        _ => None,
    }
}

/// Mature `age` property value for vanilla crop-like blocks.
pub fn crop_max_age(block_id: &str) -> Option<i32> {
    match block_id {
        "minecraft:wheat" | "minecraft:carrots" | "minecraft:potatoes" => Some(7),
        "minecraft:beetroots" | "minecraft:nether_wart" => Some(3),
        "minecraft:cocoa" => Some(2),
        "minecraft:sweet_berry_bush" => Some(3),
        _ => None,
    }
}

/// Replant age property value after right-click crop harvesting.
pub fn crop_replant_age(block_id: &str) -> i32 {
    if block_id == "minecraft:sweet_berry_bush" {
        1
    } else {
        0
    }
}

/// Experience points from level 0 to `level`, and the share `progress` of the next one
/// (`Player.getXpNeededForNextLevel`).
pub fn xp_points(level: i32, progress: f32) -> i32 {
    let full: i32 = (0..level.max(0)).map(xp_needed).sum();
    full + (progress * xp_needed(level) as f32).round() as i32
}

/// The level and the points into the next one that `points` make.
pub fn xp_split(mut points: i32) -> (i32, i32) {
    let mut level = 0;
    while points >= xp_needed(level) {
        points -= xp_needed(level);
        level += 1;
    }
    (level, points.max(0))
}

fn xp_needed(level: i32) -> i32 {
    match level {
        30.. => 112 + (level - 30) * 9,
        15.. => 37 + (level - 15) * 5,
        _ => 7 + level * 2,
    }
}

/// Whether two block IDs are considered equivalent for `BlockMatchers`.
/// Supports exact match and basic merge tag equivalence (overworld stones & ores).
pub fn blocks_match_for_shape(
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
    if shape.is_shaped() {
        // Default shaped merge tag is "*" (match any breakable block).
        return cfg.merge_tags_shaped.iter().any(|t| t == "*");
    }
    // In shapeless mode, allow matching stone/deepslate pairs when default merge tags are present.
    if cfg
        .merge_tags_shapeless
        .iter()
        .any(|t| t == "minecraft:base_stone_overworld")
        && is_base_stone(origin_id)
        && is_base_stone(candidate_id)
    {
        return true;
    }
    if cfg
        .merge_tags_shapeless
        .iter()
        .any(|t| t == "c:ores/*" || t == "forge:ores/*")
        && let (Some(o_kind), Some(c_kind)) = (ore_family(origin_id), ore_family(candidate_id))
    {
        return o_kind == c_kind;
    }
    false
}

fn is_base_stone(id: &str) -> bool {
    matches!(
        id,
        "minecraft:stone"
            | "minecraft:granite"
            | "minecraft:diorite"
            | "minecraft:andesite"
            | "minecraft:deepslate"
            | "minecraft:tuff"
    )
}

/// Map `minecraft:<ore>_ore` and `minecraft:deepslate_<ore>_ore` to the same family key.
pub fn ore_family(block_id: &str) -> Option<&str> {
    let path = block_id.strip_prefix("minecraft:")?;
    let stem = path.strip_suffix("_ore")?;
    Some(stem.strip_prefix("deepslate_").unwrap_or(stem))
}

/// Default block-item merge helper: fold stacks with the same key up to `max_stack_size`.
pub fn merge_counts<K: Eq + Ord + Clone>(
    entries: Vec<(K, u32)>,
    max_stack_size: u32,
) -> Vec<(K, u32)> {
    let cap = max_stack_size.max(1);
    let mut totals: Vec<(K, u32)> = Vec::new();
    for (k, count) in entries {
        if count == 0 {
            continue;
        }
        let mut rem = count;
        for (ek, ec) in &mut totals {
            if *ek == k && *ec < cap {
                let take = (cap - *ec).min(rem);
                *ec += take;
                rem -= take;
                if rem == 0 {
                    break;
                }
            }
        }
        while rem > 0 {
            let take = cap.min(rem);
            totals.push((k.clone(), take));
            rem -= take;
        }
    }
    totals
}
