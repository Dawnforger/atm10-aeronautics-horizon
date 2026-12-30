//! Pure domain rules for Create Aquatic Ambitions (zero Horizon types; unit-tested in tests/logic).
//!
//! Ported from `create_aquatic_ambitions-1.21.1-2.0.4.jar` (MIT, Davi Oliva):
//! - `CAAConduitCageConfig` defaults and bounds
//! - `MechanicalConduitBlock` & `MechanicalConduitBlockEntity` state machine
//! - All 24 `conduit_effect/*.json` definitions & fluid tags
//! - All 47 vanilla/CAA `create_aquatic_ambitions:channeling` recipes
//! - All 20 vanilla coral silkless loot modifiers

use std::collections::BTreeMap;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "create_aquatic_ambitions";

/// Registered block ids.
pub const BLOCK_PRISMARINE_ALLOY: &str = "create_aquatic_ambitions:prismarine_alloy_block";
pub const BLOCK_MECHANICAL_CONDUIT: &str = "create_aquatic_ambitions:mechanical_conduit";
pub const BLOCK_FAKE_ACTIVE_CONDUIT: &str = "create_aquatic_ambitions:fake_active_conduit";

/// Registered standalone item ids.
pub const ITEM_PRISMARINE_ALLOY: &str = "create_aquatic_ambitions:prismarine_alloy";
pub const ITEM_PRISMARINE_ALLOY_ROD: &str = "create_aquatic_ambitions:prismarine_alloy_rod";
pub const ITEM_CALCIUM_RICH_POWDER: &str = "create_aquatic_ambitions:calcium_rich_powder";
pub const ITEM_SPIKY_SHELL: &str = "create_aquatic_ambitions:spiky_shell";
pub const ITEM_SUSPICIOUS_ROCK: &str = "create_aquatic_ambitions:suspicious_rock";

/// Custom recipe type id for fan channeling.
pub const RECIPE_TYPE_CHANNELING: &str = "create_aquatic_ambitions:channeling";

/// Exact NBT keys used by `MechanicalConduitBlockEntity.write/read`.
pub const NBT_AWAKENED_TIME: &str = "awakenedTimeRemaining";
pub const NBT_CONDUIT_EFFECTS: &str = "ConduitEffects";
pub const NBT_EFFECT_AMPLIFIERS: &str = "ConduitEffectAmplifiers";
pub const NBT_SELECTION_MODE: &str = "EntitySelectionMode";

/// Exact constants from `CAAConduitCageConfig.java` and `MechanicalConduitBlockEntity.java`.
pub const DEFAULT_RANGE: i32 = 32;
pub const MIN_RANGE: i32 = 4;
pub const MAX_RANGE: i32 = 96;

pub const DEFAULT_WATER_CONVERSION_SEC: i32 = 20;
pub const DEFAULT_POTION_CONVERSION_SEC: i32 = 300;
pub const DEFAULT_FLUID_CONVERSION_SEC: i32 = 60;

pub const DEFAULT_AWAKENED_LIMIT_SEC: i32 = 7200;
pub const TICKS_PER_SECOND: i32 = 20;
pub const BUCKET_MB: i32 = 1000;
pub const POTION_BOTTLE_MB: i32 = 250;
pub const DEFAULT_FLUID_CAPACITY_MB: i32 = 1000;

/// Applied mob effect duration and refresh threshold in ticks.
pub const APPLIED_EFFECT_DURATION_TICKS: i32 = 260;
pub const EFFECT_REFRESH_THRESHOLD_TICKS: i32 = 210;

/// Remaining fire ticks set by the burning conduit effect (lava).
pub const BURNING_FIRE_TICKS: i32 = 100;

/// Light levels from `MechanicalConduitBlock.getLight`.
pub const LIGHT_IDLE: u8 = 8;
pub const LIGHT_AWAKENED: u8 = 15;

/// Validate a Horizon namespace/resource id segment.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Config parameters matching `CAAConduitCageConfig`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConduitCageConfig {
    pub range: i32,
    pub water_conversion_sec: i32,
    pub potion_conversion_sec: i32,
    pub fluid_conversion_sec: i32,
    pub awakened_time_limit_sec: i32,
    pub fluid_capacity_mb: i32,
}

impl Default for ConduitCageConfig {
    fn default() -> Self {
        Self {
            range: DEFAULT_RANGE,
            water_conversion_sec: DEFAULT_WATER_CONVERSION_SEC,
            potion_conversion_sec: DEFAULT_POTION_CONVERSION_SEC,
            fluid_conversion_sec: DEFAULT_FLUID_CONVERSION_SEC,
            awakened_time_limit_sec: DEFAULT_AWAKENED_LIMIT_SEC,
            fluid_capacity_mb: DEFAULT_FLUID_CAPACITY_MB,
        }
    }
}

impl ConduitCageConfig {
    pub fn awakened_ticks_limit(&self) -> i32 {
        self.awakened_time_limit_sec.saturating_mul(TICKS_PER_SECOND)
    }

    pub fn clamped(self) -> Self {
        Self {
            range: self.range.clamp(MIN_RANGE, MAX_RANGE),
            water_conversion_sec: self.water_conversion_sec.clamp(5, 600),
            potion_conversion_sec: self.potion_conversion_sec.clamp(5, 3600),
            fluid_conversion_sec: self.fluid_conversion_sec.clamp(5, 1200),
            awakened_time_limit_sec: self.awakened_time_limit_sec.clamp(1, 12000),
            fluid_capacity_mb: self.fluid_capacity_mb.clamp(1000, 256_000),
        }
    }
}

/// Conduit block state property `conduit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConduitPowerLevel {
    #[default]
    Idle,
    Awakened,
}

impl ConduitPowerLevel {
    pub fn is_awakened(self) -> bool {
        matches!(self, Self::Awakened)
    }

    pub fn state_name(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Awakened => "awakened",
        }
    }

    pub fn light_level(self) -> u8 {
        match self {
            Self::Idle => LIGHT_IDLE,
            Self::Awakened => LIGHT_AWAKENED,
        }
    }
}

/// Exact enum matching `MechanicalConduitBlockEntity.EntitySelectionMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EntitySelectionMode {
    #[default]
    Everyone = 0,
    Players = 1,
    FriendlyMobs = 2,
    PlayersFriendlyMobs = 3,
    Monsters = 4,
}

impl EntitySelectionMode {
    pub const ALL: [Self; 5] = [
        Self::Everyone,
        Self::Players,
        Self::FriendlyMobs,
        Self::PlayersFriendlyMobs,
        Self::Monsters,
    ];

    pub fn next(self) -> Self {
        match self {
            Self::Everyone => Self::Players,
            Self::Players => Self::FriendlyMobs,
            Self::FriendlyMobs => Self::PlayersFriendlyMobs,
            Self::PlayersFriendlyMobs => Self::Monsters,
            Self::Monsters => Self::Everyone,
        }
    }

    pub fn as_id(self) -> &'static str {
        match self {
            Self::Everyone => "everyone",
            Self::Players => "players",
            Self::FriendlyMobs => "friendly_mobs",
            Self::PlayersFriendlyMobs => "players_friendly_mobs",
            Self::Monsters => "monsters",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Everyone => "Everyone",
            Self::Players => "Players",
            Self::FriendlyMobs => "Friendly Mobs",
            Self::PlayersFriendlyMobs => "Players and Friendly Mobs",
            Self::Monsters => "Monsters",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "0" | "everyone" | "all" => Some(Self::Everyone),
            "1" | "players" | "player" => Some(Self::Players),
            "2" | "friendly" | "friendly_mobs" | "passive" => Some(Self::FriendlyMobs),
            "3" | "players_friendly_mobs" | "players_and_friendly_mobs" | "allies" => {
                Some(Self::PlayersFriendlyMobs)
            }
            "4" | "monsters" | "monster" | "hostile" | "enemies" => Some(Self::Monsters),
            _ => None,
        }
    }

    pub fn from_ordinal(ord: i32) -> Self {
        match ord {
            1 => Self::Players,
            2 => Self::FriendlyMobs,
            3 => Self::PlayersFriendlyMobs,
            4 => Self::Monsters,
            _ => Self::Everyone,
        }
    }

    /// Exact match to `MechanicalConduitBlockEntity.entityMatchesSelector`.
    pub fn matches(self, kind: EntityKind) -> bool {
        match self {
            Self::Everyone => true,
            Self::Players => kind.is_player,
            Self::Monsters => kind.is_enemy,
            Self::FriendlyMobs => kind.is_pathfinder_mob && !kind.is_monster,
            Self::PlayersFriendlyMobs => {
                (kind.is_pathfinder_mob && !kind.is_monster) || kind.is_player
            }
        }
    }
}

/// Abstract entity classification matching Java's `instanceof` checks in `entityMatchesSelector`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntityKind {
    pub is_player: bool,
    pub is_pathfinder_mob: bool,
    pub is_monster: bool,
    pub is_enemy: bool,
}

impl EntityKind {
    pub const PLAYER: Self = Self {
        is_player: true,
        is_pathfinder_mob: false,
        is_monster: false,
        is_enemy: false,
    };
    pub const FRIENDLY_MOB: Self = Self {
        is_player: false,
        is_pathfinder_mob: true,
        is_monster: false,
        is_enemy: false,
    };
    pub const MONSTER: Self = Self {
        is_player: false,
        is_pathfinder_mob: true,
        is_monster: true,
        is_enemy: true,
    };
    pub const NON_MONSTER_ENEMY: Self = Self {
        // e.g. slime, ghast, phantom, shulker, ender_dragon
        is_player: false,
        is_pathfinder_mob: false,
        is_monster: false,
        is_enemy: true,
    };
    pub const OTHER_LIVING: Self = Self {
        // e.g. armor_stand, bat, squid
        is_player: false,
        is_pathfinder_mob: false,
        is_monster: false,
        is_enemy: false,
    };

    /// Classify a vanilla entity type id (best-effort without direct JVM `instanceof`).
    pub fn classify_id(type_id: &str) -> Self {
        let short = type_id.strip_prefix("minecraft:").unwrap_or(type_id);
        match short {
            "player" => Self::PLAYER,
            "slime" | "magma_cube" | "ghast" | "phantom" | "shulker" | "ender_dragon"
            | "hoglin" => Self::NON_MONSTER_ENEMY,
            "zombie" | "zombie_villager" | "husk" | "drowned" | "skeleton" | "stray"
            | "bogged" | "wither_skeleton" | "creeper" | "spider" | "cave_spider" | "enderman"
            | "endermite" | "silverfish" | "witch" | "blaze" | "breeze" | "guardian"
            | "elder_guardian" | "pillager" | "vindicator" | "evoker" | "ravager" | "vex"
            | "wither" | "warden" | "zoglin" | "piglin_brute" | "creaking" => Self::MONSTER,
            "armor_stand" | "bat" | "squid" | "glow_squid" | "cod" | "salmon" | "pufferfish"
            | "tropical_fish" | "tadpole" | "dolphin" | "allay" => Self::OTHER_LIVING,
            _ => Self::FRIENDLY_MOB,
        }
    }
}

/// Behavior matching `MechanicalConduitEffectDefinition.Behavior`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectBehavior {
    Apply,
    ClearEffects,
    SetOnFire,
}

/// Static definition corresponding to `data/create_aquatic_ambitions/create_aquatic_ambitions/conduit_effect/*.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConduitEffectDef {
    pub id: &'static str,
    pub behavior: EffectBehavior,
    pub color: u32,
    pub lang_key: &'static str,
    pub mob_effect: Option<&'static str>,
    pub fluid_tag: &'static str,
    pub bound_fluids: &'static [&'static str],
}

/// All 24 conduit effect definitions from the jar, sorted by id.
pub const CONDUIT_EFFECTS: &[ConduitEffectDef] = &[
    ConduitEffectDef {
        id: "create_aquatic_ambitions:burning",
        behavior: EffectBehavior::SetOnFire,
        color: 0xE2AA22,
        lang_key: "tooltip.create_aquatic_ambitions.effect.burning",
        mob_effect: None,
        fluid_tag: "create_aquatic_ambitions:conduit_effects/sets_on_fire",
        bound_fluids: &["minecraft:lava"],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:clear",
        behavior: EffectBehavior::ClearEffects,
        color: 0xFFFFFF,
        lang_key: "tooltip.create_aquatic_ambitions.effect.cleansing",
        mob_effect: None,
        fluid_tag: "create_aquatic_ambitions:conduit_effects/clears_effects",
        bound_fluids: &["minecraft:milk"],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:conduit_power",
        behavior: EffectBehavior::Apply,
        color: 0x1DC2D1,
        lang_key: "effect.minecraft.conduit_power",
        mob_effect: Some("minecraft:conduit_power"),
        fluid_tag: "create_aquatic_ambitions:mechanical_conduit_fuel",
        bound_fluids: &["minecraft:water"],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:fire_resistance",
        behavior: EffectBehavior::Apply,
        color: 0xE49A3A,
        lang_key: "effect.minecraft.fire_resistance",
        mob_effect: Some("minecraft:fire_resistance"),
        fluid_tag: "create_aquatic_ambitions:conduit_effects/gives_fire_resistance",
        bound_fluids: &[],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:haste",
        behavior: EffectBehavior::Apply,
        color: 0xD9C043,
        lang_key: "effect.minecraft.haste",
        mob_effect: Some("minecraft:haste"),
        fluid_tag: "create_aquatic_ambitions:conduit_effects/gives_haste",
        bound_fluids: &["create:tea"],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:infested",
        behavior: EffectBehavior::Apply,
        color: 0x8C9B8C,
        lang_key: "effect.minecraft.infested",
        mob_effect: Some("minecraft:infested"),
        fluid_tag: "create_aquatic_ambitions:conduit_effects/gives_infested",
        bound_fluids: &[],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:invisibility",
        behavior: EffectBehavior::Apply,
        color: 0x7F8392,
        lang_key: "effect.minecraft.invisibility",
        mob_effect: Some("minecraft:invisibility"),
        fluid_tag: "create_aquatic_ambitions:conduit_effects/gives_invisibility",
        bound_fluids: &[],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:jump_boost",
        behavior: EffectBehavior::Apply,
        color: 0x23FC4D,
        lang_key: "effect.minecraft.jump_boost",
        mob_effect: Some("minecraft:jump_boost"),
        fluid_tag: "create_aquatic_ambitions:conduit_effects/gives_jump",
        bound_fluids: &[],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:luck",
        behavior: EffectBehavior::Apply,
        color: 0x339900,
        lang_key: "effect.minecraft.luck",
        mob_effect: Some("minecraft:luck"),
        fluid_tag: "create_aquatic_ambitions:conduit_effects/gives_luck",
        bound_fluids: &[],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:night_vision",
        behavior: EffectBehavior::Apply,
        color: 0x1F1FA1,
        lang_key: "effect.minecraft.night_vision",
        mob_effect: Some("minecraft:night_vision"),
        fluid_tag: "create_aquatic_ambitions:conduit_effects/gives_night_vision",
        bound_fluids: &[],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:oozing",
        behavior: EffectBehavior::Apply,
        color: 0x99FFA3,
        lang_key: "effect.minecraft.oozing",
        mob_effect: Some("minecraft:oozing"),
        fluid_tag: "create_aquatic_ambitions:conduit_effects/gives_oozing",
        bound_fluids: &[],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:poison",
        behavior: EffectBehavior::Apply,
        color: 0x4E9331,
        lang_key: "effect.minecraft.poison",
        mob_effect: Some("minecraft:poison"),
        fluid_tag: "create_aquatic_ambitions:conduit_effects/gives_poison",
        bound_fluids: &[],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:regeneration",
        behavior: EffectBehavior::Apply,
        color: 0xCD5CAB,
        lang_key: "effect.minecraft.regeneration",
        mob_effect: Some("minecraft:regeneration"),
        fluid_tag: "create_aquatic_ambitions:conduit_effects/gives_regen",
        bound_fluids: &[],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:resistance",
        behavior: EffectBehavior::Apply,
        color: 0x8F45ED,
        lang_key: "effect.minecraft.resistance",
        mob_effect: Some("minecraft:resistance"),
        fluid_tag: "create_aquatic_ambitions:conduit_effects/gives_resistance",
        bound_fluids: &[],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:saturation",
        behavior: EffectBehavior::Apply,
        color: 0xF82421,
        lang_key: "effect.minecraft.saturation",
        mob_effect: Some("minecraft:saturation"),
        fluid_tag: "create_aquatic_ambitions:conduit_effects/gives_saturation",
        bound_fluids: &["create:honey", "create:chocolate"],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:slow_falling",
        behavior: EffectBehavior::Apply,
        color: 0xFFEFD1,
        lang_key: "effect.minecraft.slow_falling",
        mob_effect: Some("minecraft:slow_falling"),
        fluid_tag: "create_aquatic_ambitions:conduit_effects/gives_slow_fall",
        bound_fluids: &[],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:slowness",
        behavior: EffectBehavior::Apply,
        color: 0x5A6C81,
        lang_key: "effect.minecraft.slowness",
        mob_effect: Some("minecraft:slowness"),
        fluid_tag: "create_aquatic_ambitions:conduit_effects/gives_slowness",
        bound_fluids: &[],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:speed",
        behavior: EffectBehavior::Apply,
        color: 0x7CAFC6,
        lang_key: "effect.minecraft.speed",
        mob_effect: Some("minecraft:speed"),
        fluid_tag: "create_aquatic_ambitions:conduit_effects/gives_speed",
        bound_fluids: &[],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:strength",
        behavior: EffectBehavior::Apply,
        color: 0xFCC500,
        lang_key: "effect.minecraft.strength",
        mob_effect: Some("minecraft:strength"),
        fluid_tag: "create_aquatic_ambitions:conduit_effects/gives_strength",
        bound_fluids: &[],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:water_breathing",
        behavior: EffectBehavior::Apply,
        color: 0x96D7BE,
        lang_key: "effect.minecraft.water_breathing",
        mob_effect: Some("minecraft:water_breathing"),
        fluid_tag: "create_aquatic_ambitions:conduit_effects/gives_water_breathing",
        bound_fluids: &[],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:weakness",
        behavior: EffectBehavior::Apply,
        color: 0x484D48,
        lang_key: "effect.minecraft.weakness",
        mob_effect: Some("minecraft:weakness"),
        fluid_tag: "create_aquatic_ambitions:conduit_effects/gives_weakness",
        bound_fluids: &[],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:weaving",
        behavior: EffectBehavior::Apply,
        color: 0x78695A,
        lang_key: "effect.minecraft.weaving",
        mob_effect: Some("minecraft:weaving"),
        fluid_tag: "create_aquatic_ambitions:conduit_effects/gives_weaving",
        bound_fluids: &[],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:wind_charged",
        behavior: EffectBehavior::Apply,
        color: 0xBDC9FF,
        lang_key: "effect.minecraft.wind_charged",
        mob_effect: Some("minecraft:wind_charged"),
        fluid_tag: "create_aquatic_ambitions:conduit_effects/gives_wind",
        bound_fluids: &[],
    },
    ConduitEffectDef {
        id: "create_aquatic_ambitions:wither",
        behavior: EffectBehavior::Apply,
        color: 0x352A27,
        lang_key: "effect.minecraft.wither",
        mob_effect: Some("minecraft:wither"),
        fluid_tag: "create_aquatic_ambitions:conduit_effects/gives_wither",
        bound_fluids: &[],
    },
];

pub fn find_effect_def(id: &str) -> Option<&'static ConduitEffectDef> {
    let full = if id.contains(':') {
        id
    } else {
        // Check short name match
        return CONDUIT_EFFECTS
            .iter()
            .find(|d| d.id.strip_prefix("create_aquatic_ambitions:") == Some(id));
    };
    CONDUIT_EFFECTS.iter().find(|d| d.id == full)
}

/// Active timer & amplifier for a single conduit effect.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConduitEffectSlot {
    pub ticks: f32,
    pub amplifier: i32,
}

impl Default for ConduitEffectSlot {
    fn default() -> Self {
        Self {
            ticks: 0.0,
            amplifier: 0,
        }
    }
}

impl ConduitEffectSlot {
    pub fn int_ticks(self) -> i32 {
        self.ticks.floor() as i32
    }

    pub fn is_active(self) -> bool {
        self.ticks > 0.0
    }

    pub fn upgrade_amplifier(&mut self, amp: i32) {
        if amp > self.amplifier {
            self.amplifier = amp;
        }
    }
}

/// Action emitted by a single `MechanicalConduitState::tick()` step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConduitAction {
    ApplyEffect { mob_effect: &'static str, amplifier: i32 },
    ClearEffects,
    SetOnFire,
}

/// Pure-Rust state machine matching `MechanicalConduitBlockEntity`.
#[derive(Debug, Clone, PartialEq)]
pub struct MechanicalConduitState {
    pub awakened_ticks: i32,
    pub selection_mode: EntitySelectionMode,
    pub effects: BTreeMap<&'static str, ConduitEffectSlot>,
    pub insertion_forbidden: bool,
}

impl Default for MechanicalConduitState {
    fn default() -> Self {
        Self {
            awakened_ticks: 0,
            selection_mode: EntitySelectionMode::Everyone,
            effects: BTreeMap::new(),
            insertion_forbidden: false,
        }
    }
}

impl MechanicalConduitState {
    pub fn power_level(&self) -> ConduitPowerLevel {
        if self.awakened_ticks > 0 {
            ConduitPowerLevel::Awakened
        } else {
            ConduitPowerLevel::Idle
        }
    }

    /// Ticks added per mB of fluid, matching `MechanicalConduitBlockEntity.getConversionRate`.
    pub fn conversion_rate(fluid_id: &str, cfg: ConduitCageConfig) -> f32 {
        let sec = if fluid_id == "minecraft:water" {
            cfg.water_conversion_sec
        } else if fluid_id == "create:potion" || fluid_id == "minecraft:potion" {
            cfg.potion_conversion_sec
        } else {
            cfg.fluid_conversion_sec
        };
        (sec * TICKS_PER_SECOND) as f32 / 1000.0
    }

    /// Feed a fluid (by id) with optional potion effects `(mob_effect_id, amplifier)`.
    /// Returns the number of conduit effects that gained ticks.
    pub fn feed_fluid(
        &mut self,
        fluid_id: &str,
        amount_mb: i32,
        potion_effects: &[(&str, i32)],
        cfg: ConduitCageConfig,
    ) -> usize {
        if amount_mb <= 0 {
            return 0;
        }
        let limit = cfg.awakened_ticks_limit();
        let rate = Self::conversion_rate(fluid_id, cfg);
        let delta = rate * amount_mb as f32;
        let mut matched = 0usize;

        for def in CONDUIT_EFFECTS {
            let tag_match = def.bound_fluids.contains(&fluid_id);
            let mut potion_amp: Option<i32> = None;
            if let Some(target_mob_effect) = def.mob_effect {
                for (eff_id, amp) in potion_effects {
                    if *eff_id == target_mob_effect {
                        potion_amp = Some(*amp);
                        break;
                    }
                }
            }

            if tag_match || potion_amp.is_some() {
                let slot = self.effects.entry(def.id).or_default();
                if let Some(amp) = potion_amp {
                    slot.upgrade_amplifier(amp);
                }
                slot.ticks += delta;
                if slot.int_ticks() > limit {
                    slot.ticks = limit as f32;
                }
                matched += 1;
            }
            if let Some(slot) = self.effects.get(def.id)
                && slot.int_ticks() >= limit
            {
                self.insertion_forbidden = true;
            }
        }

        // Also allow direct feeding by effect short/full id (for `/caa feed`)
        if matched == 0
            && let Some(def) = find_effect_def(fluid_id)
        {
            let slot = self.effects.entry(def.id).or_default();
            if let Some((_, amp)) = potion_effects.first() {
                slot.upgrade_amplifier(*amp);
            }
            slot.ticks += delta;
            if slot.int_ticks() > limit {
                slot.ticks = limit as f32;
            }
            if slot.int_ticks() >= limit {
                self.insertion_forbidden = true;
            }
            matched = 1;
        }

        self.recompute_awakened_ticks();
        matched
    }

    /// Recompute `awakened_ticks` as the max remaining ticks across all effects.
    pub fn recompute_awakened_ticks(&mut self) {
        self.awakened_ticks = self
            .effects
            .values()
            .map(|s| s.int_ticks())
            .max()
            .unwrap_or(0);
    }

    /// Advance one server tick, matching `MechanicalConduitBlockEntity.tick()`.
    /// Returns the list of actions to apply to matching living entities in range.
    pub fn tick(&mut self, cfg: ConduitCageConfig) -> Vec<ConduitAction> {
        let limit = cfg.awakened_ticks_limit();
        let mut actions = Vec::new();
        let mut max_ticks = 0i32;

        for def in CONDUIT_EFFECTS {
            let Some(slot) = self.effects.get_mut(def.id) else {
                continue;
            };
            if slot.is_active() {
                slot.ticks -= 1.0;
                if slot.ticks < 0.0 {
                    slot.ticks = 0.0;
                }
                match def.behavior {
                    EffectBehavior::ClearEffects => actions.push(ConduitAction::ClearEffects),
                    EffectBehavior::SetOnFire => actions.push(ConduitAction::SetOnFire),
                    EffectBehavior::Apply => {
                        if let Some(mob_effect) = def.mob_effect {
                            actions.push(ConduitAction::ApplyEffect {
                                mob_effect,
                                amplifier: slot.amplifier,
                            });
                        }
                    }
                }
                if slot.int_ticks() < limit {
                    self.insertion_forbidden = false;
                }
                if slot.int_ticks() > max_ticks {
                    max_ticks = slot.int_ticks();
                }
            } else if slot.amplifier > 0 {
                slot.amplifier = 0;
            }
        }

        self.awakened_ticks = max_ticks;
        actions
    }

    /// List active `(def, ticks, amplifier)` entries in deterministic order.
    pub fn active_effects(&self) -> Vec<(&'static ConduitEffectDef, i32, i32)> {
        let mut out = Vec::new();
        for def in CONDUIT_EFFECTS {
            if let Some(slot) = self.effects.get(def.id)
                && slot.is_active()
            {
                out.push((def, slot.int_ticks(), slot.amplifier));
            }
        }
        out
    }

    /// Set remaining ticks directly (used when loading saved NBT).
    pub fn set_effect_ticks(&mut self, id: &str, ticks: i32, amplifier: i32) {
        if let Some(def) = find_effect_def(id) {
            if ticks > 0 {
                self.effects.insert(
                    def.id,
                    ConduitEffectSlot {
                        ticks: ticks as f32,
                        amplifier: amplifier.max(0),
                    },
                );
            } else {
                self.effects.remove(def.id);
            }
        }
        self.recompute_awakened_ticks();
    }
}

/// Exact distance check matching Java's `BlockPos.closerThan(Vec3i, double)` (strict `< range`).
pub fn is_within_range(origin: [i32; 3], target: [i32; 3], range: i32) -> bool {
    let dx = (origin[0] - target[0]) as f64;
    let dy = (origin[1] - target[1]) as f64;
    let dz = (origin[2] - target[2]) as f64;
    let r = range as f64;
    dx * dx + dy * dy + dz * dz < r * r
}

/// Whether an existing mob effect should be refreshed (`duration < 210`).
pub fn should_refresh_effect(existing_duration_ticks: Option<i32>) -> bool {
    match existing_duration_ticks {
        None => true,
        Some(d) => d < EFFECT_REFRESH_THRESHOLD_TICKS,
    }
}

/// Exact duration formatter matching `MechanicalConduitBlockEntity.tickToDuration`.
pub fn tick_to_duration(ticks: i32, awakened_ticks_limit: i32) -> String {
    if ticks >= awakened_ticks_limit - 10 {
        return "∞".to_string();
    }
    let total_seconds = (ticks.max(0)) / TICKS_PER_SECOND;
    let hours = total_seconds / 3600;
    let minutes = (total_seconds / 60) % 60;
    let seconds = total_seconds % 60;
    if hours > 0 {
        format!("{hours:02}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    }
}

/// Map a bucket item id to its fluid id for direct conduit cage feeding.
pub fn bucket_to_fluid(item_id: &str) -> Option<(&'static str, &'static str)> {
    match item_id {
        "minecraft:water_bucket" => Some(("minecraft:water", "minecraft:bucket")),
        "minecraft:lava_bucket" => Some(("minecraft:lava", "minecraft:bucket")),
        "minecraft:milk_bucket" => Some(("minecraft:milk", "minecraft:bucket")),
        _ => None,
    }
}

/// Map a vanilla MC 1.21.1 / 26.4.1 potion id (e.g. `minecraft:strong_strength`)
/// to its `(mob_effect_id, amplifier)` list for direct potion bottle feeding.
pub fn potion_id_to_effects(potion_id: &str) -> &'static [(&'static str, i32)] {
    let short = potion_id.strip_prefix("minecraft:").unwrap_or(potion_id);
    match short {
        "night_vision" | "long_night_vision" => &[("minecraft:night_vision", 0)],
        "invisibility" | "long_invisibility" => &[("minecraft:invisibility", 0)],
        "leaping" | "long_leaping" => &[("minecraft:jump_boost", 0)],
        "strong_leaping" => &[("minecraft:jump_boost", 1)],
        "fire_resistance" | "long_fire_resistance" => &[("minecraft:fire_resistance", 0)],
        "swiftness" | "long_swiftness" => &[("minecraft:speed", 0)],
        "strong_swiftness" => &[("minecraft:speed", 1)],
        "slowness" | "long_slowness" => &[("minecraft:slowness", 0)],
        "strong_slowness" => &[("minecraft:slowness", 3)],
        "turtle_master" | "long_turtle_master" => {
            &[("minecraft:slowness", 3), ("minecraft:resistance", 2)]
        }
        "strong_turtle_master" => &[("minecraft:slowness", 5), ("minecraft:resistance", 3)],
        "water_breathing" | "long_water_breathing" => &[("minecraft:water_breathing", 0)],
        "poison" | "long_poison" => &[("minecraft:poison", 0)],
        "strong_poison" => &[("minecraft:poison", 1)],
        "regeneration" | "long_regeneration" => &[("minecraft:regeneration", 0)],
        "strong_regeneration" => &[("minecraft:regeneration", 1)],
        "strength" | "long_strength" => &[("minecraft:strength", 0)],
        "strong_strength" => &[("minecraft:strength", 1)],
        "weakness" | "long_weakness" => &[("minecraft:weakness", 0)],
        "luck" => &[("minecraft:luck", 0)],
        "slow_falling" | "long_slow_falling" => &[("minecraft:slow_falling", 0)],
        "wind_charged" => &[("minecraft:wind_charged", 0)],
        "weaving" => &[("minecraft:weaving", 0)],
        "oozing" => &[("minecraft:oozing", 0)],
        "infested" => &[("minecraft:infested", 0)],
        _ => &[],
    }
}

/// A single output entry of a `create_aquatic_ambitions:channeling` recipe.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChannelingOutput {
    pub item_id: &'static str,
    pub count: u32,
    pub chance: f32,
}

/// A channeling recipe loaded from `data/create_aquatic_ambitions/recipe/channeling/*.json`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChannelingRecipe {
    pub id: &'static str,
    pub input: &'static str,
    pub outputs: &'static [ChannelingOutput],
}

/// All 47 vanilla/CAA channeling recipes (30 optional `upgrade_aquatic` compat recipes excluded).
pub const CHANNELING_RECIPES: &[ChannelingRecipe] = &[
    // Coral blocks (5)
    ChannelingRecipe { id: "brain_coral_block", input: "minecraft:dead_brain_coral_block", outputs: &[ChannelingOutput { item_id: "minecraft:brain_coral_block", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "bubble_coral_block", input: "minecraft:dead_bubble_coral_block", outputs: &[ChannelingOutput { item_id: "minecraft:bubble_coral_block", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "fire_coral_block", input: "minecraft:dead_fire_coral_block", outputs: &[ChannelingOutput { item_id: "minecraft:fire_coral_block", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "horn_coral_block", input: "minecraft:dead_horn_coral_block", outputs: &[ChannelingOutput { item_id: "minecraft:horn_coral_block", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "tube_coral_block", input: "minecraft:dead_tube_coral_block", outputs: &[ChannelingOutput { item_id: "minecraft:tube_coral_block", count: 1, chance: 1.0 }] },
    // Corals (5)
    ChannelingRecipe { id: "brain_coral_revival", input: "minecraft:dead_brain_coral", outputs: &[ChannelingOutput { item_id: "minecraft:brain_coral", count: 1, chance: 1.0 }, ChannelingOutput { item_id: "minecraft:brain_coral", count: 1, chance: 0.25 }] },
    ChannelingRecipe { id: "bubble_coral_revival", input: "minecraft:dead_bubble_coral", outputs: &[ChannelingOutput { item_id: "minecraft:bubble_coral", count: 1, chance: 1.0 }, ChannelingOutput { item_id: "minecraft:bubble_coral", count: 1, chance: 0.25 }] },
    ChannelingRecipe { id: "fire_coral_revival", input: "minecraft:dead_fire_coral", outputs: &[ChannelingOutput { item_id: "minecraft:fire_coral", count: 1, chance: 1.0 }, ChannelingOutput { item_id: "minecraft:fire_coral", count: 1, chance: 0.25 }] },
    ChannelingRecipe { id: "horn_coral_revival", input: "minecraft:dead_horn_coral", outputs: &[ChannelingOutput { item_id: "minecraft:horn_coral", count: 1, chance: 1.0 }, ChannelingOutput { item_id: "minecraft:horn_coral", count: 1, chance: 0.25 }] },
    ChannelingRecipe { id: "tube_coral_revival", input: "minecraft:dead_tube_coral", outputs: &[ChannelingOutput { item_id: "minecraft:tube_coral", count: 1, chance: 1.0 }, ChannelingOutput { item_id: "minecraft:tube_coral", count: 1, chance: 0.25 }] },
    // Coral fans (5)
    ChannelingRecipe { id: "brain_coral_fan_revival", input: "minecraft:dead_brain_coral_fan", outputs: &[ChannelingOutput { item_id: "minecraft:brain_coral_fan", count: 1, chance: 1.0 }, ChannelingOutput { item_id: "minecraft:brain_coral_fan", count: 1, chance: 0.25 }] },
    ChannelingRecipe { id: "bubble_coral_fan_revival", input: "minecraft:dead_bubble_coral_fan", outputs: &[ChannelingOutput { item_id: "minecraft:bubble_coral_fan", count: 1, chance: 1.0 }, ChannelingOutput { item_id: "minecraft:bubble_coral_fan", count: 1, chance: 0.25 }] },
    ChannelingRecipe { id: "fire_coral_fan_revival", input: "minecraft:dead_fire_coral_fan", outputs: &[ChannelingOutput { item_id: "minecraft:fire_coral_fan", count: 1, chance: 1.0 }, ChannelingOutput { item_id: "minecraft:fire_coral_fan", count: 1, chance: 0.25 }] },
    ChannelingRecipe { id: "horn_coral_fan_revival", input: "minecraft:dead_horn_coral_fan", outputs: &[ChannelingOutput { item_id: "minecraft:horn_coral_fan", count: 1, chance: 1.0 }, ChannelingOutput { item_id: "minecraft:horn_coral_fan", count: 1, chance: 0.25 }] },
    ChannelingRecipe { id: "tube_coral_fan_revival", input: "minecraft:dead_tube_coral_fan", outputs: &[ChannelingOutput { item_id: "minecraft:tube_coral_fan", count: 1, chance: 1.0 }, ChannelingOutput { item_id: "minecraft:tube_coral_fan", count: 1, chance: 0.25 }] },
    // Exposed copper (9)
    ChannelingRecipe { id: "exposed_copper", input: "minecraft:copper_block", outputs: &[ChannelingOutput { item_id: "minecraft:exposed_copper", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "exposed_chiseled_copper", input: "minecraft:chiseled_copper", outputs: &[ChannelingOutput { item_id: "minecraft:exposed_chiseled_copper", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "exposed_copper_bulb", input: "minecraft:copper_bulb", outputs: &[ChannelingOutput { item_id: "minecraft:exposed_copper_bulb", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "exposed_copper_door", input: "minecraft:copper_door", outputs: &[ChannelingOutput { item_id: "minecraft:exposed_copper_door", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "exposed_copper_grate", input: "minecraft:copper_grate", outputs: &[ChannelingOutput { item_id: "minecraft:exposed_copper_grate", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "exposed_copper_trapdoor", input: "minecraft:copper_trapdoor", outputs: &[ChannelingOutput { item_id: "minecraft:exposed_copper_trapdoor", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "exposed_cut_copper", input: "minecraft:cut_copper", outputs: &[ChannelingOutput { item_id: "minecraft:exposed_cut_copper", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "exposed_cut_copper_slab", input: "minecraft:cut_copper_slab", outputs: &[ChannelingOutput { item_id: "minecraft:exposed_cut_copper_slab", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "exposed_cut_copper_stairs", input: "minecraft:cut_copper_stairs", outputs: &[ChannelingOutput { item_id: "minecraft:exposed_cut_copper_stairs", count: 1, chance: 1.0 }] },
    // Weathered copper (9)
    ChannelingRecipe { id: "weathered_copper", input: "minecraft:exposed_copper", outputs: &[ChannelingOutput { item_id: "minecraft:weathered_copper", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "weathered_chiseled_copper", input: "minecraft:exposed_chiseled_copper", outputs: &[ChannelingOutput { item_id: "minecraft:weathered_chiseled_copper", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "weathered_copper_bulb", input: "minecraft:exposed_copper_bulb", outputs: &[ChannelingOutput { item_id: "minecraft:weathered_copper_bulb", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "weathered_copper_door", input: "minecraft:exposed_copper_door", outputs: &[ChannelingOutput { item_id: "minecraft:weathered_copper_door", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "weathered_copper_grate", input: "minecraft:exposed_copper_grate", outputs: &[ChannelingOutput { item_id: "minecraft:weathered_copper_grate", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "weathered_copper_trapdoor", input: "minecraft:exposed_copper_trapdoor", outputs: &[ChannelingOutput { item_id: "minecraft:weathered_copper_trapdoor", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "weathered_cut_copper", input: "minecraft:exposed_cut_copper", outputs: &[ChannelingOutput { item_id: "minecraft:weathered_cut_copper", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "weathered_cut_copper_slab", input: "minecraft:exposed_cut_copper_slab", outputs: &[ChannelingOutput { item_id: "minecraft:weathered_cut_copper_slab", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "weathered_cut_copper_stairs", input: "minecraft:exposed_cut_copper_stairs", outputs: &[ChannelingOutput { item_id: "minecraft:weathered_cut_copper_stairs", count: 1, chance: 1.0 }] },
    // Oxidized copper (9)
    ChannelingRecipe { id: "oxidized_copper", input: "minecraft:weathered_copper", outputs: &[ChannelingOutput { item_id: "minecraft:oxidized_copper", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "oxidized_chiseled_copper", input: "minecraft:weathered_chiseled_copper", outputs: &[ChannelingOutput { item_id: "minecraft:oxidized_chiseled_copper", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "oxidized_copper_bulb", input: "minecraft:weathered_copper_bulb", outputs: &[ChannelingOutput { item_id: "minecraft:oxidized_copper_bulb", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "oxidized_copper_door", input: "minecraft:weathered_copper_door", outputs: &[ChannelingOutput { item_id: "minecraft:oxidized_copper_door", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "oxidized_copper_grate", input: "minecraft:weathered_copper_grate", outputs: &[ChannelingOutput { item_id: "minecraft:oxidized_copper_grate", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "oxidized_copper_trapdoor", input: "minecraft:weathered_copper_trapdoor", outputs: &[ChannelingOutput { item_id: "minecraft:oxidized_copper_trapdoor", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "oxidized_cut_copper", input: "minecraft:weathered_cut_copper", outputs: &[ChannelingOutput { item_id: "minecraft:oxidized_cut_copper", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "oxidized_cut_copper_slab", input: "minecraft:weathered_cut_copper_slab", outputs: &[ChannelingOutput { item_id: "minecraft:oxidized_cut_copper_slab", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "oxidized_cut_copper_stairs", input: "minecraft:weathered_cut_copper_stairs", outputs: &[ChannelingOutput { item_id: "minecraft:oxidized_cut_copper_stairs", count: 1, chance: 1.0 }] },
    // Misc (5)
    ChannelingRecipe { id: "heart_of_the_sea", input: "minecraft:ender_eye", outputs: &[ChannelingOutput { item_id: "minecraft:heart_of_the_sea", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "prismarine", input: "minecraft:flint", outputs: &[ChannelingOutput { item_id: "minecraft:prismarine_shard", count: 1, chance: 0.33 }] },
    ChannelingRecipe { id: "prismarine_crystals", input: "minecraft:glowstone_dust", outputs: &[ChannelingOutput { item_id: "minecraft:prismarine_crystals", count: 1, chance: 1.0 }] },
    ChannelingRecipe { id: "suspicious_rock", input: "create_aquatic_ambitions:suspicious_rock", outputs: &[ChannelingOutput { item_id: "create_aquatic_ambitions:spiky_shell", count: 1, chance: 0.1 }, ChannelingOutput { item_id: "minecraft:nautilus_shell", count: 1, chance: 0.5 }] },
    ChannelingRecipe { id: "wet_sponge_revival", input: "minecraft:sponge", outputs: &[ChannelingOutput { item_id: "minecraft:wet_sponge", count: 1, chance: 1.0 }, ChannelingOutput { item_id: "minecraft:wet_sponge", count: 1, chance: 0.25 }] },
];

pub fn find_channeling_recipe(input_id: &str) -> Option<&'static ChannelingRecipe> {
    let full = if input_id.contains(':') {
        input_id.to_string()
    } else {
        format!("minecraft:{input_id}")
    };
    CHANNELING_RECIPES
        .iter()
        .find(|r| r.input == full || r.input == input_id || r.id == input_id)
}

/// Evaluate a channeling recipe's outputs using caller-supplied `[0.0, 1.0)` rolls.
pub fn roll_channeling_outputs(
    recipe: &ChannelingRecipe,
    mut next_roll: impl FnMut() -> f32,
) -> Vec<(&'static str, u32)> {
    let mut out = Vec::new();
    for entry in recipe.outputs {
        if entry.chance >= 1.0 || next_roll() < entry.chance {
            out.push((entry.item_id, entry.count));
        }
    }
    out
}

/// All 20 vanilla coral / coral fan / dead coral / dead coral fan silkless drop rules
/// matching `data/create_aquatic_ambitions/loot_modifiers/*_silkless.json`.
pub const SILKLESS_CORAL_DROPS: &[&str] = &[
    "minecraft:brain_coral",
    "minecraft:brain_coral_fan",
    "minecraft:bubble_coral",
    "minecraft:bubble_coral_fan",
    "minecraft:fire_coral",
    "minecraft:fire_coral_fan",
    "minecraft:horn_coral",
    "minecraft:horn_coral_fan",
    "minecraft:tube_coral",
    "minecraft:tube_coral_fan",
    "minecraft:dead_brain_coral",
    "minecraft:dead_brain_coral_fan",
    "minecraft:dead_bubble_coral",
    "minecraft:dead_bubble_coral_fan",
    "minecraft:dead_fire_coral",
    "minecraft:dead_fire_coral_fan",
    "minecraft:dead_horn_coral",
    "minecraft:dead_horn_coral_fan",
    "minecraft:dead_tube_coral",
    "minecraft:dead_tube_coral_fan",
];

/// Return the silkless drop item id if `block_id` is one of the 20 vanilla corals/fans.
/// Matches upstream `loot_modifiers/*_silkless.json` (standing corals and fans only).
pub fn silkless_coral_drop(block_id: &str) -> Option<&'static str> {
    SILKLESS_CORAL_DROPS.iter().copied().find(|c| *c == block_id)
}
