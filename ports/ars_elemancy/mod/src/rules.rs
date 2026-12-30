//! Pure domain rules for Ars Elemancy (`ars_elemancy`).
//!
//! Zero Horizon types — unit-tested standalone in `tests/logic/`.
//! Every constant and formula is derived from Ars Elemancy 1.18.3
//! (`AAMaterials`, `ArmorSet`, `LightArmorE`, `MediumArmorE`, `HeavyArmorE`,
//! `ElemancyArmor`, `ElemancyFocus`, `ElemancyBangle`, `ConfigHandler$Common`,
//! `ArsNouveauRegistry`).

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "ars_elemancy";

/// Total number of registered items in Ars Elemancy 1.18.3:
/// 7 essences + 7 foci + 7 bangles + 84 armor pieces (7 schools x 3 tiers x 4 slots).
pub const TOTAL_ITEMS: usize = 105;

/// Validate a Horizon resource path / identifier segment.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// The 4 base elemental schools referenced by Ars Elemancy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BaseElement {
    Fire,
    Water,
    Earth,
    Air,
}

impl BaseElement {
    pub const ALL: [BaseElement; 4] = [
        BaseElement::Fire,
        BaseElement::Water,
        BaseElement::Earth,
        BaseElement::Air,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            BaseElement::Fire => "fire",
            BaseElement::Water => "water",
            BaseElement::Earth => "earth",
            BaseElement::Air => "air",
        }
    }

    pub const fn index(self) -> usize {
        match self {
            BaseElement::Fire => 0,
            BaseElement::Water => 1,
            BaseElement::Earth => 2,
            BaseElement::Air => 3,
        }
    }

    /// Upstream `ArmorSet.weaknessMap` rock-paper-scissors weakness cycle:
    /// Fire -> Water, Water -> Air, Earth -> Fire, Air -> Earth.
    pub const fn weakness(self) -> BaseElement {
        match self {
            BaseElement::Fire => BaseElement::Water,
            BaseElement::Water => BaseElement::Air,
            BaseElement::Earth => BaseElement::Fire,
            BaseElement::Air => BaseElement::Earth,
        }
    }
}

/// The 7 combined elemental schools added by Ars Elemancy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ElemancySchool {
    Tempest,
    Mire,
    Silt,
    Lava,
    Vapor,
    Cinder,
    Elemancer,
}

impl ElemancySchool {
    pub const ALL: [ElemancySchool; 7] = [
        ElemancySchool::Tempest,
        ElemancySchool::Mire,
        ElemancySchool::Silt,
        ElemancySchool::Lava,
        ElemancySchool::Vapor,
        ElemancySchool::Cinder,
        ElemancySchool::Elemancer,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            ElemancySchool::Tempest => "tempest",
            ElemancySchool::Mire => "mire",
            ElemancySchool::Silt => "silt",
            ElemancySchool::Lava => "lava",
            ElemancySchool::Vapor => "vapor",
            ElemancySchool::Cinder => "cinder",
            ElemancySchool::Elemancer => "elemancer",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            ElemancySchool::Tempest => "Tempest",
            ElemancySchool::Mire => "Mire",
            ElemancySchool::Silt => "Silt",
            ElemancySchool::Lava => "Lava",
            ElemancySchool::Vapor => "Vapor",
            ElemancySchool::Cinder => "Cinder",
            ElemancySchool::Elemancer => "Elemancer",
        }
    }

    pub fn from_id(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "tempest" => Some(Self::Tempest),
            "mire" => Some(Self::Mire),
            "silt" => Some(Self::Silt),
            "lava" => Some(Self::Lava),
            "vapor" => Some(Self::Vapor),
            "cinder" => Some(Self::Cinder),
            "elemancer" | "elemental" => Some(Self::Elemancer),
            _ => None,
        }
    }

    /// Upstream sub-school composition.
    pub const fn sub_schools(self) -> &'static [BaseElement] {
        match self {
            ElemancySchool::Tempest => &[BaseElement::Water, BaseElement::Air],
            ElemancySchool::Mire => &[BaseElement::Water, BaseElement::Earth],
            ElemancySchool::Silt => &[BaseElement::Earth, BaseElement::Air],
            ElemancySchool::Lava => &[BaseElement::Fire, BaseElement::Earth],
            ElemancySchool::Vapor => &[BaseElement::Fire, BaseElement::Water],
            ElemancySchool::Cinder => &[BaseElement::Fire, BaseElement::Air],
            ElemancySchool::Elemancer => &[
                BaseElement::Fire,
                BaseElement::Water,
                BaseElement::Earth,
                BaseElement::Air,
            ],
        }
    }

    pub const fn is_quad(self) -> bool {
        matches!(self, ElemancySchool::Elemancer)
    }

    pub fn has_element(self, elem: BaseElement) -> bool {
        self.sub_schools().contains(&elem)
    }

    /// True if the school contains Earth (grants extra armor knockback resistance
    /// and focus knockback resistance).
    pub fn has_earth(self) -> bool {
        self.has_element(BaseElement::Earth)
    }

    /// Exact armor equip sound matching `AAMaterials.java`.
    pub const fn equip_sound(self) -> &'static str {
        match self {
            ElemancySchool::Tempest => "minecraft:entity.lightning_bolt.thunder",
            ElemancySchool::Mire => "minecraft:entity.slime.jump",
            ElemancySchool::Silt => "minecraft:entity.breeze.shoot",
            ElemancySchool::Lava => "minecraft:block.lava.ambient",
            ElemancySchool::Vapor => "minecraft:block.brewing_stand.brew",
            ElemancySchool::Cinder => "minecraft:entity.generic.burn",
            ElemancySchool::Elemancer => "minecraft:block.amethyst_block.resonate",
        }
    }
}

/// Armor weight tier matching `LightArmorE`, `MediumArmorE`, `HeavyArmorE`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArmorTier {
    Light,
    Medium,
    Heavy,
}

impl ArmorTier {
    pub const ALL: [ArmorTier; 3] = [ArmorTier::Light, ArmorTier::Medium, ArmorTier::Heavy];

    pub const fn id(self) -> &'static str {
        match self {
            ArmorTier::Light => "light",
            ArmorTier::Medium => "medium",
            ArmorTier::Heavy => "heavy",
        }
    }

    pub fn from_id(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "light" | "l" => Some(Self::Light),
            "medium" | "m" | "med" => Some(Self::Medium),
            "heavy" | "h" => Some(Self::Heavy),
            _ => None,
        }
    }

    /// `ArmorItem.Type.getDurability(mult)` multiplier.
    pub const fn durability_multiplier(self) -> u32 {
        match self {
            ArmorTier::Light => 30,
            ArmorTier::Medium => 35,
            ArmorTier::Heavy => 50,
        }
    }

    /// `ArmorMaterial.enchantmentValue()`.
    pub const fn enchantability(self) -> u32 {
        match self {
            ArmorTier::Light => 50,
            ArmorTier::Medium => 40,
            ArmorTier::Heavy => 30,
        }
    }

    /// `ArmorMaterial.toughness()`.
    pub const fn toughness(self) -> f64 {
        match self {
            ArmorTier::Light => 1.0,
            ArmorTier::Medium => 2.0,
            ArmorTier::Heavy => 4.0,
        }
    }

    /// `ArmorMaterial.knockbackResistance()` (Earth-containing sets double Medium/Heavy KB res,
    /// except upstream `heavy_elemancer` which is explicitly `0.05`).
    pub const fn knockback_resistance(self, has_earth: bool) -> f64 {
        match (self, has_earth) {
            (ArmorTier::Light, _) => 0.0,
            (ArmorTier::Medium, true) => 0.05,
            (ArmorTier::Medium, false) => 0.025,
            (ArmorTier::Heavy, true) => 0.10,
            (ArmorTier::Heavy, false) => 0.05,
        }
    }

    /// Exact per-school `ArmorMaterial.knockbackResistance()` matching `AAMaterials.java`.
    pub fn knockback_resistance_for(self, school: ElemancySchool) -> f64 {
        if self == ArmorTier::Heavy && school == ElemancySchool::Elemancer {
            0.05
        } else {
            self.knockback_resistance(school.has_earth())
        }
    }

    /// `ARMOR_SLOT_PROTECTION_{L,M,H}` from `AAMaterials`.
    pub const fn protection(self, slot: ArmorSlot) -> u32 {
        match (self, slot) {
            (ArmorTier::Light, ArmorSlot::Head) => 2,
            (ArmorTier::Light, ArmorSlot::Chest) => 6,
            (ArmorTier::Light, ArmorSlot::Legs) => 5,
            (ArmorTier::Light, ArmorSlot::Feet) => 2,
            (ArmorTier::Medium, ArmorSlot::Head) => 3,
            (ArmorTier::Medium, ArmorSlot::Chest) => 8,
            (ArmorTier::Medium, ArmorSlot::Legs) => 6,
            (ArmorTier::Medium, ArmorSlot::Feet) => 3,
            (ArmorTier::Heavy, ArmorSlot::Head) => 4,
            (ArmorTier::Heavy, ArmorSlot::Chest) => 10,
            (ArmorTier::Heavy, ArmorSlot::Legs) => 7,
            (ArmorTier::Heavy, ArmorSlot::Feet) => 4,
        }
    }

    /// Total protection across all 4 slots.
    pub const fn full_set_protection(self) -> u32 {
        self.protection(ArmorSlot::Head)
            + self.protection(ArmorSlot::Chest)
            + self.protection(ArmorSlot::Legs)
            + self.protection(ArmorSlot::Feet)
    }
}

/// Armor slot matching vanilla `ArmorItem.Type`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArmorSlot {
    Head,
    Chest,
    Legs,
    Feet,
}

impl ArmorSlot {
    pub const ALL: [ArmorSlot; 4] = [
        ArmorSlot::Head,
        ArmorSlot::Chest,
        ArmorSlot::Legs,
        ArmorSlot::Feet,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            ArmorSlot::Head => "head",
            ArmorSlot::Chest => "chest",
            ArmorSlot::Legs => "legs",
            ArmorSlot::Feet => "feet",
        }
    }

    /// Vanilla base durability per armor slot before multiplying by tier multiplier.
    pub const fn base_durability(self) -> u32 {
        match self {
            ArmorSlot::Head => 11,
            ArmorSlot::Chest => 16,
            ArmorSlot::Legs => 15,
            ArmorSlot::Feet => 13,
        }
    }

    /// Exact item id suffix matching upstream `ArmorSet.{Light,Medium,Heavy}`.
    pub const fn item_suffix(self, tier: ArmorTier) -> &'static str {
        match (tier, self) {
            (ArmorTier::Light, ArmorSlot::Head) => "hood",
            (ArmorTier::Light, ArmorSlot::Chest) => "tunic",
            (ArmorTier::Light, ArmorSlot::Legs) => "pants",
            (ArmorTier::Light, ArmorSlot::Feet) => "shoes",
            (ArmorTier::Medium, ArmorSlot::Head) => "hat",
            (ArmorTier::Medium, ArmorSlot::Chest) => "robes",
            (ArmorTier::Medium, ArmorSlot::Legs) => "leggings",
            (ArmorTier::Medium, ArmorSlot::Feet) => "boots",
            (ArmorTier::Heavy, ArmorSlot::Head) => "helmet",
            (ArmorTier::Heavy, ArmorSlot::Chest) => "chestplate",
            (ArmorTier::Heavy, ArmorSlot::Legs) => "leggings_heavy",
            (ArmorTier::Heavy, ArmorSlot::Feet) => "boots_heavy",
        }
    }
}

/// Kind of Ars Elemancy item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemKind {
    Essence,
    Focus,
    Bangle,
    Armor { tier: ArmorTier, slot: ArmorSlot },
}

/// Parsed identity for any of the 105 Ars Elemancy items.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ElemancyItem {
    pub school: ElemancySchool,
    pub kind: ItemKind,
}

impl ElemancyItem {
    /// Item path without namespace (e.g. `"tempest_focus"`, `"elemancer_chestplate"`).
    pub fn path(self) -> String {
        let s = self.school.id();
        match self.kind {
            ItemKind::Essence => format!("{s}_essence"),
            ItemKind::Focus => format!("{s}_focus"),
            ItemKind::Bangle => format!("{s}_bangle"),
            ItemKind::Armor { tier, slot } => format!("{s}_{}", slot.item_suffix(tier)),
        }
    }

    /// Namespaced item ID (e.g. `"ars_elemancy:tempest_focus"`).
    pub fn full_id(self) -> String {
        format!("{MOD_ID}:{}", self.path())
    }

    /// Parse a namespaced (`ars_elemancy:...`) or bare item path into its `ElemancyItem`.
    pub fn from_id(id: &str) -> Option<Self> {
        let path = id.strip_prefix("ars_elemancy:").unwrap_or(id);
        let (school_str, rest) = path.split_once('_')?;
        let school = ElemancySchool::from_id(school_str)?;
        // Reject alias "elemental" for exact item ids
        if school_str == "elemental" {
            return None;
        }
        let kind = match rest {
            "essence" => ItemKind::Essence,
            "focus" => ItemKind::Focus,
            "bangle" => ItemKind::Bangle,
            "hood" => ItemKind::Armor { tier: ArmorTier::Light, slot: ArmorSlot::Head },
            "tunic" => ItemKind::Armor { tier: ArmorTier::Light, slot: ArmorSlot::Chest },
            "pants" => ItemKind::Armor { tier: ArmorTier::Light, slot: ArmorSlot::Legs },
            "shoes" => ItemKind::Armor { tier: ArmorTier::Light, slot: ArmorSlot::Feet },
            "hat" => ItemKind::Armor { tier: ArmorTier::Medium, slot: ArmorSlot::Head },
            "robes" => ItemKind::Armor { tier: ArmorTier::Medium, slot: ArmorSlot::Chest },
            "leggings" => ItemKind::Armor { tier: ArmorTier::Medium, slot: ArmorSlot::Legs },
            "boots" => ItemKind::Armor { tier: ArmorTier::Medium, slot: ArmorSlot::Feet },
            "helmet" => ItemKind::Armor { tier: ArmorTier::Heavy, slot: ArmorSlot::Head },
            "chestplate" => ItemKind::Armor { tier: ArmorTier::Heavy, slot: ArmorSlot::Chest },
            "leggings_heavy" => ItemKind::Armor { tier: ArmorTier::Heavy, slot: ArmorSlot::Legs },
            "boots_heavy" => ItemKind::Armor { tier: ArmorTier::Heavy, slot: ArmorSlot::Feet },
            _ => return None,
        };
        Some(ElemancyItem { school, kind })
    }

    pub fn armor_durability(self) -> Option<u32> {
        match self.kind {
            ItemKind::Armor { tier, slot } => Some(slot.base_durability() * tier.durability_multiplier()),
            _ => None,
        }
    }

    /// Upstream `ElemancyArmor.getMinTier()` returns `2`.
    pub const fn armor_min_tier() -> u32 {
        2
    }
}

/// Enumerate all 105 canonical Ars Elemancy items in registry order.
pub fn all_items() -> Vec<ElemancyItem> {
    let mut out = Vec::with_capacity(TOTAL_ITEMS);
    for &school in &ElemancySchool::ALL {
        out.push(ElemancyItem { school, kind: ItemKind::Essence });
    }
    for &school in &ElemancySchool::ALL {
        out.push(ElemancyItem { school, kind: ItemKind::Focus });
    }
    for &school in &ElemancySchool::ALL {
        out.push(ElemancyItem { school, kind: ItemKind::Bangle });
    }
    for &school in &ElemancySchool::ALL {
        for &tier in &ArmorTier::ALL {
            for &slot in &ArmorSlot::ALL {
                out.push(ElemancyItem { school, kind: ItemKind::Armor { tier, slot } });
            }
        }
    }
    out
}

/// Exact defaults from `ConfigHandler$Common`.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub major_focus_discount: f64,
    pub enable_regen_bonus: bool,
    pub mastery_buffs: [f64; 7],
    pub armor_max_mana: u32,
    pub armor_mana_regen: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            major_focus_discount: 0.25,
            enable_regen_bonus: true,
            mastery_buffs: [1.0; 7],
            armor_max_mana: 100,
            armor_mana_regen: 4,
        }
    }
}

impl Config {
    pub fn mastery_buff(&self, school: ElemancySchool) -> f64 {
        let idx = match school {
            ElemancySchool::Tempest => 0,
            ElemancySchool::Silt => 1,
            ElemancySchool::Vapor => 2,
            ElemancySchool::Mire => 3,
            ElemancySchool::Lava => 4,
            ElemancySchool::Cinder => 5,
            ElemancySchool::Elemancer => 6,
        };
        self.mastery_buffs[idx]
    }
}

/// Elemental defense and spell power bonuses summed across armor pieces.
/// Indices follow `BaseElement::index()`: `[Fire, Water, Earth, Air]`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ElementalStats {
    pub defense: [f64; 4],
    pub power: [f64; 4],
}

impl ElementalStats {
    pub fn add_assign(&mut self, other: ElementalStats) {
        for i in 0..4 {
            self.defense[i] += other.defense[i];
            self.power[i] += other.power[i];
        }
    }

    pub fn defense_for(self, elem: BaseElement) -> f64 {
        self.defense[elem.index()]
    }

    pub fn power_for(self, elem: BaseElement) -> f64 {
        self.power[elem.index()]
    }
}

/// Exact per-piece elemental defense & power attribute modifiers from
/// `LightArmorE`, `MediumArmorE`, and `HeavyArmorE.getDefaultAttributeModifiers`.
pub fn armor_elemental_modifiers(school: ElemancySchool, tier: ArmorTier) -> ElementalStats {
    let mut stats = ElementalStats::default();
    if school.is_quad() {
        let (def, pwr) = match tier {
            ArmorTier::Light => (12.5, 2.0),
            ArmorTier::Medium => (25.0, 1.0),
            ArmorTier::Heavy => (75.0, 0.5),
        };
        for elem in BaseElement::ALL {
            stats.defense[elem.index()] += def;
            stats.power[elem.index()] += pwr;
        }
    } else {
        let (def, weak_def, pwr) = match tier {
            ArmorTier::Light => (12.5, -25.0, 2.0),
            ArmorTier::Medium => (25.0, -12.5, 1.0),
            ArmorTier::Heavy => (50.0, 25.0, 0.5),
        };
        for &sub in school.sub_schools() {
            stats.defense[sub.index()] += def;
            stats.power[sub.index()] += pwr;
            stats.defense[sub.weakness().index()] += weak_def;
        }
    }
    stats
}

/// Aggregate elemental stats across any collection of worn armor pieces.
pub fn total_armor_elemental_stats<'a>(pieces: impl IntoIterator<Item = ElemancyItem>) -> ElementalStats {
    let mut total = ElementalStats::default();
    for item in pieces {
        if let ItemKind::Armor { tier, .. } = item.kind {
            total.add_assign(armor_elemental_modifiers(item.school, tier));
        }
    }
    total
}

/// Map a Horizon/vanilla damage type ID to a Sauce/Ars Elemancy base element.
pub fn classify_damage_type(damage_type: &str) -> Option<BaseElement> {
    let key = damage_type.strip_prefix("minecraft:").unwrap_or(damage_type);
    match key {
        "in_fire" | "on_fire" | "lava" | "hot_floor" | "campfire" | "fireball"
        | "unattributed_fireball" | "fireworks" => Some(BaseElement::Fire),
        "drown" | "freeze" | "trident" => Some(BaseElement::Water),
        "fall" | "fly_into_wall" | "lightning_bolt" | "sonic_boom" | "wind_charge" => {
            Some(BaseElement::Air)
        }
        "falling_block" | "falling_anvil" | "stalagmite" | "falling_stalactite" | "in_wall"
        | "cactus" | "sweet_berry_bush" | "thorns" | "cramming" => Some(BaseElement::Earth),
        _ => {
            // Check modded sauce/ars damage type tags by substring
            let lower = damage_type.to_ascii_lowercase();
            if lower.contains("fire") || lower.contains("flame") || lower.contains("magma") {
                Some(BaseElement::Fire)
            } else if lower.contains("water") || lower.contains("frost") || lower.contains("ice") {
                Some(BaseElement::Water)
            } else if lower.contains("air") || lower.contains("wind") || lower.contains("shock") {
                Some(BaseElement::Air)
            } else if lower.contains("earth") || lower.contains("stone") || lower.contains("crush") {
                Some(BaseElement::Earth)
            } else {
                None
            }
        }
    }
}

/// Apply elemental defense mitigation to incoming damage.
///
/// Positive defense points reduce damage (each 100 points = 50% reduction via smooth
/// hyperbolic curve `100 / (100 + def)` capped at 80% max reduction).
/// Negative defense (weakness on Light/Medium sets) increases damage up to +50%.
pub fn mitigate_elemental_damage(incoming: f32, element: BaseElement, stats: ElementalStats) -> f32 {
    if incoming <= 0.0 || !incoming.is_finite() {
        return incoming.max(0.0);
    }
    let def = stats.defense_for(element);
    let multiplier = if def >= 0.0 {
        (100.0 / (100.0 + def)).clamp(0.20, 1.0)
    } else {
        (1.0 + (-def) / 200.0).clamp(1.0, 1.50)
    };
    (f64::from(incoming) * multiplier) as f32
}

/// Environmental flags used by `ElemancyFocus.applyEnvironmentalEffects`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EnvironmentalState {
    pub on_fire: bool,
    pub in_lava: bool,
    pub in_water_or_rain: bool,
    pub is_swimming: bool,
    pub is_shocked: bool,
    pub pos_y: f64,
}

/// Vanilla-safe status effect emitted by an equipped Elemancy focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnvEffect {
    /// Upstream `SPELL_DAMAGE_EFFECT` (mapped to `minecraft:strength` when Ars Nouveau absent).
    SpellDamage { duration_ticks: i32, amplifier: u32 },
    /// Upstream `MANA_REGEN_EFFECT` (also boosts internal mana pool regen; mapped to `minecraft:regeneration`).
    ManaRegen { duration_ticks: i32, amplifier: u32 },
    /// Vanilla `minecraft:dolphins_grace`.
    DolphinsGrace { duration_ticks: i32, amplifier: u32 },
}

impl EnvEffect {
    /// Vanilla fallback effect ID for standalone Horizon without Ars Nouveau potion registry.
    pub const fn vanilla_effect_id(self) -> &'static str {
        match self {
            EnvEffect::SpellDamage { .. } => "minecraft:strength",
            EnvEffect::ManaRegen { .. } => "minecraft:regeneration",
            EnvEffect::DolphinsGrace { .. } => "minecraft:dolphins_grace",
        }
    }

    pub const fn duration_ticks(self) -> i32 {
        match self {
            EnvEffect::SpellDamage { duration_ticks, .. }
            | EnvEffect::ManaRegen { duration_ticks, .. }
            | EnvEffect::DolphinsGrace { duration_ticks, .. } => duration_ticks,
        }
    }

    pub const fn amplifier(self) -> u32 {
        match self {
            EnvEffect::SpellDamage { amplifier, .. }
            | EnvEffect::ManaRegen { amplifier, .. }
            | EnvEffect::DolphinsGrace { amplifier, .. } => amplifier,
        }
    }
}

/// Exact environmental focus effects from `ElemancyFocus.applyEnvironmentalEffects`.
pub fn focus_environmental_effects(
    school: ElemancySchool,
    env: EnvironmentalState,
    cfg: &Config,
) -> Vec<EnvEffect> {
    let mut effects = Vec::new();
    for &sub in school.sub_schools() {
        match sub {
            BaseElement::Fire => {
                if env.on_fire || env.in_lava {
                    effects.push(EnvEffect::SpellDamage { duration_ticks: 200, amplifier: 1 });
                }
            }
            BaseElement::Water => {
                if env.in_water_or_rain && cfg.enable_regen_bonus {
                    if env.is_swimming {
                        effects.push(EnvEffect::DolphinsGrace { duration_ticks: 200, amplifier: 1 });
                        effects.push(EnvEffect::ManaRegen { duration_ticks: 120, amplifier: 1 });
                    } else {
                        effects.push(EnvEffect::ManaRegen { duration_ticks: 120, amplifier: 0 });
                    }
                }
            }
            BaseElement::Air => {
                if env.is_shocked {
                    if cfg.enable_regen_bonus {
                        effects.push(EnvEffect::ManaRegen { duration_ticks: 60, amplifier: 1 });
                    }
                    effects.push(EnvEffect::SpellDamage { duration_ticks: 60, amplifier: 1 });
                } else if env.pos_y > 200.0 && cfg.enable_regen_bonus {
                    effects.push(EnvEffect::ManaRegen { duration_ticks: 120, amplifier: 0 });
                }
            }
            BaseElement::Earth => {
                if env.pos_y < 0.0 && cfg.enable_regen_bonus {
                    effects.push(EnvEffect::ManaRegen { duration_ticks: 120, amplifier: 0 });
                }
            }
        }
    }
    effects
}

/// Knockback resistance granted by holding/equipping an Elemancy focus.
/// Upstream `ElemancyFocus.getAttributeModifiers` adds `+0.2` if any sub-school is Earth.
pub fn focus_knockback_resistance(school: ElemancySchool) -> f64 {
    if school.has_earth() {
        0.2
    } else {
        0.0
    }
}

/// Spell cost discount fraction granted by a major Elemancy focus (`0.0..=0.99`).
pub fn focus_discount(school: ElemancySchool, spell_element: BaseElement, cfg: &Config) -> f64 {
    if school.has_element(spell_element) {
        cfg.major_focus_discount.clamp(0.0, 0.99)
    } else {
        0.0
    }
}

/// Spell amplification bonus granted by a major Elemancy focus (doubled for major foci).
pub fn focus_amplification(school: ElemancySchool, spell_element: BaseElement, cfg: &Config) -> f64 {
    if school.has_element(spell_element) {
        cfg.mastery_buff(school) * 2.0
    } else {
        0.0
    }
}

/// Attribute modifiers from `ElemancyBangle.getAttributeModifiers`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BangleModifiers {
    pub movement_speed: f64,
    pub attack_knockback: f64,
    pub knockback_resistance: f64,
    pub swim_speed: f64,
    /// Requires `anima` sub-school (not present on dual/quad vanilla elemental sets).
    pub max_health: f64,
    /// Requires `summon_power` attribute from Sauce (documented gap in standalone Horizon).
    pub summon_power: f64,
}

/// Compute bangle attribute modifiers for a school and local biome temperature.
pub fn bangle_modifiers(school: ElemancySchool, biome_temperature: f32) -> BangleModifiers {
    bangle_modifiers_with_env(school, biome_temperature, false)
}

/// Compute bangle attribute modifiers including the upstream Water wet-state speed bonus
/// (`ElemancyBangle.getAttributeModifiers`: `+0.035` movement speed when `isInWaterOrRain`).
pub fn bangle_modifiers_with_env(
    school: ElemancySchool,
    biome_temperature: f32,
    in_water_or_rain: bool,
) -> BangleModifiers {
    let mut m = BangleModifiers::default();
    for &sub in school.sub_schools() {
        match sub {
            BaseElement::Air => {
                m.movement_speed += 0.06;
                m.attack_knockback += 1.2;
            }
            BaseElement::Earth => {
                m.knockback_resistance += 0.3;
            }
            BaseElement::Fire => {
                if biome_temperature > 1.8 {
                    m.movement_speed += 0.035;
                }
            }
            BaseElement::Water => {
                m.swim_speed += 0.5;
                if in_water_or_rain {
                    m.movement_speed += 0.035;
                }
            }
        }
    }
    m
}

/// Perk slots granted by `ArsNouveauRegistry.addPerkSlots` when `allthearcanistgear` is loaded.
pub const fn perk_slots(is_ultimate: bool, allthearcanistgear_loaded: bool) -> [u8; 3] {
    if !allthearcanistgear_loaded {
        [1, 2, 3]
    } else if is_ultimate {
        [3, 4, 5]
    } else {
        [2, 3, 4]
    }
}

/// Errors returned when attempting to spend mana.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ManaError {
    Insufficient { required: f64, available: f64 },
}

/// Per-player mana state driven by worn Elemancy armor and active focus regen effects.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayerManaState {
    pub current: f64,
    pub max: f64,
    pub regen_per_second: f64,
    pub tick_counter: u64,
}

impl Default for PlayerManaState {
    fn default() -> Self {
        Self {
            current: 100.0,
            max: 100.0,
            regen_per_second: 10.0,
            tick_counter: 0,
        }
    }
}

impl PlayerManaState {
    pub const BASE_MAX_MANA: f64 = 100.0;
    pub const BASE_REGEN_PER_SEC: f64 = 10.0;

    /// Recalculate max mana and regen from worn Elemancy armor pieces and active regen amplifier.
    pub fn refresh(&mut self, armor_pieces: usize, mana_regen_amp: Option<u32>, cfg: &Config) {
        let clamped_pieces = armor_pieces.min(4) as f64;
        self.max = Self::BASE_MAX_MANA + clamped_pieces * f64::from(cfg.armor_max_mana);
        let effect_bonus = mana_regen_amp.map_or(0.0, |a| (a as f64 + 1.0) * 5.0);
        self.regen_per_second =
            Self::BASE_REGEN_PER_SEC + clamped_pieces * f64::from(cfg.armor_mana_regen) + effect_bonus;
        if self.current > self.max {
            self.current = self.max;
        }
    }

    /// Advance by 1 second (20 ticks) of mana regeneration.
    pub fn tick_second(&mut self) {
        self.current = (self.current + self.regen_per_second).min(self.max);
    }

    /// Spend mana with an optional discount fraction (`0.0..=0.99`).
    pub fn spend(&mut self, base_cost: f64, discount: f64) -> Result<f64, ManaError> {
        let eff_discount = discount.clamp(0.0, 0.99);
        let cost = (base_cost * (1.0 - eff_discount)).max(0.0);
        if self.current + 1e-6 < cost {
            return Err(ManaError::Insufficient {
                required: cost,
                available: self.current,
            });
        }
        self.current = (self.current - cost).max(0.0);
        Ok(cost)
    }
}

/// Parsed `/ars_elemancy` subcommand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandAction {
    Info,
    Schools,
    Stats,
    Mana,
    InspectItem(String),
    GiveSet { school: ElemancySchool, tier: ArmorTier },
    GiveSingle { school: ElemancySchool, kind: &'static str },
    Invalid(String),
}

/// Parse `/ars_elemancy ...` literal and argument tokens into a `CommandAction`.
pub fn parse_command(literals: &[&str], arg1: Option<&str>, arg2: Option<&str>) -> CommandAction {
    match literals {
        ["ars_elemancy"] | ["ars_elemancy", "info"] => CommandAction::Info,
        ["ars_elemancy", "schools"] => CommandAction::Schools,
        ["ars_elemancy", "stats"] => CommandAction::Stats,
        ["ars_elemancy", "mana"] => CommandAction::Mana,
        ["ars_elemancy", "item"] => match arg1 {
            Some(id) if !id.is_empty() => CommandAction::InspectItem(id.to_string()),
            _ => CommandAction::Invalid("Usage: /ars_elemancy item <item_id>".into()),
        },
        ["ars_elemancy", "give"] => {
            let (Some(school_s), Some(what_s)) = (arg1, arg2) else {
                return CommandAction::Invalid(
                    "Usage: /ars_elemancy give <school> <light|medium|heavy|focus|bangle|essence>"
                        .into(),
                );
            };
            let Some(school) = ElemancySchool::from_id(school_s) else {
                return CommandAction::Invalid(format!("Unknown school '{school_s}'"));
            };
            match what_s.trim().to_ascii_lowercase().as_str() {
                "focus" => CommandAction::GiveSingle { school, kind: "focus" },
                "bangle" => CommandAction::GiveSingle { school, kind: "bangle" },
                "essence" => CommandAction::GiveSingle { school, kind: "essence" },
                other => match ArmorTier::from_id(other) {
                    Some(tier) => CommandAction::GiveSet { school, tier },
                    None => CommandAction::Invalid(format!(
                        "Unknown gear '{other}'. Use light, medium, heavy, focus, bangle, or essence."
                    )),
                },
            }
        }
        _ => CommandAction::Invalid("Unknown /ars_elemancy subcommand".into()),
    }
}

/// Clean-room tooltip descriptor (plain text + ARGB color).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TooltipLine {
    pub text: String,
    pub argb: u32,
}

/// Build clean-room dynamic tooltip lines for any Ars Elemancy item.
pub fn item_tooltip_lines(item: ElemancyItem, cfg: &Config) -> Vec<TooltipLine> {
    let subs: Vec<&str> = item.school.sub_schools().iter().map(|e| e.id()).collect();
    let school_label = format!("School: {} ({})", item.school.display_name(), subs.join(" + "));
    let mut lines = vec![TooltipLine { text: school_label, argb: 0xFF7AD7F0 }];

    match item.kind {
        ItemKind::Essence => {
            lines.push(TooltipLine {
                text: "Fused elemental essence".into(),
                argb: 0xFFAAAAAA,
            });
        }
        ItemKind::Focus => {
            let disc = (cfg.major_focus_discount * 100.0).round() as i32;
            lines.push(TooltipLine {
                text: format!("Major Focus: -{disc}% mana cost, 2x school amplify (fireproof)"),
                argb: 0xFFD9A6FF,
            });
            if item.school.has_earth() {
                lines.push(TooltipLine {
                    text: "+0.20 Knockback Resistance (Earth)".into(),
                    argb: 0xFF55FF55,
                });
            }
            lines.push(TooltipLine {
                text: "Grants elemental passive bonuses (offhand/mainhand)".into(),
                argb: 0xFFAAAAAA,
            });
        }
        ItemKind::Bangle => {
            let m = bangle_modifiers_with_env(item.school, 2.0, true);
            if m.movement_speed > 0.0 {
                lines.push(TooltipLine {
                    text: format!(
                        "+{:.3} Speed (Air / Fire in hot biomes / Water when wet)",
                        m.movement_speed
                    ),
                    argb: 0xFF55FF55,
                });
            }
            if m.attack_knockback > 0.0 {
                lines.push(TooltipLine {
                    text: format!("+{:.1} Attack Knockback (Air)", m.attack_knockback),
                    argb: 0xFF55FF55,
                });
            }
            if m.knockback_resistance > 0.0 {
                lines.push(TooltipLine {
                    text: format!("+{:.2} Knockback Resistance (Earth)", m.knockback_resistance),
                    argb: 0xFF55FF55,
                });
            }
            if m.swim_speed > 0.0 {
                lines.push(TooltipLine {
                    text: format!("+{:.2} Swim Speed (Water)", m.swim_speed),
                    argb: 0xFF55FF55,
                });
            }
            lines.push(TooltipLine {
                text: "Fireproof; carry in offhand/mainhand (Curios slot unavailable)".into(),
                argb: 0xFF888888,
            });
        }
        ItemKind::Armor { tier, slot } => {
            let stats = armor_elemental_modifiers(item.school, tier);
            lines.push(TooltipLine {
                text: format!(
                    "Tier: {} ({}) | +{} Mana, +{}/s Regen",
                    tier.id(),
                    slot.id(),
                    cfg.armor_max_mana,
                    cfg.armor_mana_regen
                ),
                argb: 0xFFFFD166,
            });
            for elem in BaseElement::ALL {
                let d = stats.defense_for(elem);
                let p = stats.power_for(elem);
                if d != 0.0 || p != 0.0 {
                    let argb = if d < 0.0 { 0xFFFF6B6B } else { 0xFF7CE87C };
                    lines.push(TooltipLine {
                        text: format!("  {}: {:+.1} Def, {:+.1} Pwr", elem.id(), d, p),
                        argb,
                    });
                }
            }
        }
    }
    lines
}
