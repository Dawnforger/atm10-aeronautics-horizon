//! Complete clean-room catalog of The Aether's 131 blocks and 165 items.
//! Zero Horizon types so it is directly unit-tested in `tests/logic`.

/// Block template & physical properties mapped to Horizon 26.4.1 vanilla templates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlockDef {
    /// Block path without namespace (e.g. `"holystone"`).
    pub name: &'static str,
    /// Vanilla template block id (e.g. `"minecraft:stone"`).
    pub template: &'static str,
    /// Real vanilla block id whose sound set is reused (NEVER a sound-group name).
    pub sounds: &'static str,
    /// Optional hardness override (`-1.0` = unbreakable).
    pub hardness: Option<f32>,
    /// Optional light emission override (`0..=15`).
    pub light: Option<u8>,
    /// Optional surface friction override (`0.6` default, `1.1` for quicksoil).
    pub friction: Option<f32>,
    /// Optional occlusion override (`Some(false)` for clouds/glass/transparent).
    pub occludes: Option<bool>,
    /// Whether this block creates a matching block item.
    pub has_item: bool,
    /// Whether the block requires the right tool to drop.
    pub requires_tool: bool,
    /// Optional paired wall block (for floor+wall torches/signs).
    pub wall_block: Option<&'static str>,
}

const fn blk(name: &'static str, template: &'static str, sounds: &'static str) -> BlockDef {
    BlockDef {
        name,
        template,
        sounds,
        hardness: None,
        light: None,
        friction: None,
        occludes: None,
        has_item: true,
        requires_tool: false,
        wall_block: None,
    }
}

const fn blk_no_item(name: &'static str, template: &'static str, sounds: &'static str) -> BlockDef {
    BlockDef {
        has_item: false,
        ..blk(name, template, sounds)
    }
}

impl BlockDef {
    const fn hard(mut self, h: f32) -> Self {
        self.hardness = Some(h);
        self
    }
    const fn light(mut self, l: u8) -> Self {
        self.light = Some(l);
        self
    }
    const fn friction(mut self, f: f32) -> Self {
        self.friction = Some(f);
        self
    }
    const fn no_occlude(mut self) -> Self {
        self.occludes = Some(false);
        self
    }
    const fn tool(mut self) -> Self {
        self.requires_tool = true;
        self
    }
    const fn wall(mut self, w: &'static str) -> Self {
        self.wall_block = Some(w);
        self
    }
}

/// All 131 Aether blocks.
pub const BLOCKS: &[BlockDef] = &[
    // Natural terrain & soils
    blk("aether_dirt", "minecraft:dirt", "minecraft:dirt").hard(0.5),
    blk("aether_dirt_path", "minecraft:dirt_path", "minecraft:grass_block").hard(0.65).no_occlude(),
    blk("aether_farmland", "minecraft:farmland", "minecraft:dirt").hard(0.6).no_occlude(),
    blk("aether_grass_block", "minecraft:grass_block", "minecraft:grass_block").hard(0.6),
    blk("enchanted_aether_grass_block", "minecraft:grass_block", "minecraft:grass_block").hard(0.6),
    blk("quicksoil", "minecraft:sand", "minecraft:sand").hard(0.5).friction(1.1),
    blk("holystone", "minecraft:stone", "minecraft:stone").hard(1.5).tool(),
    blk("mossy_holystone", "minecraft:cobblestone", "minecraft:stone").hard(1.5).tool(),
    blk("ambrosium_ore", "minecraft:coal_ore", "minecraft:stone").hard(3.0).tool(),
    blk("zanite_ore", "minecraft:iron_ore", "minecraft:stone").hard(3.0).tool(),
    blk("gravitite_ore", "minecraft:diamond_ore", "minecraft:stone").hard(3.0).tool(),
    blk("icestone", "minecraft:ice", "minecraft:ice").hard(0.5).friction(0.98).tool().no_occlude(),
    blk_no_item("frosted_ice", "minecraft:frosted_ice", "minecraft:ice").hard(0.5).friction(0.98).no_occlude(),
    blk_no_item("unstable_obsidian", "minecraft:obsidian", "minecraft:stone").hard(50.0).tool(),
    // Aerclouds
    blk("cold_aercloud", "minecraft:white_stained_glass", "minecraft:white_wool").hard(0.2).no_occlude(),
    blk("blue_aercloud", "minecraft:light_blue_stained_glass", "minecraft:white_wool").hard(0.2).no_occlude(),
    blk("golden_aercloud", "minecraft:yellow_stained_glass", "minecraft:white_wool").hard(0.2).no_occlude(),
    // Storage & mineral blocks
    blk("ambrosium_block", "minecraft:coal_block", "minecraft:stone").hard(5.0).tool(),
    blk("zanite_block", "minecraft:iron_block", "minecraft:iron_block").hard(5.0).tool(),
    blk("enchanted_gravitite", "minecraft:diamond_block", "minecraft:iron_block").hard(5.0).tool(),
    // Aerogel & Quicksoil Glass
    blk("aerogel", "minecraft:tinted_glass", "minecraft:glass").hard(0.3).no_occlude(),
    blk("aerogel_slab", "minecraft:stone_slab", "minecraft:glass").hard(0.3).no_occlude(),
    blk("aerogel_stairs", "minecraft:stone_stairs", "minecraft:glass").hard(0.3).no_occlude(),
    blk("aerogel_wall", "minecraft:cobblestone_wall", "minecraft:glass").hard(0.3).no_occlude(),
    blk("quicksoil_glass", "minecraft:glass", "minecraft:glass").hard(0.2).friction(1.1).light(14).no_occlude(),
    blk("quicksoil_glass_pane", "minecraft:glass_pane", "minecraft:glass").hard(0.2).friction(1.1).light(14).no_occlude(),
    // Portal
    blk_no_item("aether_portal", "minecraft:nether_portal", "minecraft:glass").hard(-1.0).light(11).no_occlude(),
    // Functional blocks & machines
    blk("altar", "minecraft:stone", "minecraft:stone").hard(3.5).tool(),
    blk("freezer", "minecraft:stone", "minecraft:stone").hard(3.5).tool(),
    blk("incubator", "minecraft:stone", "minecraft:stone").hard(3.5).tool(),
    blk("sun_altar", "minecraft:stone", "minecraft:iron_block").hard(2.5).tool(),
    blk("treasure_chest", "minecraft:chest", "minecraft:stone").hard(-1.0).no_occlude(),
    blk("chest_mimic", "minecraft:chest", "minecraft:oak_planks").hard(2.5).no_occlude(),
    blk("present", "minecraft:barrel", "minecraft:oak_planks").hard(0.6),
    blk("skyroot_bed", "minecraft:white_bed", "minecraft:oak_planks").hard(0.2).no_occlude(),
    blk("skyroot_bookshelf", "minecraft:bookshelf", "minecraft:oak_planks").hard(1.5),
    // Torches
    blk("ambrosium_torch", "minecraft:torch", "minecraft:oak_planks").light(15).no_occlude().wall("aether:ambrosium_wall_torch"),
    blk_no_item("ambrosium_wall_torch", "minecraft:wall_torch", "minecraft:oak_planks").light(15).no_occlude(),
    // Skyroot wood set
    blk("skyroot_log", "minecraft:oak_log", "minecraft:oak_log").hard(2.0),
    blk("skyroot_wood", "minecraft:oak_wood", "minecraft:oak_log").hard(2.0),
    blk("stripped_skyroot_log", "minecraft:stripped_oak_log", "minecraft:oak_log").hard(2.0),
    blk("stripped_skyroot_wood", "minecraft:stripped_oak_wood", "minecraft:oak_log").hard(2.0),
    blk("golden_oak_log", "minecraft:oak_log", "minecraft:oak_log").hard(2.0),
    blk("golden_oak_wood", "minecraft:oak_wood", "minecraft:oak_log").hard(2.0),
    blk("skyroot_planks", "minecraft:oak_planks", "minecraft:oak_planks").hard(2.0),
    blk("skyroot_slab", "minecraft:oak_slab", "minecraft:oak_planks").hard(2.0).no_occlude(),
    blk("skyroot_stairs", "minecraft:oak_stairs", "minecraft:oak_planks").hard(2.0).no_occlude(),
    blk("skyroot_fence", "minecraft:oak_fence", "minecraft:oak_planks").hard(2.0).no_occlude(),
    blk("skyroot_fence_gate", "minecraft:oak_fence_gate", "minecraft:oak_planks").hard(2.0).no_occlude(),
    blk("skyroot_door", "minecraft:oak_door", "minecraft:oak_planks").hard(3.0).no_occlude(),
    blk("skyroot_trapdoor", "minecraft:oak_trapdoor", "minecraft:oak_planks").hard(3.0).no_occlude(),
    blk("skyroot_button", "minecraft:oak_button", "minecraft:oak_planks").hard(0.5).no_occlude(),
    blk("skyroot_pressure_plate", "minecraft:oak_pressure_plate", "minecraft:oak_planks").hard(0.5).no_occlude(),
    blk("skyroot_sign", "minecraft:oak_sign", "minecraft:oak_planks").hard(1.0).no_occlude().wall("aether:skyroot_wall_sign"),
    blk_no_item("skyroot_wall_sign", "minecraft:oak_wall_sign", "minecraft:oak_planks").hard(1.0).no_occlude(),
    blk("skyroot_hanging_sign", "minecraft:oak_hanging_sign", "minecraft:oak_planks").hard(1.0).no_occlude().wall("aether:skyroot_wall_hanging_sign"),
    blk_no_item("skyroot_wall_hanging_sign", "minecraft:oak_wall_hanging_sign", "minecraft:oak_planks").hard(1.0).no_occlude(),
    // Leaves, saplings, flora
    blk("skyroot_leaves", "minecraft:oak_leaves", "minecraft:oak_leaves").hard(0.2).no_occlude(),
    blk("golden_oak_leaves", "minecraft:oak_leaves", "minecraft:oak_leaves").hard(0.2).no_occlude(),
    blk("crystal_leaves", "minecraft:oak_leaves", "minecraft:oak_leaves").hard(0.2).no_occlude(),
    blk("crystal_fruit_leaves", "minecraft:oak_leaves", "minecraft:oak_leaves").hard(0.2).no_occlude(),
    blk("holiday_leaves", "minecraft:oak_leaves", "minecraft:oak_leaves").hard(0.2).no_occlude(),
    blk("decorated_holiday_leaves", "minecraft:oak_leaves", "minecraft:oak_leaves").hard(0.2).no_occlude(),
    blk("skyroot_sapling", "minecraft:oak_sapling", "minecraft:oak_sapling").no_occlude(),
    blk("golden_oak_sapling", "minecraft:oak_sapling", "minecraft:oak_sapling").no_occlude(),
    blk("berry_bush", "minecraft:oak_leaves", "minecraft:oak_leaves").hard(0.2).no_occlude(),
    blk("berry_bush_stem", "minecraft:oak_sapling", "minecraft:oak_sapling").hard(0.2).no_occlude(),
    blk("purple_flower", "minecraft:allium", "minecraft:grass_block").no_occlude(),
    blk("white_flower", "minecraft:oxeye_daisy", "minecraft:grass_block").no_occlude(),
    // Potted plants
    blk_no_item("potted_berry_bush", "minecraft:potted_oak_sapling", "minecraft:stone").no_occlude(),
    blk_no_item("potted_berry_bush_stem", "minecraft:potted_oak_sapling", "minecraft:stone").no_occlude(),
    blk_no_item("potted_golden_oak_sapling", "minecraft:potted_oak_sapling", "minecraft:stone").no_occlude(),
    blk_no_item("potted_purple_flower", "minecraft:potted_allium", "minecraft:stone").no_occlude(),
    blk_no_item("potted_skyroot_sapling", "minecraft:potted_oak_sapling", "minecraft:stone").no_occlude(),
    blk_no_item("potted_white_flower", "minecraft:potted_oxeye_daisy", "minecraft:stone").no_occlude(),
    // Holystone construction
    blk("holystone_slab", "minecraft:stone_slab", "minecraft:stone").hard(1.5).tool().no_occlude(),
    blk("holystone_stairs", "minecraft:stone_stairs", "minecraft:stone").hard(1.5).tool().no_occlude(),
    blk("holystone_wall", "minecraft:cobblestone_wall", "minecraft:stone").hard(1.5).tool().no_occlude(),
    blk("holystone_button", "minecraft:stone_button", "minecraft:stone").hard(0.5).no_occlude(),
    blk("holystone_pressure_plate", "minecraft:stone_pressure_plate", "minecraft:stone").hard(0.5).no_occlude(),
    blk("holystone_bricks", "minecraft:stone_bricks", "minecraft:stone").hard(1.5).tool(),
    blk("holystone_brick_slab", "minecraft:stone_brick_slab", "minecraft:stone").hard(1.5).tool().no_occlude(),
    blk("holystone_brick_stairs", "minecraft:stone_brick_stairs", "minecraft:stone").hard(1.5).tool().no_occlude(),
    blk("holystone_brick_wall", "minecraft:stone_brick_wall", "minecraft:stone").hard(1.5).tool().no_occlude(),
    blk("mossy_holystone_slab", "minecraft:cobblestone_slab", "minecraft:stone").hard(1.5).tool().no_occlude(),
    blk("mossy_holystone_stairs", "minecraft:cobblestone_stairs", "minecraft:stone").hard(1.5).tool().no_occlude(),
    blk("mossy_holystone_wall", "minecraft:cobblestone_wall", "minecraft:stone").hard(1.5).tool().no_occlude(),
    // Icestone construction
    blk("icestone_slab", "minecraft:stone_slab", "minecraft:ice").hard(0.5).friction(0.98).tool().no_occlude(),
    blk("icestone_stairs", "minecraft:stone_stairs", "minecraft:ice").hard(0.5).friction(0.98).tool().no_occlude(),
    blk("icestone_wall", "minecraft:cobblestone_wall", "minecraft:ice").hard(0.5).friction(0.98).tool().no_occlude(),
    // Pillars
    blk("pillar", "minecraft:quartz_pillar", "minecraft:stone").hard(2.0).tool(),
    blk("pillar_top", "minecraft:quartz_pillar", "minecraft:stone").hard(2.0).tool(),
    // Bronze dungeon stones (carved / sentry)
    blk("carved_stone", "minecraft:stone_bricks", "minecraft:stone").hard(2.0).tool(),
    blk("carved_slab", "minecraft:stone_brick_slab", "minecraft:stone").hard(2.0).tool().no_occlude(),
    blk("carved_stairs", "minecraft:stone_brick_stairs", "minecraft:stone").hard(2.0).tool().no_occlude(),
    blk("carved_wall", "minecraft:stone_brick_wall", "minecraft:stone").hard(2.0).tool().no_occlude(),
    blk("sentry_stone", "minecraft:stone_bricks", "minecraft:stone").hard(2.0).light(11).tool(),
    // Silver dungeon stones (angelic)
    blk("angelic_stone", "minecraft:quartz_block", "minecraft:stone").hard(2.0).tool(),
    blk("angelic_slab", "minecraft:quartz_slab", "minecraft:stone").hard(2.0).tool().no_occlude(),
    blk("angelic_stairs", "minecraft:quartz_stairs", "minecraft:stone").hard(2.0).tool().no_occlude(),
    blk("angelic_wall", "minecraft:stone_brick_wall", "minecraft:stone").hard(2.0).tool().no_occlude(),
    blk("light_angelic_stone", "minecraft:quartz_block", "minecraft:stone").hard(2.0).light(11).tool(),
    // Gold dungeon stones (hellfire)
    blk("hellfire_stone", "minecraft:nether_bricks", "minecraft:stone").hard(2.0).tool(),
    blk("hellfire_slab", "minecraft:nether_brick_slab", "minecraft:stone").hard(2.0).tool().no_occlude(),
    blk("hellfire_stairs", "minecraft:nether_brick_stairs", "minecraft:stone").hard(2.0).tool().no_occlude(),
    blk("hellfire_wall", "minecraft:nether_brick_wall", "minecraft:stone").hard(2.0).tool().no_occlude(),
    blk("light_hellfire_stone", "minecraft:nether_bricks", "minecraft:stone").hard(2.0).light(11).tool(),
    // Locked dungeon stones (unbreakable until boss defeated)
    blk_no_item("locked_carved_stone", "minecraft:bedrock", "minecraft:stone").hard(-1.0),
    blk_no_item("locked_sentry_stone", "minecraft:bedrock", "minecraft:stone").hard(-1.0).light(11),
    blk_no_item("locked_angelic_stone", "minecraft:bedrock", "minecraft:stone").hard(-1.0),
    blk_no_item("locked_light_angelic_stone", "minecraft:bedrock", "minecraft:stone").hard(-1.0).light(11),
    blk_no_item("locked_hellfire_stone", "minecraft:bedrock", "minecraft:stone").hard(-1.0),
    blk_no_item("locked_light_hellfire_stone", "minecraft:bedrock", "minecraft:stone").hard(-1.0).light(11),
    // Trapped dungeon stones
    blk_no_item("trapped_carved_stone", "minecraft:stone_bricks", "minecraft:stone").hard(-1.0),
    blk_no_item("trapped_sentry_stone", "minecraft:stone_bricks", "minecraft:stone").hard(-1.0).light(11),
    blk_no_item("trapped_angelic_stone", "minecraft:quartz_block", "minecraft:stone").hard(-1.0),
    blk_no_item("trapped_light_angelic_stone", "minecraft:quartz_block", "minecraft:stone").hard(-1.0).light(11),
    blk_no_item("trapped_hellfire_stone", "minecraft:nether_bricks", "minecraft:stone").hard(-1.0),
    blk_no_item("trapped_light_hellfire_stone", "minecraft:nether_bricks", "minecraft:stone").hard(-1.0).light(11),
    // Boss doorways
    blk_no_item("boss_doorway_carved_stone", "minecraft:bedrock", "minecraft:stone").hard(-1.0),
    blk_no_item("boss_doorway_sentry_stone", "minecraft:bedrock", "minecraft:stone").hard(-1.0).light(11),
    blk_no_item("boss_doorway_angelic_stone", "minecraft:bedrock", "minecraft:stone").hard(-1.0),
    blk_no_item("boss_doorway_light_angelic_stone", "minecraft:bedrock", "minecraft:stone").hard(-1.0).light(11),
    blk_no_item("boss_doorway_hellfire_stone", "minecraft:bedrock", "minecraft:stone").hard(-1.0),
    blk_no_item("boss_doorway_light_hellfire_stone", "minecraft:bedrock", "minecraft:stone").hard(-1.0).light(11),
    // Treasure doorways
    blk_no_item("treasure_doorway_carved_stone", "minecraft:bedrock", "minecraft:stone").hard(-1.0),
    blk_no_item("treasure_doorway_sentry_stone", "minecraft:bedrock", "minecraft:stone").hard(-1.0).light(11),
    blk_no_item("treasure_doorway_angelic_stone", "minecraft:bedrock", "minecraft:stone").hard(-1.0),
    blk_no_item("treasure_doorway_light_angelic_stone", "minecraft:bedrock", "minecraft:stone").hard(-1.0).light(11),
    blk_no_item("treasure_doorway_hellfire_stone", "minecraft:bedrock", "minecraft:stone").hard(-1.0),
    blk_no_item("treasure_doorway_light_hellfire_stone", "minecraft:bedrock", "minecraft:stone").hard(-1.0).light(11),
];

/// Item rarity matching vanilla rarity tiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemRarity {
    Common,
    Uncommon,
    Rare,
    Epic,
}

/// Non-block item declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemDef {
    pub name: &'static str,
    pub template: &'static str,
    pub max_stack: u8,
    pub rarity: ItemRarity,
    pub crafting_remainder: Option<&'static str>,
}

const fn itm(name: &'static str, template: &'static str, max_stack: u8) -> ItemDef {
    ItemDef {
        name,
        template,
        max_stack,
        rarity: ItemRarity::Common,
        crafting_remainder: None,
    }
}

impl ItemDef {
    const fn rare(mut self, r: ItemRarity) -> Self {
        self.rarity = r;
        self
    }
    const fn rem(mut self, r: &'static str) -> Self {
        self.crafting_remainder = Some(r);
        self
    }
}

/// All 165 standalone Aether items (block items are generated by `BLOCKS`).
pub const ITEMS: &[ItemDef] = &[
    // Core resources & materials
    itm("ambrosium_shard", "minecraft:coal", 64),
    itm("zanite_gemstone", "minecraft:iron_ingot", 64),
    itm("skyroot_stick", "minecraft:stick", 64),
    itm("golden_amber", "minecraft:gold_nugget", 64),
    itm("aechor_petal", "minecraft:pink_dye", 64),
    itm("swet_ball", "minecraft:slime_ball", 64),
    itm("victory_medal", "minecraft:gold_ingot", 10).rare(ItemRarity::Rare),
    itm("book_of_lore", "minecraft:book", 1),
    itm("aether_portal_frame", "minecraft:glowstone", 64),
    // Dungeon keys
    itm("bronze_dungeon_key", "minecraft:tripwire_hook", 1).rare(ItemRarity::Rare),
    itm("silver_dungeon_key", "minecraft:tripwire_hook", 1).rare(ItemRarity::Rare),
    itm("gold_dungeon_key", "minecraft:tripwire_hook", 1).rare(ItemRarity::Rare),
    // Foods & healing
    itm("blue_berry", "minecraft:sweet_berries", 64),
    itm("enchanted_berry", "minecraft:golden_apple", 64).rare(ItemRarity::Rare),
    itm("white_apple", "minecraft:apple", 64),
    itm("healing_stone", "minecraft:golden_apple", 64).rare(ItemRarity::Rare),
    itm("candy_cane", "minecraft:cookie", 64),
    itm("gingerbread_man", "minecraft:cookie", 64),
    itm("blue_gummy_swet", "minecraft:golden_carrot", 64).rare(ItemRarity::Rare),
    itm("golden_gummy_swet", "minecraft:golden_apple", 64).rare(ItemRarity::Rare),
    itm("life_shard", "minecraft:nether_star", 1).rare(ItemRarity::Epic),
    // Moa eggs
    itm("blue_moa_egg", "minecraft:egg", 1),
    itm("white_moa_egg", "minecraft:egg", 1),
    itm("black_moa_egg", "minecraft:egg", 1).rare(ItemRarity::Rare),
    // Skyroot tools
    itm("skyroot_sword", "minecraft:wooden_sword", 1),
    itm("skyroot_shovel", "minecraft:wooden_shovel", 1),
    itm("skyroot_pickaxe", "minecraft:wooden_pickaxe", 1),
    itm("skyroot_axe", "minecraft:wooden_axe", 1),
    itm("skyroot_hoe", "minecraft:wooden_hoe", 1),
    // Holystone tools
    itm("holystone_sword", "minecraft:stone_sword", 1),
    itm("holystone_shovel", "minecraft:stone_shovel", 1),
    itm("holystone_pickaxe", "minecraft:stone_pickaxe", 1),
    itm("holystone_axe", "minecraft:stone_axe", 1),
    itm("holystone_hoe", "minecraft:stone_hoe", 1),
    // Zanite tools
    itm("zanite_sword", "minecraft:iron_sword", 1),
    itm("zanite_shovel", "minecraft:iron_shovel", 1),
    itm("zanite_pickaxe", "minecraft:iron_pickaxe", 1),
    itm("zanite_axe", "minecraft:iron_axe", 1),
    itm("zanite_hoe", "minecraft:iron_hoe", 1),
    // Gravitite tools
    itm("gravitite_sword", "minecraft:diamond_sword", 1),
    itm("gravitite_shovel", "minecraft:diamond_shovel", 1),
    itm("gravitite_pickaxe", "minecraft:diamond_pickaxe", 1),
    itm("gravitite_axe", "minecraft:diamond_axe", 1),
    itm("gravitite_hoe", "minecraft:diamond_hoe", 1),
    // Valkyrie tools
    itm("valkyrie_lance", "minecraft:diamond_sword", 1).rare(ItemRarity::Rare),
    itm("valkyrie_shovel", "minecraft:diamond_shovel", 1).rare(ItemRarity::Rare),
    itm("valkyrie_pickaxe", "minecraft:diamond_pickaxe", 1).rare(ItemRarity::Rare),
    itm("valkyrie_axe", "minecraft:diamond_axe", 1).rare(ItemRarity::Rare),
    itm("valkyrie_hoe", "minecraft:diamond_hoe", 1).rare(ItemRarity::Rare),
    // Legendary weapons & ranged
    itm("flaming_sword", "minecraft:diamond_sword", 1).rare(ItemRarity::Rare),
    itm("lightning_sword", "minecraft:diamond_sword", 1).rare(ItemRarity::Rare),
    itm("holy_sword", "minecraft:diamond_sword", 1).rare(ItemRarity::Rare),
    itm("vampire_blade", "minecraft:netherite_sword", 1).rare(ItemRarity::Epic),
    itm("pig_slayer", "minecraft:iron_sword", 1).rare(ItemRarity::Rare),
    itm("candy_cane_sword", "minecraft:golden_sword", 1),
    itm("hammer_of_kingbdogz", "minecraft:iron_sword", 1).rare(ItemRarity::Rare),
    itm("lightning_knife", "minecraft:snowball", 16).rare(ItemRarity::Rare),
    itm("phoenix_bow", "minecraft:bow", 1).rare(ItemRarity::Rare),
    itm("golden_dart_shooter", "minecraft:bow", 1),
    itm("poison_dart_shooter", "minecraft:bow", 1),
    itm("enchanted_dart_shooter", "minecraft:bow", 1).rare(ItemRarity::Rare),
    itm("golden_dart", "minecraft:arrow", 64),
    itm("poison_dart", "minecraft:arrow", 64),
    itm("enchanted_dart", "minecraft:arrow", 64).rare(ItemRarity::Rare),
    // Parachutes & misc tools
    itm("cold_parachute", "minecraft:feather", 1),
    itm("golden_parachute", "minecraft:feather", 1).rare(ItemRarity::Rare),
    itm("cloud_staff", "minecraft:blaze_rod", 1).rare(ItemRarity::Rare),
    itm("nature_staff", "minecraft:stick", 1),
    // Boats
    itm("skyroot_boat", "minecraft:oak_boat", 1),
    itm("skyroot_chest_boat", "minecraft:oak_chest_boat", 1),
    // Buckets
    itm("skyroot_bucket", "minecraft:bucket", 16),
    itm("skyroot_water_bucket", "minecraft:water_bucket", 1).rem("aether:skyroot_bucket"),
    itm("skyroot_poison_bucket", "minecraft:milk_bucket", 1).rem("aether:skyroot_bucket"),
    itm("skyroot_remedy_bucket", "minecraft:milk_bucket", 1).rem("aether:skyroot_bucket").rare(ItemRarity::Uncommon),
    itm("skyroot_milk_bucket", "minecraft:milk_bucket", 1).rem("aether:skyroot_bucket"),
    itm("skyroot_powder_snow_bucket", "minecraft:powder_snow_bucket", 1).rem("aether:skyroot_bucket"),
    itm("skyroot_cod_bucket", "minecraft:cod_bucket", 1).rem("aether:skyroot_bucket"),
    itm("skyroot_salmon_bucket", "minecraft:salmon_bucket", 1).rem("aether:skyroot_bucket"),
    itm("skyroot_tropical_fish_bucket", "minecraft:tropical_fish_bucket", 1).rem("aether:skyroot_bucket"),
    itm("skyroot_pufferfish_bucket", "minecraft:pufferfish_bucket", 1).rem("aether:skyroot_bucket"),
    itm("skyroot_axolotl_bucket", "minecraft:axolotl_bucket", 1).rem("aether:skyroot_bucket"),
    itm("skyroot_tadpole_bucket", "minecraft:tadpole_bucket", 1).rem("aether:skyroot_bucket"),
    // Armor sets
    itm("zanite_helmet", "minecraft:iron_helmet", 1),
    itm("zanite_chestplate", "minecraft:iron_chestplate", 1),
    itm("zanite_leggings", "minecraft:iron_leggings", 1),
    itm("zanite_boots", "minecraft:iron_boots", 1),
    itm("gravitite_helmet", "minecraft:diamond_helmet", 1),
    itm("gravitite_chestplate", "minecraft:diamond_chestplate", 1),
    itm("gravitite_leggings", "minecraft:diamond_leggings", 1),
    itm("gravitite_boots", "minecraft:diamond_boots", 1),
    itm("neptune_helmet", "minecraft:iron_helmet", 1).rare(ItemRarity::Rare),
    itm("neptune_chestplate", "minecraft:iron_chestplate", 1).rare(ItemRarity::Rare),
    itm("neptune_leggings", "minecraft:iron_leggings", 1).rare(ItemRarity::Rare),
    itm("neptune_boots", "minecraft:iron_boots", 1).rare(ItemRarity::Rare),
    itm("phoenix_helmet", "minecraft:diamond_helmet", 1).rare(ItemRarity::Rare),
    itm("phoenix_chestplate", "minecraft:diamond_chestplate", 1).rare(ItemRarity::Rare),
    itm("phoenix_leggings", "minecraft:diamond_leggings", 1).rare(ItemRarity::Rare),
    itm("phoenix_boots", "minecraft:diamond_boots", 1).rare(ItemRarity::Rare),
    itm("obsidian_helmet", "minecraft:diamond_helmet", 1).rare(ItemRarity::Rare),
    itm("obsidian_chestplate", "minecraft:diamond_chestplate", 1).rare(ItemRarity::Rare),
    itm("obsidian_leggings", "minecraft:diamond_leggings", 1).rare(ItemRarity::Rare),
    itm("obsidian_boots", "minecraft:diamond_boots", 1).rare(ItemRarity::Rare),
    itm("valkyrie_helmet", "minecraft:diamond_helmet", 1).rare(ItemRarity::Rare),
    itm("valkyrie_chestplate", "minecraft:diamond_chestplate", 1).rare(ItemRarity::Rare),
    itm("valkyrie_leggings", "minecraft:diamond_leggings", 1).rare(ItemRarity::Rare),
    itm("valkyrie_boots", "minecraft:diamond_boots", 1).rare(ItemRarity::Rare),
    itm("sentry_boots", "minecraft:iron_boots", 1).rare(ItemRarity::Rare),
    // Accessories (note: dedicated Accessories/Curios slot UI is a Horizon API gap)
    itm("leather_gloves", "minecraft:leather", 1),
    itm("chainmail_gloves", "minecraft:iron_nugget", 1),
    itm("iron_gloves", "minecraft:iron_ingot", 1),
    itm("golden_gloves", "minecraft:gold_ingot", 1),
    itm("diamond_gloves", "minecraft:diamond", 1),
    itm("netherite_gloves", "minecraft:netherite_ingot", 1),
    itm("zanite_gloves", "minecraft:iron_ingot", 1),
    itm("gravitite_gloves", "minecraft:diamond", 1),
    itm("neptune_gloves", "minecraft:diamond", 1).rare(ItemRarity::Rare),
    itm("phoenix_gloves", "minecraft:diamond", 1).rare(ItemRarity::Rare),
    itm("obsidian_gloves", "minecraft:diamond", 1).rare(ItemRarity::Rare),
    itm("valkyrie_gloves", "minecraft:diamond", 1).rare(ItemRarity::Rare),
    itm("iron_ring", "minecraft:iron_nugget", 1),
    itm("golden_ring", "minecraft:gold_nugget", 1),
    itm("zanite_ring", "minecraft:iron_nugget", 1),
    itm("ice_ring", "minecraft:prismarine_crystals", 1).rare(ItemRarity::Uncommon),
    itm("iron_pendant", "minecraft:iron_nugget", 1),
    itm("golden_pendant", "minecraft:gold_nugget", 1),
    itm("zanite_pendant", "minecraft:iron_nugget", 1),
    itm("ice_pendant", "minecraft:prismarine_crystals", 1).rare(ItemRarity::Uncommon),
    itm("white_cape", "minecraft:white_banner", 1),
    itm("red_cape", "minecraft:red_banner", 1),
    itm("blue_cape", "minecraft:blue_banner", 1),
    itm("yellow_cape", "minecraft:yellow_banner", 1),
    itm("swet_cape", "minecraft:cyan_banner", 1).rare(ItemRarity::Rare),
    itm("agility_cape", "minecraft:light_blue_banner", 1).rare(ItemRarity::Rare),
    itm("valkyrie_cape", "minecraft:white_banner", 1).rare(ItemRarity::Rare),
    itm("invisibility_cloak", "minecraft:white_banner", 1).rare(ItemRarity::Rare),
    itm("golden_feather", "minecraft:feather", 1).rare(ItemRarity::Rare),
    itm("regeneration_stone", "minecraft:emerald", 1).rare(ItemRarity::Rare),
    itm("iron_bubble", "minecraft:heart_of_the_sea", 1).rare(ItemRarity::Rare),
    itm("shield_of_repulsion", "minecraft:shield", 1).rare(ItemRarity::Rare),
    // Music discs
    itm("music_disc_aether_tune", "minecraft:music_disc_cat", 1).rare(ItemRarity::Rare),
    itm("music_disc_ascending_dawn", "minecraft:music_disc_blocks", 1).rare(ItemRarity::Rare),
    itm("music_disc_chinchilla", "minecraft:music_disc_strad", 1).rare(ItemRarity::Rare),
    itm("music_disc_high", "minecraft:music_disc_chirp", 1).rare(ItemRarity::Rare),
    itm("music_disc_klepto", "minecraft:music_disc_far", 1).rare(ItemRarity::Rare),
    itm("music_disc_sliders_wrath", "minecraft:music_disc_mall", 1).rare(ItemRarity::Rare),
    // Spawn eggs (templates until full custom mob entity rendering/AI is available)
    itm("aechor_plant_spawn_egg", "minecraft:slime_spawn_egg", 64),
    itm("aerbunny_spawn_egg", "minecraft:rabbit_spawn_egg", 64),
    itm("aerwhale_spawn_egg", "minecraft:ghast_spawn_egg", 64),
    itm("blue_swet_spawn_egg", "minecraft:slime_spawn_egg", 64),
    itm("cockatrice_spawn_egg", "minecraft:chicken_spawn_egg", 64),
    itm("evil_whirlwind_spawn_egg", "minecraft:breeze_spawn_egg", 64),
    itm("fire_minion_spawn_egg", "minecraft:blaze_spawn_egg", 64),
    itm("flying_cow_spawn_egg", "minecraft:cow_spawn_egg", 64),
    itm("golden_swet_spawn_egg", "minecraft:magma_cube_spawn_egg", 64),
    itm("mimic_spawn_egg", "minecraft:shulker_spawn_egg", 64),
    itm("moa_spawn_egg", "minecraft:chicken_spawn_egg", 64),
    itm("phyg_spawn_egg", "minecraft:pig_spawn_egg", 64),
    itm("sentry_spawn_egg", "minecraft:slime_spawn_egg", 64),
    itm("sheepuff_spawn_egg", "minecraft:sheep_spawn_egg", 64),
    itm("slider_spawn_egg", "minecraft:iron_golem_spawn_egg", 64),
    itm("sun_spirit_spawn_egg", "minecraft:blaze_spawn_egg", 64),
    itm("valkyrie_spawn_egg", "minecraft:vindicator_spawn_egg", 64),
    itm("valkyrie_queen_spawn_egg", "minecraft:evoker_spawn_egg", 64),
    itm("whirlwind_spawn_egg", "minecraft:breeze_spawn_egg", 64),
    itm("zephyr_spawn_egg", "minecraft:ghast_spawn_egg", 64),
];

/// Look up a block definition by bare name or `aether:` id.
pub fn find_block(id: &str) -> Option<&'static BlockDef> {
    let bare = id.strip_prefix("aether:").unwrap_or(id);
    BLOCKS.iter().find(|b| b.name == bare)
}

/// Look up an item definition by bare name or `aether:` id.
pub fn find_item(id: &str) -> Option<&'static ItemDef> {
    let bare = id.strip_prefix("aether:").unwrap_or(id);
    ITEMS.iter().find(|i| i.name == bare)
}
