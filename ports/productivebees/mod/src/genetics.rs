//! Pure-Rust genetics, attributes, and config constants for Productive Bees.
//!
//! Zero Horizon types — unit-tested directly in `tests/logic/`.

/// Exact default tuning constants matching Productive Bees 1.21.1-13.14.0 (`ProductiveBeesConfig`).
pub mod config {
    /// How often a hive attempts special events such as spawning undead bees (ticks).
    pub const HIVE_TICK_RATE: u32 = 1500;
    /// Base time a bee stays inside a hive after delivering pollen (ticks).
    pub const TIME_IN_HIVE: u32 = 4800;
    /// Base processing time in a standard centrifuge (ticks).
    pub const CENTRIFUGE_PROCESSING_TIME: u32 = 300;
    /// Base processing time in a powered/heated centrifuge (ticks).
    pub const CENTRIFUGE_POWERED_PROCESSING_TIME: u32 = 100;
    /// FE consumed per tick by a powered centrifuge.
    pub const CENTRIFUGE_POWER_USE: u32 = 10;
    /// Base processing time in a BaBee incubator (ticks).
    pub const INCUBATOR_PROCESSING_TIME: u32 = 3600;
    /// FE consumed per tick by a BaBee incubator.
    pub const INCUBATOR_POWER_USE: u32 = 10;
    /// Number of honey treats consumed to incubate a bee or spawn egg.
    pub const INCUBATOR_TREAT_USE: u32 = 20;
    /// Base processing time in a breeding chamber (ticks).
    pub const BREEDING_CHAMBER_PROCESSING_TIME: u32 = 6000;
    /// FE consumed per tick by a breeding chamber.
    pub const BREEDING_CHAMBER_POWER_USE: u32 = 50;
    /// Base FE generated per tick by a honey generator.
    pub const GENERATOR_POWER_GEN: u32 = 60;
    /// Base honey (mB) consumed per tick by a honey generator.
    pub const GENERATOR_HONEY_USE: u32 = 2;
    /// Maximum number of bees stored in a bee bomb.
    pub const BEES_PER_BOMB: usize = 10;
    /// Search radius for a nest locator (blocks).
    pub const NEST_LOCATOR_DISTANCE: i32 = 100;
    /// Initial tick cooldown after repopulating a solitary nest.
    pub const NEST_SPAWN_COOLDOWN: u32 = 24_000;

    /// Time reduction per speed upgrade (0.15 = 15%).
    pub const UPGRADE_TIME_BONUS: f64 = 0.15;
    /// Productivity multipliers for Alpha, Beta, Gamma, Omega upgrades.
    pub const UPGRADE_PRODUCTIVITY_MULT: [f64; 4] = [1.2, 1.5, 2.0, 2.6];
    /// Chance per hive visit for a BaBee upgrade to produce an offspring.
    pub const UPGRADE_BREEDING_CHANCE: f64 = 0.05;
    /// Maximum nearby bees before a BaBee upgrade stops spawning offspring.
    pub const UPGRADE_BREEDING_MAX_NEARBY: u32 = 10;
    /// Chance per hive visit for a gene sampler upgrade to extract a gene.
    pub const UPGRADE_SAMPLER_CHANCE: f64 = 0.05;
    /// Secondary output chance bonus per stability upgrade in a centrifuge.
    pub const UPGRADE_STABILITY_BONUS: f64 = 0.15;

    /// Average purity of extracted species/type genes (1..=100).
    pub const TYPE_GENE_PURITY_AVG: u8 = 33;
    /// Chance for undead bees to spawn near a hive at night.
    pub const SPAWN_UNDEAD_CHANCE: f64 = 0.05;
    /// Chance for a dead bee to convert to skeletal/zombie.
    pub const DEAD_BEE_CONVERT_CHANCE: f64 = 0.03;
    /// Chance for a sugarbag bee to spawn from a sugarbag nest.
    pub const SUGARBAG_BEE_CHANCE: f64 = 0.02;
    /// Chance to grow a solitary nest when a tree or fungus grows.
    pub const TREE_GROW_NEST_CHANCE: f64 = 0.02;
    /// Chance to spawn a KamikazBee when hit wearing the bee nest helmet.
    pub const KAMIKAZ_BEE_CHANCE: f64 = 0.30;
    /// Number of animals a CuBee breeds per pollination cycle.
    pub const CUPID_ANIMALS_PER_POLLINATION: u32 = 5;
    /// Maximum animal density in 10x10 before CuBee stops breeding.
    pub const CUPID_ANIMAL_DENSITY: u32 = 20;
    /// Number of cuckoo bees that can spawn from a nest before shutting off.
    pub const CUCKOO_SPAWN_COUNT: u32 = 2;
    /// Ticks between attribute improvement checks while leashed in harsh conditions.
    pub const LEASHED_ATTRIBUTE_TICKS: u32 = 1337;
    /// Chance to take damage, gain weather tolerance, or gain nocturnal while leashed.
    pub const LEASHED_DAMAGE_CHANCE: f64 = 0.10;
    pub const LEASHED_TOLERANCE_CHANCE: f64 = 0.10;
    pub const LEASHED_BEHAVIOR_CHANCE: f64 = 0.10;
}

/// The five heritable bee attribute categories (`GeneAttribute`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GeneAttribute {
    Productivity,
    Endurance,
    Temper,
    Behavior,
    WeatherTolerance,
}

impl GeneAttribute {
    pub const ALL: [Self; 5] = [
        Self::Productivity,
        Self::Endurance,
        Self::Temper,
        Self::Behavior,
        Self::WeatherTolerance,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Productivity => "productivity",
            Self::Endurance => "endurance",
            Self::Temper => "temper",
            Self::Behavior => "behavior",
            Self::WeatherTolerance => "weather_tolerance",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        let key = s
            .strip_prefix("productivebees:")
            .or_else(|| s.strip_prefix("minecraft:"))
            .unwrap_or(s);
        match key {
            "productivity" => Some(Self::Productivity),
            "endurance" => Some(Self::Endurance),
            "temper" => Some(Self::Temper),
            "behavior" => Some(Self::Behavior),
            "weather_tolerance" => Some(Self::WeatherTolerance),
            _ => None,
        }
    }
}

/// Productivity gene tier (`GeneValue::PRODUCTIVITY_*`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Productivity {
    #[default]
    Normal = 0,
    Medium = 1,
    High = 2,
    VeryHigh = 3,
}

impl Productivity {
    pub fn name(self) -> &'static str {
        match self {
            Self::Normal => "productivity.normal",
            Self::Medium => "productivity.medium",
            Self::High => "productivity.high",
            Self::VeryHigh => "productivity.very_high",
        }
    }

    /// Extra comb bonus granted by this productivity trait per hive delivery.
    pub fn comb_bonus(self) -> u32 {
        match self {
            Self::Normal => 0,
            Self::Medium => 1,
            Self::High => 2,
            Self::VeryHigh => 3,
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "productivity.normal" | "normal" => Some(Self::Normal),
            "productivity.medium" | "medium" => Some(Self::Medium),
            "productivity.high" | "high" => Some(Self::High),
            "productivity.very_high" | "very_high" => Some(Self::VeryHigh),
            _ => None,
        }
    }

    pub fn step_up(self) -> Self {
        match self {
            Self::Normal => Self::Medium,
            Self::Medium => Self::High,
            Self::High | Self::VeryHigh => Self::VeryHigh,
        }
    }
}

/// Endurance (health modifier) gene tier (`GeneValue::ENDURANCE_*`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Endurance {
    Weak = 0,
    #[default]
    Normal = 1,
    Medium = 2,
    Strong = 3,
}

impl Endurance {
    pub fn name(self) -> &'static str {
        match self {
            Self::Weak => "endurance.weak",
            Self::Normal => "endurance.normal",
            Self::Medium => "endurance.medium",
            Self::Strong => "endurance.strong",
        }
    }

    /// Additive max-health modifier applied to the bee entity.
    pub fn health_modifier(self) -> f32 {
        match self {
            Self::Weak => -2.0,
            Self::Normal => 0.0,
            Self::Medium => 5.0,
            Self::Strong => 10.0,
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "endurance.weak" | "weak" => Some(Self::Weak),
            "endurance.normal" | "normal" => Some(Self::Normal),
            "endurance.medium" | "medium" => Some(Self::Medium),
            "endurance.strong" | "strong" => Some(Self::Strong),
            _ => None,
        }
    }
}

/// Temper gene tier (`GeneValue::TEMPER_*`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Temper {
    Passive = 0,
    #[default]
    Normal = 1,
    Aggressive = 2,
    Hostile = 3,
}

impl Temper {
    pub fn name(self) -> &'static str {
        match self {
            Self::Passive => "temper.passive",
            Self::Normal => "temper.normal",
            Self::Aggressive => "temper.aggressive",
            Self::Hostile => "temper.hostile",
        }
    }

    pub fn stings_on_anger(self) -> bool {
        !matches!(self, Self::Passive)
    }

    pub fn attacks_on_sight(self) -> bool {
        matches!(self, Self::Hostile)
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "temper.passive" | "passive" => Some(Self::Passive),
            "temper.normal" | "normal" => Some(Self::Normal),
            "temper.aggressive" | "aggressive" => Some(Self::Aggressive),
            "temper.hostile" | "hostile" => Some(Self::Hostile),
            _ => None,
        }
    }
}

/// Diurnal/nocturnal/metaturnal work schedule (`GeneValue::BEHAVIOR_*`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Behavior {
    #[default]
    Diurnal = 0,
    Nocturnal = 1,
    Metaturnal = 2,
}

impl Behavior {
    pub fn name(self) -> &'static str {
        match self {
            Self::Diurnal => "behavior.diurnal",
            Self::Nocturnal => "behavior.nocturnal",
            Self::Metaturnal => "behavior.metaturnal",
        }
    }

    pub fn works_at_time(self, is_night: bool) -> bool {
        match self {
            Self::Diurnal => !is_night,
            Self::Nocturnal => is_night,
            Self::Metaturnal => true,
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "behavior.diurnal" | "diurnal" => Some(Self::Diurnal),
            "behavior.nocturnal" | "nocturnal" => Some(Self::Nocturnal),
            "behavior.metaturnal" | "metaturnal" => Some(Self::Metaturnal),
            _ => None,
        }
    }

    /// Upgrade diurnal/nocturnal toward metaturnal during leashed conditioning.
    pub fn improve_toward_metaturnal(self, is_night: bool) -> Self {
        match (self, is_night) {
            (Self::Diurnal, true) => Self::Nocturnal,
            (Self::Nocturnal, false) => Self::Metaturnal,
            (Self::Diurnal, false) => Self::Diurnal,
            (Self::Nocturnal, true) => Self::Nocturnal,
            (Self::Metaturnal, _) => Self::Metaturnal,
        }
    }
}

/// Weather tolerance gene (`GeneValue::WEATHER_TOLERANCE_*`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WeatherTolerance {
    #[default]
    None = 0,
    Rain = 1,
    Any = 2,
}

impl WeatherTolerance {
    pub fn name(self) -> &'static str {
        match self {
            Self::None => "weather_tolerance.none",
            Self::Rain => "weather_tolerance.rain",
            Self::Any => "weather_tolerance.any",
        }
    }

    pub fn works_in_weather(self, raining: bool, thundering: bool) -> bool {
        match self {
            Self::None => !raining && !thundering,
            Self::Rain => !thundering,
            Self::Any => true,
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "weather_tolerance.none" | "none" => Some(Self::None),
            "weather_tolerance.rain" | "rain" => Some(Self::Rain),
            "weather_tolerance.any" | "any" => Some(Self::Any),
            _ => None,
        }
    }

    pub fn step_up(self) -> Self {
        match self {
            Self::None => Self::Rain,
            Self::Rain | Self::Any => Self::Any,
        }
    }
}

/// Complete heritable attribute genome of a bee.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BeeGenome {
    pub productivity: Productivity,
    pub endurance: Endurance,
    pub temper: Temper,
    pub behavior: Behavior,
    pub weather_tolerance: WeatherTolerance,
}

impl BeeGenome {
    /// Returns true if the bee is allowed to leave the hive / work under these conditions.
    pub fn can_work(self, is_night: bool, raining: bool, thundering: bool) -> bool {
        self.behavior.works_at_time(is_night)
            && self.weather_tolerance.works_in_weather(raining, thundering)
    }

    /// Deterministically breed two parent genomes using a caller-supplied 64-bit seed.
    pub fn breed(self, other: Self, seed: u64) -> Self {
        let pick = |bit: u32| ((seed >> bit) & 1) == 0;
        let mut child = Self {
            productivity: if pick(0) { self.productivity } else { other.productivity },
            endurance: if pick(1) { self.endurance } else { other.endurance },
            temper: if pick(2) { self.temper } else { other.temper },
            behavior: if pick(3) { self.behavior } else { other.behavior },
            weather_tolerance: if pick(4) { self.weather_tolerance } else { other.weather_tolerance },
        };
        // Opposite diurnal + nocturnal parents can mutate directly to metaturnal.
        if (self.behavior == Behavior::Diurnal && other.behavior == Behavior::Nocturnal)
            || (self.behavior == Behavior::Nocturnal && other.behavior == Behavior::Diurnal)
        {
            if ((seed >> 8) % 100) < 25 {
                child.behavior = Behavior::Metaturnal;
            }
        }
        child
    }

    /// Apply a 100%-purity gene sample for an attribute value.
    pub fn apply_gene(&mut self, attr: GeneAttribute, value_name: &str) -> bool {
        match attr {
            GeneAttribute::Productivity => {
                let Some(v) = Productivity::parse(value_name) else { return false };
                self.productivity = v;
                true
            }
            GeneAttribute::Endurance => {
                let Some(v) = Endurance::parse(value_name) else { return false };
                self.endurance = v;
                true
            }
            GeneAttribute::Temper => {
                let Some(v) = Temper::parse(value_name) else { return false };
                self.temper = v;
                true
            }
            GeneAttribute::Behavior => {
                let Some(v) = Behavior::parse(value_name) else { return false };
                self.behavior = v;
                true
            }
            GeneAttribute::WeatherTolerance => {
                let Some(v) = WeatherTolerance::parse(value_name) else { return false };
                self.weather_tolerance = v;
                true
            }
        }
    }
}

/// A gene sample item payload (`productivebees:gene`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneSample {
    /// Attribute name (e.g. `"productivity"`) or `"type"` for a species gene.
    pub attribute: String,
    /// Value name (e.g. `"productivity.very_high"` or `"productivebees:diamond"`).
    pub value: String,
    /// Purity percentage clamped to `1..=100`.
    pub purity: u8,
}

impl GeneSample {
    pub fn new(attribute: impl Into<String>, value: impl Into<String>, purity: u8) -> Self {
        Self {
            attribute: attribute.into(),
            value: value.into(),
            purity: purity.clamp(1, 100),
        }
    }

    /// Combine two gene samples of the same attribute and value, clamping purity at 100.
    /// Returns `None` if attribute or value differ.
    pub fn combine(&self, other: &Self) -> Option<Self> {
        if self.attribute != other.attribute || self.value != other.value {
            return None;
        }
        let sum = (self.purity as u16 + other.purity as u16).min(100) as u8;
        Some(Self {
            attribute: self.attribute.clone(),
            value: self.value.clone(),
            purity: sum,
        })
    }
}

/// Describe a gene attribute + value pair for commands/tooltips.
pub fn describe_gene(attr_raw: &str, val_raw: &str) -> Option<String> {
    let attr = GeneAttribute::parse(attr_raw)?;
    match attr {
        GeneAttribute::Productivity => {
            let v = Productivity::parse(val_raw)?;
            Some(format!(
                "productivity={} (+{} comb bonus per delivery)",
                v.name(),
                v.comb_bonus()
            ))
        }
        GeneAttribute::Endurance => {
            let v = Endurance::parse(val_raw)?;
            Some(format!(
                "endurance={} ({:+.0} max HP)",
                v.name(),
                v.health_modifier()
            ))
        }
        GeneAttribute::Temper => {
            let v = Temper::parse(val_raw)?;
            Some(format!(
                "temper={} (stings={}, hostile={})",
                v.name(),
                v.stings_on_anger(),
                v.attacks_on_sight()
            ))
        }
        GeneAttribute::Behavior => {
            let v = Behavior::parse(val_raw)?;
            Some(format!(
                "behavior={} (day={}, night={})",
                v.name(),
                v.works_at_time(false),
                v.works_at_time(true)
            ))
        }
        GeneAttribute::WeatherTolerance => {
            let v = WeatherTolerance::parse(val_raw)?;
            Some(format!(
                "weather_tolerance={} (rain={}, thunder={})",
                v.name(),
                v.works_in_weather(true, false),
                v.works_in_weather(true, true)
            ))
        }
    }
}
