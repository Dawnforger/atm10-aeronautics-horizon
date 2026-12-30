//! Pure domain rules for Tree Tap (`treetap`).
//!
//! Zero Horizon types live in this module so it is unit-tested standalone in `tests/logic`.
//! Matches the exact behavior of `treetap-1.21.1-0.4.6.jar` (clean-room Rust rewrite).

use std::collections::{HashSet, VecDeque};

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "treetap";
/// Recipe type ID for tree tapping extraction recipes.
pub const RECIPE_TYPE: &str = "treetap:tap_extract";
/// Primary block / item ID for the tree tap.
pub const TAP_ID: &str = "treetap:tap";
/// Block ID for the iron/metal sap collector.
pub const SAP_COLLECTOR_ID: &str = "treetap:sap_collector";
/// Block ID for the wooden sap collector (for optional wooden bucket mods).
pub const WOODEN_SAP_COLLECTOR_ID: &str = "treetap:wooden_sap_collector";
/// Block ID for the ceramic sap collector (for optional ceramic bucket mods).
pub const CERAMIC_SAP_COLLECTOR_ID: &str = "treetap:ceramic_sap_collector";
/// Block entity type ID for taps.
pub const TAP_BE_TYPE: &str = "treetap:tap";
/// Block entity type ID shared by all sap collector variants.
pub const COLLECTOR_BE_TYPE: &str = "treetap:sap_collector";
/// Custom tinted drip particle type ID (`assets/treetap/particles/colored_drip_particle.json`).
pub const COLORED_DRIP_PARTICLE_ID: &str = "treetap:colored_drip_particle";
/// Vertical gravity acceleration per tick for `ColoredDripParticle` (`gravity = 0.007f`).
pub const DRIP_GRAVITY: f64 = 0.007;
/// Default maximum fall distance in blocks for a drip spawned beneath the tap spout.
pub const DRIP_MAX_DROP: f64 = 0.75;

/// Block tag marking blocks a tap can attach to.
pub const TAPPABLE_TAG: &str = "treetap:tappable";
/// Vanilla block tag used by `TreeUtil.findLogs`.
pub const LOGS_TAG: &str = "minecraft:logs";
/// Item tag for tap items.
pub const TAPS_TAG: &str = "treetap:taps";
/// Item tag for metal collector buckets.
pub const METAL_BUCKETS_TAG: &str = "treetap:metal_buckets";
/// Item tag for wooden collector buckets.
pub const WOODEN_BUCKETS_TAG: &str = "treetap:wooden_buckets";
/// Item tag for ceramic collector buckets.
pub const CERAMIC_BUCKETS_TAG: &str = "treetap:ceramic_buckets";

/// Default tap base speed modifier (`TapBlock.modifier = 1.0f`).
pub const DEFAULT_TAP_MODIFIER: f32 = 1.0;
/// Default processing time in ticks when omitted from a recipe JSON.
pub const DEFAULT_PROCESSING_TIME: i32 = 1000;
/// Fluid capacity of every sap collector tank (in mB).
pub const COLLECTOR_CAPACITY_MB: i32 = 1000;
/// Delay in ticks before an unsupported tap or collector destroys itself (`scheduleTick(..., 4)`).
pub const SUPPORT_CHECK_DELAY_TICKS: i32 = 4;
/// Upper bound for connected log flood fill to prevent runaway scans on giant builds.
pub const MAX_LOG_SEARCH: usize = 512;
/// Upper bound for downward trunk base scan.
pub const MAX_TRUNK_DESCENT: usize = 64;
/// Default drip RGB when neither `particle_color`, `fluid_color`, nor fluid tint is known.
pub const DEFAULT_DRIP_RGB: [f32; 3] = [0.92, 0.782, 0.72];
/// Vanilla water tint (`#3F76E4`).
pub const WATER_TINT_RGB: u32 = 0x3F76E4;
/// Vanilla lava tint (`#CF5B13`).
pub const LAVA_TINT_RGB: u32 = 0xCF5B13;
/// Drip spawn probability (`random.nextFloat() >= 0.3f`).
pub const DRIP_SPAWN_CHANCE: f32 = 0.7;

/// Validate a Horizon namespaced or bare identifier string.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':' | b'/')
        })
}

/// Horizontal facing directions shared by taps and sap collectors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Facing {
    North,
    South,
    East,
    West,
}

impl Facing {
    /// All four horizontal facings.
    pub const ALL: [Facing; 4] = [Facing::North, Facing::South, Facing::East, Facing::West];

    /// Blockstate property string representation.
    pub const fn as_str(self) -> &'static str {
        match self {
            Facing::North => "north",
            Facing::South => "south",
            Facing::East => "east",
            Facing::West => "west",
        }
    }

    /// Parse a facing string (case-sensitive lowercase blockstate value).
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "north" => Some(Facing::North),
            "south" => Some(Facing::South),
            "east" => Some(Facing::East),
            "west" => Some(Facing::West),
            _ => None,
        }
    }

    /// Opposite horizontal direction.
    pub const fn opposite(self) -> Self {
        match self {
            Facing::North => Facing::South,
            Facing::South => Facing::North,
            Facing::East => Facing::West,
            Facing::West => Facing::East,
        }
    }

    /// Unit block offset vector `[dx, dy, dz]`.
    pub const fn step(self) -> [i32; 3] {
        match self {
            Facing::North => [0, 0, -1],
            Facing::South => [0, 0, 1],
            Facing::East => [1, 0, 0],
            Facing::West => [-1, 0, 0],
        }
    }

    /// Offset a position by one block in this direction.
    pub const fn offset(self, pos: [i32; 3]) -> [i32; 3] {
        let s = self.step();
        [pos[0] + s[0], pos[1] + s[1], pos[2] + s[2]]
    }

    /// Exact placement facing from clicked face (`TapBlock.getStateForPlacement`):
    /// horizontal faces are kept; vertical faces fall back to `North`.
    pub fn for_tap_placement(clicked_face: &str) -> Self {
        Facing::parse(clicked_face).unwrap_or(Facing::North)
    }

    /// Exact drip particle spawn offset inside the tap block (matches `TapBlock.spawnParticle`).
    pub const fn drip_offset(self) -> [f64; 3] {
        match self {
            Facing::East => [0.41, 0.1875, 0.5],
            Facing::West => [0.59, 0.1875, 0.5],
            Facing::North => [0.5, 0.1875, 0.59],
            Facing::South => [0.5, 0.1875, 0.41],
        }
    }

    /// Inner basin horizontal bounds `(x0, z0, x1, z1)` in block coordinates for fluid rendering.
    pub const fn collector_basin_bounds(self) -> (f32, f32, f32, f32) {
        match self {
            Facing::North => (3.5 / 16.0, 6.0 / 16.0, 12.5 / 16.0, 15.0 / 16.0),
            Facing::South => (3.5 / 16.0, 1.0 / 16.0, 12.5 / 16.0, 10.0 / 16.0),
            Facing::West => (6.0 / 16.0, 3.5 / 16.0, 15.0 / 16.0, 12.5 / 16.0),
            Facing::East => (1.0 / 16.0, 3.5 / 16.0, 10.0 / 16.0, 12.5 / 16.0),
        }
    }
}

/// Which sap collector variant is mounted beneath a tap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CollectorKind {
    Metal,
    Wooden,
    Ceramic,
}

impl CollectorKind {
    /// Block ID for this collector variant.
    pub const fn block_id(self) -> &'static str {
        match self {
            CollectorKind::Metal => SAP_COLLECTOR_ID,
            CollectorKind::Wooden => WOODEN_SAP_COLLECTOR_ID,
            CollectorKind::Ceramic => CERAMIC_SAP_COLLECTOR_ID,
        }
    }

    /// Parse a block ID into a collector variant.
    pub fn from_block_id(id: &str) -> Option<Self> {
        match id {
            SAP_COLLECTOR_ID => Some(CollectorKind::Metal),
            WOODEN_SAP_COLLECTOR_ID => Some(CollectorKind::Wooden),
            CERAMIC_SAP_COLLECTOR_ID => Some(CollectorKind::Ceramic),
            _ => None,
        }
    }

    /// Item tag that places this collector variant when used on a tap.
    pub const fn bucket_tag(self) -> &'static str {
        match self {
            CollectorKind::Metal => METAL_BUCKETS_TAG,
            CollectorKind::Wooden => WOODEN_BUCKETS_TAG,
            CollectorKind::Ceramic => CERAMIC_BUCKETS_TAG,
        }
    }

    /// Pick the collector variant for an item based on its tags (and fallback `minecraft:bucket`).
    pub fn from_bucket(item_id: &str, has_tag: impl Fn(&str) -> bool) -> Option<Self> {
        if has_tag(METAL_BUCKETS_TAG) || item_id == "minecraft:bucket" {
            Some(CollectorKind::Metal)
        } else if has_tag(WOODEN_BUCKETS_TAG) {
            Some(CollectorKind::Wooden)
        } else if has_tag(CERAMIC_BUCKETS_TAG) {
            Some(CollectorKind::Ceramic)
        } else {
            None
        }
    }

    /// Block ID to match when dropping a broken collector's item (mirrors upstream loot tables).
    pub const fn drop_item(self) -> Option<&'static str> {
        match self {
            CollectorKind::Metal => Some("minecraft:bucket"),
            CollectorKind::Wooden => None,
            CollectorKind::Ceramic => None,
        }
    }
}

/// Ingredient describing the tappable log/block in a `treetap:tap_extract` recipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogIngredient {
    Block(String),
    Tag(String),
}

impl LogIngredient {
    /// Whether `block_id` (with `in_tag` predicate) matches this ingredient.
    pub fn matches(&self, block_id: &str, in_tag: impl Fn(&str) -> bool) -> bool {
        match self {
            LogIngredient::Block(id) => id == block_id,
            LogIngredient::Tag(tag) => in_tag(tag),
        }
    }

    /// Human-readable form for `/treetap recipes`.
    pub fn display(&self) -> String {
        match self {
            LogIngredient::Block(id) => id.clone(),
            LogIngredient::Tag(tag) => format!("#{tag}"),
        }
    }
}

/// Parsed `treetap:tap_extract` recipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TapRecipe {
    pub id: String,
    pub log: LogIngredient,
    pub result: String,
    pub result_count: u32,
    pub wooden_result: Option<String>,
    pub ceramic_result: Option<String>,
    pub harvest_item: Option<String>,
    pub collect_bucket: bool,
    pub processing_time: i32,
    pub display_fluid: String,
    pub fluid_color: String,
    pub particle_color: String,
    pub required_block_count: usize,
    pub life_cycle: [i32; 12],
}

impl TapRecipe {
    /// Check whether this recipe applies to `block_id`.
    pub fn matches_block(&self, block_id: &str, in_tag: impl Fn(&str) -> bool) -> bool {
        self.log.matches(block_id, in_tag)
    }

    /// Choose the output item ID for `collector` (mirrors `TapExtractRecipe.getResultItem(BlockState)`).
    pub fn result_for(&self, collector: CollectorKind) -> Option<&str> {
        match collector {
            CollectorKind::Wooden => self.wooden_result.as_deref(),
            CollectorKind::Ceramic => self
                .ceramic_result
                .as_deref()
                .filter(|s| !s.is_empty())
                .or(Some(self.result.as_str())),
            CollectorKind::Metal => Some(self.result.as_str()),
        }
    }

    /// Exact upstream `TreeTap.recipeTickrate`:
    /// divisor is 100 for `processing_time < 10000`, else 1000; clamped to at least 1.
    pub fn tick_rate(&self) -> i32 {
        let divisor = if self.processing_time < 10_000 { 100 } else { 1000 };
        (self.processing_time / divisor).max(1)
    }

    /// Fluid amount stored in the collector's 1000 mB tank at `progress`.
    pub fn fluid_level_mb(&self, progress: i32) -> i32 {
        if self.processing_time <= 0 {
            return 0;
        }
        let clamped = progress.clamp(0, self.processing_time);
        ((COLLECTOR_CAPACITY_MB as f32) * (clamped as f32 / self.processing_time as f32)) as i32
    }

    /// Fluid fill fraction in `0.0..=1.0`.
    pub fn fill_fraction(&self, progress: i32) -> f32 {
        if self.processing_time <= 0 {
            return 0.0;
        }
        (progress as f32 / self.processing_time as f32).clamp(0.0, 1.0)
    }

    /// RGB 24-bit color (`0xRRGGBB`) for the fluid inside the collector.
    pub fn fluid_tint_u32(&self) -> u32 {
        if let Some(c) = parse_hex_u32(&self.fluid_color) {
            return c;
        }
        fluid_default_tint(&self.display_fluid)
    }

    /// RGB 24-bit color (`0xRRGGBB`) for the dripping particles from the tap.
    /// Priority matches `TapBlockEntity.tick`: `particle_color` -> `fluid_color` -> `display_fluid`.
    pub fn drip_color_u32(&self) -> u32 {
        if let Some(c) = parse_hex_u32(&self.particle_color) {
            return c;
        }
        if let Some(c) = parse_hex_u32(&self.fluid_color) {
            return c;
        }
        fluid_default_tint(&self.display_fluid)
    }

    /// Normalized `[r, g, b]` drip particle color.
    pub fn drip_rgb(&self) -> [f32; 3] {
        if !self.particle_color.is_empty() || !self.fluid_color.is_empty() || !self.display_fluid.is_empty() {
            rgb_from_u32(self.drip_color_u32())
        } else {
            DEFAULT_DRIP_RGB
        }
    }
}

/// Default tint for well-known fluids.
pub fn fluid_default_tint(fluid_id: &str) -> u32 {
    match fluid_id {
        "minecraft:water" | "minecraft:flowing_water" => WATER_TINT_RGB,
        "minecraft:lava" | "minecraft:flowing_lava" => LAVA_TINT_RGB,
        _ => u32_from_rgb(DEFAULT_DRIP_RGB),
    }
}

/// Parse `#RRGGBB` or `RRGGBB` (or `#AARRGGBB`, keeping RGB) into `0xRRGGBB`.
pub fn parse_hex_u32(s: &str) -> Option<u32> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return None;
    }
    let hex = trimmed.strip_prefix('#').unwrap_or(trimmed);
    if hex.len() != 6 && hex.len() != 8 {
        return None;
    }
    let raw = u32::from_str_radix(hex, 16).ok()?;
    Some(raw & 0x00FF_FFFF)
}

/// Convert `0xRRGGBB` into normalized `[r, g, b]` floats (`0.0..=1.0`).
pub fn rgb_from_u32(rgb: u32) -> [f32; 3] {
    [
        ((rgb >> 16) & 0xFF) as f32 / 255.0,
        ((rgb >> 8) & 0xFF) as f32 / 255.0,
        (rgb & 0xFF) as f32 / 255.0,
    ]
}

/// Convert normalized `[r, g, b]` floats (`0.0..=1.0`) into `0xRRGGBB`.
pub fn u32_from_rgb(rgb: [f32; 3]) -> u32 {
    let r = (rgb[0].clamp(0.0, 1.0) * 255.0).round() as u32;
    let g = (rgb[1].clamp(0.0, 1.0) * 255.0).round() as u32;
    let b = (rgb[2].clamp(0.0, 1.0) * 255.0).round() as u32;
    (r << 16) | (g << 8) | b
}

/// Default active recipe shipped in `treetap-1.21.1-0.4.6.jar` when no optional mods are loaded.
pub fn default_recipes() -> Vec<TapRecipe> {
    vec![TapRecipe {
        id: "treetap:water_from_crying_obsidian".to_string(),
        log: LogIngredient::Block("minecraft:crying_obsidian".to_string()),
        result: "minecraft:water_bucket".to_string(),
        result_count: 1,
        wooden_result: None,
        ceramic_result: None,
        harvest_item: None,
        collect_bucket: true,
        processing_time: 1200,
        display_fluid: "minecraft:water".to_string(),
        fluid_color: String::new(),
        particle_color: String::new(),
        required_block_count: 1,
        life_cycle: [1; 12],
    }]
}

/// Find the first matching `TapRecipe` for `block_id` (only called when block is in `#treetap:tappable`).
pub fn find_recipe<'a>(
    recipes: &'a [TapRecipe],
    block_id: &str,
    in_tag: impl Fn(&str) -> bool,
) -> Option<&'a TapRecipe> {
    recipes.iter().find(|r| r.matches_block(block_id, &in_tag))
}

/// Exact upstream speed modifier adjustment (`TreeUtil.adjustTapModifier`).
///
/// Note upstream's exact formula: `base_modifier / max(1, attached_taps - 1)`.
/// With 1 or 2 taps on a tree, modifier stays `base_modifier`; with 3 taps it halves, etc.
pub fn adjusted_tap_modifier(base_modifier: f32, attached_taps_on_tree: usize) -> f32 {
    let divisor = (attached_taps_on_tree as i32 - 1).max(1) as f32;
    base_modifier / divisor
}

/// Compute how much progress is added on a processing tick (`(tickrate as f32 * modifier) as i32`).
pub fn progress_delta(tick_rate: i32, base_modifier: f32, attached_taps_on_tree: usize) -> i32 {
    let eff = adjusted_tap_modifier(base_modifier, attached_taps_on_tree);
    ((tick_rate as f32) * eff).max(0.0) as i32
}

/// Whether a tap's survival rule passes (`TapBlock.canSurvive`).
pub fn can_tap_survive(behind_is_tappable: bool, required_blocks: usize, tree_log_count: usize) -> bool {
    if !behind_is_tappable {
        return false;
    }
    if required_blocks > 1 {
        tree_log_count >= required_blocks
    } else {
        true
    }
}

/// Whether a sap collector's survival rule passes (`SapCollectorBlock.canSurvive`).
pub fn can_collector_survive(block_above: &str) -> bool {
    block_above == TAP_ID
}

/// Check harvest hand item requirement (`SapCollectorBlock.useItemOn`).
pub fn harvest_item_matches(required: Option<&str>, held: Option<&str>) -> bool {
    match required.filter(|s| !s.is_empty()) {
        None => held.is_none_or(str::is_empty),
        Some(req) => held == Some(req),
    }
}

/// Walk straight down from `start` while blocks below are tappable (`TreeUtil.adjustTapModifier`).
pub fn find_trunk_base(start: [i32; 3], max_steps: usize, is_tappable: impl Fn([i32; 3]) -> bool) -> [i32; 3] {
    let mut cur = start;
    for _ in 0..max_steps {
        let below = [cur[0], cur[1] - 1, cur[2]];
        if is_tappable(below) {
            cur = below;
        } else {
            break;
        }
    }
    cur
}

/// Bounded 26-neighbor flood fill of connected `#minecraft:logs` (`TreeUtil.findLogs`).
pub fn find_connected_logs(
    start: [i32; 3],
    max_visit: usize,
    is_log: impl Fn([i32; 3]) -> bool,
) -> Vec<[i32; 3]> {
    let cap = max_visit.max(1);
    let mut visited = HashSet::with_capacity(64.min(cap));
    let mut queue = VecDeque::with_capacity(16);
    let mut logs = Vec::with_capacity(16);

    visited.insert(start);
    queue.push_back(start);
    logs.push(start);

    while let Some(cur) = queue.pop_front() {
        if logs.len() >= cap {
            break;
        }
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if dx == 0 && dy == 0 && dz == 0 {
                        continue;
                    }
                    let next = [cur[0] + dx, cur[1] + dy, cur[2] + dz];
                    if visited.insert(next) && is_log(next) {
                        logs.push(next);
                        queue.push_back(next);
                        if logs.len() >= cap {
                            return logs;
                        }
                    }
                }
            }
        }
    }
    logs.reverse();
    logs
}

/// Count attached taps on all 6 faces of every log in `logs` (`TreeUtil.adjustTapModifier`).
pub fn count_attached_taps(logs: &[[i32; 3]], is_attached_tap: impl Fn([i32; 3]) -> bool) -> usize {
    const DIRS: [[i32; 3]; 6] = [
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, -1],
        [0, 0, 1],
        [-1, 0, 0],
        [1, 0, 0],
    ];
    let mut count = 0usize;
    for log in logs {
        for d in DIRS {
            let n = [log[0] + d[0], log[1] + d[1], log[2] + d[2]];
            if is_attached_tap(n) {
                count += 1;
            }
        }
    }
    count
}

/// Pure tick transition for a tap block entity paired with a collector below.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TapTickOutcome {
    Idle,
    /// Search completed; set `attached` state and propagate recipe/color to collector.
    RecipeResolved {
        recipe_id: Option<String>,
        attached: bool,
        drip_color: u32,
        fluid_color: u32,
        processing_time: i32,
    },
    /// Advance collector progress by `delta` (clamping if already past `processing_time`).
    AdvanceProgress {
        new_progress: i32,
        ensure_attached: bool,
    },
    /// Reset tap state because collector is gone.
    Reset,
    /// Destroy tap block because its support failed after the 4-tick countdown.
    BreakSelf,
}

/// Pure helper deciding a collector's next `progress` on a processing tick.
pub fn next_collector_progress(current_progress: i32, processing_time: i32, delta: i32) -> i32 {
    if current_progress > processing_time {
        processing_time
    } else {
        (current_progress + delta).min(processing_time)
    }
}

/// Progress tick cost to drain `amount_mb` mB from a collector (`ProgressFluidTank.drain`).
pub fn drain_progress_cost(processing_time: i32, amount_mb: i32) -> i32 {
    if processing_time <= 0 || amount_mb <= 0 {
        return 0;
    }
    ((processing_time as f32 / COLLECTOR_CAPACITY_MB as f32) * amount_mb as f32).max(1.0) as i32
}

/// Exact upstream `ProgressFluidTank.drain` transition.
///
/// Returns `(drained_mb, new_progress)`. Matches upstream's strict `progress > cost` check
/// so draining leaves positive progress intact.
pub fn try_drain_fluid(current_progress: i32, processing_time: i32, requested_mb: i32) -> (i32, i32) {
    if current_progress <= 0 || processing_time <= 0 || requested_mb <= 0 {
        return (0, current_progress);
    }
    let available = ((COLLECTOR_CAPACITY_MB as f32)
        * (current_progress.clamp(0, processing_time) as f32 / processing_time as f32))
        as i32;
    let take = available.min(requested_mb);
    if take <= 0 {
        return (0, current_progress);
    }
    let cost = drain_progress_cost(processing_time, take);
    if current_progress > cost {
        (take, current_progress - cost)
    } else {
        (0, current_progress)
    }
}

/// Step one `ColoredDripParticle` tick (matches upstream `ColoredDripParticle`).
///
/// `state` carries `[r, g, b, max_drop]` passed via `add_particle_data`.
/// Returns `true` when the particle should be removed.
pub fn step_drip_particle(
    position: &mut [f64; 3],
    velocity: &mut [f64; 3],
    rgba: &mut [f32; 4],
    state: [f64; 4],
    age: i32,
) -> bool {
    if age == 1 {
        if state[0] > 0.0 || state[1] > 0.0 || state[2] > 0.0 {
            *rgba = [
                state[0].clamp(0.0, 1.0) as f32,
                state[1].clamp(0.0, 1.0) as f32,
                state[2].clamp(0.0, 1.0) as f32,
                1.0,
            ];
        } else {
            *rgba = [DEFAULT_DRIP_RGB[0], DEFAULT_DRIP_RGB[1], DEFAULT_DRIP_RGB[2], 1.0];
        }
    }
    velocity[1] -= DRIP_GRAVITY;
    position[0] += velocity[0];
    position[1] += velocity[1];
    position[2] += velocity[2];
    let drop_limit = if state[3] > 0.0 { state[3] } else { DRIP_MAX_DROP };
    let fallen = 0.5 * DRIP_GRAVITY * f64::from(age) * f64::from(age);
    fallen >= drop_limit
}

/// Format a recipe line for `/treetap recipes`.
pub fn format_recipe_line(r: &TapRecipe) -> String {
    format!(
        "{}: {} -> {} ({} ticks, bucket={})",
        r.id,
        r.log.display(),
        r.result,
        r.processing_time,
        r.collect_bucket
    )
}

/// Format a collector status line for `/treetap inspect`.
pub fn format_collector_status(
    block_id: &str,
    recipe: Option<&TapRecipe>,
    recipe_id: &str,
    progress: i32,
) -> String {
    if let Some(r) = recipe {
        let pct = (r.fill_fraction(progress) * 100.0).round() as i32;
        format!(
            "{block_id}: {recipe_id} ({progress}/{} ticks, {} mB, {pct}%)",
            r.processing_time,
            r.fluid_level_mb(progress)
        )
    } else if recipe_id.is_empty() {
        format!("{block_id}: idle (no recipe)")
    } else {
        format!("{block_id}: {recipe_id} (progress={progress})")
    }
}

/// Parse a `treetap:tap_extract` recipe JSON string with zero external dependencies.
pub fn parse_recipe_json(id: &str, json: &str) -> Option<TapRecipe> {
    let val = Json::parse(json)?;
    let obj = val.as_obj()?;
    if let Some(ty) = obj_str(obj, "type")
        && ty != RECIPE_TYPE
    {
        return None;
    }

    // Respect optional `neoforge:conditions` / `conditions` if present (vanilla/treetap only).
    let conds = obj_get(obj, "neoforge:conditions").or_else(|| obj_get(obj, "conditions"));
    if let Some(cond_arr) = conds.and_then(Json::as_arr)
        && !conditions_pass(cond_arr, &[MOD_ID, "minecraft"])
    {
        return None;
    }

    let log_val = obj_get(obj, "log")?;
    let log = parse_log_ingredient(log_val)?;
    let (result, result_count) = parse_item_stack(obj_get(obj, "result")?)?;
    let wooden_result = obj_get(obj, "wooden_result").and_then(parse_item_stack).map(|(s, _)| s);
    let ceramic_result = obj_get(obj, "ceramic_result").and_then(parse_item_stack).map(|(s, _)| s);
    let harvest_item = obj_get(obj, "harvest_item").and_then(parse_item_stack).map(|(s, _)| s);
    let collect_bucket = obj_get(obj, "collect_bucket").and_then(Json::as_bool).unwrap_or(false);
    let processing_time = obj_get(obj, "processing_time")
        .and_then(Json::as_i64)
        .map(|v| v.max(1) as i32)
        .unwrap_or(DEFAULT_PROCESSING_TIME);
    let display_fluid = obj_get(obj, "display_fluid")
        .and_then(|v| match v {
            Json::Str(s) => Some(s.clone()),
            Json::Obj(o) => obj_str(o, "fluid").or_else(|| obj_str(o, "id")).map(str::to_string),
            _ => None,
        })
        .unwrap_or_else(|| "minecraft:water".to_string());
    let fluid_color = obj_str(obj, "fluid_color").unwrap_or("").to_string();
    let particle_color = obj_str(obj, "particle_color").unwrap_or("").to_string();
    let required_block_count = obj_get(obj, "required_block_count")
        .and_then(Json::as_i64)
        .map(|v| v.max(1) as usize)
        .unwrap_or(1);

    let mut life_cycle = [1; 12];
    if let Some(arr) = obj_get(obj, "life_cycle").and_then(Json::as_arr) {
        for (i, slot) in life_cycle.iter_mut().enumerate() {
            if let Some(n) = arr.get(i).and_then(Json::as_i64) {
                *slot = n as i32;
            }
        }
    }

    Some(TapRecipe {
        id: id.to_string(),
        log,
        result,
        result_count,
        wooden_result,
        ceramic_result,
        harvest_item,
        collect_bucket,
        processing_time,
        display_fluid,
        fluid_color,
        particle_color,
        required_block_count,
        life_cycle,
    })
}

fn parse_log_ingredient(v: &Json) -> Option<LogIngredient> {
    match v {
        Json::Str(s) => {
            if let Some(tag) = s.strip_prefix('#') {
                Some(LogIngredient::Tag(tag.to_string()))
            } else {
                Some(LogIngredient::Block(s.clone()))
            }
        }
        Json::Obj(o) => {
            if let Some(tag) = obj_str(o, "tag") {
                Some(LogIngredient::Tag(tag.to_string()))
            } else {
                obj_str(o, "item")
                    .or_else(|| obj_str(o, "id"))
                    .map(|s| LogIngredient::Block(s.to_string()))
            }
        }
        Json::Arr(a) => a.first().and_then(parse_log_ingredient),
        _ => None,
    }
}

fn parse_item_stack(v: &Json) -> Option<(String, u32)> {
    match v {
        Json::Str(s) => Some((s.clone(), 1)),
        Json::Obj(o) => {
            let id = obj_str(o, "id").or_else(|| obj_str(o, "item"))?.to_string();
            let count = obj_get(o, "count")
                .and_then(Json::as_i64)
                .map(|c| c.max(1) as u32)
                .unwrap_or(1);
            Some((id, count))
        }
        _ => None,
    }
}

fn conditions_pass(conds: &[Json], loaded_mods: &[&str]) -> bool {
    conds.iter().all(|c| eval_condition(c, loaded_mods))
}

fn eval_condition(c: &Json, loaded_mods: &[&str]) -> bool {
    let Some(o) = c.as_obj() else { return true };
    let ty = obj_str(o, "type").unwrap_or("");
    match ty {
        "neoforge:mod_loaded" | "forge:mod_loaded" => {
            let modid = obj_str(o, "modid").unwrap_or("");
            loaded_mods.contains(&modid)
        }
        "neoforge:not" | "forge:not" => obj_get(o, "value").is_none_or(|v| !eval_condition(v, loaded_mods)),
        "neoforge:and" | "forge:and" => obj_get(o, "values")
            .and_then(Json::as_arr)
            .is_none_or(|a| conditions_pass(a, loaded_mods)),
        "neoforge:or" | "forge:or" => obj_get(o, "values")
            .and_then(Json::as_arr)
            .is_some_and(|a| a.iter().any(|v| eval_condition(v, loaded_mods))),
        "neoforge:false" | "forge:false" => false,
        _ => true,
    }
}

// --- Minimal zero-dependency JSON parser for recipe files ---

#[derive(Debug, Clone)]
enum Json {
    Null,
    Bool(bool),
    Num(i64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    fn parse(input: &str) -> Option<Self> {
        let mut p = JsonParser { bytes: input.as_bytes(), pos: 0 };
        let v = p.parse_value()?;
        p.skip_ws();
        (p.pos == p.bytes.len()).then_some(v)
    }

    fn as_bool(&self) -> Option<bool> {
        match self {
            Json::Bool(b) => Some(*b),
            _ => None,
        }
    }

    fn as_i64(&self) -> Option<i64> {
        match self {
            Json::Num(n) => Some(*n),
            _ => None,
        }
    }

    fn as_arr(&self) -> Option<&[Json]> {
        match self {
            Json::Arr(a) => Some(a),
            _ => None,
        }
    }

    fn as_obj(&self) -> Option<&[(String, Json)]> {
        match self {
            Json::Obj(o) => Some(o),
            _ => None,
        }
    }
}

fn obj_get<'a>(obj: &'a [(String, Json)], key: &str) -> Option<&'a Json> {
    obj.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

fn obj_str<'a>(obj: &'a [(String, Json)], key: &str) -> Option<&'a str> {
    match obj_get(obj, key)? {
        Json::Str(s) => Some(s.as_str()),
        _ => None,
    }
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn eat(&mut self, ch: u8) -> bool {
        if self.peek() == Some(ch) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn parse_value(&mut self) -> Option<Json> {
        self.skip_ws();
        match self.peek()? {
            b'{' => self.parse_obj(),
            b'[' => self.parse_arr(),
            b'"' => Some(Json::Str(self.parse_str()?)),
            b't' => self.consume(b"true").then_some(Json::Bool(true)),
            b'f' => self.consume(b"false").then_some(Json::Bool(false)),
            b'n' => self.consume(b"null").then_some(Json::Null),
            b'-' | b'0'..=b'9' => Some(Json::Num(self.parse_num()?)),
            _ => None,
        }
    }

    fn consume(&mut self, word: &[u8]) -> bool {
        if self.bytes[self.pos..].starts_with(word) {
            self.pos += word.len();
            true
        } else {
            false
        }
    }

    fn parse_obj(&mut self) -> Option<Json> {
        self.pos += 1; // '{'
        let mut entries = Vec::new();
        self.skip_ws();
        if self.eat(b'}') {
            return Some(Json::Obj(entries));
        }
        loop {
            self.skip_ws();
            let key = self.parse_str()?;
            self.skip_ws();
            if !self.eat(b':') {
                return None;
            }
            let val = self.parse_value()?;
            entries.push((key, val));
            self.skip_ws();
            if self.eat(b'}') {
                return Some(Json::Obj(entries));
            }
            if !self.eat(b',') {
                return None;
            }
        }
    }

    fn parse_arr(&mut self) -> Option<Json> {
        self.pos += 1; // '['
        let mut items = Vec::new();
        self.skip_ws();
        if self.eat(b']') {
            return Some(Json::Arr(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            if self.eat(b']') {
                return Some(Json::Arr(items));
            }
            if !self.eat(b',') {
                return None;
            }
        }
    }

    fn parse_str(&mut self) -> Option<String> {
        if !self.eat(b'"') {
            return None;
        }
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            self.pos += 1;
            match b {
                b'"' => return Some(out),
                b'\\' => {
                    let esc = *self.bytes.get(self.pos)?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hex = std::str::from_utf8(self.bytes.get(self.pos..self.pos + 4)?).ok()?;
                            let code = u32::from_str_radix(hex, 16).ok()?;
                            self.pos += 4;
                            out.push(char::from_u32(code)?);
                        }
                        _ => return None,
                    }
                }
                _ => {
                    // Preserve UTF-8 sequences properly.
                    if b < 0x80 {
                        out.push(b as char);
                    } else {
                        let start = self.pos - 1;
                        let mut end = start + 1;
                        while end < self.bytes.len() && (self.bytes[end] & 0xC0) == 0x80 {
                            end += 1;
                        }
                        let ch = std::str::from_utf8(&self.bytes[start..end]).ok()?.chars().next()?;
                        out.push(ch);
                        self.pos = end;
                    }
                }
            }
        }
        None
    }

    fn parse_num(&mut self) -> Option<i64> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while let Some(b) = self.peek() {
            if b.is_ascii_digit() {
                self.pos += 1;
            } else {
                break;
            }
        }
        let int_end = self.pos;
        // Skip optional fraction / exponent while returning truncated integer value.
        if self.eat(b'.') {
            while let Some(b) = self.peek() {
                if b.is_ascii_digit() {
                    self.pos += 1;
                } else {
                    break;
                }
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            while let Some(b) = self.peek() {
                if b.is_ascii_digit() {
                    self.pos += 1;
                } else {
                    break;
                }
            }
        }
        let s = std::str::from_utf8(&self.bytes[start..int_end]).ok()?;
        s.parse::<i64>().ok()
    }
}
