//! Pure domain rules for Apothic Attributes (`apothic_attributes`).
//!
//! Zero Horizon types — mirrors upstream `ALObjects$Attributes`, `ALConfig`,
//! `ALCombatRules`, `AttributeEvents`, and `mob_effect.*` bytecode verbatim.
//! Unit-tested standalone in `tests/logic/`.

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "apothic_attributes";

/// Default `ALConfig.knowledgeMultiplier`.
pub const DEFAULT_KNOWLEDGE_MULTIPLIER: f32 = 4.0;

/// Default `ALConfig.negativeArmorFactor`.
pub const DEFAULT_NEGATIVE_ARMOR_FACTOR: f32 = 0.015;

/// Default `ALConfig.enableAttributesGui`.
pub const DEFAULT_ENABLE_ATTRIBUTES_GUI: bool = true;

/// Default `ALConfig.enablePotionTooltips`.
pub const DEFAULT_ENABLE_POTION_TOOLTIPS: bool = true;

/// Default `ALConfig.DEFAULT_BLOCKED_ATTRIBUTES`.
pub const DEFAULT_BLOCKED_ATTRIBUTES: &[&str] = &[
    "neoforge:nametag_distance",
    "neoforge:creative_flight",
    "apothic_attributes:elytra_flight",
    "apothic_attributes:ghost_health",
];

/// Display kind for an attribute tooltip (`AttributeDisplay` mirror).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayKind {
    Ranged,
    Percentage,
    Boolean,
}

/// Sentiment for tooltip coloring (`Sentiment` mirror).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrSentiment {
    Positive,
    Negative,
    Neutral,
}

/// Pure metadata for one of Apothic Attributes' 22 registered attributes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttributeDef {
    /// Path inside `apothic_attributes:` namespace.
    pub path: &'static str,
    /// Full namespaced id (`apothic_attributes:<path>`).
    pub id: &'static str,
    pub default: f64,
    pub min: f64,
    pub max: f64,
    pub syncable: bool,
    pub display: DisplayKind,
    pub sentiment: AttrSentiment,
}

/// All 22 attributes declared by `dev.shadowsoffire.apothic_attributes.api.ALObjects$Attributes`.
pub const ATTRIBUTES: &[AttributeDef] = &[
    AttributeDef {
        path: "armor_pierce",
        id: "apothic_attributes:armor_pierce",
        default: 0.0,
        min: 0.0,
        max: 1000.0,
        syncable: true,
        display: DisplayKind::Ranged,
        sentiment: AttrSentiment::Positive,
    },
    AttributeDef {
        path: "armor_shred",
        id: "apothic_attributes:armor_shred",
        default: 0.0,
        min: 0.0,
        max: 2.0,
        syncable: true,
        display: DisplayKind::Percentage,
        sentiment: AttrSentiment::Positive,
    },
    AttributeDef {
        path: "arrow_damage",
        id: "apothic_attributes:arrow_damage",
        default: 1.0,
        min: 0.0,
        max: 10.0,
        syncable: true,
        display: DisplayKind::Percentage,
        sentiment: AttrSentiment::Positive,
    },
    AttributeDef {
        path: "arrow_velocity",
        id: "apothic_attributes:arrow_velocity",
        default: 1.0,
        min: 0.0,
        max: 10.0,
        syncable: true,
        display: DisplayKind::Percentage,
        sentiment: AttrSentiment::Positive,
    },
    AttributeDef {
        path: "cold_damage",
        id: "apothic_attributes:cold_damage",
        default: 0.0,
        min: 0.0,
        max: 1000.0,
        syncable: true,
        display: DisplayKind::Ranged,
        sentiment: AttrSentiment::Positive,
    },
    AttributeDef {
        path: "cooldown_reduction",
        id: "apothic_attributes:cooldown_reduction",
        default: 0.0,
        min: -10.0,
        max: 0.95,
        syncable: true,
        display: DisplayKind::Percentage,
        sentiment: AttrSentiment::Positive,
    },
    AttributeDef {
        path: "crit_chance",
        id: "apothic_attributes:crit_chance",
        default: 0.05,
        min: 0.0,
        max: 10.0,
        syncable: true,
        display: DisplayKind::Percentage,
        sentiment: AttrSentiment::Positive,
    },
    AttributeDef {
        path: "crit_damage",
        id: "apothic_attributes:crit_damage",
        default: 1.5,
        min: 1.0,
        max: 100.0,
        syncable: true,
        display: DisplayKind::Percentage,
        sentiment: AttrSentiment::Positive,
    },
    AttributeDef {
        path: "current_hp_damage",
        id: "apothic_attributes:current_hp_damage",
        default: 0.0,
        min: 0.0,
        max: 1.0,
        syncable: true,
        display: DisplayKind::Percentage,
        sentiment: AttrSentiment::Positive,
    },
    AttributeDef {
        path: "dodge_chance",
        id: "apothic_attributes:dodge_chance",
        default: 0.0,
        min: 0.0,
        max: 1.0,
        syncable: true,
        display: DisplayKind::Percentage,
        sentiment: AttrSentiment::Positive,
    },
    AttributeDef {
        path: "draw_speed",
        id: "apothic_attributes:draw_speed",
        default: 1.0,
        min: 0.0,
        max: 4.0,
        syncable: true,
        display: DisplayKind::Percentage,
        sentiment: AttrSentiment::Positive,
    },
    AttributeDef {
        path: "elytra_flight",
        id: "apothic_attributes:elytra_flight",
        default: 0.0,
        min: 0.0,
        max: 1.0,
        syncable: true,
        display: DisplayKind::Boolean,
        sentiment: AttrSentiment::Positive,
    },
    AttributeDef {
        path: "experience_gained",
        id: "apothic_attributes:experience_gained",
        default: 1.0,
        min: 0.0,
        max: 1000.0,
        syncable: true,
        display: DisplayKind::Percentage,
        sentiment: AttrSentiment::Positive,
    },
    AttributeDef {
        path: "fire_damage",
        id: "apothic_attributes:fire_damage",
        default: 0.0,
        min: 0.0,
        max: 1000.0,
        syncable: true,
        display: DisplayKind::Ranged,
        sentiment: AttrSentiment::Positive,
    },
    AttributeDef {
        path: "ghost_health",
        id: "apothic_attributes:ghost_health",
        default: 0.0,
        min: 0.0,
        max: 1000.0,
        syncable: true,
        display: DisplayKind::Ranged,
        sentiment: AttrSentiment::Positive,
    },
    AttributeDef {
        path: "healing_received",
        id: "apothic_attributes:healing_received",
        default: 1.0,
        min: 0.0,
        max: 1000.0,
        syncable: true,
        display: DisplayKind::Percentage,
        sentiment: AttrSentiment::Positive,
    },
    AttributeDef {
        path: "life_steal",
        id: "apothic_attributes:life_steal",
        default: 0.0,
        min: 0.0,
        max: 10.0,
        syncable: true,
        display: DisplayKind::Percentage,
        sentiment: AttrSentiment::Positive,
    },
    AttributeDef {
        path: "mining_speed",
        id: "apothic_attributes:mining_speed",
        default: 1.0,
        min: 0.0,
        max: 10.0,
        syncable: true,
        display: DisplayKind::Percentage,
        sentiment: AttrSentiment::Positive,
    },
    AttributeDef {
        path: "overheal",
        id: "apothic_attributes:overheal",
        default: 0.0,
        min: 0.0,
        max: 10.0,
        syncable: true,
        display: DisplayKind::Percentage,
        sentiment: AttrSentiment::Positive,
    },
    AttributeDef {
        path: "projectile_damage",
        id: "apothic_attributes:projectile_damage",
        default: 1.0,
        min: 0.0,
        max: 10.0,
        syncable: true,
        display: DisplayKind::Percentage,
        sentiment: AttrSentiment::Positive,
    },
    AttributeDef {
        path: "prot_pierce",
        id: "apothic_attributes:prot_pierce",
        default: 0.0,
        min: 0.0,
        max: 34.0,
        syncable: true,
        display: DisplayKind::Ranged,
        sentiment: AttrSentiment::Positive,
    },
    AttributeDef {
        path: "prot_shred",
        id: "apothic_attributes:prot_shred",
        default: 0.0,
        min: 0.0,
        max: 0.9,
        syncable: true,
        display: DisplayKind::Percentage,
        sentiment: AttrSentiment::Positive,
    },
];

/// Entity types with an attribute row in Horizon `0342a42` / MC 26.4.1 (`attributes.json` `entities`).
/// Upstream's `EntityAttributeModificationEvent` handler (`ApothicAttributes.applyAttribs`) gives every
/// living entity type all of this mod's attributes; players and mobs lack them otherwise, so
/// `add_attribute_modifier` is refused. Other mods' own entity types are not enumerable at load.
pub const ATTRIBUTE_ENTITY_TYPES: &[&str] = &[
    "minecraft:allay",
    "minecraft:armadillo",
    "minecraft:armor_stand",
    "minecraft:axolotl",
    "minecraft:bat",
    "minecraft:bee",
    "minecraft:blaze",
    "minecraft:bogged",
    "minecraft:breeze",
    "minecraft:camel",
    "minecraft:camel_husk",
    "minecraft:cat",
    "minecraft:cave_spider",
    "minecraft:chicken",
    "minecraft:cod",
    "minecraft:copper_golem",
    "minecraft:cow",
    "minecraft:creaking",
    "minecraft:creeper",
    "minecraft:dolphin",
    "minecraft:donkey",
    "minecraft:drowned",
    "minecraft:elder_guardian",
    "minecraft:ender_dragon",
    "minecraft:enderman",
    "minecraft:endermite",
    "minecraft:evoker",
    "minecraft:fox",
    "minecraft:frog",
    "minecraft:frostbite",
    "minecraft:ghast",
    "minecraft:giant",
    "minecraft:glow_squid",
    "minecraft:goat",
    "minecraft:guardian",
    "minecraft:happy_ghast",
    "minecraft:hoglin",
    "minecraft:horse",
    "minecraft:husk",
    "minecraft:illusioner",
    "minecraft:iron_golem",
    "minecraft:llama",
    "minecraft:magma_cube",
    "minecraft:mannequin",
    "minecraft:mooshroom",
    "minecraft:mule",
    "minecraft:nautilus",
    "minecraft:ocelot",
    "minecraft:panda",
    "minecraft:parched",
    "minecraft:parrot",
    "minecraft:phantom",
    "minecraft:pig",
    "minecraft:piglin",
    "minecraft:piglin_brute",
    "minecraft:pillager",
    "minecraft:player",
    "minecraft:polar_bear",
    "minecraft:pufferfish",
    "minecraft:rabbit",
    "minecraft:ravager",
    "minecraft:salmon",
    "minecraft:sheep",
    "minecraft:shulker",
    "minecraft:silverfish",
    "minecraft:skeleton",
    "minecraft:skeleton_horse",
    "minecraft:slime",
    "minecraft:sniffer",
    "minecraft:snow_golem",
    "minecraft:spider",
    "minecraft:squid",
    "minecraft:stray",
    "minecraft:strider",
    "minecraft:sulfur_cube",
    "minecraft:tadpole",
    "minecraft:trader_llama",
    "minecraft:tropical_fish",
    "minecraft:turtle",
    "minecraft:vex",
    "minecraft:villager",
    "minecraft:vindicator",
    "minecraft:wandering_trader",
    "minecraft:warden",
    "minecraft:witch",
    "minecraft:wither",
    "minecraft:wither_skeleton",
    "minecraft:wolf",
    "minecraft:zoglin",
    "minecraft:zombie",
    "minecraft:zombie_horse",
    "minecraft:zombie_nautilus",
    "minecraft:zombie_villager",
    "minecraft:zombified_piglin",
];

/// Validate a resource-location-like identifier string.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':' | b'/')
        })
}

/// Normalize a command attribute argument: a bare path or a defaulted `minecraft:` namespace
/// (what an `id` argument delivers for `crit_chance`) resolves to the `apothic_attributes:` id.
pub fn normalize_attribute_id(raw: &str) -> String {
    let raw = raw.trim();
    match raw.split_once(':') {
        None => format!("apothic_attributes:{raw}"),
        Some(("minecraft", path)) if ATTRIBUTES.iter().any(|a| a.path == path) => {
            format!("apothic_attributes:{path}")
        }
        Some(_) => raw.to_string(),
    }
}

/// Entity kinds `AttributeEvents.arrow` treats as `AbstractArrow`.
pub fn is_arrow_entity_kind(kind: &str) -> bool {
    matches!(kind, "minecraft:arrow" | "minecraft:spectral_arrow" | "minecraft:trident")
}

/// Find an attribute definition by full id or bare path.
pub fn find_attribute(id: &str) -> Option<&'static AttributeDef> {
    let norm = normalize_attribute_id(id);
    ATTRIBUTES.iter().find(|a| a.id == norm)
}

/// Clamp a value into `[def.min, def.max]`, sending NaN to `def.min` (vanilla `RangedAttribute.sanitizeValue`).
pub fn sanitize_attribute_value(def: &AttributeDef, value: f64) -> f64 {
    if value.is_nan() {
        def.min
    } else {
        value.clamp(def.min, def.max)
    }
}

/// Format an attribute value according to its display kind for chat/tooltip output.
pub fn format_attribute_value(def: &AttributeDef, value: f64) -> String {
    match def.display {
        DisplayKind::Boolean => {
            if value > 0.0 {
                "enabled".to_string()
            } else {
                "disabled".to_string()
            }
        }
        DisplayKind::Percentage => format!("{:.1}%", value * 100.0),
        DisplayKind::Ranged => format!("{:.2}", value),
    }
}

// ---------------------------------------------------------------------------
// ALCombatRules (exact match of bytecode)
// ---------------------------------------------------------------------------

/// `ALCombatRules.getAValue(damage)`:
/// `damage < 20.0 ? 10.0 : 10.0 + (damage - 20.0) / 2.0`.
pub fn get_a_value(damage: f32) -> f32 {
    if damage < 20.0 {
        10.0
    } else {
        10.0 + (damage - 20.0) * 0.5
    }
}

/// `ALCombatRules.getArmorDamageReduction(damage, armor, toughness)` (multiplier applied to damage).
pub fn get_armor_damage_reduction(damage: f32, armor: f32, _toughness: f32) -> f32 {
    let a = get_a_value(damage);
    a / (a + armor)
}

/// `ALCombatRules.getBypassResistance(damage, armor, toughness)`:
/// `min(toughness * 0.02, 0.6)`.
pub fn get_bypass_resistance(toughness: f32) -> f32 {
    (toughness * 0.02).min(0.6).max(0.0)
}

/// `ALCombatRules.getDamageAfterArmor` including armor shred, armor pierce, toughness bypass resistance,
/// and negative armor amplification (`negativeArmorFactor = 0.015`).
pub fn get_damage_after_armor(
    damage: f32,
    mut armor: f32,
    toughness: f32,
    armor_shred: f32,
    armor_pierce: f32,
    negative_armor_factor: f32,
) -> f32 {
    let bypass_res = get_bypass_resistance(toughness);
    if armor_shred > 0.001 {
        let eff_shred = armor_shred * (1.0 - bypass_res);
        armor *= 1.0 - eff_shred;
    }
    if armor_pierce > 0.001 {
        let eff_pierce = armor_pierce * (1.0 - bypass_res);
        armor -= eff_pierce;
    }
    if armor <= 0.0 {
        damage + (negative_armor_factor * (-armor) * damage)
    } else {
        damage * get_armor_damage_reduction(damage, armor, toughness)
    }
}

/// `ALCombatRules.getProtDamageReduction(protPoints)` (multiplier applied to damage):
/// `1.0 - min(0.025 * protPoints, 0.85)`.
pub fn get_prot_damage_reduction(prot_points: f32) -> f32 {
    1.0 - (0.025 * prot_points).min(0.85)
}

/// `ALCombatRules.getDamageAfterProtection` including prot shred and prot pierce.
pub fn get_damage_after_protection(
    damage: f32,
    mut prot_points: f32,
    prot_shred: f32,
    prot_pierce: f32,
) -> f32 {
    if prot_shred > 0.001 {
        prot_points *= 1.0 - prot_shred;
    }
    if prot_pierce > 0.001 {
        prot_points -= prot_pierce;
    }
    if prot_points <= 0.0 {
        damage
    } else {
        damage * get_prot_damage_reduction(prot_points)
    }
}

// ---------------------------------------------------------------------------
// AttributeEvents formulas (exact match of bytecode)
// ---------------------------------------------------------------------------

/// Apothic multi-crit roll from `AttributeEvents.apothCriticalStrike`:
/// Loops while `roll <= crit_chance && crit_dmg > 1.0`:
///   `crit_chance -= 1.0;`
///   `dmg += base_damage * (crit_dmg - 1.0);`
///   `crit_dmg *= 0.85;`
/// Returns `(final_damage, crit_count)`.
pub fn apply_apoth_crit<F>(
    base_damage: f32,
    mut crit_chance: f64,
    mut crit_damage: f32,
    mut next_f32: F,
) -> (f32, u32)
where
    F: FnMut() -> f32,
{
    let mut dmg = base_damage;
    let mut crits = 0u32;
    while (next_f32() as f64) <= crit_chance && crit_damage > 1.0 {
        crit_chance -= 1.0;
        dmg += base_damage * (crit_damage - 1.0);
        crit_damage *= 0.85;
        crits += 1;
        // Guard against absurdly high crit chance values causing huge loops.
        if crits >= 64 {
            break;
        }
    }
    (dmg, crits)
}

/// Vanilla jump-crit multiplier floor from `AttributeEvents.vanillaCritDmg`.
pub fn vanilla_crit_multiplier(vanilla_mult: f32, crit_damage: f32) -> f32 {
    vanilla_mult.max(crit_damage)
}

/// Exact dodge seed hash from `AttributeEvents.computeDodgeSeed`.
pub fn compute_dodge_seed(tick_count: i32, uuid_hash: i32) -> i32 {
    const GOLDEN: i32 = -1640531527; // 0x9E3779B9
    let x = tick_count.wrapping_add(uuid_hash);
    x.wrapping_add(GOLDEN)
        .wrapping_add(x.wrapping_shl(6))
        .wrapping_add(x.wrapping_shr(2))
}

/// Deterministic PRNG step matching Java `Random.nextFloat()` style seeding for dodge checks.
pub fn dodge_roll_from_seed(seed: i32) -> f64 {
    let mut s = (seed as u64) ^ 0x5DEECE66Du64;
    s &= (1u64 << 48) - 1;
    s = (s.wrapping_mul(0x5DEECE66Du64).wrapping_add(11)) & ((1u64 << 48) - 1);
    let bits = (s >> 24) as u32;
    (bits as f64) / ((1u32 << 24) as f64)
}

/// `AttributeEvents.isDodging`: true iff `roll <= dodge_chance` and `dodge_chance > 0.0`.
pub fn is_dodging(dodge_chance: f64, roll: f64) -> bool {
    dodge_chance > 0.0 && roll <= dodge_chance
}

/// `AttributeEvents.lifeStealOverheal`: life steal heal amount.
pub fn life_steal_amount(dealt_damage: f32, pre_damage_health: f32, life_steal: f32) -> f32 {
    if life_steal as f64 <= 0.001 {
        return 0.0;
    }
    let effective = dealt_damage.min(pre_damage_health.max(0.0));
    (effective * life_steal).max(0.0)
}

/// `AttributesUtil.getOverhealCap`: 50% of max health.
pub fn overheal_cap(max_health: f32) -> f32 {
    max_health * 0.5
}

/// `AttributeEvents.lifeStealOverheal`: absorption shield gained from overheal.
pub fn overheal_gain(
    dealt_damage: f32,
    pre_damage_health: f32,
    overheal: f32,
    current_absorption: f32,
    max_health: f32,
) -> f32 {
    if overheal <= 0.0 {
        return 0.0;
    }
    let cap = overheal_cap(max_health);
    if current_absorption >= cap {
        return 0.0;
    }
    let effective = dealt_damage.min(pre_damage_health.max(0.0));
    (cap - current_absorption).min(effective * overheal).max(0.0)
}

/// Auxiliary fire damage extra burn ticks (`10.0 * fire_damage`).
pub fn aux_fire_ticks(fire_damage: f32) -> i32 {
    if fire_damage <= 0.0 {
        0
    } else {
        (10.0 * fire_damage) as i32
    }
}

/// Auxiliary cold damage slowness `(duration_ticks, amplifier)`.
pub fn aux_cold_slowness(cold_damage: f32) -> (i32, i32) {
    if cold_damage <= 0.0 {
        return (0, 0);
    }
    let duration = (150.0_f32.min(15.0 * cold_damage)) as i32;
    let rounded = (cold_damage / 5.0).round() as i32;
    let amp = if rounded <= 1 {
        0
    } else {
        (31 - rounded.leading_zeros() as i32).max(0)
    };
    (duration, amp)
}

/// Auxiliary current HP damage (`target_health * current_hp_pct`).
pub fn aux_current_hp_damage(target_health: f32, current_hp_pct: f32) -> f32 {
    if current_hp_pct <= 0.0 || target_health <= 0.0 {
        0.0
    } else {
        target_health * current_hp_pct
    }
}

/// Draw speed tick duration delta matching `AttributeEvents.drawSpeed`.
/// Returns the integer delta to add to `duration` on `tick_count`.
pub fn draw_speed_duration_delta(draw_speed: f64, tick_count: i32) -> i32 {
    let mut extra = draw_speed - 1.0;
    if extra == 0.0 {
        return 0;
    }
    let step = if extra < 0.0 {
        extra = -extra;
        1
    } else {
        -1
    };
    let mut delta = 0;
    while extra > 1.0 {
        delta += step;
        extra -= 1.0;
    }
    if extra > 0.5 {
        if tick_count.rem_euclid(2) == 0 {
            delta += step;
        }
        extra -= 0.5;
    }
    let interval = (1.0 / extra.min(1.0)).floor() as i32;
    if interval > 0 && tick_count.rem_euclid(interval) == 0 {
        delta += step;
    }
    delta
}

/// Returns true if an item id can benefit from `draw_speed` (bows, crossbows, tridents).
pub fn can_benefit_from_draw_speed(item_id: &str) -> bool {
    matches!(item_id, "minecraft:bow" | "minecraft:crossbow" | "minecraft:trident")
}

/// Scale experience integer by `experience_gained` multiplier.
pub fn scale_experience(xp: i32, experience_gained: f64) -> i32 {
    ((xp as f64) * experience_gained) as i32
}

/// Scale break speed by `mining_speed` multiplier.
pub fn scale_break_speed(speed: f32, mining_speed: f64) -> f32 {
    speed * (mining_speed as f32)
}

/// Scale healing amount by `healing_received` multiplier.
pub fn scale_healing(amount: f32, healing_received: f64) -> f32 {
    amount * (healing_received as f32)
}

/// Scale projectile damage by `projectile_damage` multiplier.
pub fn scale_projectile_damage(amount: f32, projectile_damage: f64) -> f32 {
    amount * (projectile_damage as f32)
}

// ---------------------------------------------------------------------------
// Custom MobEffects formulas (exact match of bytecode)
// ---------------------------------------------------------------------------

/// `BleedingEffect.shouldApplyEffectTickThisTick`: every 40 ticks (2 seconds).
pub fn bleeding_should_tick(remaining_ticks: i32) -> bool {
    remaining_ticks.rem_euclid(40) == 0
}

/// `BleedingEffect.applyEffectTick`: `1.0 + amplifier` damage.
pub fn bleeding_damage(amplifier: i32) -> f32 {
    1.0 + amplifier.max(0) as f32
}

/// `DetonationEffect.applyEffectTick`: `(1 + amplifier) * fire_ticks / 14.0`.
pub fn detonation_damage(fire_ticks: i32, amplifier: i32) -> f32 {
    if fire_ticks <= 0 {
        0.0
    } else {
        ((1 + amplifier.max(0)) * fire_ticks) as f32 / 14.0
    }
}

/// `Sundering` incoming damage multiplier: `+20%` per level (`amplifier + 1`).
pub fn sundering_damage_multiplier(amplifier: i32) -> f32 {
    1.0 + 0.2 * (amplifier.max(0) + 1) as f32
}

/// `KnowledgeEffect` experience multiplier: `knowledge_multiplier * (amp + 1) - 1.0` add_multiplied_total.
pub fn knowledge_xp_bonus_modifier(knowledge_multiplier: f32, amplifier: i32) -> f64 {
    (knowledge_multiplier * (amplifier.max(0) + 1) as f32 - 1.0) as f64
}

// ---------------------------------------------------------------------------
// Damage type classification (matching upstream tags)
// ---------------------------------------------------------------------------

/// Whether a damage type is physical for Life Steal / Overheal purposes.
pub fn is_physical_damage_type(damage_type: &str) -> bool {
    matches!(
        damage_type,
        "minecraft:player_attack"
            | "minecraft:mob_attack"
            | "minecraft:mob_attack_no_aggro"
            | "minecraft:arrow"
            | "minecraft:trident"
            | "minecraft:thrown"
            | "minecraft:spit"
            | "minecraft:sting"
            | "minecraft:sweet_berry_bush"
            | "minecraft:cactus"
            | "minecraft:thorns"
            | "apothic_attributes:current_hp_damage"
    )
}

/// Whether a damage type is excluded from Apothic critical strikes.
pub fn can_crit_damage_type(damage_type: &str) -> bool {
    !matches!(
        damage_type,
        "apothic_attributes:current_hp_damage"
            | "minecraft:out_of_world"
            | "minecraft:generic_kill"
            | "minecraft:starve"
            | "minecraft:drown"
            | "minecraft:suffocate"
            | "minecraft:in_wall"
    )
}

/// Whether a damage type represents a projectile impact.
pub fn is_projectile_damage_type(damage_type: &str) -> bool {
    matches!(
        damage_type,
        "minecraft:arrow"
            | "minecraft:trident"
            | "minecraft:thrown"
            | "minecraft:fireball"
            | "minecraft:unattributed_fireball"
            | "minecraft:mob_projectile"
            | "minecraft:spit"
            | "minecraft:wither_skull"
            | "minecraft:wind_charge"
    )
}

// ---------------------------------------------------------------------------
// BonusModifierCommand parsing
// ---------------------------------------------------------------------------

/// Attribute modifier operation matching vanilla `AttributeModifier.Operation`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModOp {
    AddValue,
    AddMultipliedBase,
    AddMultipliedTotal,
}

impl ModOp {
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "add_value" | "addition" => Some(Self::AddValue),
            "add_multiplied_base" | "multiply_base" => Some(Self::AddMultipliedBase),
            "add_multiplied_total" | "multiply_total" => Some(Self::AddMultipliedTotal),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::AddValue => "add_value",
            Self::AddMultipliedBase => "add_multiplied_base",
            Self::AddMultipliedTotal => "add_multiplied_total",
        }
    }
}

/// Parsed `/add_bonus_modifier <attribute> <op> <value> [slot]`.
#[derive(Clone, Debug, PartialEq)]
pub struct BonusModifierArgs {
    pub attribute: String,
    pub op: ModOp,
    pub value: f64,
    pub slot: String,
}

/// Parse arguments after `add_bonus_modifier`.
pub fn parse_bonus_modifier_args(args: &[&str]) -> Result<BonusModifierArgs, &'static str> {
    if args.len() < 3 || args.len() > 4 {
        return Err("Usage: /add_bonus_modifier <attribute> <op> <value> [slot]");
    }
    let attribute = normalize_attribute_id(args[0]);
    if !is_valid_id(&attribute) {
        return Err("Invalid attribute id");
    }
    let op = ModOp::parse(args[1])
        .ok_or("Invalid op (expected add_value, add_multiplied_base, add_multiplied_total)")?;
    let value: f64 = args[2].parse().map_err(|_| "Invalid numeric value")?;
    if !value.is_finite() {
        return Err("Modifier value must be finite");
    }
    let slot = if args.len() == 4 {
        args[3].to_string()
    } else {
        "any".to_string()
    };
    Ok(BonusModifierArgs { attribute, op, value, slot })
}

/// Deterministic xorshift64 helper for server-side crit rolls (avoids global RNG bias).
pub fn crit_roll_from_context(entity_id: i32, attacker_id: i32, amount: f32, counter: u64) -> f32 {
    let mut x = (entity_id as u64).wrapping_mul(0x9E3779B97F4A7C15)
        ^ (attacker_id as u64).wrapping_mul(0xBF58476D1CE4E5B9)
        ^ (amount.to_bits() as u64).wrapping_mul(0x94D049BB133111EB)
        ^ counter.wrapping_mul(0xD6E8FEB86659FD93);
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58476D1CE4E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D049BB133111EB);
    x ^= x >> 31;
    ((x >> 40) as u32) as f32 / ((1u32 << 24) as f32)
}
