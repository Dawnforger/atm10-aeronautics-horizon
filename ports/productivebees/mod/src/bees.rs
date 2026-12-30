//! Pure-Rust catalog of core Productive Bees species.
//!
//! Colors, flowers, nests, flags, and default attributes match Productive Bees 1.21.1-13.14.0.
//! Zero Horizon types — unit-tested directly in `tests/logic/`.

use super::genetics::{BeeGenome, Behavior, Endurance, Productivity, Temper, WeatherTolerance};

/// Static specification of a Productive Bees species.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BeeSpec {
    /// Short species id (without namespace), e.g. `"diamond"`.
    pub id: &'static str,
    /// Display name used in clean-room logs and commands.
    pub name: &'static str,
    /// Primary hex tint (`0xRRGGBB`).
    pub primary_color: u32,
    /// Secondary hex tint (`0xRRGGBB`).
    pub secondary_color: u32,
    /// Required flower block or tag, empty if none.
    pub flower: &'static str,
    /// Preferred solitary nest tag, empty if none.
    pub nest: &'static str,
    /// Whether the species produces a honeycomb.
    pub create_comb: bool,
    /// Whether two bees of this species can breed with themselves.
    pub selfbreed: bool,
    /// Whether this species is immune to fire/lava.
    pub fireproof: bool,
    /// Whether this species requires a Dragon Egg Hive to harvest breath.
    pub draconic: bool,
    /// Default attribute genome.
    pub genome: BeeGenome,
}

const fn g(
    productivity: Productivity,
    endurance: Endurance,
    temper: Temper,
    behavior: Behavior,
    weather_tolerance: WeatherTolerance,
) -> BeeGenome {
    BeeGenome {
        productivity,
        endurance,
        temper,
        behavior,
        weather_tolerance,
    }
}

const DEFAULT_G: BeeGenome = g(
    Productivity::Normal,
    Endurance::Normal,
    Temper::Normal,
    Behavior::Diurnal,
    WeatherTolerance::None,
);

/// Core Productive Bees species matching ATM10 Aeronautics / Productive Bees 1.21.1-13.14.0.
pub const BEE_SPECIES: &[BeeSpec] = &[
    // --- Solitary / starter bees ---
    BeeSpec { id: "ashy_mining_bee", name: "Ashy Mining Bee", primary_color: 0xb0aba5, secondary_color: 0x3b3530, flower: "minecraft:flowers", nest: "productivebees:nests/dirt_nests", create_comb: false, selfbreed: false, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Passive, Behavior::Diurnal, WeatherTolerance::None) },
    BeeSpec { id: "blue_banded_bee", name: "Blue Banded Bee", primary_color: 0x4580b5, secondary_color: 0x262626, flower: "minecraft:flowers", nest: "productivebees:nests/dirt_nests", create_comb: false, selfbreed: false, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Passive, Behavior::Diurnal, WeatherTolerance::None) },
    BeeSpec { id: "bumble_bee", name: "Bumble Bee", primary_color: 0xf4c430, secondary_color: 0x1a1a1a, flower: "minecraft:flowers", nest: "productivebees:nests/bumble_bee_nests", create_comb: false, selfbreed: true, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Medium, Temper::Passive, Behavior::Diurnal, WeatherTolerance::Rain) },
    BeeSpec { id: "chocolate_mining_bee", name: "Chocolate Mining Bee", primary_color: 0x6b3e26, secondary_color: 0x2e1a10, flower: "minecraft:flowers", nest: "productivebees:nests/sand_nests", create_comb: false, selfbreed: false, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Passive, Behavior::Diurnal, WeatherTolerance::None) },
    BeeSpec { id: "leafcutter_bee", name: "Leafcutter Bee", primary_color: 0x7a7a6e, secondary_color: 0x3d3d35, flower: "minecraft:leaves", nest: "productivebees:nests/wood_nests", create_comb: false, selfbreed: false, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Passive, Behavior::Diurnal, WeatherTolerance::None) },
    BeeSpec { id: "mason_bee", name: "Mason Bee", primary_color: 0x4a5d6e, secondary_color: 0x1e242b, flower: "minecraft:flowers", nest: "productivebees:nests/stone_nests", create_comb: false, selfbreed: false, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Passive, Behavior::Diurnal, WeatherTolerance::None) },
    BeeSpec { id: "nomad_bee", name: "Nomad Bee", primary_color: 0xd19a47, secondary_color: 0x3d2212, flower: "minecraft:flowers", nest: "productivebees:nests/sand_nests", create_comb: false, selfbreed: false, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Passive, Behavior::Diurnal, WeatherTolerance::None) },
    BeeSpec { id: "reed_bee", name: "Reed Bee", primary_color: 0x8ea66d, secondary_color: 0x3c4a2b, flower: "minecraft:sugar_cane", nest: "productivebees:nests/reed_nests", create_comb: false, selfbreed: false, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Passive, Behavior::Diurnal, WeatherTolerance::Rain) },
    BeeSpec { id: "resin_bee", name: "Resin Bee", primary_color: 0xc97d28, secondary_color: 0x2b1b0c, flower: "minecraft:logs", nest: "productivebees:nests/wood_nests", create_comb: false, selfbreed: false, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Passive, Behavior::Diurnal, WeatherTolerance::None) },
    BeeSpec { id: "sweat_bee", name: "Sweat Bee", primary_color: 0x40a36f, secondary_color: 0x1d3b2c, flower: "minecraft:flowers", nest: "productivebees:nests/snow_nests", create_comb: false, selfbreed: false, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Passive, Behavior::Diurnal, WeatherTolerance::Any) },
    BeeSpec { id: "green_carpenter_bee", name: "Green Carpenter Bee", primary_color: 0x2f9147, secondary_color: 0x183d22, flower: "minecraft:flowers", nest: "productivebees:nests/wood_nests", create_comb: false, selfbreed: false, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Passive, Behavior::Diurnal, WeatherTolerance::None) },
    BeeSpec { id: "yellow_black_carpenter_bee", name: "Yellow Carpenter Bee", primary_color: 0xdcb937, secondary_color: 0x1a1a1a, flower: "minecraft:flowers", nest: "productivebees:nests/wood_nests", create_comb: false, selfbreed: false, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Passive, Behavior::Diurnal, WeatherTolerance::None) },
    BeeSpec { id: "digger_bee", name: "Digger Bee", primary_color: 0x8a7560, secondary_color: 0x3b3127, flower: "minecraft:flowers", nest: "productivebees:nests/gravel_nests", create_comb: false, selfbreed: false, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "neon_cuckoo_bee", name: "Neon Cuckoo Bee", primary_color: 0x25a9e0, secondary_color: 0x121212, flower: "minecraft:flowers", nest: "productivebees:nests/dirt_nests", create_comb: false, selfbreed: false, fireproof: false, draconic: false, genome: DEFAULT_G },

    // --- Vanilla worker bees ---
    BeeSpec { id: "collector_bee", name: "Collector Bee", primary_color: 0xc29246, secondary_color: 0x5c3c12, flower: "minecraft:flowers", nest: "", create_comb: false, selfbreed: false, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "farmer_bee", name: "Farmer Bee", primary_color: 0x8c7032, secondary_color: 0x3e5225, flower: "minecraft:crops", nest: "", create_comb: false, selfbreed: false, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "hoarder_bee", name: "Hoarder Bee", primary_color: 0xa6834b, secondary_color: 0x453118, flower: "minecraft:flowers", nest: "", create_comb: false, selfbreed: false, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "lumber_bee", name: "Lumber Bee", primary_color: 0x7d5836, secondary_color: 0x382515, flower: "minecraft:logs", nest: "", create_comb: false, selfbreed: false, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "quarry_bee", name: "Quarry Bee", primary_color: 0x7a7f82, secondary_color: 0x3d4042, flower: "minecraft:stone", nest: "", create_comb: false, selfbreed: false, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "rancher_bee", name: "Rancher Bee", primary_color: 0xe6e6e6, secondary_color: 0x5e412f, flower: "minecraft:flowers", nest: "", create_comb: false, selfbreed: false, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "dye_bee", name: "Dye Bee", primary_color: 0xd94cb8, secondary_color: 0x3bc2d9, flower: "minecraft:flowers", nest: "", create_comb: false, selfbreed: false, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "cupid_bee", name: "CuBee", primary_color: 0xff80aa, secondary_color: 0xffe6f0, flower: "minecraft:flowers", nest: "", create_comb: false, selfbreed: false, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Passive, Behavior::Diurnal, WeatherTolerance::None) },
    BeeSpec { id: "creeper_bee", name: "CreeBee", primary_color: 0x4ea83e, secondary_color: 0x1e3819, flower: "minecraft:flowers", nest: "", create_comb: true, selfbreed: false, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Aggressive, Behavior::Diurnal, WeatherTolerance::None) },

    // --- Core vanilla resource & special bees (exact jar stats) ---
    BeeSpec { id: "coal", name: "Coal Bee", primary_color: 0x222525, secondary_color: 0x804f40, flower: "c:storage_blocks/coal", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "iron", name: "Iron Bee", primary_color: 0xcdcdcd, secondary_color: 0x804f40, flower: "productivebees:flowers/ferric", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "gold", name: "Gold Bee", primary_color: 0xfcd979, secondary_color: 0x804f40, flower: "productivebees:flowers/gilded", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Weak, Temper::Normal, Behavior::Diurnal, WeatherTolerance::None) },
    BeeSpec { id: "copper", name: "Copper Bee", primary_color: 0xf48702, secondary_color: 0x804f40, flower: "productivebees:flowers/cupric", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "redstone", name: "Redstone Bee", primary_color: 0xd03621, secondary_color: 0x804f40, flower: "c:storage_blocks/redstone", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "lapis", name: "Lapis Bee", primary_color: 0x2659ab, secondary_color: 0x804f40, flower: "c:storage_blocks/lapis", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "diamond", name: "Diamond Bee", primary_color: 0x3ddfe1, secondary_color: 0x804f40, flower: "productivebees:flowers/diamond", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Medium, Temper::Normal, Behavior::Diurnal, WeatherTolerance::None) },
    BeeSpec { id: "emerald", name: "Emerald Bee", primary_color: 0x26ac43, secondary_color: 0x804f40, flower: "productivebees:flowers/emerald", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "amethyst", name: "Amethyst Bee", primary_color: 0x7217c4, secondary_color: 0x064f2c, flower: "productivebees:flowers/amethyst", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "netherite", name: "Netherite Bee", primary_color: 0x4d494d, secondary_color: 0x804f40, flower: "c:storage_blocks/netherite", nest: "", create_comb: true, selfbreed: true, fireproof: true, draconic: false, genome: g(Productivity::Normal, Endurance::Medium, Temper::Normal, Behavior::Diurnal, WeatherTolerance::None) },
    BeeSpec { id: "crystalline", name: "Crystalline Bee", primary_color: 0xede5dd, secondary_color: 0x804f40, flower: "c:storage_blocks/quartz", nest: "productivebees:nests/quartz_nests", create_comb: true, selfbreed: true, fireproof: true, draconic: false, genome: g(Productivity::Normal, Endurance::Medium, Temper::Normal, Behavior::Nocturnal, WeatherTolerance::None) },
    BeeSpec { id: "glowing", name: "Glowing Bee", primary_color: 0xfad87d, secondary_color: 0x5f2525, flower: "minecraft:glowstone", nest: "productivebees:nests/glowstone_nests", create_comb: true, selfbreed: true, fireproof: true, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Normal, Behavior::Nocturnal, WeatherTolerance::None) },
    BeeSpec { id: "draconic", name: "Draconic Bee", primary_color: 0x1c1c1c, secondary_color: 0x5f2525, flower: "productivebees:flowers/draconic", nest: "productivebees:nests/draconic_nests", create_comb: true, selfbreed: true, fireproof: true, draconic: true, genome: g(Productivity::Normal, Endurance::Strong, Temper::Aggressive, Behavior::Diurnal, WeatherTolerance::None) },
    BeeSpec { id: "ender", name: "Ender Bee", primary_color: 0x161616, secondary_color: 0x623875, flower: "productivebees:flowers/ender", nest: "productivebees:nests/end_nests", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "experience", name: "Experience Bee", primary_color: 0x00fc1a, secondary_color: 0x884739, flower: "c:bookshelves", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "frosty", name: "Frosty Bee", primary_color: 0xffffff, secondary_color: 0x228b22, flower: "productivebees:flowers/frozen", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "ghostly", name: "Ghostly Bee", primary_color: 0xeeeeee, secondary_color: 0x888888, flower: "productivebees:flowers/souled", nest: "productivebees:nests/soul_sand_nests", create_comb: false, selfbreed: true, fireproof: true, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Normal, Behavior::Nocturnal, WeatherTolerance::None) },
    BeeSpec { id: "lava", name: "Lava Bee", primary_color: 0xd56c1a, secondary_color: 0x000000, flower: "", nest: "", create_comb: true, selfbreed: true, fireproof: true, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "magmatic", name: "Magmatic Bee", primary_color: 0xd06a1b, secondary_color: 0x100000, flower: "productivebees:flowers/magmatic", nest: "productivebees:nests/nether_brick_nests", create_comb: true, selfbreed: true, fireproof: true, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "blazing", name: "Blazing Bee", primary_color: 0xfcd979, secondary_color: 0x5c2400, flower: "minecraft:magma_block", nest: "", create_comb: true, selfbreed: true, fireproof: true, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Aggressive, Behavior::Diurnal, WeatherTolerance::None) },
    BeeSpec { id: "breeze", name: "Breeze Bee", primary_color: 0x2b425e, secondary_color: 0x686394, flower: "", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "obsidian", name: "Obsidian Bee", primary_color: 0x3b2754, secondary_color: 0x06030b, flower: "c:obsidians", nest: "", create_comb: true, selfbreed: true, fireproof: true, draconic: false, genome: g(Productivity::Normal, Endurance::Strong, Temper::Normal, Behavior::Diurnal, WeatherTolerance::None) },
    BeeSpec { id: "prismarine", name: "Prismarine Bee", primary_color: 0x79b7ab, secondary_color: 0x315041, flower: "productivebees:flowers/prismarine", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: g(Productivity::Medium, Endurance::Normal, Temper::Hostile, Behavior::Diurnal, WeatherTolerance::Any) },
    BeeSpec { id: "sculk", name: "Sculk Bee", primary_color: 0x141414, secondary_color: 0x0f7582, flower: "minecraft:sculk_shrieker", nest: "", create_comb: true, selfbreed: false, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Aggressive, Behavior::Nocturnal, WeatherTolerance::None) },
    BeeSpec { id: "silky", name: "Silky Bee", primary_color: 0xffffff, secondary_color: 0x228b22, flower: "minecraft:cobweb", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "skeletal", name: "Skeletal Bee", primary_color: 0xc1c1c1, secondary_color: 0xc1c1c1, flower: "minecraft:bone_block", nest: "", create_comb: true, selfbreed: false, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Normal, Behavior::Nocturnal, WeatherTolerance::None) },
    BeeSpec { id: "slimy", name: "Slimy Bee", primary_color: 0x2ff757, secondary_color: 0x623875, flower: "productivebees:flowers/swamp", nest: "productivebees:nests/slimy_nests", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Passive, Behavior::Diurnal, WeatherTolerance::None) },
    BeeSpec { id: "sponge", name: "Sponge Bee", primary_color: 0xcccc4c, secondary_color: 0x9c8c3c, flower: "minecraft:sponge", nest: "", create_comb: false, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "sugarbag", name: "Sugarbag Bee", primary_color: 0x000000, secondary_color: 0x623875, flower: "minecraft:sugar_cane", nest: "productivebees:nests/sugarbag_nests", create_comb: false, selfbreed: true, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Passive, Behavior::Diurnal, WeatherTolerance::None) },
    BeeSpec { id: "withered", name: "Withered Bee", primary_color: 0x141414, secondary_color: 0x141414, flower: "productivebees:flowers/wither", nest: "", create_comb: true, selfbreed: false, fireproof: true, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Aggressive, Behavior::Nocturnal, WeatherTolerance::None) },
    BeeSpec { id: "zombie", name: "ZomBee", primary_color: 0x796565, secondary_color: 0x45543c, flower: "minecraft:flowers", nest: "", create_comb: true, selfbreed: false, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Aggressive, Behavior::Nocturnal, WeatherTolerance::None) },
    BeeSpec { id: "amber", name: "Amber Bee", primary_color: 0xfa9310, secondary_color: 0x064f2c, flower: "!productivebees:bee_encase_blacklist", nest: "", create_comb: false, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "wanna", name: "WannaBee", primary_color: 0x3b2754, secondary_color: 0x06030b, flower: "productivebees:amber", nest: "", create_comb: false, selfbreed: true, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Strong, Temper::Normal, Behavior::Diurnal, WeatherTolerance::None) },
    BeeSpec { id: "butcher", name: "Butcher Bee", primary_color: 0x852315, secondary_color: 0xdd9283, flower: "productivebees:animals", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "kamikaz", name: "KamikazBee", primary_color: 0xffff00, secondary_color: 0x000001, flower: "minecraft:flowers", nest: "", create_comb: false, selfbreed: false, fireproof: false, draconic: false, genome: g(Productivity::VeryHigh, Endurance::Weak, Temper::Hostile, Behavior::Diurnal, WeatherTolerance::None) },
    BeeSpec { id: "water", name: "Water Bee", primary_color: 0x4977f5, secondary_color: 0x232b3d, flower: "minecraft:water", nest: "", create_comb: false, selfbreed: true, fireproof: false, draconic: false, genome: g(Productivity::Normal, Endurance::Normal, Temper::Passive, Behavior::Diurnal, WeatherTolerance::Any) },

    // --- Common modded metals / alloys / ATM tier ---
    BeeSpec { id: "tin", name: "Tin Bee", primary_color: 0x9abdd6, secondary_color: 0x804f40, flower: "c:storage_blocks/tin", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "lead", name: "Lead Bee", primary_color: 0x677193, secondary_color: 0x804f40, flower: "c:storage_blocks/lead", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "silver", name: "Silver Bee", primary_color: 0xa9dbe5, secondary_color: 0x804f40, flower: "c:storage_blocks/silver", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "nickel", name: "Nickel Bee", primary_color: 0xd8cc93, secondary_color: 0x804f40, flower: "c:storage_blocks/nickel", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "zinc", name: "Zinc Bee", primary_color: 0xe9ebe7, secondary_color: 0x804f40, flower: "c:storage_blocks/zinc", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "aluminum", name: "Aluminum Bee", primary_color: 0xa4a6b1, secondary_color: 0x804f40, flower: "c:storage_blocks/aluminum", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "osmium", name: "Osmium Bee", primary_color: 0x4c9db6, secondary_color: 0x804f40, flower: "c:storage_blocks/osmium", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "bronze", name: "Bronze Bee", primary_color: 0xc98c52, secondary_color: 0x804f40, flower: "c:storage_blocks/bronze", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "steel", name: "Steel Bee", primary_color: 0x737373, secondary_color: 0x804f40, flower: "c:storage_blocks/steel", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "electrum", name: "Electrum Bee", primary_color: 0xd5bb4f, secondary_color: 0x804f40, flower: "c:storage_blocks/electrum", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "invar", name: "Invar Bee", primary_color: 0xadb7b2, secondary_color: 0x804f40, flower: "c:storage_blocks/invar", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "brass", name: "Brass Bee", primary_color: 0xdaaa4c, secondary_color: 0x804f40, flower: "c:storage_blocks/brass", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "enderium", name: "Enderium Bee", primary_color: 0x58a28b, secondary_color: 0x804f40, flower: "c:storage_blocks/enderium", nest: "", create_comb: true, selfbreed: true, fireproof: false, draconic: false, genome: DEFAULT_G },
    BeeSpec { id: "allthemodium", name: "Allthemodium Bee", primary_color: 0xf2f24f, secondary_color: 0xd0581f, flower: "c:storage_blocks/allthemodium", nest: "", create_comb: true, selfbreed: false, fireproof: true, draconic: false, genome: g(Productivity::Normal, Endurance::Strong, Temper::Normal, Behavior::Diurnal, WeatherTolerance::None) },
    BeeSpec { id: "vibranium", name: "Vibranium Bee", primary_color: 0x73ffb9, secondary_color: 0x0f5c7a, flower: "c:storage_blocks/vibranium", nest: "", create_comb: true, selfbreed: false, fireproof: true, draconic: false, genome: g(Productivity::Normal, Endurance::Strong, Temper::Normal, Behavior::Diurnal, WeatherTolerance::None) },
    BeeSpec { id: "unobtainium", name: "Unobtainium Bee", primary_color: 0xbc2feb, secondary_color: 0x2e237b, flower: "c:storage_blocks/unobtainium", nest: "", create_comb: true, selfbreed: false, fireproof: true, draconic: false, genome: g(Productivity::Normal, Endurance::Strong, Temper::Normal, Behavior::Diurnal, WeatherTolerance::None) },
];

/// Strip an optional `productivebees:` or `minecraft:` prefix (Brigadier `<id>` prepends `minecraft:` to bare inputs).
pub fn short_id(id: &str) -> &str {
    id.strip_prefix("productivebees:")
        .or_else(|| id.strip_prefix("minecraft:"))
        .unwrap_or(id)
}

/// Look up a bee species by short or namespaced id.
pub fn bee_by_id(id: &str) -> Option<&'static BeeSpec> {
    let key = short_id(id);
    BEE_SPECIES.iter().find(|b| b.id == key)
}

/// Return all species that prefer a given solitary nest tag.
pub fn bees_for_nest(nest_tag: &str) -> Vec<&'static BeeSpec> {
    BEE_SPECIES
        .iter()
        .filter(|b| !b.nest.is_empty() && b.nest == nest_tag)
        .collect()
}

/// Return the canonical comb item identifier for a species that creates combs.
pub fn comb_id_for_bee(id: &str) -> Option<String> {
    let spec = bee_by_id(id)?;
    if !spec.create_comb {
        return None;
    }
    match spec.id {
        "creeper_bee" => Some("productivebees:honeycomb_powdery".to_string()),
        "ghostly" => Some("productivebees:honeycomb_ghostly".to_string()),
        "skeletal" => Some("productivebees:honeycomb_bone".to_string()),
        _ => Some(format!("productivebees:honeycomb_{}", spec.id)),
    }
}
