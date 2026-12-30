//! Pure domain rules for Polymorph (zero Horizon types; unit-tested in `tests/logic`).
//!
//! Mirrors upstream Polymorph 1.1.0+1.21.1 behavior:
//! - Deterministic `RecipePair` sorting (non-`minecraft` namespaces first, then item id,
//!   count ascending, and canonical component string) and deduplication.
//! - LRU `RecipeCache` with capacity 10 and generation/epoch invalidation.
//! - Per-player transient crafting/smithing selections and persistent block-entity selections
//!   (furnace, blast furnace, smoker, campfire, soul campfire, crafter).
//! - Recipe conflict scanner matching `PolymorphCommands.scanRecipes` / `RecipeWrapper` /
//!   `CraftingRecipeWrapper` / `SmithingRecipeWrapper` / `IngredientWrapper`.
//! - Bounds-checked binary wire encoding for client/server selection & sync payloads.
//! - Pixel-exact widget layout & hit-testing matching `AbstractRecipesWidget` and
//!   `SelectionWidget`.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "polymorph";

/// Default LRU recipe cache capacity (matches upstream `AbstractRecipeData`: 10).
pub const DEFAULT_CACHE_CAPACITY: usize = 10;

/// Exact widget offsets from upstream `AbstractRecipesWidget`.
pub const BUTTON_X_OFFSET: i32 = 0;
pub const BUTTON_Y_OFFSET: i32 = -22;
pub const WIDGET_X_OFFSET: i32 = -4;
pub const WIDGET_Y_OFFSET: i32 = -26;

/// Exact sprite dimensions from upstream `assets/polymorph/textures/gui/sprites/*.png`.
pub const SELECTOR_SIZE: i32 = 16;
pub const OUTPUT_SIZE: i32 = 25;
pub const ITEM_ICON_SIZE: i32 = 16;

/// Maximum entries allowed in a single network payload list (defensive bound).
pub const MAX_PAYLOAD_RECIPES: usize = 256;
/// Maximum string length accepted from untrusted network payloads.
pub const MAX_PAYLOAD_STRING: usize = 256;

/// Play custom-payload channel IDs.
pub const PAYLOAD_SELECT_PLAYER: &str = "polymorph:select_player";
pub const PAYLOAD_SELECT_BLOCK: &str = "polymorph:select_block";
pub const PAYLOAD_SYNC_RECIPES: &str = "polymorph:sync_recipes";
pub const PAYLOAD_HIGHLIGHT: &str = "polymorph:highlight_recipe";
/// Schema version for negotiated optional payloads.
pub const PAYLOAD_VERSION: &str = "1";

/// Supported Horizon command usages registered under `/polymorph`.
pub const COMMAND_USAGES: &[(&str, u8)] = &[
    ("polymorph conflicts", 2),
    ("polymorph list", 0),
    ("polymorph select <recipe:id>", 0),
    ("polymorph clear", 0),
    ("polymorph status", 0),
    ("polymorph block select <pos:block_pos> <recipe:id>", 2),
    ("polymorph block clear <pos:block_pos>", 2),
];

/// Validate a Horizon resource identifier string (lowercase ASCII, digits, `_`, `-`, `.`, `:`, `/`).
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_PAYLOAD_STRING
        && id.bytes().all(|b| {
            b.is_ascii_lowercase()
                || b.is_ascii_digit()
                || matches!(b, b'_' | b'-' | b'.' | b':' | b'/')
        })
}

/// Split a resource id into `(namespace, path)`. Bare ids default to `"minecraft"`.
pub fn split_id(id: &str) -> (&str, &str) {
    match id.split_once(':') {
        Some((ns, path)) => (ns, path),
        None => ("minecraft", id),
    }
}

/// Canonical stack snapshot used for grid signatures, deduplication, and overlay rendering.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StackKey {
    /// Namespaced item id, e.g. `"minecraft:oak_planks"`.
    pub item: String,
    /// Stack count (1..=99).
    pub count: u32,
    /// Canonical deterministic component summary (empty string when default).
    pub components: String,
}

impl StackKey {
    /// Create a new stack key.
    pub fn new(item: impl Into<String>, count: u32, components: impl Into<String>) -> Self {
        Self {
            item: item.into(),
            count,
            components: components.into(),
        }
    }

    /// Create a simple stack key without custom components.
    pub fn simple(item: impl Into<String>, count: u32) -> Self {
        Self::new(item, count, "")
    }
}

/// Deterministic `(recipe_id, output_stack)` pair matching upstream `RecipePair`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecipePair {
    /// Full recipe identifier, e.g. `"minecraft:oak_planks"`.
    pub recipe_id: String,
    /// Produced output stack summary.
    pub output: StackKey,
}

impl RecipePair {
    /// Construct a new recipe pair.
    pub fn new(recipe_id: impl Into<String>, output: StackKey) -> Self {
        Self {
            recipe_id: recipe_id.into(),
            output,
        }
    }

    /// Upstream `RecipePair.compareTo` ordering:
    /// - If output item ids differ: non-`minecraft` recipe namespaces sort BEFORE `minecraft`,
    ///   otherwise compare output item id lexicographically.
    /// - If output item ids are equal: compare count ascending, then canonical components string.
    pub fn cmp_upstream(&self, other: &Self) -> Ordering {
        let item_cmp = self.output.item.cmp(&other.output.item);
        if item_cmp == Ordering::Equal {
            let count_cmp = self.output.count.cmp(&other.output.count);
            if count_cmp != Ordering::Equal {
                return count_cmp;
            }
            return self.output.components.cmp(&other.output.components);
        }
        let self_mc = split_id(&self.recipe_id).0 == "minecraft";
        let other_mc = split_id(&other.recipe_id).0 == "minecraft";
        match (self_mc, other_mc) {
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            _ => item_cmp,
        }
    }
}

/// Sort recipe pairs using upstream `RecipePair.compareTo` and deduplicate identical outputs
/// (keeping the first recipe id in deterministic order).
pub fn sort_and_dedup_pairs(mut pairs: Vec<RecipePair>) -> Vec<RecipePair> {
    pairs.sort_by(|a, b| {
        a.cmp_upstream(b)
            .then_with(|| a.recipe_id.cmp(&b.recipe_id))
    });
    pairs.dedup_by(|later, earlier| earlier.cmp_upstream(later) == Ordering::Equal);
    pairs
}

/// Build a canonical, deterministic signature string for a crafting grid.
///
/// The signature ignores stack counts so that crafting multiple times with the same recipe
/// keeps the player's selection until the item types or positions change (matching Polymorph).
pub fn grid_signature(width: u32, slots: &[Option<StackKey>]) -> String {
    let mut out = String::new();
    out.push('G');
    out.push_str(&width.to_string());
    out.push(';');
    for (idx, cell) in slots.iter().enumerate() {
        if idx > 0 {
            out.push('|');
        }
        if let Some(stack) = cell {
            out.push_str(&stack.item);
            if !stack.components.is_empty() {
                out.push('{');
                out.push_str(&stack.components);
                out.push('}');
            }
        } else {
            out.push('_');
        }
    }
    out
}

/// Build a deterministic signature string for a smithing table's 3 slots.
pub fn smithing_signature(
    template: Option<&StackKey>,
    base: Option<&StackKey>,
    addition: Option<&StackKey>,
) -> String {
    let mut out = String::from("S;");
    for (idx, s) in [template, base, addition].iter().enumerate() {
        if idx > 0 {
            out.push('|');
        }
        if let Some(st) = s {
            out.push_str(&st.item);
            if !st.components.is_empty() {
                out.push('{');
                out.push_str(&st.components);
                out.push('}');
            }
        } else {
            out.push('_');
        }
    }
    out
}

/// Build a deterministic signature string for a matching recipe ID set.
pub fn recipe_set_signature(recipes: &[String]) -> String {
    let mut sorted: Vec<&str> = recipes.iter().map(String::as_str).collect();
    sorted.sort_unstable();
    sorted.dedup();
    let mut out = String::from("R;");
    for (i, id) in sorted.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(id);
    }
    out
}

/// Fixed-capacity move-to-front LRU recipe cache with generation invalidation.
///
/// Mirrors upstream `com.illusivesoulworks.polymorph.common.capability.RecipeCache`.
#[derive(Clone, Debug)]
pub struct RecipeCache<K, V> {
    capacity: usize,
    generation: u64,
    entries: Vec<(K, V)>,
}

impl<K: PartialEq, V: Clone> RecipeCache<K, V> {
    /// Construct a cache with the given capacity (minimum 1).
    pub fn new(capacity: usize, generation: u64) -> Self {
        let cap = capacity.max(1);
        Self {
            capacity: cap,
            generation,
            entries: Vec::with_capacity(cap),
        }
    }

    /// Maximum number of entries retained.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Current entry count.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the cache is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Current recipe-manager generation/epoch.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Clear all cached entries and advance to `new_generation` if it differs.
    pub fn validate_generation(&mut self, new_generation: u64) -> bool {
        if self.generation != new_generation {
            self.entries.clear();
            self.generation = new_generation;
            true
        } else {
            false
        }
    }

    /// Look up `key`; on hit, promotes the entry to index 0 and returns a clone.
    pub fn get(&mut self, key: &K) -> Option<V> {
        let idx = self.entries.iter().position(|(k, _)| k == key)?;
        if idx > 0 {
            let entry = self.entries.remove(idx);
            self.entries.insert(0, entry);
        }
        Some(self.entries[0].1.clone())
    }

    /// Insert `(key, value)` at the front, replacing any existing entry or evicting the tail.
    pub fn insert(&mut self, key: K, value: V) {
        if let Some(idx) = self.entries.iter().position(|(k, _)| k == &key) {
            self.entries.remove(idx);
        } else if self.entries.len() >= self.capacity {
            self.entries.pop();
        }
        self.entries.insert(0, (key, value));
    }

    /// Remove all cached entries.
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

/// Dimension + block coordinate key for persistent block-entity selections.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlockKey {
    /// Dimension identifier, e.g. `"minecraft:overworld"`.
    pub dimension: String,
    /// Block coordinates `[x, y, z]`.
    pub pos: [i32; 3],
}

impl BlockKey {
    /// Create a block key.
    pub fn new(dimension: impl Into<String>, pos: [i32; 3]) -> Self {
        Self {
            dimension: dimension.into(),
            pos,
        }
    }
}

/// Active conflict context remembered per player so `/polymorph list`, `/polymorph select`,
/// and client sync know what the player is currently viewing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActiveConflict {
    /// Grid or smithing signature string.
    pub signature: String,
    /// Sorted matching recipe IDs.
    pub recipes: Vec<String>,
    /// Output stacks aligned with `recipes` (if known).
    pub outputs: Vec<StackKey>,
    /// Currently selected recipe id.
    pub selected: Option<String>,
}

/// All runtime selection state for Polymorph (pure data; zero Horizon types).
#[derive(Clone, Debug, Default)]
pub struct SelectionStore {
    /// Per-player selections keyed by `(player_uuid, signature) -> recipe_id`.
    pub player_choices: BTreeMap<u128, BTreeMap<String, String>>,
    /// Per-player last chosen recipe id (fallback across transient refreshes).
    pub player_last_choice: BTreeMap<u128, String>,
    /// Per-player latest active conflict list (for `/polymorph list` and client sync).
    pub player_active: BTreeMap<u128, ActiveConflict>,
    /// Persistent block-entity selections keyed by `(dimension, [x, y, z]) -> recipe_id`.
    pub block_choices: BTreeMap<BlockKey, String>,
    /// Whether `block_choices` has unsaved modifications.
    pub block_choices_dirty: bool,
}

impl SelectionStore {
    /// Create an empty store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a player's choice for a given grid/smithing signature.
    pub fn set_player_choice(
        &mut self,
        player: u128,
        signature: impl Into<String>,
        recipe_id: impl Into<String>,
    ) {
        let sig = signature.into();
        let id = recipe_id.into();
        self.player_choices
            .entry(player)
            .or_default()
            .insert(sig, id.clone());
        self.player_last_choice.insert(player, id.clone());
        if let Some(active) = self.player_active.get_mut(&player) {
            if active.recipes.iter().any(|r| r == &id) {
                active.selected = Some(id);
            }
        }
    }

    /// Get a player's stored choice for a signature.
    pub fn get_player_choice(&self, player: u128, signature: &str) -> Option<&str> {
        self.player_choices
            .get(&player)
            .and_then(|m| m.get(signature))
            .map(String::as_str)
    }

    /// Record a persistent choice for a block entity (furnace, smoker, blast furnace, campfire, crafter).
    pub fn set_block_choice(&mut self, key: BlockKey, recipe_id: impl Into<String>) {
        let id = recipe_id.into();
        if self.block_choices.get(&key).map(String::as_str) != Some(id.as_str()) {
            self.block_choices.insert(key, id);
            self.block_choices_dirty = true;
        }
    }

    /// Clear a persistent block-entity choice. Returns `true` if one existed.
    pub fn clear_block_choice(&mut self, key: &BlockKey) -> bool {
        let removed = self.block_choices.remove(key).is_some();
        if removed {
            self.block_choices_dirty = true;
        }
        removed
    }

    /// Get a persistent choice for a block entity.
    pub fn get_block_choice(&self, key: &BlockKey) -> Option<&str> {
        self.block_choices.get(key).map(String::as_str)
    }

    /// Clear all transient selections for a player (called on logout or `/polymorph clear`).
    pub fn clear_player(&mut self, player: u128) -> usize {
        let count = self
            .player_choices
            .remove(&player)
            .map(|m| m.len())
            .unwrap_or(0);
        self.player_last_choice.remove(&player);
        self.player_active.remove(&player);
        count
    }

    /// Record the latest conflict context observed for a player.
    pub fn set_player_active(&mut self, player: u128, conflict: ActiveConflict) {
        self.player_active.insert(player, conflict);
    }

    /// Resolve which recipe index should be chosen for a crafting lookup.
    ///
    /// Priority (matching upstream `CrafterRecipeData` + `PlayerRecipeData`):
    /// 1. If `crafter` has a persistent block choice present in `recipes`, return its index
    ///    (persistent block entities own their selection across players and redstone pulses).
    /// 2. Else if `player` has a stored choice matching `grid_sig` (or `set_sig`) that is present
    ///    in `recipes`, return its index.
    /// 3. Else if `player` has a `last_choice` present in `recipes`, return its index.
    /// 4. Else return `0` (vanilla's first match).
    pub fn resolve_crafting_choice(
        &self,
        player: Option<u128>,
        crafter: Option<&BlockKey>,
        grid_sig: &str,
        recipes: &[String],
    ) -> usize {
        if recipes.len() <= 1 {
            return 0;
        }
        if let Some(ckey) = crafter {
            if let Some(chosen) = self.block_choices.get(ckey) {
                if let Some(idx) = recipes.iter().position(|r| r == chosen) {
                    return idx;
                }
            }
        }
        let set_sig = recipe_set_signature(recipes);
        if let Some(pid) = player {
            if let Some(map) = self.player_choices.get(&pid) {
                if let Some(chosen) = map.get(grid_sig).or_else(|| map.get(&set_sig)) {
                    if let Some(idx) = recipes.iter().position(|r| r == chosen) {
                        return idx;
                    }
                }
            }
        }
        if let Some(pid) = player {
            if let Some(last) = self.player_last_choice.get(&pid) {
                if let Some(idx) = recipes.iter().position(|r| r == last) {
                    return idx;
                }
            }
        }
        0
    }

    /// Total number of per-player stored recipe selections across all players.
    pub fn total_player_selections(&self) -> usize {
        self.player_choices.values().map(BTreeMap::len).sum()
    }

    /// Encode persistent block choices deterministically as UTF-8 text:
    /// `<dimension>\t<x>\t<y>\t<z>\t<recipe_id>\n`.
    pub fn encode_block_choices(&self) -> Vec<u8> {
        let mut out = String::new();
        for (key, recipe_id) in &self.block_choices {
            out.push_str(&key.dimension);
            out.push('\t');
            out.push_str(&key.pos[0].to_string());
            out.push('\t');
            out.push_str(&key.pos[1].to_string());
            out.push('\t');
            out.push_str(&key.pos[2].to_string());
            out.push('\t');
            out.push_str(recipe_id);
            out.push('\n');
        }
        out.into_bytes()
    }

    /// Decode persistent block choices from UTF-8 text written by `encode_block_choices`.
    /// Malformed lines are safely skipped.
    pub fn decode_block_choices(&mut self, bytes: &[u8]) -> usize {
        let Ok(text) = std::str::from_utf8(bytes) else {
            return 0;
        };
        let mut loaded = 0usize;
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let mut parts = trimmed.split('\t');
            let (Some(dim), Some(xs), Some(ys), Some(zs), Some(recipe)) = (
                parts.next(),
                parts.next(),
                parts.next(),
                parts.next(),
                parts.next(),
            ) else {
                continue;
            };
            if parts.next().is_some() || !is_valid_id(dim) || !is_valid_id(recipe) {
                continue;
            }
            let (Ok(x), Ok(y), Ok(z)) = (xs.parse::<i32>(), ys.parse::<i32>(), zs.parse::<i32>())
            else {
                continue;
            };
            self.block_choices
                .insert(BlockKey::new(dim, [x, y, z]), recipe.to_string());
            loaded += 1;
        }
        self.block_choices_dirty = false;
        loaded
    }
}

/// Recipe category scanned by `/polymorph conflicts` (matches upstream `PolymorphCommands`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RecipeCategory {
    Crafting,
    Smelting,
    Blasting,
    Smoking,
    Smithing,
}

impl RecipeCategory {
    /// Registry type id string.
    pub fn id(self) -> &'static str {
        match self {
            Self::Crafting => "minecraft:crafting",
            Self::Smelting => "minecraft:smelting",
            Self::Blasting => "minecraft:blasting",
            Self::Smoking => "minecraft:smoking",
            Self::Smithing => "minecraft:smithing",
        }
    }

    /// All categories scanned by upstream Polymorph, in exact order.
    pub const ALL: [RecipeCategory; 5] = [
        Self::Crafting,
        Self::Smelting,
        Self::Blasting,
        Self::Smoking,
        Self::Smithing,
    ];
}

/// Abstracted ingredient for pure-Rust conflict scanning (mirrors `IngredientWrapper`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IngredientSpec {
    /// Resolved item ids that satisfy this ingredient. Empty means `Ingredient.EMPTY`.
    pub items: BTreeSet<String>,
}

impl IngredientSpec {
    /// Empty ingredient slot.
    pub fn empty() -> Self {
        Self {
            items: BTreeSet::new(),
        }
    }

    /// Ingredient accepting the given item ids.
    pub fn of<I, S>(items: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self {
            items: items.into_iter().map(Into::into).collect(),
        }
    }

    /// Returns `true` if `self` and `other` can match the same stack
    /// (mirrors `IngredientWrapper.matches`).
    pub fn overlaps(&self, other: &Self) -> bool {
        if self.items.is_empty() && other.items.is_empty() {
            return true;
        }
        if self.items.is_empty() || other.items.is_empty() {
            return false;
        }
        self.items.intersection(&other.items).next().is_some()
    }
}

/// Normalized recipe description for conflict detection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecipeSpec {
    /// Full recipe id.
    pub id: String,
    /// Category (`crafting`, `smelting`, `blasting`, `smoking`, `smithing`).
    pub category: RecipeCategory,
    /// Whether this is a special/dynamic recipe (`CustomRecipe`), skipped in conflict grouping.
    pub special: bool,
    /// Whether this crafting recipe is shaped (with `width` and `height` set).
    pub shaped: bool,
    /// Grid width for shaped recipes.
    pub width: u32,
    /// Grid height for shaped recipes.
    pub height: u32,
    /// Slot ingredients in row-major order.
    pub ingredients: Vec<IngredientSpec>,
    /// Smithing slots `(template, base, addition)` when `category == Smithing`.
    pub smithing: Option<[IngredientSpec; 3]>,
}

impl RecipeSpec {
    /// Construct a shapeless or single-input recipe.
    pub fn shapeless(
        id: impl Into<String>,
        category: RecipeCategory,
        ingredients: Vec<IngredientSpec>,
    ) -> Self {
        Self {
            id: id.into(),
            category,
            special: false,
            shaped: false,
            width: 0,
            height: 0,
            ingredients,
            smithing: None,
        }
    }

    /// Construct a shaped crafting recipe.
    pub fn shaped(
        id: impl Into<String>,
        width: u32,
        height: u32,
        ingredients: Vec<IngredientSpec>,
    ) -> Self {
        Self {
            id: id.into(),
            category: RecipeCategory::Crafting,
            special: false,
            shaped: true,
            width,
            height,
            ingredients,
            smithing: None,
        }
    }

    /// Construct a smithing recipe.
    pub fn smithing(
        id: impl Into<String>,
        template: IngredientSpec,
        base: IngredientSpec,
        addition: IngredientSpec,
    ) -> Self {
        Self {
            id: id.into(),
            category: RecipeCategory::Smithing,
            special: false,
            shaped: false,
            width: 0,
            height: 0,
            ingredients: Vec::new(),
            smithing: Some([template, base, addition]),
        }
    }

    /// Construct a special/custom recipe entry.
    pub fn special(id: impl Into<String>, category: RecipeCategory) -> Self {
        Self {
            id: id.into(),
            category,
            special: true,
            shaped: false,
            width: 0,
            height: 0,
            ingredients: Vec::new(),
            smithing: None,
        }
    }

    /// Check whether `self` conflicts with `other` (mirrors `RecipeWrapper.conflicts`,
    /// `CraftingRecipeWrapper.conflicts`, and `SmithingRecipeWrapper.conflicts`).
    pub fn conflicts_with(&self, other: &Self) -> bool {
        if self.category != other.category {
            return false;
        }
        if self.id == other.id {
            return true;
        }
        if self.category == RecipeCategory::Smithing {
            let (Some(a), Some(b)) = (&self.smithing, &other.smithing) else {
                return false;
            };
            return a[0].overlaps(&b[0]) && a[1].overlaps(&b[1]) && a[2].overlaps(&b[2]);
        }
        if self.ingredients.len() != other.ingredients.len() {
            return false;
        }
        if self.shaped && other.shaped && (self.width != other.width || self.height != other.height)
        {
            return false;
        }
        self.ingredients
            .iter()
            .zip(other.ingredients.iter())
            .all(|(a, b)| a.overlaps(b))
    }
}

/// Per-category conflict scan results.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CategoryConflictReport {
    /// Scanned recipe category.
    pub category: RecipeCategory,
    /// Conflict groups (each group contains >= 2 sorted recipe ids).
    pub groups: Vec<BTreeSet<String>>,
    /// Sorted skipped special/custom recipe ids.
    pub skipped_special: BTreeSet<String>,
}

/// Complete conflict scan report across all 5 upstream categories.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConflictReport {
    /// Per-category results in upstream order.
    pub categories: Vec<CategoryConflictReport>,
}

impl ConflictReport {
    /// Total number of conflict groups found across all categories.
    pub fn total_conflicts(&self) -> usize {
        self.categories.iter().map(|c| c.groups.len()).sum()
    }
}

/// Scan recipes for conflicts matching upstream `PolymorphCommands.scanRecipes`.
pub fn scan_all_conflicts(recipes: &[RecipeSpec]) -> ConflictReport {
    let mut categories = Vec::with_capacity(RecipeCategory::ALL.len());
    for category in RecipeCategory::ALL {
        let cat_recipes: Vec<&RecipeSpec> =
            recipes.iter().filter(|r| r.category == category).collect();
        let mut scanned: BTreeSet<&str> = BTreeSet::new();
        let mut skipped_special: BTreeSet<String> = BTreeSet::new();
        let mut groups: Vec<BTreeSet<String>> = Vec::new();

        for r in &cat_recipes {
            if scanned.contains(r.id.as_str()) {
                continue;
            }
            scanned.insert(r.id.as_str());
            if r.special {
                skipped_special.insert(r.id.clone());
                continue;
            }
            let mut group = BTreeSet::new();
            for other in &cat_recipes {
                if scanned.contains(other.id.as_str()) || other.special {
                    continue;
                }
                if other.conflicts_with(r) {
                    group.insert(r.id.clone());
                    group.insert(other.id.clone());
                    scanned.insert(other.id.as_str());
                }
            }
            if !group.is_empty() {
                groups.push(group);
            }
        }
        categories.push(CategoryConflictReport {
            category,
            groups,
            skipped_special,
        });
    }
    ConflictReport { categories }
}

/// Format a `ConflictReport` using upstream Polymorph's `logs/conflicts.log` layout.
pub fn format_conflict_report(report: &ConflictReport) -> String {
    let mut lines = Vec::new();
    for cat in &report.categories {
        lines.push("===================================================================".into());
        lines.push(format!(
            "{} conflicts: {}",
            cat.category.id(),
            cat.groups.len()
        ));
        lines.push("===================================================================".into());
        lines.push(String::new());
        for (idx, group) in cat.groups.iter().enumerate() {
            let joined = group.iter().cloned().collect::<Vec<_>>().join(", ");
            lines.push(format!("{}: {}", idx + 1, joined));
            lines.push(String::new());
        }
        if !cat.skipped_special.is_empty() {
            lines.push("Skipped special recipes:".into());
            for id in &cat.skipped_special {
                lines.push(id.clone());
            }
            lines.push(String::new());
        }
    }
    lines.join("\n")
}

/// Supported vanilla container menu types for the Polymorph GUI selector widget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuKind {
    Inventory,
    CraftingTable,
    Crafter,
    Furnace,
    BlastFurnace,
    Smoker,
    Smithing,
}

impl MenuKind {
    /// Identify a supported menu from Horizon's `ScreenView::id` and `ScreenView::menu`.
    pub fn from_screen(screen_id: &str, menu: Option<&str>) -> Option<Self> {
        match menu {
            Some("minecraft:crafting") => Some(Self::CraftingTable),
            Some("minecraft:crafter_3x3") => Some(Self::Crafter),
            Some("minecraft:furnace") => Some(Self::Furnace),
            Some("minecraft:blast_furnace") => Some(Self::BlastFurnace),
            Some("minecraft:smoker") => Some(Self::Smoker),
            Some("minecraft:smithing") => Some(Self::Smithing),
            Some(_) => None,
            None if screen_id == "inventory" => Some(Self::Inventory),
            None => None,
        }
    }

    /// Whether this menu stores its selection persistently on the block entity.
    pub fn is_persistent(self) -> bool {
        matches!(
            self,
            Self::Crafter | Self::Furnace | Self::BlastFurnace | Self::Smoker
        )
    }

    /// The block id corresponding to a persistent menu.
    pub fn block_id(self) -> Option<&'static str> {
        match self {
            Self::Crafter => Some("minecraft:crafter"),
            Self::Furnace => Some("minecraft:furnace"),
            Self::BlastFurnace => Some("minecraft:blast_furnace"),
            Self::Smoker => Some("minecraft:smoker"),
            _ => None,
        }
    }

    /// The recipe type id matching this menu.
    pub fn recipe_type(self) -> &'static str {
        match self {
            Self::Inventory | Self::CraftingTable | Self::Crafter => "minecraft:crafting",
            Self::Furnace => "minecraft:smelting",
            Self::BlastFurnace => "minecraft:blasting",
            Self::Smoker => "minecraft:smoking",
            Self::Smithing => "minecraft:smithing",
        }
    }
}

/// Computed GUI geometry for Polymorph's selector button and output popup.
#[derive(Clone, Debug, PartialEq)]
pub struct WidgetLayout {
    /// Selector button rect `[x, y, w, h]`.
    pub selector_rect: [f32; 4],
    /// Popup output button rects `[x, y, w, h]` aligned with the sorted recipe list.
    pub output_rects: Vec<[f32; 4]>,
}

impl WidgetLayout {
    /// Compute selector button and popup output button positions relative to the menu's
    /// output slot top-left `(result_x, result_y)`, matching upstream Polymorph offsets.
    pub fn compute(result_x: f32, result_y: f32, option_count: usize, screen_w: f32) -> Self {
        let sel_x = result_x + BUTTON_X_OFFSET as f32;
        let sel_y = result_y + BUTTON_Y_OFFSET as f32;
        let selector_rect = [sel_x, sel_y, SELECTOR_SIZE as f32, SELECTOR_SIZE as f32];

        let mut output_rects = Vec::with_capacity(option_count);
        if option_count > 0 {
            let total_w = option_count as f32 * OUTPUT_SIZE as f32;
            let raw_start_x = result_x + WIDGET_X_OFFSET as f32 - ((total_w - OUTPUT_SIZE as f32) * 0.5).floor();
            let max_x = (screen_w - total_w - 2.0).max(2.0);
            let start_x = raw_start_x.clamp(2.0, max_x);
            let start_y = (result_y + WIDGET_Y_OFFSET as f32 - OUTPUT_SIZE as f32).max(2.0);
            for i in 0..option_count {
                output_rects.push([
                    start_x + i as f32 * OUTPUT_SIZE as f32,
                    start_y,
                    OUTPUT_SIZE as f32,
                    OUTPUT_SIZE as f32,
                ]);
            }
        }
        Self {
            selector_rect,
            output_rects,
        }
    }

    /// True when `(mx, my)` lies inside `rect` `[x, y, w, h]`.
    pub fn point_in_rect(mx: f32, my: f32, rect: [f32; 4]) -> bool {
        mx >= rect[0] && mx < rect[0] + rect[2] && my >= rect[1] && my < rect[1] + rect[3]
    }

    /// Hit-test the selector toggle button.
    pub fn hit_selector(&self, mx: f32, my: f32) -> bool {
        Self::point_in_rect(mx, my, self.selector_rect)
    }

    /// Hit-test the popup output buttons, returning the clicked index.
    pub fn hit_output(&self, mx: f32, my: f32) -> Option<usize> {
        self.output_rects
            .iter()
            .position(|&r| Self::point_in_rect(mx, my, r))
    }
}

/// Serverbound player selection packet (`polymorph:select_player`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectPlayerPayload {
    pub recipe_id: String,
    pub signature: String,
}

/// Serverbound persistent block-entity selection packet (`polymorph:select_block`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectBlockPayload {
    pub dimension: String,
    pub pos: [i32; 3],
    pub recipe_id: String,
}

/// Clientbound recipes list sync packet (`polymorph:sync_recipes`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyncRecipesPayload {
    pub recipes: Vec<RecipePair>,
    pub selected: Option<String>,
    pub signature: String,
}

/// Clientbound highlight update packet (`polymorph:highlight_recipe`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HighlightPayload {
    pub recipe_id: String,
}

fn write_str(out: &mut Vec<u8>, s: &str) -> Result<(), &'static str> {
    if s.len() > MAX_PAYLOAD_STRING * 4 {
        return Err("string exceeds payload limit");
    }
    let len = u16::try_from(s.len()).map_err(|_| "string length overflow")?;
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(s.as_bytes());
    Ok(())
}

fn read_str<'a>(data: &'a [u8], cursor: &mut usize) -> Result<String, &'static str> {
    if *cursor + 2 > data.len() {
        return Err("truncated string length");
    }
    let len = u16::from_le_bytes([data[*cursor], data[*cursor + 1]]) as usize;
    *cursor += 2;
    if len > MAX_PAYLOAD_STRING * 4 || *cursor + len > data.len() {
        return Err("invalid or truncated string");
    }
    let s = std::str::from_utf8(&data[*cursor..*cursor + len])
        .map_err(|_| "invalid utf-8 in payload")?
        .to_string();
    *cursor += len;
    Ok(s)
}

fn read_u32(data: &[u8], cursor: &mut usize) -> Result<u32, &'static str> {
    if *cursor + 4 > data.len() {
        return Err("truncated u32");
    }
    let v = u32::from_le_bytes([
        data[*cursor],
        data[*cursor + 1],
        data[*cursor + 2],
        data[*cursor + 3],
    ]);
    *cursor += 4;
    Ok(v)
}

fn read_i32(data: &[u8], cursor: &mut usize) -> Result<i32, &'static str> {
    read_u32(data, cursor).map(|v| v as i32)
}

impl SelectPlayerPayload {
    pub fn encode(&self) -> Result<Vec<u8>, &'static str> {
        let mut out = Vec::new();
        write_str(&mut out, &self.recipe_id)?;
        write_str(&mut out, &self.signature)?;
        Ok(out)
    }

    pub fn decode(data: &[u8]) -> Result<Self, &'static str> {
        let mut c = 0;
        let recipe_id = read_str(data, &mut c)?;
        let signature = read_str(data, &mut c)?;
        if c != data.len() {
            return Err("trailing bytes in SelectPlayerPayload");
        }
        if !is_valid_id(&recipe_id) {
            return Err("invalid recipe id");
        }
        if signature.is_empty() {
            return Err("empty signature");
        }
        Ok(Self {
            recipe_id,
            signature,
        })
    }
}

impl SelectBlockPayload {
    pub fn encode(&self) -> Result<Vec<u8>, &'static str> {
        let mut out = Vec::new();
        write_str(&mut out, &self.dimension)?;
        for coord in self.pos {
            out.extend_from_slice(&coord.to_le_bytes());
        }
        write_str(&mut out, &self.recipe_id)?;
        Ok(out)
    }

    pub fn decode(data: &[u8]) -> Result<Self, &'static str> {
        let mut c = 0;
        let dimension = read_str(data, &mut c)?;
        let x = read_i32(data, &mut c)?;
        let y = read_i32(data, &mut c)?;
        let z = read_i32(data, &mut c)?;
        let recipe_id = read_str(data, &mut c)?;
        if c != data.len() {
            return Err("trailing bytes in SelectBlockPayload");
        }
        if !is_valid_id(&dimension) || !is_valid_id(&recipe_id) {
            return Err("invalid id in SelectBlockPayload");
        }
        Ok(Self {
            dimension,
            pos: [x, y, z],
            recipe_id,
        })
    }
}

impl SyncRecipesPayload {
    pub fn encode(&self) -> Result<Vec<u8>, &'static str> {
        if self.recipes.len() > MAX_PAYLOAD_RECIPES {
            return Err("too many recipes in sync payload");
        }
        let mut out = Vec::new();
        let count = u16::try_from(self.recipes.len()).map_err(|_| "recipe count overflow")?;
        out.extend_from_slice(&count.to_le_bytes());
        for pair in &self.recipes {
            write_str(&mut out, &pair.recipe_id)?;
            write_str(&mut out, &pair.output.item)?;
            out.extend_from_slice(&pair.output.count.to_le_bytes());
            write_str(&mut out, &pair.output.components)?;
        }
        match &self.selected {
            Some(sel) => {
                out.push(1);
                write_str(&mut out, sel)?;
            }
            None => out.push(0),
        }
        write_str(&mut out, &self.signature)?;
        Ok(out)
    }

    pub fn decode(data: &[u8]) -> Result<Self, &'static str> {
        let mut c = 0;
        if c + 2 > data.len() {
            return Err("truncated recipe count");
        }
        let count = u16::from_le_bytes([data[c], data[c + 1]]) as usize;
        c += 2;
        if count > MAX_PAYLOAD_RECIPES {
            return Err("recipe count exceeds bound");
        }
        let mut recipes = Vec::with_capacity(count);
        for _ in 0..count {
            let recipe_id = read_str(data, &mut c)?;
            let item = read_str(data, &mut c)?;
            let stack_count = read_u32(data, &mut c)?;
            let components = read_str(data, &mut c)?;
            recipes.push(RecipePair::new(
                recipe_id,
                StackKey::new(item, stack_count, components),
            ));
        }
        if c >= data.len() {
            return Err("truncated selected flag");
        }
        let has_sel = data[c];
        c += 1;
        let selected = match has_sel {
            0 => None,
            1 => Some(read_str(data, &mut c)?),
            _ => return Err("invalid selected flag"),
        };
        let signature = read_str(data, &mut c)?;
        if c != data.len() {
            return Err("trailing bytes in SyncRecipesPayload");
        }
        Ok(Self {
            recipes,
            selected,
            signature,
        })
    }
}

impl HighlightPayload {
    pub fn encode(&self) -> Result<Vec<u8>, &'static str> {
        let mut out = Vec::new();
        write_str(&mut out, &self.recipe_id)?;
        Ok(out)
    }

    pub fn decode(data: &[u8]) -> Result<Self, &'static str> {
        let mut c = 0;
        let recipe_id = read_str(data, &mut c)?;
        if c != data.len() {
            return Err("trailing bytes in HighlightPayload");
        }
        if !is_valid_id(&recipe_id) {
            return Err("invalid recipe id");
        }
        Ok(Self { recipe_id })
    }
}
