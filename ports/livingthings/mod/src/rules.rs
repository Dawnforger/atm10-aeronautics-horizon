//! Pure domain rules for Living Things (`livingthings`).
//!
//! Zero Horizon types — thoroughly unit-tested in `tests/logic/`.
//! Clean-room behavioral specification derived from Living Things 1.21.1-2.3.2.

use std::f64::consts::PI;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "livingthings";

/// Block IDs.
pub const OSTRICH_NEST_BLOCK: &str = "livingthings:ostrich_nest";

/// Item IDs.
pub const OSTRICH_EGG_ITEM: &str = "livingthings:ostrich_egg";
pub const BANANA_ITEM: &str = "livingthings:banana";
pub const LEXICON_ITEM: &str = "livingthings:lexicon";
pub const ANCIENT_HELMET_ITEM: &str = "livingthings:ancient_helmet";
pub const SHARK_TOOTH_ITEM: &str = "livingthings:shark_tooth";
pub const CRAB_SHELL_ITEM: &str = "livingthings:crab_shell";
pub const SEAHORSE_BUCKET_ITEM: &str = "livingthings:seahorse_bucket";

/// Special entity IDs.
pub const OSTRICH_ENTITY: &str = "livingthings:ostrich";
pub const ANCIENT_BLAZE_ENTITY: &str = "livingthings:ancient_blaze";
pub const BABY_ENDER_DRAGON_ENTITY: &str = "livingthings:baby_ender_dragon";
pub const NETHER_KNIGHT_ENTITY: &str = "livingthings:nether_knight";
pub const THROWN_OSTRICH_EGG_ENTITY: &str = "livingthings:thrown_ostrich_egg";

/// Default chance (`45.0 / 100.0`) for survival players to get a banana when breaking jungle leaves
/// without Shears or Silk Touch (matches `GeneralConfig.bananaDropChance`).
pub const BANANA_DROP_CHANCE: f64 = 0.45;

/// Ancient Blaze initial invulnerable charging ticks (matches `AncientBlazeConfig.chargingTime`).
pub const ANCIENT_BLAZE_CHARGING_TICKS: i32 = 200;

/// Ancient Blaze large fireball threshold before taking fireball damage.
pub const ANCIENT_BLAZE_LARGE_FIREBALL_AMOUNT: u8 = 6;

/// Baby Ender Dragon ritual lightning ring parameters (matches `BlockEvents.onBlockPlace`).
pub const DRAGON_RITUAL_LIGHTNING_COUNT: usize = 10;
pub const DRAGON_RITUAL_LIGHTNING_RADIUS: f64 = 6.0;

/// Ostrich nest random-tick hatch denominator outside dusk window (`1 / 175`).
pub const NEST_RANDOM_GROW_DENOMINATOR: u32 = 175;

/// Nether Knight weapon drop chance (`15.0 / 100.0`).
pub const NETHER_KNIGHT_WEAPON_DROP_CHANCE: f64 = 0.15;

/// Ancient Helmet armor stats (matches `ModArmorMaterial.ANCIENT`).
pub const ANCIENT_HELMET_DEFENSE: u32 = 3;
pub const ANCIENT_HELMET_TOUGHNESS: f32 = 2.0;
pub const ANCIENT_HELMET_ENCHANTABILITY: u32 = 20;
pub const ANCIENT_HELMET_MAX_DAMAGE: u32 = 407;

/// Validate a Horizon lowercase resource identifier or path.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Normalize a user-supplied target ID (accepts bare `ostrich` or `livingthings:ostrich`).
pub fn normalize_mod_id(raw: &str) -> String {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed.contains(':') {
        trimmed
    } else {
        format!("{MOD_ID}:{trimmed}")
    }
}

/// Entity spawn category matching `ModEntityTypes`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpawnCategory {
    Creature,
    Monster,
    WaterCreature,
    WaterAmbient,
}

/// Clean-room behavioral specification for one Living Things mob.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntitySpec {
    pub id: &'static str,
    pub display_name: &'static str,
    pub category: SpawnCategory,
    pub health: f64,
    pub speed: f64,
    pub attack_damage: Option<f64>,
    pub width: f32,
    pub height: f32,
    pub max_spawned_in_chunk: Option<u32>,
    pub summary: &'static str,
}

/// All 20 living mobs in Living Things 1.21.1-2.3.2.
pub const ENTITIES: &[EntitySpec] = &[
    EntitySpec {
        id: "livingthings:elephant",
        display_name: "Elephant",
        category: SpawnCategory::Creature,
        health: 60.0,
        speed: 0.25,
        attack_damage: Some(7.0),
        width: 1.85,
        height: 2.70,
        max_spawned_in_chunk: Some(5),
        summary: "Large savanna creature (60 HP). Feeds on wheat, tamed with apples, drops leather, bone, and elephant meat.",
    },
    EntitySpec {
        id: "livingthings:giraffe",
        display_name: "Giraffe",
        category: SpawnCategory::Creature,
        health: 30.0,
        speed: 0.30,
        attack_damage: Some(4.0),
        width: 1.50,
        height: 3.20,
        max_spawned_in_chunk: Some(5),
        summary: "Tall savanna creature (30 HP). Feeds on wheat and drops leather and giraffe meat.",
    },
    EntitySpec {
        id: "livingthings:lion",
        display_name: "Lion",
        category: SpawnCategory::Creature,
        health: 20.0,
        speed: 0.33,
        attack_damage: Some(5.0),
        width: 1.25,
        height: 1.50,
        max_spawned_in_chunk: Some(4),
        summary: "Savanna predator (20 HP). Feeds on raw beef, chicken, or rabbit; drops leather and lion meat.",
    },
    EntitySpec {
        id: "livingthings:shark",
        display_name: "Shark",
        category: SpawnCategory::WaterCreature,
        health: 22.0,
        speed: 1.05,
        attack_damage: Some(6.0),
        width: 1.40,
        height: 1.10,
        max_spawned_in_chunk: Some(3),
        summary: "Ocean predator (22 HP). Drops cod and shark teeth (used for arrows and bone meal).",
    },
    EntitySpec {
        id: "livingthings:penguin",
        display_name: "Penguin",
        category: SpawnCategory::Creature,
        health: 10.0,
        speed: 0.25,
        attack_damage: None,
        width: 0.80,
        height: 1.45,
        max_spawned_in_chunk: Some(6),
        summary: "Cold-biome aquatic bird (10 HP). Freeze-immune and walks on powder snow. Drops cod or salmon.",
    },
    EntitySpec {
        id: "livingthings:ostrich",
        display_name: "Ostrich",
        category: SpawnCategory::Creature,
        health: 20.0,
        speed: 0.25,
        attack_damage: None,
        width: 0.60,
        height: 1.80,
        max_spawned_in_chunk: Some(5),
        summary: "Savanna bird (20 HP). Lays ostrich eggs that incubate in an Ostrich Nest. Drops feathers and ostrich meat.",
    },
    EntitySpec {
        id: "livingthings:flamingo",
        display_name: "Flamingo",
        category: SpawnCategory::Creature,
        health: 10.0,
        speed: 0.25,
        attack_damage: None,
        width: 0.60,
        height: 1.25,
        max_spawned_in_chunk: Some(6),
        summary: "River and swamp bird (10 HP). Feeds on cod or salmon; drops feathers and pink dye.",
    },
    EntitySpec {
        id: "livingthings:crab",
        display_name: "Crab",
        category: SpawnCategory::Creature,
        health: 10.0,
        speed: 0.25,
        attack_damage: Some(2.0),
        width: 0.40,
        height: 0.40,
        max_spawned_in_chunk: Some(4),
        summary: "Shoreline crustacean (10 HP). Breathes underwater, feeds on cod, drops crab meat and crab shells.",
    },
    EntitySpec {
        id: "livingthings:mantaray",
        display_name: "Manta Ray",
        category: SpawnCategory::WaterAmbient,
        health: 10.0,
        speed: 1.0,
        attack_damage: None,
        width: 0.75,
        height: 0.45,
        max_spawned_in_chunk: Some(5),
        summary: "Graceful ocean and river swimmer (10 HP). Drops cod.",
    },
    EntitySpec {
        id: "livingthings:raccoon",
        display_name: "Raccoon",
        category: SpawnCategory::Creature,
        health: 10.0,
        speed: 0.23,
        attack_damage: Some(2.0),
        width: 0.50,
        height: 0.75,
        max_spawned_in_chunk: Some(6),
        summary: "Plains and forest scavenger (10 HP). Eats wheat, apples, carrots, potatoes, and beetroots. Drops leather.",
    },
    EntitySpec {
        id: "livingthings:owl",
        display_name: "Owl",
        category: SpawnCategory::Creature,
        health: 10.0,
        speed: 0.25,
        attack_damage: None,
        width: 0.50,
        height: 0.99,
        max_spawned_in_chunk: Some(6),
        summary: "Woodland bird (10 HP). Feeds on seeds and drops feathers.",
    },
    EntitySpec {
        id: "livingthings:ancient_blaze",
        display_name: "Ancient Blaze",
        category: SpawnCategory::Monster,
        health: 250.0,
        speed: 0.25,
        attack_damage: Some(6.0),
        width: 0.70,
        height: 2.99,
        max_spawned_in_chunk: None,
        summary: "Nether boss (250 HP). Summon by placing a Jack o'Lantern atop 2 Glowstone blocks. Drops Blaze Rods and the Ancient Helmet.",
    },
    EntitySpec {
        id: "livingthings:koala",
        display_name: "Koala",
        category: SpawnCategory::Creature,
        health: 10.0,
        speed: 0.17,
        attack_damage: None,
        width: 0.60,
        height: 0.75,
        max_spawned_in_chunk: Some(5),
        summary: "Jungle and savanna plateau climber (10 HP). Drops leather.",
    },
    EntitySpec {
        id: "livingthings:snail",
        display_name: "Snail",
        category: SpawnCategory::Creature,
        health: 4.0,
        speed: 0.10,
        attack_damage: None,
        width: 0.60,
        height: 0.70,
        max_spawned_in_chunk: Some(6),
        summary: "Slow damp-biome creature (4 HP). Eats carrots or apples and drops slime balls.",
    },
    EntitySpec {
        id: "livingthings:monkey",
        display_name: "Monkey",
        category: SpawnCategory::Creature,
        health: 6.0,
        speed: 0.23,
        attack_damage: Some(3.0),
        width: 0.60,
        height: 0.70,
        max_spawned_in_chunk: Some(7),
        summary: "Jungle climber (6 HP). Loves bananas and apples; drops leather and bananas.",
    },
    EntitySpec {
        id: "livingthings:nether_knight",
        display_name: "Nether Knight",
        category: SpawnCategory::Monster,
        health: 180.0,
        speed: 0.26,
        attack_damage: Some(10.0),
        width: 0.70,
        height: 2.30,
        max_spawned_in_chunk: None,
        summary: "Undead Nether Fortress guardian (180 HP, 10 ATK). Drops bones and rarely named nether weapons.",
    },
    EntitySpec {
        id: "livingthings:shroomie",
        display_name: "Shroomie",
        category: SpawnCategory::Creature,
        health: 10.0,
        speed: 0.20,
        attack_damage: None,
        width: 0.50,
        height: 0.99,
        max_spawned_in_chunk: Some(5),
        summary: "Mushroom-field dweller (10 HP). Drops mushrooms.",
    },
    EntitySpec {
        id: "livingthings:seahorse",
        display_name: "Seahorse",
        category: SpawnCategory::WaterAmbient,
        health: 4.0,
        speed: 0.20,
        attack_damage: None,
        width: 0.20,
        height: 0.70,
        max_spawned_in_chunk: Some(6),
        summary: "Tiny ocean swimmer (4 HP). Can drop kelp, coral, and rarely a Heart of the Sea (25%).",
    },
    EntitySpec {
        id: "livingthings:baby_ender_dragon",
        display_name: "Baby Ender Dragon",
        category: SpawnCategory::Creature,
        health: 10.0,
        speed: 0.30,
        attack_damage: None,
        width: 0.75,
        height: 0.75,
        max_spawned_in_chunk: Some(5),
        summary: "Flying companion (10 HP). Summon by placing a Dragon Egg atop a vertical Purpur Pillar under open sky. Eats chorus fruit.",
    },
    EntitySpec {
        id: "livingthings:peacock",
        display_name: "Peacock",
        category: SpawnCategory::Creature,
        health: 8.0,
        speed: 0.25,
        attack_damage: None,
        width: 0.60,
        height: 1.25,
        max_spawned_in_chunk: Some(5),
        summary: "Colorful savanna and jungle bird (8 HP). Drops feathers.",
    },
];

/// Look up an entity spec by id (accepts `ostrich` or `livingthings:ostrich`).
pub fn find_entity(raw_id: &str) -> Option<&'static EntitySpec> {
    let norm = normalize_mod_id(raw_id);
    ENTITIES.iter().find(|e| e.id == norm)
}

/// Food stats matching `ModFoods.java`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FoodSpec {
    pub id: &'static str,
    pub nutrition: u32,
    pub saturation_modifier: f32,
}

impl FoodSpec {
    /// Vanilla 26.x absolute saturation value (`nutrition * modifier * 2`).
    pub fn saturation_value(&self) -> f32 {
        self.nutrition as f32 * self.saturation_modifier * 2.0
    }
}

pub const FOODS: &[FoodSpec] = &[
    FoodSpec { id: "livingthings:crab", nutrition: 2, saturation_modifier: 0.2 },
    FoodSpec { id: "livingthings:cooked_crab", nutrition: 5, saturation_modifier: 0.5 },
    FoodSpec { id: "livingthings:ostrich", nutrition: 3, saturation_modifier: 0.4 },
    FoodSpec { id: "livingthings:cooked_ostrich", nutrition: 6, saturation_modifier: 0.7 },
    FoodSpec { id: "livingthings:banana", nutrition: 4, saturation_modifier: 0.3 },
    FoodSpec { id: "livingthings:elephant", nutrition: 4, saturation_modifier: 0.6 },
    FoodSpec { id: "livingthings:cooked_elephant", nutrition: 7, saturation_modifier: 0.9 },
    FoodSpec { id: "livingthings:lion", nutrition: 3, saturation_modifier: 0.5 },
    FoodSpec { id: "livingthings:cooked_lion", nutrition: 6, saturation_modifier: 0.8 },
    FoodSpec { id: "livingthings:giraffe", nutrition: 3, saturation_modifier: 0.5 },
    FoodSpec { id: "livingthings:cooked_giraffe", nutrition: 6, saturation_modifier: 0.8 },
];

/// Cooking recipes (raw id -> cooked id).
pub const COOKABLE_PAIRS: &[(&str, &str)] = &[
    ("livingthings:crab", "livingthings:cooked_crab"),
    ("livingthings:ostrich", "livingthings:cooked_ostrich"),
    ("livingthings:elephant", "livingthings:cooked_elephant"),
    ("livingthings:lion", "livingthings:cooked_lion"),
    ("livingthings:giraffe", "livingthings:cooked_giraffe"),
];

/// Nether Knight named weapon lists (matching `NetherKnightConfig`).
pub const NETHER_KNIGHT_SWORDS: &[&str] = &[
    "Edge of Suffering",
    "Dragon's Curse",
    "The Soul Harvester",
    "Bloodseeker",
    "Soul Reaper",
    "Doomblade",
];

pub const NETHER_KNIGHT_AXES: &[&str] = &[
    "Demonic Soul Collector",
    "The Reaper's Scythe",
    "The Soul Reaper",
    "The Soul Collector",
];

/// Project link entries matching `ProjectLinks.java`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProjectLink {
    pub key: &'static str,
    pub message: &'static str,
    pub url: &'static str,
}

pub const PROJECT_LINKS: &[ProjectLink] = &[
    ProjectLink {
        key: "github",
        message: "Check out the source code on GitHub:",
        url: "https://github.com/tristankechlo/LivingThings",
    },
    ProjectLink {
        key: "issue",
        message: "If you found an issue, submit it here:",
        url: "https://github.com/tristankechlo/LivingThings/issues",
    },
    ProjectLink {
        key: "wiki",
        message: "The wiki can be found here:",
        url: "https://github.com/tristankechlo/Living-Things/wiki",
    },
    ProjectLink {
        key: "discord",
        message: "Join the Discord here:",
        url: "https://discord.gg/bhUaWhq",
    },
    ProjectLink {
        key: "curseforge",
        message: "Check out the CurseForge page here:",
        url: "https://curseforge.com/minecraft/mc-mods/living-things",
    },
    ProjectLink {
        key: "modrinth",
        message: "Check out the Modrinth page here:",
        url: "https://modrinth.com/mod/living-things",
    },
];

pub fn find_link(key: &str) -> Option<&'static ProjectLink> {
    PROJECT_LINKS.iter().find(|l| l.key == key)
}

/// Whether breaking a block drops a banana (matches `BlockEvents.onBlockBreak`).
pub fn should_drop_banana(
    block_drops_bananas: bool,
    is_creative_or_spectator: bool,
    has_silk_touch: bool,
    is_shears: bool,
    roll_unit: f64,
) -> bool {
    if !block_drops_bananas || is_creative_or_spectator || has_silk_touch || is_shears {
        return false;
    }
    roll_unit >= 0.0 && roll_unit < BANANA_DROP_CHANCE
}

/// Check if placing `placed` on `(below1, below2)` completes the Ancient Blaze summoning ritual.
pub fn is_ancient_blaze_ritual(placed: &str, below1: &str, below2: &str) -> bool {
    placed == "minecraft:jack_o_lantern"
        && below1 == "minecraft:glowstone"
        && below2 == "minecraft:glowstone"
}

/// Check if placing `placed` on `below1` completes the Baby Ender Dragon summoning ritual.
pub fn is_baby_ender_dragon_ritual(
    placed: &str,
    below1: &str,
    below1_axis: Option<&str>,
    has_ceiling: bool,
) -> bool {
    placed == "minecraft:dragon_egg"
        && below1 == "minecraft:purpur_pillar"
        && below1_axis == Some("y")
        && !has_ceiling
}

/// Compute the 10 lightning bolt ring coordinates around `(x, y - 1, z)` for the dragon ritual.
pub fn dragon_ritual_lightning_ring(pos: [i32; 3]) -> Vec<[f64; 3]> {
    let cx = f64::from(pos[0]);
    let y = f64::from(pos[1] - 1);
    let cz = f64::from(pos[2]);
    let n = DRAGON_RITUAL_LIGHTNING_COUNT as f64;
    (0..DRAGON_RITUAL_LIGHTNING_COUNT)
        .map(|i| {
            let angle = (i * 2) as f64 * PI / n;
            [
                cx + DRAGON_RITUAL_LIGHTNING_RADIUS * angle.cos(),
                y,
                cz + DRAGON_RITUAL_LIGHTNING_RADIUS * angle.sin(),
            ]
        })
        .collect()
}

/// Ostrich nest block state (`egg: bool`, `hatch: 0..=2`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NestState {
    pub has_egg: bool,
    pub hatch: u8,
}

impl NestState {
    pub const EMPTY: Self = Self { has_egg: false, hatch: 0 };

    pub fn from_props(egg: Option<&str>, hatch: Option<&str>) -> Self {
        let has_egg = egg == Some("true");
        let hatch = hatch
            .and_then(|s| s.parse::<u8>().ok())
            .map(|h| h.min(2))
            .unwrap_or(0);
        Self { has_egg, hatch }
    }

    pub fn egg_str(self) -> &'static str {
        if self.has_egg { "true" } else { "false" }
    }

    pub fn hatch_str(self) -> &'static str {
        match self.hatch {
            0 => "0",
            1 => "1",
            _ => "2",
        }
    }
}

/// Player right-click action on an Ostrich Nest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NestInteract {
    Pass,
    ShowGuide,
    InsertEgg,
    RemoveEgg,
}

/// Determine player interaction result on an Ostrich Nest (matches `OstrichNestBlock.useItemOn`).
pub fn nest_interact(state: NestState, held_item: Option<&str>) -> NestInteract {
    if held_item == Some(LEXICON_ITEM) {
        return NestInteract::ShowGuide;
    }
    if state.has_egg && held_item.is_none() {
        return NestInteract::RemoveEgg;
    }
    if !state.has_egg && held_item == Some(OSTRICH_EGG_ITEM) {
        return NestInteract::InsertEgg;
    }
    NestInteract::Pass
}

/// Result of a random tick on an Ostrich Nest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NestTickOutcome {
    pub next: NestState,
    pub cracked: bool,
    pub hatched: bool,
}

/// Compute normalized time of day in `[0.0, 1.0)` from world `day_time` ticks.
pub fn time_of_day_fraction(day_time: i64) -> f64 {
    // Vanilla: day_time 0 = 6:00 (0.25), 6000 = noon (0.50), 12000 = 18:00 (0.75).
    // Horizon/MC getTimeOfDay wraps tick%24000 shifted by -6000 / 24000.
    let wrapped = day_time.rem_euclid(24_000) as f64;
    let frac = (wrapped / 24_000.0) - 0.25;
    if frac < 0.0 { frac + 1.0 } else { frac }
}

/// Whether an ostrich egg can advance on a random tick (matches `OstrichNestBlock.canGrow`).
pub fn nest_can_grow(time_of_day: f64, roll_mod_175: u32) -> bool {
    (time_of_day > 0.6 && time_of_day < 0.7) || (roll_mod_175 % NEST_RANDOM_GROW_DENOMINATOR == 0)
}

/// Advance an Ostrich Nest state by one random tick.
pub fn tick_nest(state: NestState, time_of_day: f64, roll_mod_175: u32) -> NestTickOutcome {
    if !state.has_egg || !nest_can_grow(time_of_day, roll_mod_175) {
        return NestTickOutcome { next: state, cracked: false, hatched: false };
    }
    if state.hatch < 2 {
        NestTickOutcome {
            next: NestState { has_egg: true, hatch: state.hatch + 1 },
            cracked: true,
            hatched: false,
        }
    } else {
        NestTickOutcome {
            next: NestState::EMPTY,
            cracked: true,
            hatched: true,
        }
    }
}

/// Clean-room lexicon overview message.
pub fn lexicon_overview() -> String {
    format!(
        "Living Things Field Guide ({} mobs): Use /livingthings list to see all mobs, /livingthings info <id> for details, or /livingthings ritual for summoning guides.",
        ENTITIES.len()
    )
}

/// Clean-room lexicon description for a target ID (entity or `livingthings:ostrich_nest`).
pub fn lexicon_entry(raw_id: &str) -> Option<String> {
    let norm = normalize_mod_id(raw_id);
    if norm == OSTRICH_NEST_BLOCK {
        return Some(
            "Ostrich Nest: Right-click with an Ostrich Egg to incubate it, or with an empty hand to remove it. Eggs crack at hatch 0->1->2 and hatch a baby Ostrich during random ticks (faster at dusk).".to_string(),
        );
    }
    let spec = find_entity(&norm)?;
    let atk = spec
        .attack_damage
        .map(|d| format!(", {d:.0} ATK"))
        .unwrap_or_default();
    Some(format!("{} ({}): {} [{:.0} HP{}]", spec.display_name, spec.id, spec.summary, spec.health, atk))
}

/// Clean-room ritual guide summary.
pub fn ritual_guide() -> String {
    "Living Things Rituals: (1) Ancient Blaze — place a Jack o'Lantern atop 2 vertical Glowstone blocks. (2) Baby Ender Dragon — place a Dragon Egg atop a vertical Purpur Pillar (axis=y) in a dimension without a ceiling.".to_string()
}

/// Summary list of all 20 mobs.
pub fn entity_list_text() -> String {
    let names: Vec<&str> = ENTITIES.iter().map(|e| e.id.strip_prefix("livingthings:").unwrap_or(e.id)).collect();
    format!("Living Things mobs ({}): {}", names.len(), names.join(", "))
}

/// Small deterministic SplitMix64 PRNG for repeatable gameplay rolls.
#[derive(Clone, Debug)]
pub struct DeterministicRng {
    state: u64,
}

impl DeterministicRng {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Uniform float in `[0.0, 1.0)`.
    pub fn next_unit_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / ((1u64 << 53) as f64))
    }

    pub fn next_u32_mod(&mut self, modulus: u32) -> u32 {
        if modulus == 0 {
            return 0;
        }
        (self.next_u64() % u64::from(modulus)) as u32
    }
}

/// Dimension ceiling heuristic when host lacks a `has_ceiling` query.
pub fn dimension_has_ceiling(dimension_id: &str) -> bool {
    dimension_id == "minecraft:the_nether"
}

/// Natural biome spawn rule matching `com.tristankechlo.livingthings.config.entity.*Config`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BiomeSpawnRule {
    pub entity_id: &'static str,
    pub category: &'static str,
    pub weight: u32,
    pub min_count: u32,
    pub max_count: u32,
    pub biomes: &'static [&'static str],
}

/// All 24 biome spawn entries matching upstream Living Things config defaults.
pub const BIOME_SPAWN_RULES: &[BiomeSpawnRule] = &[
    BiomeSpawnRule {
        entity_id: "livingthings:crab",
        category: "creature",
        weight: 60,
        min_count: 5,
        max_count: 8,
        biomes: &["minecraft:river", "minecraft:beach", "minecraft:swamp", "minecraft:mangrove_swamp"],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:elephant",
        category: "creature",
        weight: 15,
        min_count: 3,
        max_count: 5,
        biomes: &["minecraft:savanna", "minecraft:savanna_plateau", "minecraft:windswept_savanna"],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:flamingo",
        category: "creature",
        weight: 26,
        min_count: 3,
        max_count: 6,
        biomes: &["minecraft:river", "minecraft:swamp"],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:giraffe",
        category: "creature",
        weight: 15,
        min_count: 3,
        max_count: 5,
        biomes: &["minecraft:savanna", "minecraft:savanna_plateau", "minecraft:windswept_savanna"],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:koala",
        category: "creature",
        weight: 50,
        min_count: 3,
        max_count: 8,
        biomes: &["minecraft:jungle", "minecraft:sparse_jungle"],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:koala",
        category: "creature",
        weight: 25,
        min_count: 3,
        max_count: 8,
        biomes: &["minecraft:bamboo_jungle"],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:koala",
        category: "creature",
        weight: 10,
        min_count: 3,
        max_count: 8,
        biomes: &["minecraft:savanna_plateau"],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:lion",
        category: "creature",
        weight: 12,
        min_count: 2,
        max_count: 4,
        biomes: &["minecraft:savanna", "minecraft:savanna_plateau", "minecraft:windswept_savanna"],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:mantaray",
        category: "water_ambient",
        weight: 12,
        min_count: 2,
        max_count: 5,
        biomes: &[
            "minecraft:ocean", "minecraft:deep_ocean", "minecraft:frozen_ocean",
            "minecraft:deep_frozen_ocean", "minecraft:cold_ocean", "minecraft:deep_cold_ocean",
            "minecraft:warm_ocean", "minecraft:lukewarm_ocean", "minecraft:deep_lukewarm_ocean",
            "minecraft:river",
        ],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:monkey",
        category: "creature",
        weight: 50,
        min_count: 4,
        max_count: 7,
        biomes: &["minecraft:jungle", "minecraft:windswept_savanna", "minecraft:sparse_jungle"],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:monkey",
        category: "creature",
        weight: 25,
        min_count: 4,
        max_count: 7,
        biomes: &["minecraft:bamboo_jungle"],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:ostrich",
        category: "creature",
        weight: 15,
        min_count: 3,
        max_count: 5,
        biomes: &["minecraft:savanna", "minecraft:savanna_plateau", "minecraft:windswept_savanna"],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:owl",
        category: "creature",
        weight: 22,
        min_count: 3,
        max_count: 6,
        biomes: &[
            "minecraft:forest", "minecraft:birch_forest", "minecraft:old_growth_birch_forest",
            "minecraft:dark_forest", "minecraft:flower_forest", "minecraft:wooded_badlands",
            "minecraft:taiga", "minecraft:old_growth_pine_taiga", "minecraft:old_growth_spruce_taiga",
            "minecraft:cherry_grove",
        ],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:peacock",
        category: "creature",
        weight: 15,
        min_count: 3,
        max_count: 5,
        biomes: &["minecraft:savanna", "minecraft:savanna_plateau", "minecraft:windswept_savanna"],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:peacock",
        category: "creature",
        weight: 50,
        min_count: 4,
        max_count: 7,
        biomes: &["minecraft:jungle", "minecraft:windswept_savanna", "minecraft:sparse_jungle"],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:peacock",
        category: "creature",
        weight: 25,
        min_count: 4,
        max_count: 7,
        biomes: &["minecraft:bamboo_jungle"],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:penguin",
        category: "creature",
        weight: 12,
        min_count: 3,
        max_count: 6,
        biomes: &["minecraft:snowy_plains", "minecraft:snowy_slopes", "minecraft:snowy_beach"],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:penguin",
        category: "creature",
        weight: 15,
        min_count: 3,
        max_count: 6,
        biomes: &["minecraft:snowy_taiga"],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:raccoon",
        category: "creature",
        weight: 16,
        min_count: 2,
        max_count: 5,
        biomes: &[
            "minecraft:plains", "minecraft:forest", "minecraft:birch_forest",
            "minecraft:old_growth_birch_forest", "minecraft:sunflower_plains",
            "minecraft:dark_forest", "minecraft:flower_forest", "minecraft:cherry_grove",
        ],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:seahorse",
        category: "water_ambient",
        weight: 19,
        min_count: 4,
        max_count: 7,
        biomes: &[
            "minecraft:warm_ocean", "minecraft:lukewarm_ocean", "minecraft:deep_lukewarm_ocean",
            "minecraft:ocean", "minecraft:deep_ocean",
        ],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:shark",
        category: "water_creature",
        weight: 13,
        min_count: 2,
        max_count: 3,
        biomes: &[
            "minecraft:ocean", "minecraft:deep_ocean", "minecraft:frozen_ocean",
            "minecraft:deep_frozen_ocean", "minecraft:cold_ocean", "minecraft:deep_cold_ocean",
            "minecraft:warm_ocean", "minecraft:lukewarm_ocean", "minecraft:deep_lukewarm_ocean",
        ],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:shroomie",
        category: "creature",
        weight: 20,
        min_count: 5,
        max_count: 7,
        biomes: &["minecraft:mushroom_fields"],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:snail",
        category: "creature",
        weight: 12,
        min_count: 3,
        max_count: 5,
        biomes: &[
            "minecraft:plains", "minecraft:sunflower_plains", "minecraft:swamp",
            "minecraft:forest", "minecraft:birch_forest", "minecraft:flower_forest",
            "minecraft:river", "minecraft:cherry_grove",
        ],
    },
    BiomeSpawnRule {
        entity_id: "livingthings:snail",
        category: "creature",
        weight: 10,
        min_count: 4,
        max_count: 6,
        biomes: &["minecraft:mushroom_fields"],
    },
];

/// Return matching natural spawn rules for `(category, biome)`.
pub fn potential_spawns_for(category: &str, biome: &str) -> Vec<&'static BiomeSpawnRule> {
    BIOME_SPAWN_RULES
        .iter()
        .filter(|r| r.category == category && r.biomes.contains(&biome))
        .collect()
}

/// Ancient Blaze combat state (matches `AncientBlazeEntity` synched data).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AncientBlazeState {
    pub charging_ticks: i32,
    pub fireball_hits: u8,
}

impl AncientBlazeState {
    pub fn newly_summoned() -> Self {
        Self {
            charging_ticks: ANCIENT_BLAZE_CHARGING_TICKS,
            fireball_hits: 0,
        }
    }

    pub fn tick(&mut self) {
        if self.charging_ticks > 0 {
            self.charging_ticks -= 1;
        }
    }
}

/// Outcome of evaluating an incoming hit on an Ancient Blaze.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AncientBlazeHit {
    Allow,
    CancelCharging,
    CancelFireballShield,
    CancelRangedDeflect,
}

/// Damage types that bypass invulnerability in vanilla 26.x.
pub fn damage_bypasses_invulnerability(damage_type: &str) -> bool {
    matches!(
        damage_type,
        "minecraft:out_of_world" | "minecraft:generic_kill" | "minecraft:generic_out_of_world"
    )
}

/// Evaluate `AncientBlazeEntity.hurt(source, amount)` rules deterministically.
pub fn evaluate_ancient_blaze_hit(
    state: &mut AncientBlazeState,
    damage_type: &str,
    is_direct: bool,
    is_player_large_fireball: bool,
    roll_mod_4: u32,
) -> AncientBlazeHit {
    if damage_bypasses_invulnerability(damage_type) {
        return AncientBlazeHit::Allow;
    }
    if state.charging_ticks > 0 {
        return AncientBlazeHit::CancelCharging;
    }
    if is_player_large_fireball {
        if state.fireball_hits < ANCIENT_BLAZE_LARGE_FIREBALL_AMOUNT {
            state.fireball_hits += 1;
            return AncientBlazeHit::CancelFireballShield;
        }
        return AncientBlazeHit::Allow;
    }
    if !is_direct && roll_mod_4 % 4 == 0 {
        return AncientBlazeHit::CancelRangedDeflect;
    }
    AncientBlazeHit::Allow
}

/// Named enchanted weapon specification matching `NetherKnightEntity`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnightWeapon {
    pub item_id: &'static str,
    pub custom_name: &'static str,
    pub enchantments: Vec<(&'static str, i32)>,
}

/// Roll Nether Knight's mainhand + offhand weapons matching `createMainHandItem`/`createOffHandItem`.
/// Returns `(mainhand, offhand)` with 50/50 sword/axe hand swap.
pub fn roll_nether_knight_loadout(rng: &mut DeterministicRng) -> (KnightWeapon, KnightWeapon) {
    let swap = rng.next_u32_mod(2) == 0;
    let sword = roll_knight_sword(rng);
    let axe = roll_knight_axe(rng);
    if swap { (sword, axe) } else { (axe, sword) }
}

fn roll_knight_sword(rng: &mut DeterministicRng) -> KnightWeapon {
    if rng.next_u32_mod(1000) == 0 {
        KnightWeapon {
            item_id: "minecraft:netherite_sword",
            custom_name: "Buecher_wurm's Butter Knife",
            enchantments: vec![
                ("minecraft:sharpness", 4 + rng.next_u32_mod(6) as i32),
                ("minecraft:fire_aspect", 1 + rng.next_u32_mod(2) as i32),
                ("minecraft:knockback", 1 + rng.next_u32_mod(2) as i32),
                ("minecraft:unbreaking", 1 + rng.next_u32_mod(3) as i32),
                ("minecraft:looting", 1),
            ],
        }
    } else {
        let name = NETHER_KNIGHT_SWORDS[rng.next_u32_mod(NETHER_KNIGHT_SWORDS.len() as u32) as usize];
        KnightWeapon {
            item_id: "minecraft:netherite_sword",
            custom_name: name,
            enchantments: vec![
                ("minecraft:sharpness", 2 + rng.next_u32_mod(3) as i32),
                ("minecraft:looting", 1),
            ],
        }
    }
}

fn roll_knight_axe(rng: &mut DeterministicRng) -> KnightWeapon {
    if rng.next_u32_mod(1000) == 0 {
        KnightWeapon {
            item_id: "minecraft:netherite_axe",
            custom_name: "Buecher_wurm's War Axe",
            enchantments: vec![
                ("minecraft:mending", 1),
                ("minecraft:efficiency", 3 + rng.next_u32_mod(3) as i32),
                ("minecraft:sharpness", 2),
            ],
        }
    } else {
        let name = NETHER_KNIGHT_AXES[rng.next_u32_mod(NETHER_KNIGHT_AXES.len() as u32) as usize];
        KnightWeapon {
            item_id: "minecraft:netherite_axe",
            custom_name: name,
            enchantments: vec![
                ("minecraft:efficiency", 1 + rng.next_u32_mod(3) as i32),
                ("minecraft:sharpness", 2),
            ],
        }
    }
}

/// Whether a Nether Knight weapon drops on death (15% chance per hand).
pub fn should_drop_knight_weapon(roll_unit: f64) -> bool {
    roll_unit >= 0.0 && roll_unit < NETHER_KNIGHT_WEAPON_DROP_CHANCE
}

/// Durability damage applied to a dropped Nether Knight weapon (`500 + next_int(500)`).
pub fn knight_weapon_drop_damage(roll_mod_500: u32) -> u32 {
    500 + (roll_mod_500 % 500)
}

/// Shroomie mushroom drop item matching `ShroomieConfig` (`colorBrownWeight=50, colorRedWeight=50`).
pub fn shroomie_mushroom_for_roll(roll_mod_100: u32) -> &'static str {
    if roll_mod_100 % 100 < 50 {
        "minecraft:brown_mushroom"
    } else {
        "minecraft:red_mushroom"
    }
}
