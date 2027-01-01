//! Pure domain rules for Waystones (zero Horizon types; unit-tested in `tests/logic`).
//!
//! All constants and requirement semantics match Waystones 21.1.46 (`WaystonesConfigData.java`,
//! `WarpStoneItem.java`, `CrumblingAttunedShardItem.java`, `FleetingMemorialManager.java`,
//! `ModBlocks.java`, `ModItems.java`).

use std::collections::{BTreeMap, BTreeSet};

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "waystones";

// --- Exact constants from WaystonesConfigData / items / blocks ---

/// Ticks to charge a warp stone before opening selection (`General.warpStoneUseTime`).
pub const WARP_STONE_USE_TIME: u32 = 32;
/// Ticks a player must stand on a warp plate before teleporting (`General.warpPlateUseTime`).
pub const WARP_PLATE_USE_TIME: u32 = 15;
/// Cooldown ticks after a warp plate teleport (`General.warpPlateCooldownTime`).
pub const WARP_PLATE_COOLDOWN_TIME: u32 = 20;
/// Ticks to charge a scroll before activation (`General.scrollUseTime`).
pub const SCROLL_USE_TIME: u32 = 32;
/// Maximum durability uses on a `waystones:warp_stone` (`WarpStoneItem`).
pub const WARP_STONE_DURABILITY: i32 = 128;
/// Maximum uses on a `waystones:crumbling_attuned_shard` (`CrumblingAttunedShardItem`).
pub const CRUMBLING_SHARD_MAX_USES: i32 = 4;
/// Default cooldown in seconds for inventory button (`DEFAULT_WARP_REQUIREMENTS`).
pub const INVENTORY_BUTTON_COOLDOWN_SECS: i64 = 300;
/// Same-dimension XP cost per block traveled (`scaled_add_xp_cost(distance, 0.01)`).
pub const XP_DISTANCE_SCALE: f64 = 0.01;
/// Interdimensional base XP level cost (`[is_interdimensional] add_xp_cost(27)`).
pub const INTERDIMENSIONAL_XP_COST: i32 = 27;
/// Minimum XP level cost clamp (`min_xp_cost(0)`).
pub const MIN_XP_COST: i32 = 0;
/// Maximum XP level cost clamp (`max_xp_cost(27)`).
pub const MAX_XP_COST: i32 = 27;
/// Search radius when spawning a fleeting memorial on death (`FleetingMemorialManager.SEARCH_RADIUS`).
pub const MEMORIAL_SEARCH_RADIUS: i32 = 3;
/// Search height when spawning a fleeting memorial on death (`FleetingMemorialManager.SEARCH_HEIGHT`).
pub const MEMORIAL_SEARCH_HEIGHT: i32 = 2;
/// Standard waystone / sharestone / portstone hardness (`ModBlocks`).
pub const WAYSTONE_HARDNESS: f32 = 5.0;
/// Standard waystone / sharestone / portstone blast resistance (`ModBlocks`).
pub const WAYSTONE_RESISTANCE: f32 = 2000.0;
/// Fleeting memorial hardness (`ModBlocks`).
pub const MEMORIAL_HARDNESS: f32 = 2.0;
/// Fleeting memorial blast resistance (`ModBlocks`).
pub const MEMORIAL_RESISTANCE: f32 = 6.0;
/// Temporary warp portal lifetime in ticks (30 seconds).
pub const WARP_PORTAL_LIFETIME_TICKS: u32 = 600;
/// Cooldown identifier for the inventory button.
pub const COOLDOWN_INVENTORY_BUTTON: &str = "waystones:inventory_button";
/// Cooldown identifier for the warp stone.
pub const COOLDOWN_WARP_STONE: &str = "waystones:warp_stone";

/// All 10 waystone block IDs (paths without `waystones:` prefix).
pub const WAYSTONE_BLOCKS: [&str; 10] = [
    "waystone",
    "sandy_waystone",
    "mossy_waystone",
    "deepslate_waystone",
    "blackstone_waystone",
    "end_stone_waystone",
    "red_nether_bricks_waystone",
    "purpur_waystone",
    "prismarine_waystone",
    "mud_bricks_waystone",
];

/// All 15 sharestone block IDs (every dye color except white, matching `data/waystones/tags/block/sharestones.json`).
pub const SHARESTONE_BLOCKS: [&str; 15] = [
    "orange_sharestone",
    "magenta_sharestone",
    "light_blue_sharestone",
    "yellow_sharestone",
    "lime_sharestone",
    "pink_sharestone",
    "gray_sharestone",
    "light_gray_sharestone",
    "cyan_sharestone",
    "purple_sharestone",
    "blue_sharestone",
    "brown_sharestone",
    "green_sharestone",
    "red_sharestone",
    "black_sharestone",
];

/// All 16 portstone block IDs (all 16 dye colors, matching `data/waystones/tags/block/portstones.json`).
pub const PORTSTONE_BLOCKS: [&str; 16] = [
    "white_portstone",
    "orange_portstone",
    "magenta_portstone",
    "light_blue_portstone",
    "yellow_portstone",
    "lime_portstone",
    "pink_portstone",
    "gray_portstone",
    "light_gray_portstone",
    "cyan_portstone",
    "purple_portstone",
    "blue_portstone",
    "brown_portstone",
    "green_portstone",
    "red_portstone",
    "black_portstone",
];

/// All 13 standalone (non-block) item IDs (`ModItems.java`).
pub const STANDALONE_ITEMS: [&str; 13] = [
    "return_scroll",
    "blank_scroll",
    "bound_scroll",
    "warp_scroll",
    "portal_scroll",
    "warp_stone",
    "warp_dust",
    "dormant_shard",
    "attuned_shard",
    "deepslate_shard",
    "crumbling_attuned_shard",
    "twinbound_feather",
    "epitaph",
];

/// Check whether an identifier string uses valid lowercase resource-location characters.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':' | b'/')
        })
}

/// Normalize a block/item id by stripping an optional `waystones:` prefix.
pub fn strip_mod_prefix(id: &str) -> &str {
    id.strip_prefix("waystones:").unwrap_or(id)
}

/// True if this block occupies two vertical block spaces (`half=lower` + `half=upper`).
pub fn is_two_block(block_id: &str) -> bool {
    matches!(
        WaystoneKind::from_block_id(block_id),
        Some(
            WaystoneKind::Waystone
                | WaystoneKind::Sharestone(_)
                | WaystoneKind::Portstone(_)
                | WaystoneKind::WarpPortal
        )
    )
}

/// All 16 vanilla dye colors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DyeColor {
    White,
    Orange,
    Magenta,
    LightBlue,
    Yellow,
    Lime,
    Pink,
    Gray,
    LightGray,
    Cyan,
    Purple,
    Blue,
    Brown,
    Green,
    Red,
    Black,
}

impl DyeColor {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::White => "white",
            Self::Orange => "orange",
            Self::Magenta => "magenta",
            Self::LightBlue => "light_blue",
            Self::Yellow => "yellow",
            Self::Lime => "lime",
            Self::Pink => "pink",
            Self::Gray => "gray",
            Self::LightGray => "light_gray",
            Self::Cyan => "cyan",
            Self::Purple => "purple",
            Self::Blue => "blue",
            Self::Brown => "brown",
            Self::Green => "green",
            Self::Red => "red",
            Self::Black => "black",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "white" => Self::White,
            "orange" => Self::Orange,
            "magenta" => Self::Magenta,
            "light_blue" => Self::LightBlue,
            "yellow" => Self::Yellow,
            "lime" => Self::Lime,
            "pink" => Self::Pink,
            "gray" => Self::Gray,
            "light_gray" => Self::LightGray,
            "cyan" => Self::Cyan,
            "purple" => Self::Purple,
            "blue" => Self::Blue,
            "brown" => Self::Brown,
            "green" => Self::Green,
            "red" => Self::Red,
            "black" => Self::Black,
            _ => return None,
        })
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::White => "White",
            Self::Orange => "Orange",
            Self::Magenta => "Magenta",
            Self::LightBlue => "Light Blue",
            Self::Yellow => "Yellow",
            Self::Lime => "Lime",
            Self::Pink => "Pink",
            Self::Gray => "Gray",
            Self::LightGray => "Light Gray",
            Self::Cyan => "Cyan",
            Self::Purple => "Purple",
            Self::Blue => "Blue",
            Self::Brown => "Brown",
            Self::Green => "Green",
            Self::Red => "Red",
            Self::Black => "Black",
        }
    }
}

/// Functional category of a registered teleport block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaystoneKind {
    Waystone,
    Sharestone(DyeColor),
    Portstone(DyeColor),
    WarpPlate,
    WarpPortal,
    FleetingMemorial,
}

impl WaystoneKind {
    /// Classify a block id (with or without `waystones:` prefix).
    pub fn from_block_id(id: &str) -> Option<Self> {
        let path = strip_mod_prefix(id);
        if WAYSTONE_BLOCKS.contains(&path) {
            return Some(Self::Waystone);
        }
        if let Some(color_name) = path.strip_suffix("_sharestone") {
            let color = DyeColor::parse(color_name)?;
            if color != DyeColor::White {
                return Some(Self::Sharestone(color));
            }
        }
        if let Some(color_name) = path.strip_suffix("_portstone") {
            return Some(Self::Portstone(DyeColor::parse(color_name)?));
        }
        match path {
            "warp_plate" => Some(Self::WarpPlate),
            "warp_portal" => Some(Self::WarpPortal),
            "fleeting_memorial" => Some(Self::FleetingMemorial),
            _ => None,
        }
    }

    /// True if players may teleport TO this kind via general waystone listings.
    pub fn is_general_target(self) -> bool {
        matches!(self, Self::Waystone)
    }

    /// True if this block can never be a teleport target (one-way sender).
    pub fn is_one_way_sender(self) -> bool {
        matches!(self, Self::Portstone(_))
    }

    pub fn serialize_tag(self) -> String {
        match self {
            Self::Waystone => "waystone".into(),
            Self::Sharestone(c) => format!("sharestone:{}", c.as_str()),
            Self::Portstone(c) => format!("portstone:{}", c.as_str()),
            Self::WarpPlate => "warp_plate".into(),
            Self::WarpPortal => "warp_portal".into(),
            Self::FleetingMemorial => "fleeting_memorial".into(),
        }
    }

    pub fn parse_tag(s: &str) -> Option<Self> {
        if let Some(c) = s.strip_prefix("sharestone:") {
            return Some(Self::Sharestone(DyeColor::parse(c)?));
        }
        if let Some(c) = s.strip_prefix("portstone:") {
            return Some(Self::Portstone(DyeColor::parse(c)?));
        }
        match s {
            "waystone" => Some(Self::Waystone),
            "warp_plate" => Some(Self::WarpPlate),
            "warp_portal" => Some(Self::WarpPortal),
            "fleeting_memorial" => Some(Self::FleetingMemorial),
            _ => None,
        }
    }
}

/// Visibility setting for a waystone (`WaystoneVisibility`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaystoneVisibility {
    /// Only players who activated this waystone can see and teleport to it.
    Activation,
    /// Visible and free (0 XP) for all players.
    Global,
    /// Shared across players who know it.
    Shared,
}

impl WaystoneVisibility {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Activation => "activation",
            Self::Global => "global",
            Self::Shared => "shared",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "activation" => Some(Self::Activation),
            "global" => Some(Self::Global),
            "shared" => Some(Self::Shared),
            _ => None,
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::Activation => Self::Global,
            Self::Global => Self::Shared,
            Self::Shared => Self::Activation,
        }
    }
}

/// How a waystone entered the world (`WaystoneOrigin`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaystoneOrigin {
    Player,
    Village,
    Wild,
    Unknown,
}

impl WaystoneOrigin {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Player => "player",
            Self::Village => "village",
            Self::Wild => "wild",
            Self::Unknown => "unknown",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "player" => Some(Self::Player),
            "village" => Some(Self::Village),
            "wild" => Some(Self::Wild),
            _ => Some(Self::Unknown),
        }
    }
}

/// Dimension + block coordinate pair.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GlobalPos {
    pub dimension: String,
    pub pos: [i32; 3],
}

impl GlobalPos {
    pub fn new(dimension: impl Into<String>, pos: [i32; 3]) -> Self {
        Self {
            dimension: dimension.into(),
            pos,
        }
    }

    /// Euclidean block distance if in the same dimension, else `None`.
    pub fn distance_to(&self, other: &Self) -> Option<f64> {
        if self.dimension != other.dimension {
            return None;
        }
        let dx = f64::from(self.pos[0] - other.pos[0]);
        let dy = f64::from(self.pos[1] - other.pos[1]);
        let dz = f64::from(self.pos[2] - other.pos[2]);
        Some((dx * dx + dy * dy + dz * dz).sqrt())
    }
}

/// Source initiating a teleport (matches condition predicates in `DEFAULT_WARP_REQUIREMENTS`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeleportSource {
    Waystone,
    Sharestone,
    Portstone,
    WarpPlate,
    WarpPortal,
    Scroll,
    WarpStone,
    InventoryButton,
    TwinboundFeather,
    AttunedShard,
    Command,
}

/// Computed cost and cooldown outcome for a teleport.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TeleportCost {
    pub xp_levels: i32,
    pub cooldown_id: Option<&'static str>,
    pub cooldown_secs: i64,
}

/// Configuration knobs for teleport costs & cooldowns (defaults match `WaystonesConfigData`).
#[derive(Clone, Debug, PartialEq)]
pub struct WarpConfig {
    pub enable_costs: bool,
    pub enable_cooldowns: bool,
    pub xp_distance_scale: f64,
    pub interdimensional_xp_cost: i32,
    pub min_xp_cost: i32,
    pub max_xp_cost: i32,
    pub inventory_button_cooldown_secs: i64,
    pub allow_everyone_manage_global: bool,
}

impl Default for WarpConfig {
    fn default() -> Self {
        Self {
            enable_costs: true,
            enable_cooldowns: true,
            xp_distance_scale: XP_DISTANCE_SCALE,
            interdimensional_xp_cost: INTERDIMENSIONAL_XP_COST,
            min_xp_cost: MIN_XP_COST,
            max_xp_cost: MAX_XP_COST,
            inventory_button_cooldown_secs: INVENTORY_BUTTON_COOLDOWN_SECS,
            allow_everyone_manage_global: false,
        }
    }
}

impl WarpConfig {
    /// Reads `waystones-common.toml`: the switches under `[teleports]`. Anything missing or
    /// malformed keeps its default. `warpRequirements` is not read, so other costs than the default
    /// ones are not applied.
    pub fn from_toml(text: &str) -> Self {
        let mut cfg = Self::default();
        let mut section = "";
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or("").trim();
            if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                section = name.trim();
            } else if section == "teleports"
                && let Some((key, value)) = line.split_once('=')
                && let Ok(on) = value.trim().parse::<bool>()
            {
                match key.trim() {
                    "enableCosts" => cfg.enable_costs = on,
                    "enableCooldowns" => cfg.enable_cooldowns = on,
                    _ => {}
                }
            }
        }
        cfg
    }

    /// The file written when there is none.
    pub fn default_toml() -> String {
        let cfg = Self::default();
        format!(
            "[teleports]\n\tenableCosts = {}\n\tenableCooldowns = {}\n",
            cfg.enable_costs, cfg.enable_cooldowns
        )
    }
}

/// How far a player may be from where they opened a selection and still pick from it, in blocks:
/// the reach at which vanilla closes a block's menu.
pub const SELECTION_REACH: f64 = 8.0;

/// The destination list a player last opened, standing in for the original's selection menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    pub source: TeleportSource,
    /// The block, or where the player stood when using the item.
    pub origin: GlobalPos,
    /// The item it was opened with, for a scroll or a warp stone.
    pub item: Option<&'static str>,
}

impl Selection {
    /// Whether a player at `pos` can still pick from it.
    pub fn in_reach(&self, pos: &GlobalPos) -> bool {
        self.origin.distance_to(pos).is_some_and(|d| d <= SELECTION_REACH)
    }
}

/// Inputs for `compute_teleport_cost`.
#[derive(Clone, Debug)]
pub struct TeleportContext<'a> {
    pub source: TeleportSource,
    pub source_pos: &'a GlobalPos,
    pub target: &'a WaystoneRecord,
    pub is_creative: bool,
}

/// Exact port of `WaystonesConfigData.DEFAULT_WARP_REQUIREMENTS`:
/// 1. `[is_not_interdimensional] scaled_add_xp_cost(distance, 0.01)`
/// 2. `[is_interdimensional] add_xp_cost(27)`
/// 3. `[source_is_warp_plate] multiply_xp_cost(0)`
/// 4. `[source_is_scroll] multiply_xp_cost(0)`
/// 5. `[target_is_global] multiply_xp_cost(0)`
/// 6. `[target_is_fleeting_memorial] multiply_xp_cost(0)`
/// 7. `min_xp_cost(0)`
/// 8. `max_xp_cost(27)`
/// 9. `[source_is_inventory_button] add_cooldown(inventory_button, 300)`
pub fn compute_teleport_cost(cfg: &WarpConfig, ctx: &TeleportContext<'_>) -> TeleportCost {
    let mut xp_levels = 0i32;
    if cfg.enable_costs && !ctx.is_creative {
        match ctx.source_pos.distance_to(&ctx.target.pos) {
            Some(dist) => {
                xp_levels = xp_levels.saturating_add((dist * cfg.xp_distance_scale) as i32);
            }
            None => {
                xp_levels = xp_levels.saturating_add(cfg.interdimensional_xp_cost);
            }
        }
        let free_source = matches!(
            ctx.source,
            TeleportSource::WarpPlate
                | TeleportSource::WarpPortal
                | TeleportSource::Scroll
                | TeleportSource::Sharestone
                | TeleportSource::AttunedShard
                | TeleportSource::Command
        );
        let free_target = ctx.target.visibility == WaystoneVisibility::Global
            || ctx.target.kind == WaystoneKind::FleetingMemorial
            || matches!(ctx.target.kind, WaystoneKind::Sharestone(_));
        if free_source || free_target {
            xp_levels = 0;
        }
        xp_levels = xp_levels.clamp(cfg.min_xp_cost, cfg.max_xp_cost);
    }

    let (cooldown_id, cooldown_secs) = if cfg.enable_cooldowns && !ctx.is_creative {
        match ctx.source {
            TeleportSource::InventoryButton => {
                (Some(COOLDOWN_INVENTORY_BUTTON), cfg.inventory_button_cooldown_secs)
            }
            _ => (None, 0),
        }
    } else {
        (None, 0)
    };

    TeleportCost {
        xp_levels,
        cooldown_id,
        cooldown_secs,
    }
}

/// Errors returned by waystone registry operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WaystoneError {
    MissingWaystone,
    NotActivated,
    InsufficientXp { needed: i32, have: i32 },
    OnCooldown { remaining_secs: i64 },
    SamePosition,
    CannotTeleportToPortstone,
    DifferentSharestoneColor,
    SelfLink,
    PermissionDenied,
}

impl WaystoneError {
    pub fn user_message(&self) -> String {
        match self {
            Self::MissingWaystone => "Waystone not found.".into(),
            Self::NotActivated => "You have not activated that waystone yet.".into(),
            Self::InsufficientXp { needed, have } => {
                format!("Need {needed} XP levels to teleport (you have {have}).")
            }
            Self::OnCooldown { remaining_secs } => {
                format!("Waystone cooldown active: {remaining_secs}s remaining.")
            }
            Self::SamePosition => "You are already at that waystone.".into(),
            Self::CannotTeleportToPortstone => "Portstones are one-way and cannot be teleported to.".into(),
            Self::DifferentSharestoneColor => "Sharestones only link to sharestones of the same color.".into(),
            Self::SelfLink => "Cannot link a player to themselves.".into(),
            Self::PermissionDenied => "You do not have permission to modify this waystone.".into(),
        }
    }
}

/// A registered waystone / sharestone / portstone / warp plate / fleeting memorial.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaystoneRecord {
    pub id: u64,
    pub name: String,
    pub block_id: String,
    pub kind: WaystoneKind,
    pub origin: WaystoneOrigin,
    pub visibility: WaystoneVisibility,
    pub pos: GlobalPos,
    pub owner: Option<u128>,
    /// Optional linked destination for warp plates (attuned shard destination id).
    pub linked_target: Option<u64>,
}

/// Active temporary warp portal placed by a `waystones:portal_scroll`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WarpPortalRecord {
    pub pos: GlobalPos,
    pub target_id: u64,
    pub remaining_ticks: u32,
}

/// Per-player waystone state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayerWaystoneData {
    /// Activated waystone IDs in activation order.
    pub activated: Vec<u64>,
    /// Last activated general waystone ID (used by `return_scroll`).
    pub last_activated: Option<u64>,
    /// Active cooldowns: `cooldown_id -> expires_at_unix_secs`.
    pub cooldowns: BTreeMap<String, i64>,
    /// Optional bound twinbound feather partner UUID.
    pub twinbound_partner: Option<u128>,
    /// Named groups (`group_name -> ordered waystone IDs`).
    pub groups: BTreeMap<String, Vec<u64>>,
    /// Bound scroll target (simple per-player fallback when item component metadata isn't attached).
    pub bound_scroll_target: Option<u64>,
    /// Attuned shard target + remaining uses (`None` = unlimited).
    pub attuned_shard_target: Option<(u64, Option<i32>)>,
}

impl PlayerWaystoneData {
    pub fn activate(&mut self, id: u64, is_return_target: bool) -> bool {
        let added = if self.activated.contains(&id) {
            false
        } else {
            self.activated.push(id);
            true
        };
        if is_return_target {
            self.last_activated = Some(id);
        }
        added
    }

    pub fn forget(&mut self, id: u64) -> bool {
        let before = self.activated.len();
        self.activated.retain(|&x| x != id);
        if self.last_activated == Some(id) {
            self.last_activated = self.activated.last().copied();
        }
        for members in self.groups.values_mut() {
            members.retain(|&x| x != id);
        }
        self.activated.len() != before
    }

    pub fn forget_all(&mut self) -> usize {
        let n = self.activated.len();
        self.activated.clear();
        self.last_activated = None;
        self.groups.clear();
        n
    }

    pub fn remaining_cooldown(&self, cooldown_id: &str, now_secs: i64) -> i64 {
        self.cooldowns
            .get(cooldown_id)
            .map(|&until| (until - now_secs).max(0))
            .unwrap_or(0)
    }

    pub fn set_cooldown(&mut self, cooldown_id: &str, expires_at_secs: i64) {
        if expires_at_secs <= 0 {
            self.cooldowns.remove(cooldown_id);
        } else {
            self.cooldowns.insert(cooldown_id.to_owned(), expires_at_secs);
        }
    }

    pub fn add_to_group(&mut self, group: &str, waystone_id: u64) {
        let entry = self.groups.entry(group.to_owned()).or_default();
        if !entry.contains(&waystone_id) {
            entry.push(waystone_id);
        }
    }
}

/// Active standing timer for warp plates (`player_uuid -> (plate_pos, ticks_standing)`).
#[derive(Clone, Debug, Default)]
pub struct WarpPlateTracker {
    pub standing: BTreeMap<u128, (GlobalPos, u32)>,
    pub cooldown_ticks: BTreeMap<u128, u32>,
}

impl WarpPlateTracker {
    /// Advance one tick for a player currently standing on `plate` (or `None` if not).
    /// Returns `Some(plate_pos)` on the exact tick when dwell completes and teleport should trigger.
    pub fn tick_player(&mut self, player: u128, on_plate: Option<GlobalPos>) -> Option<GlobalPos> {
        if let Some(cd) = self.cooldown_ticks.get_mut(&player) {
            if *cd > 1 {
                *cd -= 1;
                self.standing.remove(&player);
                return None;
            }
            self.cooldown_ticks.remove(&player);
        }
        let Some(pos) = on_plate else {
            self.standing.remove(&player);
            return None;
        };
        let entry = self.standing.entry(player).or_insert_with(|| (pos.clone(), 0));
        if entry.0 != pos {
            *entry = (pos, 1);
            return None;
        }
        entry.1 += 1;
        if entry.1 >= WARP_PLATE_USE_TIME {
            let triggered = entry.0.clone();
            self.standing.remove(&player);
            self.cooldown_ticks.insert(player, WARP_PLATE_COOLDOWN_TIME);
            return Some(triggered);
        }
        None
    }

    pub fn clear_player(&mut self, player: u128) {
        self.standing.remove(&player);
    }
}

/// Authoritative world-wide Waystones registry.
#[derive(Clone, Debug, Default)]
pub struct WaystoneRegistry {
    next_id: u64,
    pub config: WarpConfig,
    pub waystones: BTreeMap<u64, WaystoneRecord>,
    by_pos: BTreeMap<GlobalPos, u64>,
    pub players: BTreeMap<u128, PlayerWaystoneData>,
    pub portals: Vec<WarpPortalRecord>,
}

impl WaystoneRegistry {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            ..Self::default()
        }
    }

    fn alloc_id(&mut self) -> u64 {
        let id = self.next_id.max(1);
        self.next_id = id + 1;
        id
    }

    /// Register (or return existing) waystone at `pos`.
    #[allow(clippy::too_many_arguments)]
    pub fn register_waystone(
        &mut self,
        block_id: &str,
        pos: GlobalPos,
        name: Option<String>,
        owner: Option<u128>,
        origin: WaystoneOrigin,
        visibility: WaystoneVisibility,
    ) -> Option<u64> {
        let kind = WaystoneKind::from_block_id(block_id)?;
        if let Some(&existing) = self.by_pos.get(&pos) {
            return Some(existing);
        }
        let id = self.alloc_id();
        let chosen_name = match name.filter(|s| !s.trim().is_empty()) {
            Some(n) => n.trim().to_owned(),
            None => match kind {
                WaystoneKind::Sharestone(color) => format!("{} Sharestone", color.display_name()),
                WaystoneKind::Portstone(color) => format!("{} Portstone", color.display_name()),
                WaystoneKind::WarpPlate => format!("Warp Plate #{id}"),
                WaystoneKind::WarpPortal => format!("Warp Portal #{id}"),
                WaystoneKind::FleetingMemorial => "Fleeting Memorial".into(),
                WaystoneKind::Waystone => {
                    let existing_names: BTreeSet<&str> =
                        self.waystones.values().map(|w| w.name.as_str()).collect();
                    generate_unique_name(&pos.dimension, pos.pos, id, &existing_names)
                }
            },
        };
        let record = WaystoneRecord {
            id,
            name: chosen_name,
            block_id: strip_mod_prefix(block_id).to_owned(),
            kind,
            origin,
            visibility,
            pos: pos.clone(),
            owner,
            linked_target: None,
        };
        self.by_pos.insert(pos, id);
        self.waystones.insert(id, record);
        if let Some(owner_uuid) = owner
            && kind.is_general_target()
        {
            self.players.entry(owner_uuid).or_default().activate(id, true);
        }
        Some(id)
    }

    /// Remove a waystone at `pos`, pruning it from every player's known list and warp plate links.
    pub fn remove_at(&mut self, pos: &GlobalPos) -> Option<WaystoneRecord> {
        let id = self.by_pos.remove(pos)?;
        let record = self.waystones.remove(&id)?;
        for pdata in self.players.values_mut() {
            pdata.forget(id);
            if pdata.bound_scroll_target == Some(id) {
                pdata.bound_scroll_target = None;
            }
            if matches!(pdata.attuned_shard_target, Some((tid, _)) if tid == id) {
                pdata.attuned_shard_target = None;
            }
        }
        for w in self.waystones.values_mut() {
            if w.linked_target == Some(id) {
                w.linked_target = None;
            }
        }
        self.portals.retain(|p| p.target_id != id);
        Some(record)
    }

    /// Remove a waystone by its numeric ID.
    pub fn remove_by_id(&mut self, id: u64) -> Option<WaystoneRecord> {
        let pos = self.waystones.get(&id)?.pos.clone();
        self.remove_at(&pos)
    }

    pub fn get_by_pos(&self, pos: &GlobalPos) -> Option<&WaystoneRecord> {
        let &id = self.by_pos.get(pos)?;
        self.waystones.get(&id)
    }

    pub fn get_by_id(&self, id: u64) -> Option<&WaystoneRecord> {
        self.waystones.get(&id)
    }

    pub fn get_by_id_mut(&mut self, id: u64) -> Option<&mut WaystoneRecord> {
        self.waystones.get_mut(&id)
    }

    /// Lookup by numeric ID string or case-insensitive name prefix/exact match.
    pub fn find_by_query(&self, query: &str) -> Option<&WaystoneRecord> {
        let q = query.trim();
        if q.is_empty() {
            return None;
        }
        if let Ok(id) = q.parse::<u64>()
            && let Some(w) = self.waystones.get(&id)
        {
            return Some(w);
        }
        let lower = q.to_ascii_lowercase();
        self.waystones
            .values()
            .find(|w| w.name.eq_ignore_ascii_case(q))
            .or_else(|| {
                self.waystones
                    .values()
                    .find(|w| w.name.to_ascii_lowercase().starts_with(&lower))
            })
            .or_else(|| {
                self.waystones
                    .values()
                    .find(|w| w.name.to_ascii_lowercase().contains(&lower))
            })
    }

    /// Activate a waystone for `player`. Returns `true` if newly activated.
    pub fn activate(&mut self, player: u128, id: u64) -> Result<bool, WaystoneError> {
        let Some(rec) = self.waystones.get(&id) else {
            return Err(WaystoneError::MissingWaystone);
        };
        if rec.kind.is_one_way_sender() {
            return Err(WaystoneError::CannotTeleportToPortstone);
        }
        let is_return_target = rec.kind == WaystoneKind::Waystone;
        Ok(self.players.entry(player).or_default().activate(id, is_return_target))
    }

    /// Toggle visibility (`Activation -> Global -> Shared -> Activation`) if owner or op.
    pub fn cycle_visibility(
        &mut self,
        actor: u128,
        is_op: bool,
        id: u64,
    ) -> Result<WaystoneVisibility, WaystoneError> {
        let allowed_all = self.config.allow_everyone_manage_global;
        let rec = self.waystones.get_mut(&id).ok_or(WaystoneError::MissingWaystone)?;
        if !is_op && !allowed_all && rec.owner != Some(actor) {
            return Err(WaystoneError::PermissionDenied);
        }
        rec.visibility = rec.visibility.cycle();
        Ok(rec.visibility)
    }

    /// Rename a waystone if owner or op.
    pub fn rename(
        &mut self,
        actor: u128,
        is_op: bool,
        id: u64,
        new_name: &str,
    ) -> Result<(), WaystoneError> {
        let trimmed = new_name.trim();
        if trimmed.is_empty() {
            return Err(WaystoneError::MissingWaystone);
        }
        let rec = self.waystones.get_mut(&id).ok_or(WaystoneError::MissingWaystone)?;
        if !is_op && rec.owner != Some(actor) {
            return Err(WaystoneError::PermissionDenied);
        }
        rec.name = trimmed.to_owned();
        Ok(())
    }

    /// All waystones known to `player` (activated general waystones + all Global waystones + own fleeting memorials).
    pub fn known_waystones(&self, player: u128) -> Vec<&WaystoneRecord> {
        let pdata = self.players.get(&player);
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        if let Some(pd) = pdata {
            for &id in &pd.activated {
                if let Some(w) = self.waystones.get(&id)
                    && !w.kind.is_one_way_sender()
                    && !matches!(w.kind, WaystoneKind::Sharestone(_) | WaystoneKind::WarpPlate | WaystoneKind::WarpPortal)
                    && seen.insert(id)
                {
                    out.push(w);
                }
            }
        }
        for w in self.waystones.values() {
            if w.kind == WaystoneKind::Waystone
                && w.visibility == WaystoneVisibility::Global
                && seen.insert(w.id)
            {
                out.push(w);
            }
            if w.kind == WaystoneKind::FleetingMemorial
                && w.owner == Some(player)
                && seen.insert(w.id)
            {
                out.push(w);
            }
        }
        out
    }

    /// All sharestone destinations matching `color`, excluding `exclude_id`.
    pub fn sharestone_targets(&self, color: DyeColor, exclude_id: u64) -> Vec<&WaystoneRecord> {
        self.waystones
            .values()
            .filter(|w| w.id != exclude_id && w.kind == WaystoneKind::Sharestone(color))
            .collect()
    }

    /// Return target for `waystones:return_scroll`: prioritizes player's fleeting memorial if one
    /// exists, otherwise their last activated general waystone.
    pub fn return_scroll_target(&self, player: u128) -> Option<&WaystoneRecord> {
        if let Some(mem) = self
            .waystones
            .values()
            .find(|w| w.kind == WaystoneKind::FleetingMemorial && w.owner == Some(player))
        {
            return Some(mem);
        }
        let last_id = self.players.get(&player)?.last_activated?;
        self.waystones.get(&last_id)
    }

    /// Validate a teleport attempt and return the computed cost.
    #[allow(clippy::too_many_arguments)]
    pub fn validate_teleport(
        &self,
        player: u128,
        source: TeleportSource,
        source_pos: &GlobalPos,
        target_id: u64,
        is_creative: bool,
        player_levels: i32,
        now_secs: i64,
    ) -> Result<TeleportCost, WaystoneError> {
        let target = self
            .waystones
            .get(&target_id)
            .ok_or(WaystoneError::MissingWaystone)?;

        if target.kind.is_one_way_sender() {
            return Err(WaystoneError::CannotTeleportToPortstone);
        }
        if target.pos == *source_pos {
            return Err(WaystoneError::SamePosition);
        }

        // Check activation / ownership rules depending on source & target kind.
        match (source, target.kind) {
            (TeleportSource::Sharestone, target_kind) => {
                // A sharestone leads only to the others of its color, which its list shows.
                let source_kind = self.get_by_pos(source_pos).map(|w| w.kind);
                if source_kind != Some(target_kind) {
                    return Err(WaystoneError::DifferentSharestoneColor);
                }
            }
            (TeleportSource::Command, _)
            | (TeleportSource::WarpPlate, _)
            | (TeleportSource::WarpPortal, _)
            | (TeleportSource::AttunedShard, _) => {}
            (_, WaystoneKind::FleetingMemorial) => {
                if target.owner != Some(player) {
                    return Err(WaystoneError::NotActivated);
                }
            }
            _ => {
                let is_global = target.visibility == WaystoneVisibility::Global;
                let known = self
                    .players
                    .get(&player)
                    .is_some_and(|pd| pd.activated.contains(&target_id));
                if !is_global && !known {
                    return Err(WaystoneError::NotActivated);
                }
            }
        }

        let cost = compute_teleport_cost(
            &self.config,
            &TeleportContext {
                source,
                source_pos,
                target,
                is_creative,
            },
        );

        if let Some(cd_id) = cost.cooldown_id {
            let rem = self
                .players
                .get(&player)
                .map(|pd| pd.remaining_cooldown(cd_id, now_secs))
                .unwrap_or(0);
            if rem > 0 {
                return Err(WaystoneError::OnCooldown { remaining_secs: rem });
            }
        }

        if !is_creative && cost.xp_levels > player_levels {
            return Err(WaystoneError::InsufficientXp {
                needed: cost.xp_levels,
                have: player_levels,
            });
        }

        Ok(cost)
    }

    /// Apply cooldown and consume fleeting memorial after a successful teleport.
    /// Returns `Some(removed_memorial_pos)` if the target was a single-use fleeting memorial.
    pub fn finish_teleport(
        &mut self,
        player: u128,
        target_id: u64,
        cost: &TeleportCost,
        now_secs: i64,
    ) -> Option<GlobalPos> {
        if let Some(cd_id) = cost.cooldown_id
            && cost.cooldown_secs > 0
        {
            self.players
                .entry(player)
                .or_default()
                .set_cooldown(cd_id, now_secs + cost.cooldown_secs);
        }
        let is_memorial = self
            .waystones
            .get(&target_id)
            .is_some_and(|w| w.kind == WaystoneKind::FleetingMemorial);
        if is_memorial {
            return self.remove_by_id(target_id).map(|w| w.pos);
        }
        None
    }

    /// Link two players via Twinbound Feathers (`ModCommands` twinbound semantics).
    pub fn link_twinbound(&mut self, first: u128, second: u128) -> Result<(), WaystoneError> {
        if first == second {
            return Err(WaystoneError::SelfLink);
        }
        self.players.entry(first).or_default().twinbound_partner = Some(second);
        self.players.entry(second).or_default().twinbound_partner = Some(first);
        Ok(())
    }

    /// Register a temporary warp portal at `pos` pointing to `target_id`.
    pub fn spawn_portal(&mut self, pos: GlobalPos, target_id: u64) {
        self.portals.retain(|p| p.pos != pos);
        self.portals.push(WarpPortalRecord {
            pos,
            target_id,
            remaining_ticks: WARP_PORTAL_LIFETIME_TICKS,
        });
    }

    /// Advance all temporary warp portals by 1 tick; returns positions of expired portals to clear.
    pub fn tick_portals(&mut self) -> Vec<GlobalPos> {
        let mut expired = Vec::new();
        self.portals.retain_mut(|p| {
            if p.remaining_ticks <= 1 {
                expired.push(p.pos.clone());
                false
            } else {
                p.remaining_ticks -= 1;
                true
            }
        });
        expired
    }

    pub fn portal_target(&self, pos: &GlobalPos) -> Option<u64> {
        self.portals.iter().find(|p| &p.pos == pos).map(|p| p.target_id)
    }

    /// Link a warp plate at `plate_pos` to destination `target_id`.
    pub fn link_warp_plate(&mut self, plate_pos: &GlobalPos, target_id: u64) -> Result<(), WaystoneError> {
        if !self.waystones.contains_key(&target_id) {
            return Err(WaystoneError::MissingWaystone);
        }
        let &plate_id = self.by_pos.get(plate_pos).ok_or(WaystoneError::MissingWaystone)?;
        if plate_id == target_id {
            return Err(WaystoneError::SamePosition);
        }
        if let Some(plate) = self.waystones.get_mut(&plate_id) {
            plate.linked_target = Some(target_id);
        }
        Ok(())
    }

    /// Return all warp plate positions currently linked to `target_id`.
    pub fn linked_plates_targeting(&self, target_id: u64) -> Vec<GlobalPos> {
        self.waystones
            .values()
            .filter(|w| w.kind == WaystoneKind::WarpPlate && w.linked_target == Some(target_id))
            .map(|w| w.pos.clone())
            .collect()
    }

    /// Deterministic std-only serialization (one record per line, tab-escaped).
    pub fn to_save_string(&self) -> String {
        let mut lines = Vec::new();
        lines.push(format!("NEXT_ID\t{}", self.next_id));
        for w in self.waystones.values() {
            lines.push(format!(
                "W\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                w.id,
                escape_field(&w.name),
                escape_field(&w.block_id),
                w.kind.serialize_tag(),
                w.origin.as_str(),
                w.visibility.as_str(),
                escape_field(&w.pos.dimension),
                w.pos.pos[0],
                w.pos.pos[1],
                w.pos.pos[2],
                w.owner.map(|u| format!("{u:032x}")).unwrap_or_else(|| "-".into()),
                w.linked_target.map(|t| t.to_string()).unwrap_or_else(|| "-".into()),
            ));
        }
        for (&uuid, pd) in &self.players {
            let act = pd
                .activated
                .iter()
                .map(|id| id.to_string())
                .collect::<Vec<_>>()
                .join(",");
            let last = pd
                .last_activated
                .map(|id| id.to_string())
                .unwrap_or_else(|| "-".into());
            let partner = pd
                .twinbound_partner
                .map(|u| format!("{u:032x}"))
                .unwrap_or_else(|| "-".into());
            let cds = pd
                .cooldowns
                .iter()
                .map(|(k, v)| format!("{}={v}", escape_field(k)))
                .collect::<Vec<_>>()
                .join(",");
            lines.push(format!("P\t{uuid:032x}\t{act}\t{last}\t{partner}\t{cds}"));
            if pd.bound_scroll_target.is_some() || pd.attuned_shard_target.is_some() {
                let bound = pd
                    .bound_scroll_target
                    .map(|id| id.to_string())
                    .unwrap_or_else(|| "-".into());
                let (att_id, att_uses) = match pd.attuned_shard_target {
                    Some((id, Some(uses))) => (id.to_string(), uses.to_string()),
                    Some((id, None)) => (id.to_string(), "-".into()),
                    None => ("-".into(), "-".into()),
                };
                lines.push(format!("B\t{uuid:032x}\t{bound}\t{att_id}\t{att_uses}"));
            }
            for (gname, ids) in &pd.groups {
                if !ids.is_empty() {
                    let list = ids
                        .iter()
                        .map(|id| id.to_string())
                        .collect::<Vec<_>>()
                        .join(",");
                    lines.push(format!("G\t{uuid:032x}\t{}\t{list}", escape_field(gname)));
                }
            }
        }
        lines.join("\n") + "\n"
    }

    /// Parse back output produced by `to_save_string`.
    pub fn from_save_string(raw: &str) -> Self {
        let mut reg = Self::new();
        for line in raw.lines() {
            if line.trim().is_empty() {
                continue;
            }
            let cols: Vec<&str> = line.split('\t').collect();
            match cols.first().copied() {
                Some("NEXT_ID") if cols.len() >= 2 => {
                    if let Ok(n) = cols[1].parse::<u64>() {
                        reg.next_id = n.max(1);
                    }
                }
                Some("W") if cols.len() >= 13 => {
                    let (Ok(id), Ok(x), Ok(y), Ok(z)) = (
                        cols[1].parse::<u64>(),
                        cols[8].parse::<i32>(),
                        cols[9].parse::<i32>(),
                        cols[10].parse::<i32>(),
                    ) else {
                        continue;
                    };
                    let Some(kind) = WaystoneKind::parse_tag(cols[4]) else {
                        continue;
                    };
                    let origin = WaystoneOrigin::parse(cols[5]).unwrap_or(WaystoneOrigin::Unknown);
                    let visibility =
                        WaystoneVisibility::parse(cols[6]).unwrap_or(WaystoneVisibility::Activation);
                    let owner = (cols[11] != "-")
                        .then(|| u128::from_str_radix(cols[11], 16).ok())
                        .flatten();
                    let linked_target = (cols[12] != "-")
                        .then(|| cols[12].parse::<u64>().ok())
                        .flatten();
                    let pos = GlobalPos::new(unescape_field(cols[7]), [x, y, z]);
                    let rec = WaystoneRecord {
                        id,
                        name: unescape_field(cols[2]),
                        block_id: unescape_field(cols[3]),
                        kind,
                        origin,
                        visibility,
                        pos: pos.clone(),
                        owner,
                        linked_target,
                    };
                    reg.by_pos.insert(pos, id);
                    reg.waystones.insert(id, rec);
                    reg.next_id = reg.next_id.max(id + 1);
                }
                Some("P") if cols.len() >= 6 => {
                    let Ok(uuid) = u128::from_str_radix(cols[1], 16) else {
                        continue;
                    };
                    let mut pd = PlayerWaystoneData::default();
                    if !cols[2].is_empty() {
                        for tok in cols[2].split(',') {
                            if let Ok(id) = tok.parse::<u64>() {
                                pd.activated.push(id);
                            }
                        }
                    }
                    pd.last_activated = (cols[3] != "-")
                        .then(|| cols[3].parse::<u64>().ok())
                        .flatten();
                    pd.twinbound_partner = (cols[4] != "-")
                        .then(|| u128::from_str_radix(cols[4], 16).ok())
                        .flatten();
                    if !cols[5].is_empty() {
                        for pair in cols[5].split(',') {
                            if let Some((k, v)) = pair.split_once('=')
                                && let Ok(ts) = v.parse::<i64>()
                            {
                                pd.cooldowns.insert(unescape_field(k), ts);
                            }
                        }
                    }
                    reg.players.insert(uuid, pd);
                }
                Some("B") if cols.len() >= 5 => {
                    let Ok(uuid) = u128::from_str_radix(cols[1], 16) else {
                        continue;
                    };
                    let pd = reg.players.entry(uuid).or_default();
                    pd.bound_scroll_target = (cols[2] != "-")
                        .then(|| cols[2].parse::<u64>().ok())
                        .flatten();
                    let att_id = (cols[3] != "-")
                        .then(|| cols[3].parse::<u64>().ok())
                        .flatten();
                    let att_uses = (cols[4] != "-")
                        .then(|| cols[4].parse::<i32>().ok())
                        .flatten();
                    pd.attuned_shard_target = att_id.map(|id| (id, att_uses));
                }
                Some("G") if cols.len() >= 4 => {
                    let Ok(uuid) = u128::from_str_radix(cols[1], 16) else {
                        continue;
                    };
                    let gname = unescape_field(cols[2]);
                    let pd = reg.players.entry(uuid).or_default();
                    for tok in cols[3].split(',') {
                        if let Ok(id) = tok.parse::<u64>() {
                            pd.add_to_group(&gname, id);
                        }
                    }
                }
                _ => {}
            }
        }
        reg
    }
}

fn escape_field(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\t', "\\t")
        .replace('\n', "\\n")
        .replace(',', "\\c")
}

fn unescape_field(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some('c') => out.push(','),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Mirror `FleetingMemorialManager.findMemorialPos`: checks `origin` first, then scans within
/// `MEMORIAL_SEARCH_RADIUS` (3) horizontally and `MEMORIAL_SEARCH_HEIGHT` (2) vertically.
pub fn find_memorial_placement(
    origin: [i32; 3],
    mut is_open: impl FnMut([i32; 3]) -> bool,
) -> Option<[i32; 3]> {
    if is_open(origin) {
        return Some(origin);
    }
    let mut best: Option<([i32; 3], i32)> = None;
    for dy in -MEMORIAL_SEARCH_HEIGHT..=MEMORIAL_SEARCH_HEIGHT {
        for dx in -MEMORIAL_SEARCH_RADIUS..=MEMORIAL_SEARCH_RADIUS {
            for dz in -MEMORIAL_SEARCH_RADIUS..=MEMORIAL_SEARCH_RADIUS {
                if dx == 0 && dy == 0 && dz == 0 {
                    continue;
                }
                let p = [origin[0] + dx, origin[1] + dy, origin[2] + dz];
                let d2 = dx * dx + dy * dy + dz * dz;
                if best.is_some_and(|(_, bd2)| d2 >= bd2) {
                    continue;
                }
                if is_open(p) {
                    best = Some((p, d2));
                }
            }
        }
    }
    best.map(|(p, _)| p)
}

/// Find a nearby open two-block-tall position for spawning a temporary Warp Portal
/// without overwriting solid blocks. Checks horizontal cardinal offsets first, then diagonals.
pub fn find_portal_placement(
    origin: [i32; 3],
    mut is_open: impl FnMut([i32; 3]) -> bool,
) -> Option<[i32; 3]> {
    const OFFSETS: [[i32; 2]; 8] = [
        [1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1],
    ];
    for [dx, dz] in OFFSETS {
        let lower = [origin[0] + dx, origin[1], origin[2] + dz];
        let upper = [lower[0], lower[1] + 1, lower[2]];
        if is_open(lower) && is_open(upper) {
            return Some(lower);
        }
    }
    None
}

/// Convert a positive integer to Roman numerals (used for duplicate waystone name disambiguation).
pub fn to_roman(mut n: u32) -> String {
    const TABLE: [(u32, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut out = String::new();
    for (val, sym) in TABLE {
        while n >= val {
            out.push_str(sym);
            n -= val;
        }
    }
    out
}

/// Deterministic clean-room syllable name generator (inspired by biome-flavored landmark names).
pub fn generate_unique_name(
    dimension: &str,
    pos: [i32; 3],
    seed: u64,
    taken: &BTreeSet<&str>,
) -> String {
    const OVERWORLD_A: [&str; 16] = [
        "Stone", "Oak", "Alder", "Silver", "Mist", "Dawn", "High", "Green", "Amber", "Briar",
        "Pine", "River", "Moss", "Iron", "Wind", "Sun",
    ];
    const NETHER_A: [&str; 8] = [
        "Cinder", "Ember", "Ashen", "Brim", "Obsid", "Flame", "Basalt", "Soot",
    ];
    const END_A: [&str; 8] = [
        "Void", "Chorus", "Star", "Ender", "Pale", "Drift", "Astral", "Dusk",
    ];
    const SUFFIX: [&str; 16] = [
        "haven", "watch", "fall", "hold", "spire", "gate", "ridge", "hollow", "keep", "cross",
        "march", "vale", "crest", "stead", "reach", "well",
    ];
    let mut h = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add((pos[0] as i64 as u64).wrapping_mul(0x517C_C1B7_2722_0A95))
        .wrapping_add((pos[1] as i64 as u64).wrapping_mul(0x94D0_49BB_1331_11EB))
        .wrapping_add((pos[2] as i64 as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9));
    h ^= h >> 30;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 27;

    let prefix = if dimension.contains("nether") {
        NETHER_A[(h as usize) % NETHER_A.len()]
    } else if dimension.contains("end") {
        END_A[(h as usize) % END_A.len()]
    } else {
        OVERWORLD_A[(h as usize) % OVERWORLD_A.len()]
    };
    let suffix = SUFFIX[((h >> 16) as usize) % SUFFIX.len()];
    let base = format!("{prefix}{suffix}");
    if !taken.contains(base.as_str()) {
        return base;
    }
    for i in 2..=100u32 {
        let candidate = format!("{base} {}", to_roman(i));
        if !taken.contains(candidate.as_str()) {
            return candidate;
        }
    }
    format!("{base} {seed}")
}

/// Decrement a crumbling shard's remaining uses; returns `Some(new_uses)` if it survives or `None` if shattered.
pub fn consume_crumbling_shard(remaining: i32) -> Option<i32> {
    let next = remaining - 1;
    (next > 0).then_some(next)
}

/// Format distance for chat listing (same-dim blocks vs cross-dim label).
pub fn format_distance(from: &GlobalPos, to: &GlobalPos) -> String {
    match from.distance_to(to) {
        Some(d) => format!("{:.0}m", d),
        None => format!("in {}", short_dim_name(&to.dimension)),
    }
}

/// Short human-friendly dimension label.
pub fn short_dim_name(dim: &str) -> &str {
    match dim {
        "minecraft:overworld" => "Overworld",
        "minecraft:the_nether" => "The Nether",
        "minecraft:the_end" => "The End",
        other => other.split(':').next_back().unwrap_or(other),
    }
}
