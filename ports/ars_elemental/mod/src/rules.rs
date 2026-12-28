//! Pure domain rules for Ars Elemental (zero Horizon types; unit-tested in `tests/logic`).
//!
//! All numeric constants match ATM10 Aeronautics `ars_elemental-1.21.1-0.7.10.4.jar`
//! (`ConfigHandler$Common`, `DamageEvents`, `ShieldEvents`, `ModPotions`, `ElementalArmor`).

use std::collections::HashMap;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "ars_elemental";

// ---------------------------------------------------------------------------
// Config defaults (from ConfigHandler$Common)
// ---------------------------------------------------------------------------

/// Default mana cost discount for lesser elemental foci (`elemental_less_focus_discount`).
pub const LESSER_FOCUS_DISCOUNT: f64 = 0.15;
/// Default mana cost discount for greater elemental foci (`elemental_maj_focus_discount`).
pub const GREATER_FOCUS_DISCOUNT: f64 = 0.25;
/// Default amplify multiplier per focus tier (`fire_focus_buff` etc. — doubled for greater).
pub const FOCUS_AMPLIFY_BASE: f64 = 1.0;
/// Default dampen penalty applied by non-matching lesser foci (`fire_focus_debuff` etc.).
pub const FOCUS_DAMPEN_BASE: f64 = -1.0;

/// Max mana bonus granted by each equipped elemental armor piece (`armorMaxMana`).
pub const ARMOR_MAX_MANA_PER_PIECE: f64 = 100.0;
/// Mana regen bonus (per second) granted by each equipped elemental armor piece (`armorManaRegen`).
pub const ARMOR_MANA_REGEN_PER_PIECE: f64 = 4.0;
/// Default base player max mana when standing in for Ars Nouveau's ManaCap.
pub const BASE_MAX_MANA: f64 = 100.0;
/// Default base player mana regen per second.
pub const BASE_MANA_REGEN: f64 = 10.0;

/// Piercing prism lens maximum pierce count (`pierceLensLimit`).
pub const PIERCE_LENS_LIMIT: u32 = 10;
/// Chaining prism lens maximum glyph chain count (`chainLensLimit`).
pub const CHAIN_LENS_LIMIT: u32 = 15;

/// Siren shrine source cost per generation (`mermaidManaCost`).
pub const SIREN_MANA_COST: u32 = 1000;
/// Siren shrine channels required to produce loot (`mermaidMaxProgress`).
pub const SIREN_MAX_PROGRESS: u32 = 30;
/// Extra item roll cap bonus from high mood (`mermaidScoreBonus`).
pub const SIREN_UNIQUE_BONUS: u32 = 2;
/// Treasure chance multiplier per shrine mood score (`mermaidTreasureBonus`).
pub const SIREN_TREASURE_MULTIPLIER: f64 = 0.002;

/// Squirrel ritual buff refresh interval in ticks (`squirrelRefreshRate`).
pub const SQUIRREL_REFRESH_RATE_TICKS: u64 = 600;

/// Bangle tick/effect durations (from `DamageEvents.banglesSpecials`).
pub const FIRE_BANGLE_IGNITE_TICKS: u32 = 100;
pub const WATER_BANGLE_FREEZE_TICKS: u32 = 100;
pub const EARTH_BANGLE_SNARE_TICKS: u32 = 60;
pub const ANIMA_BANGLE_WITHER_TICKS: u32 = 60;
pub const ANIMA_BANGLE_HEAL_AMOUNT: f32 = 1.0;
pub const SUMMON_BANGLE_RANGE_XZ: i32 = 30;
pub const SUMMON_BANGLE_RANGE_Y: i32 = 10;
pub const SUMMON_BANGLE_SPEED_TICKS: u32 = 80;
pub const SUMMON_BANGLE_SPEED_AMP: u32 = 1;

/// Damage multipliers (from `DamageEvents.preReductionDamageTweaking` & `postReductionDamageTweaking`).
pub const EARTH_DAMAGE_REDUCTION_FACTOR: f32 = 0.85;
pub const WATER_FOCUS_FREEZE_AMPLIFY_FACTOR: f32 = 1.25;
pub const WATER_FOCUS_FREEZE_THRESHOLD: f32 = 0.75;
pub const AIR_FOCUS_FALL_AMPLIFY_FACTOR: f32 = 1.25;
pub const HELLFIRE_ARMOR_BYPASS_FRACTION: f32 = 0.5;
pub const MANA_SHIELD_MIN_COST_MULTIPLIER: f32 = 0.75;
pub const MANA_SHIELD_BASE_COST_PER_HP: f32 = 20.0;

/// Mirror shield constants (from `ShieldEvents.onBlock`).
pub const MIRROR_SHIELD_MAX_LEVEL: u32 = 3;
pub const MIRROR_SHIELD_CHANCE_PER_LEVEL: f64 = 0.25;
pub const MIRROR_SHIELD_COOLDOWN_PER_LEVEL: u32 = 20;

/// Check whether a Horizon namespace or identifier path is syntactically valid.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Strip the `ars_elemental:` prefix if present, returning the bare path.
pub fn strip_mod_prefix(id: &str) -> &str {
    id.strip_prefix("ars_elemental:").unwrap_or(id)
}

// ---------------------------------------------------------------------------
// Elemental Schools & Foci
// ---------------------------------------------------------------------------

/// The spell schools covered by Ars Elemental.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum School {
    Fire,
    Water,
    Air,
    Earth,
    Anima,
    Manipulation,
    Conjuration,
}

impl School {
    /// Canonical lowercase identifier.
    pub fn as_str(self) -> &'static str {
        match self {
            School::Fire => "fire",
            School::Water => "water",
            School::Air => "air",
            School::Earth => "earth",
            School::Anima => "anima",
            School::Manipulation => "manipulation",
            School::Conjuration => "conjuration",
        }
    }

    /// Parse a school name (accepts `"aqua"` as alias for `Water`, `"necromancy"` for `Anima`).
    pub fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "fire" => Some(School::Fire),
            "water" | "aqua" => Some(School::Water),
            "air" => Some(School::Air),
            "earth" => Some(School::Earth),
            "anima" | "necromancy" => Some(School::Anima),
            "manipulation" => Some(School::Manipulation),
            "conjuration" | "summon" => Some(School::Conjuration),
            _ => None,
        }
    }

    /// Whether this school is one of the four primary elemental schools.
    pub fn is_primary_element(self) -> bool {
        matches!(self, School::Fire | School::Water | School::Air | School::Earth)
    }

    /// The opposing primary element, if any.
    pub fn opposing(self) -> Option<Self> {
        match self {
            School::Fire => Some(School::Water),
            School::Water => Some(School::Fire),
            School::Air => Some(School::Earth),
            School::Earth => Some(School::Air),
            _ => None,
        }
    }
}

/// Focus power tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FocusTier {
    Lesser,
    Greater,
}

impl FocusTier {
    /// Default spell mana discount fraction for this focus tier.
    pub fn discount(self) -> f64 {
        match self {
            FocusTier::Lesser => LESSER_FOCUS_DISCOUNT,
            FocusTier::Greater => GREATER_FOCUS_DISCOUNT,
        }
    }

    /// Amplify multiplier (greater foci double the base amplify buff).
    pub fn amplify_multiplier(self) -> f64 {
        match self {
            FocusTier::Lesser => 1.0,
            FocusTier::Greater => 2.0,
        }
    }

    /// Whether non-matching elemental spells suffer the dampen malus.
    pub fn dampens_other_elements(self) -> bool {
        matches!(self, FocusTier::Lesser)
    }
}

/// Look up `(School, FocusTier)` from an item ID (with or without `ars_elemental:` prefix).
pub fn parse_focus_item(item_id: &str) -> Option<(School, FocusTier)> {
    match strip_mod_prefix(item_id) {
        "fire_focus" => Some((School::Fire, FocusTier::Greater)),
        "water_focus" => Some((School::Water, FocusTier::Greater)),
        "air_focus" => Some((School::Air, FocusTier::Greater)),
        "earth_focus" => Some((School::Earth, FocusTier::Greater)),
        "necrotic_focus" => Some((School::Anima, FocusTier::Greater)),
        "lesser_fire_focus" => Some((School::Fire, FocusTier::Lesser)),
        "lesser_water_focus" => Some((School::Water, FocusTier::Lesser)),
        "lesser_air_focus" => Some((School::Air, FocusTier::Lesser)),
        "lesser_earth_focus" => Some((School::Earth, FocusTier::Lesser)),
        _ => None,
    }
}

/// Compute the discounted spell cost when wearing a matching focus.
pub fn apply_focus_discount(base_cost: u32, focus_school: School, focus_tier: FocusTier, spell_school: School) -> u32 {
    if focus_school != spell_school {
        return base_cost;
    }
    let discounted = (base_cost as f64) * (1.0 - focus_tier.discount().clamp(0.0, 0.99));
    discounted.round().max(0.0) as u32
}

/// Compute the amplify / dampen delta applied to a spell by an equipped focus.
pub fn focus_amplify_delta(focus_school: School, focus_tier: FocusTier, spell_school: School) -> f64 {
    if focus_school == spell_school {
        FOCUS_AMPLIFY_BASE * focus_tier.amplify_multiplier()
    } else if focus_tier.dampens_other_elements()
        && focus_school.is_primary_element()
        && spell_school.is_primary_element()
    {
        FOCUS_DAMPEN_BASE
    } else {
        0.0
    }
}

// ---------------------------------------------------------------------------
// Bangles
// ---------------------------------------------------------------------------

/// Look up the bangle school for an item ID.
pub fn parse_bangle_item(item_id: &str) -> Option<School> {
    match strip_mod_prefix(item_id) {
        "fire_bangle" => Some(School::Fire),
        "water_bangle" => Some(School::Water),
        "air_bangle" => Some(School::Air),
        "earth_bangle" => Some(School::Earth),
        "summon_bangle" => Some(School::Conjuration),
        "anima_bangle" => Some(School::Anima),
        _ => None,
    }
}

/// Action descriptor produced when a player wearing a bangle lands a hit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BangleOnHit {
    Ignite { ticks: u32 },
    Freeze { ticks: u32 },
    Snare { ticks: u32 },
    AnimaDrain { wither_ticks: u32, apply_wither: bool, heal_amount: f32 },
    RallySummons { range_xz: i32, range_y: i32, speed_ticks: u32, speed_amp: u32 },
    WindGust,
}

/// Compute the bangle effect triggered on hitting a target.
pub fn bangle_on_hit(school: School, roll_bool: bool) -> BangleOnHit {
    match school {
        School::Fire => BangleOnHit::Ignite { ticks: FIRE_BANGLE_IGNITE_TICKS },
        School::Water => BangleOnHit::Freeze { ticks: WATER_BANGLE_FREEZE_TICKS },
        School::Earth => BangleOnHit::Snare { ticks: EARTH_BANGLE_SNARE_TICKS },
        School::Anima => BangleOnHit::AnimaDrain {
            wither_ticks: ANIMA_BANGLE_WITHER_TICKS,
            apply_wither: roll_bool,
            heal_amount: ANIMA_BANGLE_HEAL_AMOUNT,
        },
        School::Conjuration => BangleOnHit::RallySummons {
            range_xz: SUMMON_BANGLE_RANGE_XZ,
            range_y: SUMMON_BANGLE_RANGE_Y,
            speed_ticks: SUMMON_BANGLE_SPEED_TICKS,
            speed_amp: SUMMON_BANGLE_SPEED_AMP,
        },
        School::Air | School::Manipulation => BangleOnHit::WindGust,
    }
}

/// Whether the given damage type is negated while wearing an Earth Bangle.
pub fn earth_bangle_blocks_damage(damage_type: &str) -> bool {
    matches!(
        damage_type,
        "minecraft:cactus"
            | "cactus"
            | "minecraft:sweet_berry_bush"
            | "sweet_berry_bush"
            | "ars_nouveau:source_berry_bush"
    )
}

// ---------------------------------------------------------------------------
// Elemental Armor
// ---------------------------------------------------------------------------

/// Elemental armor weight tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArmorTier {
    Light,
    Medium,
    Heavy,
}

/// Armor slot category.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArmorSlot {
    Head,
    Chest,
    Legs,
    Feet,
}

/// Parse an elemental armor item ID into `(School, ArmorTier, ArmorSlot)`.
pub fn parse_armor_item(item_id: &str) -> Option<(School, ArmorTier, ArmorSlot)> {
    let bare = strip_mod_prefix(item_id);
    let (prefix, rest) = if let Some(r) = bare.strip_prefix("fire_") {
        (School::Fire, r)
    } else if let Some(r) = bare.strip_prefix("aqua_") {
        (School::Water, r)
    } else if let Some(r) = bare.strip_prefix("earth_") {
        (School::Earth, r)
    } else if let Some(r) = bare.strip_prefix("air_") {
        (School::Air, r)
    } else {
        return None;
    };

    let (tier, slot) = match rest {
        "hat" => (ArmorTier::Light, ArmorSlot::Head),
        "robes" => (ArmorTier::Light, ArmorSlot::Chest),
        "pants" => (ArmorTier::Light, ArmorSlot::Legs),
        "shoes" => (ArmorTier::Light, ArmorSlot::Feet),
        "hood" => (ArmorTier::Medium, ArmorSlot::Head),
        "tunic" => (ArmorTier::Medium, ArmorSlot::Chest),
        "leggings" => (ArmorTier::Medium, ArmorSlot::Legs),
        "boots" => (ArmorTier::Medium, ArmorSlot::Feet),
        "helmet" => (ArmorTier::Heavy, ArmorSlot::Head),
        "chestplate" => (ArmorTier::Heavy, ArmorSlot::Chest),
        "leggings_heavy" => (ArmorTier::Heavy, ArmorSlot::Legs),
        "boots_heavy" => (ArmorTier::Heavy, ArmorSlot::Feet),
        _ => return None,
    };

    Some((prefix, tier, slot))
}

/// Compute `(max_mana, mana_regen_per_sec)` for a player wearing `piece_count` elemental armor pieces.
pub fn compute_mana_stats(piece_count: u32) -> (f64, f64) {
    let count = piece_count.min(4) as f64;
    (
        BASE_MAX_MANA + count * ARMOR_MAX_MANA_PER_PIECE,
        BASE_MANA_REGEN + count * ARMOR_MANA_REGEN_PER_PIECE,
    )
}

/// Full-set passive bonus summary for wearing 4 matching pieces of an element.
pub fn has_full_set(pieces: &[School], school: School) -> bool {
    pieces.iter().filter(|&&s| s == school).count() >= 4
}

// ---------------------------------------------------------------------------
// Per-player Mana Pool (clean-room standalone state)
// ---------------------------------------------------------------------------

/// Clean-room mana pool for Bubble Shield, Mirror Shield, and armor bonuses.
#[derive(Clone, Debug, PartialEq)]
pub struct ManaPool {
    pub current: f64,
    pub max: f64,
    pub regen_per_sec: f64,
}

impl Default for ManaPool {
    fn default() -> Self {
        Self { current: BASE_MAX_MANA, max: BASE_MAX_MANA, regen_per_sec: BASE_MANA_REGEN }
    }
}

impl ManaPool {
    /// Update max/regen based on equipped elemental armor pieces, clamping current mana.
    pub fn refresh_for_armor(&mut self, piece_count: u32) {
        let (max, regen) = compute_mana_stats(piece_count);
        self.max = max;
        self.regen_per_sec = regen;
        if self.current > self.max {
            self.current = self.max;
        }
    }

    /// Regenerate mana for one second (20 ticks).
    pub fn regen_one_second(&mut self) {
        self.current = (self.current + self.regen_per_sec).min(self.max);
    }

    /// Add mana (clamped to `[0, max]`).
    pub fn add(&mut self, amount: f64) {
        if amount.is_finite() {
            self.current = (self.current + amount).clamp(0.0, self.max);
        }
    }

    /// Consume up to `amount` mana; returns how much was actually consumed.
    pub fn consume(&mut self, amount: f64) -> f64 {
        if !amount.is_finite() || amount <= 0.0 {
            return 0.0;
        }
        let spent = self.current.min(amount);
        self.current -= spent;
        spent
    }
}

// ---------------------------------------------------------------------------
// Damage Pipeline
// ---------------------------------------------------------------------------

/// Whether a damage type ID counts as fire damage.
pub fn is_fire_damage(damage_type: &str) -> bool {
    matches!(
        damage_type,
        "minecraft:in_fire"
            | "minecraft:on_fire"
            | "minecraft:lava"
            | "minecraft:hot_floor"
            | "minecraft:fireball"
            | "minecraft:unattributed_fireball"
            | "ars_elemental:hellfire"
    )
}

/// Whether a damage type ID counts as freezing damage.
pub fn is_freezing_damage(damage_type: &str) -> bool {
    matches!(damage_type, "minecraft:freeze")
}

/// Whether a damage type ID counts as fall damage.
pub fn is_fall_damage(damage_type: &str) -> bool {
    matches!(damage_type, "minecraft:fall" | "minecraft:stalagmite")
}

/// Whether a damage type ID counts as earth-school damage.
pub fn is_earth_damage(damage_type: &str) -> bool {
    matches!(
        damage_type,
        "minecraft:falling_block"
            | "minecraft:falling_stalactite"
            | "minecraft:stalagmite"
            | "minecraft:cactus"
            | "minecraft:in_wall"
    )
}

/// Whether a damage type ID counts as magic damage.
pub fn is_magic_damage(damage_type: &str) -> bool {
    matches!(
        damage_type,
        "minecraft:magic"
            | "minecraft:indirect_magic"
            | "minecraft:dragon_breath"
            | "minecraft:sonic_boom"
            | "minecraft:wither"
            | "ars_elemental:hellfire"
            | "ars_elemental:poison"
            | "ars_elemental:spark"
            | "ars_elemental:water_jet"
            | "ars_elemental:cavitation"
    )
}

/// Inputs for `compute_incoming_damage`.
#[derive(Clone, Debug, Default)]
pub struct IncomingDamageCtx {
    pub damage_type: String,
    pub amount: f32,
    pub victim_has_earth_focus: bool,
    pub victim_has_earth_bangle: bool,
    pub attacker_has_water_focus: bool,
    pub attacker_has_air_focus: bool,
    pub victim_frozen_fraction: f32,
    pub victim_has_levitation: bool,
    pub victim_has_hellfire: bool,
    pub victim_has_fire_resistance: bool,
}

/// Result of `compute_incoming_damage`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IncomingDamageResult {
    pub new_amount: f32,
    pub canceled: bool,
    pub bypass_fire_resistance: bool,
}

/// Pure pre-reduction incoming damage calculation matching `DamageEvents.preReductionDamageTweaking`.
pub fn compute_incoming_damage(ctx: &IncomingDamageCtx) -> IncomingDamageResult {
    if ctx.victim_has_earth_bangle && earth_bangle_blocks_damage(&ctx.damage_type) {
        return IncomingDamageResult {
            new_amount: 0.0,
            canceled: true,
            bypass_fire_resistance: false,
        };
    }

    let mut amount = ctx.amount.max(0.0);
    let bypass_fire_resistance =
        ctx.victim_has_hellfire && ctx.victim_has_fire_resistance && is_fire_damage(&ctx.damage_type);

    if ctx.victim_has_earth_focus && is_earth_damage(&ctx.damage_type) {
        amount *= EARTH_DAMAGE_REDUCTION_FACTOR;
    }
    if ctx.attacker_has_water_focus
        && is_freezing_damage(&ctx.damage_type)
        && ctx.victim_frozen_fraction >= WATER_FOCUS_FREEZE_THRESHOLD
    {
        amount *= WATER_FOCUS_FREEZE_AMPLIFY_FACTOR;
    }
    if ctx.attacker_has_air_focus && ctx.victim_has_levitation && is_fall_damage(&ctx.damage_type) {
        amount *= AIR_FOCUS_FALL_AMPLIFY_FACTOR;
    }

    IncomingDamageResult { new_amount: amount, canceled: false, bypass_fire_resistance }
}

/// Post-reduction damage tweak for `hellfire` (restores 50% of armor reduction).
pub fn apply_hellfire_armor_bypass(new_damage: f32, armor_reduction: f32, is_magic_or_fire: bool) -> f32 {
    if is_magic_or_fire && armor_reduction > 0.0 {
        new_damage + armor_reduction * HELLFIRE_ARMOR_BYPASS_FRACTION
    } else {
        new_damage
    }
}

/// Outcome of Bubble Shield (`mana_shield`) damage absorption.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ManaShieldResult {
    pub remaining_damage: f32,
    pub mana_spent: f64,
    pub absorbed_damage: f32,
    pub shield_depleted: bool,
}

/// Absorb incoming post-reduction damage using the target's mana pool (`DamageEvents.postReductionDamageTweaking`).
pub fn apply_mana_shield(
    incoming_damage: f32,
    amplifier: u32,
    discount_fraction: f32,
    pool: &mut ManaPool,
) -> ManaShieldResult {
    if incoming_damage <= 0.0 || !incoming_damage.is_finite() {
        return ManaShieldResult {
            remaining_damage: 0.0,
            mana_spent: 0.0,
            absorbed_damage: 0.0,
            shield_depleted: false,
        };
    }
    let cost_multiplier = (1.0 - discount_fraction).max(MANA_SHIELD_MIN_COST_MULTIPLIER);
    let cost_per_hp = (MANA_SHIELD_BASE_COST_PER_HP * cost_multiplier) as f64;
    let level_cap_hp = (amplifier.saturating_add(1) as f64) * 5.0;
    let max_affordable_hp = if cost_per_hp > 0.0 { pool.current / cost_per_hp } else { 0.0 };
    let absorbed = (incoming_damage as f64).min(max_affordable_hp).min(level_cap_hp);
    let mana_spent = pool.consume(absorbed * cost_per_hp);
    let remaining = ((incoming_damage as f64) - absorbed).max(0.0) as f32;
    let depleted = pool.current <= 0.001;
    ManaShieldResult {
        remaining_damage: remaining,
        mana_spent,
        absorbed_damage: absorbed as f32,
        shield_depleted: depleted,
    }
}

// ---------------------------------------------------------------------------
// Mirror Shield Reflection
// ---------------------------------------------------------------------------

/// Result of a successful Mirror Shield reflection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MirrorReflection {
    pub mana_cost: f32,
    pub cooldown_ticks: u32,
    pub chance: f64,
    pub ignores_homing_owner: bool,
}

/// Compute Mirror Shield reflection parameters without rolling RNG.
pub fn mirror_shield_stats(level: u32, resolve_cost: f32) -> Option<MirrorReflection> {
    if level == 0 {
        return None;
    }
    let clamped = level.min(MIRROR_SHIELD_MAX_LEVEL);
    let chance = (clamped as f64 * MIRROR_SHIELD_CHANCE_PER_LEVEL).clamp(0.0, 1.0);
    let mana_cost = (resolve_cost.max(0.0)) / ((clamped * 2) as f32);
    let cooldown_ticks = MIRROR_SHIELD_COOLDOWN_PER_LEVEL * clamped;
    Some(MirrorReflection {
        mana_cost,
        cooldown_ticks,
        chance,
        ignores_homing_owner: level > MIRROR_SHIELD_MAX_LEVEL,
    })
}

/// Roll a Mirror Shield reflection against `roll` in `[0.0, 1.0)`.
pub fn try_mirror_reflect(level: u32, resolve_cost: f32, roll: f64) -> Option<MirrorReflection> {
    let stats = mirror_shield_stats(level, resolve_cost)?;
    if roll <= stats.chance { Some(stats) } else { None }
}

// ---------------------------------------------------------------------------
// Vorpal / Head Cut chance
// ---------------------------------------------------------------------------

/// Compute whether a head cut drop triggers across deterministic rolls in `[0, 100)`.
///
/// Mirrors `DamageEvents.vorpalCut`: loops `i` from `-1` while `i < min(3, luck)`.
pub fn head_cut_triggers(chance_pct: u32, luck_level: i32, rolls: &[u32]) -> bool {
    let max_luck = luck_level.min(3);
    let attempts = (max_luck - (-1)).max(0) as usize;
    rolls.iter().take(attempts).any(|&r| r <= chance_pct)
}

// ---------------------------------------------------------------------------
// Spell Prism Lenses
// ---------------------------------------------------------------------------

/// All Ars Elemental spell prism lenses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PrismLens {
    Homing,
    Arc,
    Acceleration,
    Deceleration,
    Piercing,
    Chaining,
    Rainbow,
}

impl PrismLens {
    pub fn parse(name: &str) -> Option<Self> {
        match strip_mod_prefix(name).trim().to_ascii_lowercase().as_str() {
            "homing" | "homing_prism_lens" => Some(PrismLens::Homing),
            "arc" | "arc_prism_lens" => Some(PrismLens::Arc),
            "acceleration" | "acceleration_prism_lens" => Some(PrismLens::Acceleration),
            "deceleration" | "deceleration_prism_lens" => Some(PrismLens::Deceleration),
            "piercing" | "piercing_prism_lens" => Some(PrismLens::Piercing),
            "chaining" | "chaining_prism_lens" => Some(PrismLens::Chaining),
            "rainbow" | "rainbow_prism_lens" => Some(PrismLens::Rainbow),
            _ => None,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            PrismLens::Homing => "homing_prism_lens",
            PrismLens::Arc => "arc_prism_lens",
            PrismLens::Acceleration => "acceleration_prism_lens",
            PrismLens::Deceleration => "deceleration_prism_lens",
            PrismLens::Piercing => "piercing_prism_lens",
            PrismLens::Chaining => "chaining_prism_lens",
            PrismLens::Rainbow => "rainbow_prism_lens",
        }
    }

    /// Velocity multiplier applied when a spell passes through this lens.
    pub fn velocity_multiplier(self) -> f64 {
        match self {
            PrismLens::Acceleration => 1.5,
            PrismLens::Deceleration => 0.5,
            _ => 1.0,
        }
    }

    /// Apply configured lens cap (pierce or chain limit) if applicable.
    pub fn clamp_stacks(self, current: u32, add: u32) -> u32 {
        match self {
            PrismLens::Piercing => current.saturating_add(add).min(PIERCE_LENS_LIMIT),
            PrismLens::Chaining => current.saturating_add(add).min(CHAIN_LENS_LIMIT),
            _ => current.saturating_add(add),
        }
    }
}

// ---------------------------------------------------------------------------
// Siren Shrine State Machine
// ---------------------------------------------------------------------------

/// Clean-room simulation of a Mermaid/Siren shrine generation cycle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SirenShrine {
    pub progress: u32,
    pub mood_score: u32,
    pub source_buffer: u32,
}

impl SirenShrine {
    pub fn new(mood_score: u32) -> Self {
        Self { progress: 0, mood_score, source_buffer: 0 }
    }

    /// Treasure chance fraction in `[0.0, 1.0]` for the given mood score.
    pub fn treasure_chance(mood_score: u32) -> f64 {
        ((mood_score as f64) * SIREN_TREASURE_MULTIPLIER).clamp(0.0, 1.0)
    }

    /// Number of extra rolls granted for the current mood score.
    pub fn extra_rolls(mood_score: u32) -> u32 {
        (mood_score / 10).min(SIREN_UNIQUE_BONUS)
    }

    /// Advance one channel step. Returns `true` when loot should be produced.
    pub fn channel_step(&mut self) -> bool {
        if self.source_buffer < SIREN_MANA_COST {
            return false;
        }
        self.progress = self.progress.saturating_add(1);
        if self.progress >= SIREN_MAX_PROGRESS {
            self.progress = 0;
            self.source_buffer -= SIREN_MANA_COST;
            true
        } else {
            false
        }
    }
}

// ---------------------------------------------------------------------------
// Soulbound Tracking
// ---------------------------------------------------------------------------

/// Pure tracker for soulbound item preservation across death/respawn.
#[derive(Clone, Debug, Default)]
pub struct SoulboundLedger {
    saved: HashMap<u128, Vec<String>>,
}

impl SoulboundLedger {
    pub fn save_for_player(&mut self, player: u128, item_ids: Vec<String>) {
        if !item_ids.is_empty() {
            self.saved.insert(player, item_ids);
        }
    }

    pub fn take_for_player(&mut self, player: u128) -> Vec<String> {
        self.saved.remove(&player).unwrap_or_default()
    }

    pub fn pending_count(&self, player: u128) -> usize {
        self.saved.get(&player).map_or(0, Vec::len)
    }
}

// ---------------------------------------------------------------------------
// Mob Effects Catalog (all 15 from ModPotions)
// ---------------------------------------------------------------------------

/// Descriptor for one Ars Elemental mob effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EffectDescriptor {
    pub id: &'static str,
    pub category: &'static str,
    pub color: u32,
}

/// Complete catalog of all 15 Ars Elemental mob effects.
pub const MOB_EFFECTS: &[EffectDescriptor] = &[
    EffectDescriptor { id: "ars_elemental:hellfire", category: "neutral", color: 0xE49B3A },
    EffectDescriptor { id: "ars_elemental:frozen", category: "harmful", color: 0x73D2FF },
    EffectDescriptor { id: "ars_elemental:watery_grave", category: "harmful", color: 0x00B8FF },
    EffectDescriptor { id: "ars_elemental:mana_shield", category: "beneficial", color: 0x00B8FF },
    EffectDescriptor { id: "ars_elemental:enthralled", category: "neutral", color: 0xFF70A6 },
    EffectDescriptor { id: "ars_elemental:life_link", category: "neutral", color: 0x52D681 },
    EffectDescriptor { id: "ars_elemental:hymn_of_order", category: "harmful", color: 0xD9D9D9 },
    EffectDescriptor { id: "ars_elemental:enderference", category: "harmful", color: 0x7B4EBF },
    EffectDescriptor { id: "ars_elemental:static_charged", category: "harmful", color: 0xFFF275 },
    EffectDescriptor { id: "ars_elemental:repel", category: "neutral", color: 0xB8F2E6 },
    EffectDescriptor { id: "ars_elemental:venom", category: "harmful", color: 0x5B8C2A },
    EffectDescriptor { id: "ars_elemental:slip_feet", category: "neutral", color: 0x90E0EF },
    EffectDescriptor { id: "ars_elemental:mist", category: "neutral", color: 0xCFD8DC },
    EffectDescriptor { id: "ars_elemental:rust", category: "harmful", color: 0xB7410E },
    EffectDescriptor { id: "ars_elemental:shock", category: "harmful", color: 0xFFE66D },
];

/// All 8 ritual tablet IDs in Ars Elemental.
pub const RITUALS: &[&str] = &[
    "ars_elemental:ritual_archwood_forest",
    "ars_elemental:ritual_archwood_forestation",
    "ars_elemental:ritual_attraction",
    "ars_elemental:ritual_detection",
    "ars_elemental:ritual_pollination",
    "ars_elemental:ritual_repulsion",
    "ars_elemental:ritual_squirrels",
    "ars_elemental:ritual_tesla_coil",
];

// ---------------------------------------------------------------------------
// Command Parser (headless-safe)
// ---------------------------------------------------------------------------

/// Parsed `/ars_elemental` command.
#[derive(Clone, Debug, PartialEq)]
pub enum CommandAction {
    Status,
    ManaShow,
    ManaAdd(f64),
    FocusInfo { school: School, tier: FocusTier },
    ShieldInfo { level: u32, resolve_cost: f32 },
    SirenInfo { score: u32 },
    LensInfo { lens: PrismLens },
    EffectsList,
    Invalid(String),
}

/// Parse arguments after `/ars_elemental`.
pub fn parse_command(sub: &str, args: &[&str]) -> CommandAction {
    match sub {
        "status" => CommandAction::Status,
        "effects" => CommandAction::EffectsList,
        "mana" => match args {
            [] => CommandAction::ManaShow,
            ["add", val] => match val.parse::<f64>() {
                Ok(n) if n.is_finite() => CommandAction::ManaAdd(n),
                _ => CommandAction::Invalid(format!("Invalid mana amount: {val}")),
            },
            _ => CommandAction::Invalid("Usage: /ars_elemental mana [add <amount>]".into()),
        },
        "focus" => match args {
            [school_s] => match School::parse(school_s) {
                Some(school) => CommandAction::FocusInfo { school, tier: FocusTier::Greater },
                None => CommandAction::Invalid(format!("Unknown school: {school_s}")),
            },
            [school_s, tier_s] => {
                let Some(school) = School::parse(school_s) else {
                    return CommandAction::Invalid(format!("Unknown school: {school_s}"));
                };
                let tier = match tier_s.to_ascii_lowercase().as_str() {
                    "lesser" => FocusTier::Lesser,
                    "greater" | "major" => FocusTier::Greater,
                    _ => return CommandAction::Invalid(format!("Unknown tier: {tier_s} (use lesser|greater)")),
                };
                CommandAction::FocusInfo { school, tier }
            }
            _ => CommandAction::Invalid("Usage: /ars_elemental focus <school> [lesser|greater]".into()),
        },
        "shield" => match args {
            [lvl_s, cost_s] => {
                let (Ok(level), Ok(resolve_cost)) = (lvl_s.parse::<u32>(), cost_s.parse::<f32>()) else {
                    return CommandAction::Invalid("Usage: /ars_elemental shield <level> <resolve_cost>".into());
                };
                CommandAction::ShieldInfo { level, resolve_cost }
            }
            _ => CommandAction::Invalid("Usage: /ars_elemental shield <level> <resolve_cost>".into()),
        },
        "siren" => match args {
            [score_s] => match score_s.parse::<u32>() {
                Ok(score) => CommandAction::SirenInfo { score },
                Err(_) => CommandAction::Invalid(format!("Invalid siren score: {score_s}")),
            },
            _ => CommandAction::Invalid("Usage: /ars_elemental siren <score>".into()),
        },
        "lens" => match args {
            [name] => match PrismLens::parse(name) {
                Some(lens) => CommandAction::LensInfo { lens },
                None => CommandAction::Invalid(format!("Unknown lens: {name}")),
            },
            _ => CommandAction::Invalid("Usage: /ars_elemental lens <name>".into()),
        },
        other => CommandAction::Invalid(format!("Unknown subcommand: {other}")),
    }
}
