//! Pure domain rules for Chipped (zero Horizon types; unit-tested in `tests/logic`).
//!
//! Mirrors the core behavior of Chipped 4.0.2:
//! - 7 workbenches with 2-wide horizontal multi-block placement (`facing` + `model=main|side`)
//! - 6 portable workbench tools (`alchemy_book`, `chisel`, `multimeter`, `needles`, `saw`, `watering_can`)
//! - 277 conversion palettes across 6,960 variant blocks (6,981 total blocks incl. workbenches & wall torches)
//! - Workbench recipe matching & case-insensitive filtering (`ChippedRecipe` / `WorkbenchMenu`)
//! - Single-item & replace-all conversion planning (`ServerboundCraftPacket`)
//! - `chipped:soul_sand` nether-wart placement rule (`NetherWartBlockMixin`)
//! - Self-drop loot rule for variant blocks (`BlockBehaviourMixin`)

use std::collections::{BTreeMap, BTreeSet};

use crate::catalog::{self, PaletteDef, WorkbenchDef};

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "chipped";

/// Default variants shown per page in chat output.
pub const PAGE_SIZE: usize = 9;

/// Validate a Horizon identifier string (lowercase ASCII, digits, `_`, `-`, `.`, `:`).
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Normalize a possibly bare vanilla id (`"stone"`) to `"minecraft:stone"`.
pub fn normalize_vanilla_id(id: &str) -> String {
    let trimmed = id.trim();
    if trimmed.contains(':') {
        trimmed.to_owned()
    } else {
        format!("minecraft:{trimmed}")
    }
}

/// Normalize a possibly bare Chipped id (`"mason_table"`) to `"chipped:mason_table"`.
pub fn normalize_chipped_id(id: &str) -> String {
    let trimmed = id.trim();
    if trimmed.contains(':') {
        trimmed.to_owned()
    } else {
        format!("{MOD_ID}:{trimmed}")
    }
}

/// Strip the namespace prefix from an id (`"chipped:stone_mini_tiles"` -> `"stone_mini_tiles"`).
pub fn short_path(id: &str) -> &str {
    id.split_once(':').map_or(id, |(_, p)| p)
}

/// Produce a clean human-readable Title Case display name from a namespaced id.
/// Clean-room helper (never reads upstream `en_us.json`).
pub fn human_name(id: &str) -> String {
    short_path(id)
        .split('_')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Look up a workbench index by id (accepts bare or `chipped:`-prefixed id).
pub fn workbench_index(id: &str) -> Option<usize> {
    let path = short_path(id.trim());
    catalog::WORKBENCHES.iter().position(|w| w.id == path)
}

/// Look up a workbench definition by index.
pub fn workbench_def(idx: usize) -> Option<&'static WorkbenchDef> {
    catalog::WORKBENCHES.get(idx)
}

/// Look up which workbench a portable tool opens (accepts bare or `chipped:`-prefixed id).
pub fn workbench_for_tool(tool_id: &str) -> Option<usize> {
    let path = short_path(tool_id.trim());
    catalog::PORTABLE_TOOLS
        .iter()
        .find(|(tool, _)| *tool == path)
        .and_then(|(_, wb)| workbench_index(wb))
}

/// Full namespaced workbench block id (e.g. `"chipped:mason_table"`).
pub fn workbench_full_id(idx: usize) -> Option<String> {
    workbench_def(idx).map(|w| format!("{MOD_ID}:{}", w.id))
}

/// Horizontal facing directions matching Minecraft's `Direction` horizontal plane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HorizontalFacing {
    North,
    East,
    South,
    West,
}

impl HorizontalFacing {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::North => "north",
            Self::East => "east",
            Self::South => "south",
            Self::West => "west",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "north" => Some(Self::North),
            "east" => Some(Self::East),
            "south" => Some(Self::South),
            "west" => Some(Self::West),
            _ => None,
        }
    }

    pub fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::East => Self::West,
            Self::South => Self::North,
            Self::West => Self::East,
        }
    }

    /// Mirrors `Direction.getClockWise()` (used by `WorkbenchBlock` to place `MODEL_TYPE=SIDE`).
    pub fn clockwise(self) -> Self {
        match self {
            Self::North => Self::East,
            Self::East => Self::South,
            Self::South => Self::West,
            Self::West => Self::North,
        }
    }

    pub fn counter_clockwise(self) -> Self {
        match self {
            Self::North => Self::West,
            Self::East => Self::North,
            Self::South => Self::East,
            Self::West => Self::South,
        }
    }

    pub fn step(self) -> [i32; 3] {
        match self {
            Self::North => [0, 0, -1],
            Self::East => [1, 0, 0],
            Self::South => [0, 0, 1],
            Self::West => [-1, 0, 0],
        }
    }

    /// Mirrors `BlockPlaceContext.getHorizontalDirection().getOpposite()` from player yaw in degrees.
    pub fn placement_from_yaw(yaw_deg: f32) -> Self {
        let mut y = yaw_deg % 360.0;
        if y < 0.0 {
            y += 360.0;
        }
        // Player facing direction from yaw: 0=South, 90=West, 180=North, 270=East.
        // Workbench faces opposite to player.
        let player_dir = if !(45.0..315.0).contains(&y) {
            Self::South
        } else if y < 135.0 {
            Self::West
        } else if y < 225.0 {
            Self::North
        } else {
            Self::East
        };
        player_dir.opposite()
    }
}

/// Offset from a workbench `MAIN` block to its `SIDE` half (`facing.getClockWise()`).
pub fn workbench_side_offset(facing: HorizontalFacing) -> [i32; 3] {
    facing.clockwise().step()
}

/// Compute the partner block position of a 2-wide Chipped workbench.
pub fn workbench_partner_pos(pos: [i32; 3], facing: HorizontalFacing, is_main: bool) -> [i32; 3] {
    let d = workbench_side_offset(facing);
    let sign = if is_main { 1 } else { -1 };
    [pos[0] + sign * d[0], pos[1] + sign * d[1], pos[2] + sign * d[2]]
}

/// Pure index mapping every item id to its owning Chipped conversion palettes.
#[derive(Debug)]
pub struct PaletteIndex {
    item_to_palettes: BTreeMap<&'static str, Vec<usize>>,
    block_has_item: BTreeMap<&'static str, bool>,
}

impl Default for PaletteIndex {
    fn default() -> Self {
        Self::new()
    }
}

impl PaletteIndex {
    /// Build the lookup index from the generated `catalog` tables.
    pub fn new() -> Self {
        let mut item_to_palettes: BTreeMap<&'static str, Vec<usize>> = BTreeMap::new();
        for (idx, pal) in catalog::PALETTES.iter().enumerate() {
            for &member in pal.members {
                let entry = item_to_palettes.entry(member).or_default();
                if !entry.contains(&idx) {
                    entry.push(idx);
                }
            }
        }
        let mut block_has_item = BTreeMap::new();
        for b in catalog::BLOCKS {
            block_has_item.insert(b.id, b.has_item);
        }
        Self {
            item_to_palettes,
            block_has_item,
        }
    }

    /// Return all palette indices containing `item_id` (accepts full or bare vanilla id).
    pub fn palettes_for(&self, item_id: &str) -> &[usize] {
        let norm = normalize_vanilla_id(item_id);
        self.item_to_palettes
            .get(norm.as_str())
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// Return all palette definitions containing `item_id`.
    pub fn palette_defs_for(&self, item_id: &str) -> Vec<&'static PaletteDef> {
        self.palettes_for(item_id)
            .iter()
            .filter_map(|&i| catalog::PALETTES.get(i))
            .collect()
    }

    /// Return all workbench indices capable of converting `item_id` (deduplicated, sorted).
    pub fn workbenches_for(&self, item_id: &str) -> Vec<usize> {
        let mut out = BTreeSet::new();
        for &idx in self.palettes_for(item_id) {
            let wb = catalog::PALETTES[idx].workbench;
            if (wb as usize) < catalog::WORKBENCHES.len() {
                out.insert(wb as usize);
            }
        }
        out.into_iter().collect()
    }

    /// Check whether `item_id` belongs to a palette tagged `chipped:<tag_path>`.
    pub fn is_in_tag(&self, item_id: &str, tag_id: &str) -> bool {
        let target_tag = normalize_chipped_id(tag_id);
        self.palettes_for(item_id)
            .iter()
            .any(|&i| catalog::PALETTES[i].tag == target_tag)
    }

    /// Mirror of `NetherWartBlockMixin`: true for blocks in `chipped:soul_sand`.
    pub fn is_chipped_soul_sand(&self, block_id: &str) -> bool {
        self.is_in_tag(block_id, "chipped:soul_sand")
    }

    /// Mirror of `ChippedRecipe.getResults` + `WorkbenchMenu` text filter.
    ///
    /// Returns all unique variant item ids in palettes owned by `wb_idx` that contain `source_id`,
    /// filtered case-insensitively by `filter` (matches id path or human-readable title).
    pub fn variants_for(
        &self,
        wb_idx: usize,
        source_id: &str,
        filter: &str,
    ) -> Vec<&'static str> {
        let needle = filter.trim().to_ascii_lowercase();
        let mut seen = BTreeSet::new();
        let mut out = Vec::new();
        for &pidx in self.palettes_for(source_id) {
            let pal = &catalog::PALETTES[pidx];
            if pal.workbench as usize != wb_idx {
                continue;
            }
            for &member in pal.members {
                if !seen.insert(member) {
                    continue;
                }
                if !needle.is_empty() {
                    let path_match = short_path(member).to_ascii_lowercase().contains(&needle);
                    let title_match = human_name(member).to_ascii_lowercase().contains(&needle);
                    if !path_match && !title_match {
                        continue;
                    }
                }
                out.push(member);
            }
        }
        out
    }

    /// All variants across ANY workbench containing `source_id`.
    pub fn all_variants_for(&self, source_id: &str) -> Vec<&'static str> {
        let mut seen = BTreeSet::new();
        let mut out = Vec::new();
        for &pidx in self.palettes_for(source_id) {
            for &member in catalog::PALETTES[pidx].members {
                if seen.insert(member) {
                    out.push(member);
                }
            }
        }
        out
    }

    /// Resolve a target id against `wb_idx` and `source_id`. Accepts full (`chipped:x`, `minecraft:x`)
    /// or bare (`x`) target names. Also falls back to matching `chipped:<path>` when a caller passes
    /// `minecraft:<path>` because Horizon's `<target:id>` parser canonicalizes bare names with `minecraft:`.
    pub fn resolve_target(
        &self,
        wb_idx: usize,
        source_id: &str,
        raw_target: &str,
    ) -> Option<&'static str> {
        let trimmed = raw_target.trim();
        if trimmed.is_empty() {
            return None;
        }
        let target_path = short_path(trimmed);
        let variants = self.variants_for(wb_idx, source_id, "");
        if trimmed.contains(':') {
            variants
                .iter()
                .copied()
                .find(|&v| v == trimmed)
                .or_else(|| {
                    trimmed
                        .strip_prefix("minecraft:")
                        .and_then(|p| variants.into_iter().find(|&v| v.starts_with("chipped:") && short_path(v) == p))
                })
        } else {
            variants
                .into_iter()
                .find(|&v| short_path(v) == target_path)
        }
    }

    /// True if `source_id` can be converted to `target_id` at workbench `wb_idx`.
    pub fn can_convert(&self, wb_idx: usize, source_id: &str, target_id: &str) -> bool {
        self.resolve_target(wb_idx, source_id, target_id).is_some()
    }

    /// Return the next variant after `source_id` in the palette at `wb_idx` (wrapping around).
    pub fn next_variant(&self, wb_idx: usize, source_id: &str) -> Option<&'static str> {
        let norm = normalize_vanilla_id(source_id);
        let variants = self.variants_for(wb_idx, &norm, "");
        if variants.len() < 2 {
            return None;
        }
        let pos = variants.iter().position(|&v| v == norm)?;
        Some(variants[(pos + 1) % variants.len()])
    }

    /// True if `block_id` is a Chipped block that has a self-drop block item (`BlockBehaviourMixin`).
    pub fn is_chipped_block_with_item(&self, block_id: &str) -> bool {
        let (ns, path) = match block_id.split_once(':') {
            Some(pair) => pair,
            None => (MOD_ID, block_id),
        };
        if ns != MOD_ID {
            return false;
        }
        self.block_has_item.get(path).copied().unwrap_or(false)
    }

    /// Total count of distinct convertible items indexed across all palettes.
    pub fn indexed_item_count(&self) -> usize {
        self.item_to_palettes.len()
    }
}

/// Reason a Chipped craft request was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CraftError {
    EmptyInput,
    NoMatchingPalette { workbench: &'static str, source: String },
    InvalidTarget { workbench: &'static str, source: String, target: String },
    SameItem { item: String },
    InsufficientCount { requested: u32, available: u32 },
}

impl CraftError {
    pub fn message(&self) -> String {
        match self {
            Self::EmptyInput => "Hold a block/item in your main hand to convert.".into(),
            Self::NoMatchingPalette { workbench, source } => {
                format!("{} has no Chipped variants at {}.", human_name(source), human_name(workbench))
            }
            Self::InvalidTarget { workbench, source, target } => {
                format!(
                    "{} is not a valid {} variant of {}.",
                    human_name(target),
                    human_name(workbench),
                    human_name(source)
                )
            }
            Self::SameItem { item } => format!("Already holding {}.", human_name(item)),
            Self::InsufficientCount { requested, available } => {
                format!("Need {requested} items, only have {available}.")
            }
        }
    }
}

/// Computed craft conversion plan (mirrors `ServerboundCraftPacket`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CraftPlan {
    pub target: &'static str,
    pub count: u32,
    pub replace_all: bool,
}

/// Validate and compute a single-stack conversion plan.
pub fn plan_craft(
    index: &PaletteIndex,
    wb_idx: usize,
    source_id: &str,
    available: u32,
    requested_count: Option<u32>,
    target_raw: &str,
    replace_all: bool,
) -> Result<CraftPlan, CraftError> {
    if available == 0 || source_id.is_empty() {
        return Err(CraftError::EmptyInput);
    }
    let wb_name = workbench_def(wb_idx).map(|w| w.id).unwrap_or("workbench");
    let source_norm = normalize_vanilla_id(source_id);
    if index.variants_for(wb_idx, &source_norm, "").is_empty() {
        return Err(CraftError::NoMatchingPalette {
            workbench: wb_name,
            source: source_norm,
        });
    }
    let target = index
        .resolve_target(wb_idx, &source_norm, target_raw)
        .ok_or_else(|| CraftError::InvalidTarget {
            workbench: wb_name,
            source: source_norm.clone(),
            target: target_raw.to_owned(),
        })?;
    if target == source_norm {
        return Err(CraftError::SameItem { item: source_norm });
    }
    let count = if replace_all {
        available
    } else {
        let req = requested_count.unwrap_or(available).max(1);
        if req > available {
            return Err(CraftError::InsufficientCount {
                requested: req,
                available,
            });
        }
        req
    };
    Ok(CraftPlan {
        target,
        count,
        replace_all,
    })
}

/// Paginate a slice of variants into a 1-based page (`page` clamped to `1..=total_pages`).
pub fn paginate<'a>(items: &'a [&'static str], page: usize, page_size: usize) -> (usize, usize, &'a [&'static str]) {
    let size = page_size.max(1);
    let total_pages = items.len().div_ceil(size).max(1);
    let clamped = page.clamp(1, total_pages);
    let start = (clamped - 1) * size;
    let end = (start + size).min(items.len());
    (clamped, total_pages, &items[start..end])
}

/// Per-player active workbench session state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkbenchSession {
    pub workbench: usize,
    pub filter: String,
    pub page: usize,
}

/// Tracks active Chipped workbench sessions per player UUID.
#[derive(Default, Debug)]
pub struct SessionStore {
    sessions: BTreeMap<u128, WorkbenchSession>,
}

impl SessionStore {
    pub fn open(&mut self, player: u128, workbench: usize) -> &WorkbenchSession {
        self.sessions.insert(
            player,
            WorkbenchSession {
                workbench,
                filter: String::new(),
                page: 1,
            },
        );
        self.sessions.get(&player).expect("just inserted")
    }

    pub fn get(&self, player: u128) -> Option<&WorkbenchSession> {
        self.sessions.get(&player)
    }

    pub fn get_mut(&mut self, player: u128) -> Option<&mut WorkbenchSession> {
        self.sessions.get_mut(&player)
    }

    pub fn set_filter(&mut self, player: u128, filter: String) -> bool {
        if let Some(s) = self.sessions.get_mut(&player) {
            s.filter = filter;
            s.page = 1;
            true
        } else {
            false
        }
    }

    pub fn close(&mut self, player: u128) {
        self.sessions.remove(&player);
    }

    pub fn active_count(&self) -> usize {
        self.sessions.len()
    }
}

/// Parsed `/chipped` subcommand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChippedCommand {
    Info,
    Bench(String),
    List { page: usize },
    Filter(String),
    ClearFilter,
    Convert { target: String, count: Option<u32> },
    Replace { target: String },
    Next,
    Palette(String),
    Lookup(String),
}

/// Parse a raw `/chipped ...` command string (with or without leading `/`).
pub fn parse_command(raw: &str) -> Option<ChippedCommand> {
    let trimmed = raw.trim().trim_start_matches('/');
    let mut parts = trimmed.split_whitespace();
    if parts.next()? != MOD_ID {
        return None;
    }
    match parts.next()? {
        "info" if parts.next().is_none() => Some(ChippedCommand::Info),
        "bench" => {
            let bench = parts.next()?.to_owned();
            if parts.next().is_some() {
                return None;
            }
            Some(ChippedCommand::Bench(bench))
        }
        "list" => match parts.next() {
            None => Some(ChippedCommand::List { page: 1 }),
            Some(p) => {
                if parts.next().is_some() {
                    return None;
                }
                let page = p.parse::<usize>().ok()?.max(1);
                Some(ChippedCommand::List { page })
            }
        },
        "filter" => {
            let rest: Vec<&str> = parts.collect();
            if rest.is_empty() {
                Some(ChippedCommand::ClearFilter)
            } else {
                Some(ChippedCommand::Filter(rest.join(" ")))
            }
        }
        "convert" => {
            let target = parts.next()?.to_owned();
            let count = match parts.next() {
                None => None,
                Some(n) => {
                    if parts.next().is_some() {
                        return None;
                    }
                    let c = n.parse::<u32>().ok()?;
                    if c == 0 {
                        return None;
                    }
                    Some(c)
                }
            };
            Some(ChippedCommand::Convert { target, count })
        }
        "replace" => {
            let target = parts.next()?.to_owned();
            if parts.next().is_some() {
                return None;
            }
            Some(ChippedCommand::Replace { target })
        }
        "next" if parts.next().is_none() => Some(ChippedCommand::Next),
        "palette" => {
            let item = parts.next()?.to_owned();
            if parts.next().is_some() {
                return None;
            }
            Some(ChippedCommand::Palette(item))
        }
        "lookup" => {
            let block = parts.next()?.to_owned();
            if parts.next().is_some() {
                return None;
            }
            Some(ChippedCommand::Lookup(block))
        }
        _ => None,
    }
}
