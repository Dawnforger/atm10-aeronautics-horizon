//! Pure-Rust lookup tables for core Productive Bees centrifuge, breeding, and nest recipes.
//!
//! Probabilities and outputs match Productive Bees 1.21.1-13.14.0.
//! Zero Horizon types — unit-tested directly in `tests/logic/`.

/// One centrifuge output entry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CentrifugeOutput {
    pub item: &'static str,
    pub min: u32,
    pub max: u32,
    /// Probability in `0.0..=1.0`.
    pub chance: f64,
}

/// Centrifuge recipe for a honeycomb.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CentrifugeRecipe {
    pub comb: &'static str,
    pub outputs: &'static [CentrifugeOutput],
    pub honey_mb: u32,
}

const OUT_IRON: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:raw_iron", min: 1, max: 1, chance: 0.40 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_GOLD: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:raw_gold", min: 1, max: 1, chance: 0.40 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_COPPER: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:raw_copper", min: 1, max: 1, chance: 0.40 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_COAL: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:coal", min: 1, max: 1, chance: 0.50 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_REDSTONE: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:redstone", min: 1, max: 2, chance: 0.50 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_LAPIS: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:lapis_lazuli", min: 1, max: 1, chance: 0.50 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_DIAMOND: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:diamond", min: 1, max: 1, chance: 0.20 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_EMERALD: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:emerald", min: 1, max: 1, chance: 0.20 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_AMETHYST: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:amethyst_shard", min: 1, max: 1, chance: 0.30 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_NETHERITE: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:netherite_scrap", min: 1, max: 1, chance: 0.10 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_QUARTZ: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:quartz", min: 1, max: 3, chance: 0.50 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_DRACONIC: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "productivebees:draconic_dust", min: 1, max: 1, chance: 0.30 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_ENDER: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:ender_pearl", min: 1, max: 1, chance: 0.20 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_OBSIDIAN: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "productivebees:obsidian_shard", min: 3, max: 6, chance: 1.0 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_PRISMARINE: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:prismarine_shard", min: 1, max: 1, chance: 0.20 },
    CentrifugeOutput { item: "minecraft:prismarine_crystals", min: 1, max: 1, chance: 0.05 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_SLIMY: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:slime_ball", min: 1, max: 1, chance: 0.20 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_POWDERY: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:gunpowder", min: 1, max: 1, chance: 0.50 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_GHOSTLY: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:ghast_tear", min: 1, max: 1, chance: 0.05 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_BONE: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:bone_meal", min: 1, max: 1, chance: 0.70 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_BLAZING: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:blaze_powder", min: 1, max: 1, chance: 0.30 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_BREEZE: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:wind_charge", min: 1, max: 1, chance: 0.30 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_EXPERIENCE: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:experience_bottle", min: 1, max: 1, chance: 0.30 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_FROSTY: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:snowball", min: 2, max: 2, chance: 1.0 },
    CentrifugeOutput { item: "minecraft:ice", min: 1, max: 1, chance: 0.40 },
];
const OUT_MAGMATIC: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:magma_cream", min: 1, max: 1, chance: 0.30 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_SCULK: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:echo_shard", min: 1, max: 1, chance: 0.30 },
    CentrifugeOutput { item: "minecraft:disc_fragment_5", min: 1, max: 1, chance: 0.005 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_SILKY: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:string", min: 1, max: 1, chance: 0.50 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_WITHERED: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "productivebees:wither_skull_chip", min: 1, max: 1, chance: 0.30 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];
const OUT_GLOWSTONE: &[CentrifugeOutput] = &[
    CentrifugeOutput { item: "minecraft:glowstone_dust", min: 1, max: 1, chance: 1.0 },
    CentrifugeOutput { item: "productivebees:wax", min: 1, max: 1, chance: 1.0 },
];

pub const CENTRIFUGE_RECIPES: &[CentrifugeRecipe] = &[
    CentrifugeRecipe { comb: "iron", outputs: OUT_IRON, honey_mb: 50 },
    CentrifugeRecipe { comb: "gold", outputs: OUT_GOLD, honey_mb: 50 },
    CentrifugeRecipe { comb: "copper", outputs: OUT_COPPER, honey_mb: 50 },
    CentrifugeRecipe { comb: "coal", outputs: OUT_COAL, honey_mb: 50 },
    CentrifugeRecipe { comb: "redstone", outputs: OUT_REDSTONE, honey_mb: 50 },
    CentrifugeRecipe { comb: "lapis", outputs: OUT_LAPIS, honey_mb: 50 },
    CentrifugeRecipe { comb: "diamond", outputs: OUT_DIAMOND, honey_mb: 50 },
    CentrifugeRecipe { comb: "emerald", outputs: OUT_EMERALD, honey_mb: 50 },
    CentrifugeRecipe { comb: "amethyst", outputs: OUT_AMETHYST, honey_mb: 50 },
    CentrifugeRecipe { comb: "netherite", outputs: OUT_NETHERITE, honey_mb: 50 },
    CentrifugeRecipe { comb: "quartz", outputs: OUT_QUARTZ, honey_mb: 50 },
    CentrifugeRecipe { comb: "crystalline", outputs: OUT_QUARTZ, honey_mb: 50 },
    CentrifugeRecipe { comb: "draconic", outputs: OUT_DRACONIC, honey_mb: 50 },
    CentrifugeRecipe { comb: "ender", outputs: OUT_ENDER, honey_mb: 50 },
    CentrifugeRecipe { comb: "obsidian", outputs: OUT_OBSIDIAN, honey_mb: 50 },
    CentrifugeRecipe { comb: "prismarine", outputs: OUT_PRISMARINE, honey_mb: 50 },
    CentrifugeRecipe { comb: "slimy", outputs: OUT_SLIMY, honey_mb: 50 },
    CentrifugeRecipe { comb: "powdery", outputs: OUT_POWDERY, honey_mb: 50 },
    CentrifugeRecipe { comb: "ghostly", outputs: OUT_GHOSTLY, honey_mb: 50 },
    CentrifugeRecipe { comb: "bone", outputs: OUT_BONE, honey_mb: 50 },
    CentrifugeRecipe { comb: "blazing", outputs: OUT_BLAZING, honey_mb: 50 },
    CentrifugeRecipe { comb: "breeze", outputs: OUT_BREEZE, honey_mb: 50 },
    CentrifugeRecipe { comb: "experience", outputs: OUT_EXPERIENCE, honey_mb: 50 },
    CentrifugeRecipe { comb: "frosty", outputs: OUT_FROSTY, honey_mb: 50 },
    CentrifugeRecipe { comb: "magmatic", outputs: OUT_MAGMATIC, honey_mb: 50 },
    CentrifugeRecipe { comb: "sculk", outputs: OUT_SCULK, honey_mb: 50 },
    CentrifugeRecipe { comb: "silky", outputs: OUT_SILKY, honey_mb: 50 },
    CentrifugeRecipe { comb: "withered", outputs: OUT_WITHERED, honey_mb: 50 },
    CentrifugeRecipe { comb: "glowing", outputs: OUT_GLOWSTONE, honey_mb: 50 },
];

/// Strip an optional `productivebees:` or `minecraft:` prefix.
fn strip_ns(s: &str) -> &str {
    s.strip_prefix("productivebees:")
        .or_else(|| s.strip_prefix("minecraft:"))
        .unwrap_or(s)
}

/// Look up a centrifuge recipe by comb name (accepts `iron`, `honeycomb_iron`, or `productivebees:honeycomb_iron`).
pub fn lookup_centrifuge(comb_raw: &str) -> Option<&'static CentrifugeRecipe> {
    let short = strip_ns(comb_raw);
    let key = short.strip_prefix("honeycomb_").unwrap_or(short);
    CENTRIFUGE_RECIPES.iter().find(|r| r.comb == key)
}

/// A core bee breeding recipe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeeBreedingRecipe {
    pub parent1: &'static str,
    pub parent2: &'static str,
    pub offspring: &'static str,
    pub chance: f64,
}

pub const BREEDING_RECIPES: &[BeeBreedingRecipe] = &[
    BeeBreedingRecipe { parent1: "crystalline", parent2: "ashy_mining_bee", offspring: "iron", chance: 1.0 },
    BeeBreedingRecipe { parent1: "crystalline", parent2: "mason_bee", offspring: "gold", chance: 1.0 },
    BeeBreedingRecipe { parent1: "crystalline", parent2: "ashy_mining_bee", offspring: "copper", chance: 1.0 },
    BeeBreedingRecipe { parent1: "glowing", parent2: "chocolate_mining_bee", offspring: "redstone", chance: 1.0 },
    BeeBreedingRecipe { parent1: "redstone", parent2: "blue_banded_bee", offspring: "lapis", chance: 1.0 },
    BeeBreedingRecipe { parent1: "ender", parent2: "lapis", offspring: "diamond", chance: 1.0 },
    BeeBreedingRecipe { parent1: "diamond", parent2: "slimy", offspring: "emerald", chance: 1.0 },
    BeeBreedingRecipe { parent1: "emerald", parent2: "lapis", offspring: "experience", chance: 1.0 },
    BeeBreedingRecipe { parent1: "magmatic", parent2: "leafcutter_bee", offspring: "coal", chance: 1.0 },
    BeeBreedingRecipe { parent1: "magmatic", parent2: "nomad_bee", offspring: "blazing", chance: 1.0 },
    BeeBreedingRecipe { parent1: "magmatic", parent2: "water", offspring: "breeze", chance: 1.0 },
    BeeBreedingRecipe { parent1: "lava", parent2: "water", offspring: "obsidian", chance: 1.0 },
    BeeBreedingRecipe { parent1: "reed_bee", parent2: "resin_bee", offspring: "silky", chance: 1.0 },
    BeeBreedingRecipe { parent1: "lead", parent2: "diamond", offspring: "enderium", chance: 1.0 },
    BeeBreedingRecipe { parent1: "iron", parent2: "blazing", offspring: "crimson_iron", chance: 1.0 },
    BeeBreedingRecipe { parent1: "osmium", parent2: "glowing", offspring: "refined_glowstone", chance: 1.0 },
    BeeBreedingRecipe { parent1: "osmium", parent2: "obsidian", offspring: "refined_obsidian", chance: 1.0 },
];

/// Look up breeding results for two parents (order-independent).
pub fn lookup_breeding(a_raw: &str, b_raw: &str) -> Vec<&'static BeeBreedingRecipe> {
    let a = strip_ns(a_raw);
    let b = strip_ns(b_raw);
    BREEDING_RECIPES
        .iter()
        .filter(|r| (r.parent1 == a && r.parent2 == b) || (r.parent1 == b && r.parent2 == a))
        .collect()
}

/// Core bee conversion recipe (feeding a bee an item transforms its species).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeeConversionRecipe {
    pub source: &'static str,
    pub item: &'static str,
    pub result: &'static str,
    pub chance: f64,
}

pub const CONVERSION_RECIPES: &[BeeConversionRecipe] = &[
    BeeConversionRecipe { source: "diamond", item: "minecraft:netherite_ingot", result: "netherite", chance: 1.0 },
    BeeConversionRecipe { source: "iron", item: "minecraft:amethyst_block", result: "amethyst", chance: 1.0 },
    BeeConversionRecipe { source: "magmatic", item: "minecraft:wither_skeleton_skull", result: "withered", chance: 0.40 },
    BeeConversionRecipe { source: "crystalline", item: "minecraft:ender_pearl", result: "ender", chance: 0.40 },
    BeeConversionRecipe { source: "mason_bee", item: "minecraft:prismarine", result: "prismarine", chance: 0.50 },
];

pub fn lookup_conversion(source_raw: &str, item_id: &str) -> Option<&'static BeeConversionRecipe> {
    let s = source_raw.strip_prefix("productivebees:").unwrap_or(source_raw);
    CONVERSION_RECIPES
        .iter()
        .find(|r| r.source == s && r.item == item_id)
}
