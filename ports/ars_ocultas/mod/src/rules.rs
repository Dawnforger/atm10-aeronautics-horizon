//! Pure domain rules for Ars Ocultas (`ars_ocultas`).
//!
//! Zero Horizon types — unit-tested directly in `tests/logic`.
//! Every constant and decision matches the decompiled upstream NeoForge 1.21.1-2.6.2 behavior:
//! - Sacrificial Altar (`ars_ocultas:altar`): 27 single-stack slots, ticks every 300 ticks,
//!   5000 Source cost, searches `withinManhattan(pos + (0, 3, 0), 10, 6, 10)` for containment
//!   jars with valid sacrifice entities, and fulfills item-use rituals without consuming items.
//! - Spirit Containment Jar (`SpiritJarBehaviour`): foliot/djinni/afrit/marid, picks up items
//!   every 40 ticks inside `AABB(pos).inflate(3.0)` (7x7x7 cube), auto-pushes outputs for
//!   cleaner/crusher/smelter/crystallizer/trader jobs, supports whitelist/blacklist filter toggle.
//! - Soul Gem ↔ Containment Jar (`EventHandler.playerRightClick`): respects server config toggles
//!   (`pickup` and `place`, both default `true`), jar/gem deny lists, and shatters fragile soul gems.

/// Mod identifier and primary Horizon namespace.
pub const MOD_ID: &str = "ars_ocultas";

/// Sacrificial Altar block and item identifier.
pub const ALTAR_BLOCK: &str = "ars_ocultas:altar";

/// Sacrificial Altar block entity type identifier.
pub const ALTAR_BLOCK_ENTITY: &str = "ars_ocultas:altar";

/// Sacrificial Altar menu type identifier.
pub const ALTAR_MENU: &str = "ars_ocultas:altar";

/// Custom payload channel for toggling a jarred spirit's filter mode.
pub const FILTER_CHANNEL: &str = "ars_ocultas:spirit_set_filter";

/// Cross-mod reference IDs used when Ars Nouveau / Occultism are present.
pub const GOLDEN_SACRIFICIAL_BOWL: &str = "occultism:golden_sacrificial_bowl";
pub const SOURCE_JAR_BLOCK: &str = "ars_nouveau:source_jar";
pub const MOB_JAR_BLOCK: &str = "ars_nouveau:mob_jar";
pub const SOUL_GEM_ITEM: &str = "occultism:soul_gem";
pub const TRINITY_GEM_ITEM: &str = "occultism:trinity_gem";
pub const FRAGILE_SOUL_GEM_ITEM: &str = "occultism:fragile_soul_gem";

/// Entity-type tags consulted during Soul Gem ↔ Containment Jar transfer.
/// Includes both upstream 1.21.1 NeoForge names and Occultism's Horizon port names.
pub const TAG_JAR_RELEASE_BLACKLIST: &str = "ars_nouveau:jar_release_blacklist";
pub const TAG_JAR_BLACKLIST: &str = "ars_nouveau:jar_blacklist";
pub const TAG_JAR_WHITELIST: &str = "ars_nouveau:jar_whitelist";
pub const TAG_SOUL_GEM_DENY_LIST: &str = "occultism:soul_gem_deny_list";
pub const TAG_SOUL_GEM_DENY_LIST_HORIZON: &str = "occultism:deny_list_soul_gem";
pub const TAG_TRINITY_GEM_DENY_LIST: &str = "occultism:trinity_gem_deny_list";
pub const TAG_TRINITY_GEM_DENY_LIST_HORIZON: &str = "occultism:deny_list_trinity_gem";

/// Upstream `AltarBlockEntity.COST`.
pub const ALTAR_SOURCE_COST: i32 = 5000;

/// Upstream `AltarBlockEntity.CONTAINER_SIZE` (3x9 chest-like grid).
pub const ALTAR_CONTAINER_SIZE: usize = 27;

/// Upstream `AltarBlockEntity.SLOT_SIZE` (`getMaxStackSize() == 1`).
pub const ALTAR_MAX_STACK_SIZE: i32 = 1;

/// Upstream `AltarBlockEntity.tick` cadence (`gameTime % 300 == 0`, 15 seconds).
pub const ALTAR_TICK_INTERVAL: u64 = 300;

/// Vertical offset of the altar's sacrifice jar search box center (`pos.above(3)`).
pub const ALTAR_SEARCH_ABOVE_Y: i32 = 3;

/// Half-extents of the altar's sacrifice jar search box (`withinManhattan(center, 10, 6, 10)`).
pub const ALTAR_SEARCH_RANGE: [i32; 3] = [10, 6, 10];

/// Radius used for `SourceUtil.hasSourceNearby` / `takeSourceMultipleWithParticles`.
pub const ALTAR_SOURCE_RADIUS: i32 = 10;

/// Number of `ContainerData` integer slots synced by the Sacrificial Altar menu.
pub const ALTAR_DATA_SLOTS: usize = 2;

/// Upstream `SpiritJarBehaviour.tick` item-pickup cadence (`gameTime % 40 == 0`, 2 seconds).
pub const SPIRIT_JAR_TICK_INTERVAL: u64 = 40;

/// Upstream `AABB(pos).inflate(3.0)` radius (produces a 7x7x7 cube centered on the jar).
pub const SPIRIT_JAR_PICKUP_INFLATE: i32 = 3;

/// Translation key prefix used by upstream spirit job tooltips.
pub const SPIRIT_TOOLTIP_KEY_BASE: &str = "gui.occultism.spirit";

/// Fragile soul gem shatter sound pitch parameters (`1.0 + 0.5 * rand`).
pub const FRAGILE_SHATTER_PITCH_BASE: f32 = 1.0;
pub const FRAGILE_SHATTER_PITCH_JITTER: f32 = 0.5;

/// The four Occultism spirit entity IDs registered with `SpiritJarBehaviour`.
pub const SUPPORTED_SPIRITS: [&str; 4] = [
    "occultism:foliot",
    "occultism:djinni",
    "occultism:afrit",
    "occultism:marid",
];

/// Server configuration mirroring `com.mystchonky.arsocultas.Config.Server`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ServerConfig {
    /// `containment_jar.soul_gem.pickup` (default `true`).
    pub containment_jar_soul_gem_pickup: bool,
    /// `containment_jar.soul_gem.place` (default `true`).
    pub containment_jar_soul_gem_place: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            containment_jar_soul_gem_pickup: true,
            containment_jar_soul_gem_place: true,
        }
    }
}

/// Validates a Horizon namespaced or path identifier.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

// ---------------------------------------------------------------------------
// Sacrificial Altar rules
// ---------------------------------------------------------------------------

/// Status codes exported in `data[0]` of the Sacrificial Altar menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum AltarStatus {
    /// No Golden Sacrificial Bowl directly above the altar.
    NoBowl = 0,
    /// Golden Sacrificial Bowl present above, but no active ritual.
    BowlIdle = 1,
    /// Active ritual needs a sacrifice/item-use and is waiting for a match or 5000 Source.
    WaitingSourceOrMatch = 2,
    /// Active ritual has both sacrifice and item-use requirements fulfilled.
    Fulfilled = 3,
}

/// Action chosen by the Sacrificial Altar on a tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AltarAction {
    /// Do nothing this tick.
    Idle,
    /// Drain `source_cost` Source and fulfill the ritual's sacrifice using the jar at `jar_pos`.
    FulfillSacrifice { jar_pos: [i32; 3], source_cost: i32 },
    /// Drain `source_cost` Source and fulfill the ritual's item-use using altar slot `slot`
    /// (without consuming the item, matching upstream `notifyItemUse(null)`).
    FulfillItemUse { slot: usize, source_cost: i32 },
}

/// Returns whether the Sacrificial Altar should run its scan on `game_time`.
pub fn altar_should_tick(game_time: u64) -> bool {
    game_time.is_multiple_of(ALTAR_TICK_INTERVAL)
}

/// Center block of the altar's sacrifice jar search box (`pos.above(3)`).
pub fn altar_search_center(altar_pos: [i32; 3]) -> [i32; 3] {
    [
        altar_pos[0],
        altar_pos[1].saturating_add(ALTAR_SEARCH_ABOVE_Y),
        altar_pos[2],
    ]
}

/// Returns the block position directly above the altar where the Golden Sacrificial Bowl sits.
pub fn altar_bowl_pos(altar_pos: [i32; 3]) -> [i32; 3] {
    [altar_pos[0], altar_pos[1].saturating_add(1), altar_pos[2]]
}

/// Checks whether `candidate` falls inside `BlockPos.withinManhattan(pos.above(3), 10, 6, 10)`.
///
/// In Minecraft's `BlockPos.withinManhattan(center, xRange, yRange, zRange)`, bounds are
/// per-axis `|dx| <= xRange && |dy| <= yRange && |dz| <= zRange` iterated by Manhattan distance.
pub fn in_altar_search_box(altar_pos: [i32; 3], candidate: [i32; 3]) -> bool {
    let center = altar_search_center(altar_pos);
    let dx = candidate[0].saturating_sub(center[0]).saturating_abs();
    let dy = candidate[1].saturating_sub(center[1]).saturating_abs();
    let dz = candidate[2].saturating_sub(center[2]).saturating_abs();
    dx <= ALTAR_SEARCH_RANGE[0] && dy <= ALTAR_SEARCH_RANGE[1] && dz <= ALTAR_SEARCH_RANGE[2]
}

/// Computes the Manhattan distance from the altar search center to `candidate`.
pub fn altar_search_distance(altar_pos: [i32; 3], candidate: [i32; 3]) -> i64 {
    let center = altar_search_center(altar_pos);
    (i64::from(candidate[0]) - i64::from(center[0])).abs()
        + (i64::from(candidate[1]) - i64::from(center[1])).abs()
        + (i64::from(candidate[2]) - i64::from(center[2])).abs()
}

/// Checks whether a candidate block is within the Source jar drain radius (`10` blocks).
pub fn in_source_radius(altar_pos: [i32; 3], source_pos: [i32; 3]) -> bool {
    let dx = i64::from(source_pos[0]) - i64::from(altar_pos[0]);
    let dy = i64::from(source_pos[1]) - i64::from(altar_pos[1]);
    let dz = i64::from(source_pos[2]) - i64::from(altar_pos[2]);
    let r = i64::from(ALTAR_SOURCE_RADIUS);
    dx.abs() <= r && dy.abs() <= r && dz.abs() <= r
}

/// Decides what the Sacrificial Altar should perform on this server tick.
pub fn decide_altar_action(
    game_time: u64,
    has_active_ritual: bool,
    sacrifice_fulfilled: bool,
    item_use_fulfilled: bool,
    matching_jar_pos: Option<[i32; 3]>,
    matching_slot: Option<usize>,
    available_source: i32,
) -> AltarAction {
    if !altar_should_tick(game_time) || !has_active_ritual {
        return AltarAction::Idle;
    }

    if !sacrifice_fulfilled {
        if let Some(jar_pos) = matching_jar_pos
            && available_source >= ALTAR_SOURCE_COST
        {
            return AltarAction::FulfillSacrifice {
                jar_pos,
                source_cost: ALTAR_SOURCE_COST,
            };
        }
        return AltarAction::Idle;
    }

    if !item_use_fulfilled {
        if let Some(slot) = matching_slot
            && slot < ALTAR_CONTAINER_SIZE
            && available_source >= ALTAR_SOURCE_COST
        {
            return AltarAction::FulfillItemUse {
                slot,
                source_cost: ALTAR_SOURCE_COST,
            };
        }
        return AltarAction::Idle;
    }

    AltarAction::Idle
}

/// Computes the two `ContainerData` integers synced to clients for the Sacrificial Altar menu.
pub fn altar_status_data(
    has_bowl_above: bool,
    has_active_ritual: bool,
    sacrifice_fulfilled: bool,
    item_use_fulfilled: bool,
    nearby_source: i32,
) -> [i32; ALTAR_DATA_SLOTS] {
    let status = if !has_bowl_above {
        AltarStatus::NoBowl
    } else if !has_active_ritual {
        AltarStatus::BowlIdle
    } else if sacrifice_fulfilled && item_use_fulfilled {
        AltarStatus::Fulfilled
    } else {
        AltarStatus::WaitingSourceOrMatch
    };
    [status as i32, nearby_source.max(0)]
}

/// Validates slot bounds and stack limit for the Sacrificial Altar menu (`max_stack == 1`).
pub fn altar_slot_rule(slot: usize) -> (bool, i32) {
    if slot < ALTAR_CONTAINER_SIZE {
        (true, ALTAR_MAX_STACK_SIZE)
    } else {
        (false, 0)
    }
}

/// Finds the first matching altar slot ID from a slice of optional item IDs.
pub fn find_matching_altar_slot(slots: &[Option<&str>], required_item: &str) -> Option<usize> {
    slots
        .iter()
        .take(ALTAR_CONTAINER_SIZE)
        .position(|entry| entry.is_some_and(|id| id == required_item))
}

/// Attempts to insert one copy of `item_id` into the first empty slot (respecting `SLOT_SIZE = 1`).
pub fn insert_single_item(
    slots: &mut [Option<String>; ALTAR_CONTAINER_SIZE],
    item_id: &str,
) -> Option<usize> {
    let idx = slots.iter().position(Option::is_none)?;
    slots[idx] = Some(item_id.to_owned());
    Some(idx)
}

/// Counts occupied slots in an altar inventory slice.
pub fn count_occupied_slots<T>(slots: &[Option<T>]) -> usize {
    slots
        .iter()
        .take(ALTAR_CONTAINER_SIZE)
        .filter(|s| s.is_some())
        .count()
}

// ---------------------------------------------------------------------------
// Spirit Containment Jar rules
// ---------------------------------------------------------------------------

/// Occultism spirit job kinds integrated with Ars Nouveau Containment Jars.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpiritJobKind {
    Crusher,
    Smelter,
    Crystallizer,
    Trader,
    Cleaner,
    Other,
}

impl SpiritJobKind {
    /// Parses a spirit job identifier (e.g. `occultism:crush_tier1`, `occultism:clean`).
    pub fn from_job_id(job_id: &str) -> Self {
        let lower = job_id.to_ascii_lowercase();
        if lower.contains("crush") {
            Self::Crusher
        } else if lower.contains("smelt") {
            Self::Smelter
        } else if lower.contains("crystal") {
            Self::Crystallizer
        } else if lower.contains("trade") {
            Self::Trader
        } else if lower.contains("clean") || lower.contains("janitor") {
            Self::Cleaner
        } else {
            Self::Other
        }
    }

    /// Whether Ars Ocultas attempts `tryItemNearbyTransfer` to adjacent inventories for this job.
    pub fn pushes_to_adjacent(self) -> bool {
        !matches!(self, Self::Other)
    }
}

/// Returns whether an entity ID is one of the four Occultism spirits with `SpiritJarBehaviour`.
pub fn is_supported_spirit(entity_id: &str) -> bool {
    SUPPORTED_SPIRITS.contains(&entity_id)
}

/// Returns whether a jarred spirit should scan for nearby dropped items on `game_time`.
pub fn spirit_jar_should_pickup(game_time: u64) -> bool {
    game_time.is_multiple_of(SPIRIT_JAR_TICK_INTERVAL)
}

/// Checks whether a dropped item entity position lies inside `AABB(jar_pos).inflate(3.0)`.
///
/// `AABB(BlockPos(x, y, z))` spans `[x, x + 1] × [y, y + 1] × [z, z + 1]`.
/// Inflating by `3.0` yields `[x - 3, x + 4] × [y - 3, y + 4] × [z - 3, z + 4]`.
pub fn in_spirit_jar_pickup_box(jar_pos: [i32; 3], item_pos: [f64; 3]) -> bool {
    let inflate = f64::from(SPIRIT_JAR_PICKUP_INFLATE);
    (0..3).all(|axis| {
        let min = f64::from(jar_pos[axis]) - inflate;
        let max = f64::from(jar_pos[axis]) + 1.0 + inflate;
        item_pos[axis] >= min && item_pos[axis] <= max
    })
}

/// Evaluates whether a jarred spirit accepts `item_id` given its job filter list and mode.
pub fn spirit_filter_accepts(
    item_id: &str,
    filter_items: &[String],
    is_blacklist: bool,
    job_accepts: bool,
) -> bool {
    if !job_accepts {
        return false;
    }
    if filter_items.is_empty() {
        return true;
    }
    let listed = filter_items.iter().any(|f| f == item_id);
    if is_blacklist { !listed } else { listed }
}

/// Formats a spirit job ID into the Occultism translation key used in jar tooltips.
///
/// Upstream replaces `:` with `.` and returns `gui.occultism.spirit.job.<dotted>`.
pub fn format_spirit_job_translation_key(job_id: &str) -> Option<String> {
    let trimmed = job_id.trim();
    if trimmed.is_empty() {
        return None;
    }
    let dotted = trimmed.replace(':', ".");
    Some(format!("{SPIRIT_TOOLTIP_KEY_BASE}.job.{dotted}"))
}

/// Wire payload matching `com.mystchonky.arsocultas.content.spirit_jar.MessageSpiritSetFilter`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpiritFilterPacket {
    pub is_blacklist_filter: bool,
    pub block_pos: [i32; 3],
}

impl SpiritFilterPacket {
    /// Fixed byte length: 1 byte bool + 3 × 4 bytes big-endian i32.
    pub const WIRE_LEN: usize = 13;

    /// Encodes the packet as 13 bytes.
    pub fn encode(self) -> [u8; Self::WIRE_LEN] {
        let mut out = [0u8; Self::WIRE_LEN];
        out[0] = u8::from(self.is_blacklist_filter);
        out[1..5].copy_from_slice(&self.block_pos[0].to_be_bytes());
        out[5..9].copy_from_slice(&self.block_pos[1].to_be_bytes());
        out[9..13].copy_from_slice(&self.block_pos[2].to_be_bytes());
        out
    }

    /// Decodes a packet strictly, rejecting truncated, trailing, or invalid boolean bytes.
    pub fn decode(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() != Self::WIRE_LEN {
            return Err("invalid spirit_set_filter length");
        }
        let is_blacklist_filter = match bytes[0] {
            0 => false,
            1 => true,
            _ => return Err("invalid boolean byte in spirit_set_filter"),
        };
        let x = i32::from_be_bytes([bytes[1], bytes[2], bytes[3], bytes[4]]);
        let y = i32::from_be_bytes([bytes[5], bytes[6], bytes[7], bytes[8]]);
        let z = i32::from_be_bytes([bytes[9], bytes[10], bytes[11], bytes[12]]);
        Ok(Self {
            is_blacklist_filter,
            block_pos: [x, y, z],
        })
    }
}

// ---------------------------------------------------------------------------
// Soul Gem ↔ Containment Jar interaction rules
// ---------------------------------------------------------------------------

/// Occultism soul gem variants handled by `EventHandler.playerRightClick`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoulGemKind {
    Standard,
    Trinity,
    Fragile,
}

impl SoulGemKind {
    /// Classifies an item ID into a soul gem variant, if any.
    pub fn from_item_id(item_id: &str) -> Option<Self> {
        match item_id {
            SOUL_GEM_ITEM => Some(Self::Standard),
            TRINITY_GEM_ITEM => Some(Self::Trinity),
            FRAGILE_SOUL_GEM_ITEM => Some(Self::Fragile),
            _ => None,
        }
    }

    /// Returns the canonical item ID for this variant.
    pub fn item_id(self) -> &'static str {
        match self {
            Self::Standard => SOUL_GEM_ITEM,
            Self::Trinity => TRINITY_GEM_ITEM,
            Self::Fragile => FRAGILE_SOUL_GEM_ITEM,
        }
    }
}

/// Entity tag checks consulted during Soul Gem ↔ Containment Jar transfer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EntityTagFlags {
    pub jar_release_blacklist: bool,
    pub jar_blacklist: bool,
    pub jar_whitelist: bool,
    pub soul_gem_deny_list: bool,
    pub trinity_gem_deny_list: bool,
}

/// Reason a Soul Gem ↔ Containment Jar interaction was denied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoulGemDenyReason {
    DisabledByConfig,
    JarBlacklist,
    SoulGemDenyList,
    TrinityGemDenyList,
}

/// Outcome of right-clicking an `ars_nouveau:mob_jar` with an Occultism soul gem.
#[derive(Clone, Debug, PartialEq)]
pub enum SoulGemAction {
    /// Ignore (both empty, both filled, or disabled placement config).
    Ignore,
    /// Denied with cancellation and chat feedback.
    Denied(SoulGemDenyReason),
    /// Move the mob out of the jar into the empty soul gem.
    PickupToGem { entity_id: String },
    /// Move the mob out of the filled soul gem into the empty jar.
    PlaceIntoJar {
        entity_id: String,
        shatter_gem: bool,
        pitch_base: f32,
        pitch_jitter: f32,
    },
}

/// Computes the exact transfer decision matching `EventHandler.playerRightClick`.
///
/// Note: upstream forgot a `return;` after cancelling `jar_blacklist` on placement; this
/// clean-room port properly denies blacklisted entities in both directions.
pub fn decide_soul_gem_jar_interaction(
    config: ServerConfig,
    gem_kind: SoulGemKind,
    gem_entity_id: Option<&str>,
    jar_entity_id: Option<&str>,
    tags: EntityTagFlags,
) -> SoulGemAction {
    match (gem_entity_id, jar_entity_id) {
        // Empty soul gem + filled jar -> pick up into gem
        (None, Some(entity_id)) => {
            if !config.containment_jar_soul_gem_pickup {
                return SoulGemAction::Denied(SoulGemDenyReason::DisabledByConfig);
            }
            if tags.jar_release_blacklist || (!tags.jar_whitelist && tags.jar_blacklist) {
                return SoulGemAction::Denied(SoulGemDenyReason::JarBlacklist);
            }
            if tags.soul_gem_deny_list && gem_kind == SoulGemKind::Standard {
                return SoulGemAction::Denied(SoulGemDenyReason::SoulGemDenyList);
            }
            if tags.trinity_gem_deny_list && gem_kind == SoulGemKind::Trinity {
                return SoulGemAction::Denied(SoulGemDenyReason::TrinityGemDenyList);
            }
            SoulGemAction::PickupToGem {
                entity_id: entity_id.to_owned(),
            }
        }
        // Filled soul gem + empty jar -> place into jar
        (Some(entity_id), None) => {
            if !config.containment_jar_soul_gem_place {
                return SoulGemAction::Ignore;
            }
            if !tags.jar_whitelist && tags.jar_blacklist {
                return SoulGemAction::Denied(SoulGemDenyReason::JarBlacklist);
            }
            if tags.soul_gem_deny_list && gem_kind == SoulGemKind::Standard {
                return SoulGemAction::Denied(SoulGemDenyReason::SoulGemDenyList);
            }
            if tags.trinity_gem_deny_list && gem_kind == SoulGemKind::Trinity {
                return SoulGemAction::Denied(SoulGemDenyReason::TrinityGemDenyList);
            }
            SoulGemAction::PlaceIntoJar {
                entity_id: entity_id.to_owned(),
                shatter_gem: gem_kind == SoulGemKind::Fragile,
                pitch_base: FRAGILE_SHATTER_PITCH_BASE,
                pitch_jitter: FRAGILE_SHATTER_PITCH_JITTER,
            }
        }
        _ => SoulGemAction::Ignore,
    }
}

/// Computes the glass-break pitch when a Fragile Soul Gem shatters (`rand` in `[0.0, 1.0]`).
pub fn fragile_shatter_pitch(rand01: f32) -> f32 {
    FRAGILE_SHATTER_PITCH_BASE + FRAGILE_SHATTER_PITCH_JITTER * rand01.clamp(0.0, 1.0)
}

// ---------------------------------------------------------------------------
// Upstream recipe catalog (cross-mod recipes from Ars Ocultas 2.6.2)
// ---------------------------------------------------------------------------

/// Metadata summary of a cross-mod bridge recipe shipped by Ars Ocultas 2.6.2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecipeEntry {
    pub id: &'static str,
    pub recipe_type: &'static str,
    pub input_or_reagent: &'static str,
    pub output_id: &'static str,
    pub source_cost: u32,
    pub duration_ticks: u32,
    pub extra_ingredients: usize,
}

/// All five bridge recipes from `ars_ocultas-1.21.1-2.6.2.jar`.
pub const UPSTREAM_RECIPES: [RecipeEntry; 5] = [
    RecipeEntry {
        id: "ars_ocultas:altar",
        recipe_type: "ars_nouveau:enchanting_apparatus",
        input_or_reagent: "occultism:golden_sacrificial_bowl",
        output_id: "ars_ocultas:altar",
        source_cost: 5000,
        duration_ticks: 0,
        extra_ingredients: 8,
    },
    RecipeEntry {
        id: "ars_ocultas:spirit_attuned_gem",
        recipe_type: "ars_nouveau:enchanting_apparatus",
        input_or_reagent: "ars_nouveau:source_gem",
        output_id: "occultism:spirit_attuned_gem",
        source_cost: 500,
        duration_ticks: 0,
        extra_ingredients: 3,
    },
    RecipeEntry {
        id: "ars_ocultas:gold_transmute",
        recipe_type: "ars_nouveau:imbuement",
        input_or_reagent: "occultism:silver_ingot",
        output_id: "minecraft:gold_ingot",
        source_cost: 2000,
        duration_ticks: 0,
        extra_ingredients: 3,
    },
    RecipeEntry {
        id: "ars_ocultas:silver_transmute",
        recipe_type: "ars_nouveau:imbuement",
        input_or_reagent: "minecraft:gold_ingot",
        output_id: "occultism:silver_ingot",
        source_cost: 2000,
        duration_ticks: 0,
        extra_ingredients: 3,
    },
    RecipeEntry {
        id: "ars_ocultas:craft_stabilizer_tier4",
        recipe_type: "occultism:ritual",
        input_or_reagent: "occultism:book_of_binding_bound_marid",
        output_id: "occultism:storage_stabilizer_tier4",
        source_cost: 0,
        duration_ticks: 240,
        extra_ingredients: 7,
    },
];

// ---------------------------------------------------------------------------
// Command parser
// ---------------------------------------------------------------------------

/// Parsed `/ars_ocultas` command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandAction {
    Status,
    ShowConfig,
    SetPickup(bool),
    SetPlace(bool),
    Recipes,
    InspectAltar,
}

/// Parses a `/ars_ocultas ...` command string (with or without leading slash).
pub fn parse_command(raw: &str) -> Option<CommandAction> {
    let trimmed = raw.trim().strip_prefix('/').unwrap_or(raw.trim());
    let mut parts = trimmed.split_whitespace();
    if parts.next()? != MOD_ID {
        return None;
    }
    match parts.next() {
        None | Some("status") if parts.next().is_none() => Some(CommandAction::Status),
        Some("recipes") if parts.next().is_none() => Some(CommandAction::Recipes),
        Some("altar") if parts.next().is_none() => Some(CommandAction::InspectAltar),
        Some("config") => match (parts.next(), parts.next(), parts.next()) {
            (None, None, None) => Some(CommandAction::ShowConfig),
            (Some("pickup"), Some(val), None) => parse_bool(val).map(CommandAction::SetPickup),
            (Some("place"), Some(val), None) => parse_bool(val).map(CommandAction::SetPlace),
            _ => None,
        },
        _ => None,
    }
}

fn parse_bool(s: &str) -> Option<bool> {
    match s {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// Formats the `/ars_ocultas status` output line.
pub fn format_status(config: ServerConfig) -> String {
    format!(
        "Ars Ocultas ({MOD_ID}): altar_cost={ALTAR_SOURCE_COST} interval={ALTAR_TICK_INTERVAL}t \
         slots={ALTAR_CONTAINER_SIZE} max_stack={ALTAR_MAX_STACK_SIZE} \
         soul_gem.pickup={} soul_gem.place={} spirits={} recipes={}",
        config.containment_jar_soul_gem_pickup,
        config.containment_jar_soul_gem_place,
        SUPPORTED_SPIRITS.len(),
        UPSTREAM_RECIPES.len(),
    )
}

/// Formats the `/ars_ocultas config` output line.
pub fn format_config(config: ServerConfig) -> String {
    format!(
        "Ars Ocultas config: containment_jar.soul_gem.pickup={}, containment_jar.soul_gem.place={}",
        config.containment_jar_soul_gem_pickup, config.containment_jar_soul_gem_place
    )
}

/// Formats the `/ars_ocultas recipes` output lines.
pub fn format_recipes() -> Vec<String> {
    let mut lines = Vec::with_capacity(UPSTREAM_RECIPES.len() + 1);
    lines.push(format!("Ars Ocultas recipes ({}):", UPSTREAM_RECIPES.len()));
    for r in UPSTREAM_RECIPES {
        if r.source_cost > 0 {
            lines.push(format!(
                "  {} [{}] {} -> {} (source={}, +{} items)",
                r.id, r.recipe_type, r.input_or_reagent, r.output_id, r.source_cost, r.extra_ingredients
            ));
        } else {
            lines.push(format!(
                "  {} [{}] {} -> {} (duration={}t, +{} items)",
                r.id, r.recipe_type, r.input_or_reagent, r.output_id, r.duration_ticks, r.extra_ingredients
            ));
        }
    }
    lines
}
