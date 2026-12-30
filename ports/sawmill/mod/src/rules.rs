//! Pure domain rules for Universal Sawmill (`sawmill`).
//!
//! Zero Horizon types — unit-tested directly in `tests/logic`.
//! Clean-room Rust rewrite matching `sawmill-1.21-1.8.1-neoforge.jar` mechanics and constants.

use std::collections::BTreeMap;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "sawmill";
/// Primary block & item id.
pub const SAWMILL_BLOCK: &str = "sawmill:sawmill";
/// Carpenter villager profession id.
pub const CARPENTER_PROFESSION: &str = "sawmill:carpenter";
/// Carpenter villager workstation POI id.
pub const CARPENTER_POI: &str = "sawmill:carpenter";
/// Woodcutting recipe type id.
pub const WOODCUTTING_RECIPE_TYPE: &str = "sawmill:woodcutting";
/// Sound event played when selecting a recipe in the sawmill UI.
pub const SOUND_SELECT_RECIPE: &str = "sawmill:ui.sawmill.select_recipe";
/// Sound event played when taking a cut result.
pub const SOUND_TAKE_RESULT: &str = "sawmill:ui.sawmill.take_result";
/// Sound event played when a carpenter works at a sawmill.
pub const SOUND_CARPENTER_WORK: &str = "sawmill:entity.villager.work_carpenter";

/// Valid namespaced or path identifier check.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Extract namespace from a `ns:path` identifier (defaults to `"minecraft"` if unqualified).
pub fn namespace_of(id: &str) -> &str {
    id.split_once(':').map(|(ns, _)| ns).unwrap_or("minecraft")
}

/// Dynamic recipe generation mode from `CommonConfigs.GenMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenMode {
    Never,
    Cached,
    CachedZipped,
    Always,
}

/// Search bar visibility mode from `CommonConfigs.SearchMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchMode {
    Never,
    Always,
    Automatic,
    Threshold,
}

/// Full configuration matching `CommonConfigs` defaults in `sawmill-1.21-1.8.1`.
#[derive(Clone, Debug, PartialEq)]
pub struct SawmillConfig {
    pub sort_recipes: bool,
    pub gen_mode: GenMode,
    pub allow_non_blocks: bool,
    pub allow_non_variants: bool,
    pub mods_blacklist: Vec<String>,
    pub planks_only_one: bool,
    pub wider_gui: bool,
    pub search_mode: SearchMode,
    pub search_bar_threshold: usize,
    pub special_recipe_costs: BTreeMap<String, f64>,
    pub max_discount: f64,
    pub repurposed_structures_compat: bool,
    pub create_saw_compat: bool,
    pub carpenter_house_spawn_rate: f64,
}

impl Default for SawmillConfig {
    fn default() -> Self {
        let mut special_recipe_costs = BTreeMap::new();
        special_recipe_costs.insert("stairs".to_string(), 1.0);
        special_recipe_costs.insert("boat".to_string(), 4.0);
        Self {
            sort_recipes: true,
            gen_mode: GenMode::Cached,
            allow_non_blocks: true,
            allow_non_variants: true,
            mods_blacklist: vec!["framedblocks".to_string()],
            planks_only_one: true,
            wider_gui: false,
            search_mode: SearchMode::Automatic,
            search_bar_threshold: 32,
            special_recipe_costs,
            max_discount: 0.35,
            repurposed_structures_compat: true,
            create_saw_compat: false,
            carpenter_house_spawn_rate: 1.0,
        }
    }
}

impl SawmillConfig {
    /// Matches `CommonConfigs.hasSearchBar(int recipeCount)`.
    pub fn has_search_bar(&self, recipe_count: usize, many_recipes_global: bool) -> bool {
        match self.search_mode {
            SearchMode::Never => false,
            SearchMode::Always => true,
            SearchMode::Automatic => many_recipes_global,
            SearchMode::Threshold => recipe_count > self.search_bar_threshold,
        }
    }

    /// Returns whether an item belongs to a blacklisted mod namespace.
    pub fn is_blacklisted(&self, item_id: &str) -> bool {
        let ns = namespace_of(item_id);
        self.mods_blacklist.iter().any(|b| b == ns)
    }

    /// Clamps `max_discount` to `[0.0, 1.0]` and `search_bar_threshold` to `0..=200`.
    pub fn normalized(mut self) -> Self {
        self.max_discount = self.max_discount.clamp(0.0, 1.0);
        self.search_bar_threshold = self.search_bar_threshold.min(200);
        self.carpenter_house_spawn_rate = self.carpenter_house_spawn_rate.clamp(0.0, 16.0);
        self
    }
}

/// Result of `get_input_output_cost`: how many input items produce how many output items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputOutputCost {
    pub input_count: usize,
    pub output_count: usize,
}

/// Exact port of `SawmillRecipeGenerator.getInputOutputCost(double logCost, int maxStackSize)`.
///
/// Computes the integer `(input_count, output_count)` ratio from a fractional log cost,
/// applying the configured `max_discount` (default `0.35`) when rounding up favorable cuts
/// and capping output counts to `max_stack_size`.
pub fn get_input_output_cost(
    mut log_cost: f64,
    max_stack_size: usize,
    max_discount: f64,
) -> InputOutputCost {
    let max_stack = max_stack_size.max(1);
    let discount = max_discount.clamp(0.0, 1.0);
    if log_cost <= 0.0 {
        return InputOutputCost {
            input_count: 1,
            output_count: 1,
        };
    }

    let mut input = 1usize;
    if log_cost > 1.0 + discount {
        return InputOutputCost {
            input_count: (log_cost as usize).max(1),
            output_count: 1,
        };
    }

    let raw_out = 1.0 / log_cost;
    log_cost /= 1.0 + discount;
    let discounted_out = 1.0 / log_cost;
    let frac = raw_out % 1.0;
    let blended = if frac > 0.25 {
        (raw_out + discounted_out) / 2.0
    } else {
        raw_out
    };
    let mut output = (blended.round() as usize).max(1);

    if output > max_stack {
        let scale = max_stack as f64 / output as f64;
        output = max_stack;
        input = ((input as f64) * scale).ceil() as usize;
        if input == 0 {
            input = 1;
        }
    }

    InputOutputCost {
        input_count: input,
        output_count: output,
    }
}

/// Category of woodcutting recipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecipeCategory {
    LogConversion,
    LogCut,
    PlankCut,
    NonVariant,
}

/// One woodcutting recipe matching `WoodcuttingRecipe`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WoodcuttingRecipe {
    pub id: String,
    pub group: String,
    pub input: String,
    pub input_count: usize,
    pub output: String,
    pub output_count: usize,
    pub max_stack: usize,
    pub is_block: bool,
    pub is_wood_variant: bool,
    pub category: RecipeCategory,
}

impl WoodcuttingRecipe {
    /// Returns true if `stack_id` and `stack_count` satisfy this recipe.
    pub fn matches(&self, stack_id: &str, stack_count: usize) -> bool {
        self.input == stack_id && stack_count >= self.input_count
    }

    /// Computes how many batches can be crafted given `available` input items and an optional cap.
    pub fn craft(&self, available: usize, requested_batches: usize) -> Option<(usize, usize)> {
        if self.input_count == 0 || requested_batches == 0 || available < self.input_count {
            return None;
        }
        let max_batches = available / self.input_count;
        let batches = max_batches.min(requested_batches);
        let consumed = batches.checked_mul(self.input_count)?;
        let produced = batches.checked_mul(self.output_count)?;
        Some((consumed, produced))
    }

    /// Format compactly for chat/debug output.
    pub fn summary(&self) -> String {
        format!(
            "{}x {} -> {}x {}",
            self.input_count, self.input, self.output_count, self.output
        )
    }
}

/// Describes a vanilla wood type and its standard variants.
#[derive(Clone, Copy, Debug)]
pub struct WoodFamily {
    pub name: &'static str,
    pub log: &'static str,
    pub stripped_log: &'static str,
    pub wood: Option<&'static str>,
    pub stripped_wood: Option<&'static str>,
    pub planks: &'static str,
    pub slab: &'static str,
    pub stairs: &'static str,
    pub fence: &'static str,
    pub fence_gate: &'static str,
    pub door: &'static str,
    pub trapdoor: &'static str,
    pub button: &'static str,
    pub pressure_plate: &'static str,
    pub sign: &'static str,
    pub hanging_sign: &'static str,
    pub boat: Option<&'static str>,
    pub chest_boat: Option<&'static str>,
    pub sapling: Option<&'static str>,
    /// Planks yielded per log block (4 for standard woods, 2 for bamboo block).
    pub planks_per_log: usize,
}

/// All 12 vanilla wood families present in Minecraft 1.21.1 / 26.4.1.
pub const WOOD_FAMILIES: &[WoodFamily] = &[
    WoodFamily {
        name: "oak",
        log: "minecraft:oak_log",
        stripped_log: "minecraft:stripped_oak_log",
        wood: Some("minecraft:oak_wood"),
        stripped_wood: Some("minecraft:stripped_oak_wood"),
        planks: "minecraft:oak_planks",
        slab: "minecraft:oak_slab",
        stairs: "minecraft:oak_stairs",
        fence: "minecraft:oak_fence",
        fence_gate: "minecraft:oak_fence_gate",
        door: "minecraft:oak_door",
        trapdoor: "minecraft:oak_trapdoor",
        button: "minecraft:oak_button",
        pressure_plate: "minecraft:oak_pressure_plate",
        sign: "minecraft:oak_sign",
        hanging_sign: "minecraft:oak_hanging_sign",
        boat: Some("minecraft:oak_boat"),
        chest_boat: Some("minecraft:oak_chest_boat"),
        sapling: Some("minecraft:oak_sapling"),
        planks_per_log: 4,
    },
    WoodFamily {
        name: "spruce",
        log: "minecraft:spruce_log",
        stripped_log: "minecraft:stripped_spruce_log",
        wood: Some("minecraft:spruce_wood"),
        stripped_wood: Some("minecraft:stripped_spruce_wood"),
        planks: "minecraft:spruce_planks",
        slab: "minecraft:spruce_slab",
        stairs: "minecraft:spruce_stairs",
        fence: "minecraft:spruce_fence",
        fence_gate: "minecraft:spruce_fence_gate",
        door: "minecraft:spruce_door",
        trapdoor: "minecraft:spruce_trapdoor",
        button: "minecraft:spruce_button",
        pressure_plate: "minecraft:spruce_pressure_plate",
        sign: "minecraft:spruce_sign",
        hanging_sign: "minecraft:spruce_hanging_sign",
        boat: Some("minecraft:spruce_boat"),
        chest_boat: Some("minecraft:spruce_chest_boat"),
        sapling: Some("minecraft:spruce_sapling"),
        planks_per_log: 4,
    },
    WoodFamily {
        name: "birch",
        log: "minecraft:birch_log",
        stripped_log: "minecraft:stripped_birch_log",
        wood: Some("minecraft:birch_wood"),
        stripped_wood: Some("minecraft:stripped_birch_wood"),
        planks: "minecraft:birch_planks",
        slab: "minecraft:birch_slab",
        stairs: "minecraft:birch_stairs",
        fence: "minecraft:birch_fence",
        fence_gate: "minecraft:birch_fence_gate",
        door: "minecraft:birch_door",
        trapdoor: "minecraft:birch_trapdoor",
        button: "minecraft:birch_button",
        pressure_plate: "minecraft:birch_pressure_plate",
        sign: "minecraft:birch_sign",
        hanging_sign: "minecraft:birch_hanging_sign",
        boat: Some("minecraft:birch_boat"),
        chest_boat: Some("minecraft:birch_chest_boat"),
        sapling: Some("minecraft:birch_sapling"),
        planks_per_log: 4,
    },
    WoodFamily {
        name: "jungle",
        log: "minecraft:jungle_log",
        stripped_log: "minecraft:stripped_jungle_log",
        wood: Some("minecraft:jungle_wood"),
        stripped_wood: Some("minecraft:stripped_jungle_wood"),
        planks: "minecraft:jungle_planks",
        slab: "minecraft:jungle_slab",
        stairs: "minecraft:jungle_stairs",
        fence: "minecraft:jungle_fence",
        fence_gate: "minecraft:jungle_fence_gate",
        door: "minecraft:jungle_door",
        trapdoor: "minecraft:jungle_trapdoor",
        button: "minecraft:jungle_button",
        pressure_plate: "minecraft:jungle_pressure_plate",
        sign: "minecraft:jungle_sign",
        hanging_sign: "minecraft:jungle_hanging_sign",
        boat: Some("minecraft:jungle_boat"),
        chest_boat: Some("minecraft:jungle_chest_boat"),
        sapling: Some("minecraft:jungle_sapling"),
        planks_per_log: 4,
    },
    WoodFamily {
        name: "acacia",
        log: "minecraft:acacia_log",
        stripped_log: "minecraft:stripped_acacia_log",
        wood: Some("minecraft:acacia_wood"),
        stripped_wood: Some("minecraft:stripped_acacia_wood"),
        planks: "minecraft:acacia_planks",
        slab: "minecraft:acacia_slab",
        stairs: "minecraft:acacia_stairs",
        fence: "minecraft:acacia_fence",
        fence_gate: "minecraft:acacia_fence_gate",
        door: "minecraft:acacia_door",
        trapdoor: "minecraft:acacia_trapdoor",
        button: "minecraft:acacia_button",
        pressure_plate: "minecraft:acacia_pressure_plate",
        sign: "minecraft:acacia_sign",
        hanging_sign: "minecraft:acacia_hanging_sign",
        boat: Some("minecraft:acacia_boat"),
        chest_boat: Some("minecraft:acacia_chest_boat"),
        sapling: Some("minecraft:acacia_sapling"),
        planks_per_log: 4,
    },
    WoodFamily {
        name: "dark_oak",
        log: "minecraft:dark_oak_log",
        stripped_log: "minecraft:stripped_dark_oak_log",
        wood: Some("minecraft:dark_oak_wood"),
        stripped_wood: Some("minecraft:stripped_dark_oak_wood"),
        planks: "minecraft:dark_oak_planks",
        slab: "minecraft:dark_oak_slab",
        stairs: "minecraft:dark_oak_stairs",
        fence: "minecraft:dark_oak_fence",
        fence_gate: "minecraft:dark_oak_fence_gate",
        door: "minecraft:dark_oak_door",
        trapdoor: "minecraft:dark_oak_trapdoor",
        button: "minecraft:dark_oak_button",
        pressure_plate: "minecraft:dark_oak_pressure_plate",
        sign: "minecraft:dark_oak_sign",
        hanging_sign: "minecraft:dark_oak_hanging_sign",
        boat: Some("minecraft:dark_oak_boat"),
        chest_boat: Some("minecraft:dark_oak_chest_boat"),
        sapling: Some("minecraft:dark_oak_sapling"),
        planks_per_log: 4,
    },
    WoodFamily {
        name: "mangrove",
        log: "minecraft:mangrove_log",
        stripped_log: "minecraft:stripped_mangrove_log",
        wood: Some("minecraft:mangrove_wood"),
        stripped_wood: Some("minecraft:stripped_mangrove_wood"),
        planks: "minecraft:mangrove_planks",
        slab: "minecraft:mangrove_slab",
        stairs: "minecraft:mangrove_stairs",
        fence: "minecraft:mangrove_fence",
        fence_gate: "minecraft:mangrove_fence_gate",
        door: "minecraft:mangrove_door",
        trapdoor: "minecraft:mangrove_trapdoor",
        button: "minecraft:mangrove_button",
        pressure_plate: "minecraft:mangrove_pressure_plate",
        sign: "minecraft:mangrove_sign",
        hanging_sign: "minecraft:mangrove_hanging_sign",
        boat: Some("minecraft:mangrove_boat"),
        chest_boat: Some("minecraft:mangrove_chest_boat"),
        sapling: Some("minecraft:mangrove_propagule"),
        planks_per_log: 4,
    },
    WoodFamily {
        name: "cherry",
        log: "minecraft:cherry_log",
        stripped_log: "minecraft:stripped_cherry_log",
        wood: Some("minecraft:cherry_wood"),
        stripped_wood: Some("minecraft:stripped_cherry_wood"),
        planks: "minecraft:cherry_planks",
        slab: "minecraft:cherry_slab",
        stairs: "minecraft:cherry_stairs",
        fence: "minecraft:cherry_fence",
        fence_gate: "minecraft:cherry_fence_gate",
        door: "minecraft:cherry_door",
        trapdoor: "minecraft:cherry_trapdoor",
        button: "minecraft:cherry_button",
        pressure_plate: "minecraft:cherry_pressure_plate",
        sign: "minecraft:cherry_sign",
        hanging_sign: "minecraft:cherry_hanging_sign",
        boat: Some("minecraft:cherry_boat"),
        chest_boat: Some("minecraft:cherry_chest_boat"),
        sapling: Some("minecraft:cherry_sapling"),
        planks_per_log: 4,
    },
    WoodFamily {
        name: "pale_oak",
        log: "minecraft:pale_oak_log",
        stripped_log: "minecraft:stripped_pale_oak_log",
        wood: Some("minecraft:pale_oak_wood"),
        stripped_wood: Some("minecraft:stripped_pale_oak_wood"),
        planks: "minecraft:pale_oak_planks",
        slab: "minecraft:pale_oak_slab",
        stairs: "minecraft:pale_oak_stairs",
        fence: "minecraft:pale_oak_fence",
        fence_gate: "minecraft:pale_oak_fence_gate",
        door: "minecraft:pale_oak_door",
        trapdoor: "minecraft:pale_oak_trapdoor",
        button: "minecraft:pale_oak_button",
        pressure_plate: "minecraft:pale_oak_pressure_plate",
        sign: "minecraft:pale_oak_sign",
        hanging_sign: "minecraft:pale_oak_hanging_sign",
        boat: Some("minecraft:pale_oak_boat"),
        chest_boat: Some("minecraft:pale_oak_chest_boat"),
        sapling: Some("minecraft:pale_oak_sapling"),
        planks_per_log: 4,
    },
    WoodFamily {
        name: "bamboo",
        log: "minecraft:bamboo_block",
        stripped_log: "minecraft:stripped_bamboo_block",
        wood: None,
        stripped_wood: None,
        planks: "minecraft:bamboo_planks",
        slab: "minecraft:bamboo_slab",
        stairs: "minecraft:bamboo_stairs",
        fence: "minecraft:bamboo_fence",
        fence_gate: "minecraft:bamboo_fence_gate",
        door: "minecraft:bamboo_door",
        trapdoor: "minecraft:bamboo_trapdoor",
        button: "minecraft:bamboo_button",
        pressure_plate: "minecraft:bamboo_pressure_plate",
        sign: "minecraft:bamboo_sign",
        hanging_sign: "minecraft:bamboo_hanging_sign",
        boat: Some("minecraft:bamboo_raft"),
        chest_boat: Some("minecraft:bamboo_chest_raft"),
        sapling: Some("minecraft:bamboo"),
        planks_per_log: 2,
    },
    WoodFamily {
        name: "crimson",
        log: "minecraft:crimson_stem",
        stripped_log: "minecraft:stripped_crimson_stem",
        wood: Some("minecraft:crimson_hyphae"),
        stripped_wood: Some("minecraft:stripped_crimson_hyphae"),
        planks: "minecraft:crimson_planks",
        slab: "minecraft:crimson_slab",
        stairs: "minecraft:crimson_stairs",
        fence: "minecraft:crimson_fence",
        fence_gate: "minecraft:crimson_fence_gate",
        door: "minecraft:crimson_door",
        trapdoor: "minecraft:crimson_trapdoor",
        button: "minecraft:crimson_button",
        pressure_plate: "minecraft:crimson_pressure_plate",
        sign: "minecraft:crimson_sign",
        hanging_sign: "minecraft:crimson_hanging_sign",
        boat: None,
        chest_boat: None,
        sapling: Some("minecraft:crimson_fungus"),
        planks_per_log: 4,
    },
    WoodFamily {
        name: "warped",
        log: "minecraft:warped_stem",
        stripped_log: "minecraft:stripped_warped_stem",
        wood: Some("minecraft:warped_hyphae"),
        stripped_wood: Some("minecraft:stripped_warped_hyphae"),
        planks: "minecraft:warped_planks",
        slab: "minecraft:warped_slab",
        stairs: "minecraft:warped_stairs",
        fence: "minecraft:warped_fence",
        fence_gate: "minecraft:warped_fence_gate",
        door: "minecraft:warped_door",
        trapdoor: "minecraft:warped_trapdoor",
        button: "minecraft:warped_button",
        pressure_plate: "minecraft:warped_pressure_plate",
        sign: "minecraft:warped_sign",
        hanging_sign: "minecraft:warped_hanging_sign",
        boat: None,
        chest_boat: None,
        sapling: Some("minecraft:warped_fungus"),
        planks_per_log: 4,
    },
];

/// Look up a `WoodFamily` by its short name (e.g. `"oak"`).
pub fn find_wood(name: &str) -> Option<&'static WoodFamily> {
    WOOD_FAMILIES.iter().find(|w| w.name == name)
}

/// Plank-cost specification for a single woodcutting output relative to one wood family.
struct OutputSpec<'a> {
    item: &'a str,
    plank_cost: f64,
    max_stack: usize,
    is_block: bool,
    is_wood_variant: bool,
}

/// Build the full deterministic woodcutting recipe catalog using `SawmillConfig`.
pub fn build_catalog(config: &SawmillConfig) -> Vec<WoodcuttingRecipe> {
    let cfg = config.clone().normalized();
    let mut recipes = Vec::new();
    let mut seq = 0usize;

    let mut push = |group: &str,
                    input: &str,
                    input_count: usize,
                    output: &str,
                    output_count: usize,
                    max_stack: usize,
                    is_block: bool,
                    is_wood_variant: bool,
                    category: RecipeCategory| {
        if input == output || input_count == 0 || output_count == 0 || input_count > 64 {
            return;
        }
        if cfg.is_blacklisted(input) || cfg.is_blacklisted(output) {
            return;
        }
        if !cfg.allow_non_blocks && !is_block {
            return;
        }
        if !cfg.allow_non_variants && !is_wood_variant {
            return;
        }
        if category == RecipeCategory::PlankCut && cfg.planks_only_one && input_count != 1 {
            return;
        }
        let id = format!(
            "{}:woodcutting_{}_{}",
            MOD_ID,
            output.split_once(':').map(|(_, p)| p).unwrap_or(output),
            seq
        );
        seq += 1;
        recipes.push(WoodcuttingRecipe {
            id,
            group: group.to_string(),
            input: input.to_string(),
            input_count,
            output: output.to_string(),
            output_count,
            max_stack: max_stack.max(1),
            is_block,
            is_wood_variant,
            category,
        });
    };

    for wood in WOOD_FAMILIES {
        // 1. All pairwise 1:1 log-family conversions (matches SawmillRecipeGenerator.addLogRecipe).
        let mut logs: Vec<&str> = vec![wood.log, wood.stripped_log];
        if let Some(w) = wood.wood {
            logs.push(w);
        }
        if let Some(sw) = wood.stripped_wood {
            logs.push(sw);
        }
        for &a in &logs {
            for &b in &logs {
                if a != b {
                    push(
                        "logs",
                        a,
                        1,
                        b,
                        1,
                        64,
                        true,
                        true,
                        RecipeCategory::LogConversion,
                    );
                }
            }
        }

        // Standard variant costs in planks (vanilla crafting ratios; overridden by special_recipe_costs).
        let cost_of = |kind: &str, default_planks: f64| -> f64 {
            cfg.special_recipe_costs
                .get(kind)
                .copied()
                .unwrap_or(default_planks)
        };

        let mut outputs = vec![
            OutputSpec {
                item: wood.planks,
                plank_cost: 1.0,
                max_stack: 64,
                is_block: true,
                is_wood_variant: true,
            },
            OutputSpec {
                item: wood.slab,
                plank_cost: cost_of("slab", 0.5),
                max_stack: 64,
                is_block: true,
                is_wood_variant: true,
            },
            OutputSpec {
                item: wood.stairs,
                plank_cost: cost_of("stairs", 1.5), // special_recipe_costs default overrides to 1.0
                max_stack: 64,
                is_block: true,
                is_wood_variant: true,
            },
            OutputSpec {
                item: wood.fence,
                plank_cost: cost_of("fence", 4.0 / 3.0 + 2.0 / 6.0), // 4 planks + 2 sticks (1/2 plank) / 3
                max_stack: 64,
                is_block: true,
                is_wood_variant: true,
            },
            OutputSpec {
                item: wood.fence_gate,
                plank_cost: cost_of("fence_gate", 2.0 + 2.0), // 2 planks + 4 sticks
                max_stack: 64,
                is_block: true,
                is_wood_variant: true,
            },
            OutputSpec {
                item: wood.door,
                plank_cost: cost_of("door", 2.0), // 6 planks -> 3 doors
                max_stack: 64,
                is_block: true,
                is_wood_variant: true,
            },
            OutputSpec {
                item: wood.trapdoor,
                plank_cost: cost_of("trapdoor", 3.0), // 6 planks -> 2 trapdoors
                max_stack: 64,
                is_block: true,
                is_wood_variant: true,
            },
            OutputSpec {
                item: wood.button,
                plank_cost: cost_of("button", 1.0),
                max_stack: 64,
                is_block: true,
                is_wood_variant: true,
            },
            OutputSpec {
                item: wood.pressure_plate,
                plank_cost: cost_of("pressure_plate", 2.0),
                max_stack: 64,
                is_block: true,
                is_wood_variant: true,
            },
            OutputSpec {
                item: wood.sign,
                plank_cost: cost_of("sign", 6.5 / 3.0),
                max_stack: 16,
                is_block: true,
                is_wood_variant: true,
            },
            OutputSpec {
                item: wood.hanging_sign,
                plank_cost: cost_of("hanging_sign", 1.0),
                max_stack: 16,
                is_block: true,
                is_wood_variant: true,
            },
            OutputSpec {
                item: "minecraft:stick",
                plank_cost: 0.5,
                max_stack: 64,
                is_block: false,
                is_wood_variant: false,
            },
            OutputSpec {
                item: "minecraft:bowl",
                plank_cost: 0.75,
                max_stack: 64,
                is_block: false,
                is_wood_variant: false,
            },
            OutputSpec {
                item: "minecraft:crafting_table",
                plank_cost: 4.0,
                max_stack: 64,
                is_block: true,
                is_wood_variant: false,
            },
            OutputSpec {
                item: "minecraft:chest",
                plank_cost: 8.0,
                max_stack: 64,
                is_block: true,
                is_wood_variant: false,
            },
            OutputSpec {
                item: "minecraft:barrel",
                plank_cost: 7.0,
                max_stack: 64,
                is_block: true,
                is_wood_variant: false,
            },
            OutputSpec {
                item: "minecraft:ladder",
                plank_cost: 7.0 / 6.0,
                max_stack: 64,
                is_block: true,
                is_wood_variant: false,
            },
            OutputSpec {
                item: "minecraft:composter",
                plank_cost: 3.5,
                max_stack: 64,
                is_block: true,
                is_wood_variant: false,
            },
        ];

        if let Some(boat) = wood.boat {
            outputs.push(OutputSpec {
                item: boat,
                plank_cost: cost_of("boat", 5.0), // special_recipe_costs overrides to 4.0
                max_stack: 1,
                is_block: false,
                is_wood_variant: true,
            });
        }

        // Bamboo mosaic extra variants
        if wood.name == "bamboo" {
            outputs.push(OutputSpec {
                item: "minecraft:bamboo_mosaic",
                plank_cost: 1.0,
                max_stack: 64,
                is_block: true,
                is_wood_variant: true,
            });
            outputs.push(OutputSpec {
                item: "minecraft:bamboo_mosaic_slab",
                plank_cost: 0.5,
                max_stack: 64,
                is_block: true,
                is_wood_variant: true,
            });
            outputs.push(OutputSpec {
                item: "minecraft:bamboo_mosaic_stairs",
                plank_cost: cost_of("stairs", 1.0),
                max_stack: 64,
                is_block: true,
                is_wood_variant: true,
            });
        }

        // 2. Log-input recipes
        let planks_per_log = wood.planks_per_log as f64;
        for &log in &logs {
            for spec in &outputs {
                let log_cost = spec.plank_cost / planks_per_log;
                let io = get_input_output_cost(log_cost, spec.max_stack, cfg.max_discount);
                push(
                    "logs",
                    log,
                    io.input_count,
                    spec.item,
                    io.output_count,
                    spec.max_stack,
                    spec.is_block,
                    spec.is_wood_variant,
                    if spec.is_wood_variant {
                        RecipeCategory::LogCut
                    } else {
                        RecipeCategory::NonVariant
                    },
                );
            }
        }

        // 3. Plank-input recipes
        for spec in &outputs {
            if spec.item == wood.planks {
                continue;
            }
            let io = get_input_output_cost(spec.plank_cost, spec.max_stack, cfg.max_discount);
            push(
                "planks",
                wood.planks,
                io.input_count,
                spec.item,
                io.output_count,
                spec.max_stack,
                spec.is_block,
                spec.is_wood_variant,
                RecipeCategory::PlankCut,
            );
        }
    }

    recipes
}

/// Filter catalog to recipes matching a given input item id (and optional minimum count).
pub fn recipes_for_input<'a>(
    catalog: &'a [WoodcuttingRecipe],
    input_id: &str,
) -> Vec<&'a WoodcuttingRecipe> {
    catalog.iter().filter(|r| r.input == input_id).collect()
}

/// Filter recipes by case-insensitive substring match against output id.
pub fn filter_by_query<'a>(
    recipes: &[&'a WoodcuttingRecipe],
    query: &str,
) -> Vec<&'a WoodcuttingRecipe> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return recipes.to_vec();
    }
    recipes
        .iter()
        .copied()
        .filter(|r| r.output.to_ascii_lowercase().contains(&q))
        .collect()
}

/// Find a specific recipe matching `(input_id, output_id)`.
pub fn find_recipe<'a>(
    catalog: &'a [WoodcuttingRecipe],
    input_id: &str,
    output_id: &str,
) -> Option<&'a WoodcuttingRecipe> {
    catalog
        .iter()
        .find(|r| r.input == input_id && r.output == output_id)
}

/// Deterministic recipe sort matching `RecipeSorter`: prefers known creative order,
/// then category, then output id.
pub fn sort_recipes(recipes: &mut [&WoodcuttingRecipe], order: Option<&[&str]>) {
    let pos = |id: &str| -> usize {
        order
            .and_then(|o| o.iter().position(|x| *x == id))
            .unwrap_or(usize::MAX)
    };
    recipes.sort_by(|a, b| {
        pos(&a.output)
            .cmp(&pos(&b.output))
            .then_with(|| (a.category as u8).cmp(&(b.category as u8)))
            .then_with(|| a.output.cmp(&b.output))
    });
}

/// Returns true if `bottom=true` (upright on floor) or `bottom=false` (upside-down on ceiling),
/// matching `SawmillBlock.getStateForPlacement`.
pub fn is_bottom_placement(face: &str, hit_y: f64) -> bool {
    match face {
        "down" => false,
        "up" => true,
        _ => (hit_y - hit_y.floor()) <= 0.5,
    }
}

/// Exact pixel-accurate bounding boxes (in block units 0..=1) matching `SawmillBlock`:
/// - `SHAPE_Z` / `SHAPE_X` (`bottom=true`)
/// - `SHAPE_Z_UP` / `SHAPE_X_UP` (`bottom=false`)
pub fn block_boxes(facing: &str, bottom: bool) -> [[f64; 6]; 2] {
    let x_axis = matches!(facing, "east" | "west");
    if bottom {
        if x_axis {
            // SHAPE_Z in Java when facing axis is X
            [
                [0.0, 0.0, 0.0, 1.0, 7.0 / 16.0, 1.0],
                [6.0 / 16.0, 7.0 / 16.0, 0.0, 10.0 / 16.0, 1.0, 1.0],
            ]
        } else {
            // SHAPE_X in Java when facing axis is Z
            [
                [0.0, 0.0, 0.0, 1.0, 7.0 / 16.0, 1.0],
                [0.0, 7.0 / 16.0, 6.0 / 16.0, 1.0, 1.0, 10.0 / 16.0],
            ]
        }
    } else if x_axis {
        // SHAPE_Z_UP
        [
            [0.0, 9.0 / 16.0, 0.0, 1.0, 1.0, 1.0],
            [6.0 / 16.0, 0.0, 0.0, 10.0 / 16.0, 9.0 / 16.0, 1.0],
        ]
    } else {
        // SHAPE_X_UP
        [
            [0.0, 9.0 / 16.0, 0.0, 1.0, 1.0, 1.0],
            [0.0, 0.0, 6.0 / 16.0, 1.0, 9.0 / 16.0, 10.0 / 16.0],
        ]
    }
}

/// Carpenter villager trade entry from `data/sawmill/moonlight/villager_trade/carpenter/*.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarpenterTrade {
    pub level: u8,
    pub max_trades: u32,
    pub price_item: &'static str,
    pub price_count: u32,
    pub offer_item: &'static str,
    pub offer_count: u32,
    pub kind: &'static str,
    pub requires_mod: Option<&'static str>,
}

/// MC 26.4.1 trade-set bindings for `sawmill:carpenter` villager levels 1–5.
pub const CARPENTER_TRADE_SETS: &[(u8, &str)] = &[
    (1, "sawmill:carpenter/level_1"),
    (2, "sawmill:carpenter/level_2"),
    (3, "sawmill:carpenter/level_3"),
    (4, "sawmill:carpenter/level_4"),
    (5, "sawmill:carpenter/level_5"),
];

/// All 14 Carpenter trades from Universal Sawmill (12 vanilla + 2 optional Supplementaries compat).
/// Verified against `data/sawmill/moonlight/villager_trade/carpenter/*.json` in `sawmill-1.21-1.8.1`.
pub const CARPENTER_TRADES: &[CarpenterTrade] = &[
    CarpenterTrade {
        level: 1,
        max_trades: 16,
        price_item: "#minecraft:logs",
        price_count: 4,
        offer_item: "minecraft:emerald",
        offer_count: 1,
        kind: "random_wood_item_to_emerald",
        requires_mod: None,
    },
    CarpenterTrade {
        level: 1,
        max_trades: 16,
        price_item: "minecraft:emerald",
        price_count: 1,
        offer_item: "minecraft:torch",
        offer_count: 24,
        kind: "simple",
        requires_mod: None,
    },
    CarpenterTrade {
        level: 2,
        max_trades: 12,
        price_item: "minecraft:emerald",
        price_count: 1,
        offer_item: "minecraft:armor_stand",
        offer_count: 1,
        kind: "simple",
        requires_mod: None,
    },
    CarpenterTrade {
        level: 2,
        max_trades: 16,
        price_item: "wood (random)",
        price_count: 4,
        offer_item: "minecraft:emerald",
        offer_count: 1,
        kind: "random_wood_item_to_emerald",
        requires_mod: None,
    },
    CarpenterTrade {
        level: 3,
        max_trades: 12,
        price_item: "minecraft:iron_axe",
        price_count: 1,
        offer_item: "minecraft:emerald",
        offer_count: 2,
        kind: "simple",
        requires_mod: None,
    },
    CarpenterTrade {
        level: 3,
        max_trades: 16,
        price_item: "minecraft:emerald",
        price_count: 1,
        offer_item: "planks (biome)",
        offer_count: 12,
        kind: "wood_item_to_emerald",
        requires_mod: None,
    },
    CarpenterTrade {
        level: 3,
        max_trades: 16,
        price_item: "sapling (random)",
        price_count: 8,
        offer_item: "minecraft:emerald",
        offer_count: 1,
        kind: "random_wood_item_to_emerald",
        requires_mod: None,
    },
    CarpenterTrade {
        level: 3,
        max_trades: 16,
        price_item: "1x minecraft:emerald + 4x log (biome)",
        price_count: 1,
        offer_item: "stripped_log (biome)",
        offer_count: 4,
        kind: "log_stripping",
        requires_mod: None,
    },
    CarpenterTrade {
        level: 4,
        max_trades: 12,
        price_item: "minecraft:diamond_axe",
        price_count: 1,
        offer_item: "minecraft:emerald",
        offer_count: 4,
        kind: "simple",
        requires_mod: None,
    },
    CarpenterTrade {
        level: 4,
        max_trades: 16,
        price_item: "minecraft:emerald",
        price_count: 1,
        offer_item: "chest_boat (biome)",
        offer_count: 1,
        kind: "wood_item_to_emerald",
        requires_mod: None,
    },
    CarpenterTrade {
        level: 5,
        max_trades: 6,
        price_item: "minecraft:emerald",
        price_count: 1,
        offer_item: "minecraft:piston",
        offer_count: 1,
        kind: "simple",
        requires_mod: None,
    },
    CarpenterTrade {
        level: 5,
        max_trades: 16,
        price_item: "minecraft:emerald",
        price_count: 1,
        offer_item: "hanging_sign (biome)",
        offer_count: 1,
        kind: "wood_item_to_emerald",
        requires_mod: None,
    },
    // Optional Supplementaries compat trades (upstream fine_wood.json & hat_stand.json are both level 4)
    CarpenterTrade {
        level: 4,
        max_trades: 12,
        price_item: "minecraft:emerald",
        price_count: 1,
        offer_item: "supplementaries:fine_wood",
        offer_count: 2,
        kind: "simple",
        requires_mod: Some("supplementaries"),
    },
    CarpenterTrade {
        level: 4,
        max_trades: 12,
        price_item: "minecraft:emerald",
        price_count: 1,
        offer_item: "supplementaries:hat_stand",
        offer_count: 1,
        kind: "simple",
        requires_mod: Some("supplementaries"),
    },
];

/// Base carpenter trades filtered to those active when optional compat mods are absent.
pub fn base_carpenter_trades() -> Vec<&'static CarpenterTrade> {
    CARPENTER_TRADES
        .iter()
        .filter(|t| t.requires_mod.is_none())
        .collect()
}

/// Resolve biome-appropriate wood families for carpenter trades (matching `CarpenterTrades` JSON
/// and `BiomeToWoodList.DEFAULT_WOODS = [OAK]`).
pub fn biome_woods(biome: &str) -> &'static [&'static str] {
    match biome {
        "minecraft:plains" => &["oak", "birch"],
        "minecraft:jungle" => &["jungle", "bamboo"],
        "minecraft:snowy_plains" | "minecraft:taiga" => &["spruce"],
        "minecraft:dark_forest" => &["dark_oak"],
        "minecraft:desert" => &["jungle"], // fallback when cactus wood isn't present
        "minecraft:swamp" => &["mangrove"], // cypress/willow are optional modded woods
        "minecraft:beach" => &["jungle"],  // fallback when palm wood isn't present
        _ => &["oak"],
    }
}

/// Village carpenter house spawn entry matching `VillageStructureModifier`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VillageHouseEntry {
    pub biome: &'static str,
    pub template: &'static str,
    pub base_weight: u32,
    pub is_mossy: bool,
}

pub const VILLAGE_HOUSES: &[VillageHouseEntry] = &[
    VillageHouseEntry { biome: "plains", template: "sawmill:plains_small", base_weight: 2, is_mossy: true },
    VillageHouseEntry { biome: "plains", template: "sawmill:plains_medium", base_weight: 2, is_mossy: true },
    VillageHouseEntry { biome: "snowy", template: "sawmill:snowy_small", base_weight: 2, is_mossy: false },
    VillageHouseEntry { biome: "snowy", template: "sawmill:snowy_medium", base_weight: 2, is_mossy: false },
    VillageHouseEntry { biome: "savanna", template: "sawmill:savanna_small", base_weight: 2, is_mossy: false },
    VillageHouseEntry { biome: "savanna", template: "sawmill:savanna_big", base_weight: 2, is_mossy: false },
    VillageHouseEntry { biome: "taiga", template: "sawmill:taiga_small", base_weight: 1, is_mossy: true },
    VillageHouseEntry { biome: "taiga", template: "sawmill:taiga_big", base_weight: 2, is_mossy: true },
    VillageHouseEntry { biome: "taiga", template: "sawmill:taiga_medium", base_weight: 2, is_mossy: true },
    VillageHouseEntry { biome: "desert", template: "sawmill:desert_big", base_weight: 2, is_mossy: false },
    VillageHouseEntry { biome: "desert", template: "sawmill:desert_small", base_weight: 2, is_mossy: false },
    VillageHouseEntry { biome: "atmospheric/shrubland", template: "sawmill:atmospheric/scrubland_small", base_weight: 2, is_mossy: false },
    VillageHouseEntry { biome: "atmospheric/shrubland", template: "sawmill:atmospheric/scrubland_medium", base_weight: 2, is_mossy: false },
];

/// Compute effective village house weight after applying `carpenter_house_spawn_rate`.
pub fn scaled_house_weight(entry: &VillageHouseEntry, spawn_rate: f64) -> u32 {
    let rate = spawn_rate.clamp(0.0, 16.0);
    if rate <= 0.0 {
        0
    } else {
        (f64::from(entry.base_weight) * rate).round() as u32
    }
}

/// Interactive Sawmill chest-menu state (54 slots = 6 rows of 9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SawmillMenuState {
    pub window: i32,
    pub selected_input: Option<String>,
    pub page: usize,
    pub craft_max: bool,
    pub planks_only_one: bool,
    pub allow_non_blocks: bool,
    pub allow_non_variants: bool,
    pub recipes_shown: Vec<(String, usize, usize, usize)>, // (output_id, input_count, output_count, max_stack)
}

impl SawmillMenuState {
    pub const ROWS: u8 = 6;
    pub const SLOTS: usize = 54;
    pub const SLOT_INPUT: usize = 0;
    pub const SLOT_PREV_PAGE: usize = 2;
    pub const SLOT_NEXT_PAGE: usize = 3;
    pub const SLOT_CRAFT_MODE: usize = 4;
    pub const SLOT_TOGGLE_PLANKS_ONE: usize = 5;
    pub const SLOT_TOGGLE_NON_BLOCKS: usize = 6;
    pub const SLOT_TOGGLE_NON_VARIANTS: usize = 7;
    pub const SLOT_CLOSE: usize = 8;
    pub const RESULTS_START: usize = 9;
    pub const RESULTS_PER_PAGE: usize = 45;

    pub fn new(window: i32, selected_input: Option<String>, cfg: &SawmillConfig) -> Self {
        Self {
            window,
            selected_input,
            page: 0,
            craft_max: false,
            planks_only_one: cfg.planks_only_one,
            allow_non_blocks: cfg.allow_non_blocks,
            allow_non_variants: cfg.allow_non_variants,
            recipes_shown: Vec::new(),
        }
    }

    pub fn effective_config(&self, base: &SawmillConfig) -> SawmillConfig {
        let mut cfg = base.clone();
        cfg.planks_only_one = self.planks_only_one;
        cfg.allow_non_blocks = self.allow_non_blocks;
        cfg.allow_non_variants = self.allow_non_variants;
        cfg
    }

    pub fn total_pages(&self, total_recipes: usize) -> usize {
        if total_recipes == 0 {
            1
        } else {
            total_recipes.div_ceil(Self::RESULTS_PER_PAGE)
        }
    }

    pub fn clamp_page(&mut self, total_recipes: usize) {
        let pages = self.total_pages(total_recipes);
        if self.page >= pages {
            self.page = pages - 1;
        }
    }

    /// Map a clicked menu slot to a recipe tuple `(output, in_count, out_count, max_stack)`.
    pub fn recipe_at_slot(&self, slot: usize) -> Option<&(String, usize, usize, usize)> {
        if slot < Self::RESULTS_START || slot >= Self::SLOTS {
            return None;
        }
        let idx = slot - Self::RESULTS_START;
        self.recipes_shown.get(idx)
    }
}
