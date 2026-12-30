//! Pure domain rules for BotanyTrees (zero Horizon types; unit-tested in `tests/logic`).
//!
//! Mirrors upstream `net.darkhax.botanytrees.common.impl.BotanyTrees` and the 368
//! `botanypots:block_derived_crop` recipes + loot tables extracted by `tools/build_content.py`.

use crate::tree_data;
use std::collections::BTreeSet;

/// Mod identifier used in Horizon namespaces (`BotanyTrees.MOD_ID`).
pub const MOD_ID: &str = "botanytrees";

/// Display name (`BotanyTrees.MOD_NAME`).
pub const MOD_NAME: &str = "BotanyTrees";

/// Default grow duration in game ticks for every upstream BotanyTrees crop (2 minutes).
pub const DEFAULT_GROW_TIME_TICKS: u32 = 2400;

/// Default soil tag assumed by Botany Pots when a crop recipe omits `soil`.
pub const DEFAULT_SOIL_TAG: &str = "botanypots:soil/dirt";

/// Format a namespaced BotanyTrees identifier (`BotanyTrees.id(path)`).
pub fn id(path: &str) -> String {
    format!("{MOD_ID}:{path}")
}

/// Validate a resource path or namespaced identifier (`[a-z0-9_./:-]+`).
pub fn is_valid_id(value: &str) -> bool {
    if value.is_empty() {
        return false;
    }
    let mut colons = 0usize;
    for b in value.bytes() {
        if b == b':' {
            colons += 1;
            if colons > 1 {
                return false;
            }
            continue;
        }
        if !(b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b'/')) {
            return false;
        }
    }
    if let Some((ns, path)) = value.split_once(':') {
        !ns.is_empty() && !path.is_empty() && !ns.contains('/')
    } else {
        true
    }
}

/// Tool condition carried by a BotanyTrees loot entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolRequirement {
    None,
    Shears,
    SilkTouch,
}

/// Harvest tool properties used when evaluating loot drops.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ToolContext {
    pub shears: bool,
    pub silk_touch: bool,
}

impl ToolContext {
    pub const fn none() -> Self {
        Self { shears: false, silk_touch: false }
    }

    pub const fn shears() -> Self {
        Self { shears: true, silk_touch: false }
    }

    pub const fn silk_touch() -> Self {
        Self { shears: false, silk_touch: true }
    }

    pub fn parse(token: &str) -> Option<Self> {
        match token.to_ascii_lowercase().as_str() {
            "none" | "hand" | "bare" | "default" => Some(Self::none()),
            "shears" | "minecraft:shears" => Some(Self::shears()),
            "silk" | "silk_touch" | "minecraft:silk_touch" => Some(Self::silk_touch()),
            "both" => Some(Self { shears: true, silk_touch: true }),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match (self.shears, self.silk_touch) {
            (false, false) => "hand",
            (true, false) => "shears",
            (false, true) => "silk_touch",
            (true, true) => "shears+silk_touch",
        }
    }
}

impl ToolRequirement {
    pub const fn satisfied_by(self, tool: ToolContext) -> bool {
        match self {
            Self::None => true,
            Self::Shears => tool.shears,
            Self::SilkTouch => tool.silk_touch,
        }
    }
}

/// Optional display transformation from a recipe's `render_options`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderOptions {
    pub rotation: Option<&'static str>,
    pub offset: Option<[f32; 3]>,
}

/// One leaf `minecraft:item` entry inside a loot pool.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DropEntry {
    pub item: &'static str,
    pub min_count: u32,
    pub max_count: u32,
    pub chance: f64,
    pub tool: ToolRequirement,
    pub weight: u32,
}

/// Structure of one loot pool inside a BotanyTrees drop table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DropPool {
    /// A single unconditional or conditional item entry.
    Single(&'static [DropEntry]),
    /// First child whose tool and chance conditions pass (e.g. `aether/golden_oak` log).
    Alternatives(&'static [DropEntry]),
    /// Weighted selection of one entry from the pool (e.g. `minecraft/mangrove` roots).
    Weighted(&'static [DropEntry]),
}

/// One concrete item stack emitted by rolling a tree's loot table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DroppedItem {
    pub item: &'static str,
    pub count: u32,
}

/// Parsed representation of one upstream `botanypots:block_derived_crop` recipe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TreeRecipe {
    pub id: &'static str,
    pub namespace: &'static str,
    pub block: &'static str,
    pub grow_time: u32,
    pub soil_tag: Option<&'static str>,
    pub render: RenderOptions,
    pub loot_table: &'static str,
    pub pools: &'static [DropPool],
}

/// Summary statistics over the full BotanyTrees recipe catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogStats {
    pub total_recipes: usize,
    pub active_recipes: usize,
    pub namespaces: usize,
    pub custom_soil_recipes: usize,
    pub render_option_recipes: usize,
}

/// All 368 upstream tree recipes in deterministic id order.
pub fn all_recipes() -> &'static [TreeRecipe] {
    tree_data::TREE_RECIPES
}

/// Effective soil tag for `recipe` (explicit override or `botanypots:soil/dirt`).
pub fn soil_tag(recipe: &TreeRecipe) -> &'static str {
    recipe.soil_tag.unwrap_or(DEFAULT_SOIL_TAG)
}

/// Vanilla Minecraft soil items matching BotanyPots' soil tags for tree crops.
///
/// Derived directly from `data/botanypots/tags/item/soil/*.json` (vanilla entries only;
/// optional cross-mod entries are omitted when those mods are absent).
///
/// Note: `botanypots:soil/dirt` retains the full 1.21.1 `#minecraft:dirt` set plus
/// `minecraft:farmland` (in MC 26.4.1, `tags/item/dirt.json` shrunk to `dirt`,
/// `coarse_dirt`, and `rooted_dirt`). `botanypots:soil/sand` matches 26.4.1
/// `#minecraft:sand` (`sand`, `red_sand`, `suspicious_sand`).
pub fn vanilla_soils_for_tag(tag: &str) -> &'static [&'static str] {
    match tag {
        "botanypots:soil/dirt" => &[
            "minecraft:dirt",
            "minecraft:grass_block",
            "minecraft:podzol",
            "minecraft:coarse_dirt",
            "minecraft:mycelium",
            "minecraft:rooted_dirt",
            "minecraft:moss_block",
            "minecraft:mud",
            "minecraft:muddy_mangrove_roots",
            "minecraft:farmland",
        ],
        "botanypots:soil/nether" => &[
            "minecraft:mycelium",
            "minecraft:soul_soil",
            "minecraft:dirt",
            "minecraft:farmland",
            "minecraft:netherrack",
        ],
        "botanypots:soil/sand" => &[
            "minecraft:sand",
            "minecraft:red_sand",
            "minecraft:suspicious_sand",
        ],
        "botanypots:soil/sculk" => &["minecraft:sculk", "minecraft:sculk_catalyst"],
        "botanypots:soil/water" => &[
            "minecraft:water_bucket",
            "minecraft:cod_bucket",
            "minecraft:salmon_bucket",
            "minecraft:tropical_fish_bucket",
            "minecraft:pufferfish_bucket",
            "minecraft:axolotl_bucket",
            "minecraft:tadpole_bucket",
        ],
        _ => &[],
    }
}

/// Whether `soil_item` is a vanilla soil compatible with `recipe`'s soil tag.
pub fn is_soil_compatible(recipe: &TreeRecipe, soil_item: &str) -> bool {
    vanilla_soils_for_tag(soil_tag(recipe)).contains(&soil_item)
}

/// Sorted list of all distinct source-mod namespaces across the 368 tree recipes.
pub fn unique_namespaces() -> Vec<&'static str> {
    let mut set = BTreeSet::new();
    for recipe in all_recipes() {
        set.insert(recipe.namespace);
    }
    set.into_iter().collect()
}

/// Find a recipe by relative recipe id (e.g. `"minecraft/oak"`).
pub fn find_by_id(recipe_id: &str) -> Option<&'static TreeRecipe> {
    let normalized = recipe_id.strip_prefix("botanytrees:").unwrap_or(recipe_id);
    all_recipes().iter().find(|r| r.id == normalized)
}

/// Find a recipe by sapling/block id (e.g. `"minecraft:oak_sapling"`).
pub fn find_by_block(block_id: &str) -> Option<&'static TreeRecipe> {
    all_recipes().iter().find(|r| r.block == block_id)
}

/// Flexible lookup accepting recipe id (`minecraft/oak`), prefixed id (`botanytrees:minecraft/oak`),
/// full block id (`minecraft:oak_sapling`), canonicalized `id` args (`minecraft:minecraft/oak`,
/// `minecraft:oak`), or short vanilla name (`oak`).
pub fn find_recipe(query: &str) -> Option<&'static TreeRecipe> {
    let q = query.trim();
    if let Some(r) = find_by_id(q) {
        return Some(r);
    }
    if let Some(r) = find_by_block(q) {
        return Some(r);
    }
    // Horizon's `<tree:id>` parser prefixes bare `ns/name` or `oak` with `minecraft:`.
    if let Some(rest) = q.strip_prefix("minecraft:") {
        if rest.contains('/')
            && let Some(r) = find_by_id(rest)
        {
            return Some(r);
        }
        let vanilla_id = format!("minecraft/{rest}");
        if let Some(r) = find_by_id(&vanilla_id) {
            return Some(r);
        }
        let vanilla_block = format!("minecraft:{rest}_sapling");
        if let Some(r) = find_by_block(&vanilla_block) {
            return Some(r);
        }
    }
    let vanilla_id = format!("minecraft/{q}");
    if let Some(r) = find_by_id(&vanilla_id) {
        return Some(r);
    }
    let vanilla_block = format!("minecraft:{q}_sapling");
    find_by_block(&vanilla_block)
}

/// All recipes belonging to a given source-mod namespace (e.g. `"minecraft"`, `"occultism"`).
pub fn recipes_for_namespace(namespace: &str) -> Vec<&'static TreeRecipe> {
    all_recipes().iter().filter(|r| r.namespace == namespace).collect()
}

/// Recipes whose sapling block passes `bookshelf:block_exists`.
pub fn active_recipes(mut block_exists: impl FnMut(&str) -> bool) -> Vec<&'static TreeRecipe> {
    all_recipes().iter().filter(|r| block_exists(r.block)).collect()
}

/// Compute catalog statistics using a caller-supplied `bookshelf:block_exists` predicate.
pub fn catalog_stats(mut block_exists: impl FnMut(&str) -> bool) -> CatalogStats {
    let recipes = all_recipes();
    let mut namespaces = BTreeSet::new();
    let mut active = 0usize;
    let mut custom_soils = 0usize;
    let mut render_opts = 0usize;
    for r in recipes {
        namespaces.insert(r.namespace);
        if block_exists(r.block) {
            active += 1;
        }
        if r.soil_tag.is_some() {
            custom_soils += 1;
        }
        if r.render.rotation.is_some() || r.render.offset.is_some() {
            render_opts += 1;
        }
    }
    CatalogStats {
        total_recipes: recipes.len(),
        active_recipes: active,
        namespaces: namespaces.len(),
        custom_soil_recipes: custom_soils,
        render_option_recipes: render_opts,
    }
}

/// Effective grow duration in ticks for a given speed multiplier (clamped to >= 1 tick).
pub fn effective_grow_ticks(base_grow_time: u32, speed_multiplier: f32) -> u32 {
    if !speed_multiplier.is_finite() || speed_multiplier <= 0.0 {
        return u32::MAX;
    }
    ((base_grow_time as f32) / speed_multiplier).ceil().max(1.0) as u32
}

/// Normalized growth progress in `[0.0, 1.0]`.
pub fn growth_progress(elapsed_ticks: u32, base_grow_time: u32, speed_multiplier: f32) -> f32 {
    let required = effective_grow_ticks(base_grow_time, speed_multiplier);
    if required == u32::MAX {
        return 0.0;
    }
    (elapsed_ticks as f32 / required as f32).clamp(0.0, 1.0)
}

/// Whether a tree crop has reached maturity and is ready to harvest.
pub fn is_ready(elapsed_ticks: u32, base_grow_time: u32, speed_multiplier: f32) -> bool {
    elapsed_ticks >= effective_grow_ticks(base_grow_time, speed_multiplier)
}

/// Deterministic SplitMix64 PRNG (zero external crates, identical across platforms).
#[derive(Clone, Debug)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Uniform float in `[0.0, 1.0)`.
    pub fn next_f64(&mut self) -> f64 {
        let top53 = self.next_u64() >> 11;
        (top53 as f64) * (1.0 / ((1u64 << 53) as f64))
    }

    /// Uniform integer in `[min, max]` inclusive.
    pub fn next_range_u32(&mut self, min: u32, max: u32) -> u32 {
        if min >= max {
            return min;
        }
        let span = u64::from(max - min) + 1;
        min + (self.next_u64() % span) as u32
    }
}

fn eval_entry(entry: &DropEntry, tool: ToolContext, rng: &mut SplitMix64) -> Option<DroppedItem> {
    if !entry.tool.satisfied_by(tool) {
        return None;
    }
    if entry.chance < 1.0 && rng.next_f64() >= entry.chance {
        return None;
    }
    let count = rng.next_range_u32(entry.min_count, entry.max_count);
    if count == 0 {
        None
    } else {
        Some(DroppedItem { item: entry.item, count })
    }
}

/// Deterministically roll one harvest of `recipe` using `tool` and `seed`.
pub fn roll_tree_drops(recipe: &TreeRecipe, tool: ToolContext, seed: u64) -> Vec<DroppedItem> {
    let mut rng = SplitMix64::new(seed);
    let mut drops = Vec::new();
    for pool in recipe.pools {
        match *pool {
            DropPool::Single(entries) => {
                if let Some(entry) = entries.first()
                    && let Some(drop) = eval_entry(entry, tool, &mut rng)
                {
                    drops.push(drop);
                }
            }
            DropPool::Alternatives(children) => {
                for entry in children {
                    if let Some(drop) = eval_entry(entry, tool, &mut rng) {
                        drops.push(drop);
                        break;
                    }
                }
            }
            DropPool::Weighted(entries) => {
                let total_weight: u64 = entries.iter().map(|e| u64::from(e.weight.max(1))).sum();
                if total_weight == 0 {
                    continue;
                }
                let mut pick = rng.next_u64() % total_weight;
                let mut chosen = &entries[0];
                for entry in entries {
                    let w = u64::from(entry.weight.max(1));
                    if pick < w {
                        chosen = entry;
                        break;
                    }
                    pick -= w;
                }
                if let Some(drop) = eval_entry(chosen, tool, &mut rng) {
                    drops.push(drop);
                }
            }
        }
    }
    drops
}

/// Format a concise status summary line for `/botanytrees status`.
pub fn format_status_line(stats: &CatalogStats) -> String {
    format!(
        "BotanyTrees: {} recipes across {} namespaces ({} active, {} custom soils, {} render opts)",
        stats.total_recipes,
        stats.namespaces,
        stats.active_recipes,
        stats.custom_soil_recipes,
        stats.render_option_recipes,
    )
}

/// Format detailed info for `/botanytrees info <tree>`.
pub fn format_tree_info(recipe: &TreeRecipe, active: bool) -> String {
    let state = if active { "active" } else { "inactive (block missing)" };
    let soil = soil_tag(recipe);
    let mut out = format!(
        "{} [{}]: block={}, grow_time={} ticks, soil={}, loot_table={}",
        recipe.id, state, recipe.block, recipe.grow_time, soil, recipe.loot_table,
    );
    if let Some(rot) = recipe.render.rotation {
        out.push_str(&format!(", rotation={rot}"));
    }
    if let Some([x, y, z]) = recipe.render.offset {
        out.push_str(&format!(", offset=[{x}, {y}, {z}]"));
    }
    out
}

/// Format rolled drops for `/botanytrees roll <tree> [tool]`.
pub fn format_drops(recipe: &TreeRecipe, tool: ToolContext, drops: &[DroppedItem]) -> String {
    if drops.is_empty() {
        return format!("{} ({}): no drops", recipe.id, tool.label());
    }
    let items: Vec<String> = drops.iter().map(|d| format!("{}x {}", d.count, d.item)).collect();
    format!("{} ({}): {}", recipe.id, tool.label(), items.join(", "))
}

/// Format a compact namespace listing for `/botanytrees list <namespace>`.
pub fn format_namespace_list(namespace: &str, recipes: &[&TreeRecipe]) -> String {
    if recipes.is_empty() {
        return format!("BotanyTrees: no recipes for namespace '{namespace}'");
    }
    let names: Vec<&str> = recipes
        .iter()
        .map(|r| r.id.split_once('/').map_or(r.id, |(_, name)| name))
        .collect();
    format!("BotanyTrees [{}] ({}): {}", namespace, recipes.len(), names.join(", "))
}
