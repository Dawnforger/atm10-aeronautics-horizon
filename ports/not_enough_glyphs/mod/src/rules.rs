//! Pure domain rules for Not Enough Glyphs (`not_enough_glyphs`).
//!
//! Zero Horizon types live here so every formula, catalog entry, filter predicate,
//! chaining BFS, resize calculation, stuffed crush multiplier, contingency state
//! machine, focus thread modifier, and Spell Binder rule is unit-tested standalone
//! in `tests/logic/`.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "not_enough_glyphs";

/// Number of storage slots in a Spell Binder container (upstream: `25`).
pub const BINDER_TOTAL_SLOTS: usize = 25;

/// Number of directly selectable spell slots in a Spell Binder (upstream: `10`).
pub const BINDER_ACTIVE_SLOTS: usize = 10;

/// Exact upstream `EffectChaining` defaults.
pub const CHAIN_BASE_MAX_BLOCKS: usize = 16;
pub const CHAIN_BONUS_BLOCKS: usize = 16;
pub const CHAIN_BASE_BLOCK_DISTANCE: f64 = 1.75;
pub const CHAIN_BONUS_BLOCK_DISTANCE: f64 = 1.0;
pub const CHAIN_BASE_MAX_ENTITIES: usize = 8;
pub const CHAIN_BONUS_ENTITIES: usize = 16;
pub const CHAIN_BASE_ENTITY_DISTANCE: f64 = 8.0;
pub const CHAIN_BONUS_ENTITY_DISTANCE: f64 = 4.0;

/// Exact upstream `MethodRay` defaults.
pub const RAY_BASE_RANGE: f64 = 16.0;
pub const RAY_BONUS_RANGE_PER_AUGMENT: f64 = 16.0;

/// Exact upstream `EffectFeed` defaults.
pub const FEED_FOODXPLOSION_CHANCE: f64 = 0.1;
pub const FEED_STUFFED_CRUSH_MULTIPLIER: f64 = 0.25;

/// Exact upstream `EffectFlatten` constants (`onResolveEntity`).
pub const FLATTEN_UNBREAKABLE_HARDNESS: f32 = 50.0;
pub const FLATTEN_HARDNESS_SCALE: f32 = 4.0;
pub const FLATTEN_SOFTCAP: f32 = 10.0;
pub const FLATTEN_SOFTCAP_DIVISOR: f32 = 4.0;
pub const FLATTEN_DAMAGE_FACTOR: f32 = 0.165;
pub const FLATTEN_BASE_MULTIPLIER: f64 = 3.5;
pub const FLATTEN_MIN_DAMAGE: f32 = 0.5;
pub const FLATTEN_MAX_DAMAGE: f32 = 500.0;

/// Exact upstream `FilterLight` / `FilterDark` base light threshold.
pub const LIGHT_FILTER_BASE_THRESHOLD: f64 = 8.0;

/// Exact upstream `FallContingency` / `HeroicsContingency` thresholds.
pub const CONTINGENCY_FALL_BASE_BLOCKS: f32 = 5.0;
pub const CONTINGENCY_HEALTH_BASE_FRACTION: f32 = 0.2;
pub const CONTINGENCY_HEALTH_AMP_STEP: f32 = 0.1;

/// Exact upstream `EffectMomentum` defaults (disabled by default in upstream).
pub const MOMENTUM_AMP: f64 = 1.5;
pub const MOMENTUM_PER_SPELL_LIMIT: u32 = 10;

/// Exact upstream `EffectResize` defaults (ticks).
pub const RESIZE_BASE_DURATION_TICKS: u32 = 1200;
pub const RESIZE_EXTEND_TIME_TICKS: u32 = 2400;
pub const RESIZE_DURATION_DOWN_TICKS: u32 = 400;
pub const RESIZE_GROW_SCALE_PER_LEVEL: f64 = 0.5;
pub const RESIZE_SHRINK_SCALE_PER_LEVEL: f64 = -0.2;
pub const STUFFED_SCALE_PER_LEVEL: f64 = 0.025;

/// Exact upstream `ExpireContingency` defaults (seconds).
pub const CONTINGENCY_EXPIRE_BASE_SECONDS: u32 = 60;
pub const CONTINGENCY_EXPIRE_EXTEND_SECONDS: u32 = 30;
pub const CONTINGENCY_EXPIRE_MAX_SECONDS: u32 = 200;

/// Exact upstream `RandomPerk` (`thread_wild_magic`) trigger chance.
pub const WILD_MAGIC_CHANCE: f32 = 0.35;

/// All 16 vanilla dye names supported by the Spell Binder.
pub const BINDER_DYES: &[&str] = &[
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
];

/// Validate a Horizon identifier (`[a-z0-9_\-.:]+`).
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Strip `not_enough_glyphs:` prefix if present.
pub fn bare_id(id: &str) -> &str {
    id.strip_prefix("not_enough_glyphs:").unwrap_or(id)
}

/// Format a full `not_enough_glyphs:<name>` id.
pub fn full_id(name: &str) -> String {
    format!("{MOD_ID}:{}", bare_id(name))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GlyphKind {
    Form,
    Effect,
    Propagator,
    Filter,
    Contingency,
}

impl GlyphKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Form => "form",
            Self::Effect => "effect",
            Self::Propagator => "propagator",
            Self::Filter => "filter",
            Self::Contingency => "contingency",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpellTier {
    One = 1,
    Two = 2,
    Three = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpellSchool {
    Abjuration,
    Conjuration,
    ElementalAir,
    ElementalEarth,
    ElementalFire,
    ElementalWater,
    Manipulation,
    None,
}

impl SpellSchool {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Abjuration => "abjuration",
            Self::Conjuration => "conjuration",
            Self::ElementalAir => "elemental_air",
            Self::ElementalEarth => "elemental_earth",
            Self::ElementalFire => "elemental_fire",
            Self::ElementalWater => "elemental_water",
            Self::Manipulation => "manipulation",
            Self::None => "none",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlyphSpec {
    pub id: &'static str,
    pub display_name: &'static str,
    pub kind: GlyphKind,
    pub tier: SpellTier,
    pub mana_cost: u32,
    pub school: SpellSchool,
    pub enabled_by_default: bool,
    pub description: &'static str,
}

/// Complete catalog of all 45 glyphs registered in upstream `ArsNouveauRegistry`.
pub const GLYPHS: &[GlyphSpec] = &[
    // --- Effects (8) ---
    GlyphSpec {
        id: "glyph_plow",
        display_name: "Plow",
        kind: GlyphKind::Effect,
        tier: SpellTier::One,
        mana_cost: 0,
        school: SpellSchool::ElementalEarth,
        enabled_by_default: true,
        description: "Tills dirt and grass blocks as if using a hoe.",
    },
    GlyphSpec {
        id: "glyph_momentum",
        display_name: "Momentum",
        kind: GlyphKind::Effect,
        tier: SpellTier::Three,
        mana_cost: 100,
        school: SpellSchool::ElementalAir,
        enabled_by_default: false, // Disabled in upstream EffectMomentum.isEnabled()
        description: "Applies directional momentum impulse (disabled by default upstream).",
    },
    GlyphSpec {
        id: "glyph_ride",
        display_name: "Ride",
        kind: GlyphKind::Effect,
        tier: SpellTier::One,
        mana_cost: 20,
        school: SpellSchool::Manipulation,
        enabled_by_default: true,
        description: "Mounts the caster onto the targeted entity unless blacklisted.",
    },
    GlyphSpec {
        id: "glyph_feed",
        display_name: "Feed",
        kind: GlyphKind::Effect,
        tier: SpellTier::Two,
        mana_cost: 30,
        school: SpellSchool::Conjuration,
        enabled_by_default: true,
        description: "Feeds the target and applies Stuffed (+0.025 scale/level, +25% crush damage/level).",
    },
    GlyphSpec {
        id: "glyph_chaining",
        display_name: "Chaining",
        kind: GlyphKind::Effect,
        tier: SpellTier::Two,
        mana_cost: 300,
        school: SpellSchool::Manipulation,
        enabled_by_default: true,
        description: "Chains the remainder of the spell across grouped blocks or living entities.",
    },
    GlyphSpec {
        id: "glyph_flatten",
        display_name: "Flatten",
        kind: GlyphKind::Effect,
        tier: SpellTier::Two,
        mana_cost: 30,
        school: SpellSchool::ElementalEarth,
        enabled_by_default: true,
        description: "Flattens entities against the block below using block hardness, or shovels blocks.",
    },
    GlyphSpec {
        id: "glyph_resize",
        display_name: "Resize",
        kind: GlyphKind::Effect,
        tier: SpellTier::Two,
        mana_cost: 100,
        school: SpellSchool::Manipulation,
        enabled_by_default: true,
        description: "Resizes target entity: Amplify grows (+0.5 scale/lvl), Dampen shrinks (-0.2/lvl), unaugmented resets.",
    },
    GlyphSpec {
        id: "glyph_reverse_direction",
        display_name: "Redirect Placement",
        kind: GlyphKind::Effect,
        tier: SpellTier::One,
        mana_cost: 0,
        school: SpellSchool::Manipulation,
        enabled_by_default: true,
        description: "Reverses or rotates the hit face direction for subsequent placement spells.",
    },
    // --- Forms / Methods (6) ---
    GlyphSpec {
        id: "glyph_trail",
        display_name: "Trail",
        kind: GlyphKind::Form,
        tier: SpellTier::Three,
        mana_cost: 200,
        school: SpellSchool::ElementalAir,
        enabled_by_default: true,
        description: "Fires a trailing projectile leaving spell resolutions along its path (max 60s lifespan).",
    },
    GlyphSpec {
        id: "glyph_ray",
        display_name: "Ray",
        kind: GlyphKind::Form,
        tier: SpellTier::One,
        mana_cost: 15,
        school: SpellSchool::None,
        enabled_by_default: true,
        description: "Instantaneous hitscan ray (16 + 16*AOE block range). Sensitive 1 hits plants, 2 hits fluids.",
    },
    GlyphSpec {
        id: "glyph_missile",
        display_name: "Missile",
        kind: GlyphKind::Form,
        tier: SpellTier::Two,
        mana_cost: 20,
        school: SpellSchool::ElementalAir,
        enabled_by_default: true,
        description: "Launches a missile projectile that detonates on impact or after max lifespan (60s).",
    },
    GlyphSpec {
        id: "glyph_overhead",
        display_name: "Overhead",
        kind: GlyphKind::Form,
        tier: SpellTier::One,
        mana_cost: 5,
        school: SpellSchool::None,
        enabled_by_default: true,
        description: "Casts the spell directly above the caster's head.",
    },
    GlyphSpec {
        id: "glyph_arc_projectile",
        display_name: "Arc Projectile",
        kind: GlyphKind::Form,
        tier: SpellTier::Two,
        mana_cost: 10,
        school: SpellSchool::ElementalEarth,
        enabled_by_default: true,
        description: "Gravity-affected projectile that bounces once per Pierce augment.",
    },
    GlyphSpec {
        id: "glyph_homing_projectile",
        display_name: "Homing Projectile",
        kind: GlyphKind::Form,
        tier: SpellTier::Three,
        mana_cost: 75,
        school: SpellSchool::ElementalAir,
        enabled_by_default: true,
        description: "Seeks the nearest valid entity; targets players only when augmented with Sensitive.",
    },
    // --- Propagators (8) ---
    GlyphSpec {
        id: "glyph_propagate_plane",
        display_name: "Propagate Plane",
        kind: GlyphKind::Propagator,
        tier: SpellTier::Two,
        mana_cost: 200,
        school: SpellSchool::Manipulation,
        enabled_by_default: true,
        description: "Propagates the remainder of the spell across a planar grid.",
    },
    GlyphSpec {
        id: "glyph_propagate_underfoot",
        display_name: "Propagate Underfoot",
        kind: GlyphKind::Propagator,
        tier: SpellTier::Two,
        mana_cost: 100,
        school: SpellSchool::Manipulation,
        enabled_by_default: true,
        description: "Propagates the remainder of the spell to the block directly beneath the target.",
    },
    GlyphSpec {
        id: "glyph_propagate_projectile",
        display_name: "Propagate Projectile",
        kind: GlyphKind::Propagator,
        tier: SpellTier::Two,
        mana_cost: 100,
        school: SpellSchool::Manipulation,
        enabled_by_default: true,
        description: "Converts the remainder of the spell into a projectile from the impact point.",
    },
    GlyphSpec {
        id: "glyph_propagate_self",
        display_name: "Propagate Self",
        kind: GlyphKind::Propagator,
        tier: SpellTier::Two,
        mana_cost: 100,
        school: SpellSchool::Manipulation,
        enabled_by_default: true,
        description: "Propagates the remainder of the spell back onto the caster.",
    },
    GlyphSpec {
        id: "glyph_propagate_missile",
        display_name: "Propagate Missile",
        kind: GlyphKind::Propagator,
        tier: SpellTier::Two,
        mana_cost: 200,
        school: SpellSchool::Manipulation,
        enabled_by_default: true,
        description: "Converts the remainder of the spell into a missile launched from the impact point.",
    },
    GlyphSpec {
        id: "glyph_propagate_overhead",
        display_name: "Propagate Overhead",
        kind: GlyphKind::Propagator,
        tier: SpellTier::Two,
        mana_cost: 100,
        school: SpellSchool::Manipulation,
        enabled_by_default: true,
        description: "Propagates the remainder of the spell above the caster.",
    },
    GlyphSpec {
        id: "glyph_propagator_arc",
        display_name: "Propagate Arc",
        kind: GlyphKind::Propagator,
        tier: SpellTier::Two,
        mana_cost: 150,
        school: SpellSchool::Manipulation,
        enabled_by_default: true,
        description: "Converts the remainder of the spell into an Arc Projectile.",
    },
    GlyphSpec {
        id: "glyph_propagator_homing",
        display_name: "Propagate Homing",
        kind: GlyphKind::Propagator,
        tier: SpellTier::Three,
        mana_cost: 400,
        school: SpellSchool::Manipulation,
        enabled_by_default: true,
        description: "Converts the remainder of the spell into a Homing Projectile.",
    },
    // --- Filters (16) ---
    GlyphSpec {
        id: "glyph_filter_light",
        display_name: "Filter: Light",
        kind: GlyphKind::Filter,
        tier: SpellTier::One,
        mana_cost: 0,
        school: SpellSchool::None,
        enabled_by_default: true,
        description: "Resolves only if target block light level is at least 8.",
    },
    GlyphSpec {
        id: "glyph_filter_dark",
        display_name: "Filter: Dark",
        kind: GlyphKind::Filter,
        tier: SpellTier::One,
        mana_cost: 0,
        school: SpellSchool::None,
        enabled_by_default: true,
        description: "Resolves only if target block light level is below 8.",
    },
    GlyphSpec {
        id: "glyph_filter_block",
        display_name: "Filter: Block",
        kind: GlyphKind::Filter,
        tier: SpellTier::One,
        mana_cost: 0,
        school: SpellSchool::None,
        enabled_by_default: true,
        description: "Resolves only if the spell targets a block.",
    },
    GlyphSpec {
        id: "glyph_filter_entity",
        display_name: "Filter: Entity",
        kind: GlyphKind::Filter,
        tier: SpellTier::One,
        mana_cost: 0,
        school: SpellSchool::None,
        enabled_by_default: true,
        description: "Resolves only if the spell targets an entity.",
    },
    GlyphSpec {
        id: "glyph_filter_living",
        display_name: "Filter: Living",
        kind: GlyphKind::Filter,
        tier: SpellTier::One,
        mana_cost: 0,
        school: SpellSchool::None,
        enabled_by_default: true,
        description: "Resolves only if the spell targets a living entity.",
    },
    GlyphSpec {
        id: "glyph_filter_living_not_monster",
        display_name: "Filter: Not Monster",
        kind: GlyphKind::Filter,
        tier: SpellTier::One,
        mana_cost: 0,
        school: SpellSchool::None,
        enabled_by_default: true,
        description: "Resolves only if targeting a living entity that is not a monster.",
    },
    GlyphSpec {
        id: "glyph_filter_living_not_player",
        display_name: "Filter: Not Player",
        kind: GlyphKind::Filter,
        tier: SpellTier::One,
        mana_cost: 0,
        school: SpellSchool::None,
        enabled_by_default: true,
        description: "Resolves only if targeting a living entity that is not a player.",
    },
    GlyphSpec {
        id: "glyph_filter_monster",
        display_name: "Filter: Monster",
        kind: GlyphKind::Filter,
        tier: SpellTier::One,
        mana_cost: 0,
        school: SpellSchool::None,
        enabled_by_default: true,
        description: "Resolves only if targeting a monster.",
    },
    GlyphSpec {
        id: "glyph_filter_player",
        display_name: "Filter: Player",
        kind: GlyphKind::Filter,
        tier: SpellTier::One,
        mana_cost: 0,
        school: SpellSchool::None,
        enabled_by_default: true,
        description: "Resolves only if targeting a player.",
    },
    GlyphSpec {
        id: "glyph_filter_item",
        display_name: "Filter: Item",
        kind: GlyphKind::Filter,
        tier: SpellTier::One,
        mana_cost: 0,
        school: SpellSchool::None,
        enabled_by_default: true,
        description: "Resolves only if targeting an item entity.",
    },
    GlyphSpec {
        id: "glyph_filter_animal",
        display_name: "Filter: Animal",
        kind: GlyphKind::Filter,
        tier: SpellTier::One,
        mana_cost: 0,
        school: SpellSchool::None,
        enabled_by_default: true,
        description: "Resolves only if targeting an animal.",
    },
    GlyphSpec {
        id: "glyph_filter_is_baby",
        display_name: "Filter: Baby",
        kind: GlyphKind::Filter,
        tier: SpellTier::Two,
        mana_cost: 0,
        school: SpellSchool::None,
        enabled_by_default: true,
        description: "Resolves only if targeting a baby entity.",
    },
    GlyphSpec {
        id: "glyph_filter_is_mature",
        display_name: "Filter: Mature",
        kind: GlyphKind::Filter,
        tier: SpellTier::Two,
        mana_cost: 0,
        school: SpellSchool::None,
        enabled_by_default: true,
        description: "Resolves only if targeting an adult entity.",
    },
    GlyphSpec {
        id: "glyph_filter_self",
        display_name: "Filter: Self",
        kind: GlyphKind::Filter,
        tier: SpellTier::One,
        mana_cost: 0,
        school: SpellSchool::None,
        enabled_by_default: true,
        description: "Resolves only if targeting the caster.",
    },
    GlyphSpec {
        id: "glyph_filter_not_self",
        display_name: "Filter: Not Self",
        kind: GlyphKind::Filter,
        tier: SpellTier::One,
        mana_cost: 0,
        school: SpellSchool::None,
        enabled_by_default: true,
        description: "Resolves only if targeting something other than the caster.",
    },
    GlyphSpec {
        id: "glyph_filter_random",
        display_name: "Random Filter",
        kind: GlyphKind::Filter,
        tier: SpellTier::One,
        mana_cost: 0,
        school: SpellSchool::None,
        enabled_by_default: true,
        description: "Base 50% resolve chance. Amplify: 1 - 0.5/2^a; Dampen: 0.5/2^|d|.",
    },
    // --- Contingencies (7) ---
    GlyphSpec {
        id: "glyph_contingency_fall",
        display_name: "Contingency: Fall",
        kind: GlyphKind::Contingency,
        tier: SpellTier::Two,
        mana_cost: 100,
        school: SpellSchool::Abjuration,
        enabled_by_default: true,
        description: "Triggers the stored spell when the target suffers a fall.",
    },
    GlyphSpec {
        id: "glyph_contingency_heal",
        display_name: "Contingency: Heal",
        kind: GlyphKind::Contingency,
        tier: SpellTier::Two,
        mana_cost: 100,
        school: SpellSchool::Abjuration,
        enabled_by_default: true,
        description: "Triggers the stored spell when the target is healed.",
    },
    GlyphSpec {
        id: "glyph_contingency_health",
        display_name: "Contingency: Heroics",
        kind: GlyphKind::Contingency,
        tier: SpellTier::Two,
        mana_cost: 100,
        school: SpellSchool::Abjuration,
        enabled_by_default: true,
        description: "Triggers the stored spell when health drops below the threshold.",
    },
    GlyphSpec {
        id: "glyph_contingency_death",
        display_name: "Contingency: Death",
        kind: GlyphKind::Contingency,
        tier: SpellTier::Two,
        mana_cost: 100,
        school: SpellSchool::Abjuration,
        enabled_by_default: true,
        description: "Triggers the stored spell on lethal damage (cancels death once if armed).",
    },
    GlyphSpec {
        id: "glyph_contingency_fire",
        display_name: "Contingency: Fire",
        kind: GlyphKind::Contingency,
        tier: SpellTier::Two,
        mana_cost: 100,
        school: SpellSchool::Abjuration,
        enabled_by_default: true,
        description: "Triggers the stored spell when the target takes fire or lava damage.",
    },
    GlyphSpec {
        id: "glyph_contingency_blink",
        display_name: "Contingency: Blink",
        kind: GlyphKind::Contingency,
        tier: SpellTier::Two,
        mana_cost: 100,
        school: SpellSchool::Abjuration,
        enabled_by_default: true,
        description: "Triggers the stored spell when the target teleports.",
    },
    GlyphSpec {
        id: "glyph_contingency_time",
        display_name: "Contingency: Expire",
        kind: GlyphKind::Contingency,
        tier: SpellTier::Two,
        mana_cost: 100,
        school: SpellSchool::Abjuration,
        enabled_by_default: true,
        description: "Triggers after 60s (+30s/Extend, max 200s) unless forcefully dispelled.",
    },
];

/// Lookup a glyph spec by bare or namespaced id.
pub fn find_glyph(id: &str) -> Option<&'static GlyphSpec> {
    let key = bare_id(id);
    GLYPHS.iter().find(|g| g.id == key)
}

/// Count glyphs by category.
pub fn count_glyphs_by_kind(kind: GlyphKind) -> usize {
    GLYPHS.iter().filter(|g| g.kind == kind).count()
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThreadSpec {
    pub id: &'static str,
    pub display_name: &'static str,
    pub mana_discount_per_level: i32,
    pub spell_damage_bonus_per_level: f64,
    pub spell_crit_chance_per_level: f64,
    pub spell_crit_damage_per_level: f64,
    pub melee_damage_per_level: f64,
    pub melee_knockback_per_level: f64,
    pub melee_attack_speed_per_level: f64,
    pub wild_magic_chance: f32,
    pub focus_school: Option<SpellSchool>,
}

/// Complete catalog of all 13 Spell Binder focus threads.
pub const THREADS: &[ThreadSpec] = &[
    ThreadSpec {
        id: "thread_fire_focus",
        display_name: "Cover Sigil: Fire Focus",
        mana_discount_per_level: 0,
        spell_damage_bonus_per_level: 0.0,
        spell_crit_chance_per_level: 0.0,
        spell_crit_damage_per_level: 0.0,
        melee_damage_per_level: 0.0,
        melee_knockback_per_level: 0.0,
        melee_attack_speed_per_level: 0.0,
        wild_magic_chance: 0.0,
        focus_school: Some(SpellSchool::ElementalFire),
    },
    ThreadSpec {
        id: "thread_water_focus",
        display_name: "Cover Sigil: Water Focus",
        mana_discount_per_level: 0,
        spell_damage_bonus_per_level: 0.0,
        spell_crit_chance_per_level: 0.0,
        spell_crit_damage_per_level: 0.0,
        melee_damage_per_level: 0.0,
        melee_knockback_per_level: 0.0,
        melee_attack_speed_per_level: 0.0,
        wild_magic_chance: 0.0,
        focus_school: Some(SpellSchool::ElementalWater),
    },
    ThreadSpec {
        id: "thread_earth_focus",
        display_name: "Cover Sigil: Earth Focus",
        mana_discount_per_level: 0,
        spell_damage_bonus_per_level: 0.0,
        spell_crit_chance_per_level: 0.0,
        spell_crit_damage_per_level: 0.0,
        melee_damage_per_level: 0.0,
        melee_knockback_per_level: 0.0,
        melee_attack_speed_per_level: 0.0,
        wild_magic_chance: 0.0,
        focus_school: Some(SpellSchool::ElementalEarth),
    },
    ThreadSpec {
        id: "thread_air_focus",
        display_name: "Cover Sigil: Air Focus",
        mana_discount_per_level: 0,
        spell_damage_bonus_per_level: 0.0,
        spell_crit_chance_per_level: 0.0,
        spell_crit_damage_per_level: 0.0,
        melee_damage_per_level: 0.0,
        melee_knockback_per_level: 0.0,
        melee_attack_speed_per_level: 0.0,
        wild_magic_chance: 0.0,
        focus_school: Some(SpellSchool::ElementalAir),
    },
    ThreadSpec {
        id: "thread_shaper_focus",
        display_name: "Cover Sigil: Shaping Focus",
        mana_discount_per_level: 0,
        spell_damage_bonus_per_level: 0.0,
        spell_crit_chance_per_level: 0.0,
        spell_crit_damage_per_level: 0.0,
        melee_damage_per_level: 0.0,
        melee_knockback_per_level: 0.0,
        melee_attack_speed_per_level: 0.0,
        wild_magic_chance: 0.0,
        focus_school: Some(SpellSchool::Manipulation),
    },
    ThreadSpec {
        id: "thread_summon_focus",
        display_name: "Cover Sigil: Summoning Focus",
        mana_discount_per_level: 0,
        spell_damage_bonus_per_level: 0.0,
        spell_crit_chance_per_level: 0.0,
        spell_crit_damage_per_level: 0.0,
        melee_damage_per_level: 0.0,
        melee_knockback_per_level: 0.0,
        melee_attack_speed_per_level: 0.0,
        wild_magic_chance: 0.0,
        focus_school: Some(SpellSchool::Conjuration),
    },
    ThreadSpec {
        id: "thread_wild_magic",
        display_name: "Cover Sigil: Wild Magic",
        mana_discount_per_level: 0,
        spell_damage_bonus_per_level: 0.0,
        spell_crit_chance_per_level: 0.0,
        spell_crit_damage_per_level: 0.0,
        melee_damage_per_level: 0.0,
        melee_knockback_per_level: 0.0,
        melee_attack_speed_per_level: 0.0,
        wild_magic_chance: WILD_MAGIC_CHANCE,
        focus_school: None,
    },
    ThreadSpec {
        id: "thread_cheap_damage",
        display_name: "Cover Sigil: Pacific",
        mana_discount_per_level: 50,
        spell_damage_bonus_per_level: -3.0,
        spell_crit_chance_per_level: 0.0,
        spell_crit_damage_per_level: 0.0,
        melee_damage_per_level: 0.0,
        melee_knockback_per_level: 0.0,
        melee_attack_speed_per_level: 0.0,
        wild_magic_chance: 0.0,
        focus_school: None,
    },
    ThreadSpec {
        id: "thread_slow_power",
        display_name: "Cover Sigil: Heavy Spell",
        mana_discount_per_level: 0,
        spell_damage_bonus_per_level: 1.0,
        spell_crit_chance_per_level: 0.0,
        spell_crit_damage_per_level: 0.0,
        melee_damage_per_level: 0.0,
        melee_knockback_per_level: 0.0,
        melee_attack_speed_per_level: 0.0,
        wild_magic_chance: 0.0,
        focus_school: None,
    },
    ThreadSpec {
        id: "thread_sharp_paper",
        display_name: "Cover Sigil: Paper Cut",
        mana_discount_per_level: 0,
        spell_damage_bonus_per_level: 0.0,
        spell_crit_chance_per_level: 0.0,
        spell_crit_damage_per_level: 0.0,
        melee_damage_per_level: 4.0,
        melee_knockback_per_level: 0.0,
        melee_attack_speed_per_level: 0.0,
        wild_magic_chance: 0.0,
        focus_school: None,
    },
    ThreadSpec {
        id: "thread_knockback",
        display_name: "Cover Sigil: Heavy Cover",
        mana_discount_per_level: 0,
        spell_damage_bonus_per_level: 0.0,
        spell_crit_chance_per_level: 0.0,
        spell_crit_damage_per_level: 0.0,
        melee_damage_per_level: 1.0,
        melee_knockback_per_level: 1.5,
        melee_attack_speed_per_level: -0.5,
        wild_magic_chance: 0.0,
        focus_school: None,
    },
    ThreadSpec {
        id: "thread_scritchance",
        display_name: "Cover Sigil: Precision",
        mana_discount_per_level: 0,
        spell_damage_bonus_per_level: 0.0,
        spell_crit_chance_per_level: 0.1,
        spell_crit_damage_per_level: 0.0,
        melee_damage_per_level: 0.0,
        melee_knockback_per_level: 0.0,
        melee_attack_speed_per_level: 0.0,
        wild_magic_chance: 0.0,
        focus_school: None,
    },
    ThreadSpec {
        id: "thread_scritdamage",
        display_name: "Cover Sigil: Devastation",
        mana_discount_per_level: 0,
        spell_damage_bonus_per_level: 0.0,
        spell_crit_chance_per_level: 0.0,
        spell_crit_damage_per_level: 0.25,
        melee_damage_per_level: 0.0,
        melee_knockback_per_level: 0.0,
        melee_attack_speed_per_level: 0.0,
        wild_magic_chance: 0.0,
        focus_school: None,
    },
];

/// Lookup a focus thread spec by bare or namespaced id.
pub fn find_thread(id: &str) -> Option<&'static ThreadSpec> {
    let key = bare_id(id);
    THREADS.iter().find(|t| t.id == key)
}

/// Deterministic xorshift64 PRNG for pure, reproducible filter/wild-magic rolls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rng(pub u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// Uniform float in `[0.0, 1.0)`.
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }
}

/// Exact upstream `FilterRandom` resolve probability.
///
/// - `amp == 0`: `0.5`
/// - `amp > 0`:  `1.0 - 0.5 / 2^amp`
/// - `amp < 0`:  `0.5 / 2^(-amp)`
pub fn random_filter_chance(amp: i32) -> f64 {
    if amp == 0 {
        0.5
    } else if amp > 0 {
        let denom = 2.0_f64.powi(amp.min(30));
        1.0 - 0.5 / denom
    } else {
        let denom = 2.0_f64.powi((-amp).min(30));
        0.5 / denom
    }
}

/// Snapshot of a spell target used to evaluate all 16 filter glyphs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TargetSnapshot {
    pub is_block: bool,
    pub is_entity: bool,
    pub is_living: bool,
    pub is_monster: bool,
    pub is_player: bool,
    pub is_item: bool,
    pub is_animal: bool,
    pub is_baby: bool,
    pub is_self: bool,
    pub light_level: u8,
}

impl Default for TargetSnapshot {
    fn default() -> Self {
        Self {
            is_block: false,
            is_entity: false,
            is_living: false,
            is_monster: false,
            is_player: false,
            is_item: false,
            is_animal: false,
            is_baby: false,
            is_self: false,
            light_level: 15,
        }
    }
}

/// Exact `FilterLight` / `FilterDark` threshold: `8.0 + amp`.
pub fn light_filter_threshold(amp: i32) -> f64 {
    LIGHT_FILTER_BASE_THRESHOLD + f64::from(amp)
}

/// Evaluate any of the 16 filter glyphs against a target snapshot.
pub fn evaluate_filter(filter_id: &str, target: TargetSnapshot, amp: i32, rng: &mut Rng) -> Option<bool> {
    match bare_id(filter_id) {
        "glyph_filter_light" | "filter_light" => {
            Some(f64::from(target.light_level) >= light_filter_threshold(amp))
        }
        "glyph_filter_dark" | "filter_dark" => {
            Some(f64::from(target.light_level) < light_filter_threshold(amp))
        }
        "glyph_filter_block" | "filter_block" => Some(target.is_block),
        "glyph_filter_entity" | "filter_entity" => Some(target.is_entity),
        "glyph_filter_living" | "filter_living" => Some(target.is_living),
        "glyph_filter_living_not_monster" | "filter_living_not_monster" => {
            Some(target.is_living && !target.is_monster)
        }
        "glyph_filter_living_not_player" | "filter_living_not_player" => {
            Some(target.is_living && !target.is_player)
        }
        "glyph_filter_monster" | "filter_monster" => Some(target.is_living && target.is_monster),
        "glyph_filter_player" | "filter_player" => Some(target.is_living && target.is_player),
        "glyph_filter_item" | "filter_item" => Some(target.is_entity && target.is_item),
        "glyph_filter_animal" | "filter_animal" => Some(target.is_living && target.is_animal),
        "glyph_filter_is_baby" | "filter_is_baby" => Some(target.is_living && target.is_baby),
        "glyph_filter_is_mature" | "filter_is_mature" => Some(target.is_living && !target.is_baby),
        "glyph_filter_self" | "filter_self" => Some(target.is_self),
        "glyph_filter_not_self" | "filter_not_self" => Some(!target.is_self),
        "glyph_filter_random" | "filter_random" => Some(rng.next_f64() < random_filter_chance(amp)),
        _ => None,
    }
}

/// Exact `MethodRay` range in blocks.
pub fn ray_range(aoe_level: u32) -> f64 {
    RAY_BASE_RANGE + RAY_BONUS_RANGE_PER_AUGMENT * f64::from(aoe_level)
}

/// Exact `EffectChaining` block/entity limits.
pub fn chaining_block_limits(aoe_level: u32, pierce_level: u32) -> (usize, f64) {
    let max_blocks = CHAIN_BASE_MAX_BLOCKS + CHAIN_BONUS_BLOCKS * aoe_level as usize;
    let max_dist = CHAIN_BASE_BLOCK_DISTANCE + CHAIN_BONUS_BLOCK_DISTANCE * f64::from(pierce_level);
    (max_blocks, max_dist)
}

pub fn chaining_entity_limits(aoe_level: u32, pierce_level: u32) -> (usize, f64) {
    let max_entities = CHAIN_BASE_MAX_ENTITIES + CHAIN_BONUS_ENTITIES * aoe_level as usize;
    let max_dist = CHAIN_BASE_ENTITY_DISTANCE + CHAIN_BONUS_ENTITY_DISTANCE * f64::from(pierce_level);
    (max_entities, max_dist)
}

/// Pure BFS block-chaining planner matching `EffectChaining` Euclidean jump distance.
pub fn plan_block_chain(
    origin: [i32; 3],
    candidates: &[[i32; 3]],
    aoe_level: u32,
    pierce_level: u32,
) -> Vec<[i32; 3]> {
    let (max_blocks, max_dist) = chaining_block_limits(aoe_level, pierce_level);
    let max_dist_sq = max_dist * max_dist;
    let pool: BTreeSet<[i32; 3]> = candidates.iter().copied().collect();
    let mut visited: BTreeSet<[i32; 3]> = BTreeSet::new();
    let mut queue: VecDeque<[i32; 3]> = VecDeque::new();
    let mut order: Vec<[i32; 3]> = Vec::new();

    if pool.contains(&origin) || candidates.is_empty() {
        visited.insert(origin);
        queue.push_back(origin);
        order.push(origin);
    }

    while let Some(cur) = queue.pop_front() {
        if order.len() >= max_blocks {
            break;
        }
        for &next in &pool {
            if visited.contains(&next) {
                continue;
            }
            let dx = f64::from(next[0] - cur[0]);
            let dy = f64::from(next[1] - cur[1]);
            let dz = f64::from(next[2] - cur[2]);
            if dx * dx + dy * dy + dz * dz <= max_dist_sq {
                visited.insert(next);
                queue.push_back(next);
                order.push(next);
                if order.len() >= max_blocks {
                    break;
                }
            }
        }
    }
    order
}

/// Outcome of resolving `EffectResize`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ResizeOutcome {
    Clear,
    Grow { amplifier: u8, duration_ticks: u32, scale_delta: f64 },
    Shrink { amplifier: u8, duration_ticks: u32, scale_delta: f64 },
}

/// Exact `EffectResize` rule: amp > 0 grows, amp < 0 shrinks, amp == 0 resets.
pub fn compute_resize(amp: i32, extend_time: u32, duration_down: u32) -> ResizeOutcome {
    if amp == 0 {
        return ResizeOutcome::Clear;
    }
    let raw = i64::from(RESIZE_BASE_DURATION_TICKS)
        + i64::from(RESIZE_EXTEND_TIME_TICKS) * i64::from(extend_time)
        - i64::from(RESIZE_DURATION_DOWN_TICKS) * i64::from(duration_down);
    let duration_ticks = raw.clamp(20, i64::from(u32::MAX)) as u32;
    let level = (amp.unsigned_abs()).max(1);
    let amplifier = level.saturating_sub(1).min(255) as u8;
    if amp > 0 {
        ResizeOutcome::Grow {
            amplifier,
            duration_ticks,
            scale_delta: RESIZE_GROW_SCALE_PER_LEVEL * f64::from(level),
        }
    } else {
        ResizeOutcome::Shrink {
            amplifier,
            duration_ticks,
            scale_delta: RESIZE_SHRINK_SCALE_PER_LEVEL * f64::from(level),
        }
    }
}

/// Exact `EffectFeed` stuffed crush damage multiplier: `1.0 + 0.25 * (amplifier + 1)`.
pub fn stuffed_crush_damage(incoming_damage: f32, stuffed_amplifier: u8) -> f32 {
    let mult = 1.0 + (FEED_STUFFED_CRUSH_MULTIPLIER as f32) * f32::from(stuffed_amplifier + 1);
    incoming_damage * mult
}

/// Exact `EffectFeed` food-explosion chance when hit by crush below 25% health.
pub fn stuffed_explosion_chance(stuffed_amplifier: u8) -> f64 {
    (FEED_FOODXPLOSION_CHANCE * f64::from(stuffed_amplifier + 1)).min(1.0)
}

/// Exact upstream `EffectFlatten.onResolveEntity` damage calculation from block hardness
/// and `amp_multiplier`:
/// - negative (unbreakable) hardness maps to `50.0`
/// - `h = sqrt(h) * 4.0`, soft-capped above `10.0` as `10.0 + (h - 10.0) / 4.0`
/// - `damage = clamp(0.165 * h * (amp_multiplier + 1.0) * 3.5, 0.5, 500.0)`
pub fn flatten_damage(block_hardness: f32, amp_multiplier: f64) -> f32 {
    let mut h = if block_hardness < 0.0 {
        FLATTEN_UNBREAKABLE_HARDNESS
    } else {
        block_hardness
    };
    h = h.sqrt() * FLATTEN_HARDNESS_SCALE;
    if h > FLATTEN_SOFTCAP {
        h = FLATTEN_SOFTCAP + (h - FLATTEN_SOFTCAP) / FLATTEN_SOFTCAP_DIVISOR;
    }
    let raw = f64::from(FLATTEN_DAMAGE_FACTOR * h)
        * (amp_multiplier.max(0.0) + 1.0)
        * FLATTEN_BASE_MULTIPLIER;
    (raw as f32).clamp(FLATTEN_MIN_DAMAGE, FLATTEN_MAX_DAMAGE)
}

/// Exact upstream `FallContingency` fall distance threshold: base 5 blocks, ±1 per Amplify/Dampen.
pub fn fall_contingency_threshold(amp: i32) -> f32 {
    (CONTINGENCY_FALL_BASE_BLOCKS + amp as f32).max(0.0)
}

/// Exact upstream `HeroicsContingency` health fraction threshold: base 20%, +10% per Amplify.
pub fn heroics_health_threshold(amp: i32) -> f32 {
    (CONTINGENCY_HEALTH_BASE_FRACTION + CONTINGENCY_HEALTH_AMP_STEP * amp.max(0) as f32)
        .clamp(0.0, 1.0)
}

/// Contingency triggers matching `not_enough_glyphs`'s 7 contingency glyphs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContingencyTrigger {
    Fall,
    Heal,
    Health,
    Death,
    Fire,
    Blink,
    Expire,
}

impl ContingencyTrigger {
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "fall" | "contingency_fall" | "glyph_contingency_fall" => Some(Self::Fall),
            "heal" | "contingency_heal" | "glyph_contingency_heal" => Some(Self::Heal),
            "health" | "heroics" | "contingency_health" | "glyph_contingency_health" => {
                Some(Self::Health)
            }
            "death" | "contingency_death" | "glyph_contingency_death" => Some(Self::Death),
            "fire" | "contingency_fire" | "glyph_contingency_fire" => Some(Self::Fire),
            "blink" | "contingency_blink" | "glyph_contingency_blink" => Some(Self::Blink),
            "expire" | "time" | "contingency_time" | "glyph_contingency_time" => Some(Self::Expire),
            _ => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Fall => "fall",
            Self::Heal => "heal",
            Self::Health => "health",
            Self::Death => "death",
            Self::Fire => "fire",
            Self::Blink => "blink",
            Self::Expire => "expire",
        }
    }
}

/// An armed contingency effect on a player/entity.
#[derive(Debug, Clone, PartialEq)]
pub struct ActiveContingency {
    pub trigger: ContingencyTrigger,
    pub remaining_ticks: u32,
    pub label: String,
    /// Optional trigger threshold (blocks for `Fall`, health fraction for `Health`).
    pub threshold: f32,
}

impl ActiveContingency {
    pub fn new(trigger: ContingencyTrigger, duration_seconds: u32, label: impl Into<String>) -> Self {
        let clamped_s = if trigger == ContingencyTrigger::Expire {
            duration_seconds.clamp(1, CONTINGENCY_EXPIRE_MAX_SECONDS)
        } else {
            duration_seconds.clamp(1, 3600)
        };
        let threshold = match trigger {
            ContingencyTrigger::Fall => CONTINGENCY_FALL_BASE_BLOCKS,
            ContingencyTrigger::Health => CONTINGENCY_HEALTH_BASE_FRACTION,
            _ => 0.0,
        };
        Self {
            trigger,
            remaining_ticks: clamped_s * 20,
            label: label.into(),
            threshold,
        }
    }

    /// Override the trigger threshold (e.g., Amplify/Dampen on `Fall` or `Health`).
    pub fn with_threshold(mut self, threshold: f32) -> Self {
        self.threshold = threshold.max(0.0);
        self
    }

    /// Tick down by 1 server tick. Returns `true` if the contingency expired on this tick.
    pub fn tick(&mut self) -> bool {
        if self.remaining_ticks == 0 {
            return true;
        }
        self.remaining_ticks -= 1;
        self.remaining_ticks == 0
    }
}

/// Compute `ExpireContingency` duration in seconds from Extend Time augments.
pub fn expire_contingency_seconds(extend_levels: u32) -> u32 {
    CONTINGENCY_EXPIRE_BASE_SECONDS
        .saturating_add(CONTINGENCY_EXPIRE_EXTEND_SECONDS.saturating_mul(extend_levels))
        .min(CONTINGENCY_EXPIRE_MAX_SECONDS)
}

/// Per-player active contingency tracker.
#[derive(Debug, Default, Clone)]
pub struct ContingencyTracker {
    pub armed: Vec<ActiveContingency>,
}

impl ContingencyTracker {
    pub fn arm(&mut self, c: ActiveContingency) {
        // Replace any existing contingency of the same trigger.
        self.armed.retain(|e| e.trigger != c.trigger);
        self.armed.push(c);
    }

    /// Advance all contingencies by 1 tick. Returns any `Expire` contingencies that fired.
    pub fn tick_all(&mut self) -> Vec<ActiveContingency> {
        let mut fired_expire = Vec::new();
        let mut keep = Vec::new();
        for mut c in self.armed.drain(..) {
            if c.tick() {
                if c.trigger == ContingencyTrigger::Expire {
                    fired_expire.push(c);
                }
            } else {
                keep.push(c);
            }
        }
        self.armed = keep;
        fired_expire
    }

    /// Consume and return the armed contingency matching `trigger`, if any.
    pub fn trigger(&mut self, trigger: ContingencyTrigger) -> Option<ActiveContingency> {
        let idx = self.armed.iter().position(|c| c.trigger == trigger)?;
        Some(self.armed.remove(idx))
    }

    /// Consume and return the armed `Fall` contingency only when `distance >= threshold`.
    pub fn trigger_fall(&mut self, distance: f32) -> Option<ActiveContingency> {
        let idx = self
            .armed
            .iter()
            .position(|c| c.trigger == ContingencyTrigger::Fall && distance >= c.threshold)?;
        Some(self.armed.remove(idx))
    }
}

/// Aggregated modifiers contributed by cover sigils/threads attached to a Spell Binder.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct BinderModifiers {
    pub mana_discount: i32,
    pub spell_damage_bonus: f64,
    pub spell_crit_chance: f64,
    pub spell_crit_damage: f64,
    pub melee_damage: f64,
    pub melee_knockback: f64,
    pub melee_attack_speed: f64,
    pub wild_magic_chance: f32,
    pub focus_schools: Vec<SpellSchool>,
}

/// Per-player Spell Binder state matching upstream's 25-slot / 10-active-slot design.
#[derive(Debug, Clone)]
pub struct SpellBinderState {
    pub active_slot: usize,
    pub dye: String,
    pub threads: BTreeMap<String, u8>,
    pub slots: [Option<String>; BINDER_TOTAL_SLOTS],
}

impl Default for SpellBinderState {
    fn default() -> Self {
        Self {
            active_slot: 0,
            dye: "purple".to_string(),
            threads: BTreeMap::new(),
            slots: std::array::from_fn(|_| None),
        }
    }
}

impl SpellBinderState {
    /// Set active spell slot (`0..10`). Returns `false` if out of range.
    pub fn set_active_slot(&mut self, slot: usize) -> bool {
        if slot >= BINDER_ACTIVE_SLOTS {
            return false;
        }
        self.active_slot = slot;
        true
    }

    /// Cycle active slot forward (`0 -> 1 -> ... -> 9 -> 0`).
    pub fn cycle_slot(&mut self) -> usize {
        self.active_slot = (self.active_slot + 1) % BINDER_ACTIVE_SLOTS;
        self.active_slot
    }

    /// Dye the binder to one of the 16 vanilla dye colors.
    pub fn set_dye(&mut self, color: &str) -> bool {
        let lower = color.to_ascii_lowercase();
        if BINDER_DYES.contains(&lower.as_str()) {
            self.dye = lower;
            true
        } else {
            false
        }
    }

    /// Toggle a focus thread at level 1 on the binder. Returns `Some(true)` if added,
    /// `Some(false)` if removed, or `None` if unknown thread id.
    pub fn toggle_thread(&mut self, id: &str) -> Option<bool> {
        let spec = find_thread(id)?;
        if self.threads.contains_key(spec.id) {
            self.threads.remove(spec.id);
            Some(false)
        } else {
            self.threads.insert(spec.id.to_string(), 1);
            Some(true)
        }
    }

    /// Aggregate all equipped thread modifiers.
    pub fn modifiers(&self) -> BinderModifiers {
        let mut out = BinderModifiers::default();
        for (id, &lvl) in &self.threads {
            let Some(spec) = find_thread(id) else { continue };
            let lf = f64::from(lvl);
            out.mana_discount += spec.mana_discount_per_level * i32::from(lvl);
            out.spell_damage_bonus += spec.spell_damage_bonus_per_level * lf;
            out.spell_crit_chance += spec.spell_crit_chance_per_level * lf;
            out.spell_crit_damage += spec.spell_crit_damage_per_level * lf;
            out.melee_damage += spec.melee_damage_per_level * lf;
            out.melee_knockback += spec.melee_knockback_per_level * lf;
            out.melee_attack_speed += spec.melee_attack_speed_per_level * lf;
            if spec.wild_magic_chance > out.wild_magic_chance {
                out.wild_magic_chance = spec.wild_magic_chance;
            }
            if let Some(school) = spec.focus_school {
                if !out.focus_schools.contains(&school) {
                    out.focus_schools.push(school);
                }
            }
        }
        out
    }

    /// Compute effective mana cost after applying equipped thread discounts.
    pub fn effective_mana_cost(&self, base_cost: u32) -> u32 {
        let discount = self.modifiers().mana_discount;
        let cost = i64::from(base_cost) - i64::from(discount);
        cost.max(0) as u32
    }

    /// Check whether a spell cast rolls a wild magic bonus augment (`0.35` chance with `thread_wild_magic`).
    pub fn roll_wild_magic(&self, rng: &mut Rng) -> bool {
        let chance = self.modifiers().wild_magic_chance;
        chance > 0.0 && rng.next_f64() < f64::from(chance)
    }

    /// Evaluate whether a spell damage hit crits and return the resulting damage.
    pub fn apply_spell_damage(&self, base_damage: f64, rng: &mut Rng) -> (f64, bool) {
        let m = self.modifiers();
        let dmg = (base_damage + m.spell_damage_bonus).max(0.0);
        let crit = m.spell_crit_chance > 0.0 && rng.next_f64() < m.spell_crit_chance;
        if crit {
            let mult = 1.5 + m.spell_crit_damage;
            (dmg * mult, true)
        } else {
            (dmg, false)
        }
    }
}

/// Returns true when a damage source name represents fire or lava damage.
pub fn is_fire_damage_source(source_name: &str) -> bool {
    let s = source_name.to_ascii_lowercase();
    s.contains("fire") || s.contains("lava") || s.contains("hot_floor") || s.contains("burn")
}

/// Returns true when a damage source name represents crush/falling-block/anvil/wall damage.
pub fn is_crush_damage_source(source_name: &str) -> bool {
    let s = source_name.to_ascii_lowercase();
    s.contains("anvil")
        || s.contains("falling_block")
        || s.contains("stalactite")
        || s.contains("in_wall")
        || s.contains("cramming")
        || s.contains("fly_into_wall")
}
