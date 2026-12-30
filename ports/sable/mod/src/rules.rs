//! Pure domain rules, config, force groups, floating materials, and block physics properties
//! for Sable (`sable`). Contains zero Horizon types so it unit-tests standalone in `tests/logic`.

/// Mod identifier used in Horizon namespaces and ticket controllers.
pub const MOD_ID: &str = "sable";

/// Relative file name stored under `<world>/horizon-mod-data/sable/`.
pub const SNAPSHOT_FILE: &str = "sub_levels.sable";

/// Default tick duration in seconds (20 ticks per second).
pub const TICK_DT_SECONDS: f64 = 1.0 / 20.0;

/// Default physics substeps per server tick (SableServerConfig `sub_level_substeps_per_tick`).
pub const DEFAULT_SUBSTEPS_PER_TICK: u32 = 2;
/// Minimum allowed physics substeps per tick.
pub const MIN_SUBSTEPS_PER_TICK: u32 = 1;
/// Maximum allowed physics substeps per tick.
pub const MAX_SUBSTEPS_PER_TICK: u32 = 10;

/// Default gravity vector `(0, -11, 0)` from Sable `DimensionPhysics.DEFAULT_GRAVITY`.
pub const DEFAULT_GRAVITY: [f64; 3] = [0.0, -11.0, 0.0];
/// Default magnetic north vector `(0, 0, 0)` from Sable `DimensionPhysics.DEFAULT_MAGNETIC_NORTH`.
pub const DEFAULT_MAGNETIC_NORTH: [f64; 3] = [0.0, 0.0, 0.0];
/// Default atmospheric pressure from Sable `DimensionPhysics.DEFAULT_PRESSURE`.
pub const DEFAULT_PRESSURE: f64 = 1.0;
/// Default universal drag factor from Sable `DimensionPhysics.DEFAULT_UNIVERSAL_DRAG`.
pub const DEFAULT_UNIVERSAL_DRAG: f64 = 0.09;
/// Default snapshot interpolation delay in ticks from SableClientConfig.
pub const DEFAULT_INTERPOLATION_DELAY_TICKS: f64 = 1.5;

/// Sable's theoretical connected-assembly upper limit.
pub const ASSEMBLE_CONNECTED_MAX_CAPACITY: usize = 25_600_000;
/// Safe default cap for live command-driven world assembly to protect tick latency.
pub const COMMAND_MAX_ASSEMBLY_BLOCKS: usize = 4_096;
/// Maximum block_display entities spawned for a single sub-level's visual proxy.
pub const MAX_DISPLAY_ENTITIES_PER_SUB_LEVEL: usize = 256;
/// Default radius/range limit for sphere/cube assemble commands.
pub const MAX_COMMAND_RADIUS: i32 = 128;

/// Checks whether a Horizon namespaced or plain identifier is syntactically valid.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase()
                || b.is_ascii_digit()
                || matches!(b, b'_' | b'-' | b'.' | b':' | b'/')
        })
}

/// Normalizes a block identifier to include `minecraft:` if no namespace is present.
pub fn normalize_block_id(raw: &str) -> String {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed.contains(':') {
        trimmed
    } else {
        format!("minecraft:{trimmed}")
    }
}

/// Strips the namespace from a `ns:path` identifier.
pub fn block_path(id: &str) -> &str {
    id.split_once(':').map_or(id, |(_, p)| p)
}

/// Returns true for blocks treated as empty space during assembly or shatter.
pub fn is_air_block(id: &str) -> bool {
    matches!(
        block_path(id),
        "air" | "cave_air" | "void_air" | "structure_void"
    )
}

/// Force accumulator groups matching Sable `ForceGroups`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ForceGroup {
    Gravity,
    Drag,
    Levitation,
    BalloonLift,
    Propulsion,
    Lift,
    MagneticForce,
}

impl ForceGroup {
    /// All seven force groups in registry order.
    pub const ALL: [Self; 7] = [
        Self::Gravity,
        Self::Drag,
        Self::Levitation,
        Self::BalloonLift,
        Self::Propulsion,
        Self::Lift,
        Self::MagneticForce,
    ];

    /// Namespaced identifier matching Sable's force group registry.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Gravity => "sable:gravity",
            Self::Drag => "sable:drag",
            Self::Levitation => "sable:levitation",
            Self::BalloonLift => "sable:balloon_lift",
            Self::Propulsion => "sable:propulsion",
            Self::Lift => "sable:lift",
            Self::MagneticForce => "sable:magnetic_force",
        }
    }

    /// Human-readable display label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Gravity => "Gravity",
            Self::Drag => "Drag",
            Self::Levitation => "Levitation",
            Self::BalloonLift => "Balloon Lift",
            Self::Propulsion => "Propulsion",
            Self::Lift => "Lift",
            Self::MagneticForce => "Magnetic",
        }
    }
}

/// Server-side physics solver configuration matching Sable's server & debug config commands.
#[derive(Clone, Debug, PartialEq)]
pub struct SableConfig {
    pub substeps_per_tick: u32,
    pub storage_pruning: bool,
    pub min_island_size: u32,
    pub solver_iterations: u32,
    pub stabilization_iterations: u32,
    pub pgs_iterations: u32,
    pub contact_spring_natural_frequency: f64,
    pub contact_spring_damping_ratio: f64,
    pub max_assembly_blocks: usize,
}

impl Default for SableConfig {
    fn default() -> Self {
        Self {
            substeps_per_tick: DEFAULT_SUBSTEPS_PER_TICK,
            storage_pruning: false,
            min_island_size: 1,
            solver_iterations: 4,
            stabilization_iterations: 2,
            pgs_iterations: 8,
            contact_spring_natural_frequency: 30.0,
            contact_spring_damping_ratio: 1.0,
            max_assembly_blocks: COMMAND_MAX_ASSEMBLY_BLOCKS,
        }
    }
}

impl SableConfig {
    /// Clamps and sets `substeps_per_tick` into Sable's `[1, 10]` range.
    pub fn set_substeps(&mut self, value: i32) -> u32 {
        let clamped = value.clamp(MIN_SUBSTEPS_PER_TICK as i32, MAX_SUBSTEPS_PER_TICK as i32) as u32;
        self.substeps_per_tick = clamped;
        clamped
    }

    /// Sets `min_island_size` (>= 1).
    pub fn set_min_island_size(&mut self, value: i32) -> u32 {
        let clamped = value.clamp(1, 1024) as u32;
        self.min_island_size = clamped;
        clamped
    }

    /// Sets `solver_iterations` (>= 1).
    pub fn set_solver_iterations(&mut self, value: i32) -> u32 {
        let clamped = value.clamp(1, 64) as u32;
        self.solver_iterations = clamped;
        clamped
    }

    /// Sets `stabilization_iterations` (>= 0).
    pub fn set_stabilization_iterations(&mut self, value: i32) -> u32 {
        let clamped = value.clamp(0, 32) as u32;
        self.stabilization_iterations = clamped;
        clamped
    }

    /// Sets `pgs_iterations` (>= 1).
    pub fn set_pgs_iterations(&mut self, value: i32) -> u32 {
        let clamped = value.clamp(1, 64) as u32;
        self.pgs_iterations = clamped;
        clamped
    }

    /// Sets `contact_spring_natural_frequency` (finite positive).
    pub fn set_contact_spring_natural_frequency(&mut self, value: f64) -> Option<f64> {
        if !value.is_finite() || value <= 0.0 {
            return None;
        }
        let clamped = value.clamp(0.1, 240.0);
        self.contact_spring_natural_frequency = clamped;
        Some(clamped)
    }

    /// Sets `contact_spring_damping_ratio` (finite non-negative).
    pub fn set_contact_spring_damping_ratio(&mut self, value: f64) -> Option<f64> {
        if !value.is_finite() || value < 0.0 {
            return None;
        }
        let clamped = value.clamp(0.0, 10.0);
        self.contact_spring_damping_ratio = clamped;
        Some(clamped)
    }
}

/// Per-dimension physics constants matching Sable `DimensionPhysics`.
#[derive(Clone, Debug, PartialEq)]
pub struct DimensionPhysics {
    pub dimension: String,
    pub universal_drag: f64,
    pub gravity: [f64; 3],
    pub base_pressure: f64,
    pub magnetic_north: [f64; 3],
    pub ignore_chunks: bool,
}

impl DimensionPhysics {
    /// Default physics profile matching Sable's baseline `(0, -11, 0)` gravity.
    pub fn default_for(dimension: &str) -> Self {
        Self {
            dimension: dimension.to_owned(),
            universal_drag: DEFAULT_UNIVERSAL_DRAG,
            gravity: DEFAULT_GRAVITY,
            base_pressure: DEFAULT_PRESSURE,
            magnetic_north: DEFAULT_MAGNETIC_NORTH,
            ignore_chunks: false,
        }
    }
}

/// Material parameters for buoyant / levitating blocks (matching Sable's floating materials model).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloatingMaterial {
    pub id: &'static str,
    pub prevent_self_lift: bool,
    pub scale_friction_with_gravity: bool,
    pub lift_strength: f64,
    pub transition_speed: f64,
    pub slow_vertical_friction: f64,
    pub fast_vertical_friction: f64,
    pub slow_horizontal_friction: f64,
    pub fast_horizontal_friction: f64,
}

/// Clean-room End Stone floating material preset.
pub const FLOATING_END_STONE: FloatingMaterial = FloatingMaterial {
    id: "sable:end_stone",
    prevent_self_lift: true,
    scale_friction_with_gravity: true,
    lift_strength: 2.0,
    transition_speed: 2.0,
    slow_vertical_friction: 0.4,
    fast_vertical_friction: 0.02,
    slow_horizontal_friction: 0.3,
    fast_horizontal_friction: 0.01,
};

/// Looks up a floating material by namespaced id.
pub fn lookup_floating_material(id: &str) -> Option<&'static FloatingMaterial> {
    match id {
        "sable:end_stone" | "end_stone" => Some(&FLOATING_END_STONE),
        _ => None,
    }
}

impl FloatingMaterial {
    /// Computes blended `(horizontal_friction, vertical_friction)` for a given velocity magnitude.
    pub fn blended_friction(&self, horizontal_speed: f64, vertical_speed: f64) -> (f64, f64) {
        let ts = self.transition_speed.max(1e-6);
        let ht = (horizontal_speed.abs() / ts).clamp(0.0, 1.0);
        let vt = (vertical_speed.abs() / ts).clamp(0.0, 1.0);
        let hf = self.slow_horizontal_friction
            + (self.fast_horizontal_friction - self.slow_horizontal_friction) * ht;
        let vf = self.slow_vertical_friction
            + (self.fast_vertical_friction - self.slow_vertical_friction) * vt;
        (hf, vf)
    }
}

/// Physics properties assigned to a single voxel block (all 8 Sable `PhysicsBlockPropertyTypes`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlockPhysicsProps {
    pub mass: f64,
    pub inertia_override: Option<[f64; 3]>,
    pub volume: f64,
    pub restitution: f64,
    pub friction: f64,
    pub fragile: bool,
    pub floating_material: Option<&'static str>,
    pub floating_scale: f64,
}

impl Default for BlockPhysicsProps {
    fn default() -> Self {
        Self {
            mass: 1.0,
            inertia_override: None,
            volume: 1.0,
            restitution: 0.0,
            friction: 0.5,
            fragile: false,
            floating_material: None,
            floating_scale: 1.0,
        }
    }
}

/// Clean-room physics property lookup for a block id and optional `key=value` state properties.
///
/// Mirrors Sable's material categories (mass tiers, restitution, friction, fragility, volume,
/// floating materials, slab `type=double`, piston `extended=true`, and flywheel `axis=*`).
pub fn lookup_block_props(block_id: &str, state_props: &[(&str, &str)]) -> BlockPhysicsProps {
    let norm = normalize_block_id(block_id);
    let path = block_path(&norm);
    let mut props = BlockPhysicsProps::default();

    // Base mass tier (clean-room physical density classification matching Sable 2.0.6 priority)
    // In Sable, `super_light` carries priority 1001 so it overrides `light` (e.g. wooden slabs/stairs).
    if path == "bedrock" {
        props.mass = 1000.0;
    } else if path.contains("pulley_magnet") || path == "rope" {
        props.mass = 0.0;
    } else if path == "flywheel" {
        props.mass = 4.0;
    } else if is_super_light(path) {
        props.mass = 0.25;
    } else if is_normal_slab(path) {
        props.mass = 1.0;
    } else if is_super_heavy(path) {
        props.mass = 4.0;
    } else if is_heavy(path) {
        props.mass = 2.0;
    } else if is_light(path) {
        props.mass = 0.5;
    } else {
        props.mass = 1.0;
    }

    // Volume tier
    if is_quarter_volume(path) {
        props.volume = 0.25;
    } else if is_half_volume(path) {
        props.volume = 0.5;
    }

    // Surface properties
    if path == "slime_block" {
        props.restitution = 0.5;
    }
    if path.contains("ice") {
        props.friction = 0.0;
    } else if path == "grindstone" {
        props.friction = 0.05;
    } else if path == "mud" {
        props.friction = 0.25;
    } else if matches!(path, "soul_sand" | "soul_soil" | "honey_block" | "cactus")
        || path == "belt"
    {
        props.friction = 1.65;
    }

    // Fragility
    if is_fragile(path) {
        props.fragile = true;
    }

    // Buoyant / levitating material
    if path == "end_stone_brick_slab" {
        props.floating_material = Some(FLOATING_END_STONE.id);
        props.floating_scale = 0.5;
    } else if path.starts_with("end_stone") {
        props.floating_material = Some(FLOATING_END_STONE.id);
        props.floating_scale = 1.0;
    }

    // Blockstate overrides
    for &(key, val) in state_props {
        match (key, val) {
            ("type", "double") => {
                props.mass *= 2.0;
                props.volume = (props.volume * 2.0).min(1.0);
                if props.floating_material.is_some() {
                    props.floating_scale = 1.0;
                }
            }
            ("extended", "true") if path == "piston" || path == "sticky_piston" => {
                props.mass = 0.5;
            }
            ("axis", "x") if path == "flywheel" => {
                props.inertia_override = Some([2.25, 1.125, 1.125]);
            }
            ("axis", "y") if path == "flywheel" => {
                props.inertia_override = Some([1.125, 2.25, 1.125]);
            }
            ("axis", "z") if path == "flywheel" => {
                props.inertia_override = Some([1.125, 1.125, 2.25]);
            }
            _ => {}
        }
    }

    props
}

fn is_super_heavy(path: &str) -> bool {
    matches!(
        path,
        "iron_block"
            | "gold_block"
            | "diamond_block"
            | "emerald_block"
            | "netherite_block"
            | "raw_iron_block"
            | "raw_gold_block"
            | "raw_copper_block"
            | "lapis_block"
            | "redstone_block"
            | "coal_block"
            | "anvil"
            | "chipped_anvil"
            | "damaged_anvil"
            | "heavy_core"
    )
}

fn is_heavy(path: &str) -> bool {
    let is_stone_block = path.contains("stone")
        && !path.starts_with("end_stone")
        && !path.ends_with("_slab")
        && !path.ends_with("_stairs")
        && !path.ends_with("_wall")
        && !path.ends_with("_button")
        && !path.ends_with("_pressure_plate")
        && !matches!(
            path,
            "glowstone"
                | "grindstone"
                | "stonecutter"
                | "lodestone"
                | "redstone_block"
                | "redstone_lamp"
                | "redstone_torch"
                | "redstone_wall_torch"
                | "redstone_wire"
                | "redstone_ore"
                | "deepslate_redstone_ore"
                | "pointed_dripstone"
        );
    is_stone_block
        || matches!(
            path,
            "obsidian"
                | "crying_obsidian"
                | "blackstone"
                | "basalt"
                | "smooth_basalt"
                | "polished_basalt"
                | "deepslate"
                | "cobbled_deepslate"
                | "granite"
                | "diorite"
                | "andesite"
                | "bricks"
                | "nether_bricks"
                | "prismarine"
                | "terracotta"
        )
        || (path.ends_with("_ore") && path != "redstone_ore" && path != "deepslate_redstone_ore")
}

fn is_light(path: &str) -> bool {
    path.ends_with("_planks")
        || path.ends_with("_log")
        || path.ends_with("_wood")
        || path.ends_with("_stem")
        || path.ends_with("_hyphae")
        || path.ends_with("_slab")
        || path.ends_with("_stairs")
        || matches!(
            path,
            "barrel"
                | "chest"
                | "trapped_chest"
                | "crafting_table"
                | "piston_head"
                | "bamboo_block"
                | "stripped_bamboo_block"
        )
}

fn is_normal_slab(path: &str) -> bool {
    matches!(
        path,
        "stone_slab"
            | "cobblestone_slab"
            | "mossy_cobblestone_slab"
            | "granite_slab"
            | "diorite_slab"
            | "andesite_slab"
            | "cobbled_deepslate_slab"
            | "tuff_slab"
            | "blackstone_slab"
    )
}

fn is_wooden_slab_or_stair(path: &str) -> bool {
    const WOODS: [&str; 12] = [
        "oak_", "spruce_", "birch_", "jungle_", "acacia_", "dark_oak_",
        "mangrove_", "cherry_", "pale_oak_", "bamboo_", "crimson_", "warped_",
    ];
    (path.ends_with("_slab") || path.ends_with("_stairs"))
        && WOODS.iter().any(|w| path.starts_with(w))
}

fn is_super_light(path: &str) -> bool {
    is_wooden_slab_or_stair(path)
        || path.ends_with("_wool")
        || path.ends_with("_carpet")
        || path.ends_with("_leaves")
        || path.ends_with("_sapling")
        || path.ends_with("_fence")
        || path.ends_with("_fence_gate")
        || path.ends_with("_trapdoor")
        || path.ends_with("_door")
        || path.ends_with("_candle")
        || path.ends_with("_glass_pane")
        || matches!(
            path,
            "cocoa"
                | "lily_pad"
                | "big_dripleaf"
                | "turtle_egg"
                | "moss_carpet"
                | "snow"
                | "bamboo"
                | "sea_pickle"
                | "chain"
                | "lightning_rod"
                | "flower_pot"
                | "end_rod"
                | "lantern"
                | "soul_lantern"
                | "ladder"
                | "iron_bars"
                | "repeater"
                | "comparator"
                | "sponge"
                | "wet_sponge"
                | "hay_block"
                | "feather"
        )
}

fn is_half_volume(path: &str) -> bool {
    path.ends_with("_slab") || path.ends_with("_stairs")
}

fn is_quarter_volume(path: &str) -> bool {
    path.ends_with("_fence")
        || path.ends_with("_fence_gate")
        || path.ends_with("_trapdoor")
        || path.ends_with("_door")
        || path.ends_with("_carpet")
        || path.ends_with("_candle")
        || path.ends_with("_pane")
        || path.ends_with("_button")
        || matches!(path, "ladder" | "iron_bars" | "cocoa")
}

fn is_fragile(path: &str) -> bool {
    path.ends_with("_leaves")
        || matches!(
            path,
            "bamboo" | "melon" | "pumpkin" | "cactus" | "ice" | "frosted_ice" | "lily_pad"
        )
}

/// Parsed target selector for Sable sub-level commands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SubLevelSelector {
    All,
    Latest,
    Nearest,
    Random,
    Id(u64),
    Name(String),
}

impl SubLevelSelector {
    /// Parses a selector token (accepting both `@all` and plain Brigadier `word` form `all`).
    pub fn parse(raw: &str) -> Option<Self> {
        let s = raw.trim();
        if s.is_empty() {
            return None;
        }
        let lower = s.to_ascii_lowercase();
        match lower.as_str() {
            "@all" | "all" | "@a" => Some(Self::All),
            "@latest" | "latest" => Some(Self::Latest),
            "@nearest" | "nearest" => Some(Self::Nearest),
            "@random" | "random" => Some(Self::Random),
            _ => {
                if let Ok(id) = s.parse::<u64>() {
                    Some(Self::Id(id))
                } else {
                    Some(Self::Name(s.to_owned()))
                }
            }
        }
    }
}

/// Parses a `block_state` string like `minecraft:oak_slab[type=double,half=top]` into
/// `(block_id, Vec<(key, value)>)`.
pub fn parse_block_state_spec(spec: &str) -> (String, Vec<(&str, &str)>) {
    let s = spec.trim();
    if let Some((name, rest)) = s.split_once('[') {
        let props_str = rest.strip_suffix(']').unwrap_or(rest);
        let props = props_str
            .split(',')
            .filter_map(|pair| {
                let (k, v) = pair.split_once('=')?;
                Some((k.trim(), v.trim()))
            })
            .collect();
        (normalize_block_id(name), props)
    } else {
        (normalize_block_id(s), Vec::new())
    }
}

/// Validates an axis-aligned region size before assembling/shattering in-world blocks.
pub fn validate_region_volume(from: [i32; 3], to: [i32; 3], max_blocks: usize) -> Result<usize, String> {
    let dx = (from[0].abs_diff(to[0]) as u64).saturating_add(1);
    let dy = (from[1].abs_diff(to[1]) as u64).saturating_add(1);
    let dz = (from[2].abs_diff(to[2]) as u64).saturating_add(1);
    let vol = dx.saturating_mul(dy).saturating_mul(dz);
    if vol == 0 {
        return Err("Region is empty".to_owned());
    }
    if vol > max_blocks as u64 {
        return Err(format!(
            "Region volume {vol} exceeds maximum {max_blocks} blocks"
        ));
    }
    Ok(vol as usize)
}

/// Computes the chunk coordinate `(cx, cz)` containing world position `(x, z)`.
pub fn chunk_of_pos(x: f64, z: f64) -> [i32; 2] {
    [(x.floor() as i32).div_euclid(16), (z.floor() as i32).div_euclid(16)]
}

/// Deterministic LCG random selector helper (avoids non-deterministic RNG).
pub fn deterministic_index(seed: u64, len: usize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let mixed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    Some((mixed as usize) % len)
}
