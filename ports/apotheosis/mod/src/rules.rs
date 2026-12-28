//! Pure domain rules for Apotheosis (`apotheosis`).
//!
//! Zero Horizon types; unit-tested standalone in `tests/logic/`.
//! Every weight, cost, color, and tier augment mirrors Apotheosis 8.9.0's data model.

pub const MOD_ID: &str = "apotheosis";

/// Validate a Horizon resource identifier path/id segment.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

// ---------------------------------------------------------------------------
// Deterministic PRNG (SplitMix64) — reproducible across server/tests
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rng(pub u64);

impl Rng {
    pub fn from_seed(seed: u64) -> Self {
        Self(seed.wrapping_add(0x9E37_79B9_7F4A_7C15))
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform float in `[0.0, 1.0)`.
    pub fn next_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u32 << 24) as f32)
    }

    /// Inclusive integer range `[min, max]`.
    pub fn range_u32(&mut self, min: u32, max: u32) -> u32 {
        if min >= max {
            return min;
        }
        let span = (max - min + 1) as u64;
        min + (self.next_u64() % span) as u32
    }

    /// Float in `[min, max]`.
    pub fn range_f32(&mut self, min: f32, max: f32) -> f32 {
        if min >= max {
            return min;
        }
        min + (max - min) * self.next_f32()
    }
}

// ---------------------------------------------------------------------------
// Catalog constants matching Apoth$Blocks & Apoth$Items
// ---------------------------------------------------------------------------

pub const BLOCKS: &[&str] = &[
    "boss_spawner",
    "simple_reforging_table",
    "reforging_table",
    "salvaging_table",
    "gem_cutting_table",
    "augmenting_table",
    "gem_case",
    "ender_gem_case",
];

pub const NON_BLOCK_ITEMS: &[&str] = &[
    "mysterious_scrap_metal",
    "timeworn_fabric",
    "luminous_crystal_shard",
    "arcane_sands",
    "godforged_pearl",
    "god_fused_pearl",
    "gem_dust",
    "gem_fused_slate",
    "sigil_of_socketing",
    "sigil_of_withdrawal",
    "sigil_of_rebirth",
    "sigil_of_enhancement",
    "sigil_of_unnaming",
    "sigil_of_malice",
    "sigil_of_supremacy",
    "boss_summoner",
    "gem",
    "potion_charm",
    "iron_upgrade_smithing_template",
    "gold_upgrade_smithing_template",
    "diamond_upgrade_smithing_template",
    "music_disc_flash",
    "music_disc_glimmer",
    "music_disc_shimmer",
    "spawner_chain",
    "spawner_rune",
    "infused_spawner_rune",
    "frontier_spawner_upgrade_rune",
    "ascent_spawner_upgrade_rune",
    "summit_spawner_upgrade_rune",
    "pinnacle_spawner_upgrade_rune",
    "spawn_range_spawner_rune",
    "redstone_control_spawner_rune",
    "ignore_light_spawner_rune",
    "initial_health_spawner_rune",
    "silent_spawner_rune",
    "youthful_spawner_rune",
    "burning_spawner_rune",
    "no_ai_spawner_rune",
    "ignore_conditions_spawner_rune",
    "ignore_players_spawner_rune",
    "echoing_spawner_rune",
];

// ---------------------------------------------------------------------------
// World Tiers & Tier Augments
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WorldTier {
    Haven = 0,
    Frontier = 1,
    Ascent = 2,
    Summit = 3,
    Pinnacle = 4,
}

impl WorldTier {
    pub const ALL: [WorldTier; 5] = [
        WorldTier::Haven,
        WorldTier::Frontier,
        WorldTier::Ascent,
        WorldTier::Summit,
        WorldTier::Pinnacle,
    ];

    pub fn id(self) -> &'static str {
        match self {
            WorldTier::Haven => "haven",
            WorldTier::Frontier => "frontier",
            WorldTier::Ascent => "ascent",
            WorldTier::Summit => "summit",
            WorldTier::Pinnacle => "pinnacle",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            WorldTier::Haven => "Haven",
            WorldTier::Frontier => "Frontier",
            WorldTier::Ascent => "Ascent",
            WorldTier::Summit => "Summit",
            WorldTier::Pinnacle => "Pinnacle",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        let low = s.trim().to_ascii_lowercase();
        let key = low.strip_prefix("apotheosis:").unwrap_or(&low);
        match key {
            "haven" => Some(Self::Haven),
            "frontier" => Some(Self::Frontier),
            "ascent" => Some(Self::Ascent),
            "summit" => Some(Self::Summit),
            "pinnacle" => Some(Self::Pinnacle),
            _ => None,
        }
    }

    pub fn next(self) -> Option<Self> {
        match self {
            Self::Haven => Some(Self::Frontier),
            Self::Frontier => Some(Self::Ascent),
            Self::Ascent => Some(Self::Summit),
            Self::Summit => Some(Self::Pinnacle),
            Self::Pinnacle => None,
        }
    }

    /// Exact monster & player augments from `data/apotheosis/tier_augments/*.json`.
    pub fn augments(self) -> TierAugments {
        match self {
            Self::Haven => TierAugments {
                monster_armor: 0.0,
                monster_armor_toughness: 0.0,
                monster_armor_pierce: 0.0,
                monster_prot_pierce: 0.0,
                monster_physical_reduction: 0.0,
                monster_magic_reduction: 0.0,
                player_xp_mult_bonus: 0.0,
                player_luck_mult_bonus: 0.0,
                player_max_eterna_delta: -70.0,
            },
            Self::Frontier => TierAugments {
                monster_armor: 4.0,
                monster_armor_toughness: 0.0,
                monster_armor_pierce: 0.0,
                monster_prot_pierce: 0.0,
                monster_physical_reduction: 0.0,
                monster_magic_reduction: 0.0,
                player_xp_mult_bonus: 0.35,
                player_luck_mult_bonus: 0.20,
                player_max_eterna_delta: -55.0,
            },
            Self::Ascent => TierAugments {
                monster_armor: 8.0,
                monster_armor_toughness: 0.0,
                monster_armor_pierce: 5.0,
                monster_prot_pierce: 0.0,
                monster_physical_reduction: 0.0,
                monster_magic_reduction: 0.0,
                player_xp_mult_bonus: 0.55,
                player_luck_mult_bonus: 0.30,
                player_max_eterna_delta: -40.0,
            },
            Self::Summit => TierAugments {
                monster_armor: 12.0,
                monster_armor_toughness: 10.0,
                monster_armor_pierce: 15.0,
                monster_prot_pierce: 10.0,
                monster_physical_reduction: 0.15,
                monster_magic_reduction: 0.15,
                player_xp_mult_bonus: 0.75,
                player_luck_mult_bonus: 0.50,
                player_max_eterna_delta: -25.0,
            },
            Self::Pinnacle => TierAugments {
                monster_armor: 16.0,
                monster_armor_toughness: 20.0,
                monster_armor_pierce: 25.0,
                monster_prot_pierce: 20.0,
                monster_physical_reduction: 0.25,
                monster_magic_reduction: 0.25,
                player_xp_mult_bonus: 1.25,
                player_luck_mult_bonus: 1.00,
                player_max_eterna_delta: 0.0,
            },
        }
    }

    /// Base chance for a slain hostile mob to drop an Apotheosis gem.
    pub fn gem_drop_chance(self) -> f32 {
        match self {
            Self::Haven => 0.04,
            Self::Frontier => 0.07,
            Self::Ascent => 0.10,
            Self::Summit => 0.14,
            Self::Pinnacle => 0.20,
        }
    }

    /// Base chance for a slain hostile mob to drop an affix item.
    pub fn affix_drop_chance(self) -> f32 {
        match self {
            Self::Haven => 0.05,
            Self::Frontier => 0.08,
            Self::Ascent => 0.12,
            Self::Summit => 0.16,
            Self::Pinnacle => 0.22,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TierAugments {
    pub monster_armor: f64,
    pub monster_armor_toughness: f64,
    pub monster_armor_pierce: f64,
    pub monster_prot_pierce: f64,
    pub monster_physical_reduction: f32,
    pub monster_magic_reduction: f32,
    pub player_xp_mult_bonus: f64,
    pub player_luck_mult_bonus: f64,
    pub player_max_eterna_delta: f64,
}

// ---------------------------------------------------------------------------
// Rarity System
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rarity {
    Common = 0,
    Uncommon = 1,
    Rare = 2,
    Epic = 3,
    Mythic = 4,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeightEntry {
    pub weight: f32,
    pub quality: f32,
}

impl WeightEntry {
    pub const fn new(weight: f32, quality: f32) -> Self {
        Self { weight, quality }
    }

    /// Effective weight given player luck (`weight + quality * luck`, clamped >= 0).
    pub fn effective(self, luck: f32) -> f32 {
        (self.weight + self.quality * luck.max(0.0)).max(0.0)
    }
}

impl Rarity {
    pub const ALL: [Rarity; 5] = [
        Rarity::Common,
        Rarity::Uncommon,
        Rarity::Rare,
        Rarity::Epic,
        Rarity::Mythic,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Common => "apotheosis:common",
            Self::Uncommon => "apotheosis:uncommon",
            Self::Rare => "apotheosis:rare",
            Self::Epic => "apotheosis:epic",
            Self::Mythic => "apotheosis:mythic",
        }
    }

    pub fn short_id(self) -> &'static str {
        match self {
            Self::Common => "common",
            Self::Uncommon => "uncommon",
            Self::Rare => "rare",
            Self::Epic => "epic",
            Self::Mythic => "mythic",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Common => "Common",
            Self::Uncommon => "Uncommon",
            Self::Rare => "Rare",
            Self::Epic => "Epic",
            Self::Mythic => "Mythic",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        let low = s.trim().to_ascii_lowercase();
        let key = low.strip_prefix("apotheosis:").unwrap_or(&low);
        match key {
            "common" => Some(Self::Common),
            "uncommon" => Some(Self::Uncommon),
            "rare" => Some(Self::Rare),
            "epic" => Some(Self::Epic),
            "mythic" => Some(Self::Mythic),
            _ => None,
        }
    }

    /// Packed RGB color matching `data/apotheosis/rarities/*.json`.
    pub fn color_rgb(self) -> u32 {
        match self {
            Self::Common => 0x808080,
            Self::Uncommon => 0x33FF33,
            Self::Rare => 0x5555FF,
            Self::Epic => 0xBB00BB,
            Self::Mythic => 0xED7014,
        }
    }

    /// Packed RGBA color for Horizon tooltips (`0xRRGGBBAA`).
    pub fn color_rgba(self) -> u32 {
        (self.color_rgb() << 8) | 0xFF
    }

    pub fn sort_index(self) -> u32 {
        match self {
            Self::Common => 300,
            Self::Uncommon => 400,
            Self::Rare => 500,
            Self::Epic => 600,
            Self::Mythic => 700,
        }
    }

    pub fn material_id(self) -> &'static str {
        match self {
            Self::Common => "apotheosis:mysterious_scrap_metal",
            Self::Uncommon => "apotheosis:timeworn_fabric",
            Self::Rare => "apotheosis:luminous_crystal_shard",
            Self::Epic => "apotheosis:arcane_sands",
            Self::Mythic => "apotheosis:godforged_pearl",
        }
    }

    /// Exact weights from `data/apotheosis/rarities/*.json`.
    pub fn weight(self, tier: WorldTier) -> WeightEntry {
        match (self, tier) {
            (Self::Common, WorldTier::Haven) => WeightEntry::new(600.0, 0.0),
            (Self::Common, WorldTier::Frontier) => WeightEntry::new(290.0, 0.0),
            (Self::Common, WorldTier::Ascent) => WeightEntry::new(100.0, 0.0),
            (Self::Common, WorldTier::Summit | WorldTier::Pinnacle) => WeightEntry::new(0.0, 0.0),

            (Self::Uncommon, WorldTier::Haven) => WeightEntry::new(360.0, 2.5),
            (Self::Uncommon, WorldTier::Frontier) => WeightEntry::new(600.0, 0.0),
            (Self::Uncommon, WorldTier::Ascent) => WeightEntry::new(300.0, 0.0),
            (Self::Uncommon, WorldTier::Summit) => WeightEntry::new(120.0, 0.0),
            (Self::Uncommon, WorldTier::Pinnacle) => WeightEntry::new(0.0, 0.0),

            (Self::Rare, WorldTier::Haven) => WeightEntry::new(40.0, 5.0),
            (Self::Rare, WorldTier::Frontier) => WeightEntry::new(100.0, 5.0),
            (Self::Rare, WorldTier::Ascent) => WeightEntry::new(500.0, 2.5),
            (Self::Rare, WorldTier::Summit) => WeightEntry::new(290.0, 2.5),
            (Self::Rare, WorldTier::Pinnacle) => WeightEntry::new(100.0, 0.0),

            (Self::Epic, WorldTier::Haven) => WeightEntry::new(0.0, 0.0),
            (Self::Epic, WorldTier::Frontier) => WeightEntry::new(10.0, 0.0),
            (Self::Epic, WorldTier::Ascent) => WeightEntry::new(100.0, 5.0),
            (Self::Epic, WorldTier::Summit) => WeightEntry::new(540.0, 5.0),
            (Self::Epic, WorldTier::Pinnacle) => WeightEntry::new(650.0, 2.5),

            (Self::Mythic, WorldTier::Haven | WorldTier::Frontier | WorldTier::Ascent) => {
                WeightEntry::new(0.0, 0.0)
            }
            (Self::Mythic, WorldTier::Summit) => WeightEntry::new(50.0, 5.0),
            (Self::Mythic, WorldTier::Pinnacle) => WeightEntry::new(250.0, 10.0),
        }
    }

    pub fn roll(tier: WorldTier, luck: f32, rng: &mut Rng) -> Self {
        let mut total = 0.0f32;
        let mut ws = [0.0f32; 5];
        for (i, r) in Self::ALL.iter().enumerate() {
            let w = r.weight(tier).effective(luck);
            ws[i] = w;
            total += w;
        }
        if total <= 0.0 {
            return Self::Common;
        }
        let mut pick = rng.next_f32() * total;
        for (i, w) in ws.iter().enumerate() {
            pick -= *w;
            if pick <= 0.0 {
                return Self::ALL[i];
            }
        }
        Self::ALL[4]
    }

    /// Exact reforging costs from `data/apotheosis/recipe/reforging/*.json`.
    pub fn reforge_cost(self) -> ReforgeCost {
        match self {
            Self::Common => ReforgeCost {
                level_cost: 2,
                material_cost: 1,
                sigil_cost: 0,
                allowed_on_simple: true,
            },
            Self::Uncommon => ReforgeCost {
                level_cost: 5,
                material_cost: 2,
                sigil_cost: 1,
                allowed_on_simple: true,
            },
            Self::Rare => ReforgeCost {
                level_cost: 15,
                material_cost: 2,
                sigil_cost: 2,
                allowed_on_simple: true,
            },
            Self::Epic => ReforgeCost {
                level_cost: 30,
                material_cost: 2,
                sigil_cost: 4,
                allowed_on_simple: false,
            },
            Self::Mythic => ReforgeCost {
                level_cost: 50,
                material_cost: 3,
                sigil_cost: 5,
                allowed_on_simple: false,
            },
        }
    }

    /// Upgrade to next rarity (for Sigil of Supremacy / Malice), if any.
    pub fn next(self) -> Option<Self> {
        match self {
            Self::Common => Some(Self::Uncommon),
            Self::Uncommon => Some(Self::Rare),
            Self::Rare => Some(Self::Epic),
            Self::Epic => Some(Self::Mythic),
            Self::Mythic => None,
        }
    }

    /// Minimum and maximum salvage material drops from `data/apotheosis/recipe/salvaging/affix_item/*.json`.
    pub fn salvage_range(self) -> (u32, u32) {
        (1, 4)
    }

    /// Stat/effect/ability/socket rules mirroring `data/apotheosis/rarities/*.json`.
    pub fn generation_rules(self) -> RarityRules {
        match self {
            Self::Common => RarityRules {
                stat_count: 1,
                extra_stat_chance: 0.25,
                basic_effect_count: 0,
                extra_basic_effect_chance: 0.0,
                ability_count: 0,
                socket_min: 0,
                socket_max: 0,
                durability_bonus: None,
            },
            Self::Uncommon => RarityRules {
                stat_count: 2,
                extra_stat_chance: 0.0,
                basic_effect_count: 0,
                extra_basic_effect_chance: 0.50,
                ability_count: 0,
                socket_min: 0,
                socket_max: 1,
                durability_bonus: None,
            },
            Self::Rare => RarityRules {
                stat_count: 2,
                extra_stat_chance: 0.0,
                basic_effect_count: 1,
                extra_basic_effect_chance: 0.35,
                ability_count: 0,
                socket_min: 0,
                socket_max: 2,
                durability_bonus: Some((0.10, 0.25)),
            },
            Self::Epic => RarityRules {
                stat_count: 3,
                extra_stat_chance: 0.0,
                basic_effect_count: 1,
                extra_basic_effect_chance: 0.25,
                ability_count: 1,
                socket_min: 1,
                socket_max: 3,
                durability_bonus: Some((0.25, 0.55)),
            },
            Self::Mythic => RarityRules {
                stat_count: 4,
                extra_stat_chance: 0.0,
                basic_effect_count: 2,
                extra_basic_effect_chance: 0.0,
                ability_count: 1,
                socket_min: 1,
                socket_max: 4,
                durability_bonus: Some((0.45, 0.75)),
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReforgeCost {
    pub level_cost: u32,
    pub material_cost: u32,
    pub sigil_cost: u32,
    pub allowed_on_simple: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RarityRules {
    pub stat_count: usize,
    pub extra_stat_chance: f32,
    pub basic_effect_count: usize,
    pub extra_basic_effect_chance: f32,
    pub ability_count: usize,
    pub socket_min: u32,
    pub socket_max: u32,
    pub durability_bonus: Option<(f32, f32)>,
}

// ---------------------------------------------------------------------------
// Gem Purity & Gem Cutting
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Purity {
    Cracked = 0,
    Chipped = 1,
    Flawed = 2,
    Normal = 3,
    Flawless = 4,
    Perfect = 5,
}

impl Purity {
    pub const ALL: [Purity; 6] = [
        Purity::Cracked,
        Purity::Chipped,
        Purity::Flawed,
        Purity::Normal,
        Purity::Flawless,
        Purity::Perfect,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Cracked => "cracked",
            Self::Chipped => "chipped",
            Self::Flawed => "flawed",
            Self::Normal => "normal",
            Self::Flawless => "flawless",
            Self::Perfect => "perfect",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Cracked => "Cracked",
            Self::Chipped => "Chipped",
            Self::Flawed => "Flawed",
            Self::Normal => "Normal",
            Self::Flawless => "Flawless",
            Self::Perfect => "Perfect",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "cracked" => Some(Self::Cracked),
            "chipped" => Some(Self::Chipped),
            "flawed" => Some(Self::Flawed),
            "normal" => Some(Self::Normal),
            "flawless" => Some(Self::Flawless),
            "perfect" => Some(Self::Perfect),
            _ => None,
        }
    }

    pub fn next(self) -> Option<Self> {
        match self {
            Self::Cracked => Some(Self::Chipped),
            Self::Chipped => Some(Self::Flawed),
            Self::Flawed => Some(Self::Normal),
            Self::Normal => Some(Self::Flawless),
            Self::Flawless => Some(Self::Perfect),
            Self::Perfect => None,
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }

    /// Exact gem purity weights from `data/apotheosis/purity_weights/weights.json`.
    pub fn weight(self, tier: WorldTier) -> WeightEntry {
        match (self, tier) {
            (Self::Cracked, WorldTier::Haven) => WeightEntry::new(550.0, 0.0),
            (Self::Chipped, WorldTier::Haven) => WeightEntry::new(410.0, 2.5),
            (Self::Flawed, WorldTier::Haven) => WeightEntry::new(40.0, 5.0),
            (Self::Normal | Self::Flawless | Self::Perfect, WorldTier::Haven) => {
                WeightEntry::new(0.0, 0.0)
            }

            (Self::Cracked, WorldTier::Frontier) => WeightEntry::new(230.0, 0.0),
            (Self::Chipped, WorldTier::Frontier) => WeightEntry::new(540.0, 0.0),
            (Self::Flawed, WorldTier::Frontier) => WeightEntry::new(180.0, 2.5),
            (Self::Normal, WorldTier::Frontier) => WeightEntry::new(50.0, 1.0),
            (Self::Flawless | Self::Perfect, WorldTier::Frontier) => WeightEntry::new(0.0, 0.0),

            (Self::Cracked, WorldTier::Ascent) => WeightEntry::new(20.0, 0.0),
            (Self::Chipped, WorldTier::Ascent) => WeightEntry::new(250.0, 0.0),
            (Self::Flawed, WorldTier::Ascent) => WeightEntry::new(560.0, 2.5),
            (Self::Normal, WorldTier::Ascent) => WeightEntry::new(160.0, 5.0),
            (Self::Flawless, WorldTier::Ascent) => WeightEntry::new(10.0, 1.0),
            (Self::Perfect, WorldTier::Ascent) => WeightEntry::new(0.0, 0.0),

            (Self::Cracked, WorldTier::Summit) => WeightEntry::new(0.0, 0.0),
            (Self::Chipped, WorldTier::Summit) => WeightEntry::new(80.0, 0.0),
            (Self::Flawed, WorldTier::Summit) => WeightEntry::new(310.0, 2.5),
            (Self::Normal, WorldTier::Summit) => WeightEntry::new(580.0, 5.0),
            (Self::Flawless, WorldTier::Summit) => WeightEntry::new(20.0, 5.0),
            (Self::Perfect, WorldTier::Summit) => WeightEntry::new(10.0, 0.0),

            (Self::Cracked | Self::Chipped, WorldTier::Pinnacle) => WeightEntry::new(0.0, 0.0),
            (Self::Flawed, WorldTier::Pinnacle) => WeightEntry::new(100.0, 0.0),
            (Self::Normal, WorldTier::Pinnacle) => WeightEntry::new(330.0, 0.0),
            (Self::Flawless, WorldTier::Pinnacle) => WeightEntry::new(470.0, 0.0),
            (Self::Perfect, WorldTier::Pinnacle) => WeightEntry::new(100.0, 5.0),
        }
    }

    pub fn roll(tier: WorldTier, min_purity: Purity, luck: f32, rng: &mut Rng) -> Self {
        let mut total = 0.0f32;
        let mut ws = [0.0f32; 6];
        for (i, p) in Self::ALL.iter().enumerate() {
            let w = if *p >= min_purity {
                p.weight(tier).effective(luck)
            } else {
                0.0
            };
            ws[i] = w;
            total += w;
        }
        if total <= 0.0 {
            return min_purity;
        }
        let mut pick = rng.next_f32() * total;
        for (i, w) in ws.iter().enumerate() {
            pick -= *w;
            if pick <= 0.0 {
                return Self::ALL[i];
            }
        }
        Self::Perfect
    }

    /// Exact gem dust salvage yields from `data/apotheosis/recipe/salvaging/gems/*.json`.
    pub fn salvage_dust_range(self) -> (u32, u32) {
        match self {
            Self::Cracked => (1, 2),
            Self::Chipped => (1, 3),
            Self::Flawed => (2, 4),
            Self::Normal => (3, 5),
            Self::Flawless => (4, 7),
            Self::Perfect => (5, 10),
        }
    }

    /// Exact purity upgrade recipe costs from `data/apotheosis/recipe/gem_cutting/*.json`.
    pub fn upgrade_cost(self) -> Option<PurityUpgradeCost> {
        match self {
            Self::Cracked => Some(PurityUpgradeCost {
                gem_dust: 1,
                materials: &[(Rarity::Common, 3), (Rarity::Uncommon, 1)],
            }),
            Self::Chipped => Some(PurityUpgradeCost {
                gem_dust: 3,
                materials: &[
                    (Rarity::Common, 9),
                    (Rarity::Uncommon, 3),
                    (Rarity::Rare, 1),
                ],
            }),
            Self::Flawed => Some(PurityUpgradeCost {
                gem_dust: 5,
                materials: &[
                    (Rarity::Common, 27),
                    (Rarity::Uncommon, 9),
                    (Rarity::Rare, 3),
                    (Rarity::Epic, 1),
                ],
            }),
            Self::Normal => Some(PurityUpgradeCost {
                gem_dust: 7,
                materials: &[
                    (Rarity::Uncommon, 27),
                    (Rarity::Rare, 9),
                    (Rarity::Epic, 3),
                    (Rarity::Mythic, 1),
                ],
            }),
            Self::Flawless => Some(PurityUpgradeCost {
                gem_dust: 9,
                materials: &[(Rarity::Rare, 27), (Rarity::Epic, 9), (Rarity::Mythic, 3)],
            }),
            Self::Perfect => None,
        }
    }

    /// Color tint for tooltips.
    pub fn color_rgba(self) -> u32 {
        match self {
            Self::Cracked => 0x8080_80FF,
            Self::Chipped => 0xAAFF_AAFF,
            Self::Flawed => 0x55FF_55FF,
            Self::Normal => 0x55AA_FFFF,
            Self::Flawless => 0xDD55_FFFF,
            Self::Perfect => 0xFFAA_00FF,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PurityUpgradeCost {
    pub gem_dust: u32,
    pub materials: &'static [(Rarity, u32)],
}

// ---------------------------------------------------------------------------
// Loot Categories
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LootCategory {
    MeleeWeapon,
    HeavyWeapon,
    Breaker,
    Bow,
    Crossbow,
    Trident,
    Shield,
    Helmet,
    Chestplate,
    Leggings,
    Boots,
    Shears,
}

impl LootCategory {
    pub fn id(self) -> &'static str {
        match self {
            Self::MeleeWeapon => "apotheosis:melee_weapon",
            Self::HeavyWeapon => "apotheosis:heavy_weapon",
            Self::Breaker => "apotheosis:breaker",
            Self::Bow => "apotheosis:bow",
            Self::Crossbow => "apotheosis:crossbow",
            Self::Trident => "apotheosis:trident",
            Self::Shield => "apotheosis:shield",
            Self::Helmet => "apotheosis:helmet",
            Self::Chestplate => "apotheosis:chestplate",
            Self::Leggings => "apotheosis:leggings",
            Self::Boots => "apotheosis:boots",
            Self::Shears => "apotheosis:shears",
        }
    }

    pub fn is_armor(self) -> bool {
        matches!(self, Self::Helmet | Self::Chestplate | Self::Leggings | Self::Boots)
    }

    pub fn is_weapon(self) -> bool {
        matches!(
            self,
            Self::MeleeWeapon | Self::HeavyWeapon | Self::Bow | Self::Crossbow | Self::Trident
        )
    }

    /// Classify an item ID into its Apotheosis LootCategory.
    pub fn classify(item_id: &str) -> Option<Self> {
        let path = item_id.split(':').nth(1).unwrap_or(item_id);
        if path.ends_with("_sword") {
            Some(Self::MeleeWeapon)
        } else if path.ends_with("_axe") && !path.ends_with("_pickaxe") {
            Some(Self::HeavyWeapon)
        } else if path.ends_with("_pickaxe") || path.ends_with("_shovel") || path.ends_with("_hoe") {
            Some(Self::Breaker)
        } else if path == "bow" {
            Some(Self::Bow)
        } else if path == "crossbow" {
            Some(Self::Crossbow)
        } else if path == "trident" {
            Some(Self::Trident)
        } else if path == "shield" {
            Some(Self::Shield)
        } else if path.ends_with("_helmet") || path == "turtle_helmet" {
            Some(Self::Helmet)
        } else if path.ends_with("_chestplate") {
            Some(Self::Chestplate)
        } else if path.ends_with("_leggings") {
            Some(Self::Leggings)
        } else if path.ends_with("_boots") {
            Some(Self::Boots)
        } else if path == "shears" {
            Some(Self::Shears)
        } else if path == "mace" {
            Some(Self::HeavyWeapon)
        } else {
            None
        }
    }
}

// ---------------------------------------------------------------------------
// Affix Catalog & Rolling
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AffixType {
    Stat,
    BasicEffect,
    Ability,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttributeOp {
    AddValue,
    AddMultipliedBase,
    AddMultipliedTotal,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AffixDef {
    pub id: &'static str,
    pub label: &'static str,
    pub affix_type: AffixType,
    pub attribute: Option<&'static str>,
    pub op: AttributeOp,
    pub weight: f32,
    pub categories: &'static [LootCategory],
    /// `(min, max)` values at `(common, uncommon, rare, epic, mythic)`. `None` if unavailable at that rarity.
    pub values: [Option<(f32, f32)>; 5],
}

impl AffixDef {
    pub fn value_for(self, rarity: Rarity, level: f32) -> Option<f32> {
        let (min, max) = self.values[rarity as usize]?;
        let t = level.clamp(0.0, 1.0);
        Some(min + (max - min) * t)
    }

    pub fn supports(self, category: LootCategory, rarity: Rarity) -> bool {
        self.values[rarity as usize].is_some() && self.categories.contains(&category)
    }
}

use LootCategory::*;

const ARMOR_ALL: &[LootCategory] = &[Helmet, Chestplate, Leggings, Boots];
const ARMOR_BODY: &[LootCategory] = &[Chestplate, Leggings];
const WEAPONS_MELEE: &[LootCategory] = &[MeleeWeapon, HeavyWeapon, Trident];
const WEAPONS_RANGED: &[LootCategory] = &[Bow, Crossbow];
const BREAKERS: &[LootCategory] = &[Breaker];
const SHIELDS: &[LootCategory] = &[Shield];
const BOOTS_ONLY: &[LootCategory] = &[Boots];

/// Curated core catalog of Apotheosis affixes with exact 26.4 attribute IDs (`minecraft:armor`, etc.)
/// mapped cleanly from the mod's `data/apotheosis/affixes/` data.
pub const AFFIXES: &[AffixDef] = &[
    // --- Armor Stat Affixes ---
    AffixDef {
        id: "apotheosis:armor/attribute/blessed",
        label: "Max Health",
        affix_type: AffixType::Stat,
        attribute: Some("minecraft:max_health"),
        op: AttributeOp::AddValue,
        weight: 25.0,
        categories: ARMOR_ALL,
        values: [
            Some((1.0, 2.0)),
            Some((2.0, 3.0)),
            Some((2.0, 4.0)),
            Some((3.0, 6.0)),
            Some((4.0, 8.0)),
        ],
    },
    AffixDef {
        id: "apotheosis:armor/attribute/adamantine",
        label: "Armor %",
        affix_type: AffixType::Stat,
        attribute: Some("minecraft:armor"),
        op: AttributeOp::AddMultipliedBase,
        weight: 25.0,
        categories: ARMOR_BODY,
        values: [
            None,
            None,
            Some((0.15, 0.30)),
            Some((0.25, 0.45)),
            Some((0.35, 0.60)),
        ],
    },
    AffixDef {
        id: "apotheosis:armor/attribute/ironforged",
        label: "Armor",
        affix_type: AffixType::Stat,
        attribute: Some("minecraft:armor"),
        op: AttributeOp::AddValue,
        weight: 30.0,
        categories: ARMOR_ALL,
        values: [
            Some((1.0, 2.0)),
            Some((1.0, 3.0)),
            Some((2.0, 4.0)),
            Some((3.0, 6.0)),
            Some((4.0, 8.0)),
        ],
    },
    AffixDef {
        id: "apotheosis:armor/attribute/steel_touched",
        label: "Armor Toughness",
        affix_type: AffixType::Stat,
        attribute: Some("minecraft:armor_toughness"),
        op: AttributeOp::AddValue,
        weight: 22.0,
        categories: ARMOR_ALL,
        values: [
            Some((0.5, 1.5)),
            Some((1.0, 2.0)),
            Some((1.5, 3.0)),
            Some((2.5, 4.5)),
            Some((3.5, 6.0)),
        ],
    },
    AffixDef {
        id: "apotheosis:armor/attribute/steadfast",
        label: "Knockback Resistance",
        affix_type: AffixType::Stat,
        attribute: Some("minecraft:knockback_resistance"),
        op: AttributeOp::AddValue,
        weight: 20.0,
        categories: ARMOR_ALL,
        values: [
            Some((0.05, 0.10)),
            Some((0.08, 0.15)),
            Some((0.10, 0.20)),
            Some((0.15, 0.30)),
            Some((0.20, 0.40)),
        ],
    },
    AffixDef {
        id: "apotheosis:armor/attribute/windswept",
        label: "Movement Speed",
        affix_type: AffixType::Stat,
        attribute: Some("minecraft:movement_speed"),
        op: AttributeOp::AddMultipliedBase,
        weight: 20.0,
        categories: BOOTS_ONLY,
        values: [
            Some((0.05, 0.10)),
            Some((0.08, 0.15)),
            Some((0.12, 0.22)),
            Some((0.18, 0.30)),
            Some((0.25, 0.40)),
        ],
    },
    AffixDef {
        id: "apotheosis:armor/attribute/fortunate",
        label: "Luck",
        affix_type: AffixType::Stat,
        attribute: Some("minecraft:luck"),
        op: AttributeOp::AddValue,
        weight: 18.0,
        categories: ARMOR_ALL,
        values: [
            Some((0.5, 1.0)),
            Some((1.0, 2.0)),
            Some((1.5, 3.0)),
            Some((2.0, 4.0)),
            Some((3.0, 6.0)),
        ],
    },
    // --- Armor Effects & Abilities ---
    AffixDef {
        id: "apotheosis:armor/dmg_reduction/blockading",
        label: "Physical Damage Reduction",
        affix_type: AffixType::BasicEffect,
        attribute: None,
        op: AttributeOp::AddValue,
        weight: 20.0,
        categories: ARMOR_ALL,
        values: [
            None,
            Some((0.04, 0.08)),
            Some((0.06, 0.12)),
            Some((0.10, 0.18)),
            Some((0.15, 0.25)),
        ],
    },
    AffixDef {
        id: "apotheosis:armor/dmg_reduction/runed",
        label: "Magic Damage Reduction",
        affix_type: AffixType::BasicEffect,
        attribute: None,
        op: AttributeOp::AddValue,
        weight: 18.0,
        categories: ARMOR_ALL,
        values: [
            None,
            Some((0.05, 0.10)),
            Some((0.08, 0.15)),
            Some((0.12, 0.22)),
            Some((0.18, 0.30)),
        ],
    },
    AffixDef {
        id: "apotheosis:boots/ability/retreating",
        label: "Retreating",
        affix_type: AffixType::Ability,
        attribute: None,
        op: AttributeOp::AddValue,
        weight: 15.0,
        categories: BOOTS_ONLY,
        values: [
            None,
            None,
            None,
            Some((0.20, 0.35)),
            Some((0.30, 0.50)),
        ],
    },
    AffixDef {
        id: "apotheosis:armor/ability/aegis",
        label: "Aegis",
        affix_type: AffixType::Ability,
        attribute: None,
        op: AttributeOp::AddValue,
        weight: 15.0,
        categories: &[Helmet, Chestplate, Leggings],
        values: [
            None,
            None,
            None,
            Some((0.08, 0.14)),
            Some((0.12, 0.20)),
        ],
    },
    // --- Melee Stat Affixes ---
    AffixDef {
        id: "apotheosis:melee/attribute/violent",
        label: "Attack Damage",
        affix_type: AffixType::Stat,
        attribute: Some("minecraft:attack_damage"),
        op: AttributeOp::AddValue,
        weight: 30.0,
        categories: WEAPONS_MELEE,
        values: [
            Some((1.0, 2.0)),
            Some((1.5, 3.0)),
            Some((2.5, 4.5)),
            Some((4.0, 7.0)),
            Some((6.0, 10.0)),
        ],
    },
    AffixDef {
        id: "apotheosis:melee/attribute/intricate",
        label: "Attack Speed",
        affix_type: AffixType::Stat,
        attribute: Some("minecraft:attack_speed"),
        op: AttributeOp::AddMultipliedBase,
        weight: 25.0,
        categories: WEAPONS_MELEE,
        values: [
            Some((0.05, 0.12)),
            Some((0.10, 0.20)),
            Some((0.15, 0.28)),
            Some((0.22, 0.40)),
            Some((0.30, 0.55)),
        ],
    },
    AffixDef {
        id: "apotheosis:melee/attribute/lacerating",
        label: "Entity Reach",
        affix_type: AffixType::Stat,
        attribute: Some("minecraft:entity_interaction_range"),
        op: AttributeOp::AddValue,
        weight: 15.0,
        categories: WEAPONS_MELEE,
        values: [
            Some((0.25, 0.50)),
            Some((0.35, 0.75)),
            Some((0.50, 1.00)),
            Some((0.75, 1.50)),
            Some((1.00, 2.00)),
        ],
    },
    AffixDef {
        id: "apotheosis:melee/attribute/berzerking",
        label: "Armor Pierce",
        affix_type: AffixType::Stat,
        attribute: None,
        op: AttributeOp::AddValue,
        weight: 20.0,
        categories: WEAPONS_MELEE,
        values: [
            Some((1.0, 2.0)),
            Some((2.0, 4.0)),
            Some((3.0, 6.0)),
            Some((5.0, 10.0)),
            Some((8.0, 16.0)),
        ],
    },
    // --- Melee Effects & Abilities ---
    AffixDef {
        id: "apotheosis:melee/executing",
        label: "Executing",
        affix_type: AffixType::BasicEffect,
        attribute: None,
        op: AttributeOp::AddValue,
        weight: 18.0,
        categories: WEAPONS_MELEE,
        values: [
            None,
            Some((0.10, 0.15)),
            Some((0.15, 0.20)),
            Some((0.20, 0.25)),
            Some((0.25, 0.35)),
        ],
    },
    AffixDef {
        id: "apotheosis:melee/festive",
        label: "Festive",
        affix_type: AffixType::BasicEffect,
        attribute: None,
        op: AttributeOp::AddValue,
        weight: 14.0,
        categories: WEAPONS_MELEE,
        values: [
            None,
            Some((0.02, 0.04)),
            Some((0.03, 0.06)),
            Some((0.05, 0.08)),
            Some((0.07, 0.12)),
        ],
    },
    AffixDef {
        id: "apotheosis:melee/cleaving",
        label: "Cleaving",
        affix_type: AffixType::Ability,
        attribute: None,
        op: AttributeOp::AddValue,
        weight: 18.0,
        categories: WEAPONS_MELEE,
        values: [
            None,
            None,
            None,
            Some((0.35, 0.55)),
            Some((0.50, 0.80)),
        ],
    },
    AffixDef {
        id: "apotheosis:melee/thunderstruck",
        label: "Thunderstruck",
        affix_type: AffixType::Ability,
        attribute: None,
        op: AttributeOp::AddValue,
        weight: 15.0,
        categories: WEAPONS_MELEE,
        values: [
            None,
            None,
            None,
            Some((3.0, 5.0)),
            Some((5.0, 9.0)),
        ],
    },
    // --- Breaker Affixes ---
    AffixDef {
        id: "apotheosis:breaker/attribute/destructive",
        label: "Mining Speed",
        affix_type: AffixType::Stat,
        attribute: Some("minecraft:mining_efficiency"),
        op: AttributeOp::AddValue,
        weight: 30.0,
        categories: BREAKERS,
        values: [
            Some((1.0, 2.0)),
            Some((2.0, 4.0)),
            Some((3.0, 6.0)),
            Some((5.0, 9.0)),
            Some((8.0, 14.0)),
        ],
    },
    AffixDef {
        id: "apotheosis:breaker/attribute/lengthy",
        label: "Block Reach",
        affix_type: AffixType::Stat,
        attribute: Some("minecraft:block_interaction_range"),
        op: AttributeOp::AddValue,
        weight: 22.0,
        categories: BREAKERS,
        values: [
            Some((0.5, 1.0)),
            Some((0.75, 1.5)),
            Some((1.0, 2.0)),
            Some((1.5, 3.0)),
            Some((2.0, 4.0)),
        ],
    },
    AffixDef {
        id: "apotheosis:breaker/effect/telepathic",
        label: "Telepathic",
        affix_type: AffixType::BasicEffect,
        attribute: None,
        op: AttributeOp::AddValue,
        weight: 20.0,
        categories: BREAKERS,
        values: [
            None,
            Some((1.0, 1.0)),
            Some((1.0, 1.0)),
            Some((1.0, 1.0)),
            Some((1.0, 1.0)),
        ],
    },
    AffixDef {
        id: "apotheosis:breaker/ability/radial",
        label: "Radial Mining",
        affix_type: AffixType::Ability,
        attribute: None,
        op: AttributeOp::AddValue,
        weight: 20.0,
        categories: BREAKERS,
        values: [
            None,
            None,
            None,
            Some((1.0, 1.0)),
            Some((2.0, 2.0)),
        ],
    },
    // --- Ranged Affixes ---
    AffixDef {
        id: "apotheosis:ranged/attribute/elven",
        label: "Arrow Damage",
        affix_type: AffixType::Stat,
        attribute: Some("minecraft:attack_damage"),
        op: AttributeOp::AddValue,
        weight: 25.0,
        categories: WEAPONS_RANGED,
        values: [
            Some((1.0, 2.0)),
            Some((2.0, 3.5)),
            Some((3.0, 5.0)),
            Some((4.5, 7.5)),
            Some((6.0, 11.0)),
        ],
    },
    AffixDef {
        id: "apotheosis:ranged/spectral",
        label: "Spectral",
        affix_type: AffixType::BasicEffect,
        attribute: None,
        op: AttributeOp::AddValue,
        weight: 18.0,
        categories: WEAPONS_RANGED,
        values: [
            None,
            Some((1.0, 1.0)),
            Some((1.0, 1.0)),
            Some((1.0, 1.0)),
            Some((1.0, 1.0)),
        ],
    },
    AffixDef {
        id: "apotheosis:ranged/magical",
        label: "Magical Arrow",
        affix_type: AffixType::Ability,
        attribute: None,
        op: AttributeOp::AddValue,
        weight: 18.0,
        categories: WEAPONS_RANGED,
        values: [
            None,
            None,
            None,
            Some((1.0, 1.0)),
            Some((1.0, 1.0)),
        ],
    },
    // --- Shield Affixes ---
    AffixDef {
        id: "apotheosis:shield/attribute/reinforced",
        label: "Shield Armor",
        affix_type: AffixType::Stat,
        attribute: Some("minecraft:armor"),
        op: AttributeOp::AddValue,
        weight: 25.0,
        categories: SHIELDS,
        values: [
            Some((1.0, 2.0)),
            Some((2.0, 3.0)),
            Some((3.0, 5.0)),
            Some((4.0, 7.0)),
            Some((6.0, 9.0)),
        ],
    },
    AffixDef {
        id: "apotheosis:shield/attribute/vigilant",
        label: "Shield Max Health",
        affix_type: AffixType::Stat,
        attribute: Some("minecraft:max_health"),
        op: AttributeOp::AddValue,
        weight: 20.0,
        categories: SHIELDS,
        values: [
            Some((1.0, 2.0)),
            Some((2.0, 4.0)),
            Some((3.0, 6.0)),
            Some((4.0, 8.0)),
            Some((6.0, 12.0)),
        ],
    },
    AffixDef {
        id: "apotheosis:shield/catalyzing",
        label: "Catalyzing",
        affix_type: AffixType::BasicEffect,
        attribute: None,
        op: AttributeOp::AddValue,
        weight: 20.0,
        categories: SHIELDS,
        values: [
            None,
            Some((0.10, 0.20)),
            Some((0.15, 0.30)),
            Some((0.25, 0.45)),
            Some((0.35, 0.60)),
        ],
    },
    AffixDef {
        id: "apotheosis:shield/psychic",
        label: "Psychic Shield",
        affix_type: AffixType::Ability,
        attribute: None,
        op: AttributeOp::AddValue,
        weight: 18.0,
        categories: SHIELDS,
        values: [
            None,
            None,
            None,
            Some((0.25, 0.45)),
            Some((0.40, 0.70)),
        ],
    },
];

pub fn find_affix(id: &str) -> Option<&'static AffixDef> {
    AFFIXES
        .iter()
        .find(|a| a.id == id || a.id.ends_with(&format!("/{id}")))
}

#[derive(Debug, Clone, PartialEq)]
pub struct RolledAffix {
    pub id: String,
    pub level: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AffixItemData {
    pub rarity: Rarity,
    pub name: String,
    pub sockets: u32,
    pub affixes: Vec<RolledAffix>,
    pub socketed_gems: Vec<GemData>,
    pub durability_bonus: f32,
}

impl AffixItemData {
    pub fn empty_sockets(&self) -> u32 {
        self.sockets.saturating_sub(self.socketed_gems.len() as u32)
    }

    pub fn add_socket(&mut self, max_sockets: u32) -> bool {
        if self.sockets < max_sockets {
            self.sockets += 1;
            true
        } else {
            false
        }
    }

    pub fn insert_gem(&mut self, gem: GemData) -> bool {
        if self.empty_sockets() == 0 {
            return false;
        }
        if let Some(def) = find_gem(&gem.id)
            && def.unique
            && self.socketed_gems.iter().any(|g| g.id == gem.id)
        {
            return false;
        }
        self.socketed_gems.push(gem);
        true
    }

    pub fn withdraw_gems(&mut self) -> Vec<GemData> {
        std::mem::take(&mut self.socketed_gems)
    }
}

/// Roll a complete `AffixItemData` for `category` and `rarity` deterministically from `rng`.
pub fn roll_affix_item(
    category: LootCategory,
    rarity: Rarity,
    rng: &mut Rng,
) -> AffixItemData {
    let rules = rarity.generation_rules();
    let mut chosen: Vec<RolledAffix> = Vec::new();

    let pick_one = |affix_type: AffixType, chosen: &[RolledAffix], rng: &mut Rng| -> Option<RolledAffix> {
        let pool: Vec<&AffixDef> = AFFIXES
            .iter()
            .filter(|a| {
                a.affix_type == affix_type
                    && a.supports(category, rarity)
                    && !chosen.iter().any(|c| c.id == a.id)
            })
            .collect();
        if pool.is_empty() {
            return None;
        }
        let total: f32 = pool.iter().map(|a| a.weight).sum();
        let mut pick = rng.next_f32() * total;
        let selected = pool
            .iter()
            .find(|a| {
                pick -= a.weight;
                pick <= 0.0
            })
            .copied()
            .unwrap_or(pool[pool.len() - 1]);
        Some(RolledAffix {
            id: selected.id.to_string(),
            level: (rng.next_f32() * 100.0).round() / 100.0,
        })
    };

    let stat_target = rules.stat_count + usize::from(rng.next_f32() < rules.extra_stat_chance);
    for _ in 0..stat_target {
        if let Some(a) = pick_one(AffixType::Stat, &chosen, rng) {
            chosen.push(a);
        }
    }

    let basic_target =
        rules.basic_effect_count + usize::from(rng.next_f32() < rules.extra_basic_effect_chance);
    for _ in 0..basic_target {
        if let Some(a) = pick_one(AffixType::BasicEffect, &chosen, rng) {
            chosen.push(a);
        }
    }

    for _ in 0..rules.ability_count {
        if let Some(a) = pick_one(AffixType::Ability, &chosen, rng) {
            chosen.push(a);
        }
    }

    let sockets = rng.range_u32(rules.socket_min, rules.socket_max);
    let durability_bonus = rules
        .durability_bonus
        .map(|(min, max)| rng.range_f32(min, max))
        .unwrap_or(0.0);

    let prefix = match rarity {
        Rarity::Common => "Worn",
        Rarity::Uncommon => "Tempered",
        Rarity::Rare => "Exquisite",
        Rarity::Epic => "Sovereign",
        Rarity::Mythic => "Ascendant",
    };

    AffixItemData {
        rarity,
        name: format!("{} {}", prefix, category.display_name()),
        sockets,
        affixes: chosen,
        socketed_gems: Vec::new(),
        durability_bonus,
    }
}

impl LootCategory {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::MeleeWeapon => "Blade",
            Self::HeavyWeapon => "War-Axe",
            Self::Breaker => "Breaker",
            Self::Bow => "Longbow",
            Self::Crossbow => "Arbalest",
            Self::Trident => "Trident",
            Self::Shield => "Bulwark",
            Self::Helmet => "Helm",
            Self::Chestplate => "Cuirass",
            Self::Leggings => "Greaves",
            Self::Boots => "Sabatons",
            Self::Shears => "Shears",
        }
    }
}

// ---------------------------------------------------------------------------
// Gem Catalog (all 23 Apotheosis gems)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GemDef {
    pub id: &'static str,
    pub display_name: &'static str,
    pub unique: bool,
    pub min_purity: Purity,
    pub dimension: Option<&'static str>,
    pub attribute: &'static str,
    pub op: AttributeOp,
    pub weight: f32,
    /// Bonus magnitude per purity (`[cracked, chipped, flawed, normal, flawless, perfect]`).
    pub values: [f32; 6],
}

impl GemDef {
    pub fn value_at(self, purity: Purity) -> f32 {
        self.values[purity.index()]
    }

    pub fn allowed_in_dimension(self, dimension: &str) -> bool {
        match self.dimension {
            None => true,
            Some(req) => req == dimension,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GemData {
    pub id: String,
    pub purity: Purity,
}

pub const GEMS: &[GemDef] = &[
    // Core (13)
    GemDef {
        id: "apotheosis:core/ballast",
        display_name: "Gem of the Ballast",
        unique: false,
        min_purity: Purity::Cracked,
        dimension: None,
        attribute: "minecraft:attack_damage",
        op: AttributeOp::AddValue,
        weight: 100.0,
        values: [1.0, 2.0, 3.5, 5.0, 7.0, 10.0],
    },
    GemDef {
        id: "apotheosis:core/brawlers",
        display_name: "Gem of the Brawler",
        unique: false,
        min_purity: Purity::Cracked,
        dimension: None,
        attribute: "minecraft:max_health",
        op: AttributeOp::AddValue,
        weight: 100.0,
        values: [1.0, 2.0, 3.0, 4.0, 6.0, 8.0],
    },
    GemDef {
        id: "apotheosis:core/breach",
        display_name: "Gem of the Breach",
        unique: true,
        min_purity: Purity::Cracked,
        dimension: None,
        attribute: "minecraft:attack_damage",
        op: AttributeOp::AddMultipliedBase,
        weight: 70.0,
        values: [0.05, 0.08, 0.12, 0.16, 0.22, 0.30],
    },
    GemDef {
        id: "apotheosis:core/combatant",
        display_name: "Gem of the Combatant",
        unique: true,
        min_purity: Purity::Cracked,
        dimension: None,
        attribute: "minecraft:armor_toughness",
        op: AttributeOp::AddValue,
        weight: 75.0,
        values: [0.5, 1.0, 2.0, 3.0, 4.5, 6.0],
    },
    GemDef {
        id: "apotheosis:core/guardian",
        display_name: "Gem of the Guardian",
        unique: false,
        min_purity: Purity::Cracked,
        dimension: None,
        attribute: "minecraft:armor",
        op: AttributeOp::AddValue,
        weight: 100.0,
        values: [0.5, 1.0, 2.0, 3.0, 4.5, 6.0],
    },
    GemDef {
        id: "apotheosis:core/lightning",
        display_name: "Gem of Lightning",
        unique: false,
        min_purity: Purity::Cracked,
        dimension: None,
        attribute: "minecraft:attack_speed",
        op: AttributeOp::AddMultipliedBase,
        weight: 90.0,
        values: [0.05, 0.09, 0.14, 0.20, 0.28, 0.38],
    },
    GemDef {
        id: "apotheosis:core/lunar",
        display_name: "Gem of the Lunar",
        unique: false,
        min_purity: Purity::Cracked,
        dimension: None,
        attribute: "minecraft:movement_speed",
        op: AttributeOp::AddMultipliedBase,
        weight: 85.0,
        values: [0.04, 0.07, 0.11, 0.15, 0.20, 0.28],
    },
    GemDef {
        id: "apotheosis:core/samurai",
        display_name: "Gem of the Samurai",
        unique: true,
        min_purity: Purity::Cracked,
        dimension: None,
        attribute: "minecraft:attack_damage",
        op: AttributeOp::AddValue,
        weight: 65.0,
        values: [1.5, 2.5, 4.0, 5.5, 7.5, 11.0],
    },
    GemDef {
        id: "apotheosis:core/slipstream",
        display_name: "Gem of the Slipstream",
        unique: true,
        min_purity: Purity::Cracked,
        dimension: None,
        attribute: "minecraft:movement_speed",
        op: AttributeOp::AddMultipliedBase,
        weight: 65.0,
        values: [0.06, 0.10, 0.15, 0.20, 0.28, 0.36],
    },
    GemDef {
        id: "apotheosis:core/solar",
        display_name: "Gem of the Solar",
        unique: false,
        min_purity: Purity::Cracked,
        dimension: None,
        attribute: "minecraft:knockback_resistance",
        op: AttributeOp::AddValue,
        weight: 85.0,
        values: [0.05, 0.08, 0.12, 0.18, 0.25, 0.35],
    },
    GemDef {
        id: "apotheosis:core/splendor",
        display_name: "Gem of Splendor",
        unique: false,
        min_purity: Purity::Cracked,
        dimension: None,
        attribute: "minecraft:luck",
        op: AttributeOp::AddValue,
        weight: 90.0,
        values: [0.5, 1.0, 1.5, 2.5, 3.5, 5.0],
    },
    GemDef {
        id: "apotheosis:core/tyrannical",
        display_name: "Gem of the Tyrannical",
        unique: true,
        min_purity: Purity::Cracked,
        dimension: None,
        attribute: "minecraft:max_health",
        op: AttributeOp::AddMultipliedBase,
        weight: 60.0,
        values: [0.04, 0.07, 0.10, 0.15, 0.20, 0.28],
    },
    GemDef {
        id: "apotheosis:core/warlord",
        display_name: "Gem of the Warlord",
        unique: false,
        min_purity: Purity::Cracked,
        dimension: None,
        attribute: "minecraft:attack_damage",
        op: AttributeOp::AddMultipliedTotal,
        weight: 80.0,
        values: [0.03, 0.06, 0.10, 0.14, 0.19, 0.25],
    },
    // Overworld (3)
    GemDef {
        id: "apotheosis:overworld/earth",
        display_name: "Gem of the Earth",
        unique: true,
        min_purity: Purity::Flawed,
        dimension: Some("minecraft:overworld"),
        attribute: "minecraft:armor",
        op: AttributeOp::AddMultipliedBase,
        weight: 50.0,
        values: [0.0, 0.0, 0.10, 0.16, 0.24, 0.35],
    },
    GemDef {
        id: "apotheosis:overworld/royalty",
        display_name: "Gem of the Royal Family",
        unique: true,
        min_purity: Purity::Flawed,
        dimension: Some("minecraft:overworld"),
        attribute: "minecraft:luck",
        op: AttributeOp::AddValue,
        weight: 45.0,
        values: [0.0, 0.0, 2.0, 3.5, 5.0, 7.5],
    },
    GemDef {
        id: "apotheosis:overworld/verdant_ruin",
        display_name: "Gem of Verdant Ruin",
        unique: true,
        min_purity: Purity::Flawed,
        dimension: Some("minecraft:overworld"),
        attribute: "minecraft:mining_efficiency",
        op: AttributeOp::AddValue,
        weight: 45.0,
        values: [0.0, 0.0, 2.5, 4.0, 6.0, 9.0],
    },
    // The Nether (3)
    GemDef {
        id: "apotheosis:the_nether/blood_lord",
        display_name: "Gem of the Blood Lord",
        unique: true,
        min_purity: Purity::Flawed,
        dimension: Some("minecraft:the_nether"),
        attribute: "minecraft:attack_damage",
        op: AttributeOp::AddValue,
        weight: 50.0,
        values: [0.0, 0.0, 3.0, 5.0, 8.0, 12.0],
    },
    GemDef {
        id: "apotheosis:the_nether/inferno",
        display_name: "Gem of the Inferno",
        unique: true,
        min_purity: Purity::Flawed,
        dimension: Some("minecraft:the_nether"),
        attribute: "minecraft:attack_speed",
        op: AttributeOp::AddMultipliedBase,
        weight: 50.0,
        values: [0.0, 0.0, 0.12, 0.18, 0.25, 0.35],
    },
    GemDef {
        id: "apotheosis:the_nether/molten_breach",
        display_name: "Gem of Molten Breach",
        unique: true,
        min_purity: Purity::Flawed,
        dimension: Some("minecraft:the_nether"),
        attribute: "minecraft:armor_toughness",
        op: AttributeOp::AddValue,
        weight: 45.0,
        values: [0.0, 0.0, 2.0, 3.5, 5.5, 8.0],
    },
    // The End (2)
    GemDef {
        id: "apotheosis:the_end/endersurge",
        display_name: "Gem of Endersurge",
        unique: true,
        min_purity: Purity::Flawless,
        dimension: Some("minecraft:the_end"),
        attribute: "minecraft:max_health",
        op: AttributeOp::AddMultipliedTotal,
        weight: 30.0,
        values: [0.0, 0.0, 0.0, 0.0, 0.18, 0.30],
    },
    GemDef {
        id: "apotheosis:the_end/mageslayer",
        display_name: "Gem of the Mageslayer",
        unique: true,
        min_purity: Purity::Normal,
        dimension: Some("minecraft:the_end"),
        attribute: "minecraft:attack_damage",
        op: AttributeOp::AddMultipliedTotal,
        weight: 35.0,
        values: [0.0, 0.0, 0.0, 0.12, 0.20, 0.30],
    },
    // Twilight Forest (2, compat when dimension exists)
    GemDef {
        id: "apotheosis:twilight/forest",
        display_name: "Gem of the Twilight Forest",
        unique: true,
        min_purity: Purity::Flawed,
        dimension: Some("twilightforest:twilight_forest"),
        attribute: "minecraft:luck",
        op: AttributeOp::AddValue,
        weight: 40.0,
        values: [0.0, 0.0, 2.0, 3.0, 4.5, 6.5],
    },
    GemDef {
        id: "apotheosis:twilight/queen",
        display_name: "Gem of the Twilight Queen",
        unique: true,
        min_purity: Purity::Flawed,
        dimension: Some("twilightforest:twilight_forest"),
        attribute: "minecraft:armor",
        op: AttributeOp::AddValue,
        weight: 40.0,
        values: [0.0, 0.0, 2.5, 4.0, 6.0, 9.0],
    },
];

pub fn find_gem(id: &str) -> Option<&'static GemDef> {
    let q = id.trim().to_ascii_lowercase();
    GEMS.iter().find(|g| {
        g.id == q
            || g.id.strip_prefix("apotheosis:") == Some(q.as_str())
            || g.id.ends_with(&format!("/{q}"))
    })
}

pub fn roll_gem(tier: WorldTier, dimension: &str, luck: f32, rng: &mut Rng) -> GemData {
    let pool: Vec<&GemDef> = GEMS
        .iter()
        .filter(|g| g.allowed_in_dimension(dimension))
        .collect();
    let total: f32 = pool.iter().map(|g| g.weight).sum();
    let mut pick = rng.next_f32() * total;
    let chosen = pool
        .iter()
        .find(|g| {
            pick -= g.weight;
            pick <= 0.0
        })
        .copied()
        .unwrap_or(&GEMS[0]);
    let purity = Purity::roll(tier, chosen.min_purity, luck, rng);
    GemData {
        id: chosen.id.to_string(),
        purity,
    }
}

// ---------------------------------------------------------------------------
// Salvaging rules
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SalvageOutput {
    pub item_id: &'static str,
    pub min: u32,
    pub max: u32,
}

pub fn salvage_affix_item(rarity: Rarity, rng: &mut Rng) -> (String, u32) {
    let (min, max) = rarity.salvage_range();
    (rarity.material_id().to_string(), rng.range_u32(min, max))
}

pub fn salvage_gem(purity: Purity, rng: &mut Rng) -> (String, u32) {
    let (min, max) = purity.salvage_dust_range();
    ("apotheosis:gem_dust".to_string(), rng.range_u32(min, max))
}

/// Vanilla equipment salvage outputs matching `data/apotheosis/recipe/salvaging/*.json`.
pub fn vanilla_salvage_outputs(item_id: &str) -> Option<&'static [SalvageOutput]> {
    let path = item_id.split(':').nth(1).unwrap_or(item_id);
    if path.starts_with("netherite_") {
        return Some(&[SalvageOutput { item_id: "minecraft:netherite_scrap", min: 0, max: 2 }]);
    }
    if path == "diamond_horse_armor" {
        return Some(&[SalvageOutput { item_id: "minecraft:diamond_block", min: 3, max: 8 }]);
    }
    if path == "golden_horse_armor" {
        return Some(&[SalvageOutput { item_id: "minecraft:gold_ingot", min: 3, max: 8 }]);
    }
    if path == "iron_horse_armor" {
        return Some(&[SalvageOutput { item_id: "minecraft:iron_ingot", min: 3, max: 8 }]);
    }
    if path == "leather_horse_armor" {
        return Some(&[SalvageOutput { item_id: "minecraft:leather", min: 3, max: 8 }]);
    }
    if path == "wolf_armor" {
        return Some(&[SalvageOutput { item_id: "minecraft:armadillo_scute", min: 1, max: 3 }]);
    }
    let is_armor = path.ends_with("_helmet")
        || path.ends_with("_chestplate")
        || path.ends_with("_leggings")
        || path.ends_with("_boots");
    if path.starts_with("diamond_") {
        return Some(if is_armor {
            &[SalvageOutput { item_id: "minecraft:diamond_block", min: 1, max: 3 }]
        } else {
            &[SalvageOutput { item_id: "minecraft:diamond_block", min: 0, max: 1 }]
        });
    }
    if path.starts_with("golden_") {
        return Some(if is_armor {
            &[SalvageOutput { item_id: "minecraft:gold_ingot", min: 1, max: 3 }]
        } else {
            &[SalvageOutput { item_id: "minecraft:gold_ingot", min: 0, max: 1 }]
        });
    }
    if path.starts_with("iron_") {
        return Some(if is_armor {
            &[SalvageOutput { item_id: "minecraft:iron_ingot", min: 1, max: 3 }]
        } else {
            &[SalvageOutput { item_id: "minecraft:iron_ingot", min: 0, max: 1 }]
        });
    }
    if path.starts_with("chainmail_") {
        return Some(&[SalvageOutput { item_id: "minecraft:iron_chain", min: 1, max: 3 }]);
    }
    if path.starts_with("leather_") {
        return Some(&[SalvageOutput { item_id: "minecraft:leather", min: 1, max: 3 }]);
    }
    if path.starts_with("stone_") {
        return Some(&[SalvageOutput { item_id: "minecraft:cobblestone", min: 0, max: 1 }]);
    }
    if path.starts_with("wooden_") {
        return Some(&[SalvageOutput { item_id: "minecraft:oak_planks", min: 0, max: 1 }]);
    }
    None
}

// ---------------------------------------------------------------------------
// Sigils & Spawner Runes & Potion Charms
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SigilAction {
    Socketing,
    Withdrawal,
    Rebirth,
    Enhancement,
    Unnaming,
    Malice,
    Supremacy,
}

impl SigilAction {
    pub fn item_id(self) -> &'static str {
        match self {
            Self::Socketing => "apotheosis:sigil_of_socketing",
            Self::Withdrawal => "apotheosis:sigil_of_withdrawal",
            Self::Rebirth => "apotheosis:sigil_of_rebirth",
            Self::Enhancement => "apotheosis:sigil_of_enhancement",
            Self::Unnaming => "apotheosis:sigil_of_unnaming",
            Self::Malice => "apotheosis:sigil_of_malice",
            Self::Supremacy => "apotheosis:sigil_of_supremacy",
        }
    }

    pub fn from_item_id(id: &str) -> Option<Self> {
        match id {
            "apotheosis:sigil_of_socketing" => Some(Self::Socketing),
            "apotheosis:sigil_of_withdrawal" => Some(Self::Withdrawal),
            "apotheosis:sigil_of_rebirth" => Some(Self::Rebirth),
            "apotheosis:sigil_of_enhancement" => Some(Self::Enhancement),
            "apotheosis:sigil_of_unnaming" => Some(Self::Unnaming),
            "apotheosis:sigil_of_malice" => Some(Self::Malice),
            "apotheosis:sigil_of_supremacy" => Some(Self::Supremacy),
            _ => None,
        }
    }
}

/// Apply Sigil of Supremacy (upgrade rarity by 1 step) to an affix item.
pub fn apply_supremacy(data: &mut AffixItemData, rng: &mut Rng, category: LootCategory) -> bool {
    let Some(next) = data.rarity.next() else {
        return false;
    };
    let mut upgraded = roll_affix_item(category, next, rng);
    upgraded.sockets = upgraded.sockets.max(data.sockets);
    upgraded.socketed_gems = std::mem::take(&mut data.socketed_gems);
    *data = upgraded;
    true
}

/// Apply Sigil of Enhancement (boost every affix's rolled level toward 1.0).
pub fn apply_enhancement(data: &mut AffixItemData, boost: f32) -> bool {
    let mut changed = false;
    for a in &mut data.affixes {
        let next = (a.level + boost).min(1.0);
        if (next - a.level).abs() > f32::EPSILON {
            a.level = next;
            changed = true;
        }
    }
    changed
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpawnerRuneKind {
    Base,
    Infused,
    FrontierUpgrade,
    AscentUpgrade,
    SummitUpgrade,
    PinnacleUpgrade,
    SpawnRange,
    RedstoneControl,
    IgnoreLight,
    InitialHealth,
    Silent,
    Youthful,
    Burning,
    NoAi,
    IgnoreConditions,
    IgnorePlayers,
    Echoing,
}

impl SpawnerRuneKind {
    pub fn from_item_id(id: &str) -> Option<Self> {
        let path = id.strip_prefix("apotheosis:").unwrap_or(id);
        match path {
            "spawner_rune" => Some(Self::Base),
            "infused_spawner_rune" => Some(Self::Infused),
            "frontier_spawner_upgrade_rune" => Some(Self::FrontierUpgrade),
            "ascent_spawner_upgrade_rune" => Some(Self::AscentUpgrade),
            "summit_spawner_upgrade_rune" => Some(Self::SummitUpgrade),
            "pinnacle_spawner_upgrade_rune" => Some(Self::PinnacleUpgrade),
            "spawn_range_spawner_rune" => Some(Self::SpawnRange),
            "redstone_control_spawner_rune" => Some(Self::RedstoneControl),
            "ignore_light_spawner_rune" => Some(Self::IgnoreLight),
            "initial_health_spawner_rune" => Some(Self::InitialHealth),
            "silent_spawner_rune" => Some(Self::Silent),
            "youthful_spawner_rune" => Some(Self::Youthful),
            "burning_spawner_rune" => Some(Self::Burning),
            "no_ai_spawner_rune" => Some(Self::NoAi),
            "ignore_conditions_spawner_rune" => Some(Self::IgnoreConditions),
            "ignore_players_spawner_rune" => Some(Self::IgnorePlayers),
            "echoing_spawner_rune" => Some(Self::Echoing),
            _ => None,
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Base => "Blank spawner rune",
            Self::Infused => "Infused spawner rune",
            Self::FrontierUpgrade => "Upgrades spawner tier to Frontier",
            Self::AscentUpgrade => "Upgrades spawner tier to Ascent",
            Self::SummitUpgrade => "Upgrades spawner tier to Summit",
            Self::PinnacleUpgrade => "Upgrades spawner tier to Pinnacle",
            Self::SpawnRange => "+1 Spawn Range",
            Self::RedstoneControl => "Enables Redstone Control",
            Self::IgnoreLight => "Ignores Light Level",
            Self::InitialHealth => "-5% Spawned Initial Health",
            Self::Silent => "Spawns Silent Mobs",
            Self::Youthful => "Spawns Baby Variants",
            Self::Burning => "Spawns Ignited Mobs",
            Self::NoAi => "Disables Mob AI",
            Self::IgnoreConditions => "Ignores Spawn Conditions",
            Self::IgnorePlayers => "Ignores Nearby Players",
            Self::Echoing => "+1 Echoing Drop",
        }
    }
}

// ---------------------------------------------------------------------------
// Combat Math
// ---------------------------------------------------------------------------

/// Scale incoming damage by Apotheosis damage reduction fraction (`0.0..=0.85`).
pub fn apply_damage_reduction(damage: f32, reduction: f32) -> f32 {
    if damage <= 0.0 || reduction <= 0.0 {
        return damage.max(0.0);
    }
    let clamped = reduction.clamp(0.0, 0.85);
    (damage * (1.0 - clamped)).max(0.0)
}

/// Apply Executing affix bonus when target HP ratio is at or below `threshold`.
pub fn apply_executing(damage: f32, target_hp: f32, target_max_hp: f32, threshold: f32) -> f32 {
    if target_max_hp <= 0.0 || damage <= 0.0 || threshold <= 0.0 {
        return damage;
    }
    let ratio = target_hp / target_max_hp;
    if ratio <= threshold {
        // Scales bonus damage cleanly up to +50% on low-HP targets
        damage * (1.0 + threshold.clamp(0.0, 0.5))
    } else {
        damage
    }
}

/// Compute bonus damage granted by armor pierce against effective armor.
pub fn compute_armor_pierce_bonus(raw_damage: f32, armor_pierce: f32) -> f32 {
    if raw_damage <= 0.0 || armor_pierce <= 0.0 {
        return raw_damage.max(0.0);
    }
    raw_damage + (armor_pierce * 0.2).min(raw_damage * 1.5)
}

// ---------------------------------------------------------------------------
// Invader Boss Selection
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvaderTemplate {
    pub entity_id: &'static str,
    pub title: &'static str,
    pub bonus_health: u32,
}

pub fn pick_invader(tier: WorldTier, dimension: &str, rng: &mut Rng) -> InvaderTemplate {
    let pool: &[InvaderTemplate] = match dimension {
        "minecraft:the_nether" => &[
            InvaderTemplate { entity_id: "minecraft:wither_skeleton", title: "Ashbound", bonus_health: 24 },
            InvaderTemplate { entity_id: "minecraft:piglin_brute", title: "Gilded", bonus_health: 30 },
            InvaderTemplate { entity_id: "minecraft:blaze", title: "Cindered", bonus_health: 20 },
        ],
        "minecraft:the_end" => &[
            InvaderTemplate { entity_id: "minecraft:enderman", title: "Voidtouched", bonus_health: 36 },
            InvaderTemplate { entity_id: "minecraft:shulker", title: "Bastioned", bonus_health: 28 },
        ],
        _ => &[
            InvaderTemplate { entity_id: "minecraft:zombie", title: "Risen", bonus_health: 20 },
            InvaderTemplate { entity_id: "minecraft:skeleton", title: "Sharpshooter", bonus_health: 18 },
            InvaderTemplate { entity_id: "minecraft:vindicator", title: "Ravager-Sworn", bonus_health: 28 },
            InvaderTemplate { entity_id: "minecraft:husk", title: "Sunken", bonus_health: 22 },
        ],
    };
    let idx = (rng.next_u64() as usize) % pool.len();
    let mut picked = pool[idx];
    picked.bonus_health += (tier as u32) * 16;
    picked
}

// ---------------------------------------------------------------------------
// Command Parser (`/apoth ...` and `/apotheosis ...`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub enum ApothCommand {
    Info,
    TierGet,
    TierSet(WorldTier),
    RaritySet(Rarity),
    AffixList,
    AffixApply { id: String, level: f32 },
    GemList,
    GemGive { id: String, purity: Purity },
    GemCut,
    Reforge(Option<Rarity>),
    Salvage,
    SocketAdd,
    SocketInsert { id: String, purity: Purity },
    SocketWithdraw,
    Boss(Option<WorldTier>),
    Help,
}

pub fn parse_command(raw: &str) -> Option<Result<ApothCommand, String>> {
    let trimmed = raw.trim().strip_prefix('/').unwrap_or(raw.trim());
    let mut parts = trimmed.split_whitespace();
    let root = parts.next()?.to_ascii_lowercase();
    if root != "apoth" && root != "apotheosis" {
        return None;
    }
    let Some(sub) = parts.next() else {
        return Some(Ok(ApothCommand::Info));
    };
    match sub.to_ascii_lowercase().as_str() {
        "info" => Some(Ok(ApothCommand::Info)),
        "help" => Some(Ok(ApothCommand::Help)),
        "tier" | "world_tier" => match parts.next() {
            None => Some(Ok(ApothCommand::TierGet)),
            Some(arg) => match WorldTier::parse(arg) {
                Some(t) => Some(Ok(ApothCommand::TierSet(t))),
                None => Some(Err(format!(
                    "Unknown world tier '{arg}'. Valid: haven, frontier, ascent, summit, pinnacle"
                ))),
            },
        },
        "rarity" => match parts.next() {
            None => Some(Err("Usage: /apoth rarity <common|uncommon|rare|epic|mythic>".into())),
            Some(arg) => match Rarity::parse(arg) {
                Some(r) => Some(Ok(ApothCommand::RaritySet(r))),
                None => Some(Err(format!("Unknown rarity '{arg}'."))),
            },
        },
        "affix" => match parts.next().map(|s| s.to_ascii_lowercase()).as_deref() {
            None | Some("list") => Some(Ok(ApothCommand::AffixList)),
            Some("apply") => {
                let Some(id) = parts.next() else {
                    return Some(Err("Usage: /apoth affix apply <id> [level 0.0..1.0]".into()));
                };
                let level = match parts.next() {
                    None => 0.75,
                    Some(lv) => match lv.parse::<f32>() {
                        Ok(v) if v.is_finite() => v.clamp(0.0, 1.0),
                        _ => return Some(Err(format!("Invalid level '{lv}'."))),
                    },
                };
                Some(Ok(ApothCommand::AffixApply {
                    id: id.to_string(),
                    level,
                }))
            }
            Some(other) => Some(Err(format!("Unknown affix subcommand '{other}'."))),
        },
        "gem" => match parts.next().map(|s| s.to_ascii_lowercase()).as_deref() {
            None | Some("list") => Some(Ok(ApothCommand::GemList)),
            Some("give") => {
                let Some(id) = parts.next() else {
                    return Some(Err("Usage: /apoth gem give <id> [purity]".into()));
                };
                let purity = match parts.next() {
                    None => Purity::Normal,
                    Some(p) => match Purity::parse(p) {
                        Some(v) => v,
                        None => return Some(Err(format!("Unknown purity '{p}'."))),
                    },
                };
                Some(Ok(ApothCommand::GemGive {
                    id: id.to_string(),
                    purity,
                }))
            }
            Some("cut") => Some(Ok(ApothCommand::GemCut)),
            Some(other) => Some(Err(format!("Unknown gem subcommand '{other}'."))),
        },
        "reforge" => match parts.next() {
            None => Some(Ok(ApothCommand::Reforge(None))),
            Some(arg) => match Rarity::parse(arg) {
                Some(r) => Some(Ok(ApothCommand::Reforge(Some(r)))),
                None => Some(Err(format!("Unknown rarity '{arg}'."))),
            },
        },
        "salvage" => Some(Ok(ApothCommand::Salvage)),
        "socket" => match parts.next().map(|s| s.to_ascii_lowercase()).as_deref() {
            Some("add") => Some(Ok(ApothCommand::SocketAdd)),
            Some("withdraw") => Some(Ok(ApothCommand::SocketWithdraw)),
            Some("insert") => {
                let Some(id) = parts.next() else {
                    return Some(Err("Usage: /apoth socket insert <gem_id> [purity]".into()));
                };
                let purity = match parts.next() {
                    None => Purity::Normal,
                    Some(p) => match Purity::parse(p) {
                        Some(v) => v,
                        None => return Some(Err(format!("Unknown purity '{p}'."))),
                    },
                };
                Some(Ok(ApothCommand::SocketInsert {
                    id: id.to_string(),
                    purity,
                }))
            }
            _ => Some(Err(
                "Usage: /apoth socket <add|insert <gem_id> [purity]|withdraw>".into(),
            )),
        },
        "boss" => match parts.next() {
            None => Some(Ok(ApothCommand::Boss(None))),
            Some(arg) => match WorldTier::parse(arg) {
                Some(t) => Some(Ok(ApothCommand::Boss(Some(t)))),
                None => Some(Err(format!("Unknown tier '{arg}'."))),
            },
        },
        other => Some(Err(format!(
            "Unknown /apoth subcommand '{other}'. Try /apoth help"
        ))),
    }
}

pub const HOSTILE_MOBS: &[&str] = &[
    "minecraft:zombie",
    "minecraft:husk",
    "minecraft:drowned",
    "minecraft:zombie_villager",
    "minecraft:skeleton",
    "minecraft:stray",
    "minecraft:bogged",
    "minecraft:wither_skeleton",
    "minecraft:creeper",
    "minecraft:spider",
    "minecraft:cave_spider",
    "minecraft:enderman",
    "minecraft:witch",
    "minecraft:pillager",
    "minecraft:vindicator",
    "minecraft:evoker",
    "minecraft:ravager",
    "minecraft:blaze",
    "minecraft:piglin_brute",
    "minecraft:hoglin",
    "minecraft:zoglin",
    "minecraft:warden",
    "minecraft:breeze",
    "minecraft:shulker",
    "minecraft:guardian",
    "minecraft:elder_guardian",
];

pub fn is_hostile_mob(entity_kind: &str) -> bool {
    HOSTILE_MOBS.contains(&entity_kind)
}
