//! Pure domain rules for The Aether (zero Horizon types; unit-tested in `tests/logic`).
//!
//! All numeric values match `aether-1.21.1-1.5.10-neoforge.jar` (`AetherItemTiers`,
//! `AetherArmorMaterials`, `EquipmentUtil`, `BlueAercloudBlock`, `QuicksoilBlock`,
//! `LifeShardItem`, and data recipes).

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "aether";

/// Validate a Horizon resource identifier or bare path segment.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

/// Exact tool tier parameters from `AetherItemTiers`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToolTier {
    pub name: &'static str,
    pub uses: u32,
    pub speed: f32,
    pub attack_damage_bonus: f32,
    pub enchantability: u32,
}

pub const TOOL_TIERS: &[ToolTier] = &[
    ToolTier { name: "skyroot", uses: 59, speed: 2.0, attack_damage_bonus: 0.0, enchantability: 15 },
    ToolTier { name: "holystone", uses: 131, speed: 4.0, attack_damage_bonus: 1.0, enchantability: 5 },
    ToolTier { name: "zanite", uses: 250, speed: 6.0, attack_damage_bonus: 2.0, enchantability: 14 },
    ToolTier { name: "gravitite", uses: 1561, speed: 8.0, attack_damage_bonus: 3.0, enchantability: 10 },
    ToolTier { name: "valkyrie", uses: 1561, speed: 8.0, attack_damage_bonus: 3.0, enchantability: 10 },
    ToolTier { name: "flaming", uses: 502, speed: 8.0, attack_damage_bonus: 3.0, enchantability: 10 },
    ToolTier { name: "lightning", uses: 502, speed: 8.0, attack_damage_bonus: 3.0, enchantability: 10 },
    ToolTier { name: "holy", uses: 502, speed: 8.0, attack_damage_bonus: 3.0, enchantability: 10 },
    ToolTier { name: "vampire", uses: 2031, speed: 8.0, attack_damage_bonus: 3.0, enchantability: 10 },
    ToolTier { name: "pig_slayer", uses: 200, speed: 6.0, attack_damage_bonus: 2.0, enchantability: 10 },
    ToolTier { name: "hammer_of_kingbdogz", uses: 250, speed: 6.0, attack_damage_bonus: 2.0, enchantability: 14 },
    ToolTier { name: "candy_cane", uses: 32, speed: 12.0, attack_damage_bonus: 0.0, enchantability: 22 },
];

/// Exact armor material parameters from `AetherArmorMaterials`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmorMaterialSpec {
    pub name: &'static str,
    /// `[boots, leggings, chestplate, helmet]`
    pub defense: [u8; 4],
    pub toughness: f32,
    pub enchantability: u32,
}

pub const ARMOR_MATERIALS: &[ArmorMaterialSpec] = &[
    ArmorMaterialSpec { name: "zanite", defense: [2, 5, 6, 2], toughness: 0.0, enchantability: 9 },
    ArmorMaterialSpec { name: "gravitite", defense: [3, 6, 8, 3], toughness: 2.0, enchantability: 10 },
    ArmorMaterialSpec { name: "neptune", defense: [2, 5, 6, 2], toughness: 1.0, enchantability: 10 },
    ArmorMaterialSpec { name: "phoenix", defense: [3, 6, 8, 3], toughness: 2.0, enchantability: 10 },
    ArmorMaterialSpec { name: "obsidian", defense: [3, 6, 8, 3], toughness: 3.0, enchantability: 15 },
    ArmorMaterialSpec { name: "valkyrie", defense: [3, 6, 8, 3], toughness: 2.0, enchantability: 10 },
    ArmorMaterialSpec { name: "sentry", defense: [2, 5, 6, 2], toughness: 0.0, enchantability: 9 },
];

/// Look up a tool tier by name.
pub fn tool_tier(name: &str) -> Option<&'static ToolTier> {
    TOOL_TIERS.iter().find(|t| t.name == name)
}

/// Look up an armor material by name.
pub fn armor_material(name: &str) -> Option<&'static ArmorMaterialSpec> {
    ARMOR_MATERIALS.iter().find(|a| a.name == name)
}

/// Exact `EquipmentUtil.calculateZaniteBuff(stack, base)`:
/// `base * (2.0 * (damage / max_damage) + 0.5)`.
pub fn calculate_zanite_buff(damage: u32, max_damage: u32, base: f64) -> f64 {
    if max_damage == 0 {
        return base;
    }
    let dmg = (damage.min(max_damage)) as f64;
    let max = max_damage as f64;
    base * (2.0 * (dmg / max) + 0.5)
}

/// Whether `item_id` is a Zanite tool or sword that scales with damage taken.
pub fn is_zanite_tool(item_id: &str) -> bool {
    matches!(
        item_id,
        "aether:zanite_pickaxe"
            | "aether:zanite_axe"
            | "aether:zanite_shovel"
            | "aether:zanite_hoe"
            | "aether:zanite_sword"
    )
}

/// Whether `item_id` is a Skyroot tool (grants double drops on eligible Aether blocks).
pub fn is_skyroot_tool(item_id: &str) -> bool {
    matches!(
        item_id,
        "aether:skyroot_pickaxe"
            | "aether:skyroot_axe"
            | "aether:skyroot_shovel"
            | "aether:skyroot_hoe"
    )
}

/// Whether `item_id` is a Holystone tool (1/25 chance to drop an Ambrosium Shard).
pub fn is_holystone_tool(item_id: &str) -> bool {
    matches!(
        item_id,
        "aether:holystone_pickaxe"
            | "aether:holystone_axe"
            | "aether:holystone_shovel"
            | "aether:holystone_hoe"
    )
}

/// Whether `item_id` is a Gravitite tool (can levitate blocks when right-clicked).
pub fn is_gravitite_tool(item_id: &str) -> bool {
    matches!(
        item_id,
        "aether:gravitite_pickaxe" | "aether:gravitite_axe" | "aether:gravitite_shovel" | "aether:gravitite_hoe"
    )
}

/// Holystone tool Ambrosium Shard drop denominator (`1 / 25` = 4%).
pub const HOLYSTONE_AMBROSIUM_CHANCE_DENOM: u32 = 25;

/// Whether a block is eligible for Skyroot double-drops (exact 21 blocks carrying
/// `aether:double_drops` in `aether-1.21.1-1.5.10-neoforge.jar`).
pub fn is_double_drop_block(block_id: &str) -> bool {
    matches!(
        block_id,
        "aether:aether_dirt"
            | "aether:aether_grass_block"
            | "aether:ambrosium_ore"
            | "aether:berry_bush"
            | "aether:berry_bush_stem"
            | "aether:blue_aercloud"
            | "aether:cold_aercloud"
            | "aether:crystal_fruit_leaves"
            | "aether:crystal_leaves"
            | "aether:decorated_holiday_leaves"
            | "aether:golden_aercloud"
            | "aether:golden_oak_leaves"
            | "aether:golden_oak_log"
            | "aether:golden_oak_wood"
            | "aether:holiday_leaves"
            | "aether:holystone"
            | "aether:mossy_holystone"
            | "aether:quicksoil"
            | "aether:skyroot_leaves"
            | "aether:skyroot_log"
            | "aether:skyroot_wood"
    )
}

/// Aercloud vertical launch velocities (`BlueAercloudBlock`: `2.0`).
pub const BLUE_AERCLOUD_LAUNCH_VY: f64 = 2.0;
pub const GOLDEN_AERCLOUD_LAUNCH_VY: f64 = 0.65;
pub const QUICKSOIL_FRICTION: f32 = 1.1;

/// Maximum Life Shards a player can consume (+2 max health / +1 heart per shard).
pub const MAX_LIFE_SHARDS: u32 = 10;
pub const LIFE_SHARD_HEALTH_BONUS: f32 = 2.0;
pub const BASE_PLAYER_MAX_HEALTH: f32 = 20.0;

/// Compute player max health for a given consumed Life Shard count (clamped to `0..=10`).
pub fn max_health_for_life_shards(shards: u32) -> f32 {
    BASE_PLAYER_MAX_HEALTH + (shards.min(MAX_LIFE_SHARDS) as f32) * LIFE_SHARD_HEALTH_BONUS
}

/// Try to consume a Life Shard. Returns `Some(new_count)` or `None` if already at cap (10).
pub fn try_consume_life_shard(current: u32) -> Option<u32> {
    if current < MAX_LIFE_SHARDS {
        Some(current + 1)
    } else {
        None
    }
}

/// Whether `block_id` is banned from placement in ultracold Aether biomes
/// (`data/aether/recipe/*_block_ban.json`).
pub fn is_ultracold_banned_block(block_id: &str) -> bool {
    matches!(
        block_id,
        "minecraft:fire"
            | "minecraft:soul_fire"
            | "minecraft:torch"
            | "minecraft:wall_torch"
            | "minecraft:lantern"
    )
}

/// Whether `item_id` is banned from use/placement in ultracold Aether biomes
/// (`data/aether/recipe/*_item_ban.json`).
pub fn is_ultracold_banned_item(item_id: &str) -> bool {
    matches!(
        item_id,
        "minecraft:fire_charge"
            | "minecraft:flint_and_steel"
            | "minecraft:torch"
            | "minecraft:lantern"
    )
}

/// Exact `aether:ambrosium_enchanting` conversion.
pub fn ambrosium_enchant_block(block_id: &str) -> Option<&'static str> {
    match block_id {
        "aether:aether_grass_block" => Some("aether:enchanted_aether_grass_block"),
        _ => None,
    }
}

/// Exact `aether:swet_ball_conversion` table.
pub fn swet_ball_convert_block(block_id: &str, biome: &str) -> Option<&'static str> {
    match (block_id, biome) {
        ("aether:aether_dirt", _) => Some("aether:aether_grass_block"),
        ("minecraft:dirt", "minecraft:mushroom_fields") => Some("minecraft:mycelium"),
        ("minecraft:dirt", _) => Some("minecraft:grass_block"),
        ("minecraft:grass_block", "minecraft:old_growth_pine_taiga" | "minecraft:old_growth_spruce_taiga") => {
            Some("minecraft:podzol")
        }
        ("minecraft:netherrack", "minecraft:crimson_forest") => Some("minecraft:crimson_nylium"),
        ("minecraft:netherrack", "minecraft:warped_forest") => Some("minecraft:warped_nylium"),
        _ => None,
    }
}

/// Exact `aether:icestone_freezable` / `aether:accessory_freezable` conversions.
pub fn icestone_freeze_block(block_id: &str) -> Option<&'static str> {
    match block_id {
        "minecraft:water" => Some("minecraft:ice"),
        "minecraft:lava" => Some("minecraft:obsidian"),
        _ => None,
    }
}

/// Ultracold `aether:placement_conversion` rule in The Aether dimension
/// (`data/aether/recipe/aerogel_conversion.json`: placing lava forms Aerogel).
pub fn ultracold_placement_conversion(block_id: &str) -> Option<&'static str> {
    match block_id {
        "minecraft:lava" => Some("aether:aerogel"),
        _ => None,
    }
}

/// Special weapon effect computed purely from `(weapon_id, target_kind, base_damage)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeaponHitEffect {
    pub damage: f32,
    pub burn_seconds: u32,
    pub lifesteal: f32,
    pub strike_lightning: bool,
    pub drop_extra_gold_nugget: bool,
}

pub fn compute_weapon_effect(weapon_id: &str, target_kind: &str, base_damage: f32) -> WeaponHitEffect {
    let mut fx = WeaponHitEffect {
        damage: base_damage,
        burn_seconds: 0,
        lifesteal: 0.0,
        strike_lightning: false,
        drop_extra_gold_nugget: false,
    };
    match weapon_id {
        "aether:flaming_sword" => {
            fx.burn_seconds = 3;
        }
        "aether:holy_sword" => {
            if is_undead_kind(target_kind) {
                fx.damage += 15.0;
            }
        }
        "aether:pig_slayer" => {
            if target_kind.contains("pig") || target_kind == "aether:phyg" {
                fx.damage += 10.0;
            }
        }
        "aether:vampire_blade" => {
            fx.lifesteal = 1.0;
        }
        "aether:lightning_sword" => {
            fx.strike_lightning = true;
        }
        "aether:candy_cane_sword" => {
            fx.drop_extra_gold_nugget = true;
        }
        _ => {}
    }
    fx
}

fn is_undead_kind(kind: &str) -> bool {
    matches!(
        kind,
        "minecraft:zombie"
            | "minecraft:zombie_villager"
            | "minecraft:husk"
            | "minecraft:drowned"
            | "minecraft:skeleton"
            | "minecraft:stray"
            | "minecraft:bogged"
            | "minecraft:wither_skeleton"
            | "minecraft:phantom"
            | "minecraft:wither"
            | "minecraft:zombified_piglin"
            | "minecraft:zoglin"
            | "minecraft:skeleton_horse"
            | "minecraft:zombie_horse"
    )
}

/// Food healing / cure effects for Aether consumables.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FoodEffect {
    pub heal: f32,
    pub cure_poison: bool,
    pub hunger_ticks: u32,
}

pub fn food_effect(item_id: &str) -> Option<FoodEffect> {
    match item_id {
        "aether:blue_berry" => Some(FoodEffect { heal: 0.0, cure_poison: false, hunger_ticks: 0 }),
        "aether:enchanted_berry" => Some(FoodEffect { heal: 4.0, cure_poison: false, hunger_ticks: 0 }),
        "aether:healing_stone" => Some(FoodEffect { heal: 8.0, cure_poison: false, hunger_ticks: 0 }),
        "aether:white_apple" => Some(FoodEffect { heal: 2.0, cure_poison: true, hunger_ticks: 0 }),
        "aether:blue_gummy_swet" => Some(FoodEffect { heal: 6.0, cure_poison: false, hunger_ticks: 0 }),
        "aether:golden_gummy_swet" => Some(FoodEffect { heal: 10.0, cure_poison: false, hunger_ticks: 0 }),
        "aether:skyroot_remedy_bucket" => Some(FoodEffect { heal: 2.0, cure_poison: true, hunger_ticks: 0 }),
        _ => None,
    }
}
