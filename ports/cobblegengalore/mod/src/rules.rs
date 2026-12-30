//! Pure domain rules for Cobblegen Galore (zero Horizon types; unit-tested in `tests/logic`).
//!
//! Matches Cobblegen Galore 1.21.1-0.2.9 behavior exactly:
//! - 7 generator tiers (modifiers 1, 2, 4, 8, 16, 32, 64)
//! - 23 built-in `cobblegengalore:blockgen` recipes (14 vanilla + 9 cross-mod)
//! - Bidirectional `(left, right)` / `(right, left)` matching on N/S then E/W axes
//! - Modifier specificity tie-breaking (non-air modifier beats wildcard modifier)
//! - Optional fluid/block consumption (`consumeLeft` / `consumeRight`)
//! - Internal single-slot buffer capped at max stack size (64)
//! - Right-click extraction into matching or empty main hand
//! - Configurable `tickRate` (default 20) and `113`-tick idle recheck interval

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "cobblegengalore";

/// Block entity type ID registered under the mod namespace.
pub const BLOCK_ENTITY_ID: &str = "cobblegengalore:blockgen";

/// Recipe type ID for block generator recipes.
pub const RECIPE_TYPE_ID: &str = "cobblegengalore:blockgen";

/// Default ticks between production cycles (`Config.tickRate` default).
pub const DEFAULT_TICK_RATE: u64 = 20;

/// Interval (in ticks) to re-check neighbors when no recipe is active (original: `gameTime % 113 == 0`).
pub const RECHECK_INTERVAL_TICKS: u64 = 113;

/// Default maximum stack size for the internal buffer.
pub const MAX_BUFFER_STACK: u32 = 64;

/// Maximum configurable tick rate allowed via `/cobblegen tickrate`.
pub const MAX_TICK_RATE: u64 = 12_000;

/// Horizontal axis checked for adjacent recipe blocks/fluids.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HorizontalAxis {
    NorthSouth,
    EastWest,
}

impl HorizontalAxis {
    /// Unit `[dx, dy, dz]` offsets for the two sides along this axis.
    pub const fn offsets(self) -> ([i32; 3], [i32; 3]) {
        match self {
            HorizontalAxis::NorthSouth => ([0, 0, -1], [0, 0, 1]),
            HorizontalAxis::EastWest => ([1, 0, 0], [-1, 0, 0]),
        }
    }

    /// Face names corresponding to `(side_a, side_b)` when viewed from the generator outward.
    pub const fn names(self) -> (&'static str, &'static str) {
        match self {
            HorizontalAxis::NorthSouth => ("north", "south"),
            HorizontalAxis::EastWest => ("east", "west"),
        }
    }
}

/// Static specification of one block generator tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockGenTier {
    /// Short registry name (`block_gen_stone`, ...).
    pub name: &'static str,
    /// Full namespaced ID (`cobblegengalore:block_gen_stone`, ...).
    pub id: &'static str,
    /// Output multiplier per cycle (`1`, `2`, `4`, `8`, `16`, `32`, `64`).
    pub modifier: u32,
    /// Display name for clean-room lang/info output.
    pub display_name: &'static str,
    /// Vanilla crafting ingredient for the outer ring (`R` in `RRR / G G / RRR`).
    pub ingredient: &'static str,
}

/// All 7 generator tiers in progression order.
pub const TIERS: [BlockGenTier; 7] = [
    BlockGenTier {
        name: "block_gen_stone",
        id: "cobblegengalore:block_gen_stone",
        modifier: 1,
        display_name: "Stone Block Generator",
        ingredient: "minecraft:smooth_stone",
    },
    BlockGenTier {
        name: "block_gen_copper",
        id: "cobblegengalore:block_gen_copper",
        modifier: 2,
        display_name: "Copper Block Generator",
        ingredient: "minecraft:copper_ingot",
    },
    BlockGenTier {
        name: "block_gen_iron",
        id: "cobblegengalore:block_gen_iron",
        modifier: 4,
        display_name: "Iron Block Generator",
        ingredient: "minecraft:iron_ingot",
    },
    BlockGenTier {
        name: "block_gen_gold",
        id: "cobblegengalore:block_gen_gold",
        modifier: 8,
        display_name: "Gold Block Generator",
        ingredient: "minecraft:gold_ingot",
    },
    BlockGenTier {
        name: "block_gen_emerald",
        id: "cobblegengalore:block_gen_emerald",
        modifier: 16,
        display_name: "Emerald Block Generator",
        ingredient: "minecraft:emerald",
    },
    BlockGenTier {
        name: "block_gen_diamond",
        id: "cobblegengalore:block_gen_diamond",
        modifier: 32,
        display_name: "Diamond Block Generator",
        ingredient: "minecraft:diamond",
    },
    BlockGenTier {
        name: "block_gen_netherite",
        id: "cobblegengalore:block_gen_netherite",
        modifier: 64,
        display_name: "Netherite Block Generator",
        ingredient: "minecraft:netherite_ingot",
    },
];

/// Look up a tier spec by full namespaced block ID.
pub fn tier_by_id(id: &str) -> Option<&'static BlockGenTier> {
    TIERS.iter().find(|t| t.id == id)
}

/// Look up the output modifier for a block ID (`1` if unknown, matching original fallback).
pub fn modifier_for_block(id: &str) -> u32 {
    tier_by_id(id).map_or(1, |t| t.modifier)
}

/// Validate a Horizon/Minecraft-style identifier string.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':' | b'/')
        })
}

/// One owned block generator recipe (supports both built-in and datapack JSON recipes).
#[derive(Debug, Clone, PartialEq)]
pub struct BlockGenRecipe {
    pub id: String,
    pub result_item: String,
    pub result_count: u32,
    /// Required block/fluid on one side (`None` = air/wildcard).
    pub left: Option<String>,
    /// Required block/fluid on the opposite side (`None` = air/wildcard).
    pub right: Option<String>,
    /// Required block beneath the generator (`None` = air/wildcard).
    pub modifier: Option<String>,
    /// Recipe speed multiplier (default `1.0`).
    pub speed: f32,
    pub consume_left: bool,
    pub consume_right: bool,
}

/// Normalize an air block identifier to `None`.
pub fn normalize_block_req(block: &str) -> Option<String> {
    let trimmed = block.trim();
    if trimmed.is_empty() || trimmed == "minecraft:air" || trimmed == "air" {
        None
    } else if trimmed.contains(':') {
        Some(trimmed.to_string())
    } else {
        Some(format!("minecraft:{trimmed}"))
    }
}

/// Normalize a fluid or flowing fluid block ID to its canonical source block ID.
pub fn normalize_fluid_block(block: &str) -> &str {
    match block {
        "minecraft:flowing_water" | "flowing_water" => "minecraft:water",
        "minecraft:flowing_lava" | "flowing_lava" => "minecraft:lava",
        other => other,
    }
}

impl BlockGenRecipe {
    /// Returns `true` if this recipe matches the given `(side_a, side_b, below)` block IDs.
    ///
    /// Matches either `(left == side_a && right == side_b)` or `(left == side_b && right == side_a)`.
    pub fn matches(&self, side_a: &str, side_b: &str, below: &str) -> bool {
        let a = normalize_fluid_block(side_a);
        let b = normalize_fluid_block(side_b);
        let m = normalize_fluid_block(below);

        let mod_ok = match self.modifier.as_deref() {
            None => true,
            Some(req) => m == req,
        };
        if !mod_ok {
            return false;
        }

        let matches_side = |req: Option<&str>, actual: &str| match req {
            None => true,
            Some(r) => actual == r,
        };

        (matches_side(self.left.as_deref(), a) && matches_side(self.right.as_deref(), b))
            || (matches_side(self.right.as_deref(), a) && matches_side(self.left.as_deref(), b))
    }

    /// True if this recipe requires a specific non-air modifier block beneath the generator.
    pub fn has_modifier(&self) -> bool {
        self.modifier.is_some()
    }

    /// Compute the per-cycle output count for a generator with `tier_modifier`.
    pub fn output_count(&self, tier_modifier: u32, max_stack: u32) -> u32 {
        let effective_speed = (tier_modifier as f32) * self.speed.max(0.0);
        let raw = (self.result_count as f32) * effective_speed;
        if !raw.is_finite() || raw <= 0.0 {
            return 0;
        }
        (raw as u32).min(max_stack)
    }

    /// Determine which side orientation matched `(side_a, side_b)`.
    ///
    /// Returns `(side_a_is_left, side_b_is_right)` — if `true`, `side_a` satisfies `left` and
    /// `side_b` satisfies `right`; if `false`, they are swapped.
    pub fn side_orientation(&self, side_a: &str, side_b: &str) -> bool {
        let a = normalize_fluid_block(side_a);
        let b = normalize_fluid_block(side_b);
        let matches_side = |req: Option<&str>, actual: &str| match req {
            None => true,
            Some(r) => actual == r,
        };
        matches_side(self.left.as_deref(), a) && matches_side(self.right.as_deref(), b)
    }
}

/// All 23 built-in recipes from Cobblegen Galore 1.21.1-0.2.9 (14 vanilla + 9 cross-mod).
pub fn builtin_recipes() -> Vec<BlockGenRecipe> {
    let r = |id: &str,
             result: &str,
             speed: f32,
             left: &str,
             right: &str,
             modifier: Option<&str>,
             consume_left: bool,
             consume_right: bool| BlockGenRecipe {
        id: format!("cobblegengalore:blockgen/{id}"),
        result_item: result.to_string(),
        result_count: 1,
        left: normalize_block_req(left),
        right: normalize_block_req(right),
        modifier: modifier.and_then(normalize_block_req),
        speed,
        consume_left,
        consume_right,
    };

    vec![
        // 14 Vanilla recipes
        r("cobblestone", "minecraft:cobblestone", 2.0, "minecraft:water", "minecraft:lava", None, false, false),
        r("stone", "minecraft:stone", 1.0, "minecraft:water", "minecraft:lava", Some("minecraft:stone"), true, false),
        r("obsidian", "minecraft:obsidian", 1.0, "minecraft:water", "minecraft:lava", Some("minecraft:obsidian"), false, true),
        r("andesite", "minecraft:andesite", 2.0, "minecraft:water", "minecraft:lava", Some("minecraft:andesite"), false, false),
        r("diorite", "minecraft:diorite", 2.0, "minecraft:water", "minecraft:lava", Some("minecraft:diorite"), false, false),
        r("granite", "minecraft:granite", 2.0, "minecraft:water", "minecraft:lava", Some("minecraft:granite"), false, false),
        r("tuff", "minecraft:tuff", 2.0, "minecraft:water", "minecraft:lava", Some("minecraft:tuff"), false, false),
        r("calcite", "minecraft:calcite", 1.0, "minecraft:water", "minecraft:lava", Some("minecraft:calcite"), false, false),
        r("end_stone", "minecraft:end_stone", 1.0, "minecraft:water", "minecraft:lava", Some("minecraft:end_stone"), false, false),
        r("basalt", "minecraft:basalt", 1.0, "minecraft:blue_ice", "minecraft:lava", None, false, false),
        r("cobbled_deepslate", "minecraft:cobbled_deepslate", 1.0, "minecraft:packed_ice", "minecraft:lava", None, false, false),
        r("blackstone", "minecraft:blackstone", 1.0, "minecraft:lava", "minecraft:lava", Some("minecraft:blackstone"), false, false),
        r("netherrack", "minecraft:netherrack", 2.0, "minecraft:lava", "minecraft:lava", Some("minecraft:netherrack"), false, false),
        r("mud", "minecraft:mud", 1.0, "minecraft:water", "minecraft:dirt", None, false, false),
        // 9 Cross-mod recipes (only activate when the corresponding mod's blocks/items are present)
        r("ae2/skystone", "ae2:sky_dust", 2.0, "minecraft:water", "minecraft:lava", Some("ae2:sky_stone_block"), false, false),
        r("atm/ancient_stone", "allthemodium:ancient_stone", 2.0, "allthemodium:soul_lava", "minecraft:blue_ice", Some("minecraft:oxidized_copper"), false, false),
        r("create/asurine", "create:asurine", 2.0, "minecraft:water", "minecraft:lava", Some("create:asurine"), false, false),
        r("create/crimsite", "create:crimsite", 2.0, "minecraft:water", "minecraft:lava", Some("create:crimsite"), false, false),
        r("create/limestone", "create:limestone", 2.0, "minecraft:water", "minecraft:lava", Some("create:limestone"), false, false),
        r("create/ochrum", "create:ochrum", 2.0, "minecraft:water", "minecraft:lava", Some("create:ochrum"), false, false),
        r("create/scoria", "create:scoria", 2.0, "minecraft:water", "minecraft:lava", Some("create:scoria"), false, false),
        r("create/veridium", "create:veridium", 2.0, "minecraft:water", "minecraft:lava", Some("create:veridium"), false, false),
        r("xycraft/kivi", "xycraft_world:kivi", 2.0, "minecraft:water", "minecraft:lava", Some("xycraft_world:kivi"), false, false),
    ]
}

/// Match the best recipe for a single `(side_a, side_b, below)` tuple.
///
/// Matches `RecipeHelper.getRecipe`: a recipe with a specific non-air `modifier` always beats
/// a wildcard (`modifier == None`) recipe.
pub fn match_recipe<'a>(
    recipes: &'a [BlockGenRecipe],
    side_a: &str,
    side_b: &str,
    below: &str,
) -> Option<&'a BlockGenRecipe> {
    let mut best: Option<&BlockGenRecipe> = None;
    for candidate in recipes {
        if !candidate.matches(side_a, side_b, below) {
            continue;
        }
        match best {
            None => best = Some(candidate),
            Some(prev) if !prev.has_modifier() && candidate.has_modifier() => best = Some(candidate),
            Some(_) => {}
        }
    }
    best
}

/// Result of resolving a generator's surrounding blocks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MatchedRecipe<'a> {
    pub recipe: &'a BlockGenRecipe,
    pub axis: HorizontalAxis,
    /// If `true`, the first offset of `axis` matches `recipe.left` and the second matches `recipe.right`.
    /// If `false`, they are swapped.
    pub first_is_left: bool,
}

/// Select the active recipe from surrounding neighbors (`north`, `south`, `east`, `west`, `down`).
///
/// Checks `NORTH`/`SOUTH` first, then falls back to `EAST`/`WEST`, matching `RecipeHelper.getRecipe`.
pub fn select_neighbor_recipe<'a>(
    recipes: &'a [BlockGenRecipe],
    north: &str,
    south: &str,
    east: &str,
    west: &str,
    down: &str,
) -> Option<MatchedRecipe<'a>> {
    if let Some(recipe) = match_recipe(recipes, north, south, down) {
        return Some(MatchedRecipe {
            recipe,
            axis: HorizontalAxis::NorthSouth,
            first_is_left: recipe.side_orientation(north, south),
        });
    }
    if let Some(recipe) = match_recipe(recipes, east, west, down) {
        return Some(MatchedRecipe {
            recipe,
            axis: HorizontalAxis::EastWest,
            first_is_left: recipe.side_orientation(east, west),
        });
    }
    None
}

/// Compute how many items can be produced after applying optional side consumption limits.
pub fn consume_available(
    requested: u32,
    consume_left: bool,
    left_avail: u32,
    consume_right: bool,
    right_avail: u32,
) -> u32 {
    let l = if consume_left { left_avail } else { requested };
    let r = if consume_right { right_avail } else { requested };
    requested.min(l).min(r)
}

/// Internal single-slot item buffer state.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BufferState {
    pub item: Option<String>,
    pub count: u32,
}

/// Result of a player right-clicking the generator with their main hand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtractOutcome {
    /// Nothing transferred (buffer empty, hand full, or hand holds a different item).
    Nothing,
    /// Transferred `moved` items into the player's main hand; `new_hand_count` is the new total.
    Moved {
        item: String,
        moved: u32,
        new_hand_count: u32,
    },
}

impl BufferState {
    /// Returns `true` if the buffer is empty.
    pub fn is_empty(&self) -> bool {
        self.item.is_none() || self.count == 0
    }

    /// True if the buffer can accept another production cycle (`is_empty || count < max_stack`).
    pub fn has_room(&self, max_stack: u32) -> bool {
        self.is_empty() || self.count < max_stack
    }

    /// Add `amount` of `item_id` into the buffer, matching original `serverTick` semantics:
    /// - If same item and below `max_stack`, grows and clamps to `max_stack`.
    /// - If empty or different item, replaces with `(item_id, amount.min(max_stack))`.
    /// Returns `true` if the buffer changed.
    pub fn push(&mut self, item_id: &str, amount: u32, max_stack: u32) -> bool {
        if amount == 0 || max_stack == 0 {
            return false;
        }
        let before = self.clone();
        if self.item.as_deref() == Some(item_id) && self.count > 0 {
            if self.count < max_stack {
                self.count = self.count.saturating_add(amount).min(max_stack);
            }
        } else {
            self.item = Some(item_id.to_string());
            self.count = amount.min(max_stack);
        }
        *self != before
    }

    /// Clear the buffer completely.
    pub fn clear(&mut self) {
        self.item = None;
        self.count = 0;
    }

    /// Extract items into a player's main hand, matching original `BlockGenBlock.useWithoutItem`.
    pub fn extract_for_hand(
        &mut self,
        hand_item: Option<&str>,
        hand_count: u32,
        hand_max_stack: u32,
    ) -> ExtractOutcome {
        let Some(buf_item) = self.item.clone() else {
            return ExtractOutcome::Nothing;
        };
        if self.count == 0 {
            self.clear();
            return ExtractOutcome::Nothing;
        }

        let moved = match hand_item {
            None => self.count.min(hand_max_stack),
            Some(held) if held == buf_item && hand_count < hand_max_stack => {
                (hand_max_stack - hand_count).min(self.count)
            }
            Some(_) => return ExtractOutcome::Nothing,
        };

        if moved == 0 {
            return ExtractOutcome::Nothing;
        }

        let new_hand_count = match hand_item {
            None => moved,
            Some(_) => hand_count + moved,
        };
        self.count -= moved;
        if self.count == 0 {
            self.item = None;
        }
        ExtractOutcome::Moved {
            item: buf_item,
            moved,
            new_hand_count,
        }
    }
}

/// Pure tick scheduling helper for one generator block entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TickDecision {
    pub produce: bool,
    pub push_up: bool,
    pub recheck_idle: bool,
}

/// Decide what a generator should do on `tick_count` given `tick_rate` and whether a recipe is active.
pub fn decide_tick(tick_count: u64, tick_rate: u64, has_recipe: bool) -> TickDecision {
    let cycle = tick_rate > 0 && tick_count % tick_rate == 0;
    TickDecision {
        produce: cycle && has_recipe,
        push_up: cycle,
        recheck_idle: !has_recipe && tick_count % RECHECK_INTERVAL_TICKS == 0,
    }
}

/// Merge datapack recipes with built-in recipes (datapack entries override matching IDs).
pub fn merge_recipes(builtin: Vec<BlockGenRecipe>, custom: Vec<BlockGenRecipe>) -> Vec<BlockGenRecipe> {
    let mut out = builtin;
    for c in custom {
        if let Some(existing) = out.iter_mut().find(|r| r.id == c.id) {
            *existing = c;
        } else {
            out.push(c);
        }
    }
    out
}

/// Minimal zero-dependency JSON parser for `cobblegengalore:blockgen` recipe files.
///
/// Extracts `result.id`, `result.count`, `left.Name`, `right.Name`, `modifier.Name`,
/// `speed`, `consumeLeft`, and `consumeRight`.
pub fn parse_blockgen_recipe_json(id: &str, json: &str) -> Option<BlockGenRecipe> {
    let result_obj = extract_object_field(json, "result")?;
    let result_item = extract_string_field(result_obj, "id")?;
    if !is_valid_id(&result_item) {
        return None;
    }
    let result_count = extract_number_field(result_obj, "count")
        .map(|v| v.max(1.0) as u32)
        .unwrap_or(1);

    let read_state = |key: &str| -> Option<String> {
        let obj = extract_object_field(json, key)?;
        let name = extract_string_field(obj, "Name")?;
        normalize_block_req(&name)
    };

    let speed = extract_number_field(json, "speed")
        .map(|v| v as f32)
        .unwrap_or(1.0);
    if !speed.is_finite() || speed < 0.0 {
        return None;
    }

    let consume_left = extract_bool_field(json, "consumeLeft").unwrap_or(false);
    let consume_right = extract_bool_field(json, "consumeRight").unwrap_or(false);

    Some(BlockGenRecipe {
        id: id.to_string(),
        result_item,
        result_count,
        left: read_state("left"),
        right: read_state("right"),
        modifier: read_state("modifier"),
        speed,
        consume_left,
        consume_right,
    })
}

fn find_key_value_start<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let trimmed = json.trim_start();
    let bytes = trimmed.as_bytes();
    if bytes.first() != Some(&b'{') {
        return None;
    }
    let needle = format!("\"{key}\"");
    let mut i = 0usize;
    let mut depth = 0usize;
    let mut in_str = false;
    let mut escape = false;
    while i < bytes.len() {
        let ch = bytes[i];
        if in_str {
            if escape {
                escape = false;
            } else if ch == b'\\' {
                escape = true;
            } else if ch == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        match ch {
            b'{' => {
                depth += 1;
                i += 1;
            }
            b'}' => {
                if depth == 0 {
                    break;
                }
                depth -= 1;
                i += 1;
            }
            b'"' => {
                if depth == 1 && trimmed[i..].starts_with(&needle) {
                    let after_key = trimmed[i + needle.len()..].trim_start();
                    if let Some(rest) = after_key.strip_prefix(':') {
                        return Some(rest.trim_start());
                    }
                }
                in_str = true;
                i += 1;
            }
            _ => {
                i += 1;
            }
        }
    }
    None
}

fn extract_object_field<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let rest = find_key_value_start(json, key)?;
    if !rest.starts_with('{') {
        return None;
    }
    let mut depth = 0usize;
    let mut in_str = false;
    let mut escape = false;
    for (i, ch) in rest.char_indices() {
        if in_str {
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => in_str = true,
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&rest[..=i]);
                }
            }
            _ => {}
        }
    }
    None
}

fn extract_string_field(json: &str, key: &str) -> Option<String> {
    let rest = find_key_value_start(json, key)?;
    let inner = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut escape = false;
    for ch in inner.chars() {
        if escape {
            out.push(ch);
            escape = false;
        } else if ch == '\\' {
            escape = true;
        } else if ch == '"' {
            return Some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

fn extract_number_field(json: &str, key: &str) -> Option<f64> {
    let rest = find_key_value_start(json, key)?;
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E')))
        .unwrap_or(rest.len());
    if end == 0 {
        return None;
    }
    rest[..end].parse::<f64>().ok()
}

fn extract_bool_field(json: &str, key: &str) -> Option<bool> {
    let rest = find_key_value_start(json, key)?;
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

/// Validate a signed tick rate argument (`0..=MAX_TICK_RATE`).
pub fn parse_tick_rate_arg(value: i64) -> Option<u64> {
    if value < 0 {
        return None;
    }
    let v = value as u64;
    if v <= MAX_TICK_RATE { Some(v) } else { None }
}

/// Format a human-readable tooltip line matching upstream `block_gen.tooltip`.
pub fn format_rate_tooltip(modifier: u32) -> String {
    format!("Speed modifier: {modifier}")
}
