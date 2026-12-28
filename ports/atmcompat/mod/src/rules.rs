//! Pure domain rules for ATM: Compat (`atmcompat`).
//!
//! Zero Horizon types live in this module so it is unit-tested standalone in `tests/logic`.
//! Every constant and formula is derived directly from `atmcompat-1.21.1-1.0.0.jar`.

/// Package and Horizon resource namespace owned by this port.
///
/// Upstream declared its objects under `allthemodium:` and a data map under `enderio:`.
/// In Horizon, two loaded mods cannot share a namespace, so this port owns only `atmcompat:`
/// and keeps the legacy IDs mapped via [`resolve_canonical_id`].
pub const MOD_ID: &str = "atmcompat";

/// Source Jar capacity in Ars Nouveau Source units (`100_000`, 10× the standard 10k jar).
pub const SOURCE_JAR_CAPACITY: i32 = 100_000;
/// Maximum Source inserted or extracted per transfer operation.
pub const SOURCE_JAR_MAX_TRANSFER: i32 = 100_000;
/// Source units per visual fill step (`10_000` per step across steps `1..=11`).
pub const SOURCE_JAR_FILL_STEP: i32 = 10_000;
/// Maximum blockstate `fill` level (matches `SourceJar.fill` clamped to `11`).
pub const SOURCE_JAR_MAX_FILL: i32 = 11;

/// Horizon block ID for the Unobtainium Source Jar.
pub const SOURCE_JAR_BLOCK: &str = "atmcompat:allthemodium_source_jar";
/// Upstream ATM10A block/item ID.
pub const SOURCE_JAR_LEGACY_ID: &str = "allthemodium:allthemodium_source_jar";
/// Block entity type ID.
pub const SOURCE_JAR_BE_TYPE: &str = "atmcompat:allthemodium_source_jar";
/// Custom data component preserving stored Source on the item stack.
pub const SOURCE_JAR_COMPONENT: &str = "atmcompat:source_contents";
/// NBT integer key storing Source on the block entity compound.
pub const SOURCE_JAR_NBT_KEY: &str = "Source";
/// Creative tab ID declared in `data/atmcompat/horizon/creative_tab/compat.json`.
pub const CREATIVE_TAB_ID: &str = "atmcompat:compat";
/// Item conduit ticks per transfer cycle.
pub const CONDUIT_TICKS_PER_CYCLE: u32 = 1;

/// Base source jar hardness & explosion resistance (matches `ModBlock.defaultProperties()`).
pub const SOURCE_JAR_HARDNESS: f32 = 1.5;
pub const SOURCE_JAR_EXPLOSION_RESISTANCE: f32 = 6.0;

/// Validate a Horizon identifier or namespace string.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Optional compatibility modules matching `net.allthemods.atmcompat.compat.CompatModule`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CompatModule {
    AllthemodiumEnderio,
    AllthemodiumArsNouveau,
}

impl CompatModule {
    pub const ALL: [CompatModule; 2] = [
        CompatModule::AllthemodiumEnderio,
        CompatModule::AllthemodiumArsNouveau,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            CompatModule::AllthemodiumEnderio => "ALLTHEMODIUM_ENDERIO",
            CompatModule::AllthemodiumArsNouveau => "ALLTHEMODIUM_ARS_NOUVEAU",
        }
    }

    pub const fn original_namespace(self) -> &'static str {
        "allthemodium"
    }

    pub const fn required_mods(self) -> &'static [&'static str] {
        match self {
            CompatModule::AllthemodiumEnderio => &["allthemodium", "enderio"],
            CompatModule::AllthemodiumArsNouveau => &["allthemodium", "ars_nouveau"],
        }
    }

    /// Returns true if every required upstream mod ID is present in `loaded_mods`.
    pub fn is_active(self, loaded_mods: &[&str]) -> bool {
        self.required_mods()
            .iter()
            .all(|req| loaded_mods.contains(req))
    }
}

/// Material tier across ATM10A compat items.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tier {
    Allthemodium,
    Vibranium,
    Unobtainium,
}

impl Tier {
    pub const fn id(self) -> &'static str {
        match self {
            Tier::Allthemodium => "allthemodium",
            Tier::Vibranium => "vibranium",
            Tier::Unobtainium => "unobtainium",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Tier::Allthemodium => "Allthemodium",
            Tier::Vibranium => "Vibranium",
            Tier::Unobtainium => "Unobtainium",
        }
    }

    pub const fn ingot_tag(self) -> &'static str {
        match self {
            Tier::Allthemodium => "c:ingots/allthemodium",
            Tier::Vibranium => "c:ingots/vibranium",
            Tier::Unobtainium => "c:ingots/unobtainium",
        }
    }
}

/// Item rarity matching vanilla `net.minecraft.world.item.Rarity`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
}

impl Rarity {
    pub const fn as_str(self) -> &'static str {
        match self {
            Rarity::Common => "common",
            Rarity::Uncommon => "uncommon",
            Rarity::Rare => "rare",
            Rarity::Epic => "epic",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Rarity::Common => "Common",
            Rarity::Uncommon => "Uncommon",
            Rarity::Rare => "Rare",
            Rarity::Epic => "Epic",
        }
    }
}

/// Exact EnderIO capacitor specs from `EnderIOItems.<clinit>`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CapacitorSpec {
    pub id: &'static str,
    pub legacy_id: &'static str,
    pub display_name: &'static str,
    pub tier: Tier,
    pub base_modifier: f32,
    pub rarity: Rarity,
    pub enchantment_glint: bool,
}

impl CapacitorSpec {
    /// Energy buffer or transfer scaling for a machine base value (`base * modifier`).
    pub fn scale_value(&self, base: f32) -> f32 {
        base * self.base_modifier
    }

    /// Integer energy buffer scaling, clamping negative/zero inputs to 0.
    pub fn scale_energy(&self, base_fe: u64) -> u64 {
        ((base_fe as f64) * (self.base_modifier as f64)).round() as u64
    }
}

pub const CAPACITORS: [CapacitorSpec; 3] = [
    CapacitorSpec {
        id: "atmcompat:allthemodium_capacitor",
        legacy_id: "allthemodium:allthemodium_capacitor",
        display_name: "Allthemodium Capacitor",
        tier: Tier::Allthemodium,
        base_modifier: 4.0,
        rarity: Rarity::Rare,
        enchantment_glint: false,
    },
    CapacitorSpec {
        id: "atmcompat:vibranium_capacitor",
        legacy_id: "allthemodium:vibranium_capacitor",
        display_name: "Vibranium Capacitor",
        tier: Tier::Vibranium,
        base_modifier: 5.0,
        rarity: Rarity::Epic,
        enchantment_glint: false,
    },
    CapacitorSpec {
        id: "atmcompat:unobtainium_capacitor",
        legacy_id: "allthemodium:unobtainium_capacitor",
        display_name: "Unobtainium Capacitor",
        tier: Tier::Unobtainium,
        base_modifier: 6.0,
        rarity: Rarity::Epic,
        enchantment_glint: true,
    },
];

/// Exact EnderIO grinding ball specs from `data/enderio/data_maps/item/grinding_ball.json`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GrindingBallSpec {
    pub id: &'static str,
    pub legacy_id: &'static str,
    pub display_name: &'static str,
    pub tier: Tier,
    pub output_multiplier: f32,
    pub bonus_multiplier: f32,
    pub power_use: f32,
    pub durability: u32,
}

impl GrindingBallSpec {
    /// Adjusted SAG Mill power cost for a recipe requiring `base_fe`.
    pub fn adjusted_power(&self, base_fe: u64) -> u64 {
        ((base_fe as f64) * (self.power_use as f64)).round() as u64
    }

    /// Adjusted primary output multiplier applied to `base_chance` (clamped to `[0.0, 1.0]`).
    pub fn adjusted_output_chance(&self, base_chance: f32) -> f32 {
        (base_chance * self.output_multiplier).clamp(0.0, 1.0)
    }

    /// Adjusted bonus drop multiplier applied to `base_chance` (clamped to `[0.0, 1.0]`).
    pub fn adjusted_bonus_chance(&self, base_chance: f32) -> f32 {
        (base_chance * self.bonus_multiplier).clamp(0.0, 1.0)
    }

    /// Apply `used` durability ticks; returns remaining durability (`0` means exhausted).
    pub fn consume_durability(&self, current_remaining: u32, used: u32) -> u32 {
        current_remaining.min(self.durability).saturating_sub(used)
    }
}

pub const GRINDING_BALLS: [GrindingBallSpec; 3] = [
    GrindingBallSpec {
        id: "atmcompat:allthemodium_grinding_ball",
        legacy_id: "allthemodium:allthemodium_grinding_ball",
        display_name: "Allthemodium Grinding Ball",
        tier: Tier::Allthemodium,
        output_multiplier: 1.85,
        bonus_multiplier: 1.75,
        power_use: 0.7,
        durability: 2500,
    },
    GrindingBallSpec {
        id: "atmcompat:vibranium_grinding_ball",
        legacy_id: "allthemodium:vibranium_grinding_ball",
        display_name: "Vibranium Grinding Ball",
        tier: Tier::Vibranium,
        output_multiplier: 2.0,
        bonus_multiplier: 1.9,
        power_use: 0.6,
        durability: 5000,
    },
    GrindingBallSpec {
        id: "atmcompat:unobtainium_grinding_ball",
        legacy_id: "allthemodium:unobtainium_grinding_ball",
        display_name: "Unobtainium Grinding Ball",
        tier: Tier::Unobtainium,
        output_multiplier: 2.25,
        bonus_multiplier: 2.1,
        power_use: 0.5,
        durability: 7500,
    },
];

/// EnderIO conduit transport kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConduitKind {
    Energy,
    Fluid,
    Item,
}

impl ConduitKind {
    pub const fn unit(self) -> &'static str {
        match self {
            ConduitKind::Energy => "FE/t",
            ConduitKind::Fluid => "mB/t",
            ConduitKind::Item => "items/cycle",
        }
    }

    pub const fn type_id(self) -> &'static str {
        match self {
            ConduitKind::Energy => "enderio:energy",
            ConduitKind::Fluid => "enderio:fluid",
            ConduitKind::Item => "enderio:item",
        }
    }
}

/// Exact EnderIO conduit specs from `data/allthemodium/enderio/conduit/*.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConduitSpec {
    pub id: &'static str,
    pub legacy_id: &'static str,
    pub display_name: &'static str,
    pub kind: ConduitKind,
    pub transfer_rate: u32,
    pub ticks_per_cycle: u32,
}

pub const CONDUITS: [ConduitSpec; 3] = [
    ConduitSpec {
        id: "atmcompat:allthemodium_energy_conduit",
        legacy_id: "allthemodium:allthemodium_energy",
        display_name: "Allthemodium Energy Conduit",
        kind: ConduitKind::Energy,
        transfer_rate: 1_000_000,
        ticks_per_cycle: CONDUIT_TICKS_PER_CYCLE,
    },
    ConduitSpec {
        id: "atmcompat:allthemodium_fluid_conduit",
        legacy_id: "allthemodium:allthemodium_fluid",
        display_name: "Allthemodium Fluid Conduit",
        kind: ConduitKind::Fluid,
        transfer_rate: 10_000,
        ticks_per_cycle: CONDUIT_TICKS_PER_CYCLE,
    },
    ConduitSpec {
        id: "atmcompat:allthemodium_item_conduit",
        legacy_id: "allthemodium:allthemodium_item",
        display_name: "Allthemodium Item Conduit",
        kind: ConduitKind::Item,
        transfer_rate: 64,
        ticks_per_cycle: CONDUIT_TICKS_PER_CYCLE,
    },
];

/// Recipe category metadata matching upstream `data/allthemodium/recipe/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecipeKind {
    CraftingShaped,
    EnchantingApparatus,
}

/// Catalog entry for one upstream ATM: Compat recipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecipeSpec {
    pub legacy_id: &'static str,
    pub kind: RecipeKind,
    pub result_id: &'static str,
    pub result_count: u32,
    pub source_cost: u32,
    pub keep_nbt_of_reagent: bool,
    pub requires_external_codec: bool,
}

pub const RECIPES: [RecipeSpec; 10] = [
    RecipeSpec {
        legacy_id: "allthemodium:ars_compat/allthemodium_source_jar",
        kind: RecipeKind::EnchantingApparatus,
        result_id: SOURCE_JAR_BLOCK,
        result_count: 1,
        source_cost: 10_000,
        keep_nbt_of_reagent: true,
        requires_external_codec: true,
    },
    RecipeSpec {
        legacy_id: "allthemodium:enderio/allthemodium_capacitor",
        kind: RecipeKind::CraftingShaped,
        result_id: "atmcompat:allthemodium_capacitor",
        result_count: 1,
        source_cost: 0,
        keep_nbt_of_reagent: false,
        requires_external_codec: false,
    },
    RecipeSpec {
        legacy_id: "allthemodium:enderio/vibranium_capacitor",
        kind: RecipeKind::CraftingShaped,
        result_id: "atmcompat:vibranium_capacitor",
        result_count: 1,
        source_cost: 0,
        keep_nbt_of_reagent: false,
        requires_external_codec: false,
    },
    RecipeSpec {
        legacy_id: "allthemodium:enderio/unobtainium_capacitor",
        kind: RecipeKind::CraftingShaped,
        result_id: "atmcompat:unobtainium_capacitor",
        result_count: 1,
        source_cost: 0,
        keep_nbt_of_reagent: false,
        requires_external_codec: false,
    },
    RecipeSpec {
        legacy_id: "allthemodium:enderio/allthemodium_grinding_ball",
        kind: RecipeKind::CraftingShaped,
        result_id: "atmcompat:allthemodium_grinding_ball",
        result_count: 24,
        source_cost: 0,
        keep_nbt_of_reagent: false,
        requires_external_codec: false,
    },
    RecipeSpec {
        legacy_id: "allthemodium:enderio/vibranium_grinding_ball",
        kind: RecipeKind::CraftingShaped,
        result_id: "atmcompat:vibranium_grinding_ball",
        result_count: 24,
        source_cost: 0,
        keep_nbt_of_reagent: false,
        requires_external_codec: false,
    },
    RecipeSpec {
        legacy_id: "allthemodium:enderio/unobtainium_grinding_ball",
        kind: RecipeKind::CraftingShaped,
        result_id: "atmcompat:unobtainium_grinding_ball",
        result_count: 24,
        source_cost: 0,
        keep_nbt_of_reagent: false,
        requires_external_codec: false,
    },
    RecipeSpec {
        legacy_id: "allthemodium:enderio/allthemodium_energy_conduit",
        kind: RecipeKind::CraftingShaped,
        result_id: "atmcompat:allthemodium_energy_conduit",
        result_count: 8,
        source_cost: 0,
        keep_nbt_of_reagent: false,
        requires_external_codec: true,
    },
    RecipeSpec {
        legacy_id: "allthemodium:enderio/allthemodium_fluid_conduit",
        kind: RecipeKind::CraftingShaped,
        result_id: "atmcompat:allthemodium_fluid_conduit",
        result_count: 8,
        source_cost: 0,
        keep_nbt_of_reagent: false,
        requires_external_codec: true,
    },
    RecipeSpec {
        legacy_id: "allthemodium:enderio/allthemodium_item_conduit",
        kind: RecipeKind::CraftingShaped,
        result_id: "atmcompat:allthemodium_item_conduit",
        result_count: 8,
        source_cost: 0,
        keep_nbt_of_reagent: false,
        requires_external_codec: true,
    },
];

/// Pure state machine for the Unobtainium Source Jar (`AllTheModiumSourceJarTile`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceJarState {
    amount: i32,
}

impl Default for SourceJarState {
    fn default() -> Self {
        Self::new()
    }
}

impl SourceJarState {
    pub const fn new() -> Self {
        Self { amount: 0 }
    }

    pub const fn from_amount(amount: i32) -> Self {
        Self {
            amount: clamp_source(amount),
        }
    }

    pub const fn amount(self) -> i32 {
        self.amount
    }

    pub const fn capacity(self) -> i32 {
        SOURCE_JAR_CAPACITY
    }

    pub const fn is_empty(self) -> bool {
        self.amount <= 0
    }

    pub const fn is_full(self) -> bool {
        self.amount >= SOURCE_JAR_CAPACITY
    }

    /// Set the stored Source clamped to `0..=100_000`. Returns `true` if the value changed.
    pub fn set_amount(&mut self, amount: i32) -> bool {
        let next = clamp_source(amount);
        if next == self.amount {
            return false;
        }
        self.amount = next;
        true
    }

    /// Insert up to `max_receive` (capped at `SOURCE_JAR_MAX_TRANSFER`). Returns amount accepted.
    pub fn insert(&mut self, amount: i32, simulate: bool) -> i32 {
        if amount <= 0 {
            return 0;
        }
        let room = (SOURCE_JAR_CAPACITY - self.amount).max(0);
        let accepted = amount.min(SOURCE_JAR_MAX_TRANSFER).min(room);
        if !simulate {
            self.amount += accepted;
        }
        accepted
    }

    /// Extract up to `max_extract` (capped at `SOURCE_JAR_MAX_TRANSFER`). Returns amount removed.
    pub fn extract(&mut self, amount: i32, simulate: bool) -> i32 {
        if amount <= 0 {
            return 0;
        }
        let removed = amount.min(SOURCE_JAR_MAX_TRANSFER).min(self.amount);
        if !simulate {
            self.amount -= removed;
        }
        removed
    }

    /// Apply a signed delta (positive inserts, negative extracts). Returns actual signed change.
    pub fn apply_delta(&mut self, delta: i32) -> i32 {
        if delta > 0 {
            self.insert(delta, false)
        } else if delta < 0 {
            let to_extract = delta.saturating_neg();
            -self.extract(to_extract, false)
        } else {
            0
        }
    }

    /// Visual blockstate `fill` level (`0..=11`), matching upstream bytecode:
    /// `source == 0 ? 0 : Math.min(source / 10000 + 1, 11)`.
    pub const fn fill_level(self) -> i32 {
        if self.amount <= 0 {
            0
        } else {
            let raw = (self.amount / SOURCE_JAR_FILL_STEP) + 1;
            if raw > SOURCE_JAR_MAX_FILL {
                SOURCE_JAR_MAX_FILL
            } else {
                raw
            }
        }
    }

    /// Fullness percentage (`0..=100`), matching upstream bytecode: `(source * 100) / 100000`.
    pub const fn fullness_percent(self) -> i32 {
        ((self.amount as i64) * 100 / (SOURCE_JAR_CAPACITY as i64)) as i32
    }

    /// Client item property value (`0.0..=1.0`), matching `ArsNouveauClient`.
    pub fn item_fill_property(self) -> f32 {
        (self.amount as f32) / (SOURCE_JAR_CAPACITY as f32)
    }

    /// Vanilla comparator redstone output (`0..=15`).
    pub const fn comparator_signal(self) -> i32 {
        ((self.amount as i64) * 15 / (SOURCE_JAR_CAPACITY as i64)) as i32
    }

    /// Format the blockstate `fill` property value string (`"0"`..=`"11"`).
    pub const fn fill_property_str(self) -> &'static str {
        match self.fill_level() {
            0 => "0",
            1 => "1",
            2 => "2",
            3 => "3",
            4 => "4",
            5 => "5",
            6 => "6",
            7 => "7",
            8 => "8",
            9 => "9",
            10 => "10",
            _ => "11",
        }
    }
}

/// Clamp any raw Source integer into `0..=SOURCE_JAR_CAPACITY`.
pub const fn clamp_source(amount: i32) -> i32 {
    if amount < 0 {
        0
    } else if amount > SOURCE_JAR_CAPACITY {
        SOURCE_JAR_CAPACITY
    } else {
        amount
    }
}

/// Look up a capacitor spec by Horizon ID or upstream legacy ID.
pub fn capacitor_by_id(id: &str) -> Option<&'static CapacitorSpec> {
    CAPACITORS
        .iter()
        .find(|spec| spec.id == id || spec.legacy_id == id)
}

/// Look up a grinding ball spec by Horizon ID or upstream legacy ID.
pub fn grinding_ball_by_id(id: &str) -> Option<&'static GrindingBallSpec> {
    GRINDING_BALLS
        .iter()
        .find(|spec| spec.id == id || spec.legacy_id == id)
}

/// Look up a conduit spec by Horizon ID or upstream legacy ID.
pub fn conduit_by_id(id: &str) -> Option<&'static ConduitSpec> {
    CONDUITS
        .iter()
        .find(|spec| spec.id == id || spec.legacy_id == id)
}

/// Resolve an upstream `allthemodium:*` ID to this port's collision-free `atmcompat:*` ID.
pub fn resolve_canonical_id(id: &str) -> Option<&'static str> {
    if id == SOURCE_JAR_BLOCK || id == SOURCE_JAR_LEGACY_ID {
        return Some(SOURCE_JAR_BLOCK);
    }
    if let Some(c) = capacitor_by_id(id) {
        return Some(c.id);
    }
    if let Some(g) = grinding_ball_by_id(id) {
        return Some(g.id);
    }
    if let Some(c) = conduit_by_id(id) {
        return Some(c.id);
    }
    None
}

/// Format tooltip lines for the Unobtainium Source Jar item.
pub fn format_source_jar_tooltip(amount: i32) -> Vec<String> {
    let jar = SourceJarState::from_amount(amount);
    vec![
        format!("Source: {}% full", jar.fullness_percent()),
        format!("Stored: {}/{} (fill={})", jar.amount(), SOURCE_JAR_CAPACITY, jar.fill_level()),
    ]
}

/// Format tooltip lines for a capacitor item.
pub fn format_capacitor_tooltip(spec: &CapacitorSpec) -> Vec<String> {
    vec![
        format!("Capacitor Base Level: {:.1}x", spec.base_modifier),
        format!("Tier: {} ({})", spec.tier.display_name(), spec.rarity.label()),
    ]
}

/// Format tooltip lines for a grinding ball item.
pub fn format_grinding_ball_tooltip(spec: &GrindingBallSpec) -> Vec<String> {
    vec![
        format!("Output: {:.2}x | Bonus: {:.2}x", spec.output_multiplier, spec.bonus_multiplier),
        format!("Power Use: {:.2}x | Durability: {}", spec.power_use, spec.durability),
    ]
}

/// Summary line for `/atmcompat status`.
pub fn format_status_summary() -> String {
    format!(
        "ATM: Compat (atmcompat) | blocks=1 items=7 conduits={} recipes={} | source_jar_cap={} | ns=atmcompat (ARR clean-room)",
        CONDUITS.len(),
        RECIPES.len(),
        SOURCE_JAR_CAPACITY
    )
}

/// Multi-line spec dump for `/atmcompat specs`.
pub fn format_specs_report() -> Vec<String> {
    let mut lines = Vec::with_capacity(1 + CAPACITORS.len() + GRINDING_BALLS.len() + CONDUITS.len());
    lines.push(format!(
        "Source Jar: cap={} max_io={} fill_levels=0..={}",
        SOURCE_JAR_CAPACITY, SOURCE_JAR_MAX_TRANSFER, SOURCE_JAR_MAX_FILL
    ));
    for c in &CAPACITORS {
        lines.push(format!(
            "Capacitor {}: base={:.1}x rarity={} glint={}",
            c.id,
            c.base_modifier,
            c.rarity.as_str(),
            c.enchantment_glint
        ));
    }
    for g in &GRINDING_BALLS {
        lines.push(format!(
            "GrindingBall {}: out={:.2}x bonus={:.2}x power={:.2}x dur={}",
            g.id, g.output_multiplier, g.bonus_multiplier, g.power_use, g.durability
        ));
    }
    for k in &CONDUITS {
        lines.push(format!(
            "Conduit {}: rate={} {} ticks={}",
            k.id,
            k.transfer_rate,
            k.kind.unit(),
            k.ticks_per_cycle
        ));
    }
    lines
}
