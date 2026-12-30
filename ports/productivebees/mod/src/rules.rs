//! Pure domain rules, registry catalogs, and command specs for Productive Bees.
//!
//! Zero Horizon types — unit-tested directly in `tests/logic/`.

#[path = "bees.rs"]
pub mod bees;
#[path = "genetics.rs"]
pub mod genetics;
#[path = "machines.rs"]
pub mod machines;
#[path = "recipes.rs"]
pub mod recipes;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "productivebees";

/// Validates a namespaced or bare lowercase Horizon identifier.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

/// Vanilla wood types with Advanced Beehives, Expansion Boxes, and Canvas variants.
pub const VANILLA_WOODS: &[&str] = &[
    "oak", "spruce", "birch", "jungle", "acacia", "dark_oak", "mangrove", "cherry", "bamboo",
    "crimson", "warped",
];

/// Vanilla dye colors for dyed Petrified Honey blocks.
pub const DYE_COLORS: &[&str] = &[
    "white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray", "light_gray",
    "cyan", "purple", "blue", "brown", "green", "red", "black",
];

/// Block declaration metadata (name, vanilla template, sounds block id, hardness).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlockDef {
    pub path: &'static str,
    pub template: &'static str,
    pub sounds: &'static str,
    pub hardness: f32,
}

/// Core non-wood Productive Bees blocks (all backed by upstream jar blockstates & models).
pub const CORE_BLOCKS: &[BlockDef] = &[
    // Hives
    BlockDef { path: "dragon_egg_hive", template: "minecraft:stone", sounds: "minecraft:stone", hardness: 3.0 },
    BlockDef { path: "bamboo_hive", template: "minecraft:bamboo_block", sounds: "minecraft:bamboo_planks", hardness: 1.0 },
    // Machines
    BlockDef { path: "centrifuge", template: "minecraft:iron_block", sounds: "minecraft:iron_block", hardness: 2.0 },
    BlockDef { path: "powered_centrifuge", template: "minecraft:iron_block", sounds: "minecraft:iron_block", hardness: 2.5 },
    BlockDef { path: "heated_centrifuge", template: "minecraft:iron_block", sounds: "minecraft:iron_block", hardness: 3.0 },
    BlockDef { path: "breeding_chamber", template: "minecraft:iron_block", sounds: "minecraft:iron_block", hardness: 2.5 },
    BlockDef { path: "incubator", template: "minecraft:iron_block", sounds: "minecraft:iron_block", hardness: 2.5 },
    BlockDef { path: "honey_generator", template: "minecraft:iron_block", sounds: "minecraft:iron_block", hardness: 2.5 },
    BlockDef { path: "bottler", template: "minecraft:iron_block", sounds: "minecraft:iron_block", hardness: 2.0 },
    BlockDef { path: "catcher", template: "minecraft:oak_planks", sounds: "minecraft:oak_planks", hardness: 1.5 },
    BlockDef { path: "feeder", template: "minecraft:oak_slab", sounds: "minecraft:oak_planks", hardness: 1.0 },
    BlockDef { path: "gene_indexer", template: "minecraft:iron_block", sounds: "minecraft:iron_block", hardness: 2.5 },
    BlockDef { path: "cryo_stasis", template: "minecraft:iron_block", sounds: "minecraft:iron_block", hardness: 2.5 },
    // Decorative / resource blocks
    BlockDef { path: "amber", template: "minecraft:honey_block", sounds: "minecraft:glass", hardness: 1.0 },
    BlockDef { path: "wax_block", template: "minecraft:honeycomb_block", sounds: "minecraft:honeycomb_block", hardness: 0.6 },
    BlockDef { path: "petrified_honey", template: "minecraft:stone", sounds: "minecraft:stone", hardness: 1.5 },
    BlockDef { path: "inactive_dragon_egg", template: "minecraft:dragon_egg", sounds: "minecraft:stone", hardness: 3.0 },
    BlockDef { path: "quartz_netherrack", template: "minecraft:netherrack", sounds: "minecraft:netherrack", hardness: 0.4 },
    BlockDef { path: "jar_oak", template: "minecraft:glass", sounds: "minecraft:glass", hardness: 0.5 },
    BlockDef { path: "comb_powdery", template: "minecraft:honeycomb_block", sounds: "minecraft:honeycomb_block", hardness: 0.6 },
    BlockDef { path: "comb_ghostly", template: "minecraft:honeycomb_block", sounds: "minecraft:honeycomb_block", hardness: 0.6 },
    BlockDef { path: "comb_milky", template: "minecraft:honeycomb_block", sounds: "minecraft:honeycomb_block", hardness: 0.6 },
    // Solitary nests
    BlockDef { path: "oak_wood_nest", template: "minecraft:oak_log", sounds: "minecraft:oak_log", hardness: 2.0 },
    BlockDef { path: "spruce_wood_nest", template: "minecraft:spruce_log", sounds: "minecraft:spruce_log", hardness: 2.0 },
    BlockDef { path: "birch_wood_nest", template: "minecraft:birch_log", sounds: "minecraft:birch_log", hardness: 2.0 },
    BlockDef { path: "jungle_wood_nest", template: "minecraft:jungle_log", sounds: "minecraft:jungle_log", hardness: 2.0 },
    BlockDef { path: "acacia_wood_nest", template: "minecraft:acacia_log", sounds: "minecraft:acacia_log", hardness: 2.0 },
    BlockDef { path: "dark_oak_wood_nest", template: "minecraft:dark_oak_log", sounds: "minecraft:dark_oak_log", hardness: 2.0 },
    BlockDef { path: "cherry_wood_nest", template: "minecraft:cherry_log", sounds: "minecraft:cherry_log", hardness: 2.0 },
    BlockDef { path: "mangrove_wood_nest", template: "minecraft:mangrove_log", sounds: "minecraft:mangrove_log", hardness: 2.0 },
    BlockDef { path: "stone_nest", template: "minecraft:stone", sounds: "minecraft:stone", hardness: 1.5 },
    BlockDef { path: "coarse_dirt_nest", template: "minecraft:coarse_dirt", sounds: "minecraft:coarse_dirt", hardness: 0.5 },
    BlockDef { path: "sand_nest", template: "minecraft:sand", sounds: "minecraft:sand", hardness: 0.5 },
    BlockDef { path: "snow_nest", template: "minecraft:snow_block", sounds: "minecraft:snow_block", hardness: 0.2 },
    BlockDef { path: "gravel_nest", template: "minecraft:gravel", sounds: "minecraft:gravel", hardness: 0.6 },
    BlockDef { path: "sugar_cane_nest", template: "minecraft:bamboo_block", sounds: "minecraft:grass_block", hardness: 0.5 },
    BlockDef { path: "slimy_nest", template: "minecraft:slime_block", sounds: "minecraft:slime_block", hardness: 0.4 },
    BlockDef { path: "glowstone_nest", template: "minecraft:glowstone", sounds: "minecraft:glowstone", hardness: 0.3 },
    BlockDef { path: "soul_sand_nest", template: "minecraft:soul_sand", sounds: "minecraft:soul_sand", hardness: 0.5 },
    BlockDef { path: "nether_quartz_nest", template: "minecraft:netherrack", sounds: "minecraft:netherrack", hardness: 0.8 },
    BlockDef { path: "nether_brick_nest", template: "minecraft:nether_bricks", sounds: "minecraft:nether_bricks", hardness: 2.0 },
    BlockDef { path: "nether_gold_nest", template: "minecraft:nether_gold_ore", sounds: "minecraft:nether_gold_ore", hardness: 2.0 },
    BlockDef { path: "end_stone_nest", template: "minecraft:end_stone", sounds: "minecraft:end_stone", hardness: 3.0 },
    BlockDef { path: "obsidian_nest", template: "minecraft:obsidian", sounds: "minecraft:obsidian", hardness: 10.0 },
    BlockDef { path: "bumble_bee_nest", template: "minecraft:hay_block", sounds: "minecraft:grass_block", hardness: 0.6 },
    BlockDef { path: "sugarbag_nest", template: "minecraft:beehive", sounds: "minecraft:oak_planks", hardness: 0.6 },
    BlockDef { path: "crimson_bee_nest", template: "minecraft:beehive", sounds: "minecraft:crimson_planks", hardness: 0.8 },
    BlockDef { path: "warped_bee_nest", template: "minecraft:beehive", sounds: "minecraft:warped_planks", hardness: 0.8 },
];

/// Item declaration metadata (path, vanilla template, max stack size).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemDef {
    pub path: &'static str,
    pub template: &'static str,
    pub max_stack: u8,
}

/// Core Productive Bees items & upgrades.
pub const CORE_ITEMS: &[ItemDef] = &[
    ItemDef { path: "bee_cage", template: "minecraft:glass_bottle", max_stack: 16 },
    ItemDef { path: "sturdy_bee_cage", template: "minecraft:glass_bottle", max_stack: 1 },
    ItemDef { path: "honey_treat", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "treat_on_a_stick", template: "minecraft:carrot_on_a_stick", max_stack: 1 },
    ItemDef { path: "bee_bomb", template: "minecraft:egg", max_stack: 1 },
    ItemDef { path: "bee_bomb_angry", template: "minecraft:egg", max_stack: 1 },
    ItemDef { path: "nest_locator", template: "minecraft:compass", max_stack: 1 },
    ItemDef { path: "gene", template: "minecraft:paper", max_stack: 64 },
    ItemDef { path: "gene_bottle", template: "minecraft:glass_bottle", max_stack: 16 },
    ItemDef { path: "wax", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honey_bucket", template: "minecraft:milk_bucket", max_stack: 1 },
    ItemDef { path: "milk_bottle", template: "minecraft:honey_bottle", max_stack: 16 },
    ItemDef { path: "draconic_dust", template: "minecraft:glowstone_dust", max_stack: 64 },
    ItemDef { path: "draconic_chunk", template: "minecraft:obsidian", max_stack: 64 },
    ItemDef { path: "obsidian_shard", template: "minecraft:flint", max_stack: 64 },
    ItemDef { path: "wither_skull_chip", template: "minecraft:coal", max_stack: 64 },
    ItemDef { path: "stone_chip", template: "minecraft:flint", max_stack: 64 },
    ItemDef { path: "wood_chip", template: "minecraft:stick", max_stack: 64 },
    ItemDef { path: "sugarbag_honeycomb", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "bee_nest_diamond_helmet", template: "minecraft:diamond_helmet", max_stack: 1 },
    // Honeycombs
    ItemDef { path: "configurable_honeycomb", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_powdery", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_ghostly", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_milky", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_bone", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_amber", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_bronze", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_cobalt", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_chocolate", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_allthemodium", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_iron", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_gold", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_copper", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_coal", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_redstone", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_lapis", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_diamond", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_emerald", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_amethyst", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_netherite", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_crystalline", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_draconic", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_ender", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_obsidian", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_prismarine", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_slimy", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_blazing", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_breeze", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_experience", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_frosty", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_magmatic", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_sculk", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_silky", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_withered", template: "minecraft:honeycomb", max_stack: 64 },
    ItemDef { path: "honeycomb_glowing", template: "minecraft:honeycomb", max_stack: 64 },
    // Upgrades (ProductiveLib nested inside Productive Bees)
    ItemDef { path: "upgrade_base", template: "minecraft:paper", max_stack: 64 },
    ItemDef { path: "upgrade_productivity", template: "minecraft:paper", max_stack: 16 },
    ItemDef { path: "upgrade_productivity_2", template: "minecraft:paper", max_stack: 16 },
    ItemDef { path: "upgrade_productivity_3", template: "minecraft:paper", max_stack: 16 },
    ItemDef { path: "upgrade_productivity_4", template: "minecraft:paper", max_stack: 16 },
    ItemDef { path: "upgrade_time", template: "minecraft:paper", max_stack: 16 },
    ItemDef { path: "upgrade_time_2", template: "minecraft:paper", max_stack: 16 },
    ItemDef { path: "upgrade_simulator", template: "minecraft:paper", max_stack: 16 },
    ItemDef { path: "upgrade_block", template: "minecraft:paper", max_stack: 16 },
    ItemDef { path: "upgrade_range", template: "minecraft:paper", max_stack: 16 },
    ItemDef { path: "upgrade_child", template: "minecraft:paper", max_stack: 16 },
    ItemDef { path: "upgrade_adult", template: "minecraft:paper", max_stack: 16 },
    ItemDef { path: "upgrade_stability", template: "minecraft:paper", max_stack: 16 },
    ItemDef { path: "upgrade_gene_sampler", template: "minecraft:paper", max_stack: 16 },
    ItemDef { path: "upgrade_anti_teleport", template: "minecraft:paper", max_stack: 16 },
    ItemDef { path: "upgrade_entity_filter", template: "minecraft:paper", max_stack: 16 },
    ItemDef { path: "upgrade_pollen_sieve", template: "minecraft:paper", max_stack: 16 },
    ItemDef { path: "upgrade_biome", template: "minecraft:paper", max_stack: 16 },
];

/// Command syntax strings registered via `RegisterCommandsEvent`.
/// Uses Horizon 0342a42 typed placeholders (`<name:id>`, `<name:integer>`).
pub const COMMANDS: &[&str] = &[
    "productivebees info",
    "productivebees stats",
    "productivebees bee list",
    "productivebees bee info <species:id>",
    "productivebees recipe centrifuge <comb:id>",
    "productivebees recipe breed <parent_a:id> <parent_b:id>",
    "productivebees hive calc <time_upgrades:integer> <prod_tier:integer>",
    "productivebees gene info <attribute:id> <value:id>",
    "productivebees nest locate",
];

/// Returns true if a block id belongs to Productive Bees' advanced beehives.
pub fn is_advanced_hive(block_id: &str) -> bool {
    let short = block_id.strip_prefix("productivebees:").unwrap_or(block_id);
    (short.starts_with("advanced_") && short.ends_with("_beehive"))
        || short == "dragon_egg_hive"
        || short == "bamboo_hive"
}

/// Returns true if a block id is a Productive Bees expansion box.
pub fn is_expansion_box(block_id: &str) -> bool {
    let short = block_id.strip_prefix("productivebees:").unwrap_or(block_id);
    short.starts_with("expansion_box_")
}

/// Returns true if a block id is a Productive Bees solitary nest.
pub fn is_solitary_nest(block_id: &str) -> bool {
    let short = block_id.strip_prefix("productivebees:").unwrap_or(block_id);
    short.ends_with("_nest")
}

/// Total number of blocks declared by this mod (vanilla woods × 4 + dye colors + CORE_BLOCKS).
pub const fn total_declared_blocks() -> usize {
    VANILLA_WOODS.len() * 4 + DYE_COLORS.len() + CORE_BLOCKS.len()
}

/// Total number of items declared by this mod.
pub const fn total_declared_items() -> usize {
    CORE_ITEMS.len()
}

/// Format `/productivebees info` summary.
pub fn format_info() -> String {
    format!(
        "Productive Bees (Horizon clean-room port): {} bees, {} blocks, {} items, {} centrifuge recipes, {} breeding recipes | timeInHive={}t centrifuge={}t powered={}t",
        bees::BEE_SPECIES.len(),
        total_declared_blocks(),
        total_declared_items(),
        recipes::CENTRIFUGE_RECIPES.len(),
        recipes::BREEDING_RECIPES.len(),
        genetics::config::TIME_IN_HIVE,
        genetics::config::CENTRIFUGE_PROCESSING_TIME,
        genetics::config::CENTRIFUGE_POWERED_PROCESSING_TIME,
    )
}

/// Format `/productivebees bee info <species>`.
pub fn format_bee_info(species: &str) -> String {
    let Some(b) = bees::bee_by_id(species) else {
        return format!("Unknown bee species: {species}");
    };
    let comb = bees::comb_id_for_bee(b.id).unwrap_or_else(|| "none".to_string());
    format!(
        "{} (productivebees:{}) | flower={} nest={} comb={} selfbreed={} fireproof={} draconic={} | prod={} end={} temper={} behavior={} weather={}",
        b.name,
        b.id,
        if b.flower.is_empty() { "any" } else { b.flower },
        if b.nest.is_empty() { "none" } else { b.nest },
        comb,
        b.selfbreed,
        b.fireproof,
        b.draconic,
        b.genome.productivity.name(),
        b.genome.endurance.name(),
        b.genome.temper.name(),
        b.genome.behavior.name(),
        b.genome.weather_tolerance.name(),
    )
}

/// Format `/productivebees recipe centrifuge <comb>`.
pub fn format_centrifuge_recipe(comb: &str) -> String {
    let Some(r) = recipes::lookup_centrifuge(comb) else {
        return format!("No centrifuge recipe for comb: {comb}");
    };
    let outs: Vec<String> = r
        .outputs
        .iter()
        .map(|o| {
            let amt = if o.min == o.max {
                format!("{}", o.min)
            } else {
                format!("{}-{}", o.min, o.max)
            };
            format!("{}x {} ({:.1}%)", amt, o.item, o.chance * 100.0)
        })
        .collect();
    format!(
        "Centrifuge honeycomb_{}: {} | honey={}mB",
        r.comb,
        outs.join(", "),
        r.honey_mb
    )
}

/// Format `/productivebees recipe breed <a> <b>`.
pub fn format_breeding_recipe(a: &str, b: &str) -> String {
    let matches = recipes::lookup_breeding(a, b);
    if matches.is_empty() {
        return format!("No breeding recipe for {a} + {b}");
    }
    let parts: Vec<String> = matches
        .iter()
        .map(|r| format!("{} ({:.0}%)", r.offspring, r.chance * 100.0))
        .collect();
    format!("Breeding {a} + {b} -> {}", parts.join(", "))
}

/// Format `/productivebees hive calc <time_upgrades> <prod_tier>`.
pub fn format_hive_calc(time_upgrades: i32, prod_tier: i32) -> String {
    let mut upgs = Vec::new();
    let t = time_upgrades.clamp(0, 4) as usize;
    for _ in 0..t {
        upgs.push(machines::UpgradeKind::Time);
    }
    match prod_tier {
        1 => upgs.push(machines::UpgradeKind::ProductivityAlpha),
        2 => upgs.push(machines::UpgradeKind::ProductivityBeta),
        3 => upgs.push(machines::UpgradeKind::ProductivityGamma),
        4 => upgs.push(machines::UpgradeKind::ProductivityOmega),
        _ => {}
    }
    let ticks = machines::hive_time_in_hive(genetics::config::TIME_IN_HIVE, &upgs);
    let mult = machines::hive_productivity_multiplier(&upgs);
    let sim = machines::hive_has_simulator(&upgs);
    let blk = machines::hive_is_block_mode(&upgs);
    format!(
        "Hive calc (time_upg={}, prod_tier={}): cycle={}t ({:.1}s), mult={:.2}x, sim={}, block_mode={}",
        t,
        prod_tier.clamp(0, 4),
        ticks,
        ticks as f64 / 20.0,
        mult,
        sim,
        blk
    )
}
