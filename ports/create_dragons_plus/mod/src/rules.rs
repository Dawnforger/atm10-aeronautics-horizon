//! Pure domain rules for Create: Dragons Plus (`create_dragons_plus`).
//!
//! Zero Horizon types — unit-tested directly in `tests/logic/`.
//! Numeric constants and recipes are verified against `CreateDragonsPlus-1.11.9.jar`.

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "create_dragons_plus";
/// Upstream mod version ported.
pub const UPSTREAM_VERSION: &str = "1.11.9";

// ---------------------------------------------------------------------------
// Registry IDs
// ---------------------------------------------------------------------------

pub const BLOCK_FLUID_HATCH: &str = "create_dragons_plus:fluid_hatch";
pub const BLOCK_DRAGON_BREATH_CAULDRON: &str = "create_dragons_plus:dragon_breath_cauldron";
pub const BLOCK_FRAGILE_FLUID_TANK: &str = "create_dragons_plus:fragile_fluid_tank";
pub const BLOCK_LEVITITE_FRAGILE_FLUID_TANK: &str =
    "create_dragons_plus:levitite_fragile_fluid_tank";

pub const ITEM_BLAZE_UPGRADE_SMITHING_TEMPLATE: &str =
    "create_dragons_plus:blaze_upgrade_smithing_template";
pub const ITEM_RARE_BLAZE_PACKAGE: &str = "create_dragons_plus:rare_blaze_package";
pub const ITEM_RARE_MARBLE_GATE_PACKAGE: &str = "create_dragons_plus:rare_marble_gate_package";

pub const FLUID_DRAGON_BREATH: &str = "create_dragons_plus:dragon_breath";
pub const FLUID_DRAGON_BREATH_FLOWING: &str = "create_dragons_plus:flowing_dragon_breath";
pub const ITEM_DRAGON_BREATH_BUCKET: &str = "create_dragons_plus:dragon_breath_bucket";

pub const RECIPE_TYPE_FREEZING: &str = "create_dragons_plus:freezing";
pub const RECIPE_TYPE_ENDING: &str = "create_dragons_plus:ending";

pub const CORE_BLOCKS: &[&str] = &[
    BLOCK_FLUID_HATCH,
    BLOCK_DRAGON_BREATH_CAULDRON,
    BLOCK_FRAGILE_FLUID_TANK,
    BLOCK_LEVITITE_FRAGILE_FLUID_TANK,
];

pub const CORE_ITEMS: &[&str] = &[
    ITEM_BLAZE_UPGRADE_SMITHING_TEMPLATE,
    ITEM_RARE_BLAZE_PACKAGE,
    ITEM_RARE_MARBLE_GATE_PACKAGE,
];

// ---------------------------------------------------------------------------
// Exact upstream numeric constants (verified via javap)
// ---------------------------------------------------------------------------

/// One standard bucket in millibuckets.
pub const BUCKET_MB: u32 = 1000;
/// Dragon's Breath fluid per glass bottle (empty/fill recipes & cauldron levels).
pub const DRAGON_BREATH_BOTTLE_MB: u32 = 250;
/// Minimum level of `dragon_breath_cauldron`.
pub const CAULDRON_MIN_LEVEL: u8 = 1;
/// Maximum level of `dragon_breath_cauldron`.
pub const CAULDRON_MAX_LEVEL: u8 = 4;
/// Millibuckets per cauldron level (`1000 / 4`).
pub const CAULDRON_MB_PER_LEVEL: u32 = 250;
/// `DragonBreathCauldronBlock.CONTENT_HEIGHT_PER_LEVEL`.
pub const CAULDRON_CONTENT_HEIGHT_PER_LEVEL: f64 = 2.75;
/// Base content height in pixels (`4.0 / 16.0` + `level * 2.75 / 16.0`).
pub const CAULDRON_CONTENT_BASE_HEIGHT: f64 = 4.0;

/// Default capacity of a Fragile Fluid Tank (`CDPSEFluidConfig.fragileFluidTankCapacity`).
pub const FRAGILE_TANK_CAPACITY_MB: u32 = 1000;
/// Unit volume that amplifies break effects (`CDPSEFluidConfig.fragileFluidTankEffectAmplifiedUnit`).
pub const FRAGILE_TANK_AMPLIFIED_UNIT_MB: u32 = 250;
/// `CDPSEFluidConfig.fragileFluidTankExplosiveFluidMinPower`.
pub const FRAGILE_TANK_EXPLOSION_MIN_POWER: f32 = 1.0;
/// `CDPSEFluidConfig.fragileFluidTankExplosiveFluidMaxPower`.
pub const FRAGILE_TANK_EXPLOSION_MAX_POWER: f32 = 4.0;
/// `CDPSEFluidConfig.fragileFluidTankExplosiveFluidCausesFire`.
pub const FRAGILE_TANK_EXPLOSION_CAUSES_FIRE: bool = true;
/// Levitite Fragile Fluid Tank lift strength (`floating_materials/fragile_fluid_tank.json`).
pub const LEVITITE_TANK_LIFT_STRENGTH: f32 = 5.0;

/// `FreezingFanProcessingType.getPriority()`.
pub const FAN_PRIORITY_FREEZING: i32 = 600;
/// `ColoringFanProcessingType.getPriority()`.
pub const FAN_PRIORITY_COLORING: i32 = 500;
/// `EndingFanProcessingType.getPriority()`.
pub const FAN_PRIORITY_ENDING: i32 = 350;

/// Cooldown ticks between contact coloring operations (`ColoringFanProcessingType`).
pub const CONTACT_COLORING_COOLDOWN_TICKS: u64 = 10;
/// Tick interval for Dragon's Breath open-pipe & Ending fan damage (`DragonsBreathOpenPipeEffect`).
pub const DRAGON_BREATH_DAMAGE_INTERVAL_TICKS: u64 = 5;
/// `MobEffects.HARM` amplifier applied by Dragon's Breath open pipe / Ending fan (Instant Damage II).
pub const DRAGON_BREATH_HARM_AMPLIFIER: u8 = 1;
/// Freezing fan ticks added per entity tick (`FreezingFanProcessingType.affectEntity`).
pub const FREEZING_TICKS_PER_TICK: i32 = 3;

/// `CDPDragonBreathConfig.mobJarGenerationAmount` default (mB per second from Ender Dragon).
pub const DRAGON_BREATH_MOB_JAR_MB_PER_SEC: u32 = 50;

/// Water required to mix 1 dye item into dye fluid (`recipe/mixing/*_dye_from_item.json`).
pub const DYE_MIXING_WATER_MB: u32 = 250;
/// Output dye fluid volume from mixing 1 dye item + 250 mB water.
pub const DYE_MIXING_OUTPUT_MB: u32 = 250;

// ---------------------------------------------------------------------------
// Configuration (mirrors CDPConfig / CDPSEConfig defaults)
// ---------------------------------------------------------------------------

/// Runtime configuration mirroring Create: Dragons Plus's config classes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CdpConfig {
    pub enable_bulk_coloring: bool,
    pub enable_bulk_freezing: bool,
    pub enable_bulk_sanding: bool,
    pub enable_bulk_ending: bool,
    pub dye_fluids_color_items_on_contact: bool,
    pub dye_fluids_color_entities_on_contact: bool,
    pub dye_fluids_consume_source_on_contact: bool,
    pub dye_fluids_open_pipe_colors_items: bool,
    pub dye_fluids_open_pipe_colors_entities: bool,
    pub dye_fluids_lava_concrete: bool,
    pub dragon_breath_dripstone_duplication: bool,
    pub mob_jar_generation_mb_per_sec: u32,
    pub fragile_tank_capacity_mb: u32,
    pub fragile_tank_amplified_unit_mb: u32,
}

impl Default for CdpConfig {
    fn default() -> Self {
        Self {
            enable_bulk_coloring: true,
            enable_bulk_freezing: true,
            enable_bulk_sanding: true,
            enable_bulk_ending: true,
            dye_fluids_color_items_on_contact: true,
            dye_fluids_color_entities_on_contact: true,
            dye_fluids_consume_source_on_contact: false,
            dye_fluids_open_pipe_colors_items: true,
            dye_fluids_open_pipe_colors_entities: true,
            dye_fluids_lava_concrete: true,
            dragon_breath_dripstone_duplication: true,
            mob_jar_generation_mb_per_sec: DRAGON_BREATH_MOB_JAR_MB_PER_SEC,
            fragile_tank_capacity_mb: FRAGILE_TANK_CAPACITY_MB,
            fragile_tank_amplified_unit_mb: FRAGILE_TANK_AMPLIFIED_UNIT_MB,
        }
    }
}

// ---------------------------------------------------------------------------
// Identifier validation
// ---------------------------------------------------------------------------

/// Validate a resource path or namespaced Horizon identifier.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

// ---------------------------------------------------------------------------
// Vanilla Dye Variants (16 colors)
// ---------------------------------------------------------------------------

/// Metadata for a vanilla dye fluid variant registered by Create: Dragons Plus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DyeVariant {
    pub name: &'static str,
    pub display_name: &'static str,
    pub rgb_hex: u32,
    pub fluid_path: &'static str,
    pub fluid_id: &'static str,
    pub flowing_fluid_id: &'static str,
    pub bucket_id: &'static str,
    pub dye_item_id: &'static str,
    pub concrete_block_id: &'static str,
}

macro_rules! dye_variant {
    ($name:literal, $display:literal, $hex:expr) => {
        DyeVariant {
            name: $name,
            display_name: $display,
            rgb_hex: $hex,
            fluid_path: concat!($name, "_dye"),
            fluid_id: concat!("create_dragons_plus:", $name, "_dye"),
            flowing_fluid_id: concat!("create_dragons_plus:flowing_", $name, "_dye"),
            bucket_id: concat!("create_dragons_plus:", $name, "_dye_bucket"),
            dye_item_id: concat!("minecraft:", $name, "_dye"),
            concrete_block_id: concat!("minecraft:", $name, "_concrete"),
        }
    };
}

/// All 16 vanilla dye fluids in creative-tab order.
pub const VANILLA_DYES: &[DyeVariant] = &[
    dye_variant!("white", "White", 0xF9FFFE),
    dye_variant!("orange", "Orange", 0xF9801D),
    dye_variant!("magenta", "Magenta", 0xC74EBD),
    dye_variant!("light_blue", "Light Blue", 0x3AB3DA),
    dye_variant!("yellow", "Yellow", 0xFED83D),
    dye_variant!("lime", "Lime", 0x80C71F),
    dye_variant!("pink", "Pink", 0xF38BAA),
    dye_variant!("gray", "Gray", 0x474F52),
    dye_variant!("light_gray", "Light Gray", 0x9D9D97),
    dye_variant!("cyan", "Cyan", 0x169C9C),
    dye_variant!("purple", "Purple", 0x8932B8),
    dye_variant!("blue", "Blue", 0x3C44AA),
    dye_variant!("brown", "Brown", 0x835432),
    dye_variant!("green", "Green", 0x5E7C16),
    dye_variant!("red", "Red", 0xB02E26),
    dye_variant!("black", "Black", 0x1D1D21),
];

/// Colorable vanilla block/item family suffixes used by Bulk Coloring.
pub const COLORABLE_SUFFIXES: &[&str] = &[
    "_wool",
    "_concrete",
    "_concrete_powder",
    "_terracotta",
    "_glazed_terracotta",
    "_stained_glass",
    "_stained_glass_pane",
    "_carpet",
    "_bed",
    "_banner",
    "_candle",
    "_shulker_box",
    "_dye",
    "_bundle",
    "_harness",
];

/// Look up a dye variant by short color name (`"red"`), fluid id, or bucket id.
pub fn find_dye(name_or_id: &str) -> Option<&'static DyeVariant> {
    let trimmed = name_or_id.trim();
    VANILLA_DYES.iter().find(|d| {
        d.name == trimmed
            || d.fluid_id == trimmed
            || d.flowing_fluid_id == trimmed
            || d.bucket_id == trimmed
            || d.dye_item_id == trimmed
    })
}

/// Convert a dye fluid id (still or flowing) to its matching concrete block for lava interaction.
pub fn concrete_for_dye_fluid(fluid_id: &str) -> Option<&'static str> {
    VANILLA_DYES
        .iter()
        .find(|d| d.fluid_id == fluid_id || d.flowing_fluid_id == fluid_id)
        .map(|d| d.concrete_block_id)
}

/// Convert a 24-bit RGB hex dye color to the opaque signed ARGB integer used by MC 26.4.1 item tints.
pub const fn dye_bucket_tint_argb(rgb_hex: u32) -> i32 {
    (0xFF00_0000 | (rgb_hex & 0x00FF_FFFF)) as i32
}

/// Check if an item or block ID belongs to a dyeable vanilla family, returning its suffix.
pub fn strip_color_prefix(id: &str) -> Option<(&'static str, &str)> {
    let (ns, path) = id.split_once(':').unwrap_or(("minecraft", id));
    if ns != "minecraft" {
        return None;
    }
    // Check uncolored base variants first
    match path {
        "glass" => return Some(("_stained_glass", "")),
        "glass_pane" => return Some(("_stained_glass_pane", "")),
        "terracotta" => return Some(("_terracotta", "")),
        "candle" => return Some(("_candle", "")),
        "shulker_box" => return Some(("_shulker_box", "")),
        "bundle" => return Some(("_bundle", "")),
        _ => {}
    }
    // Sort match longest prefix first (light_blue / light_gray before blue / gray)
    for dye in VANILLA_DYES {
        if let Some(rest) = path.strip_prefix(dye.name)
            && COLORABLE_SUFFIXES.contains(&rest)
        {
            return Some((
                COLORABLE_SUFFIXES
                    .iter()
                    .copied()
                    .find(|s| *s == rest)
                    .unwrap(),
                dye.name,
            ));
        }
    }
    None
}

/// Compute the Bulk Coloring result for a vanilla colorable item/block.
pub fn process_coloring(dye_name_or_id: &str, item_id: &str) -> Option<String> {
    let dye = find_dye(dye_name_or_id)?;
    let (suffix, current_color) = strip_color_prefix(item_id)?;
    if current_color == dye.name {
        return None;
    }
    Some(format!("minecraft:{}{}", dye.name, suffix))
}

/// Dye fluid mixing: 1 dye item + 250 mB water -> 250 mB dye fluid.
pub fn dye_mixing_to_fluid(dye_item_id: &str, water_mb: u32) -> Option<(&'static str, u32)> {
    if water_mb < DYE_MIXING_WATER_MB {
        return None;
    }
    let dye = VANILLA_DYES.iter().find(|d| d.dye_item_id == dye_item_id)?;
    Some((dye.fluid_id, DYE_MIXING_OUTPUT_MB))
}

/// Heated dye fluid mixing: 250 mB dye fluid -> 1 dye item.
pub fn dye_mixing_to_item(fluid_id: &str, amount_mb: u32, heated: bool) -> Option<&'static str> {
    if !heated || amount_mb < DYE_MIXING_OUTPUT_MB {
        return None;
    }
    let dye = VANILLA_DYES.iter().find(|d| d.fluid_id == fluid_id)?;
    Some(dye.dye_item_id)
}

/// Whether contact coloring cooldown has expired.
pub fn can_contact_color(last_process_tick: Option<u64>, current_tick: u64) -> bool {
    match last_process_tick {
        None => true,
        Some(prev) => current_tick.saturating_sub(prev) >= CONTACT_COLORING_COOLDOWN_TICKS,
    }
}

/// Whether Dragon's Breath open-pipe / ending fan deals damage on this tick.
pub fn should_apply_dragon_breath_damage(tick_count: u64) -> bool {
    tick_count % DRAGON_BREATH_DAMAGE_INTERVAL_TICKS == 0
}

// ---------------------------------------------------------------------------
// Dragon's Breath Cauldron state machine
// ---------------------------------------------------------------------------

/// Result of a cauldron interaction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CauldronOutcome {
    /// New level inside `dragon_breath_cauldron` (`1..=4`).
    SetLevel(u8),
    /// Cauldron emptied back to `minecraft:cauldron`.
    Empty,
}

/// Content height fraction matching `DragonBreathCauldronBlock.getContentHeight`.
/// `(4.0 + level * 2.75) / 16.0`
pub fn cauldron_content_height_fraction(level: u8) -> f64 {
    let clamped = level.clamp(CAULDRON_MIN_LEVEL, CAULDRON_MAX_LEVEL);
    (CAULDRON_CONTENT_BASE_HEIGHT + f64::from(clamped) * CAULDRON_CONTENT_HEIGHT_PER_LEVEL) / 16.0
}

/// Millibuckets contained in a `dragon_breath_cauldron` at `level` (`0` = empty).
pub fn cauldron_mb_for_level(level: u8) -> u32 {
    u32::from(level.min(CAULDRON_MAX_LEVEL)) * CAULDRON_MB_PER_LEVEL
}

/// Whether a cauldron at `level` is full (4 / 1000 mB).
pub fn cauldron_is_full(level: u8) -> bool {
    level == CAULDRON_MAX_LEVEL
}

/// Fill an empty (`current_level == 0`) or partial cauldron with one Dragon's Breath bottle (+250 mB).
pub fn cauldron_fill_bottle(current_level: u8) -> Option<CauldronOutcome> {
    if current_level >= CAULDRON_MAX_LEVEL {
        return None;
    }
    Some(CauldronOutcome::SetLevel(current_level + 1))
}

/// Fill an empty cauldron with a Dragon's Breath bucket (+1000 mB -> level 4).
pub fn cauldron_fill_bucket(current_level: u8) -> Option<CauldronOutcome> {
    if current_level == 0 {
        Some(CauldronOutcome::SetLevel(CAULDRON_MAX_LEVEL))
    } else {
        None
    }
}

/// Drain one Dragon's Breath bottle (-250 mB) from a cauldron at `current_level`.
pub fn cauldron_drain_bottle(current_level: u8) -> Option<CauldronOutcome> {
    match current_level {
        0 => None,
        1 => Some(CauldronOutcome::Empty),
        lvl if lvl <= CAULDRON_MAX_LEVEL => Some(CauldronOutcome::SetLevel(lvl - 1)),
        _ => None,
    }
}

/// Drain a full cauldron (`level == 4`, 1000 mB) with an empty bucket.
pub fn cauldron_drain_bucket(current_level: u8) -> Option<CauldronOutcome> {
    if current_level == CAULDRON_MAX_LEVEL {
        Some(CauldronOutcome::Empty)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Fluid Hatch interaction rules
// ---------------------------------------------------------------------------

/// Fluid transfer priority matching `FluidHatchBlock.tooltip.behaviour1/2`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HatchAction {
    EmptyItemIntoTank,
    FillItemFromTank,
    None,
}

/// Plan Fluid Hatch transfer direction.
///
/// - Normal right-click: empty held item into tank first; if impossible, fill held item from tank.
/// - Sneak right-click: fill held item from tank first; if impossible, empty held item into tank.
pub fn plan_hatch_interaction(sneaking: bool, can_empty_item: bool, can_fill_item: bool) -> HatchAction {
    if sneaking {
        if can_fill_item {
            HatchAction::FillItemFromTank
        } else if can_empty_item {
            HatchAction::EmptyItemIntoTank
        } else {
            HatchAction::None
        }
    } else if can_empty_item {
        HatchAction::EmptyItemIntoTank
    } else if can_fill_item {
        HatchAction::FillItemFromTank
    } else {
        HatchAction::None
    }
}

/// Cardinal horizontal directions matching Minecraft blockstate facing values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HorizontalFacing {
    North,
    South,
    West,
    East,
}

impl HorizontalFacing {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "north" => Some(Self::North),
            "south" => Some(Self::South),
            "west" => Some(Self::West),
            "east" => Some(Self::East),
            _ => None,
        }
    }

    /// Block coordinate delta toward the tank behind a hatch facing `self`.
    pub fn behind_offset(self) -> [i32; 3] {
        match self {
            Self::North => [0, 0, -1],
            Self::South => [0, 0, 1],
            Self::West => [-1, 0, 0],
            Self::East => [1, 0, 0],
        }
    }

    /// Name of the opposite face (the side of the tank the hatch attaches to).
    pub fn opposite_name(self) -> &'static str {
        match self {
            Self::North => "south",
            Self::South => "north",
            Self::West => "east",
            Self::East => "west",
        }
    }
}

/// Position of the tank block behind a Fluid Hatch at `pos` with `facing`.
pub fn hatch_target_pos(pos: [i32; 3], facing: HorizontalFacing) -> [i32; 3] {
    let d = facing.behind_offset();
    [pos[0] + d[0], pos[1] + d[1], pos[2] + d[2]]
}

/// Compute the placement facing for a Fluid Hatch from the clicked face name.
///
/// Mirrors `FluidHatchBlock.getStateForPlacement`: vertical faces (`up`/`down`) refuse placement,
/// while horizontal faces orient the hatch opposite the clicked face (facing out from the tank).
pub fn hatch_placement_facing(clicked_face: &str) -> Option<HorizontalFacing> {
    match clicked_face {
        "north" => Some(HorizontalFacing::South),
        "south" => Some(HorizontalFacing::North),
        "west" => Some(HorizontalFacing::East),
        "east" => Some(HorizontalFacing::West),
        _ => None,
    }
}

/// Comparator analog output signal (0..=15) for a Fragile Fluid Tank matching Create's `ComparatorUtil.levelOfSmartFluidTank`.
pub fn comparator_signal_for_tank(amount_mb: u32, capacity_mb: u32) -> i32 {
    if amount_mb == 0 || capacity_mb == 0 {
        return 0;
    }
    let ratio = (amount_mb as f64 / capacity_mb as f64).clamp(0.0, 1.0);
    (1 + (ratio * 14.0).floor() as i32).clamp(1, 15)
}

// ---------------------------------------------------------------------------
// Fragile Fluid Tank state & break effect engine
// ---------------------------------------------------------------------------

/// Fluid tank break effect triggered when a Fragile Fluid Tank breaks.
#[derive(Clone, Debug, PartialEq)]
pub enum FragileBreakEffect {
    None,
    PlaceWater,
    PlaceLava,
    DragonBreathBurst { amplifier: u8 },
    Explosion { power: f32 },
}

/// Pure-Rust fluid tank state for Fragile Fluid Tank simulation & tests.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FragileTankState {
    pub fluid_id: Option<String>,
    pub amount_mb: u32,
    pub capacity_mb: u32,
}

impl FragileTankState {
    pub fn new(capacity_mb: u32) -> Self {
        Self {
            fluid_id: None,
            amount_mb: 0,
            capacity_mb,
        }
    }

    /// Fill up to `amount` mB of `fluid`. Returns the amount actually inserted.
    pub fn fill(&mut self, fluid: &str, amount: u32) -> u32 {
        if amount == 0 {
            return 0;
        }
        if let Some(existing) = &self.fluid_id
            && existing != fluid
        {
            return 0;
        }
        let room = self.capacity_mb.saturating_sub(self.amount_mb);
        let inserted = room.min(amount);
        if inserted > 0 {
            if self.fluid_id.is_none() {
                self.fluid_id = Some(fluid.to_owned());
            }
            self.amount_mb += inserted;
        }
        inserted
    }

    /// Drain up to `amount` mB. Returns `(fluid_id, drained_mb)`.
    pub fn drain(&mut self, amount: u32) -> Option<(String, u32)> {
        if amount == 0 || self.amount_mb == 0 {
            return None;
        }
        let fluid = self.fluid_id.clone()?;
        let drained = self.amount_mb.min(amount);
        self.amount_mb -= drained;
        if self.amount_mb == 0 {
            self.fluid_id = None;
        }
        Some((fluid, drained))
    }

    /// Compute the break effect when this tank shatters.
    pub fn break_effect(&self) -> FragileBreakEffect {
        let Some(fluid) = self.fluid_id.as_deref() else {
            return FragileBreakEffect::None;
        };
        classify_fragile_break_effect(fluid, self.amount_mb)
    }
}

/// Explosive fluid path fragments matching `data/create_dragons_plus/tags/fluid/fragile_fluid_tank/explosive.json`.
pub const EXPLOSIVE_FLUID_KEYWORDS: &[&str] = &[
    "oil",
    "diesel",
    "biodiesel",
    "creosote",
    "ethanol",
    "gasoline",
    "fuel",
    "lubricant",
];

/// Amplification level from `amount_mb / fragileFluidTankEffectAmplifiedUnit` (default 250 mB).
pub fn fragile_effect_amplifier(amount_mb: u32, unit_mb: u32) -> u8 {
    if unit_mb == 0 || amount_mb == 0 {
        return 0;
    }
    ((amount_mb / unit_mb).saturating_sub(1)).min(u8::MAX as u32) as u8
}

/// Classify whether a fluid id belongs to the fragile tank explosive tag.
pub fn is_explosive_fluid(fluid_id: &str) -> bool {
    let path = fluid_id.split_once(':').map_or(fluid_id, |(_, p)| p);
    EXPLOSIVE_FLUID_KEYWORDS.iter().any(|kw| path.contains(kw))
}

/// Classify break effect for a fluid & volume in a Fragile Fluid Tank.
pub fn classify_fragile_break_effect(fluid_id: &str, amount_mb: u32) -> FragileBreakEffect {
    if amount_mb == 0 {
        return FragileBreakEffect::None;
    }
    if fluid_id == "minecraft:water" || fluid_id == "minecraft:flowing_water" {
        return FragileBreakEffect::PlaceWater;
    }
    if fluid_id == "minecraft:lava" || fluid_id == "minecraft:flowing_lava" {
        return FragileBreakEffect::PlaceLava;
    }
    if fluid_id == FLUID_DRAGON_BREATH || fluid_id == FLUID_DRAGON_BREATH_FLOWING {
        return FragileBreakEffect::DragonBreathBurst {
            amplifier: fragile_effect_amplifier(amount_mb, FRAGILE_TANK_AMPLIFIED_UNIT_MB),
        };
    }
    if is_explosive_fluid(fluid_id) {
        let fullness = (amount_mb as f32 / FRAGILE_TANK_CAPACITY_MB as f32).clamp(0.0, 1.0);
        let power = FRAGILE_TANK_EXPLOSION_MIN_POWER
            + fullness * (FRAGILE_TANK_EXPLOSION_MAX_POWER - FRAGILE_TANK_EXPLOSION_MIN_POWER);
        return FragileBreakEffect::Explosion { power };
    }
    FragileBreakEffect::None
}

// ---------------------------------------------------------------------------
// Bulk Fan Processing (Freezing, Ending, Coloring)
// ---------------------------------------------------------------------------

/// Fan processing types introduced by Create: Dragons Plus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FanProcessingKind {
    Freezing,
    Coloring,
    Ending,
}

impl FanProcessingKind {
    pub const fn priority(self) -> i32 {
        match self {
            Self::Freezing => FAN_PRIORITY_FREEZING,
            Self::Coloring => FAN_PRIORITY_COLORING,
            Self::Ending => FAN_PRIORITY_ENDING,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Freezing => "freezing",
            Self::Coloring => "coloring",
            Self::Ending => "ending",
        }
    }
}

/// Blocks matching `data/create_dragons_plus/tags/block/passive_block_freezers.json`.
pub const PASSIVE_FREEZER_BLOCKS: &[&str] = &[
    "minecraft:snow_block",
    "minecraft:powder_snow",
    "minecraft:frosted_ice",
    "minecraft:ice",
    "minecraft:packed_ice",
    "minecraft:blue_ice",
];

/// Fluids matching `data/create_dragons_plus/tags/fluid/fan_processing_catalysts/ending.json`.
pub const ENDING_CATALYST_FLUIDS: &[&str] = &[FLUID_DRAGON_BREATH, FLUID_DRAGON_BREATH_FLOWING];

/// Exact `create_dragons_plus:freezing` recipes from `data/create_dragons_plus/recipe/freezing/`.
pub const FREEZING_RECIPES: &[(&str, &str)] = &[
    ("minecraft:ice", "minecraft:packed_ice"),
    ("minecraft:packed_ice", "minecraft:blue_ice"),
    ("minecraft:blaze_rod", "minecraft:breeze_rod"),
    ("minecraft:magma_cream", "minecraft:slime_ball"),
];

/// Exact `create_dragons_plus:ending` recipes from `data/create_dragons_plus/recipe/ending/`.
pub const ENDING_RECIPES: &[(&str, &str)] = &[
    ("minecraft:cobblestone", "minecraft:end_stone"),
    ("minecraft:stone_bricks", "minecraft:end_stone_bricks"),
    ("minecraft:stone_brick_slab", "minecraft:end_stone_brick_slab"),
    ("minecraft:stone_brick_stairs", "minecraft:end_stone_brick_stairs"),
    ("minecraft:stone_brick_wall", "minecraft:end_stone_brick_wall"),
    ("minecraft:apple", "minecraft:chorus_fruit"),
    ("minecraft:leather", "minecraft:phantom_membrane"),
];

/// Whether `block_id` acts as a Bulk Freezing catalyst.
pub fn is_freezing_catalyst_block(block_id: &str) -> bool {
    PASSIVE_FREEZER_BLOCKS.contains(&block_id)
}

/// Whether `fluid_id` acts as a Bulk Ending catalyst.
pub fn is_ending_catalyst_fluid(fluid_id: &str) -> bool {
    ENDING_CATALYST_FLUIDS.contains(&fluid_id)
}

/// Apply Bulk Freezing to an item ID.
pub fn process_freezing(item_id: &str) -> Option<&'static str> {
    FREEZING_RECIPES
        .iter()
        .find(|(input, _)| *input == item_id)
        .map(|(_, output)| *output)
}

/// Apply Bulk Ending to an item ID.
pub fn process_ending(item_id: &str) -> Option<&'static str> {
    ENDING_RECIPES
        .iter()
        .find(|(input, _)| *input == item_id)
        .map(|(_, output)| *output)
}

/// Normalize a possibly bare item ID (`"blaze_rod"` -> `"minecraft:blaze_rod"`).
pub fn normalize_item_id(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.contains(':') {
        trimmed.to_owned()
    } else {
        format!("minecraft:{trimmed}")
    }
}

// ---------------------------------------------------------------------------
// Command parser & formatter for `/cdp`
// ---------------------------------------------------------------------------

/// Parsed `/cdp` command variants.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CdpCommand {
    Info,
    Config,
    Dyes,
    Recipes { filter: Option<String> },
    Process { kind: String, item: String },
    Color { dye: String, item: String },
    Help,
}

/// Parse a command line (`"cdp info"`, `"/cdp dyes"`, etc.). Returns `None` if not a CDP command.
pub fn parse_cdp_command(input: &str) -> Option<CdpCommand> {
    let trimmed = input.trim().trim_start_matches('/');
    let mut parts = trimmed.split_whitespace();
    let root = parts.next()?;
    if root != "cdp" && root != MOD_ID {
        return None;
    }
    let cmd = match parts.next() {
        None | Some("info") => CdpCommand::Info,
        Some("config") => CdpCommand::Config,
        Some("dyes") => CdpCommand::Dyes,
        Some("recipes") => CdpCommand::Recipes {
            filter: parts.next().map(str::to_owned),
        },
        Some("process") => match (parts.next(), parts.next()) {
            (Some(kind), Some(item)) => CdpCommand::Process {
                kind: kind.to_ascii_lowercase(),
                item: normalize_item_id(item),
            },
            _ => CdpCommand::Help,
        },
        Some("color") => match (parts.next(), parts.next()) {
            (Some(dye), Some(item)) => CdpCommand::Color {
                dye: dye.to_ascii_lowercase(),
                item: normalize_item_id(item),
            },
            _ => CdpCommand::Help,
        },
        Some(_) => CdpCommand::Help,
    };
    Some(cmd)
}

/// Format a human-readable response for a parsed `/cdp` command.
pub fn format_cdp_command(cmd: &CdpCommand, cfg: &CdpConfig) -> String {
    match cmd {
        CdpCommand::Info => format!(
            "Create: Dragons Plus v{UPSTREAM_VERSION} (Horizon port) | blocks={} items={} world_fluids={} (dragon_breath + {} dyes) | fan priorities: freezing={} coloring={} ending={}",
            CORE_BLOCKS.len(),
            CORE_ITEMS.len(),
            1 + VANILLA_DYES.len(),
            VANILLA_DYES.len(),
            FAN_PRIORITY_FREEZING,
            FAN_PRIORITY_COLORING,
            FAN_PRIORITY_ENDING
        ),
        CdpCommand::Config => format!(
            "CDP config: bulk_freezing={} bulk_coloring={} bulk_ending={} bulk_sanding={} lava_concrete={} tank_capacity={}mB amplified_unit={}mB mob_jar={}mB/s",
            cfg.enable_bulk_freezing,
            cfg.enable_bulk_coloring,
            cfg.enable_bulk_ending,
            cfg.enable_bulk_sanding,
            cfg.dye_fluids_lava_concrete,
            cfg.fragile_tank_capacity_mb,
            cfg.fragile_tank_amplified_unit_mb,
            cfg.mob_jar_generation_mb_per_sec
        ),
        CdpCommand::Dyes => {
            let list: Vec<String> = VANILLA_DYES
                .iter()
                .map(|d| format!("{}=#{:06X}", d.name, d.rgb_hex))
                .collect();
            format!("CDP dye fluids ({}): {}", VANILLA_DYES.len(), list.join(", "))
        }
        CdpCommand::Recipes { filter } => match filter.as_deref() {
            Some("freezing") => {
                let items: Vec<String> = FREEZING_RECIPES
                    .iter()
                    .map(|(i, o)| format!("{i} -> {o}"))
                    .collect();
                format!(
                    "Bulk Freezing (prio {FAN_PRIORITY_FREEZING}): {}",
                    items.join("; ")
                )
            }
            Some("ending") => {
                let items: Vec<String> = ENDING_RECIPES
                    .iter()
                    .map(|(i, o)| format!("{i} -> {o}"))
                    .collect();
                format!(
                    "Bulk Ending (prio {FAN_PRIORITY_ENDING}): {}",
                    items.join("; ")
                )
            }
            Some("coloring") => format!(
                "Bulk Coloring (prio {FAN_PRIORITY_COLORING}): {} dyes x {} families; mixing: 1 dye + {DYE_MIXING_WATER_MB}mB water -> {DYE_MIXING_OUTPUT_MB}mB dye fluid",
                VANILLA_DYES.len(),
                COLORABLE_SUFFIXES.len()
            ),
            _ => format!(
                "CDP recipes: freezing={} ending={} coloring=16 dyes x {} families",
                FREEZING_RECIPES.len(),
                ENDING_RECIPES.len(),
                COLORABLE_SUFFIXES.len()
            ),
        },
        CdpCommand::Process { kind, item } => match kind.as_str() {
            "freezing" => match process_freezing(item) {
                Some(out) => format!("freezing: {item} -> {out}"),
                None => format!("freezing: no recipe for {item}"),
            },
            "ending" => match process_ending(item) {
                Some(out) => format!("ending: {item} -> {out}"),
                None => format!("ending: no recipe for {item}"),
            },
            other => format!("unknown process type '{other}' (use freezing or ending)"),
        },
        CdpCommand::Color { dye, item } => match process_coloring(dye, item) {
            Some(out) => format!("coloring({dye}): {item} -> {out}"),
            None => format!("coloring({dye}): no conversion for {item}"),
        },
        CdpCommand::Help => {
            "Usage: /cdp <info|config|dyes|recipes [freezing|ending|coloring]|process <freezing|ending> <item>|color <dye> <item>>".to_owned()
        }
    }
}
