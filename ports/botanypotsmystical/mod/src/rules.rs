//! Pure domain rules for BotanyPots-Mystical (`botanypotsmystical`).
//!
//! Zero Horizon types and zero external crate dependencies; unit-tested directly
//! in `tests/logic/`. Every constant, formula, tag mapping, and drop rule matches
//! the disassembled bytecode of `botanypotsmystical-neoforge-1.21.1-21.1.12.jar`
//! and Mystical Agriculture 8.0.29 (`Crop.getSecondaryChance`, `CropTier`).

use std::collections::BTreeMap;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "botanypotsmystical";

/// Custom recipe type & serializer ID registered by `MysticalBotanyPotsContent`.
pub const RECIPE_TYPE_MYSTICAL_CROP: &str = "botanypotsmystical:mystical_crop";

/// Crop generator ID registered by `MysticalBotanyPotsPlugin`.
pub const CROP_GENERATOR_ID: &str = "botanypotsmystical:crop";

/// Upstream BotanyPots soil recipe type contributed for MA farmlands and cruxes.
pub const RECIPE_TYPE_BLOCK_DERIVED_SOIL: &str = "botanypots:block_derived_soil";

/// Upstream BotanyPots dirt soil tag ID.
pub const TAG_DIRT_SOIL: &str = "botanypots:soil/dirt";

/// Fertilized essence item ID from Mystical Agriculture.
pub const FERTILIZED_ESSENCE_ID: &str = "mysticalagriculture:fertilized_essence";

/// Inferium farmland block ID passed to `Crop.getSecondaryChance(INFERIUM_FARMLAND)`.
pub const INFERIUM_FARMLAND_ID: &str = "mysticalagriculture:inferium_farmland";

/// Config path relative to `config/` for general settings.
/// Upstream Prickle path: `botanypots-mysticalagriculture/general`.
pub const CONFIG_FILE_GENERAL: &str = "botanypotsmystical/general.toml";

/// Config path relative to `config/` for per-tier tick rates.
/// Upstream Prickle path: `botanypots-mysticalagriculture/tiers/<namespace>/<path>`.
pub const CONFIG_FILE_TIERS: &str = "botanypotsmystical/tiers.toml";

/// Upstream Mystical Agriculture default for `secondarySeedDrops`.
pub const DEFAULT_SECONDARY_SEED_DROPS: bool = true;

/// Upstream Mystical Agriculture default for `fertilizedEssenceDropChance`.
pub const DEFAULT_FERTILIZED_ESSENCE_DROP_CHANCE: f64 = 0.1;

/// Base growth duration in ticks (60 seconds) used by `TierConfig`.
pub const BASE_TIER_TICK_RATE: f64 = 1200.0;

/// Per-tier growth time increment factor used by `TierConfig`.
pub const TIER_TICK_RATE_STEP: f32 = 0.25;

/// Validate a Horizon/Minecraft identifier or namespace string.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Validate a `namespace:path` resource location (allowing `/` in path).
pub fn is_valid_resource_location(id: &str) -> bool {
    let Some((ns, path)) = id.split_once(':') else {
        return false;
    };
    if path.contains(':') || ns.is_empty() || path.is_empty() {
        return false;
    }
    ns.bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.'))
        && path.bytes().all(|b| {
            b.is_ascii_lowercase()
                || b.is_ascii_digit()
                || matches!(b, b'_' | b'-' | b'.' | b'/')
        })
}

/// Mirrors `net.darkhax.botanypotsmystical.common.impl.config.General` plus the
/// two upstream Mystical Agriculture config values wired by `NeoForgeMod`.
#[derive(Clone, Debug, PartialEq)]
pub struct GeneralConfig {
    /// Require tier-appropriate farmland (true) or allow `#botanypots:soil/dirt` (false).
    pub require_soil_tier: bool,
    /// Allow `mysticalagriculture:fertilized_essence` as a bonus drop.
    pub allow_fertilized_essence_drops: bool,
    /// Allow seed drops (primary guaranteed + optional secondary).
    pub allow_seed_drops: bool,
    /// Mirrors MA `ModConfigs.SECONDARY_SEED_DROPS`.
    pub secondary_seed_drops: bool,
    /// Mirrors MA `ModConfigs.FERTILIZED_ESSENCE_DROP_CHANCE` (0.0..=1.0).
    pub fertilized_essence_drop_chance: f64,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            require_soil_tier: true,
            allow_fertilized_essence_drops: true,
            allow_seed_drops: true,
            secondary_seed_drops: DEFAULT_SECONDARY_SEED_DROPS,
            fertilized_essence_drop_chance: DEFAULT_FERTILIZED_ESSENCE_DROP_CHANCE,
        }
    }
}

impl GeneralConfig {
    /// Serialize to a clean TOML config file.
    pub fn to_toml(&self) -> String {
        format!(
            "# BotanyPots-Mystical general configuration\n\
             # Mirrors net.darkhax.botanypotsmystical.common.impl.config.General\n\
             require_soil_tier = {}\n\
             allow_fertilized_essence_drops = {}\n\
             allow_seed_drops = {}\n\
             \n\
             # Mirrors Mystical Agriculture ModConfigs defaults\n\
             secondary_seed_drops = {}\n\
             fertilized_essence_drop_chance = {}\n",
            self.require_soil_tier,
            self.allow_fertilized_essence_drops,
            self.allow_seed_drops,
            self.secondary_seed_drops,
            format_f64_clean(self.fertilized_essence_drop_chance),
        )
    }

    /// Merge recognized keys from TOML text into `self`. Unknown keys and comments are ignored.
    pub fn merge_toml(&mut self, text: &str) {
        for (k, v) in parse_flat_toml(text) {
            match k.as_str() {
                "require_soil_tier" => {
                    if let Some(b) = parse_bool(&v) {
                        self.require_soil_tier = b;
                    }
                }
                "allow_fertilized_essence_drops" => {
                    if let Some(b) = parse_bool(&v) {
                        self.allow_fertilized_essence_drops = b;
                    }
                }
                "allow_seed_drops" => {
                    if let Some(b) = parse_bool(&v) {
                        self.allow_seed_drops = b;
                    }
                }
                "secondary_seed_drops" => {
                    if let Some(b) = parse_bool(&v) {
                        self.secondary_seed_drops = b;
                    }
                }
                "fertilized_essence_drop_chance" => {
                    if let Ok(n) = v.parse::<f64>()
                        && n.is_finite()
                    {
                        self.fertilized_essence_drop_chance = n.clamp(0.0, 1.0);
                    }
                }
                _ => {}
            }
        }
    }

    /// Apply a single runtime setting by key/value (used by `/botanypotsmystical set`).
    pub fn set_key(&mut self, key: &str, value: &str) -> Result<String, String> {
        match key {
            "require_soil_tier" => {
                let b = parse_bool(value).ok_or_else(|| format!("expected boolean, got {value}"))?;
                self.require_soil_tier = b;
                Ok(format!("require_soil_tier = {b}"))
            }
            "allow_fertilized_essence_drops" => {
                let b = parse_bool(value).ok_or_else(|| format!("expected boolean, got {value}"))?;
                self.allow_fertilized_essence_drops = b;
                Ok(format!("allow_fertilized_essence_drops = {b}"))
            }
            "allow_seed_drops" => {
                let b = parse_bool(value).ok_or_else(|| format!("expected boolean, got {value}"))?;
                self.allow_seed_drops = b;
                Ok(format!("allow_seed_drops = {b}"))
            }
            "secondary_seed_drops" => {
                let b = parse_bool(value).ok_or_else(|| format!("expected boolean, got {value}"))?;
                self.secondary_seed_drops = b;
                Ok(format!("secondary_seed_drops = {b}"))
            }
            "fertilized_essence_drop_chance" => {
                let n = value
                    .parse::<f64>()
                    .ok()
                    .filter(|n| n.is_finite())
                    .ok_or_else(|| format!("expected number in [0.0, 1.0], got {value}"))?;
                let clamped = n.clamp(0.0, 1.0);
                self.fertilized_essence_drop_chance = clamped;
                Ok(format!(
                    "fertilized_essence_drop_chance = {}",
                    format_f64_clean(clamped)
                ))
            }
            _ => Err(format!(
                "unknown key `{key}` (valid: require_soil_tier, allow_fertilized_essence_drops, allow_seed_drops, secondary_seed_drops, fertilized_essence_drop_chance)"
            )),
        }
    }
}

/// Mirrors `net.darkhax.botanypotsmystical.common.impl.config.TierConfig`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TierConfig {
    /// Ticks required for a crop of this tier to mature in a Botany Pot.
    pub tier_tick_rate: i32,
}

impl TierConfig {
    /// Exact formula from `TierConfig(CropTier)`:
    /// `1200.0d + Math.floor((Math.max(0, tier.getValue() - 1) as float) * 0.25f * 1200.0f)`.
    pub fn default_tick_rate(tier_value: i32) -> i32 {
        let extra_tiers = (tier_value.saturating_sub(1)).max(0) as f32;
        let bonus = (extra_tiers * TIER_TICK_RATE_STEP * BASE_TIER_TICK_RATE as f32) as f64;
        (BASE_TIER_TICK_RATE + bonus.floor()) as i32
    }

    /// Construct default tier config for a given Mystical Agriculture tier value.
    pub fn for_tier_value(tier_value: i32) -> Self {
        Self {
            tier_tick_rate: Self::default_tick_rate(tier_value),
        }
    }
}

/// Definition of a Mystical Agriculture `CropTier`.
#[derive(Clone, Debug, PartialEq)]
pub struct CropTier {
    pub id: String,
    pub value: i32,
    pub farmland_id: String,
    pub has_secondary_seed_drop: bool,
    pub base_secondary_chance: f64,
}

impl CropTier {
    /// Look up one of the 7 canonical Mystical Agriculture / Mystical Agradditions tiers.
    pub fn builtin(id: &str) -> Option<Self> {
        let (value, farmland) = match id {
            "mysticalagriculture:elemental" => (1, "mysticalagriculture:inferium_farmland"),
            "mysticalagriculture:1" => (1, "mysticalagriculture:inferium_farmland"),
            "mysticalagriculture:2" => (2, "mysticalagriculture:prudentium_farmland"),
            "mysticalagriculture:3" => (3, "mysticalagriculture:tertium_farmland"),
            "mysticalagriculture:4" => (4, "mysticalagriculture:imperium_farmland"),
            "mysticalagriculture:5" => (5, "mysticalagriculture:supremium_farmland"),
            "mysticalagradditions:6" => (6, "mysticalagradditions:insanium_farmland"),
            _ => return None,
        };
        Some(Self {
            id: id.to_owned(),
            value,
            farmland_id: farmland.to_owned(),
            has_secondary_seed_drop: true,
            base_secondary_chance: 0.1,
        })
    }

    /// Look up a built-in tier by numeric tier value (1..=6).
    pub fn by_value(value: i32) -> Self {
        match value {
            1 => Self::builtin("mysticalagriculture:1").unwrap(),
            2 => Self::builtin("mysticalagriculture:2").unwrap(),
            3 => Self::builtin("mysticalagriculture:3").unwrap(),
            4 => Self::builtin("mysticalagriculture:4").unwrap(),
            5 => Self::builtin("mysticalagriculture:5").unwrap(),
            6 => Self::builtin("mysticalagradditions:6").unwrap(),
            v => Self {
                id: format!("mysticalagriculture:{v}"),
                value: v,
                farmland_id: "mysticalagriculture:inferium_farmland".to_owned(),
                has_secondary_seed_drop: true,
                base_secondary_chance: 0.1,
            },
        }
    }

    /// All 7 canonical tiers in deterministic order.
    pub fn all_builtins() -> Vec<Self> {
        [
            "mysticalagriculture:elemental",
            "mysticalagriculture:1",
            "mysticalagriculture:2",
            "mysticalagriculture:3",
            "mysticalagriculture:4",
            "mysticalagriculture:5",
            "mysticalagradditions:6",
        ]
        .into_iter()
        .map(|id| Self::builtin(id).unwrap())
        .collect()
    }

    /// Matches `CropTier.isEffectiveFarmland(block)` for the farmland block ID passed to `MysticalCrop`.
    pub fn is_effective_farmland(&self, farmland_block_id: &str) -> bool {
        self.farmland_id == farmland_block_id
    }
}

/// Return the upstream `mysticalagradditions:*_crux` block ID required by one of the
/// 6 tier-6 crux crops shipped in `botanypotsmystical-neoforge-1.21.1-21.1.12.jar`.
pub fn crux_block_for_crop(crop_id: &str) -> Option<&'static str> {
    match crop_id {
        "mysticalagradditions:awakened_draconium" => {
            Some("mysticalagradditions:awakened_draconium_crux")
        }
        "mysticalagradditions:dragon_egg" => Some("mysticalagradditions:dragon_egg_crux"),
        "mysticalagradditions:gaia_spirit" => Some("mysticalagradditions:gaia_spirit_crux"),
        "mysticalagradditions:nether_star" => Some("mysticalagradditions:nether_star_crux"),
        "mysticalagradditions:neutronium" => Some("mysticalagradditions:neutronium_crux"),
        "mysticalagradditions:nitro_crystal" => Some("mysticalagradditions:nitro_crystal_crux"),
        _ => None,
    }
}

/// Exact mapping from `MysticalCrop.SOIL_TIERS`.
pub fn soil_tag_for_tier(tier_id: &str, mystical_agradditions_loaded: bool) -> Option<&'static str> {
    match tier_id {
        "mysticalagriculture:elemental" => Some("botanypotsmystical:soil/elemental"),
        "mysticalagriculture:1" => Some("botanypotsmystical:soil/inferium"),
        "mysticalagriculture:2" => Some("botanypotsmystical:soil/prudentium"),
        "mysticalagriculture:3" => Some("botanypotsmystical:soil/tertium"),
        "mysticalagriculture:4" => Some("botanypotsmystical:soil/imperium"),
        "mysticalagriculture:5" => Some("botanypotsmystical:soil/supremium"),
        "mysticalagradditions:6" if mystical_agradditions_loaded => {
            Some("botanypotsmystical:soil/insanium")
        }
        _ => None,
    }
}

/// Expand the 7 hierarchical `botanypotsmystical:soil/*` tags exactly as defined
/// in `data/botanypotsmystical/tags/item/soil/*.json`.
pub fn expand_soil_tier_tag(tag_id: &str, insanium_available: bool) -> Vec<&'static str> {
    let tag = tag_id.strip_prefix('#').unwrap_or(tag_id);
    let mut out = Vec::new();
    let start_level = match tag {
        "botanypotsmystical:soil/elemental" | "botanypotsmystical:soil/inferium" => 1,
        "botanypotsmystical:soil/prudentium" => 2,
        "botanypotsmystical:soil/tertium" => 3,
        "botanypotsmystical:soil/imperium" => 4,
        "botanypotsmystical:soil/supremium" => 5,
        "botanypotsmystical:soil/insanium" => 6,
        _ => return out,
    };
    if start_level <= 1 {
        out.push("mysticalagriculture:inferium_farmland");
    }
    if start_level <= 2 {
        out.push("mysticalagriculture:prudentium_farmland");
    }
    if start_level <= 3 {
        out.push("mysticalagriculture:tertium_farmland");
    }
    if start_level <= 4 {
        out.push("mysticalagriculture:imperium_farmland");
    }
    if start_level <= 5 {
        out.push("mysticalagriculture:supremium_farmland");
    }
    if start_level <= 6 && insanium_available {
        out.push("mysticalagradditions:insanium_farmland");
    }
    out
}

/// Deterministic store of per-tier tick rates (`BTreeMap`, never `HashMap`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TierConfigStore {
    overrides: BTreeMap<String, TierConfig>,
}

impl Default for TierConfigStore {
    fn default() -> Self {
        let mut overrides = BTreeMap::new();
        for tier in CropTier::all_builtins() {
            overrides.insert(tier.id.clone(), TierConfig::for_tier_value(tier.value));
        }
        Self { overrides }
    }
}

impl TierConfigStore {
    /// Get the configured tick rate for `tier`, falling back to `TierConfig::default_tick_rate`.
    pub fn get(&self, tier: &CropTier) -> TierConfig {
        self.overrides
            .get(&tier.id)
            .copied()
            .unwrap_or_else(|| TierConfig::for_tier_value(tier.value))
    }

    /// Set a tier override (clamped to >= 1 tick).
    pub fn set(&mut self, tier_id: impl Into<String>, tick_rate: i32) {
        self.overrides.insert(
            tier_id.into(),
            TierConfig {
                tier_tick_rate: tick_rate.max(1),
            },
        );
    }

    /// Deterministic iterator over configured tier entries.
    pub fn entries(&self) -> impl Iterator<Item = (&str, TierConfig)> {
        self.overrides.iter().map(|(k, v)| (k.as_str(), *v))
    }

    /// Serialize to a flat TOML file using `tier_id` keys (dots/colons quoted).
    pub fn to_toml(&self) -> String {
        let mut out = String::from(
            "# BotanyPots-Mystical per-tier growth tick rates\n\
             # Formula: 1200 + floor(max(0, tier - 1) * 0.25 * 1200)\n",
        );
        for (id, cfg) in &self.overrides {
            out.push_str(&format!("\"{id}\" = {}\n", cfg.tier_tick_rate));
        }
        out
    }

    /// Merge recognized tier tick rates from TOML text.
    pub fn merge_toml(&mut self, text: &str) {
        for (k, v) in parse_flat_toml(text) {
            if is_valid_resource_location(&k)
                && let Ok(ticks) = v.parse::<i32>()
                && ticks >= 1
            {
                self.set(k, ticks);
            }
        }
    }
}

/// Complete crop metadata equivalent to Mystical Agriculture's `Crop` object.
#[derive(Clone, Debug, PartialEq)]
pub struct CropDescriptor {
    pub crop_id: String,
    pub tier: CropTier,
    pub crop_block_id: String,
    pub seeds_item_id: String,
    pub essence_item_id: String,
    pub crux_block_id: Option<String>,
    /// Override for `Crop.baseSecondaryChance`; `None` represents `-1.0` (use tier default).
    pub base_secondary_chance: Option<f64>,
    /// Mirrors `Crop.respectsEffectiveFarmland` (default `true`).
    pub respects_effective_farmland: bool,
}

impl CropDescriptor {
    /// Construct a conventional descriptor from a crop id (e.g. `mysticalagriculture:iron`).
    pub fn from_crop_id(crop_id: &str, tier: CropTier) -> Self {
        let name = crop_id.split_once(':').map_or(crop_id, |(_, p)| p);
        Self {
            crop_id: crop_id.to_owned(),
            tier,
            crop_block_id: format!("mysticalagriculture:{name}_crop"),
            seeds_item_id: format!("mysticalagriculture:{name}_seeds"),
            essence_item_id: format!("mysticalagriculture:{name}_essence"),
            crux_block_id: None,
            base_secondary_chance: None,
            respects_effective_farmland: true,
        }
    }

    /// Exact port of `Crop.getSecondaryChance(Block)` called with `INFERIUM_FARMLAND`.
    /// Because `INFERIUM_FARMLAND` is an `IEssenceFarmland`, it adds the crop's base secondary
    /// chance (or the tier's default `0.1`), plus `+0.1` if `respects_effective_farmland` and the
    /// tier's effective farmland is `inferium_farmland`, clamped to `1.0`.
    pub fn secondary_chance_on_inferium_farmland(&self) -> f32 {
        if !self.tier.has_secondary_seed_drop {
            return 0.0;
        }
        let mut chance = self
            .base_secondary_chance
            .filter(|&c| c > -1.0)
            .unwrap_or(self.tier.base_secondary_chance);
        if self.respects_effective_farmland
            && self.tier.is_effective_farmland(INFERIUM_FARMLAND_ID)
        {
            chance += 0.1;
        }
        chance.min(1.0) as f32
    }
}

/// BotanyPots soil ingredient matching `MysticalCrop.makeProperties`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SoilIngredient {
    /// Matches any item in the given tag (without leading `#`).
    Tag(String),
    /// Matches a single item ID.
    Item(String),
    /// Union (`NeoForge CompoundIngredient.of`) of sub-ingredients.
    Compound(Vec<SoilIngredient>),
}

impl SoilIngredient {
    /// Test whether `item_id` satisfies this ingredient, using `expand_tag` for tag lookups.
    pub fn matches_item(&self, item_id: &str, expand_tag: &dyn Fn(&str) -> Vec<String>) -> bool {
        match self {
            Self::Tag(tag) => expand_tag(tag).iter().any(|entry| entry == item_id),
            Self::Item(id) => id == item_id,
            Self::Compound(parts) => parts.iter().any(|p| p.matches_item(item_id, expand_tag)),
        }
    }

    /// Human-readable representation for commands and diagnostics.
    pub fn display(&self) -> String {
        match self {
            Self::Tag(tag) => format!("#{tag}"),
            Self::Item(id) => id.clone(),
            Self::Compound(parts) => parts
                .iter()
                .map(Self::display)
                .collect::<Vec<_>>()
                .join(" | "),
        }
    }
}

/// A single output entry inside BotanyPots' `SimpleDropProvider`.
#[derive(Clone, Debug, PartialEq)]
pub struct DropEntry {
    pub item_id: String,
    pub count: u32,
    pub chance: f32,
}

/// Resolved `BasicCrop.Properties` produced by `MysticalCrop.makeProperties`.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedMysticalCrop {
    pub crop_id: String,
    pub seed_item_id: String,
    pub crop_block_id: String,
    pub soil: SoilIngredient,
    pub growth_ticks: i32,
    pub light_level: i32,
    pub growth_modifier: f32,
    pub yield_modifier: f32,
    pub drops: Vec<DropEntry>,
}

/// Exact port of `MysticalCrop.makeProperties` + `MysticalCrop.getDrops`.
pub fn resolve_mystical_crop(
    crop: &CropDescriptor,
    config: &GeneralConfig,
    tiers: &TierConfigStore,
    mystical_agradditions_loaded: bool,
) -> ResolvedMysticalCrop {
    let mut soil = if config.require_soil_tier {
        match soil_tag_for_tier(&crop.tier.id, mystical_agradditions_loaded) {
            Some(tag) => SoilIngredient::Tag(tag.to_owned()),
            None => SoilIngredient::Item(crop.tier.farmland_id.clone()),
        }
    } else {
        SoilIngredient::Tag(TAG_DIRT_SOIL.to_owned())
    };

    if let Some(crux) = &crop.crux_block_id {
        soil = SoilIngredient::Compound(vec![soil, SoilIngredient::Item(crux.clone())]);
    }

    let growth_ticks = tiers.get(&crop.tier).tier_tick_rate;
    let secondary_chance = crop.secondary_chance_on_inferium_farmland();

    let mut drops = Vec::with_capacity(5);
    if config.allow_seed_drops {
        drops.push(DropEntry {
            item_id: crop.seeds_item_id.clone(),
            count: 1,
            chance: 1.0,
        });
        if config.secondary_seed_drops && secondary_chance > 0.0 {
            drops.push(DropEntry {
                item_id: crop.seeds_item_id.clone(),
                count: 1,
                chance: secondary_chance,
            });
        }
    }
    drops.push(DropEntry {
        item_id: crop.essence_item_id.clone(),
        count: 1,
        chance: 1.0,
    });
    if secondary_chance > 0.0 {
        drops.push(DropEntry {
            item_id: crop.essence_item_id.clone(),
            count: 1,
            chance: secondary_chance,
        });
    }
    if config.allow_fertilized_essence_drops && config.fertilized_essence_drop_chance > 0.0 {
        drops.push(DropEntry {
            item_id: FERTILIZED_ESSENCE_ID.to_owned(),
            count: 1,
            chance: config.fertilized_essence_drop_chance as f32,
        });
    }

    ResolvedMysticalCrop {
        crop_id: crop.crop_id.clone(),
        seed_item_id: crop.seeds_item_id.clone(),
        crop_block_id: crop.crop_block_id.clone(),
        soil,
        growth_ticks,
        light_level: 0,
        growth_modifier: 1.0,
        yield_modifier: 1.0,
        drops,
    }
}

/// Generate the exact upstream `MysticalCropGenerator.generateData` JSON (including
/// `bookshelf:load_conditions`).
pub fn generate_upstream_crop_json(crop_block_id: &str, seed_item_id: &str, crop_id: &str) -> String {
    format!(
        "{{\"bookshelf:load_conditions\":[{{\"type\":\"bookshelf:block_exists\",\"values\":[{block}]}},{{\"type\":\"bookshelf:item_exists\",\"values\":[{item}]}}],\"type\":\"{rtype}\",\"crop_id\":{cid}}}",
        block = json_quote(crop_block_id),
        item = json_quote(seed_item_id),
        rtype = RECIPE_TYPE_MYSTICAL_CROP,
        cid = json_quote(crop_id),
    )
}

/// Generate the Horizon-normalized `botanypotsmystical:mystical_crop` recipe JSON
/// (without `bookshelf:load_conditions`).
pub fn generate_horizon_crop_json(crop_id: &str) -> String {
    format!(
        "{{\"type\":\"{rtype}\",\"crop_id\":{cid}}}",
        rtype = RECIPE_TYPE_MYSTICAL_CROP,
        cid = json_quote(crop_id),
    )
}

/// Generate a `botanypots:block_derived_soil` recipe JSON for a soil or crux block.
pub fn generate_soil_recipe_json(block_id: &str, growth_modifier: f32) -> String {
    format!(
        "{{\"type\":\"{rtype}\",\"block\":{block},\"growth_modifier\":{gm}}}",
        rtype = RECIPE_TYPE_BLOCK_DERIVED_SOIL,
        block = json_quote(block_id),
        gm = format_f64_clean(f64::from(growth_modifier)),
    )
}

/// Parse and validate `crop_id` from a `botanypotsmystical:mystical_crop` recipe JSON object.
/// Matches `MysticalCrop.CODEC` (`ResourceLocation.CODEC.fieldOf("crop_id")`).
pub fn parse_mystical_crop_recipe(json: &str) -> Result<String, String> {
    let trimmed = json.trim();
    if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
        return Err("recipe must be a JSON object".into());
    }
    let crop_id = extract_json_string_field(trimmed, "crop_id")
        .ok_or_else(|| "missing string field `crop_id`".to_owned())?;
    if !is_valid_resource_location(&crop_id) {
        return Err(format!("invalid crop_id resource location: `{crop_id}`"));
    }
    Ok(crop_id)
}

/// Build the `data/botanypots/tags/item/soil/dirt.json` overlay payload from tag entries.
pub fn build_dirt_tag_json(entries: &[(&str, bool)]) -> String {
    let mut parts = Vec::with_capacity(entries.len());
    for &(id, required) in entries {
        if required {
            parts.push(json_quote(id));
        } else {
            parts.push(format!(
                "{{\"id\":{},\"required\":false}}",
                json_quote(id)
            ));
        }
    }
    format!("{{\"values\":[{}]}}", parts.join(","))
}

fn json_quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Extract a top-level string field value from a simple JSON object without pulling in serde.
fn extract_json_string_field(obj: &str, field: &str) -> Option<String> {
    let needle = format!("\"{field}\"");
    let mut depth = 0usize;
    let bytes = obj.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                if depth == 1 && obj[i..].starts_with(&needle) {
                    let mut j = i + needle.len();
                    while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                        j += 1;
                    }
                    if bytes.get(j) == Some(&b':') {
                        j += 1;
                        while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                            j += 1;
                        }
                        if bytes.get(j) == Some(&b'"') {
                            return read_json_string(&obj[j..]);
                        }
                    }
                }
                // Skip string literal safely
                i += 1;
                while i < bytes.len() {
                    if bytes[i] == b'\\' {
                        i += 2;
                    } else if bytes[i] == b'"' {
                        break;
                    } else {
                        i += 1;
                    }
                }
            }
            b'{' | b'[' => depth += 1,
            b'}' | b']' => depth = depth.saturating_sub(1),
            _ => {}
        }
        i += 1;
    }
    None
}

fn read_json_string(s: &str) -> Option<String> {
    let mut chars = s.chars();
    if chars.next()? != '"' {
        return None;
    }
    let mut out = String::new();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                other => out.push(other),
            },
            other => out.push(other),
        }
    }
    None
}

fn parse_flat_toml(text: &str) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    for raw_line in text.lines() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.is_empty() || line.starts_with('[') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let key = k.trim().trim_matches('"').trim_matches('\'').to_owned();
        let val = v.trim().trim_matches('"').trim_matches('\'').to_owned();
        if !key.is_empty() {
            pairs.push((key, val));
        }
    }
    pairs
}

fn parse_bool(s: &str) -> Option<bool> {
    match s.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Some(true),
        "false" | "0" | "no" | "off" => Some(false),
        _ => None,
    }
}

fn format_f64_clean(v: f64) -> String {
    let s = format!("{v:.6}");
    let trimmed = s.trim_end_matches('0');
    if let Some(int_part) = trimmed.strip_suffix('.') {
        format!("{int_part}.0")
    } else {
        trimmed.to_owned()
    }
}
