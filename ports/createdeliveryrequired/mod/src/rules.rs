//! Pure domain rules and state machines for Create Aeronautics: Delivery Required
//! (`createdeliveryrequired`).
//!
//! Zero Horizon types — unit-tested directly in `tests/logic/`.

use std::collections::BTreeMap;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "createdeliveryrequired";

/// All block identifiers declared by this mod (without namespace).
pub const BLOCK_NAMES: [&str; 5] = [
    "contractor",
    "market",
    "p2p_terminal",
    "p2p_link",
    "admin_market",
];

/// Full namespaced block IDs.
pub const BLOCK_CONTRACTOR: &str = "createdeliveryrequired:contractor";
pub const BLOCK_MARKET: &str = "createdeliveryrequired:market";
pub const BLOCK_P2P_TERMINAL: &str = "createdeliveryrequired:p2p_terminal";
pub const BLOCK_P2P_LINK: &str = "createdeliveryrequired:p2p_link";
pub const BLOCK_ADMIN_MARKET: &str = "createdeliveryrequired:admin_market";

/// All standalone (non-block) item identifiers declared by this mod (without namespace).
pub const STANDALONE_ITEM_NAMES: [&str; 2] = ["delivery_marker", "numismatics_monocle"];

/// Full namespaced standalone item IDs.
pub const ITEM_DELIVERY_MARKER: &str = "createdeliveryrequired:delivery_marker";
pub const ITEM_NUMISMATICS_MONOCLE: &str = "createdeliveryrequired:numismatics_monocle";

/// Default potion IDs included in upstream pricing lookup.
pub const DEFAULT_POTION_IDS: [&str; 7] = [
    "healing",
    "regeneration",
    "swiftness",
    "strength",
    "fire_resistance",
    "night_vision",
    "water_breathing",
];

/// Number of contractor ranks (0..=6, displayed as Rank 1..=7).
pub const RANK_COUNT: usize = 7;
/// Minimum contract star rating.
pub const MIN_RATING: i32 = 1;
/// Maximum contract star rating.
pub const MAX_RATING: i32 = 5;
/// Upstream star rating weights for 1★..=5★ (sum = 100).
pub const STAR_WEIGHTS: [i32; 5] = [15, 25, 30, 20, 10];
/// Span count for rank+rating interpolation: `(7 - 1) * 5 + (5 - 1) = 34`.
pub const RANK_SPAN_COUNT: i32 = 34;

/// Ticks per real-time second in Minecraft.
pub const TICKS_PER_SECOND: u64 = 20;
/// Ticks per real-time minute in Minecraft.
pub const TICKS_PER_MINUTE: u64 = 20 * 60;

/// Validate a namespaced or local lowercase identifier.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':' | b'/'))
}

// ---------------------------------------------------------------------------
// Currency / Numismatics-compatible coin denominations
// ---------------------------------------------------------------------------

/// Coin denomination in descending spur value (matching upstream `DeliveryPayout`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoinDenomination {
    pub path: &'static str,
    pub value_spurs: u32,
}

/// Ordered descending from Sun (4096) down to Spur (1).
pub const COINS: [CoinDenomination; 6] = [
    CoinDenomination { path: "sun", value_spurs: 4096 },
    CoinDenomination { path: "crown", value_spurs: 512 },
    CoinDenomination { path: "cog", value_spurs: 64 },
    CoinDenomination { path: "sprocket", value_spurs: 16 },
    CoinDenomination { path: "bevel", value_spurs: 8 },
    CoinDenomination { path: "spur", value_spurs: 1 },
];

/// A stack count of one coin denomination.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoinStack {
    pub path: &'static str,
    pub value_spurs: u32,
    pub count: u32,
}

/// Greedily break `spurs` into descending coin denominations (matching upstream payout logic).
pub fn break_down_spurs(mut spurs: u32) -> Vec<CoinStack> {
    let mut out = Vec::new();
    for coin in COINS {
        if spurs >= coin.value_spurs {
            let count = spurs / coin.value_spurs;
            spurs %= coin.value_spurs;
            out.push(CoinStack {
                path: coin.path,
                value_spurs: coin.value_spurs,
                count,
            });
        }
    }
    out
}

/// Total spur value of a slice of coin stacks.
pub fn total_spurs(stacks: &[CoinStack]) -> u64 {
    stacks.iter().map(|s| u64::from(s.value_spurs) * u64::from(s.count)).sum()
}

/// Format a spur amount with coin breakdown (e.g. `"577sp (1 crown, 1 cog, 1 spur)"`).
pub fn format_spurs(spurs: u32) -> String {
    if spurs == 0 {
        return "0sp".to_string();
    }
    let parts: Vec<String> = break_down_spurs(spurs)
        .into_iter()
        .map(|s| format!("{} {}", s.count, s.path))
        .collect();
    format!("{spurs}sp ({})", parts.join(", "))
}

// ---------------------------------------------------------------------------
// Server Configuration (exact defaults from Config.java)
// ---------------------------------------------------------------------------

/// Runtime server config matching upstream `Config.java` defaults and ranges.
#[derive(Debug, Clone, PartialEq)]
pub struct DeliveryConfig {
    pub contractor_offer_refresh_minutes: i32,
    pub generated_contract_offer_count: i32,
    pub generated_contract_min_distance_blocks: i32,
    pub generated_contract_max_distance_blocks: i32,
    pub contract_min_time_minutes: i32,
    pub contract_max_time_minutes: i32,
    pub demand_budget_spurs: i32,
    pub contract_price_multiplier: f64,
    pub contract_star_bonus_max_percent: f64,
    pub contract_rank_bonus_max_percent: f64,
    pub star_distance_min_multiplier: f64,
    pub star_distance_max_multiplier: f64,
    pub minimum_delivery_storage_block_count: i32,
    pub minimum_delivery_fluid_tank_block_count: i32,

    pub market_offer_refresh_minutes: i32,
    pub generated_market_offer_count: i32,
    pub generated_market_min_distance_blocks: i32,
    pub generated_market_max_distance_blocks: i32,
    pub market_max_payload: i32,
    pub market_price_multiplier: f64,
    pub market_max_discount_percent: f64,

    pub p2p_listing_supply_timeout_minutes: i32,
    pub p2p_request_zone_radius: i32,
    pub p2p_listing_pickup_distance_blocks: i32,

    pub rank_2_xp: i32,
    pub rank_3_xp: i32,
    pub rank_4_xp: i32,
    pub rank_5_xp: i32,
    pub rank_6_xp: i32,
    pub rank_7_xp: i32,
    pub rank_xp_base: i32,
    pub rank_xp_per_star: f64,
    pub rank_xp_per_100_blocks: f64,
    pub rank_xp_per_remaining_minute: f64,
    pub rank_xp_per_delivered_item: f64,
}

impl Default for DeliveryConfig {
    fn default() -> Self {
        Self {
            contractor_offer_refresh_minutes: 30,
            generated_contract_offer_count: 10,
            generated_contract_min_distance_blocks: 500,
            generated_contract_max_distance_blocks: 800,
            contract_min_time_minutes: 60,
            contract_max_time_minutes: 120,
            demand_budget_spurs: 1_000_000,
            contract_price_multiplier: 1.0,
            contract_star_bonus_max_percent: 10.0,
            contract_rank_bonus_max_percent: 10.0,
            star_distance_min_multiplier: 1.0,
            star_distance_max_multiplier: 2.0,
            minimum_delivery_storage_block_count: 0,
            minimum_delivery_fluid_tank_block_count: 0,

            market_offer_refresh_minutes: 30,
            generated_market_offer_count: 6,
            generated_market_min_distance_blocks: 300,
            generated_market_max_distance_blocks: 500,
            market_max_payload: 103_680,
            market_price_multiplier: 3.0,
            market_max_discount_percent: 10.0,

            p2p_listing_supply_timeout_minutes: 10,
            p2p_request_zone_radius: 4,
            p2p_listing_pickup_distance_blocks: 256,

            rank_2_xp: 100,
            rank_3_xp: 250,
            rank_4_xp: 500,
            rank_5_xp: 900,
            rank_6_xp: 1400,
            rank_7_xp: 2200,
            rank_xp_base: 0,
            rank_xp_per_star: 20.0,
            rank_xp_per_100_blocks: 10.0,
            rank_xp_per_remaining_minute: 2.0,
            rank_xp_per_delivered_item: 1.0,
        }
    }
}

impl DeliveryConfig {
    /// All supported `/cadr admin config` key names.
    pub const KEYS: [&'static str; 35] = [
        "contractorOfferRefreshMinutes",
        "generatedContractOfferCount",
        "generatedContractMinDistanceBlocks",
        "generatedContractMaxDistanceBlocks",
        "contractMinTimeMinutes",
        "contractMaxTimeMinutes",
        "demandBudgetSpurs",
        "contractPriceMultiplier",
        "contractStarBonusMaxPercent",
        "contractRankBonusMaxPercent",
        "starDistanceMinMultiplier",
        "starDistanceMaxMultiplier",
        "minimumDeliveryStorageBlockCount",
        "minimumDeliveryFluidTankBlockCount",
        "marketOfferRefreshMinutes",
        "generatedMarketOfferCount",
        "generatedMarketMinDistanceBlocks",
        "generatedMarketMaxDistanceBlocks",
        "marketMaxPayload",
        "marketPriceMultiplier",
        "marketMaxDiscountPercent",
        "p2pListingSupplyTimeoutMinutes",
        "p2pRequestZoneRadius",
        "p2pListingPickupDistanceBlocks",
        "rank2Xp",
        "rank3Xp",
        "rank4Xp",
        "rank5Xp",
        "rank6Xp",
        "rank7Xp",
        "rankXpBase",
        "rankXpPerStar",
        "rankXpPer100Blocks",
        "rankXpPerRemainingMinute",
        "rankXpPerDeliveredItem",
    ];

    /// Read a config value by key as a formatted string.
    pub fn get(&self, key: &str) -> Option<String> {
        let s = match key {
            "contractorOfferRefreshMinutes" => self.contractor_offer_refresh_minutes.to_string(),
            "generatedContractOfferCount" => self.generated_contract_offer_count.to_string(),
            "generatedContractMinDistanceBlocks" => self.generated_contract_min_distance_blocks.to_string(),
            "generatedContractMaxDistanceBlocks" => self.generated_contract_max_distance_blocks.to_string(),
            "contractMinTimeMinutes" => self.contract_min_time_minutes.to_string(),
            "contractMaxTimeMinutes" => self.contract_max_time_minutes.to_string(),
            "demandBudgetSpurs" => self.demand_budget_spurs.to_string(),
            "contractPriceMultiplier" => format!("{:.2}", self.contract_price_multiplier),
            "contractStarBonusMaxPercent" => format!("{:.2}", self.contract_star_bonus_max_percent),
            "contractRankBonusMaxPercent" => format!("{:.2}", self.contract_rank_bonus_max_percent),
            "starDistanceMinMultiplier" => format!("{:.2}", self.star_distance_min_multiplier),
            "starDistanceMaxMultiplier" => format!("{:.2}", self.star_distance_max_multiplier),
            "minimumDeliveryStorageBlockCount" => self.minimum_delivery_storage_block_count.to_string(),
            "minimumDeliveryFluidTankBlockCount" => self.minimum_delivery_fluid_tank_block_count.to_string(),
            "marketOfferRefreshMinutes" => self.market_offer_refresh_minutes.to_string(),
            "generatedMarketOfferCount" => self.generated_market_offer_count.to_string(),
            "generatedMarketMinDistanceBlocks" => self.generated_market_min_distance_blocks.to_string(),
            "generatedMarketMaxDistanceBlocks" => self.generated_market_max_distance_blocks.to_string(),
            "marketMaxPayload" => self.market_max_payload.to_string(),
            "marketPriceMultiplier" => format!("{:.2}", self.market_price_multiplier),
            "marketMaxDiscountPercent" => format!("{:.2}", self.market_max_discount_percent),
            "p2pListingSupplyTimeoutMinutes" => self.p2p_listing_supply_timeout_minutes.to_string(),
            "p2pRequestZoneRadius" => self.p2p_request_zone_radius.to_string(),
            "p2pListingPickupDistanceBlocks" => self.p2p_listing_pickup_distance_blocks.to_string(),
            "rank2Xp" => self.rank_2_xp.to_string(),
            "rank3Xp" => self.rank_3_xp.to_string(),
            "rank4Xp" => self.rank_4_xp.to_string(),
            "rank5Xp" => self.rank_5_xp.to_string(),
            "rank6Xp" => self.rank_6_xp.to_string(),
            "rank7Xp" => self.rank_7_xp.to_string(),
            "rankXpBase" => self.rank_xp_base.to_string(),
            "rankXpPerStar" => format!("{:.2}", self.rank_xp_per_star),
            "rankXpPer100Blocks" => format!("{:.2}", self.rank_xp_per_100_blocks),
            "rankXpPerRemainingMinute" => format!("{:.2}", self.rank_xp_per_remaining_minute),
            "rankXpPerDeliveredItem" => format!("{:.2}", self.rank_xp_per_delivered_item),
            _ => return None,
        };
        Some(s)
    }

    /// Update a config value with upstream range clamping/validation.
    pub fn set(&mut self, key: &str, raw: &str) -> Result<String, String> {
        let parse_i = |min: i32, max: i32| -> Result<i32, String> {
            let v: i32 = raw.parse().map_err(|_| format!("invalid integer '{raw}' for {key}"))?;
            if v < min || v > max {
                return Err(format!("{key} must be in [{min}, {max}]"));
            }
            Ok(v)
        };
        let parse_f = |min: f64, max: f64| -> Result<f64, String> {
            let v: f64 = raw.parse().map_err(|_| format!("invalid number '{raw}' for {key}"))?;
            if !v.is_finite() || v < min || v > max {
                return Err(format!("{key} must be in [{min}, {max}]"));
            }
            Ok(v)
        };
        match key {
            "contractorOfferRefreshMinutes" => self.contractor_offer_refresh_minutes = parse_i(1, 1440)?,
            "generatedContractOfferCount" => self.generated_contract_offer_count = parse_i(1, 32)?,
            "generatedContractMinDistanceBlocks" => self.generated_contract_min_distance_blocks = parse_i(1, 1_000_000)?,
            "generatedContractMaxDistanceBlocks" => self.generated_contract_max_distance_blocks = parse_i(1, 1_000_000)?,
            "contractMinTimeMinutes" => self.contract_min_time_minutes = parse_i(1, 1440)?,
            "contractMaxTimeMinutes" => self.contract_max_time_minutes = parse_i(1, 1440)?,
            "demandBudgetSpurs" => self.demand_budget_spurs = parse_i(1, i32::MAX)?,
            "contractPriceMultiplier" => self.contract_price_multiplier = parse_f(0.0, 1000.0)?,
            "contractStarBonusMaxPercent" => self.contract_star_bonus_max_percent = parse_f(0.0, 100.0)?,
            "contractRankBonusMaxPercent" => self.contract_rank_bonus_max_percent = parse_f(0.0, 100.0)?,
            "starDistanceMinMultiplier" => self.star_distance_min_multiplier = parse_f(0.05, 10.0)?,
            "starDistanceMaxMultiplier" => self.star_distance_max_multiplier = parse_f(0.05, 10.0)?,
            "minimumDeliveryStorageBlockCount" => self.minimum_delivery_storage_block_count = parse_i(0, 1_000_000)?,
            "minimumDeliveryFluidTankBlockCount" => self.minimum_delivery_fluid_tank_block_count = parse_i(0, 1_000_000)?,
            "marketOfferRefreshMinutes" => self.market_offer_refresh_minutes = parse_i(1, 1440)?,
            "generatedMarketOfferCount" => self.generated_market_offer_count = parse_i(1, 32)?,
            "generatedMarketMinDistanceBlocks" => self.generated_market_min_distance_blocks = parse_i(1, 1_000_000)?,
            "generatedMarketMaxDistanceBlocks" => self.generated_market_max_distance_blocks = parse_i(1, 1_000_000)?,
            "marketMaxPayload" => self.market_max_payload = parse_i(1, 103_680)?,
            "marketPriceMultiplier" => self.market_price_multiplier = parse_f(0.0, 1000.0)?,
            "marketMaxDiscountPercent" => self.market_max_discount_percent = parse_f(0.0, 100.0)?,
            "p2pListingSupplyTimeoutMinutes" => self.p2p_listing_supply_timeout_minutes = parse_i(1, 1440)?,
            "p2pRequestZoneRadius" => self.p2p_request_zone_radius = parse_i(1, 64)?,
            "p2pListingPickupDistanceBlocks" => self.p2p_listing_pickup_distance_blocks = parse_i(1, 1_000_000)?,
            "rank2Xp" => self.rank_2_xp = parse_i(1, 1_000_000)?,
            "rank3Xp" => self.rank_3_xp = parse_i(1, 1_000_000)?,
            "rank4Xp" => self.rank_4_xp = parse_i(1, 1_000_000)?,
            "rank5Xp" => self.rank_5_xp = parse_i(1, 1_000_000)?,
            "rank6Xp" => self.rank_6_xp = parse_i(1, 1_000_000)?,
            "rank7Xp" => self.rank_7_xp = parse_i(1, 1_000_000)?,
            "rankXpBase" => self.rank_xp_base = parse_i(0, 1_000_000)?,
            "rankXpPerStar" => self.rank_xp_per_star = parse_f(0.0, 1_000_000.0)?,
            "rankXpPer100Blocks" => self.rank_xp_per_100_blocks = parse_f(0.0, 1_000_000.0)?,
            "rankXpPerRemainingMinute" => self.rank_xp_per_remaining_minute = parse_f(0.0, 1_000_000.0)?,
            "rankXpPerDeliveredItem" => self.rank_xp_per_delivered_item = parse_f(0.0, 1_000_000.0)?,
            _ => return Err(format!("unknown config key '{key}'")),
        }
        Ok(self.get(key).unwrap_or_default())
    }
}

// ---------------------------------------------------------------------------
// Contractor Rank & Star Rating Math (exact port of ContractRank.java)
// ---------------------------------------------------------------------------

pub fn clamp_rank_index(rank_index: i32) -> i32 {
    rank_index.clamp(0, (RANK_COUNT as i32) - 1)
}

pub fn clamp_rating(rating: i32) -> i32 {
    rating.clamp(MIN_RATING, MAX_RATING)
}

pub fn is_max_rank(rank_index: i32) -> bool {
    clamp_rank_index(rank_index) >= (RANK_COUNT as i32) - 1
}

/// XP required to advance out of `rank_index` (0=Rank 1 -> Rank 2 ... 5=Rank 6 -> Rank 7).
pub fn next_rank_xp(rank_index: i32, cfg: &DeliveryConfig) -> i32 {
    match clamp_rank_index(rank_index) {
        0 => cfg.rank_2_xp,
        1 => cfg.rank_3_xp,
        2 => cfg.rank_4_xp,
        3 => cfg.rank_5_xp,
        4 => cfg.rank_6_xp,
        _ => cfg.rank_7_xp,
    }
}

/// Deterministic weighted rating selection matching `STAR_WEIGHTS = [15, 25, 30, 20, 10]`.
pub fn weighted_rating(roll: u64) -> i32 {
    let total: i32 = STAR_WEIGHTS.iter().sum();
    let mut pick = (roll % total as u64) as i32;
    for (idx, weight) in STAR_WEIGHTS.iter().enumerate() {
        if pick < *weight {
            return (idx as i32) + 1;
        }
        pick -= *weight;
    }
    MAX_RATING
}

fn rank_progress_index(rank_index: i32, rating: i32) -> i32 {
    clamp_rank_index(rank_index) * 5 + (clamp_rating(rating) - 1)
}

fn rank_progress(rank_index: i32) -> f64 {
    f64::from(clamp_rank_index(rank_index)) / f64::from((RANK_COUNT as i32) - 1)
}

fn rating_progress(rating: i32) -> f64 {
    f64::from(clamp_rating(rating) - 1) / 4.0
}

fn lerp_int(a: i32, b: i32, step: i32, span: i32) -> i32 {
    if span <= 0 {
        return b.max(1);
    }
    let t = f64::from(step.clamp(0, span)) / f64::from(span);
    ((f64::from(a) + f64::from(b - a) * t).round() as i32).max(1)
}

/// Contract time limit in minutes, linearly interpolated across rank+rating (span = 34).
pub fn contract_time_limit_minutes(rank_index: i32, rating: i32, cfg: &DeliveryConfig) -> i32 {
    lerp_int(
        cfg.contract_min_time_minutes,
        cfg.contract_max_time_minutes,
        rank_progress_index(rank_index, rating),
        RANK_SPAN_COUNT,
    )
}

/// Reward multiplier from contract star rating (`1.0 ..= 1.0 + max_pct / 100`).
pub fn star_reward_bonus_multiplier(rating: i32, cfg: &DeliveryConfig) -> f64 {
    1.0 + (cfg.contract_star_bonus_max_percent * rating_progress(rating)) / 100.0
}

/// Reward multiplier from player contractor rank (`1.0 ..= 1.0 + max_pct / 100`).
pub fn rank_reward_bonus_multiplier(rank_index: i32, cfg: &DeliveryConfig) -> f64 {
    1.0 + (cfg.contract_rank_bonus_max_percent * rank_progress(rank_index)) / 100.0
}

/// Bulk market discount multiplier (`1.0` at amount=1 down to `1.0 - max_pct / 100` at max).
pub fn market_discount_multiplier(amount: i32, max_payload: i32, cfg: &DeliveryConfig) -> f64 {
    let max_p = max_payload.max(1);
    let clamped = amount.clamp(1, max_p);
    let progress = if max_p <= 1 {
        1.0
    } else {
        f64::from(clamped - 1) / f64::from(max_p - 1)
    };
    1.0 - (cfg.market_max_discount_percent * progress) / 100.0
}

/// Distance multiplier for a star rating (interpolated min..max).
pub fn star_distance_multiplier(rating: i32, cfg: &DeliveryConfig) -> f64 {
    let t = rating_progress(rating);
    cfg.star_distance_min_multiplier
        + (cfg.star_distance_max_multiplier - cfg.star_distance_min_multiplier) * t
}

/// Compute star rating 1..=5 from contract parameters (exact port of `ContractRank.contractRating`).
pub fn contract_rating(amount: i32, distance: i32, time_minutes: i32, reward_spurs: i32) -> i32 {
    let mut stars = 1;
    if reward_spurs >= 160 {
        stars += 1;
    }
    if amount >= 32 || distance >= 500 {
        stars += 1;
    }
    if time_minutes > 25 || reward_spurs >= 256 {
        stars += 1;
    }
    if reward_spurs >= 384 || distance >= 1000 {
        stars += 1;
    }
    stars.clamp(MIN_RATING, MAX_RATING)
}

/// Compute XP awarded on contract completion (exact port of `ContractRank.completionXp`).
pub fn completion_xp(
    rating: i32,
    distance_blocks: i32,
    remaining_seconds: i32,
    delivered_items: i32,
    cfg: &DeliveryConfig,
) -> i32 {
    let dist_hundreds = f64::from(distance_blocks.max(0)) / 100.0;
    let rem_minutes = f64::from(remaining_seconds.max(0)) / 60.0;
    let raw = f64::from(cfg.rank_xp_base)
        + f64::from(clamp_rating(rating)) * cfg.rank_xp_per_star
        + dist_hundreds * cfg.rank_xp_per_100_blocks
        + rem_minutes * cfg.rank_xp_per_remaining_minute
        + f64::from(delivered_items.max(0)) * cfg.rank_xp_per_delivered_item;
    (raw.round() as i32).max(0)
}

/// Per-player contractor rank & XP progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RankProgress {
    /// Zero-based rank index (0..=6; UI displays `rank_index + 1`).
    pub rank_index: i32,
    /// XP accumulated within the current rank.
    pub xp: i32,
}

impl RankProgress {
    /// Display rank number (1..=7).
    pub fn display_rank(&self) -> i32 {
        clamp_rank_index(self.rank_index) + 1
    }

    /// Add XP and advance rank(s) as thresholds are crossed. Returns number of ranks gained.
    pub fn add_xp(&mut self, amount: i32, cfg: &DeliveryConfig) -> i32 {
        if amount <= 0 {
            return 0;
        }
        let mut gained = 0;
        self.xp = self.xp.saturating_add(amount);
        while !is_max_rank(self.rank_index) {
            let need = next_rank_xp(self.rank_index, cfg).max(1);
            if self.xp >= need {
                self.xp -= need;
                self.rank_index += 1;
                gained += 1;
            } else {
                break;
            }
        }
        if is_max_rank(self.rank_index) {
            let cap = next_rank_xp(self.rank_index, cfg).max(1);
            if self.xp > cap {
                self.xp = cap;
            }
        }
        gained
    }

    /// Force rank to a 1-based rank number (1..=7), resetting in-rank XP to 0.
    pub fn set_display_rank(&mut self, display_rank: i32) {
        self.rank_index = clamp_rank_index(display_rank - 1);
        self.xp = 0;
    }

    /// Reset back to Rank 1, 0 XP.
    pub fn reset(&mut self) {
        self.rank_index = 0;
        self.xp = 0;
    }
}

// ---------------------------------------------------------------------------
// Item & Fluid Price Table (exact defaults from ContractPricing.java)
// ---------------------------------------------------------------------------

/// Default contract prices (38 entries verbatim from upstream `ContractPricing`).
pub const DEFAULT_CONTRACT_PRICES: [(&str, i32); 38] = [
    ("minecraft:coal", 2),
    ("minecraft:charcoal", 1),
    ("minecraft:redstone", 4),
    ("minecraft:copper_ingot", 6),
    ("minecraft:iron_ingot", 10),
    ("minecraft:gold_ingot", 15),
    ("minecraft:lapis_lazuli", 8),
    ("minecraft:quartz", 10),
    ("minecraft:amethyst_shard", 40),
    ("minecraft:diamond", 100),
    ("minecraft:emerald", 80),
    ("minecraft:netherite_scrap", 100),
    ("minecraft:netherite_ingot", 400),
    ("minecraft:clay_ball", 2),
    ("minecraft:brick", 3),
    ("minecraft:slime_ball", 8),
    ("minecraft:ender_pearl", 20),
    ("minecraft:blaze_rod", 15),
    ("minecraft:leather", 4),
    ("minecraft:string", 2),
    ("minecraft:feather", 2),
    ("minecraft:gunpowder", 10),
    ("minecraft:wheat", 2),
    ("minecraft:bread", 3),
    ("minecraft:paper", 2),
    ("minecraft:sugar", 2),
    ("minecraft:glass", 2),
    ("minecraft:obsidian", 10),
    ("minecraft:glowstone_dust", 6),
    ("minecraft:prismarine_shard", 8),
    ("minecraft:prismarine_crystals", 8),
    ("minecraft:echo_shard", 70),
    ("minecraft:nether_star", 1200),
    ("create:andesite_alloy", 4),
    ("create:precision_mechanism", 60),
    ("create:brass_ingot", 10),
    ("create:brass_sheet", 11),
    ("fluid:minecraft:lava", 1),
];

/// Default market prices (38 entries verbatim from upstream `ContractPricing`).
pub const DEFAULT_MARKET_PRICES: [(&str, i32); 38] = [
    ("minecraft:coal", 2),
    ("minecraft:charcoal", 1),
    ("minecraft:redstone", 4),
    ("minecraft:copper_ingot", 6),
    ("minecraft:iron_ingot", 10),
    ("minecraft:gold_ingot", 15),
    ("minecraft:lapis_lazuli", 8),
    ("minecraft:quartz", 10),
    ("minecraft:amethyst_shard", 40),
    ("minecraft:diamond", 100),
    ("minecraft:emerald", 80),
    ("minecraft:netherite_scrap", 100),
    ("minecraft:netherite_ingot", 400),
    ("minecraft:clay_ball", 2),
    ("minecraft:brick", 3),
    ("minecraft:slime_ball", 8),
    ("minecraft:ender_pearl", 20),
    ("minecraft:blaze_rod", 15),
    ("minecraft:leather", 4),
    ("minecraft:string", 2),
    ("minecraft:feather", 2),
    ("minecraft:gunpowder", 10),
    ("minecraft:wheat", 2),
    ("minecraft:bread", 3),
    ("minecraft:paper", 2),
    ("minecraft:sugar", 2),
    ("minecraft:glass", 2),
    ("minecraft:obsidian", 10),
    ("minecraft:glowstone_dust", 6),
    ("minecraft:prismarine_shard", 8),
    ("minecraft:prismarine_crystals", 8),
    ("minecraft:echo_shard", 70),
    ("minecraft:nether_star", 1200),
    ("create:andesite_alloy", 4),
    ("create:precision_mechanism", 60),
    ("create:brass_ingot", 10),
    ("create:brass_sheet", 11),
    ("fluid:minecraft:lava", 4),
];

/// Vanilla-only subset of priced items available for offer generation in Horizon
/// when `create:*` items are absent.
pub const VANILLA_PRICED_ITEMS: [&str; 33] = [
    "minecraft:coal",
    "minecraft:charcoal",
    "minecraft:redstone",
    "minecraft:copper_ingot",
    "minecraft:iron_ingot",
    "minecraft:gold_ingot",
    "minecraft:lapis_lazuli",
    "minecraft:quartz",
    "minecraft:amethyst_shard",
    "minecraft:diamond",
    "minecraft:emerald",
    "minecraft:netherite_scrap",
    "minecraft:netherite_ingot",
    "minecraft:clay_ball",
    "minecraft:brick",
    "minecraft:slime_ball",
    "minecraft:ender_pearl",
    "minecraft:blaze_rod",
    "minecraft:leather",
    "minecraft:string",
    "minecraft:feather",
    "minecraft:gunpowder",
    "minecraft:wheat",
    "minecraft:bread",
    "minecraft:paper",
    "minecraft:sugar",
    "minecraft:glass",
    "minecraft:obsidian",
    "minecraft:glowstone_dust",
    "minecraft:prismarine_shard",
    "minecraft:prismarine_crystals",
    "minecraft:echo_shard",
    "minecraft:nether_star",
];

/// Editable contract & market price tables.
#[derive(Debug, Clone)]
pub struct PriceTable {
    pub contract: BTreeMap<String, i32>,
    pub market: BTreeMap<String, i32>,
}

impl Default for PriceTable {
    fn default() -> Self {
        Self::with_defaults()
    }
}

impl PriceTable {
    pub fn with_defaults() -> Self {
        Self {
            contract: DEFAULT_CONTRACT_PRICES.iter().map(|(k, v)| ((*k).to_string(), *v)).collect(),
            market: DEFAULT_MARKET_PRICES.iter().map(|(k, v)| ((*k).to_string(), *v)).collect(),
        }
    }

    pub fn reset_defaults(&mut self) {
        *self = Self::with_defaults();
    }

    /// Raw unscaled base contract unit price.
    pub fn base_contract_price(&self, item_id: &str) -> Option<i32> {
        self.contract.get(item_id).copied()
    }

    /// Raw unscaled base market unit price.
    pub fn base_market_price(&self, item_id: &str) -> Option<i32> {
        self.market.get(item_id).copied()
    }

    /// Scaled contract unit price (`round(base * contract_price_multiplier)`).
    pub fn contract_unit_price(&self, item_id: &str, cfg: &DeliveryConfig) -> Option<i32> {
        let base = self.base_contract_price(item_id)?;
        Some(((f64::from(base) * cfg.contract_price_multiplier).round() as i32).max(1))
    }

    /// Scaled market unit price (`round(base * market_price_multiplier)`).
    pub fn market_unit_price(&self, item_id: &str, cfg: &DeliveryConfig) -> Option<i32> {
        let base = self.base_market_price(item_id)?;
        Some(((f64::from(base) * cfg.market_price_multiplier).round() as i32).max(1))
    }

    /// Set both contract and market prices (or just one).
    pub fn set_price(&mut self, item_id: &str, contract_spurs: Option<i32>, market_spurs: Option<i32>) {
        if let Some(c) = contract_spurs {
            if c > 0 {
                self.contract.insert(item_id.to_string(), c);
            } else {
                self.contract.remove(item_id);
            }
        }
        if let Some(m) = market_spurs {
            if m > 0 {
                self.market.insert(item_id.to_string(), m);
            } else {
                self.market.remove(item_id);
            }
        }
    }

    /// Compute demand quantity for a contract slot (`budget / unit_price`, clamped to >= 1).
    pub fn demand_quantity(&self, item_id: &str, cfg: &DeliveryConfig) -> Option<i32> {
        let unit = self.contract_unit_price(item_id, cfg)?;
        Some((cfg.demand_budget_spurs / unit.max(1)).max(1))
    }

    /// Compute total contract payout with star and rank bonus multipliers.
    pub fn compute_contract_reward(
        &self,
        item_id: &str,
        amount: i32,
        rating: i32,
        rank_index: i32,
        cfg: &DeliveryConfig,
    ) -> i32 {
        let unit = self.contract_unit_price(item_id, cfg).unwrap_or(1);
        let base = f64::from(unit) * f64::from(amount.max(1));
        let star_m = star_reward_bonus_multiplier(rating, cfg);
        let rank_m = rank_reward_bonus_multiplier(rank_index, cfg);
        (base * star_m * rank_m).round().max(1.0) as i32
    }

    /// Compute total market purchase cost with bulk discount multiplier.
    pub fn compute_market_cost(
        &self,
        item_id: &str,
        amount: i32,
        max_payload: i32,
        cfg: &DeliveryConfig,
    ) -> i32 {
        let unit = self.market_unit_price(item_id, cfg).unwrap_or(1);
        let disc = market_discount_multiplier(amount, max_payload, cfg);
        (f64::from(unit) * f64::from(amount.max(1)) * disc).round().max(1.0) as i32
    }
}

// ---------------------------------------------------------------------------
// Delivery World State Machine (Zones, Contracts, Pickups, P2P, Balances)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeliveryZone {
    pub id: u32,
    pub dimension: String,
    pub owner: u128,
    pub center: [i32; 3],
    pub radius: i32,
    pub label: String,
    pub created_tick: u64,
}

impl DeliveryZone {
    /// Horizontal square footprint containment check (matches upstream `radius` = 4 -> 9×9).
    pub fn contains_xz(&self, pos: [i32; 3]) -> bool {
        (pos[0] - self.center[0]).abs() <= self.radius && (pos[2] - self.center[2]).abs() <= self.radius
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractOffer {
    pub id: u32,
    pub item_id: String,
    pub amount: i32,
    pub base_distance_blocks: i32,
    pub rating: i32,
    pub time_limit_minutes: i32,
    pub reward_spurs: i32,
    pub generated_tick: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveContract {
    pub id: u32,
    pub owner: u128,
    pub dimension: String,
    pub item_id: String,
    pub amount: i32,
    pub delivered: i32,
    pub rating: i32,
    pub distance_blocks: i32,
    pub reward_spurs: i32,
    pub contractor_pos: [i32; 3],
    pub accepted_tick: u64,
    pub expires_tick: u64,
}

impl ActiveContract {
    pub fn remaining_items(&self) -> i32 {
        (self.amount - self.delivered).max(0)
    }

    pub fn is_complete(&self) -> bool {
        self.delivered >= self.amount
    }

    pub fn is_expired(&self, now_tick: u64) -> bool {
        now_tick >= self.expires_tick
    }

    pub fn remaining_seconds(&self, now_tick: u64) -> i32 {
        if now_tick >= self.expires_tick {
            0
        } else {
            ((self.expires_tick - now_tick) / TICKS_PER_SECOND) as i32
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarketOffer {
    pub id: u32,
    pub item_id: String,
    pub unit_price_spurs: i32,
    pub max_amount: i32,
    pub pickup_distance_blocks: i32,
    pub generated_tick: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarketPickup {
    pub id: u32,
    pub owner: u128,
    pub dimension: String,
    pub item_id: String,
    pub amount: i32,
    pub cost_spurs: i32,
    pub pickup_pos: [i32; 3],
    pub created_tick: u64,
    pub expires_tick: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct P2PLink {
    pub id: u32,
    pub owner: u128,
    pub dimension: String,
    pub pos: [i32; 3],
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerMarketListing {
    pub id: u32,
    pub seller: u128,
    pub link_id: u32,
    pub dimension: String,
    pub item_id: String,
    pub amount: i32,
    pub unit_price_spurs: i32,
    pub created_tick: u64,
    pub expires_tick: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct P2PRequest {
    pub id: u32,
    pub requester: u128,
    pub link_id: u32,
    pub dimension: String,
    pub item_id: String,
    pub amount: i32,
    pub delivered: i32,
    pub total_reward_spurs: i32,
    pub created_tick: u64,
    pub expires_tick: u64,
}

/// Counts returned by `/cadr admin clear`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ClearCounts {
    pub pickups: usize,
    pub contracts: usize,
    pub zones: usize,
    pub offers: usize,
    pub p2p_listings: usize,
    pub p2p_requests: usize,
}

/// Result of completing a delivery contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompletionOutcome {
    pub contract_id: u32,
    pub reward_spurs: i32,
    pub xp_gained: i32,
    pub ranks_gained: i32,
    pub new_display_rank: i32,
    pub new_xp: i32,
    pub new_balance: u32,
}

/// Deterministic xorshift64 PRNG (zero external deps).
#[derive(Debug, Clone)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self { state: if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed } }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    pub fn range_i32(&mut self, min: i32, max: i32) -> i32 {
        if max <= min {
            return min;
        }
        let span = (max - min + 1) as u64;
        min + (self.next_u64() % span) as i32
    }
}

/// Complete pure-Rust simulation state for the mod.
#[derive(Debug, Clone)]
pub struct DeliveryWorldState {
    pub config: DeliveryConfig,
    pub prices: PriceTable,
    pub zones: Vec<DeliveryZone>,
    pub contract_offers: Vec<ContractOffer>,
    pub active_contracts: Vec<ActiveContract>,
    pub market_offers: Vec<MarketOffer>,
    pub pickups: Vec<MarketPickup>,
    pub p2p_links: Vec<P2PLink>,
    pub terminal_owners: BTreeMap<(String, [i32; 3]), u128>,
    pub p2p_listings: Vec<PlayerMarketListing>,
    pub p2p_requests: Vec<P2PRequest>,
    pub ranks: BTreeMap<u128, RankProgress>,
    pub balances: BTreeMap<u128, u32>,
    pub last_offer_refresh_tick: u64,
    pub now_tick: u64,
    next_id: u32,
    rng: Rng,
}

impl Default for DeliveryWorldState {
    fn default() -> Self {
        Self::new(0xC0DE_DE11_7E21_0001)
    }
}

impl DeliveryWorldState {
    pub fn new(seed: u64) -> Self {
        let mut s = Self {
            config: DeliveryConfig::default(),
            prices: PriceTable::with_defaults(),
            zones: Vec::new(),
            contract_offers: Vec::new(),
            active_contracts: Vec::new(),
            market_offers: Vec::new(),
            pickups: Vec::new(),
            p2p_links: Vec::new(),
            terminal_owners: BTreeMap::new(),
            p2p_listings: Vec::new(),
            p2p_requests: Vec::new(),
            ranks: BTreeMap::new(),
            balances: BTreeMap::new(),
            last_offer_refresh_tick: 0,
            now_tick: 0,
            next_id: 1,
            rng: Rng::new(seed),
        };
        s.refresh_offers(0);
        s
    }

    fn alloc_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        id
    }

    pub fn rank_of(&self, player: u128) -> RankProgress {
        self.ranks.get(&player).copied().unwrap_or_default()
    }

    pub fn balance_of(&self, player: u128) -> u32 {
        self.balances.get(&player).copied().unwrap_or(0)
    }

    pub fn deposit(&mut self, player: u128, spurs: u32) -> u32 {
        let entry = self.balances.entry(player).or_insert(0);
        *entry = entry.saturating_add(spurs);
        *entry
    }

    pub fn withdraw(&mut self, player: u128, spurs: u32) -> Result<u32, String> {
        let bal = self.balance_of(player);
        if bal < spurs {
            return Err(format!("insufficient spurs: need {spurs}sp, have {bal}sp"));
        }
        let next = bal - spurs;
        self.balances.insert(player, next);
        Ok(next)
    }

    /// Generate fresh contractor & market offers using current config and price tables.
    pub fn refresh_offers(&mut self, now_tick: u64) {
        self.contract_offers.clear();
        self.market_offers.clear();
        self.last_offer_refresh_tick = now_tick;

        let count = self.config.generated_contract_offer_count.max(1) as usize;
        for _ in 0..count {
            let idx = (self.rng.next_u64() as usize) % VANILLA_PRICED_ITEMS.len();
            let item_id = VANILLA_PRICED_ITEMS[idx];
            let rating = weighted_rating(self.rng.next_u64());
            let base_dist = self.rng.range_i32(
                self.config.generated_contract_min_distance_blocks,
                self.config.generated_contract_max_distance_blocks,
            );
            let dist = (f64::from(base_dist) * star_distance_multiplier(rating, &self.config)).round() as i32;
            let unit = self.prices.contract_unit_price(item_id, &self.config).unwrap_or(1);
            let amount = self.rng.range_i32(8, 64).min((10_000 / unit.max(1)).max(8));
            let time_limit_minutes = contract_time_limit_minutes(0, rating, &self.config);
            let reward_spurs = self
                .prices
                .compute_contract_reward(item_id, amount, rating, 0, &self.config);
            let id = self.alloc_id();
            self.contract_offers.push(ContractOffer {
                id,
                item_id: item_id.to_string(),
                amount,
                base_distance_blocks: dist,
                rating,
                time_limit_minutes,
                reward_spurs,
                generated_tick: now_tick,
            });
        }

        let m_count = self.config.generated_market_offer_count.max(1) as usize;
        for _ in 0..m_count {
            let idx = (self.rng.next_u64() as usize) % VANILLA_PRICED_ITEMS.len();
            let item_id = VANILLA_PRICED_ITEMS[idx];
            let unit_price_spurs = self.prices.market_unit_price(item_id, &self.config).unwrap_or(1);
            let dist = self.rng.range_i32(
                self.config.generated_market_min_distance_blocks,
                self.config.generated_market_max_distance_blocks,
            );
            let id = self.alloc_id();
            self.market_offers.push(MarketOffer {
                id,
                item_id: item_id.to_string(),
                unit_price_spurs,
                max_amount: self.config.market_max_payload.min(256),
                pickup_distance_blocks: dist,
                generated_tick: now_tick,
            });
        }
    }

    /// Advance simulation tick; periodically refreshes offers and sweeps expired entries.
    pub fn tick(&mut self, ticks: u64) -> usize {
        self.now_tick = self.now_tick.saturating_add(ticks);
        let refresh_interval = self.config.contractor_offer_refresh_minutes.max(1) as u64 * TICKS_PER_MINUTE;
        if self.now_tick.saturating_sub(self.last_offer_refresh_tick) >= refresh_interval {
            self.refresh_offers(self.now_tick);
        }
        if self.now_tick % (20 * 10) == 0 {
            self.expire_all(self.now_tick)
        } else {
            0
        }
    }

    /// Create a delivery zone centered at `center` with `radius` (clamped 1..=64).
    pub fn create_zone(
        &mut self,
        owner: u128,
        dimension: impl Into<String>,
        center: [i32; 3],
        radius: i32,
        label: impl Into<String>,
    ) -> DeliveryZone {
        let id = self.alloc_id();
        let zone = DeliveryZone {
            id,
            dimension: dimension.into(),
            owner,
            center,
            radius: radius.clamp(1, 64),
            label: label.into(),
            created_tick: self.now_tick,
        };
        self.zones.push(zone.clone());
        zone
    }

    pub fn delete_zone(&mut self, id: u32) -> bool {
        let before = self.zones.len();
        self.zones.retain(|z| z.id != id);
        self.zones.len() < before
    }

    /// Accept a contract offer by id for `player`.
    pub fn accept_offer(
        &mut self,
        offer_id: u32,
        owner: u128,
        dimension: impl Into<String>,
        contractor_pos: [i32; 3],
    ) -> Result<ActiveContract, String> {
        let pos = self
            .contract_offers
            .iter()
            .position(|o| o.id == offer_id)
            .ok_or_else(|| format!("contract offer #{offer_id} not found"))?;
        let offer = self.contract_offers.remove(pos);
        let rank = self.rank_of(owner);
        let reward_spurs = self.prices.compute_contract_reward(
            &offer.item_id,
            offer.amount,
            offer.rating,
            rank.rank_index,
            &self.config,
        );
        let time_min = contract_time_limit_minutes(rank.rank_index, offer.rating, &self.config);
        let expires_tick = self.now_tick.saturating_add(time_min.max(1) as u64 * TICKS_PER_MINUTE);
        let contract = ActiveContract {
            id: self.alloc_id(),
            owner,
            dimension: dimension.into(),
            item_id: offer.item_id,
            amount: offer.amount,
            delivered: 0,
            rating: offer.rating,
            distance_blocks: offer.base_distance_blocks,
            reward_spurs,
            contractor_pos,
            accepted_tick: self.now_tick,
            expires_tick,
        };
        self.active_contracts.push(contract.clone());
        Ok(contract)
    }

    /// Find the first active contract owned by `player`.
    pub fn active_contract_for(&self, player: u128) -> Option<&ActiveContract> {
        self.active_contracts.iter().find(|c| c.owner == player)
    }

    /// Cancel `player`'s first active contract.
    pub fn cancel_contract_for(&mut self, player: u128) -> Option<ActiveContract> {
        let idx = self.active_contracts.iter().position(|c| c.owner == player)?;
        Some(self.active_contracts.remove(idx))
    }

    /// Record delivered items toward `player`'s active contract.
    /// Returns `Some(CompletionOutcome)` if the contract completed and paid out.
    pub fn deliver_items(
        &mut self,
        player: u128,
        item_id: &str,
        count: i32,
    ) -> Result<(i32, Option<CompletionOutcome>), String> {
        if count <= 0 {
            return Err("delivery count must be positive".to_string());
        }
        let idx = self
            .active_contracts
            .iter()
            .position(|c| c.owner == player && c.item_id == item_id)
            .ok_or_else(|| format!("no active contract requesting {item_id}"))?;
        let remaining = self.active_contracts[idx].remaining_items();
        let accepted = count.min(remaining);
        self.active_contracts[idx].delivered += accepted;
        if self.active_contracts[idx].is_complete() {
            let done = self.active_contracts.remove(idx);
            let outcome = self.award_contract(&done);
            Ok((accepted, Some(outcome)))
        } else {
            Ok((accepted, None))
        }
    }

    fn award_contract(&mut self, c: &ActiveContract) -> CompletionOutcome {
        let new_balance = self.deposit(c.owner, c.reward_spurs.max(0) as u32);
        let rem_sec = c.remaining_seconds(self.now_tick);
        let xp_gained = completion_xp(c.rating, c.distance_blocks, rem_sec, c.amount, &self.config);
        let entry = self.ranks.entry(c.owner).or_default();
        let ranks_gained = entry.add_xp(xp_gained, &self.config);
        CompletionOutcome {
            contract_id: c.id,
            reward_spurs: c.reward_spurs,
            xp_gained,
            ranks_gained,
            new_display_rank: entry.display_rank(),
            new_xp: entry.xp,
            new_balance,
        }
    }

    /// Purchase from a market offer, withdrawing spurs and creating a pickup entry.
    pub fn buy_market_offer(
        &mut self,
        offer_id: u32,
        owner: u128,
        dimension: impl Into<String>,
        amount: i32,
        origin: [i32; 3],
    ) -> Result<MarketPickup, String> {
        if amount <= 0 {
            return Err("amount must be positive".to_string());
        }
        let offer = self
            .market_offers
            .iter()
            .find(|o| o.id == offer_id)
            .cloned()
            .ok_or_else(|| format!("market offer #{offer_id} not found"))?;
        let clamped = amount.min(offer.max_amount);
        let cost = self
            .prices
            .compute_market_cost(&offer.item_id, clamped, offer.max_amount, &self.config);
        self.withdraw(owner, cost.max(0) as u32)?;
        let pickup_pos = [origin[0] + offer.pickup_distance_blocks, origin[1], origin[2]];
        let expires_tick = self
            .now_tick
            .saturating_add(self.config.market_offer_refresh_minutes.max(1) as u64 * TICKS_PER_MINUTE);
        let pickup = MarketPickup {
            id: self.alloc_id(),
            owner,
            dimension: dimension.into(),
            item_id: offer.item_id,
            amount: clamped,
            cost_spurs: cost,
            pickup_pos,
            created_tick: self.now_tick,
            expires_tick,
        };
        self.pickups.push(pickup.clone());
        Ok(pickup)
    }

    /// Find a registered P2P Link at `(dimension, pos)`.
    pub fn p2p_link_at(&self, dimension: &str, pos: [i32; 3]) -> Option<&P2PLink> {
        self.p2p_links
            .iter()
            .find(|l| l.dimension == dimension && l.pos == pos)
    }

    /// Register a P2P Link block owned by `owner`.
    pub fn register_p2p_link(
        &mut self,
        owner: u128,
        dimension: impl Into<String>,
        pos: [i32; 3],
        name: impl Into<String>,
    ) -> P2PLink {
        let dim = dimension.into();
        if let Some(existing) = self.p2p_links.iter_mut().find(|l| l.dimension == dim && l.pos == pos) {
            existing.owner = owner;
            return existing.clone();
        }
        let link = P2PLink {
            id: self.alloc_id(),
            owner,
            dimension: dim,
            pos,
            name: name.into(),
        };
        self.p2p_links.push(link.clone());
        link
    }

    /// Remove a P2P Link at `(dimension, pos)` and cancel requests/listings referencing it
    /// (matching upstream `P2PLinkBlock.onRemove`). Returns `(removed_link, cancelled_requests, cancelled_listings)`.
    pub fn remove_p2p_link_at(&mut self, dimension: &str, pos: [i32; 3]) -> (bool, usize, usize) {
        let Some(idx) = self
            .p2p_links
            .iter()
            .position(|l| l.dimension == dimension && l.pos == pos)
        else {
            return (false, 0, 0);
        };
        let link_id = self.p2p_links.remove(idx).id;
        let req_before = self.p2p_requests.len();
        self.p2p_requests.retain(|r| r.link_id != link_id);
        let list_before = self.p2p_listings.len();
        self.p2p_listings.retain(|l| l.link_id != link_id);
        (
            true,
            req_before - self.p2p_requests.len(),
            list_before - self.p2p_listings.len(),
        )
    }

    /// Record the placing owner of a P2P Terminal block.
    pub fn register_p2p_terminal(&mut self, owner: u128, dimension: impl Into<String>, pos: [i32; 3]) {
        self.terminal_owners.insert((dimension.into(), pos), owner);
    }

    /// Look up the owner of a P2P Terminal block, if bound.
    pub fn p2p_terminal_owner(&self, dimension: &str, pos: [i32; 3]) -> Option<u128> {
        self.terminal_owners
            .get(&(dimension.to_string(), pos))
            .copied()
    }

    /// Remove ownership record for a broken P2P Terminal block.
    pub fn remove_p2p_terminal_at(&mut self, dimension: &str, pos: [i32; 3]) -> bool {
        self.terminal_owners
            .remove(&(dimension.to_string(), pos))
            .is_some()
    }

    /// Create a P2P supply request (requires player to own at least one P2P Link).
    pub fn create_p2p_request(
        &mut self,
        requester: u128,
        dimension: &str,
        item_id: impl Into<String>,
        amount: i32,
        unit_price_spurs: i32,
    ) -> Result<P2PRequest, String> {
        if amount <= 0 || unit_price_spurs <= 0 {
            return Err("amount and price must be positive".to_string());
        }
        let link = self
            .p2p_links
            .iter()
            .find(|l| l.owner == requester && l.dimension == dimension)
            .ok_or_else(|| "you must own a P2P Link in this dimension".to_string())?;
        let link_id = link.id;
        let total = amount.saturating_mul(unit_price_spurs);
        let timeout = self.config.p2p_listing_supply_timeout_minutes.max(1) as u64 * TICKS_PER_MINUTE;
        let req = P2PRequest {
            id: self.alloc_id(),
            requester,
            link_id,
            dimension: dimension.to_string(),
            item_id: item_id.into(),
            amount,
            delivered: 0,
            total_reward_spurs: total,
            created_tick: self.now_tick,
            expires_tick: self.now_tick.saturating_add(timeout),
        };
        self.p2p_requests.push(req.clone());
        Ok(req)
    }

    /// Create a player market listing (requires player to own at least one P2P Link).
    pub fn create_p2p_listing(
        &mut self,
        seller: u128,
        dimension: &str,
        item_id: impl Into<String>,
        amount: i32,
        unit_price_spurs: i32,
    ) -> Result<PlayerMarketListing, String> {
        if amount <= 0 || unit_price_spurs <= 0 {
            return Err("amount and price must be positive".to_string());
        }
        let link = self
            .p2p_links
            .iter()
            .find(|l| l.owner == seller && l.dimension == dimension)
            .ok_or_else(|| "you must own a P2P Link in this dimension".to_string())?;
        let link_id = link.id;
        let timeout = self.config.p2p_listing_supply_timeout_minutes.max(1) as u64 * TICKS_PER_MINUTE;
        let listing = PlayerMarketListing {
            id: self.alloc_id(),
            seller,
            link_id,
            dimension: dimension.to_string(),
            item_id: item_id.into(),
            amount,
            unit_price_spurs,
            created_tick: self.now_tick,
            expires_tick: self.now_tick.saturating_add(timeout),
        };
        self.p2p_listings.push(listing.clone());
        Ok(listing)
    }

    /// Close a P2P listing or request by id (must belong to `actor` or `is_admin`).
    pub fn close_p2p(&mut self, id: u32, actor: u128, is_admin: bool) -> bool {
        if let Some(i) = self.p2p_listings.iter().position(|l| l.id == id && (is_admin || l.seller == actor)) {
            self.p2p_listings.remove(i);
            return true;
        }
        if let Some(i) = self.p2p_requests.iter().position(|r| r.id == id && (is_admin || r.requester == actor)) {
            self.p2p_requests.remove(i);
            return true;
        }
        false
    }

    /// Remove all expired contracts, pickups, listings, and requests.
    pub fn expire_all(&mut self, now_tick: u64) -> usize {
        let mut removed = 0;
        let before = self.active_contracts.len();
        self.active_contracts.retain(|c| c.expires_tick > now_tick);
        removed += before - self.active_contracts.len();

        let before = self.pickups.len();
        self.pickups.retain(|p| p.expires_tick > now_tick);
        removed += before - self.pickups.len();

        let before = self.p2p_listings.len();
        self.p2p_listings.retain(|l| l.expires_tick > now_tick);
        removed += before - self.p2p_listings.len();

        let before = self.p2p_requests.len();
        self.p2p_requests.retain(|r| r.expires_tick > now_tick);
        removed += before - self.p2p_requests.len();

        removed
    }

    /// Clear all pickups, contracts, zones, offers, P2P listings, and P2P requests.
    pub fn clear_all(&mut self) -> ClearCounts {
        let counts = ClearCounts {
            pickups: self.pickups.len(),
            contracts: self.active_contracts.len(),
            zones: self.zones.len(),
            offers: self.contract_offers.len(),
            p2p_listings: self.p2p_listings.len(),
            p2p_requests: self.p2p_requests.len(),
        };
        self.pickups.clear();
        self.active_contracts.clear();
        self.zones.clear();
        self.contract_offers.clear();
        self.p2p_listings.clear();
        self.p2p_requests.clear();
        counts
    }
}

/// Convert a horizontal facing direction name into the opposite facing so a placed block faces the player.
pub fn facing_toward_yaw(yaw_deg: f32) -> &'static str {
    let norm = yaw_deg.rem_euclid(360.0);
    if !(45.0..315.0).contains(&norm) {
        "north"
    } else if norm < 135.0 {
        "east"
    } else if norm < 225.0 {
        "south"
    } else {
        "west"
    }
}
