//! Pure domain rules for Rechiseled: Create (zero Horizon types; unit-tested in tests/logic).
//!
//! Ported from clean-room inspection of:
//! - `RechiseledCreate.java` (stress impact = 3.0 SU/RPM)
//! - `MechanicalChiselBlock.java` (placement facing, empty-hand retrieval, fall-on insertion)
//! - `MechanicalChiselBlockEntity.java` (speed step, duration, worth conversion, filter, ejection)

#[path = "catalog.rs"]
pub mod catalog;

pub use catalog::{ChiselingEntryDef, ChiselingFamilyDef};

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "rechiseledcreate";

/// Full block/item id for the Mechanical Chisel.
pub const MECHANICAL_CHISEL_ID: &str = "rechiseledcreate:mechanical_chisel";

/// Create stress impact per RPM (`BlockStressValues.IMPACTS` in `RechiseledCreate.java`).
pub const STRESS_IMPACT_PER_RPM: f64 = 3.0;

/// Base processing time in ticks (`MechanicalChiselBlockEntity.start`).
pub const BASE_DURATION_TICKS: f32 = 50.0;

/// Delay when an item has no valid chiseling recipe (`start`).
pub const NO_RECIPE_DURATION_TICKS: f32 = 10.0;

/// Remaining-time threshold at which `applyRecipe()` triggers (`tick`).
pub const APPLY_THRESHOLD_TICKS: f32 = 5.0;

/// Post-application cooldown before output ejection (`tick`).
pub const POST_APPLY_DURATION_TICKS: f32 = 20.0;

/// Divisor converting kinetic RPM into per-tick progress (`tick`).
pub const SPEED_DIVISOR: f32 = 24.0;

/// Minimum progress step per tick (`Mth.clamp`).
pub const MIN_SPEED_STEP: f32 = 1.0;

/// Maximum progress step per tick (`Mth.clamp`).
pub const MAX_SPEED_STEP: f32 = 128.0;

/// Default standalone RPM when Create's kinetic shaft network is not loaded.
pub const DEFAULT_STANDALONE_RPM: f32 = 32.0;

/// Sentinel value indicating no active recipe (`remainingTime = -1.0f`).
pub const IDLE_TIME: f32 = -1.0;

/// Inventory slot index for input items.
pub const SLOT_INPUT: usize = 0;

/// Inventory slot index for processed output items.
pub const SLOT_OUTPUT: usize = 1;

/// Number of inventory slots on the Mechanical Chisel.
pub const SLOT_COUNT: usize = 2;

/// Maximum stack size for block/slab/stair outputs held inside the Mechanical Chisel.
pub const MAX_STACK_SIZE: u32 = 64;

/// Returns true if `id` is a valid lowercase namespaced identifier character sequence.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Cardinal block direction mirroring Minecraft's `Direction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Down,
    Up,
    North,
    South,
    East,
    West,
}

impl Direction {
    pub const ALL: [Direction; 6] = [
        Direction::Down,
        Direction::Up,
        Direction::North,
        Direction::South,
        Direction::East,
        Direction::West,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Direction::Down => "down",
            Direction::Up => "up",
            Direction::North => "north",
            Direction::South => "south",
            Direction::East => "east",
            Direction::West => "west",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "down" => Some(Direction::Down),
            "up" => Some(Direction::Up),
            "north" => Some(Direction::North),
            "south" => Some(Direction::South),
            "east" => Some(Direction::East),
            "west" => Some(Direction::West),
            _ => None,
        }
    }

    pub fn is_x_axis(self) -> bool {
        matches!(self, Direction::East | Direction::West)
    }

    pub fn is_positive_axis(self) -> bool {
        matches!(self, Direction::Up | Direction::South | Direction::East)
    }

    pub fn offset(self) -> [i32; 3] {
        match self {
            Direction::Down => [0, -1, 0],
            Direction::Up => [0, 1, 0],
            Direction::North => [0, 0, -1],
            Direction::South => [0, 0, 1],
            Direction::East => [1, 0, 0],
            Direction::West => [-1, 0, 0],
        }
    }

    pub fn opposite(self) -> Self {
        match self {
            Direction::Down => Direction::Up,
            Direction::Up => Direction::Down,
            Direction::North => Direction::South,
            Direction::South => Direction::North,
            Direction::East => Direction::West,
            Direction::West => Direction::East,
        }
    }
}

/// Block shapes tracked by Rechiseled's `ChiselingBlockShape`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockShape {
    Block,
    Slab,
    Stairs,
}

impl BlockShape {
    pub const ALL: [BlockShape; 3] = [BlockShape::Block, BlockShape::Slab, BlockShape::Stairs];
}

/// An item paired with its exact worth in half-blocks (`1` = 0.5 slab, `2` = 1.0 full block/stairs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemWithWorth {
    pub item: &'static str,
    pub worth_halves: u32,
}

/// Result of converting `count` items of `from_halves` into items of `to_halves`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConversionResult {
    pub result: u32,
    pub leftover: u32,
}

/// One resolved output recipe from the Mechanical Chisel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChiselingOutput {
    pub item: &'static str,
    pub count: u32,
}

/// Exact integer-math equivalent of Rechiseled's `ChiselingConversionHelper.convert`.
///
/// Uses half-block integer units (`1` = 0.5, `2` = 1.0) so slab <-> block conversions never suffer
/// from floating-point rounding drift.
pub fn convert_worth(count: u32, from_halves: u32, to_halves: u32) -> ConversionResult {
    if count == 0 || from_halves == 0 || to_halves == 0 {
        return ConversionResult {
            result: 0,
            leftover: count,
        };
    }
    let total_value = u64::from(count) * u64::from(from_halves);
    let result = (total_value / u64::from(to_halves)) as u32;
    let rem_value = total_value % u64::from(to_halves);
    // Exact leftover count in input units if indivisible.
    let leftover = if rem_value == 0 {
        0
    } else {
        (rem_value / u64::from(from_halves)).max(1) as u32
    };
    ConversionResult { result, leftover }
}

/// Extracts the `ItemWithWorth` for a given `(shape, connecting)` slot of a recipe entry.
pub fn entry_item(
    entry: &ChiselingEntryDef,
    shape: BlockShape,
    connecting: bool,
) -> Option<ItemWithWorth> {
    match (shape, connecting) {
        (BlockShape::Block, false) => entry.block.map(|item| ItemWithWorth {
            item,
            worth_halves: 2,
        }),
        (BlockShape::Block, true) => entry.connecting_block.map(|item| ItemWithWorth {
            item,
            worth_halves: 2,
        }),
        (BlockShape::Slab, false) => entry.slab.map(|item| ItemWithWorth {
            item,
            worth_halves: entry.slab_halves,
        }),
        (BlockShape::Slab, true) => entry.connecting_slab.map(|item| ItemWithWorth {
            item,
            worth_halves: entry.connecting_slab_halves,
        }),
        (BlockShape::Stairs, false) => entry.stairs.map(|item| ItemWithWorth {
            item,
            worth_halves: 2,
        }),
        (BlockShape::Stairs, true) => entry.connecting_stairs.map(|item| ItemWithWorth {
            item,
            worth_halves: 2,
        }),
    }
}

/// Finds the first chiseling family containing `item_id` along with its matched `(shape, connecting, worth)`.
pub fn find_in_catalog(
    item_id: &str,
) -> Option<(&'static ChiselingFamilyDef, BlockShape, bool, ItemWithWorth)> {
    for fam in catalog::CHISELING_FAMILIES {
        for entry in fam.entries {
            for shape in BlockShape::ALL {
                for connecting in [false, true] {
                    if let Some(iw) = entry_item(entry, shape, connecting)
                        && iw.item == item_id
                    {
                        return Some((fam, shape, connecting, iw));
                    }
                }
            }
        }
    }
    None
}

/// Finds the chiseling family containing `item_id`, if any.
pub fn family_for_item(item_id: &str) -> Option<&'static ChiselingFamilyDef> {
    find_in_catalog(item_id).map(|(fam, _, _, _)| fam)
}

/// Returns all unique item IDs in the same chiseling family as `item_id`.
pub fn all_variants(item_id: &str) -> Vec<&'static str> {
    let Some((fam, _, _, _)) = find_in_catalog(item_id) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in fam.entries {
        for shape in BlockShape::ALL {
            for connecting in [false, true] {
                if let Some(iw) = entry_item(entry, shape, connecting)
                    && !out.contains(&iw.item)
                {
                    out.push(iw.item);
                }
            }
        }
    }
    out
}

/// Mirrors `MechanicalChiselBlockEntity.getRecipes()`.
///
/// - When `filter_item` is `Some(f)` and non-empty: searches ALL entries across ALL shapes (both
///   regular and connecting) where `convert(1, input.worth, candidate.worth)` has `leftover == 0`
///   and `result > 0`, and matches `f`.
/// - When `filter_item` is `None`: restricts candidates to the SAME `(shape, connecting)` as the
///   input item where `convert(1, input.worth, candidate.worth)` has `leftover == 0` and `result > 0`.
pub fn resolve_recipes(input_item: &str, filter_item: Option<&str>) -> Vec<ChiselingOutput> {
    let Some((fam, input_shape, input_connecting, input_iw)) = find_in_catalog(input_item) else {
        return Vec::new();
    };
    let active_filter = filter_item.filter(|s| !s.is_empty());
    let mut out = Vec::new();

    if let Some(filter) = active_filter {
        for entry in fam.entries {
            for shape in BlockShape::ALL {
                for connecting in [false, true] {
                    if let Some(cand) = entry_item(entry, shape, connecting) {
                        if cand.item != filter {
                            continue;
                        }
                        let conv = convert_worth(1, input_iw.worth_halves, cand.worth_halves);
                        if conv.leftover == 0 && conv.result > 0 {
                            out.push(ChiselingOutput {
                                item: cand.item,
                                count: conv.result,
                            });
                        }
                    }
                }
            }
        }
    } else {
        for entry in fam.entries {
            if let Some(cand) = entry_item(entry, input_shape, input_connecting) {
                let conv = convert_worth(1, input_iw.worth_halves, cand.worth_halves);
                if conv.leftover == 0 && conv.result > 0 {
                    out.push(ChiselingOutput {
                        item: cand.item,
                        count: conv.result,
                    });
                }
            }
        }
    }
    out
}

/// Converts `count` items of `input_item` into the next distinct variant (or the filtered variant)
/// for dry-run previewing and commands.
pub fn preview_chisel(
    input_item: &str,
    count: u32,
    filter_item: Option<&str>,
) -> Option<(&'static str, u32)> {
    if count == 0 {
        return None;
    }
    let recipes = resolve_recipes(input_item, filter_item);
    if recipes.is_empty() {
        return None;
    }
    let chosen = recipes
        .iter()
        .find(|r| r.item != input_item)
        .unwrap_or(&recipes[0]);
    Some((chosen.item, chosen.count.saturating_mul(count)))
}

/// Mirrors `Mth.clamp(Math.abs(speed) / 24.0f, 1.0f, 128.0f)`.
pub fn speed_step(speed_rpm: f32) -> f32 {
    (speed_rpm.abs() / SPEED_DIVISOR).clamp(MIN_SPEED_STEP, MAX_SPEED_STEP)
}

/// Mirrors `50 * Math.max(1, count / 5)` in `MechanicalChiselBlockEntity.start()`.
pub fn start_duration(count: u32) -> f32 {
    BASE_DURATION_TICKS * (count / 5).max(1) as f32
}

/// Mirrors `MechanicalChiselBlockEntity.getItemMovementVec()`.
///
/// Returns `[dx, dy, dz]` unit step direction.
pub fn item_movement_vec(axis_along_first: bool, speed_rpm: f32) -> [i32; 3] {
    let along_x = !axis_along_first;
    let sign = if speed_rpm < 0.0 { -1 } else { 1 };
    if along_x {
        [sign, 0, 0]
    } else {
        [0, 0, -sign]
    }
}

/// Converts a unit movement vector to the nearest cardinal `Direction`.
pub fn movement_direction(axis_along_first: bool, speed_rpm: f32) -> Direction {
    match item_movement_vec(axis_along_first, speed_rpm) {
        [1, 0, 0] => Direction::East,
        [-1, 0, 0] => Direction::West,
        [0, 0, 1] => Direction::South,
        _ => Direction::North,
    }
}

/// Mirrors Minecraft's `Direction.fromYRot(yaw)` horizontal facing direction.
pub fn horizontal_direction_from_yaw(yaw: f32) -> Direction {
    let idx = ((yaw / 90.0 + 0.5).floor() as i32).rem_euclid(4);
    match idx {
        0 => Direction::South,
        1 => Direction::West,
        2 => Direction::North,
        _ => Direction::East,
    }
}

/// Mirrors `MechanicalChiselBlock.getStateForPlacement()`:
/// `axis_along_first = context.getHorizontalDirection().getAxis() == Axis.X`.
pub fn placement_axis_along_first(horizontal_facing: Direction) -> bool {
    horizontal_facing.is_x_axis()
}

/// Mirrors `MechanicalChiselBlock.getStateForPlacement()`:
/// `flipped = context.getHorizontalDirection().getAxisDirection() == AxisDirection.POSITIVE`.
pub fn placement_flipped(horizontal_facing: Direction) -> bool {
    horizontal_facing.is_positive_axis()
}

/// Returns the pillar/window `axis` property (`"x"`, `"y"`, `"z"`) for a clicked face direction.
pub fn axis_for_face(face: Direction) -> &'static str {
    match face {
        Direction::East | Direction::West => "x",
        Direction::North | Direction::South => "z",
        Direction::Up | Direction::Down => "y",
    }
}

/// Mirrors `registerCapabilities`: insertion is allowed from every face except `DOWN`.
pub fn can_insert_from(side: Direction) -> bool {
    side != Direction::Down
}

/// Mirrors `tickAudio()` wood vs stone saw activation sound check.
pub fn is_wood_sound(item_id: &str) -> bool {
    item_id.contains("_window") || item_id.contains("planks") || item_id.contains("log")
}

/// Picks a recipe index matching `MechanicalChiselBlockEntity.start()`:
/// selects `rand_idx % len`; if that item equals `input_item`, advances by `+1 mod len`.
pub fn pick_recipe_index(
    recipes: &[ChiselingOutput],
    input_item: &str,
    rand_value: usize,
) -> usize {
    if recipes.is_empty() {
        return 0;
    }
    let mut idx = rand_value % recipes.len();
    if recipes[idx].item == input_item {
        idx = (idx + 1) % recipes.len();
    }
    idx
}

/// Computes vanilla comparator signal (0..=15) for the chisel's 2-slot inventory.
pub fn analog_output_signal(input_count: u32, output_count: u32, max_stack: u32) -> i32 {
    if input_count == 0 && output_count == 0 {
        return 0;
    }
    let max = max_stack.max(1) as f32;
    let fill = (input_count.min(max_stack) as f32 / max + output_count.min(max_stack) as f32 / max)
        / 2.0;
    (1.0 + fill * 14.0).floor().clamp(1.0, 15.0) as i32
}

/// Deterministic xorshift64 step for recipe selection.
pub fn next_rand(state: &mut u64) -> u64 {
    let mut x = if *state == 0 {
        0x9E37_79B9_7F4A_7C15
    } else {
        *state
    };
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

/// Simple owned stack representation for pure-Rust simulation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChiselStack {
    pub item: String,
    pub count: u32,
}

/// Event emitted when `ChiselState::tick` advances by one server tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChiselTickEvent {
    Idle,
    Started {
        recipe_index: usize,
        duration_ticks: u32,
    },
    NoRecipeWait,
    Processing {
        remaining_ticks_tenths: i32,
    },
    Applied {
        output: ChiselStack,
        overflow: Option<ChiselStack>,
        wood_sound: bool,
    },
    Ejected {
        output: ChiselStack,
        direction: Direction,
    },
}

/// Complete pure-Rust state machine for one Mechanical Chisel block entity.
#[derive(Debug, Clone, PartialEq)]
pub struct ChiselState {
    pub facing: Direction,
    pub axis_along_first: bool,
    pub flipped: bool,
    pub speed_rpm: f32,
    pub input: Option<ChiselStack>,
    pub output: Option<ChiselStack>,
    pub filter: Option<String>,
    pub remaining_time: f32,
    pub recipe_duration: f32,
    pub applied_recipe: bool,
    pub recipe_index: usize,
    pub rng_state: u64,
}

impl Default for ChiselState {
    fn default() -> Self {
        Self {
            facing: Direction::Up,
            axis_along_first: false,
            flipped: false,
            speed_rpm: DEFAULT_STANDALONE_RPM,
            input: None,
            output: None,
            filter: None,
            remaining_time: IDLE_TIME,
            recipe_duration: 0.0,
            applied_recipe: false,
            recipe_index: 0,
            rng_state: 0x51A7_C0DE_BEEF_1234,
        }
    }
}

impl ChiselState {
    /// Mirrors `MechanicalChiselBlockEntity.canProcess()`: only operates facing UP.
    pub fn can_process(&self) -> bool {
        self.facing == Direction::Up
    }

    pub fn is_empty(&self) -> bool {
        self.input.is_none() && self.output.is_none()
    }

    /// Inserts an item stack into the input slot if currently empty and `can_process()`.
    pub fn insert_input(&mut self, item: impl Into<String>, count: u32) -> bool {
        if !self.can_process() || !self.is_empty() || count == 0 {
            return false;
        }
        self.input = Some(ChiselStack {
            item: item.into(),
            count,
        });
        self.remaining_time = IDLE_TIME;
        self.applied_recipe = false;
        true
    }

    /// Retrieves and clears both slots (empty-hand right-click in `MechanicalChiselBlock`).
    pub fn take_all(&mut self) -> Vec<ChiselStack> {
        let mut out = Vec::new();
        if let Some(s) = self.input.take() {
            out.push(s);
        }
        if let Some(s) = self.output.take() {
            out.push(s);
        }
        self.remaining_time = IDLE_TIME;
        self.recipe_duration = 0.0;
        self.applied_recipe = false;
        out
    }

    /// Advances the Mechanical Chisel by one server tick, matching `MechanicalChiselBlockEntity.tick()`.
    pub fn tick(&mut self) -> ChiselTickEvent {
        if !self.can_process() || self.speed_rpm == 0.0 {
            return ChiselTickEvent::Idle;
        }

        if self.remaining_time == IDLE_TIME {
            if let Some(input) = self.input.clone()
                && !self.applied_recipe
            {
                let recipes = resolve_recipes(&input.item, self.filter.as_deref());
                if recipes.is_empty() {
                    self.remaining_time = NO_RECIPE_DURATION_TICKS;
                    self.recipe_duration = NO_RECIPE_DURATION_TICKS;
                    self.applied_recipe = false;
                    return ChiselTickEvent::NoRecipeWait;
                }
                let r = next_rand(&mut self.rng_state) as usize;
                self.recipe_index = pick_recipe_index(&recipes, &input.item, r);
                let dur = start_duration(input.count);
                self.remaining_time = dur;
                self.recipe_duration = dur;
                self.applied_recipe = false;
                return ChiselTickEvent::Started {
                    recipe_index: self.recipe_index,
                    duration_ticks: dur as u32,
                };
            }
            return ChiselTickEvent::Idle;
        }

        let step = speed_step(self.speed_rpm);
        self.remaining_time -= step;

        if self.remaining_time < APPLY_THRESHOLD_TICKS && !self.applied_recipe {
            let Some(input) = self.input.take() else {
                self.remaining_time = IDLE_TIME;
                return ChiselTickEvent::Idle;
            };
            let recipes = resolve_recipes(&input.item, self.filter.as_deref());
            if recipes.is_empty() {
                // No valid recipe (e.g. filter changed mid-process): pass input through to output.
                self.output = Some(input.clone());
                self.applied_recipe = true;
                self.remaining_time = POST_APPLY_DURATION_TICKS;
                self.recipe_duration = POST_APPLY_DURATION_TICKS;
                return ChiselTickEvent::Applied {
                    output: input,
                    overflow: None,
                    wood_sound: false,
                };
            }
            let idx = if self.recipe_index < recipes.len() {
                self.recipe_index
            } else {
                self.recipe_index = 0;
                0
            };
            let chosen = &recipes[idx];
            let wood_sound = is_wood_sound(&input.item);
            let total_count = chosen.count.saturating_mul(input.count);
            let kept_count = total_count.min(MAX_STACK_SIZE);
            let overflow_count = total_count.saturating_sub(kept_count);
            let produced = ChiselStack {
                item: chosen.item.to_string(),
                count: kept_count,
            };
            let overflow = (overflow_count > 0).then(|| ChiselStack {
                item: chosen.item.to_string(),
                count: overflow_count,
            });
            self.output = Some(produced.clone());
            self.applied_recipe = true;
            self.remaining_time = POST_APPLY_DURATION_TICKS;
            self.recipe_duration = POST_APPLY_DURATION_TICKS;
            return ChiselTickEvent::Applied {
                output: produced,
                overflow,
                wood_sound,
            };
        }

        if self.remaining_time <= 0.0 {
            self.remaining_time = IDLE_TIME;
            self.applied_recipe = false;
            let direction = movement_direction(self.axis_along_first, self.speed_rpm);
            let ejected = self.output.take().or_else(|| self.input.take());
            if let Some(output) = ejected {
                return ChiselTickEvent::Ejected { output, direction };
            }
            return ChiselTickEvent::Idle;
        }

        ChiselTickEvent::Processing {
            remaining_ticks_tenths: (self.remaining_time * 10.0).round() as i32,
        }
    }
}

/// Summary statistics for `/rechiseledcreate info`.
pub fn catalog_summary() -> String {
    format!(
        "Rechiseled: Create — {} blocks ({} windows, {} full, {} slabs, {} stairs, 1 mechanical chisel), {} chiseling families, stress impact {} SU/RPM",
        catalog::ALL_BLOCKS.len(),
        catalog::WINDOW_BLOCKS.len(),
        catalog::FULL_BLOCKS.len(),
        catalog::SLAB_BLOCKS.len(),
        catalog::STAIR_BLOCKS.len(),
        catalog::CHISELING_FAMILIES.len(),
        STRESS_IMPACT_PER_RPM,
    )
}
