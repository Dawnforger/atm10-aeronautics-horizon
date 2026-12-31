//! Pure domain rules for Pylons (zero Horizon types; unit-tested in `tests/logic`).
//!
//! Matches Pylons 5.4.2 (`pylons-1.21.1-5.4.2.jar`) mechanics and default server config values.

use std::collections::BTreeMap;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "pylons";

/// Every pylon holds 9 slots (filter cards or harvester hoe).
pub const PYLON_SLOTS: usize = 9;

/// Custom recipe type for harvester crop overrides.
pub const HARVESTING_RECIPE_TYPE: &str = "pylons:harvesting";

/// Custom data component key on filter card stacks.
pub const FILTER_DATA_TAG: &str = "pylons";

/// Default chunk radius override for the Lifeless Filter (25x25 chunks = radius 12).
pub const LIFELESS_CHUNK_RANGE: u8 = 25;

/// Valid namespace/id check for Horizon identifiers.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Normalize a bare name (`wheat`) or namespaced id (`minecraft:wheat`).
pub fn normalize_id(raw: &str, default_ns: &str) -> String {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed.contains(':') {
        trimmed
    } else {
        format!("{default_ns}:{trimmed}")
    }
}

/// Server configuration defaults matching `net.permutated.pylons.ConfigManager.ServerConfig`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PylonConfig {
    pub team_support_enabled: bool,
    pub expulsion_allowed_dimensions: Vec<String>,
    pub expulsion_world_spawn_radius: u32,
    pub expulsion_pylon_can_explode: bool,
    pub expulsion_pylon_max_radius: u8,
    pub infusion_minimum_duration: u32,
    pub infusion_required_duration: u32,
    pub infusion_applied_duration: u32,
    pub infusion_chunkloads: bool,
    pub infusion_allowed_effects: Vec<String>,
    pub infusion_denied_effects: Vec<String>,
    pub infusion_maximum_potency: u8,
    pub harvester_work_delay: u32,
    pub harvester_requires_tool: bool,
    pub harvester_can_be_automated: bool,
    pub harvester_requires_power: bool,
    pub harvester_power_cost: u32,
    pub harvester_power_buffer: u32,
}

impl Default for PylonConfig {
    fn default() -> Self {
        Self {
            team_support_enabled: true,
            expulsion_allowed_dimensions: vec!["minecraft:overworld".into()],
            expulsion_world_spawn_radius: 1,
            expulsion_pylon_can_explode: false,
            expulsion_pylon_max_radius: 2,
            infusion_minimum_duration: 60,
            infusion_required_duration: 3600,
            infusion_applied_duration: 20,
            infusion_chunkloads: true,
            infusion_allowed_effects: Vec::new(),
            infusion_denied_effects: vec![
                "minecraft:absorption".into(),
                "tombstone:ghostly_shape".into(),
            ],
            infusion_maximum_potency: 3,
            harvester_work_delay: 60,
            harvester_requires_tool: true,
            harvester_can_be_automated: false,
            harvester_requires_power: false,
            harvester_power_cost: 5,
            harvester_power_buffer: 1000,
        }
    }
}

/// The five utility pylon blocks in Pylons 5.4.2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PylonKind {
    Expulsion,
    Harvester,
    Infusion,
    Interdiction,
    Protection,
}

impl PylonKind {
    pub const ALL: [PylonKind; 5] = [
        PylonKind::Expulsion,
        PylonKind::Harvester,
        PylonKind::Infusion,
        PylonKind::Interdiction,
        PylonKind::Protection,
    ];

    pub const fn block_id(self) -> &'static str {
        match self {
            PylonKind::Expulsion => "pylons:expulsion_pylon",
            PylonKind::Harvester => "pylons:harvester_pylon",
            PylonKind::Infusion => "pylons:infusion_pylon",
            PylonKind::Interdiction => "pylons:interdiction_pylon",
            PylonKind::Protection => "pylons:protection_pylon",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            PylonKind::Expulsion => "Expulsion Pylon",
            PylonKind::Harvester => "Harvester Pylon",
            PylonKind::Infusion => "Infusion Pylon",
            PylonKind::Interdiction => "Interdiction Pylon",
            PylonKind::Protection => "Protection Pylon",
        }
    }

    pub fn from_block_id(id: &str) -> Option<Self> {
        match id {
            "pylons:expulsion_pylon" => Some(Self::Expulsion),
            "pylons:harvester_pylon" => Some(Self::Harvester),
            "pylons:infusion_pylon" => Some(Self::Infusion),
            "pylons:interdiction_pylon" => Some(Self::Interdiction),
            "pylons:protection_pylon" => Some(Self::Protection),
            _ => None,
        }
    }

    /// Server tick cadence matching each `*PylonTile.tick()`.
    pub const fn tick_interval(self) -> u64 {
        match self {
            PylonKind::Expulsion => 10,
            PylonKind::Harvester => 60,
            PylonKind::Infusion => 60,
            PylonKind::Interdiction => 20,
            PylonKind::Protection => 20,
        }
    }

    /// Default discrete range table matching each `*PylonTile.getRange()`.
    pub fn default_range(self) -> PylonRange {
        match self {
            PylonKind::Expulsion | PylonKind::Interdiction | PylonKind::Protection => {
                PylonRange::new(vec![1, 3, 5])
            }
            PylonKind::Harvester => PylonRange::new(vec![3, 5, 7, 9]),
            PylonKind::Infusion => PylonRange::new(vec![1]),
        }
    }

    /// Whether this pylon accepts the given filter card.
    pub const fn accepts_filter(self, filter: FilterKind) -> bool {
        match (self, filter) {
            (PylonKind::Expulsion, FilterKind::Player) => true,
            (PylonKind::Infusion, FilterKind::Potion) => true,
            (PylonKind::Interdiction, FilterKind::Mob | FilterKind::Lifeless) => true,
            (PylonKind::Protection, FilterKind::Mob | FilterKind::Block) => true,
            _ => false,
        }
    }

    pub const fn uses_chunk_range(self) -> bool {
        matches!(self, PylonKind::Expulsion | PylonKind::Interdiction | PylonKind::Protection)
    }

    pub const fn default_color(self) -> u32 {
        match self {
            PylonKind::Expulsion => 0x4AEDD9,
            PylonKind::Harvester => 0xD4B83C,
            PylonKind::Infusion => 0x3CD46D,
            PylonKind::Interdiction => 0x4B4453,
            PylonKind::Protection => 0xE6A23C,
        }
    }
}

/// The five filter card items in Pylons 5.4.2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FilterKind {
    Block,
    Lifeless,
    Mob,
    Player,
    Potion,
}

impl FilterKind {
    pub const ALL: [FilterKind; 5] = [
        FilterKind::Block,
        FilterKind::Lifeless,
        FilterKind::Mob,
        FilterKind::Player,
        FilterKind::Potion,
    ];

    pub const fn item_id(self) -> &'static str {
        match self {
            FilterKind::Block => "pylons:block_filter",
            FilterKind::Lifeless => "pylons:lifeless_filter",
            FilterKind::Mob => "pylons:mob_filter",
            FilterKind::Player => "pylons:player_filter",
            FilterKind::Potion => "pylons:potion_filter",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            FilterKind::Block => "Block Filter",
            FilterKind::Lifeless => "Lifeless Filter",
            FilterKind::Mob => "Mob Filter",
            FilterKind::Player => "Player Filter",
            FilterKind::Potion => "Potion Filter",
        }
    }

    pub fn from_item_id(id: &str) -> Option<Self> {
        match id {
            "pylons:block_filter" => Some(Self::Block),
            "pylons:lifeless_filter" => Some(Self::Lifeless),
            "pylons:mob_filter" => Some(Self::Mob),
            "pylons:player_filter" => Some(Self::Player),
            "pylons:potion_filter" => Some(Self::Potion),
            _ => None,
        }
    }
}

/// Exact port of `net.permutated.pylons.util.Range`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PylonRange {
    contents: Vec<u8>,
    position: usize,
}

impl PylonRange {
    pub fn new(contents: Vec<u8>) -> Self {
        let contents = if contents.is_empty() { vec![1] } else { contents };
        Self { contents, position: 0 }
    }

    pub fn next(&mut self) -> u8 {
        self.position = (self.position + 1) % self.contents.len();
        self.get()
    }

    pub fn get(&self) -> u8 {
        self.contents[self.position]
    }

    pub fn set_value(&mut self, val: u8) -> bool {
        if let Some(idx) = self.contents.iter().position(|&v| v == val) {
            self.position = idx;
            true
        } else {
            false
        }
    }

    pub fn max(&self) -> u8 {
        *self.contents.last().unwrap_or(&1)
    }

    pub fn to_radius(&self) -> i32 {
        (i32::from(self.get()) - 1) / 2
    }

    pub fn values(&self) -> &[u8] {
        &self.contents
    }
}

/// Status values reported by the Harvester Pylon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HarvesterStatus {
    Working,
    MissingInventory,
    InventoryFull,
    MissingTool,
    MissingPower,
    Disabled,
}

impl HarvesterStatus {
    pub const fn label(self) -> &'static str {
        match self {
            HarvesterStatus::Working => "Pylon is working.",
            HarvesterStatus::MissingInventory => "Put a storage container directly on top of the pylon.",
            HarvesterStatus::InventoryFull => "Inventory is full.",
            HarvesterStatus::MissingTool => "Insert a hoe tool so the harvester can run.",
            HarvesterStatus::MissingPower => "Not enough power.",
            HarvesterStatus::Disabled => "Pylon is disabled.",
        }
    }
}

/// Player filter payload stored on a `pylons:player_filter`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerFilterData {
    pub uuid: String,
    pub name: String,
}

/// Mob filter payload stored on a `pylons:mob_filter`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MobFilterData {
    pub entity_id: String,
}

/// Block filter payload stored on a `pylons:block_filter`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockFilterData {
    pub block_id: String,
}

/// Potion filter payload stored on a `pylons:potion_filter`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PotionFilterData {
    pub effect_id: String,
    pub amplifier: u8,
    pub duration_secs: u32,
}

impl PotionFilterData {
    pub fn is_activated(&self, config: &PylonConfig) -> bool {
        self.duration_secs >= config.infusion_required_duration
    }

    pub fn capped_amplifier(&self, config: &PylonConfig) -> u8 {
        self.amplifier.min(config.infusion_maximum_potency)
    }

    pub fn progress_text(&self, config: &PylonConfig) -> String {
        if self.is_activated(config) {
            format!("Activated ({} amp {})", self.effect_id, self.capped_amplifier(config) + 1)
        } else {
            format!(
                "{} amp {} — {}/{}s",
                self.effect_id,
                self.capped_amplifier(config) + 1,
                self.duration_secs,
                config.infusion_required_duration
            )
        }
    }
}

/// Check whether an effect ID is allowed for Infusion Pylon filters.
/// Denied list overrides allowed list; empty allowed list permits all non-denied effects.
/// Entries may be either exact IDs (`minecraft:strength`) or namespaces (`minecraft`).
pub fn is_effect_allowed(effect_id: &str, config: &PylonConfig) -> bool {
    let ns = effect_id.split(':').next().unwrap_or("");
    let matches_entry = |entry: &str| entry == effect_id || entry == ns;

    if config.infusion_denied_effects.iter().any(|e| matches_entry(e)) {
        return false;
    }
    if config.infusion_allowed_effects.is_empty() {
        return true;
    }
    config.infusion_allowed_effects.iter().any(|e| matches_entry(e))
}

/// Result of attempting to extract a potion effect into a `PotionFilterData`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtractOutcome {
    Updated(PotionFilterData, u32),
    AlreadyActivated,
    Denied,
    TooShort { min_secs: u32, got_secs: u32 },
    Mismatch,
}

/// Extract an active potion effect into a potion filter card.
pub fn extract_potion_effect(
    existing: Option<&PotionFilterData>,
    effect_id: &str,
    amplifier: u8,
    active_duration_secs: u32,
    config: &PylonConfig,
) -> ExtractOutcome {
    if !is_effect_allowed(effect_id, config) {
        return ExtractOutcome::Denied;
    }
    if active_duration_secs < config.infusion_minimum_duration {
        return ExtractOutcome::TooShort {
            min_secs: config.infusion_minimum_duration,
            got_secs: active_duration_secs,
        };
    }
    match existing {
        Some(card) if card.is_activated(config) => ExtractOutcome::AlreadyActivated,
        Some(card) if card.effect_id == effect_id && card.amplifier == amplifier => {
            let new_dur = card
                .duration_secs
                .saturating_add(active_duration_secs)
                .min(config.infusion_required_duration);
            let added = new_dur.saturating_sub(card.duration_secs);
            ExtractOutcome::Updated(
                PotionFilterData {
                    effect_id: card.effect_id.clone(),
                    amplifier: card.amplifier,
                    duration_secs: new_dur,
                },
                added,
            )
        }
        Some(_) => ExtractOutcome::Mismatch,
        None => {
            let clamped = active_duration_secs.min(config.infusion_required_duration);
            ExtractOutcome::Updated(
                PotionFilterData {
                    effect_id: effect_id.to_string(),
                    amplifier,
                    duration_secs: clamped,
                },
                clamped,
            )
        }
    }
}

/// Result of combining a mainhand potion filter with an offhand potion filter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CombineOutcome {
    Combined {
        main: PotionFilterData,
        /// `None` if the offhand card was fully drained and cleared; `Some(leftover)` otherwise.
        off: Option<PotionFilterData>,
    },
    AlreadyActivated,
    Mismatch,
}

/// Combine two duplicate potion filter cards (mainhand receives duration from offhand).
pub fn combine_potion_filters(
    main: &PotionFilterData,
    off: &PotionFilterData,
    config: &PylonConfig,
) -> CombineOutcome {
    if main.effect_id != off.effect_id || main.amplifier != off.amplifier {
        return CombineOutcome::Mismatch;
    }
    if main.is_activated(config) {
        return CombineOutcome::AlreadyActivated;
    }
    let need = config.infusion_required_duration.saturating_sub(main.duration_secs);
    let transfer = need.min(off.duration_secs);
    let new_main = PotionFilterData {
        effect_id: main.effect_id.clone(),
        amplifier: main.amplifier,
        duration_secs: main.duration_secs.saturating_add(transfer),
    };
    let rem = off.duration_secs.saturating_sub(transfer);
    let new_off = if rem == 0 {
        None
    } else {
        Some(PotionFilterData {
            effect_id: off.effect_id.clone(),
            amplifier: off.amplifier,
            duration_secs: rem,
        })
    };
    CombineOutcome::Combined { main: new_main, off: new_off }
}

/// Compute chunk `(cx, cz)` from a block position using Euclidean division.
pub const fn chunk_coords(block_pos: [i32; 3]) -> [i32; 2] {
    [block_pos[0].div_euclid(16), block_pos[2].div_euclid(16)]
}

/// Compute chunk `(cx, cz)` from a floating-point entity position.
pub fn entity_chunk(pos: [f64; 3]) -> [i32; 2] {
    [pos[0].floor() as i32, pos[2].floor() as i32].map(|c| c.div_euclid(16))
}

/// True if `target_pos` lies inside a square chunk region of diameter `range_chunks`
/// centered on `pylon_pos`'s chunk (e.g., 1 => 1x1, 3 => 3x3, 5 => 5x5, 25 => 25x25).
pub fn in_chunk_range(pylon_pos: [i32; 3], target_pos: [f64; 3], range_chunks: u8) -> bool {
    let radius = (i32::from(range_chunks) - 1) / 2;
    let pc = chunk_coords(pylon_pos);
    let tc = entity_chunk(target_pos);
    (tc[0] - pc[0]).abs() <= radius && (tc[1] - pc[1]).abs() <= radius
}

/// True if `block_pos` lies inside the chunk region of diameter `range_chunks`.
pub fn block_in_chunk_range(pylon_pos: [i32; 3], block_pos: [i32; 3], range_chunks: u8) -> bool {
    let radius = (i32::from(range_chunks) - 1) / 2;
    let pc = chunk_coords(pylon_pos);
    let bc = chunk_coords(block_pos);
    (bc[0] - pc[0]).abs() <= radius && (bc[1] - pc[1]).abs() <= radius
}

/// Effective expulsion chunk radius (clamped by `config.expulsion_pylon_max_radius`).
pub fn effective_expulsion_radius(range_chunks: u8, config: &PylonConfig) -> i32 {
    let requested = (i32::from(range_chunks) - 1) / 2;
    requested.min(i32::from(config.expulsion_pylon_max_radius))
}

/// True if `pylon_pos` is within the protected world spawn radius.
pub fn is_too_close_to_world_spawn(
    pylon_pos: [i32; 3],
    spawn_pos: [i32; 3],
    spawn_radius: u32,
) -> bool {
    let r = spawn_radius as i32;
    (pylon_pos[0] - spawn_pos[0]).abs() <= r && (pylon_pos[2] - spawn_pos[2]).abs() <= r
}

/// True if an Expulsion Pylon's effective chunk area intersects the protected world spawn box
/// (matches upstream `ExpulsionPylonTile.isAllowedLocation()`).
pub fn expulsion_area_intersects_spawn(
    pylon_pos: [i32; 3],
    range_chunks: u8,
    spawn_pos: [i32; 3],
    game_rule_spawn_radius: u32,
    config: &PylonConfig,
) -> bool {
    let radius = effective_expulsion_radius(range_chunks, config);
    let pc = chunk_coords(pylon_pos);
    let p_min_x = (pc[0] - radius) * 16;
    let p_max_x = (pc[0] + radius + 1) * 16;
    let p_min_z = (pc[1] - radius) * 16;
    let p_max_z = (pc[1] + radius + 1) * 16;

    let inflate = game_rule_spawn_radius.max(config.expulsion_world_spawn_radius) as i32;
    let s_min_x = spawn_pos[0] - inflate;
    let s_max_x = spawn_pos[0] + 1 + inflate;
    let s_min_z = spawn_pos[2] - inflate;
    let s_max_z = spawn_pos[2] + 1 + inflate;

    p_min_x < s_max_x && p_max_x > s_min_x && p_min_z < s_max_z && p_max_z > s_min_z
}

/// Compute a safe destination just outside the Expulsion Pylon's active chunk boundary.
pub fn expulsion_destination(
    pylon_pos: [i32; 3],
    player_pos: [f64; 3],
    range_chunks: u8,
    config: &PylonConfig,
) -> [f64; 3] {
    let radius = effective_expulsion_radius(range_chunks, config);
    let pc = chunk_coords(pylon_pos);
    let min_x = f64::from((pc[0] - radius) * 16);
    let max_x = f64::from((pc[0] + radius + 1) * 16);
    let min_z = f64::from((pc[1] - radius) * 16);
    let max_z = f64::from((pc[1] + radius + 1) * 16);

    let d_west = (player_pos[0] - min_x).abs();
    let d_east = (max_x - player_pos[0]).abs();
    let d_north = (player_pos[2] - min_z).abs();
    let d_south = (max_z - player_pos[2]).abs();

    let min_d = d_west.min(d_east).min(d_north).min(d_south);
    let pad = 1.5;
    if (min_d - d_west).abs() < f64::EPSILON {
        [min_x - pad, player_pos[1], player_pos[2]]
    } else if (min_d - d_east).abs() < f64::EPSILON {
        [max_x + pad, player_pos[1], player_pos[2]]
    } else if (min_d - d_north).abs() < f64::EPSILON {
        [player_pos[0], player_pos[1], min_z - pad]
    } else {
        [player_pos[0], player_pos[1], max_z + pad]
    }
}

/// Return true if `actor` may open, configure, dye, or break a pylon owned by `owner`.
/// Server operators (permission level >= 2) always have access.
pub const fn can_access_pylon(owner: u128, actor: u128, actor_perm_level: u8) -> bool {
    owner == 0 || owner == actor || actor_perm_level >= 2
}

/// Return true if `actor` is allowed inside an Expulsion Pylon (owner, OP, or whitelisted).
pub fn is_expulsion_whitelisted(
    owner: u128,
    actor: u128,
    actor_name: &str,
    actor_perm_level: u8,
    whitelist: &[PlayerFilterData],
) -> bool {
    if can_access_pylon(owner, actor, actor_perm_level) {
        return true;
    }
    let actor_uuid = format!("{actor:032x}");
    let actor_uuid_hyphen = format_uuid_hyphenated(actor);
    whitelist.iter().any(|w| {
        w.uuid.eq_ignore_ascii_case(&actor_uuid)
            || w.uuid.eq_ignore_ascii_case(&actor_uuid_hyphen)
            || (!actor_name.is_empty() && w.name.eq_ignore_ascii_case(actor_name))
    })
}

/// Format a `u128` UUID as standard lowercase hyphenated 8-4-4-4-12 hex.
pub fn format_uuid_hyphenated(uuid: u128) -> String {
    let h = format!("{uuid:032x}");
    format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}

/// True if the Harvester Pylon requires a hoe tool (matches upstream: power mode disables tool req).
pub const fn effective_requires_tool(config: &PylonConfig) -> bool {
    !config.harvester_requires_power && config.harvester_requires_tool
}

/// Vertical plane scanned by a Harvester Pylon: `y + 1` when waterlogged, `y` otherwise.
pub const fn harvester_scan_y(pylon_y: i32, waterlogged: bool) -> i32 {
    if waterlogged { pylon_y + 1 } else { pylon_y }
}

/// Harvester work area block positions on the crop plane (`y = pylon_pos[1]`),
/// matching a square of width `range_blocks` (3, 5, 7, or 9).
pub fn harvester_scan_positions(pylon_pos: [i32; 3], range_blocks: u8) -> Vec<[i32; 3]> {
    harvester_scan_positions_for_state(pylon_pos, range_blocks, false)
}

/// Harvester work area block positions accounting for waterlogging (`y + 1` when waterlogged).
pub fn harvester_scan_positions_for_state(
    pylon_pos: [i32; 3],
    range_blocks: u8,
    waterlogged: bool,
) -> Vec<[i32; 3]> {
    let radius = (i32::from(range_blocks) - 1) / 2;
    let scan_y = harvester_scan_y(pylon_pos[1], waterlogged);
    let mut out = Vec::with_capacity((range_blocks as usize) * (range_blocks as usize));
    for dx in -radius..=radius {
        for dz in -radius..=radius {
            if !waterlogged && dx == 0 && dz == 0 {
                continue;
            }
            out.push([pylon_pos[0] + dx, scan_y, pylon_pos[2] + dz]);
        }
    }
    out
}

/// Definition of a harvestable crop rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CropRule {
    pub block_id: String,
    pub max_age: u8,
    pub reset_age: u8,
    pub drop_item: String,
    pub drop_count: u32,
}

/// Built-in crop rules matching vanilla crops + Pylons' built-in `pylons:harvesting` recipes.
pub fn default_crop_rules() -> Vec<CropRule> {
    vec![
        CropRule {
            block_id: "minecraft:wheat".into(),
            max_age: 7,
            reset_age: 0,
            drop_item: "minecraft:wheat".into(),
            drop_count: 1,
        },
        CropRule {
            block_id: "minecraft:carrots".into(),
            max_age: 7,
            reset_age: 0,
            drop_item: "minecraft:carrot".into(),
            drop_count: 3,
        },
        CropRule {
            block_id: "minecraft:potatoes".into(),
            max_age: 7,
            reset_age: 0,
            drop_item: "minecraft:potato".into(),
            drop_count: 3,
        },
        CropRule {
            block_id: "minecraft:beetroots".into(),
            max_age: 3,
            reset_age: 0,
            drop_item: "minecraft:beetroot".into(),
            drop_count: 1,
        },
        CropRule {
            block_id: "minecraft:nether_wart".into(),
            max_age: 3,
            reset_age: 0,
            drop_item: "minecraft:nether_wart".into(),
            drop_count: 3,
        },
        CropRule {
            block_id: "minecraft:sweet_berry_bush".into(),
            max_age: 3,
            reset_age: 1,
            drop_item: "minecraft:sweet_berries".into(),
            drop_count: 2,
        },
        CropRule {
            block_id: "minecraft:cocoa".into(),
            max_age: 2,
            reset_age: 0,
            drop_item: "minecraft:cocoa_beans".into(),
            drop_count: 3,
        },
    ]
}

/// Look up a crop rule by block ID.
pub fn find_crop_rule<'a>(rules: &'a [CropRule], block_id: &str) -> Option<&'a CropRule> {
    rules.iter().find(|r| r.block_id == block_id)
}

/// True if an item ID is a vanilla or common hoe tool.
pub fn is_hoe_item(item_id: &str) -> bool {
    item_id.ends_with("_hoe")
}

/// Map a vanilla dye item ID to its RGB tint color (matches MC DyeColor texture RGB).
pub fn dye_color_from_item(item_id: &str) -> Option<u32> {
    match item_id {
        "minecraft:white_dye" => Some(0xF9FFFE),
        "minecraft:orange_dye" => Some(0xF9801D),
        "minecraft:magenta_dye" => Some(0xC74EBD),
        "minecraft:light_blue_dye" => Some(0x3AB3DA),
        "minecraft:yellow_dye" => Some(0xFED83D),
        "minecraft:lime_dye" => Some(0x80C71F),
        "minecraft:pink_dye" => Some(0xF38BAA),
        "minecraft:gray_dye" => Some(0x474F52),
        "minecraft:light_gray_dye" => Some(0x9D9D97),
        "minecraft:cyan_dye" => Some(0x169C9C),
        "minecraft:purple_dye" => Some(0x8932B8),
        "minecraft:blue_dye" => Some(0x3C44AA),
        "minecraft:brown_dye" => Some(0x835432),
        "minecraft:green_dye" => Some(0x5E7C16),
        "minecraft:red_dye" => Some(0xB02E26),
        "minecraft:black_dye" => Some(0x1D1D21),
        _ => None,
    }
}

/// Persistent in-memory state of one placed pylon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PylonRecord {
    pub dimension: String,
    pub pos: [i32; 3],
    pub kind: PylonKind,
    pub owner: u128,
    pub owner_name: String,
    pub user_enabled: bool,
    pub redstone_powered: bool,
    pub range: PylonRange,
    pub color: u32,
    pub player_filters: Vec<PlayerFilterData>,
    pub mob_filters: Vec<MobFilterData>,
    pub block_filters: Vec<BlockFilterData>,
    pub potion_filters: Vec<PotionFilterData>,
    pub has_lifeless: bool,
    pub energy: u32,
    pub status: HarvesterStatus,
}

impl PylonRecord {
    pub fn new(
        dimension: impl Into<String>,
        pos: [i32; 3],
        kind: PylonKind,
        owner: u128,
        owner_name: impl Into<String>,
    ) -> Self {
        Self {
            dimension: dimension.into(),
            pos,
            kind,
            owner,
            owner_name: owner_name.into(),
            user_enabled: true,
            redstone_powered: false,
            range: kind.default_range(),
            color: kind.default_color(),
            player_filters: Vec::new(),
            mob_filters: Vec::new(),
            block_filters: Vec::new(),
            potion_filters: Vec::new(),
            has_lifeless: false,
            energy: 0,
            status: HarvesterStatus::Working,
        }
    }

    /// True if both the owner toggle and redstone allow operation.
    pub fn is_active(&self) -> bool {
        self.user_enabled && !self.redstone_powered && self.owner != 0
    }

    /// Total number of filter cards stored in this pylon.
    pub fn filter_count(&self) -> usize {
        self.player_filters.len()
            + self.mob_filters.len()
            + self.block_filters.len()
            + self.potion_filters.len()
            + usize::from(self.has_lifeless)
    }

    /// Human-readable one-line status summary.
    pub fn summary(&self) -> String {
        let state = if !self.user_enabled {
            "paused"
        } else if self.redstone_powered {
            "redstone-disabled"
        } else {
            "active"
        };
        let range_str = if self.kind == PylonKind::Interdiction && self.has_lifeless {
            format!("{}x{} chunks (lifeless)", LIFELESS_CHUNK_RANGE, LIFELESS_CHUNK_RANGE)
        } else if self.kind.uses_chunk_range() {
            format!("{}x{} chunks", self.range.get(), self.range.get())
        } else if self.kind == PylonKind::Harvester {
            format!("{}x{} blocks", self.range.get(), self.range.get())
        } else {
            "global".into()
        };
        format!(
            "{} @ ({},{},{}) [{}] owner={} range={} filters={}/{} color=#{:06X}",
            self.kind.display_name(),
            self.pos[0],
            self.pos[1],
            self.pos[2],
            state,
            if self.owner_name.is_empty() { "unknown" } else { &self.owner_name },
            range_str,
            self.filter_count(),
            PYLON_SLOTS,
            self.color
        )
    }

    pub fn add_player_filter(&mut self, data: PlayerFilterData) -> Result<(), &'static str> {
        if !self.kind.accepts_filter(FilterKind::Player) {
            return Err("This pylon does not accept Player Filters.");
        }
        if self.filter_count() >= PYLON_SLOTS {
            return Err("Pylon filter slots are full (9/9).");
        }
        if self.player_filters.iter().any(|p| p.uuid == data.uuid && p.name == data.name) {
            return Err("That player is already whitelisted.");
        }
        self.player_filters.push(data);
        Ok(())
    }

    pub fn add_mob_filter(&mut self, data: MobFilterData) -> Result<(), &'static str> {
        if !self.kind.accepts_filter(FilterKind::Mob) {
            return Err("This pylon does not accept Mob Filters.");
        }
        if self.filter_count() >= PYLON_SLOTS {
            return Err("Pylon filter slots are full (9/9).");
        }
        if self.mob_filters.iter().any(|m| m.entity_id == data.entity_id) {
            return Err("That mob is already in this pylon.");
        }
        self.mob_filters.push(data);
        Ok(())
    }

    pub fn add_block_filter(&mut self, data: BlockFilterData) -> Result<(), &'static str> {
        if !self.kind.accepts_filter(FilterKind::Block) {
            return Err("This pylon does not accept Block Filters.");
        }
        if self.filter_count() >= PYLON_SLOTS {
            return Err("Pylon filter slots are full (9/9).");
        }
        if self.block_filters.iter().any(|b| b.block_id == data.block_id) {
            return Err("That block is already protected in this pylon.");
        }
        self.block_filters.push(data);
        Ok(())
    }

    pub fn add_potion_filter(
        &mut self,
        data: PotionFilterData,
        config: &PylonConfig,
    ) -> Result<(), &'static str> {
        if !self.kind.accepts_filter(FilterKind::Potion) {
            return Err("This pylon does not accept Potion Filters.");
        }
        if !data.is_activated(config) {
            return Err("Potion Filter is not activated yet (needs full duration).");
        }
        if !is_effect_allowed(&data.effect_id, config) {
            return Err("That potion effect is disallowed by config.");
        }
        if self.filter_count() >= PYLON_SLOTS {
            return Err("Pylon filter slots are full (9/9).");
        }
        if self.potion_filters.iter().any(|p| p.effect_id == data.effect_id) {
            return Err("That effect is already active in this pylon.");
        }
        self.potion_filters.push(data);
        Ok(())
    }

    pub fn add_lifeless_filter(&mut self) -> Result<(), &'static str> {
        if !self.kind.accepts_filter(FilterKind::Lifeless) {
            return Err("This pylon does not accept Lifeless Filters.");
        }
        if self.has_lifeless {
            return Err("Lifeless Filter is already installed.");
        }
        if self.filter_count() >= PYLON_SLOTS {
            return Err("Pylon filter slots are full (9/9).");
        }
        self.has_lifeless = true;
        Ok(())
    }

    pub fn clear_filters(&mut self) {
        self.player_filters.clear();
        self.mob_filters.clear();
        self.block_filters.clear();
        self.potion_filters.clear();
        self.has_lifeless = false;
    }
}

/// Registry of all placed pylons, deterministically ordered via `BTreeMap`.
#[derive(Debug, Clone, Default)]
pub struct PylonRegistry {
    pub config: PylonConfig,
    pylons: BTreeMap<(String, [i32; 3]), PylonRecord>,
}

impl PylonRegistry {
    pub fn new(config: PylonConfig) -> Self {
        Self { config, pylons: BTreeMap::new() }
    }

    pub fn insert(&mut self, record: PylonRecord) {
        self.pylons.insert((record.dimension.clone(), record.pos), record);
    }

    pub fn remove(&mut self, dimension: &str, pos: [i32; 3]) -> Option<PylonRecord> {
        self.pylons.remove(&(dimension.to_string(), pos))
    }

    pub fn get(&self, dimension: &str, pos: [i32; 3]) -> Option<&PylonRecord> {
        self.pylons.get(&(dimension.to_string(), pos))
    }

    pub fn get_mut(&mut self, dimension: &str, pos: [i32; 3]) -> Option<&mut PylonRecord> {
        self.pylons.get_mut(&(dimension.to_string(), pos))
    }

    pub fn all(&self) -> impl Iterator<Item = &PylonRecord> {
        self.pylons.values()
    }

    pub fn all_mut(&mut self) -> impl Iterator<Item = &mut PylonRecord> {
        self.pylons.values_mut()
    }

    pub fn len(&self) -> usize {
        self.pylons.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pylons.is_empty()
    }

    /// True if any active Interdiction Pylon suppresses this spawn.
    /// - With Lifeless Filter: blocks ALL natural spawns in 25x25 chunks (disables mob filters).
    /// - Without Lifeless Filter: blocks matching mob filters for any spawn in selected range.
    pub fn should_block_spawn(
        &self,
        dimension: &str,
        entity_id: &str,
        pos: [f64; 3],
        is_natural: bool,
    ) -> bool {
        for p in self.pylons.values() {
            if p.kind != PylonKind::Interdiction || !p.is_active() || p.dimension != dimension {
                continue;
            }
            if p.has_lifeless {
                if is_natural && in_chunk_range(p.pos, pos, LIFELESS_CHUNK_RANGE) {
                    return true;
                }
            } else if in_chunk_range(p.pos, pos, p.range.get())
                && p.mob_filters.iter().any(|m| m.entity_id == entity_id)
            {
                return true;
            }
        }
        false
    }

    /// True if an active Protection Pylon owned by `actor` protects the block at `pos`.
    pub fn should_protect_block(
        &self,
        dimension: &str,
        actor: u128,
        block_id: &str,
        pos: [i32; 3],
    ) -> bool {
        self.pylons.values().any(|p| {
            p.kind == PylonKind::Protection
                && p.is_active()
                && p.dimension == dimension
                && p.owner == actor
                && block_in_chunk_range(p.pos, pos, p.range.get())
                && p.block_filters.iter().any(|b| b.block_id == block_id)
        })
    }

    /// True if an active Protection Pylon owned by `actor` protects the entity at `pos`.
    pub fn should_protect_entity(
        &self,
        dimension: &str,
        actor: u128,
        entity_id: &str,
        pos: [f64; 3],
    ) -> bool {
        self.pylons.values().any(|p| {
            p.kind == PylonKind::Protection
                && p.is_active()
                && p.dimension == dimension
                && p.owner == actor
                && in_chunk_range(p.pos, pos, p.range.get())
                && p.mob_filters.iter().any(|m| m.entity_id == entity_id)
        })
    }

    /// True if an Expulsion Pylon at `(dimension, pos)` should be immune to explosions.
    pub fn protects_from_explosion(&self, dimension: &str, pos: [i32; 3]) -> bool {
        if self.config.expulsion_pylon_can_explode {
            return false;
        }
        matches!(self.get(dimension, pos), Some(p) if p.kind == PylonKind::Expulsion)
    }

    /// Collect all activated infusion effects owed to `owner` (effect_id, capped_amp, ticks).
    pub fn active_infusion_effects(&self, owner: u128) -> Vec<(String, u8, i32)> {
        let mut by_effect: BTreeMap<String, u8> = BTreeMap::new();
        for p in self.pylons.values() {
            if p.kind != PylonKind::Infusion || !p.is_active() || p.owner != owner {
                continue;
            }
            for f in &p.potion_filters {
                if !f.is_activated(&self.config) || !is_effect_allowed(&f.effect_id, &self.config) {
                    continue;
                }
                let amp = f.capped_amplifier(&self.config);
                by_effect
                    .entry(f.effect_id.clone())
                    .and_modify(|prev| *prev = (*prev).max(amp))
                    .or_insert(amp);
            }
        }
        let duration_ticks = (self.config.infusion_applied_duration as i32) * 20;
        by_effect
            .into_iter()
            .map(|(effect_id, amp)| (effect_id, amp, duration_ticks))
            .collect()
    }

    /// Choose at most one enabled Infusion Pylon chunk to force-load for an online player.
    pub fn chunkload_target(&self, owner: u128) -> Option<(String, [i32; 2])> {
        if !self.config.infusion_chunkloads {
            return None;
        }
        self.pylons
            .values()
            .find(|p| p.kind == PylonKind::Infusion && p.is_active() && p.owner == owner)
            .map(|p| (p.dimension.clone(), chunk_coords(p.pos)))
    }

    /// Check whether an Expulsion Pylon should expel `actor`, returning the safe destination if so.
    pub fn check_expulsion(
        &self,
        dimension: &str,
        actor: u128,
        actor_name: &str,
        actor_perm_level: u8,
        player_pos: [f64; 3],
    ) -> Option<(String, [f64; 3])> {
        self.check_expulsion_with_spawn(dimension, actor, actor_name, actor_perm_level, player_pos, None)
    }

    /// Check expulsion while enforcing world spawn protection when `world_spawn` is provided
    /// as `(spawn_pos, game_rule_spawn_radius)`.
    pub fn check_expulsion_with_spawn(
        &self,
        dimension: &str,
        actor: u128,
        actor_name: &str,
        actor_perm_level: u8,
        player_pos: [f64; 3],
        world_spawn: Option<([i32; 3], u32)>,
    ) -> Option<(String, [f64; 3])> {
        if !self.config.expulsion_allowed_dimensions.iter().any(|d| d == dimension) {
            return None;
        }
        for p in self.pylons.values() {
            if p.kind != PylonKind::Expulsion || !p.is_active() || p.dimension != dimension {
                continue;
            }
            if let Some((spawn_pos, spawn_radius)) = world_spawn {
                if expulsion_area_intersects_spawn(p.pos, p.range.get(), spawn_pos, spawn_radius, &self.config) {
                    continue;
                }
            }
            let radius_chunks = (effective_expulsion_radius(p.range.get(), &self.config) * 2 + 1) as u8;
            if !in_chunk_range(p.pos, player_pos, radius_chunks) {
                continue;
            }
            if is_expulsion_whitelisted(
                p.owner,
                actor,
                actor_name,
                actor_perm_level,
                &p.player_filters,
            ) {
                continue;
            }
            let dest = expulsion_destination(p.pos, player_pos, p.range.get(), &self.config);
            let owner_label = if p.owner_name.is_empty() {
                "owner".to_string()
            } else {
                p.owner_name.clone()
            };
            return Some((format!("You have been expelled from {owner_label}'s chunk!"), dest));
        }
        None
    }
}

/// Serialize a potion filter to a compact deterministic string (`effect|amp|duration`).
pub fn encode_potion_filter(data: &PotionFilterData) -> String {
    format!("{}|{}|{}", data.effect_id, data.amplifier, data.duration_secs)
}

/// Deserialize a potion filter from `effect|amp|duration`.
pub fn decode_potion_filter(raw: &str) -> Option<PotionFilterData> {
    let mut parts = raw.splitn(3, '|');
    let effect_id = parts.next()?.trim();
    if effect_id.is_empty() {
        return None;
    }
    let amplifier = parts.next()?.parse::<u8>().ok()?;
    let duration_secs = parts.next()?.parse::<u32>().ok()?;
    Some(PotionFilterData {
        effect_id: effect_id.to_string(),
        amplifier,
        duration_secs,
    })
}

/// Format the `/pylons info` summary string.
pub fn info_summary(config: &PylonConfig) -> String {
    format!(
        "Pylons 5.4.2 (Horizon port) | blocks={} filters={} | infusion: min={}s req={}s applied={}s max_amp={} chunkload={} | harvester: delay={}t tool={} power={}",
        PylonKind::ALL.len(),
        FilterKind::ALL.len(),
        config.infusion_minimum_duration,
        config.infusion_required_duration,
        config.infusion_applied_duration,
        config.infusion_maximum_potency,
        config.infusion_chunkloads,
        config.harvester_work_delay,
        config.harvester_requires_tool,
        config.harvester_requires_power
    )
}
