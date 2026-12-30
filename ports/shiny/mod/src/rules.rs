//! Pure domain rules for Shiny! (zero Horizon types; unit-tested in tests/logic).
//!
//! All mechanics match ATM10 Aeronautics `shiny-1.21.1-1.3.0.jar`:
//! - Default global shiny spawn chance: `0.002` (1 in 500), range `[0.0, 1.0]`.
//! - Per-entity data map override (`shiny:spawn_chance_map`): `minecraft:ender_dragon` = `0.05`.
//! - 81 registered `shiny:shiny_<mob>` entity variants plus special `minecraft:ender_dragon`
//!   attachment support (82 eligible vanilla mobs total).
//! - Valid spawn causes: `Natural`, `ChunkGeneration`, `SpawnEgg`, `Breeding`, `Structure`.
//! - Breeding inheritance: 1 shiny parent = 50% chance, 2 shiny parents = 100% chance.
//! - Conversions: Zombie→Drowned, Husk→Zombie, Skeleton→Stray, Villager↔ZombieVillager
//!   (and general conversion preservation when the source mob is shiny).
//! - 5 shiny mob buckets: pufferfish, salmon, cod, tropical_fish, axolotl.

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "shiny";

/// Persistent entity scoreboard tag marking a mob as shiny.
pub const SHINY_TAG: &str = "shiny:shiny";

/// Data map id (`data/shiny/data_maps/entity_type/spawn_chance_map.json`).
pub const SPAWN_CHANCE_MAP_ID: &str = "shiny:spawn_chance_map";

/// Default global chance for an eligible mob to spawn as shiny (`ShinyModConfig.GENERAL.shinySpawnChance`).
pub const DEFAULT_SHINY_CHANCE: f64 = 0.002;

/// Default Ender Dragon shiny chance from `spawn_chance_map.json`.
pub const DEFAULT_ENDER_DRAGON_CHANCE: f64 = 0.05;

/// Breeding shiny inheritance chance when exactly 1 parent is shiny.
pub const BREEDING_ONE_PARENT_CHANCE: f64 = 0.5;

/// Breeding shiny inheritance chance when both parents are shiny.
pub const BREEDING_TWO_PARENT_CHANCE: f64 = 1.0;

/// Prefix placed on shiny mobs' custom display names.
pub const SHINY_NAME_PREFIX: &str = "Shiny ";

/// Exact list of all 82 vanilla entity types eligible to become shiny:
/// the 81 types registered in `ModEntities` plus `minecraft:ender_dragon`.
pub const SHINY_ENTITY_IDS: &[&str] = &[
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
    "minecraft:cat",
    "minecraft:cave_spider",
    "minecraft:chicken",
    "minecraft:cod",
    "minecraft:cow",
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
    "minecraft:ghast",
    "minecraft:glow_squid",
    "minecraft:goat",
    "minecraft:guardian",
    "minecraft:hoglin",
    "minecraft:horse",
    "minecraft:husk",
    "minecraft:illusioner",
    "minecraft:iron_golem",
    "minecraft:llama",
    "minecraft:magma_cube",
    "minecraft:mooshroom",
    "minecraft:mule",
    "minecraft:ocelot",
    "minecraft:panda",
    "minecraft:parrot",
    "minecraft:phantom",
    "minecraft:pig",
    "minecraft:piglin",
    "minecraft:piglin_brute",
    "minecraft:pillager",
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
    "minecraft:zombie_villager",
    "minecraft:zombified_piglin",
];

/// Mapping between the 5 bucketable shiny mobs and their shiny bucket items (`ModItems`).
pub const SHINY_BUCKETS: &[(&str, &str)] = &[
    ("minecraft:pufferfish", "shiny:shiny_pufferfish_bucket"),
    ("minecraft:salmon", "shiny:shiny_salmon_bucket"),
    ("minecraft:cod", "shiny:shiny_cod_bucket"),
    ("minecraft:tropical_fish", "shiny:shiny_tropical_fish_bucket"),
    ("minecraft:axolotl", "shiny:shiny_axolotl_bucket"),
];

/// The 5 explicit entity conversions defined by Shiny!'s custom entity subclasses & `EventHandler`.
pub const SHINY_CONVERSIONS: &[(&str, &str, &str)] = &[
    ("minecraft:zombie", "minecraft:drowned", "underwater"),
    ("minecraft:husk", "minecraft:zombie", "underwater"),
    ("minecraft:skeleton", "minecraft:stray", "freezing"),
    ("minecraft:villager", "minecraft:zombie_villager", "zombification"),
    ("minecraft:zombie_villager", "minecraft:villager", "cure"),
];

/// Spawn cause abstraction matching `EventHandler.isValidSpawnType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShinySpawnKind {
    Natural,
    ChunkGeneration,
    SpawnEgg,
    Breeding,
    Structure,
    Spawner,
    TrialSpawner,
    Reinforcement,
    Patrol,
    Event,
    Command,
    MobSummoned,
    Conversion,
    Bucket,
    Other,
}

impl ShinySpawnKind {
    /// Returns `true` for the exact spawn types Shiny! allows to roll naturally.
    pub fn is_valid_for_shiny(self) -> bool {
        matches!(
            self,
            Self::Natural
                | Self::ChunkGeneration
                | Self::SpawnEgg
                | Self::Breeding
                | Self::Structure
        )
    }
}

/// Validates a namespaced or plain lowercase resource identifier.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Canonicalizes a bare mob id (`"cow"`) to `"minecraft:cow"`, preserving explicit namespaces.
pub fn canonical_entity_id(kind: &str) -> String {
    if kind.contains(':') {
        kind.to_ascii_lowercase()
    } else {
        format!("minecraft:{}", kind.to_ascii_lowercase())
    }
}

/// Returns `true` if `kind` is one of the 82 mobs supported by Shiny!.
pub fn is_shiny_eligible(kind: &str) -> bool {
    let id = canonical_entity_id(kind);
    if id.starts_with("shiny:") {
        return false;
    }
    SHINY_ENTITY_IDS.binary_search(&id.as_str()).is_ok()
}

/// Maps `"minecraft:cow"` → `Some("shiny:shiny_cow")` (or `None` if ineligible).
pub fn shiny_variant_id(kind: &str) -> Option<String> {
    let id = canonical_entity_id(kind);
    let path = id.strip_prefix("minecraft:")?;
    if !is_shiny_eligible(&id) {
        return None;
    }
    Some(format!("{MOD_ID}:shiny_{path}"))
}

/// Maps `"shiny:shiny_cow"` → `Some("minecraft:cow")` (or `None` if invalid).
pub fn base_entity_id(shiny_id: &str) -> Option<String> {
    let path = shiny_id.strip_prefix("shiny:shiny_")?;
    let base = format!("minecraft:{path}");
    if is_shiny_eligible(&base) {
        Some(base)
    } else {
        None
    }
}

/// Returns `true` if the entity's tag list contains `shiny:shiny`.
pub fn has_shiny_tag(tags: &[String]) -> bool {
    tags.iter().any(|t| t == SHINY_TAG)
}

/// Returns `true` if a custom name uses Shiny!'s `"Shiny "` display prefix.
pub fn is_shiny_name(name: &str) -> bool {
    name.starts_with(SHINY_NAME_PREFIX)
}

/// Builds a human-readable shiny display name, e.g. `"minecraft:ender_dragon"` → `"Shiny Ender Dragon"`.
pub fn display_name_for_kind(kind: &str) -> String {
    let id = canonical_entity_id(kind);
    let path = id.split(':').nth(1).unwrap_or(&id);
    let mut out = String::from(SHINY_NAME_PREFIX);
    for (i, word) in path.split('_').enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

/// Returns the shiny bucket item id for one of the 5 bucketable mobs.
pub fn bucket_for_mob(kind: &str) -> Option<&'static str> {
    let id = canonical_entity_id(kind);
    SHINY_BUCKETS
        .iter()
        .find(|(mob, _)| *mob == id)
        .map(|(_, bucket)| *bucket)
}

/// Returns the vanilla mob entity id for one of the 5 shiny bucket items.
pub fn mob_for_bucket(item_id: &str) -> Option<&'static str> {
    let id = if item_id.contains(':') {
        item_id.to_ascii_lowercase()
    } else {
        format!("{MOD_ID}:{}", item_id.to_ascii_lowercase())
    };
    SHINY_BUCKETS
        .iter()
        .find(|(_, bucket)| *bucket == id)
        .map(|(mob, _)| *mob)
}

/// Returns `true` if `item_id` is one of the 5 shiny bucket items.
pub fn is_shiny_bucket(item_id: &str) -> bool {
    mob_for_bucket(item_id).is_some()
}

/// Validates and clamps a raw shiny spawn chance into `[0.0, 1.0]`.
pub fn validate_chance(raw: f64) -> Option<f64> {
    if !raw.is_finite() {
        return None;
    }
    Some(raw.clamp(0.0, 1.0))
}

/// Converts integer basis points (`0..=10000`) to a spawn probability (`0.0..=1.0`).
pub fn chance_from_basis_points(bp: i32) -> Option<f64> {
    if !(0..=10_000).contains(&bp) {
        return None;
    }
    Some(f64::from(bp) / 10_000.0)
}

/// Resolves the effective shiny spawn chance for `kind`:
/// 1. Explicit data map override (`shiny:spawn_chance_map`) if present and finite.
/// 2. Built-in `minecraft:ender_dragon` default (`0.05`) if no override was loaded.
/// 3. Global config chance (`shinySpawnChance`, default `0.002`).
pub fn effective_spawn_chance(kind: &str, map_override: Option<f64>, global_chance: f64) -> f64 {
    if let Some(v) = map_override.and_then(validate_chance) {
        return v;
    }
    let id = canonical_entity_id(kind);
    if id == "minecraft:ender_dragon" {
        return DEFAULT_ENDER_DRAGON_CHANCE;
    }
    validate_chance(global_chance).unwrap_or(DEFAULT_SHINY_CHANCE)
}

/// Returns `true` for eligible entities that should be rolled in `entity_join_level`
/// rather than `finalize_spawn` (matching upstream `onDragonSpawn` and `ArmorStand`
/// bypassing `Mob.getSpawnType()`).
pub fn should_roll_on_join(kind: &str) -> bool {
    matches!(
        canonical_entity_id(kind).as_str(),
        "minecraft:ender_dragon" | "minecraft:armor_stand"
    )
}

/// Returns `true` for entities that `finalize_spawn` must skip to avoid double-rolling
/// (Ender Dragon is handled solely in `entity_join_level`).
pub fn should_skip_finalize_spawn(kind: &str) -> bool {
    canonical_entity_id(kind) == "minecraft:ender_dragon"
}

/// Returns `true` if a shiny display name should be written over `existing_custom_name`.
///
/// Updates unnamed entities and replaces auto-generated `"Shiny <OldMob>"` names on conversion
/// (e.g. `Shiny Zombie` → `Shiny Drowned`), while preserving player-given custom names.
pub fn should_update_shiny_name(existing_custom_name: Option<&str>) -> bool {
    match existing_custom_name {
        None => true,
        Some(name) => is_shiny_name(name),
    }
}

/// Exact breeding shiny inheritance probability matching `EventHandler.onBabySpawn`.
pub fn breeding_shiny_chance(
    parent_a_shiny: bool,
    parent_b_shiny: bool,
    child_already_shiny: bool,
) -> f64 {
    if child_already_shiny {
        return 0.0;
    }
    match (parent_a_shiny as u8) + (parent_b_shiny as u8) {
        0 => 0.0,
        1 => BREEDING_ONE_PARENT_CHANCE,
        _ => BREEDING_TWO_PARENT_CHANCE,
    }
}

/// Full breeding shiny probability combining `onBabySpawn` inheritance (50%/100%)
/// with upstream `onEntitySpawn` allowing `MobSpawnType.BREEDING` at `base_spawn_chance`
/// when neither parent is shiny.
pub fn effective_breeding_shiny_chance(
    parent_a_shiny: bool,
    parent_b_shiny: bool,
    child_already_shiny: bool,
    base_spawn_chance: f64,
) -> f64 {
    if child_already_shiny {
        return 0.0;
    }
    let inherited = breeding_shiny_chance(parent_a_shiny, parent_b_shiny, false);
    if inherited > 0.0 {
        inherited
    } else {
        validate_chance(base_spawn_chance).unwrap_or(0.0)
    }
}

/// Returns `true` if a conversion from a mob with `parent_tags` should preserve shiny status.
pub fn should_preserve_shiny_on_conversion(parent_tags: &[String]) -> bool {
    has_shiny_tag(parent_tags)
}

/// Returns the canonical conversion descriptor if `(from, to)` is one of Shiny!'s 5 explicit conversions.
pub fn canonical_conversion_cause(from: &str, to: &str) -> Option<&'static str> {
    let from_id = canonical_entity_id(from);
    let to_id = canonical_entity_id(to);
    SHINY_CONVERSIONS
        .iter()
        .find(|(f, t, _)| *f == from_id && *t == to_id)
        .map(|(_, _, cause)| *cause)
}

/// Evaluates whether a roll `r` in `[0.0, 1.0)` succeeds against `chance`.
pub fn roll_succeeds(roll: f64, chance: f64) -> bool {
    let c = validate_chance(chance).unwrap_or(0.0);
    if c <= 0.0 {
        return false;
    }
    if c >= 1.0 {
        return true;
    }
    roll < c
}

/// Computes a deterministic `[0.0, 1.0)` roll from spawn coordinates and entity kind.
///
/// Used inside `finalize_spawn` where the host is read-only and ticks may replay deterministically.
pub fn deterministic_spawn_roll(seed: u64, dimension: &str, kind: &str, pos: [f64; 3]) -> f64 {
    // FNV-1a 64-bit hash followed by splitmix64 finalizer.
    let mut h: u64 = 0xcbf29ce484222325 ^ seed;
    let mix_bytes = |state: &mut u64, bytes: &[u8]| {
        for &b in bytes {
            *state ^= u64::from(b);
            *state = state.wrapping_mul(0x100000001b3);
        }
    };
    mix_bytes(&mut h, dimension.as_bytes());
    mix_bytes(&mut h, &[0xff]);
    mix_bytes(&mut h, kind.as_bytes());
    for coord in pos {
        let quantized = (coord * 16.0).round() as i64;
        mix_bytes(&mut h, &quantized.to_le_bytes());
    }
    // splitmix64 finalizer
    h = h.wrapping_add(0x9e3779b97f4a7c15);
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d049bb133111eb);
    h ^= h >> 31;
    // Use top 53 bits for uniform f64 in [0.0, 1.0)
    (h >> 11) as f64 / ((1u64 << 53) as f64)
}

/// Deterministic xorshift64 PRNG for repeatable shiny rolls.
#[derive(Debug, Clone)]
pub struct ShinyRng {
    state: u64,
}

impl Default for ShinyRng {
    fn default() -> Self {
        Self::new(0x5368_696e_7921_3031) // "Shiny!01"
    }
}

impl ShinyRng {
    /// Creates a new PRNG with a non-zero state.
    pub fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 {
                0x9e3779b97f4a7c15
            } else {
                seed
            },
        }
    }

    /// Generates the next pseudo-random `u64`.
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    /// Generates a uniform pseudo-random `f64` in `[0.0, 1.0)`.
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / ((1u64 << 53) as f64)
    }
}

/// Clean-room animated golden-iridescent ARGB tint for shiny living entities.
///
/// Gives shiny mobs an unmistakable shimmering gold/starlight pulse on the client
/// without copying any upstream ARR textures.
pub fn shiny_tint_argb(age_ticks: f32) -> u32 {
    let phase = (age_ticks * 0.16).sin() * 0.5 + 0.5; // 0.0..=1.0
    let r = 255u32;
    let g = (212.0 + 38.0 * phase).round().clamp(0.0, 255.0) as u32;
    let b = (110.0 + 125.0 * phase).round().clamp(0.0, 255.0) as u32;
    0xFF00_0000 | (r << 16) | (g << 8) | b
}

/// Formats a spawn probability as a clean percentage string (e.g. `0.002` → `"0.20%"`).
pub fn format_chance_percent(chance: f64) -> String {
    format!("{:.2}%", chance * 100.0)
}
