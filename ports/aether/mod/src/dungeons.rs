//! Pure-Rust rules for The Aether's Bronze, Silver, and Gold dungeons.
//! Zero Horizon types.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DungeonTier {
    Bronze,
    Silver,
    Gold,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DungeonSpec {
    pub tier: DungeonTier,
    pub key_item: &'static str,
    pub boss_id: &'static str,
    pub boss_max_health: f32,
    pub locked_blocks: &'static [&'static str],
    pub unlocked_blocks: &'static [&'static str],
    pub doorway_blocks: &'static [&'static str],
    pub treasure_doorway_blocks: &'static [&'static str],
    pub unlocks_eternal_day: bool,
}

pub const BRONZE_DUNGEON: DungeonSpec = DungeonSpec {
    tier: DungeonTier::Bronze,
    key_item: "aether:bronze_dungeon_key",
    boss_id: "aether:slider",
    boss_max_health: 400.0,
    locked_blocks: &["aether:locked_carved_stone", "aether:locked_sentry_stone"],
    unlocked_blocks: &["aether:carved_stone", "aether:sentry_stone"],
    doorway_blocks: &["aether:boss_doorway_carved_stone", "aether:boss_doorway_sentry_stone"],
    treasure_doorway_blocks: &[
        "aether:treasure_doorway_carved_stone",
        "aether:treasure_doorway_sentry_stone",
    ],
    unlocks_eternal_day: false,
};

pub const SILVER_DUNGEON: DungeonSpec = DungeonSpec {
    tier: DungeonTier::Silver,
    key_item: "aether:silver_dungeon_key",
    boss_id: "aether:valkyrie_queen",
    boss_max_health: 500.0,
    locked_blocks: &["aether:locked_angelic_stone", "aether:locked_light_angelic_stone"],
    unlocked_blocks: &["aether:angelic_stone", "aether:light_angelic_stone"],
    doorway_blocks: &[
        "aether:boss_doorway_angelic_stone",
        "aether:boss_doorway_light_angelic_stone",
    ],
    treasure_doorway_blocks: &[
        "aether:treasure_doorway_angelic_stone",
        "aether:treasure_doorway_light_angelic_stone",
    ],
    unlocks_eternal_day: false,
};

pub const GOLD_DUNGEON: DungeonSpec = DungeonSpec {
    tier: DungeonTier::Gold,
    key_item: "aether:gold_dungeon_key",
    boss_id: "aether:sun_spirit",
    boss_max_health: 50.0,
    locked_blocks: &["aether:locked_hellfire_stone", "aether:locked_light_hellfire_stone"],
    unlocked_blocks: &["aether:hellfire_stone", "aether:light_hellfire_stone"],
    doorway_blocks: &[
        "aether:boss_doorway_hellfire_stone",
        "aether:boss_doorway_light_hellfire_stone",
    ],
    treasure_doorway_blocks: &[
        "aether:treasure_doorway_hellfire_stone",
        "aether:treasure_doorway_light_hellfire_stone",
    ],
    unlocks_eternal_day: true,
};

pub const DUNGEONS: &[DungeonSpec] = &[BRONZE_DUNGEON, SILVER_DUNGEON, GOLD_DUNGEON];

/// Match a dungeon key item id to its dungeon tier.
pub fn tier_for_key(item_id: &str) -> Option<DungeonTier> {
    match item_id {
        "aether:bronze_dungeon_key" => Some(DungeonTier::Bronze),
        "aether:silver_dungeon_key" => Some(DungeonTier::Silver),
        "aether:gold_dungeon_key" => Some(DungeonTier::Gold),
        _ => None,
    }
}

/// Whether `block_id` is a trapped dungeon block that spawns guardians when stepped on.
pub fn trapped_spawn_mob(block_id: &str) -> Option<&'static str> {
    match block_id {
        "aether:trapped_carved_stone" | "aether:trapped_sentry_stone" => Some("aether:sentry"),
        "aether:trapped_angelic_stone" | "aether:trapped_light_angelic_stone" => {
            Some("aether:valkyrie")
        }
        "aether:trapped_hellfire_stone" | "aether:trapped_light_hellfire_stone" => {
            Some("aether:fire_minion")
        }
        _ => None,
    }
}

/// Whether `block_id` is a locked dungeon block belonging to a tier.
pub fn is_locked_dungeon_block(block_id: &str) -> bool {
    block_id.starts_with("aether:locked_")
        || block_id.starts_with("aether:boss_doorway_")
        || block_id.starts_with("aether:treasure_doorway_")
}

/// Victory medals required to challenge the Valkyrie Queen in the Silver Dungeon.
pub const VALKYRIE_QUEEN_MEDALS_REQUIRED: u32 = 10;

/// Unlock mapping when a dungeon boss is defeated.
pub fn unlocked_variant(locked_block: &str) -> Option<&'static str> {
    match locked_block {
        "aether:locked_carved_stone" => Some("aether:carved_stone"),
        "aether:locked_sentry_stone" => Some("aether:sentry_stone"),
        "aether:locked_angelic_stone" => Some("aether:angelic_stone"),
        "aether:locked_light_angelic_stone" => Some("aether:light_angelic_stone"),
        "aether:locked_hellfire_stone" => Some("aether:hellfire_stone"),
        "aether:locked_light_hellfire_stone" => Some("aether:light_hellfire_stone"),
        b if b.starts_with("aether:boss_doorway_") || b.starts_with("aether:treasure_doorway_") => {
            Some("minecraft:air")
        }
        _ => None,
    }
}
