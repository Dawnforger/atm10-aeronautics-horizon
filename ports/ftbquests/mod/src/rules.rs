//! Pure domain rules for FTB Quests (zero Horizon types; unit-tested in `tests/logic`).
//!
//! Clean-room implementation matching FTB Quests 2101.1.30 data structures, ID encoding,
//! dependency state machine, task/reward evaluation, deterministic loot crates, and
//! block mechanics (`barrier`, `stage_barrier`, `detector`, `loot_crate_opener`,
//! `screen_1`/`3`/`5`/`7`).

use std::collections::{BTreeMap, BTreeSet};

use crate::snbt::SnbtValue;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "ftbquests";

/// Maximum distinct item entries held by a `LootCrateOpenerBlockEntity` (from jar bytecode).
pub const LOOT_CRATE_OPENER_MAX_ITEM_TYPES: usize = 64;

/// Default detection radius for a `DetectorBlockEntity` (from jar bytecode).
pub const DETECTOR_DEFAULT_RADIUS: i32 = 8;

/// Built-in root file ID (matches FTB Quests `QuestFile` convention).
pub const ROOT_FILE_ID: u64 = 1;

/// All 9 block IDs declared by FTB Quests.
pub const BLOCK_IDS: &[&str] = &[
    "ftbquests:barrier",
    "ftbquests:stage_barrier",
    "ftbquests:detector",
    "ftbquests:loot_crate_opener",
    "ftbquests:screen_1",
    "ftbquests:screen_3",
    "ftbquests:screen_5",
    "ftbquests:screen_7",
    "ftbquests:aux_task_screen",
];

/// All 5 standalone (non-block) item IDs declared by FTB Quests.
pub const STANDALONE_ITEM_IDS: &[&str] = &[
    "ftbquests:book",
    "ftbquests:lootcrate",
    "ftbquests:task_screen_configurator",
    "ftbquests:missing_item",
    "ftbquests:custom_icon",
];

/// Valid Horizon namespaced or path identifier check.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Format an FTB Quests 64-bit object ID as uppercase 16-hex-digit code string (`%016X`).
pub fn format_code_string(id: u64) -> String {
    format!("{id:016X}")
}

/// Parse an FTB Quests hex code string (`"1"` or `"0000000000000001"` or optional `#` prefix).
pub fn parse_code_string(raw: &str) -> Option<u64> {
    let trimmed = raw.trim().trim_start_matches('#');
    if trimmed.is_empty() || trimmed.len() > 16 {
        return None;
    }
    u64::from_str_radix(trimmed, 16).ok()
}

/// Dependency requirement mode (matches `DependencyRequirement`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DependencyRequirement {
    #[default]
    AllCompleted,
    OneCompleted,
    AllStarted,
    OneStarted,
}

impl DependencyRequirement {
    pub fn from_name(s: &str) -> Self {
        match s {
            "one_completed" => Self::OneCompleted,
            "all_started" => Self::AllStarted,
            "one_started" => Self::OneStarted,
            _ => Self::AllCompleted,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::AllCompleted => "all_completed",
            Self::OneCompleted => "one_completed",
            Self::AllStarted => "all_started",
            Self::OneStarted => "one_started",
        }
    }
}

/// Reward auto-claim policy (matches `RewardAutoClaim`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RewardAutoClaim {
    #[default]
    Default,
    Disabled,
    Enabled,
    NoToast,
    Invisible,
}

impl RewardAutoClaim {
    pub fn from_name(s: &str) -> Self {
        match s {
            "disabled" => Self::Disabled,
            "enabled" => Self::Enabled,
            "no_toast" => Self::NoToast,
            "invisible" => Self::Invisible,
            _ => Self::Default,
        }
    }

    pub fn should_auto_claim(self, file_default: Self) -> bool {
        let eff = match self {
            Self::Default => file_default,
            other => other,
        };
        matches!(eff, Self::Enabled | Self::NoToast | Self::Invisible)
    }
}

/// All 14 task types in FTB Quests 2101.1.30.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskKind {
    Item { item: String, count: u64, consume_items: bool },
    Custom { id: String, max_progress: u64 },
    Xp { value: u64, points: bool },
    Dimension { dimension: String },
    Stat { stat_type: String, stat: String, value: u64 },
    Kill { entity: String, value: u64 },
    Location { dimension: String, x: i32, y: i32, z: i32, w: i32, h: i32, d: i32 },
    Checkmark,
    Advancement { advancement: String, criterion: Option<String> },
    Observation { target: String, timer_ticks: u64 },
    Biome { biome: String },
    Structure { structure: String },
    GameStage { stage: String },
    Fluid { fluid: String, amount: u64 },
}

impl TaskKind {
    pub fn type_id(&self) -> &'static str {
        match self {
            Self::Item { .. } => "item",
            Self::Custom { .. } => "custom",
            Self::Xp { .. } => "xp",
            Self::Dimension { .. } => "dimension",
            Self::Stat { .. } => "stat",
            Self::Kill { .. } => "kill",
            Self::Location { .. } => "location",
            Self::Checkmark => "checkmark",
            Self::Advancement { .. } => "advancement",
            Self::Observation { .. } => "observation",
            Self::Biome { .. } => "biome",
            Self::Structure { .. } => "structure",
            Self::GameStage { .. } => "gamestage",
            Self::Fluid { .. } => "fluid",
        }
    }

    pub fn max_progress(&self) -> u64 {
        match self {
            Self::Item { count, .. } => (*count).max(1),
            Self::Custom { max_progress, .. } => (*max_progress).max(1),
            Self::Xp { value, .. } => (*value).max(1),
            Self::Stat { value, .. } => (*value).max(1),
            Self::Kill { value, .. } => (*value).max(1),
            Self::Fluid { amount, .. } => (*amount).max(1),
            Self::Dimension { .. }
            | Self::Location { .. }
            | Self::Checkmark
            | Self::Advancement { .. }
            | Self::Observation { .. }
            | Self::Biome { .. }
            | Self::Structure { .. }
            | Self::GameStage { .. } => 1,
        }
    }
}

/// All 13 reward types in FTB Quests 2101.1.30.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RewardKind {
    Item { item: String, count: u32 },
    Choice { table_id: u64 },
    AllTable { table_id: u64 },
    Random { table_id: u64 },
    Loot { table_id: u64 },
    Command { command: String, silent: bool },
    Custom { id: String },
    Xp { amount: i32 },
    XpLevels { levels: i32 },
    Advancement { advancement: String },
    Toast { description: String },
    GameStage { stage: String, remove: bool },
    Currency { amount: i64 },
}

impl RewardKind {
    pub fn type_id(&self) -> &'static str {
        match self {
            Self::Item { .. } => "item",
            Self::Choice { .. } => "choice",
            Self::AllTable { .. } => "all_table",
            Self::Random { .. } => "random",
            Self::Loot { .. } => "loot",
            Self::Command { .. } => "command",
            Self::Custom { .. } => "custom",
            Self::Xp { .. } => "xp",
            Self::XpLevels { .. } => "xp_levels",
            Self::Advancement { .. } => "advancement",
            Self::Toast { .. } => "toast",
            Self::GameStage { .. } => "gamestage",
            Self::Currency { .. } => "currency",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: u64,
    pub quest_id: u64,
    pub title: String,
    pub kind: TaskKind,
    pub optional: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reward {
    pub id: u64,
    pub quest_id: u64,
    pub title: String,
    pub kind: RewardKind,
    pub auto_claim: RewardAutoClaim,
    pub team_reward: bool,
    pub exclude_from_claim_all: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quest {
    pub id: u64,
    pub chapter_id: u64,
    pub title: String,
    pub subtitle: String,
    pub x: i32,
    pub y: i32,
    pub dependencies: Vec<u64>,
    pub dependency_requirement: DependencyRequirement,
    pub min_required_dependencies: usize,
    pub optional: bool,
    pub repeatable: bool,
    /// Cooldown in seconds before a repeatable quest can be reset (0 = no cooldown).
    pub repeat_cooldown_secs: u64,
    pub hide_until_deps_complete: bool,
    pub tasks: Vec<u64>,
    pub rewards: Vec<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chapter {
    pub id: u64,
    pub group_id: u64,
    pub title: String,
    pub icon: String,
    pub order_index: i32,
    pub quests: Vec<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChapterGroup {
    pub id: u64,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeightedReward {
    pub item: String,
    pub count: u32,
    pub weight: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LootCrateInfo {
    pub string_id: String,
    pub item_name: String,
    pub color: u32,
    pub drops_passive: u32,
    pub drops_monster: u32,
    pub drops_boss: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RewardTable {
    pub id: u64,
    pub title: String,
    pub empty_weight: u32,
    pub loot_size: u32,
    pub rewards: Vec<WeightedReward>,
    pub loot_crate: Option<LootCrateInfo>,
}

impl RewardTable {
    /// Total weight across all rewards plus `empty_weight`.
    pub fn total_weight(&self) -> u32 {
        self.rewards
            .iter()
            .fold(self.empty_weight, |acc, r| acc.saturating_add(r.weight))
    }

    /// Deterministically roll `loot_size` rewards using SplitMix64 seeded with `seed`.
    pub fn roll(&self, seed: u64) -> Vec<(String, u32)> {
        let total = self.total_weight();
        if total == 0 || self.rewards.is_empty() {
            return Vec::new();
        }
        let mut state = seed;
        let rolls = self.loot_size.max(1);
        let mut out = Vec::new();
        for _ in 0..rolls {
            state = splitmix64_next(state);
            let mut pick = (state % u64::from(total)) as u32;
            if pick < self.empty_weight {
                continue;
            }
            pick -= self.empty_weight;
            for entry in &self.rewards {
                if pick < entry.weight {
                    out.push((entry.item.clone(), entry.count.max(1)));
                    break;
                }
                pick -= entry.weight;
            }
        }
        out
    }
}

/// Deterministic SplitMix64 mixing function (zero external deps).
pub fn splitmix64_next(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Kind of quest object returned by lookup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestObjectRef {
    File,
    ChapterGroup(u64),
    Chapter(u64),
    Quest(u64),
    Task(u64),
    Reward(u64),
    RewardTable(u64),
}

/// Complete loaded quest book (using `BTreeMap` for 100% deterministic iteration).
#[derive(Debug, Clone, Default)]
pub struct QuestFile {
    pub title: String,
    pub default_auto_claim: RewardAutoClaim,
    pub chapter_groups: BTreeMap<u64, ChapterGroup>,
    pub chapters: BTreeMap<u64, Chapter>,
    pub quests: BTreeMap<u64, Quest>,
    pub tasks: BTreeMap<u64, Task>,
    pub rewards: BTreeMap<u64, Reward>,
    pub reward_tables: BTreeMap<u64, RewardTable>,
}

impl QuestFile {
    /// Clean-room starter quest file with 2 chapters, 8 quests, and 2 loot crate reward tables.
    /// Used when no external `config/ftbquests/quests/` SNBT directory is provided.
    pub fn default_starter() -> Self {
        let mut f = Self {
            title: "Horizon Quests".to_owned(),
            default_auto_claim: RewardAutoClaim::Disabled,
            ..Self::default()
        };
        f.chapter_groups.insert(
            0x100,
            ChapterGroup {
                id: 0x100,
                title: "Main Progression".to_owned(),
            },
        );

        // Reward tables / loot crates
        f.reward_tables.insert(
            0x9001,
            RewardTable {
                id: 0x9001,
                title: "Starter Supplies".to_owned(),
                empty_weight: 0,
                loot_size: 1,
                rewards: vec![
                    WeightedReward { item: "minecraft:bread".to_owned(), count: 4, weight: 50 },
                    WeightedReward { item: "minecraft:torch".to_owned(), count: 8, weight: 40 },
                    WeightedReward { item: "minecraft:iron_ingot".to_owned(), count: 3, weight: 20 },
                    WeightedReward { item: "minecraft:emerald_block".to_owned(), count: 2, weight: 10 },
                ],
                loot_crate: Some(LootCrateInfo {
                    string_id: "starter".to_owned(),
                    item_name: "Starter Crate".to_owned(),
                    color: 0x4ECDC4,
                    drops_passive: 0,
                    drops_monster: 10,
                    drops_boss: 25,
                }),
            },
        );
        f.reward_tables.insert(
            0x9002,
            RewardTable {
                id: 0x9002,
                title: "Explorer Cache".to_owned(),
                empty_weight: 5,
                loot_size: 2,
                rewards: vec![
                    WeightedReward { item: "minecraft:golden_apple".to_owned(), count: 1, weight: 30 },
                    WeightedReward { item: "minecraft:diamond_block".to_owned(), count: 1, weight: 15 },
                    WeightedReward { item: "minecraft:ender_pearl".to_owned(), count: 2, weight: 25 },
                    WeightedReward { item: "minecraft:obsidian".to_owned(), count: 4, weight: 30 },
                ],
                loot_crate: Some(LootCrateInfo {
                    string_id: "explorer".to_owned(),
                    item_name: "Explorer Crate".to_owned(),
                    color: 0xF7B801,
                    drops_passive: 0,
                    drops_monster: 5,
                    drops_boss: 50,
                }),
            },
        );

        // Chapter 1: Getting Started
        f.chapters.insert(
            0x2001,
            Chapter {
                id: 0x2001,
                group_id: 0x100,
                title: "Getting Started".to_owned(),
                icon: "ftbquests:book".to_owned(),
                order_index: 0,
                quests: vec![0x3001, 0x3002, 0x3003, 0x3004, 0x3005],
            },
        );
        f.add_quest(
            Quest {
                id: 0x3001,
                chapter_id: 0x2001,
                title: "Welcome to Quests".to_owned(),
                subtitle: "Check off your first quest".to_owned(),
                x: 0,
                y: 0,
                dependencies: vec![],
                dependency_requirement: DependencyRequirement::AllCompleted,
                min_required_dependencies: 0,
                optional: false,
                repeatable: false,
                repeat_cooldown_secs: 0,
                hide_until_deps_complete: false,
                tasks: vec![0x4001],
                rewards: vec![0x5001],
            },
            vec![Task {
                id: 0x4001,
                quest_id: 0x3001,
                title: "Ready to Begin".to_owned(),
                kind: TaskKind::Checkmark,
                optional: false,
            }],
            vec![Reward {
                id: 0x5001,
                quest_id: 0x3001,
                title: "Starter XP".to_owned(),
                kind: RewardKind::Xp { amount: 25 },
                auto_claim: RewardAutoClaim::Default,
                team_reward: false,
                exclude_from_claim_all: false,
            }],
        );
        f.add_quest(
            Quest {
                id: 0x3002,
                chapter_id: 0x2001,
                title: "Gather Timber".to_owned(),
                subtitle: "Collect 4 Oak Logs".to_owned(),
                x: 2,
                y: 0,
                dependencies: vec![0x3001],
                dependency_requirement: DependencyRequirement::AllCompleted,
                min_required_dependencies: 0,
                optional: false,
                repeatable: false,
                repeat_cooldown_secs: 0,
                hide_until_deps_complete: false,
                tasks: vec![0x4002],
                rewards: vec![0x5002, 0x5003],
            },
            vec![Task {
                id: 0x4002,
                quest_id: 0x3002,
                title: "4x Oak Log".to_owned(),
                kind: TaskKind::Item {
                    item: "minecraft:oak_log".to_owned(),
                    count: 4,
                    consume_items: false,
                },
                optional: false,
            }],
            vec![
                Reward {
                    id: 0x5002,
                    quest_id: 0x3002,
                    title: "Crafting Bench".to_owned(),
                    kind: RewardKind::Item {
                        item: "minecraft:crafting_table".to_owned(),
                        count: 1,
                    },
                    auto_claim: RewardAutoClaim::Default,
                    team_reward: false,
                    exclude_from_claim_all: false,
                },
                Reward {
                    id: 0x5003,
                    quest_id: 0x3002,
                    title: "Starter Crate".to_owned(),
                    kind: RewardKind::Loot { table_id: 0x9001 },
                    auto_claim: RewardAutoClaim::Default,
                    team_reward: false,
                    exclude_from_claim_all: false,
                },
            ],
        );
        f.add_quest(
            Quest {
                id: 0x3003,
                chapter_id: 0x2001,
                title: "Iron Age".to_owned(),
                subtitle: "Obtain an Iron Ingot".to_owned(),
                x: 4,
                y: 0,
                dependencies: vec![0x3002],
                dependency_requirement: DependencyRequirement::AllCompleted,
                min_required_dependencies: 0,
                optional: false,
                repeatable: false,
                repeat_cooldown_secs: 0,
                hide_until_deps_complete: false,
                tasks: vec![0x4003],
                rewards: vec![0x5004],
            },
            vec![Task {
                id: 0x4003,
                quest_id: 0x3003,
                title: "Iron Ingot".to_owned(),
                kind: TaskKind::Item {
                    item: "minecraft:iron_ingot".to_owned(),
                    count: 1,
                    consume_items: false,
                },
                optional: false,
            }],
            vec![Reward {
                id: 0x5004,
                quest_id: 0x3003,
                title: "1 XP Level".to_owned(),
                kind: RewardKind::XpLevels { levels: 1 },
                auto_claim: RewardAutoClaim::Default,
                team_reward: false,
                exclude_from_claim_all: false,
            }],
        );
        f.add_quest(
            Quest {
                id: 0x3004,
                chapter_id: 0x2001,
                title: "Stone Tools".to_owned(),
                subtitle: "Earn Stone Age advancement".to_owned(),
                x: 2,
                y: 2,
                dependencies: vec![0x3001],
                dependency_requirement: DependencyRequirement::AllCompleted,
                min_required_dependencies: 0,
                optional: false,
                repeatable: false,
                repeat_cooldown_secs: 0,
                hide_until_deps_complete: false,
                tasks: vec![0x4004],
                rewards: vec![0x5005],
            },
            vec![Task {
                id: 0x4004,
                quest_id: 0x3004,
                title: "Stone Age".to_owned(),
                kind: TaskKind::Advancement {
                    advancement: "minecraft:story/mine_stone".to_owned(),
                    criterion: None,
                },
                optional: false,
            }],
            vec![Reward {
                id: 0x5005,
                quest_id: 0x3004,
                title: "Torches".to_owned(),
                kind: RewardKind::Item {
                    item: "minecraft:torch".to_owned(),
                    count: 16,
                },
                auto_claim: RewardAutoClaim::Default,
                team_reward: false,
                exclude_from_claim_all: false,
            }],
        );
        f.add_quest(
            Quest {
                id: 0x3005,
                chapter_id: 0x2001,
                title: "Task Automation".to_owned(),
                subtitle: "Craft a Quest Book".to_owned(),
                x: 0,
                y: 2,
                dependencies: vec![],
                dependency_requirement: DependencyRequirement::AllCompleted,
                min_required_dependencies: 0,
                optional: true,
                repeatable: false,
                repeat_cooldown_secs: 0,
                hide_until_deps_complete: false,
                tasks: vec![0x4005],
                rewards: vec![0x5006],
            },
            vec![Task {
                id: 0x4005,
                quest_id: 0x3005,
                title: "Quest Book".to_owned(),
                kind: TaskKind::Item {
                    item: "ftbquests:book".to_owned(),
                    count: 1,
                    consume_items: false,
                },
                optional: false,
            }],
            vec![Reward {
                id: 0x5006,
                quest_id: 0x3005,
                title: "Bonus Crate".to_owned(),
                kind: RewardKind::Loot { table_id: 0x9001 },
                auto_claim: RewardAutoClaim::Default,
                team_reward: false,
                exclude_from_claim_all: false,
            }],
        );

        // Chapter 2: Exploration & Combat
        f.chapters.insert(
            0x2002,
            Chapter {
                id: 0x2002,
                group_id: 0x100,
                title: "Exploration & Combat".to_owned(),
                icon: "minecraft:compass".to_owned(),
                order_index: 1,
                quests: vec![0x3006, 0x3007, 0x3008],
            },
        );
        f.add_quest(
            Quest {
                id: 0x3006,
                chapter_id: 0x2002,
                title: "Monster Hunter".to_owned(),
                subtitle: "Defeat 5 Zombies".to_owned(),
                x: 0,
                y: 0,
                dependencies: vec![],
                dependency_requirement: DependencyRequirement::AllCompleted,
                min_required_dependencies: 0,
                optional: false,
                repeatable: true,
                repeat_cooldown_secs: 60,
                hide_until_deps_complete: false,
                tasks: vec![0x4006],
                rewards: vec![0x5007],
            },
            vec![Task {
                id: 0x4006,
                quest_id: 0x3006,
                title: "5x Zombie".to_owned(),
                kind: TaskKind::Kill {
                    entity: "minecraft:zombie".to_owned(),
                    value: 5,
                },
                optional: false,
            }],
            vec![Reward {
                id: 0x5007,
                quest_id: 0x3006,
                title: "Bounty XP".to_owned(),
                kind: RewardKind::Xp { amount: 100 },
                auto_claim: RewardAutoClaim::Default,
                team_reward: false,
                exclude_from_claim_all: false,
            }],
        );
        f.add_quest(
            Quest {
                id: 0x3007,
                chapter_id: 0x2002,
                title: "Into the Nether".to_owned(),
                subtitle: "Travel to minecraft:the_nether".to_owned(),
                x: 2,
                y: 0,
                dependencies: vec![0x3003],
                dependency_requirement: DependencyRequirement::AllCompleted,
                min_required_dependencies: 0,
                optional: false,
                repeatable: false,
                repeat_cooldown_secs: 0,
                hide_until_deps_complete: false,
                tasks: vec![0x4007],
                rewards: vec![0x5008],
            },
            vec![Task {
                id: 0x4007,
                quest_id: 0x3007,
                title: "Visit the Nether".to_owned(),
                kind: TaskKind::Dimension {
                    dimension: "minecraft:the_nether".to_owned(),
                },
                optional: false,
            }],
            vec![Reward {
                id: 0x5008,
                quest_id: 0x3007,
                title: "Explorer Cache".to_owned(),
                kind: RewardKind::Loot { table_id: 0x9002 },
                auto_claim: RewardAutoClaim::Default,
                team_reward: false,
                exclude_from_claim_all: false,
            }],
        );
        f.add_quest(
            Quest {
                id: 0x3008,
                chapter_id: 0x2002,
                title: "Quarry Worker".to_owned(),
                subtitle: "Mine 16 Stone".to_owned(),
                x: 0,
                y: 2,
                dependencies: vec![],
                dependency_requirement: DependencyRequirement::AllCompleted,
                min_required_dependencies: 0,
                optional: true,
                repeatable: false,
                repeat_cooldown_secs: 0,
                hide_until_deps_complete: false,
                tasks: vec![0x4008],
                rewards: vec![0x5009],
            },
            vec![Task {
                id: 0x4008,
                quest_id: 0x3008,
                title: "Mine 16 Stone".to_owned(),
                kind: TaskKind::Stat {
                    stat_type: "minecraft:mined".to_owned(),
                    stat: "minecraft:stone".to_owned(),
                    value: 16,
                },
                optional: false,
            }],
            vec![Reward {
                id: 0x5009,
                quest_id: 0x3008,
                title: "Miner Toast".to_owned(),
                kind: RewardKind::Toast {
                    description: "Stone master!".to_owned(),
                },
                auto_claim: RewardAutoClaim::Enabled,
                team_reward: false,
                exclude_from_claim_all: false,
            }],
        );

        f
    }

    pub fn add_quest(&mut self, quest: Quest, tasks: Vec<Task>, rewards: Vec<Reward>) {
        let qid = quest.id;
        self.quests.insert(qid, quest);
        for t in tasks {
            self.tasks.insert(t.id, t);
        }
        for r in rewards {
            self.rewards.insert(r.id, r);
        }
    }

    /// Resolve a hex object ID to its typed reference.
    pub fn find_object(&self, id: u64) -> Option<QuestObjectRef> {
        if id == ROOT_FILE_ID {
            return Some(QuestObjectRef::File);
        }
        if self.chapter_groups.contains_key(&id) {
            return Some(QuestObjectRef::ChapterGroup(id));
        }
        if self.chapters.contains_key(&id) {
            return Some(QuestObjectRef::Chapter(id));
        }
        if self.quests.contains_key(&id) {
            return Some(QuestObjectRef::Quest(id));
        }
        if self.tasks.contains_key(&id) {
            return Some(QuestObjectRef::Task(id));
        }
        if self.rewards.contains_key(&id) {
            return Some(QuestObjectRef::Reward(id));
        }
        if self.reward_tables.contains_key(&id) {
            return Some(QuestObjectRef::RewardTable(id));
        }
        None
    }

    /// Find a reward table by its loot crate `string_id` or hex table ID.
    pub fn find_crate_table(&self, key: &str) -> Option<&RewardTable> {
        if let Some(table) = self
            .reward_tables
            .values()
            .find(|t| t.loot_crate.as_ref().is_some_and(|c| c.string_id == key))
        {
            return Some(table);
        }
        parse_code_string(key).and_then(|id| self.reward_tables.get(&id))
    }

    /// Remove reward tables with zero entries (matches `delete_empty_reward_tables`).
    /// Returns the number of removed tables.
    pub fn delete_empty_reward_tables(&mut self) -> usize {
        let empty: Vec<u64> = self
            .reward_tables
            .iter()
            .filter(|(_, t)| t.rewards.is_empty())
            .map(|(id, _)| *id)
            .collect();
        let count = empty.len();
        for id in empty {
            self.reward_tables.remove(&id);
        }
        count
    }

    /// Parse a chapter `.snbt` document and merge it into this `QuestFile`.
    pub fn load_chapter_snbt(&mut self, snbt_text: &str) -> Result<u64, String> {
        let val = crate::snbt::parse(snbt_text).map_err(|e| e.to_string())?;
        let cid = val
            .get_str("id")
            .and_then(parse_code_string)
            .ok_or_else(|| "chapter missing valid hex id".to_owned())?;
        let group_id = val
            .get_str("group")
            .and_then(parse_code_string)
            .unwrap_or(0);
        let title = val
            .get_str("title")
            .or_else(|| val.get_str("filename"))
            .unwrap_or("Untitled Chapter")
            .to_owned();
        let icon = val
            .get("icon")
            .and_then(|v| v.as_str().or_else(|| v.get_str("id")))
            .unwrap_or("ftbquests:book")
            .to_owned();
        let order_index = val.get_i64("order_index").unwrap_or(0) as i32;

        let mut quest_ids = Vec::new();
        if let Some(quests) = val.get_list("quests") {
            for qv in quests {
                let Some(qid) = qv.get_str("id").and_then(parse_code_string) else {
                    continue;
                };
                let deps = qv
                    .get_list("dependencies")
                    .map(|l| {
                        l.iter()
                            .filter_map(|d| d.as_str().and_then(parse_code_string))
                            .collect()
                    })
                    .unwrap_or_default();
                let dep_req = qv
                    .get_str("dependency_requirement")
                    .map(DependencyRequirement::from_name)
                    .unwrap_or_default();
                let min_deps = qv.get_i64("min_required_dependencies").unwrap_or(0).max(0) as usize;
                let optional = qv.get_bool("optional").unwrap_or(false);
                let repeatable = qv.get_bool("repeatable").unwrap_or(false)
                    || qv.get_bool("can_repeat").unwrap_or(false);
                let repeat_cooldown_secs =
                    qv.get_i64("repeat_cooldown").unwrap_or(0).max(0) as u64;
                let hide_until_deps_complete =
                    qv.get_bool("hide_until_deps_complete").unwrap_or(false);
                let qtitle = qv
                    .get_str("title")
                    .unwrap_or("Quest")
                    .to_owned();
                let qsub = qv.get_str("subtitle").unwrap_or("").to_owned();
                let qx = qv.get_f64("x").unwrap_or(0.0) as i32;
                let qy = qv.get_f64("y").unwrap_or(0.0) as i32;

                let mut task_ids = Vec::new();
                if let Some(tasks) = qv.get_list("tasks") {
                    for tv in tasks {
                        let Some(tid) = tv.get_str("id").and_then(parse_code_string) else {
                            continue;
                        };
                        let kind = parse_task_kind(tv);
                        let ttitle = tv
                            .get_str("title")
                            .unwrap_or(kind.type_id())
                            .to_owned();
                        let topt = tv.get_bool("optional_task").unwrap_or(false);
                        self.tasks.insert(
                            tid,
                            Task {
                                id: tid,
                                quest_id: qid,
                                title: ttitle,
                                kind,
                                optional: topt,
                            },
                        );
                        task_ids.push(tid);
                    }
                }

                let mut reward_ids = Vec::new();
                if let Some(rewards) = qv.get_list("rewards") {
                    for rv in rewards {
                        let Some(rid) = rv.get_str("id").and_then(parse_code_string) else {
                            continue;
                        };
                        let kind = parse_reward_kind(rv);
                        let rtitle = rv
                            .get_str("title")
                            .unwrap_or(kind.type_id())
                            .to_owned();
                        let auto_claim = rv
                            .get_str("auto")
                            .map(RewardAutoClaim::from_name)
                            .unwrap_or_default();
                        let team_reward = rv.get_bool("team_reward").unwrap_or(false);
                        let exclude_from_claim_all =
                            rv.get_bool("exclude_from_claim_all").unwrap_or(false);
                        self.rewards.insert(
                            rid,
                            Reward {
                                id: rid,
                                quest_id: qid,
                                title: rtitle,
                                kind,
                                auto_claim,
                                team_reward,
                                exclude_from_claim_all,
                            },
                        );
                        reward_ids.push(rid);
                    }
                }

                self.quests.insert(
                    qid,
                    Quest {
                        id: qid,
                        chapter_id: cid,
                        title: qtitle,
                        subtitle: qsub,
                        x: qx,
                        y: qy,
                        dependencies: deps,
                        dependency_requirement: dep_req,
                        min_required_dependencies: min_deps,
                        optional,
                        repeatable,
                        repeat_cooldown_secs,
                        hide_until_deps_complete,
                        tasks: task_ids,
                        rewards: reward_ids,
                    },
                );
                quest_ids.push(qid);
            }
        }

        self.chapters.insert(
            cid,
            Chapter {
                id: cid,
                group_id,
                title,
                icon,
                order_index,
                quests: quest_ids,
            },
        );
        Ok(cid)
    }

    /// Parse a reward table `.snbt` document and merge it into this `QuestFile`.
    pub fn load_reward_table_snbt(&mut self, snbt_text: &str) -> Result<u64, String> {
        let val = crate::snbt::parse(snbt_text).map_err(|e| e.to_string())?;
        let id = val
            .get_str("id")
            .and_then(parse_code_string)
            .ok_or_else(|| "reward_table missing valid hex id".to_owned())?;
        let title = val.get_str("title").unwrap_or("Reward Table").to_owned();
        let empty_weight = val.get_i64("empty_weight").unwrap_or(0).max(0) as u32;
        let loot_size = val.get_i64("loot_size").unwrap_or(1).max(1) as u32;
        let mut rewards = Vec::new();
        if let Some(list) = val.get_list("rewards") {
            for entry in list {
                let (item, embedded_count) = parse_item_and_count(entry);
                let count = entry.get_i64("count").map(|c| c.max(1) as u64).unwrap_or(embedded_count) as u32;
                let weight = entry
                    .get_f64("weight")
                    .map(|w| w.round().max(1.0) as u32)
                    .unwrap_or(1);
                rewards.push(WeightedReward { item, count, weight });
            }
        }
        let loot_crate = val.get("loot_crate").and_then(|lc| {
            let string_id = lc.get_str("string_id")?.to_owned();
            let item_name = lc.get_str("item_name").unwrap_or(&string_id).to_owned();
            let color = lc.get_i64("color").unwrap_or(0xFFFFFF) as u32;
            let drops = lc.get("drops");
            let drops_passive = drops
                .and_then(|d| d.get_i64("passive"))
                .unwrap_or(0)
                .max(0) as u32;
            let drops_monster = drops
                .and_then(|d| d.get_i64("monster"))
                .unwrap_or(0)
                .max(0) as u32;
            let drops_boss = drops
                .and_then(|d| d.get_i64("boss"))
                .unwrap_or(0)
                .max(0) as u32;
            Some(LootCrateInfo {
                string_id,
                item_name,
                color,
                drops_passive,
                drops_monster,
                drops_boss,
            })
        });
        self.reward_tables.insert(
            id,
            RewardTable {
                id,
                title,
                empty_weight,
                loot_size,
                rewards,
                loot_crate,
            },
        );
        Ok(id)
    }

    /// Collect all task IDs belonging to a quest, chapter, chapter group, or root file.
    pub fn collect_tasks(&self, root_id: u64) -> Vec<u64> {
        match self.find_object(root_id) {
            Some(QuestObjectRef::File) => self.tasks.keys().copied().collect(),
            Some(QuestObjectRef::ChapterGroup(gid)) => {
                let mut out = Vec::new();
                for ch in self.chapters.values().filter(|c| c.group_id == gid) {
                    for qid in &ch.quests {
                        if let Some(q) = self.quests.get(qid) {
                            out.extend_from_slice(&q.tasks);
                        }
                    }
                }
                out
            }
            Some(QuestObjectRef::Chapter(cid)) => self
                .chapters
                .get(&cid)
                .map(|ch| {
                    ch.quests
                        .iter()
                        .filter_map(|qid| self.quests.get(qid))
                        .flat_map(|q| q.tasks.iter().copied())
                        .collect()
                })
                .unwrap_or_default(),
            Some(QuestObjectRef::Quest(qid)) => self
                .quests
                .get(&qid)
                .map(|q| q.tasks.clone())
                .unwrap_or_default(),
            Some(QuestObjectRef::Task(tid)) => vec![tid],
            _ => Vec::new(),
        }
    }

    /// Collect all quest IDs belonging to a quest, chapter, chapter group, or root file.
    pub fn collect_quests(&self, root_id: u64) -> Vec<u64> {
        match self.find_object(root_id) {
            Some(QuestObjectRef::File) => self.quests.keys().copied().collect(),
            Some(QuestObjectRef::ChapterGroup(gid)) => self
                .chapters
                .values()
                .filter(|c| c.group_id == gid)
                .flat_map(|c| c.quests.iter().copied())
                .collect(),
            Some(QuestObjectRef::Chapter(cid)) => self
                .chapters
                .get(&cid)
                .map(|c| c.quests.clone())
                .unwrap_or_default(),
            Some(QuestObjectRef::Quest(qid)) => vec![qid],
            _ => Vec::new(),
        }
    }
}

/// Extract `(item_id, count)` supporting both flat (`item: "id", count: N`)
/// and MC 1.21+/26.4.1 compound (`item: { id: "id", count: N }`) SNBT forms.
fn parse_item_and_count(v: &SnbtValue) -> (String, u64) {
    let Some(iv) = v.get("item") else {
        return ("minecraft:air".to_owned(), 1);
    };
    if let Some(s) = iv.as_str() {
        let count = v.get_i64("count").unwrap_or(1).max(1) as u64;
        return (s.to_owned(), count);
    }
    let item = iv.get_str("id").unwrap_or("minecraft:air").to_owned();
    let count = iv
        .get_i64("count")
        .or_else(|| v.get_i64("count"))
        .unwrap_or(1)
        .max(1) as u64;
    (item, count)
}

/// Extract an `[x, y, z]` integer triple from an SNBT `IntArray` or `List`.
fn parse_int_triple(v: Option<&SnbtValue>, default: [i32; 3]) -> [i32; 3] {
    match v {
        Some(SnbtValue::IntArray(arr)) if arr.len() >= 3 => [arr[0], arr[1], arr[2]],
        Some(SnbtValue::List(list)) if list.len() >= 3 => [
            list[0].as_i64().unwrap_or(i64::from(default[0])) as i32,
            list[1].as_i64().unwrap_or(i64::from(default[1])) as i32,
            list[2].as_i64().unwrap_or(i64::from(default[2])) as i32,
        ],
        Some(scalar) => match scalar.as_i64() {
            Some(n) => [n as i32, default[1], default[2]],
            None => default,
        },
        None => default,
    }
}

/// Parse a reward table reference (hex code string or integer ID).
fn parse_table_id(v: &SnbtValue) -> u64 {
    v.get("table_id")
        .and_then(|tv| {
            tv.as_str()
                .and_then(parse_code_string)
                .or_else(|| tv.as_i64().map(|n| n as u64))
        })
        .unwrap_or(0)
}

fn parse_task_kind(v: &SnbtValue) -> TaskKind {
    match v.get_str("type").unwrap_or("checkmark") {
        "item" => {
            let (item, count) = parse_item_and_count(v);
            let consume_items = v.get_bool("consume_items").unwrap_or(false);
            TaskKind::Item { item, count, consume_items }
        }
        "xp" => TaskKind::Xp {
            value: v.get_i64("value").unwrap_or(100).max(1) as u64,
            points: v.get_bool("points").unwrap_or(false),
        },
        "dimension" => TaskKind::Dimension {
            dimension: v.get_str("dimension").unwrap_or("minecraft:overworld").to_owned(),
        },
        "stat" => TaskKind::Stat {
            stat_type: v.get_str("stat_type").unwrap_or("minecraft:custom").to_owned(),
            stat: v.get_str("stat").unwrap_or("minecraft:play_time").to_owned(),
            value: v.get_i64("value").unwrap_or(1).max(1) as u64,
        },
        "kill" => TaskKind::Kill {
            entity: v.get_str("entity").unwrap_or("minecraft:zombie").to_owned(),
            value: v.get_i64("value").unwrap_or(1).max(1) as u64,
        },
        "location" => {
            let pos = parse_int_triple(v.get("position"), [0, 64, 0]);
            let size = parse_int_triple(v.get("size"), [8, 8, 8]);
            TaskKind::Location {
                dimension: v.get_str("dimension").unwrap_or("minecraft:overworld").to_owned(),
                x: pos[0],
                y: pos[1],
                z: pos[2],
                w: size[0].max(1),
                h: size[1].max(1),
                d: size[2].max(1),
            }
        }
        "advancement" => TaskKind::Advancement {
            advancement: v.get_str("advancement").unwrap_or("").to_owned(),
            criterion: v.get_str("criterion").map(str::to_owned),
        },
        "observation" => TaskKind::Observation {
            target: v.get_str("to_observe").unwrap_or("").to_owned(),
            timer_ticks: v.get_i64("timer").unwrap_or(20).max(1) as u64,
        },
        "biome" => TaskKind::Biome {
            biome: v.get_str("biome").unwrap_or("").to_owned(),
        },
        "structure" => TaskKind::Structure {
            structure: v.get_str("structure").unwrap_or("").to_owned(),
        },
        "gamestage" => TaskKind::GameStage {
            stage: v.get_str("stage").unwrap_or("").to_owned(),
        },
        "fluid" => TaskKind::Fluid {
            fluid: v.get_str("fluid").unwrap_or("minecraft:water").to_owned(),
            amount: v.get_i64("amount").unwrap_or(1000).max(1) as u64,
        },
        "custom" => TaskKind::Custom {
            id: v
                .get_str("custom_id")
                .or_else(|| v.get_str("custom"))
                .unwrap_or("")
                .to_owned(),
            max_progress: v.get_i64("value").unwrap_or(1).max(1) as u64,
        },
        _ => TaskKind::Checkmark,
    }
}

fn parse_reward_kind(v: &SnbtValue) -> RewardKind {
    match v.get_str("type").unwrap_or("item") {
        "item" => {
            let (item, count) = parse_item_and_count(v);
            RewardKind::Item { item, count: count as u32 }
        }
        "xp" => RewardKind::Xp {
            amount: v.get_i64("xp").unwrap_or(100) as i32,
        },
        "xp_levels" => RewardKind::XpLevels {
            levels: v.get_i64("xp_levels").unwrap_or(1) as i32,
        },
        "loot" => RewardKind::Loot {
            table_id: parse_table_id(v),
        },
        "random" => RewardKind::Random {
            table_id: parse_table_id(v),
        },
        "choice" => RewardKind::Choice {
            table_id: parse_table_id(v),
        },
        "all_table" => RewardKind::AllTable {
            table_id: parse_table_id(v),
        },
        "command" => RewardKind::Command {
            command: v.get_str("command").unwrap_or("").to_owned(),
            silent: v.get_bool("silent").unwrap_or(false),
        },
        "advancement" => RewardKind::Advancement {
            advancement: v.get_str("advancement").unwrap_or("").to_owned(),
        },
        "toast" => RewardKind::Toast {
            description: v.get_str("description").unwrap_or("").to_owned(),
        },
        "gamestage" => RewardKind::GameStage {
            stage: v.get_str("stage").unwrap_or("").to_owned(),
            remove: v.get_bool("remove").unwrap_or(false),
        },
        "currency" => RewardKind::Currency {
            amount: v.get_i64("value").unwrap_or(1),
        },
        _ => RewardKind::Custom {
            id: v
                .get_str("custom_id")
                .or_else(|| v.get_str("custom"))
                .unwrap_or("")
                .to_owned(),
        },
    }
}

/// Outcome of advancing a task or completing a quest.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProgressUpdate {
    pub completed_tasks: Vec<u64>,
    pub completed_quests: Vec<u64>,
    pub auto_claim_rewards: Vec<u64>,
}

/// Per-player / per-team progression state.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TeamData {
    pub task_progress: BTreeMap<u64, u64>,
    pub started: BTreeMap<u64, u64>,
    pub completed: BTreeMap<u64, u64>,
    /// Keyed by `(reward_id, player_uuid_or_0_for_team)`.
    pub claimed_rewards: BTreeMap<(u64, u128), u64>,
    pub stages: BTreeSet<String>,
    pub locked: bool,
    pub editing_mode: bool,
    pub rewards_blocked: bool,
}

impl TeamData {
    pub fn task_progress(&self, task_id: u64) -> u64 {
        self.task_progress.get(&task_id).copied().unwrap_or(0)
    }

    pub fn is_completed(&self, object_id: u64) -> bool {
        self.completed.contains_key(&object_id)
    }

    pub fn is_started(&self, object_id: u64) -> bool {
        self.started.contains_key(&object_id) || self.completed.contains_key(&object_id)
    }

    pub fn is_task_complete(&self, file: &QuestFile, task_id: u64) -> bool {
        let Some(task) = file.tasks.get(&task_id) else {
            return false;
        };
        self.task_progress(task_id) >= task.kind.max_progress()
    }

    pub fn is_quest_complete(&self, file: &QuestFile, quest_id: u64) -> bool {
        if self.completed.contains_key(&quest_id) {
            return true;
        }
        let Some(q) = file.quests.get(&quest_id) else {
            return false;
        };
        if q.tasks.is_empty() {
            return false;
        }
        let required: Vec<u64> = q
            .tasks
            .iter()
            .copied()
            .filter(|tid| file.tasks.get(tid).is_some_and(|t| !t.optional))
            .collect();
        if required.is_empty() {
            return q.tasks.iter().all(|tid| self.is_task_complete(file, *tid));
        }
        required.iter().all(|tid| self.is_task_complete(file, *tid))
    }

    /// Check whether a quest's dependencies are satisfied (`DependencyRequirement` + `min_required_dependencies`).
    pub fn can_start_quest(&self, file: &QuestFile, quest_id: u64) -> bool {
        if self.locked {
            return false;
        }
        let Some(q) = file.quests.get(&quest_id) else {
            return false;
        };
        if q.dependencies.is_empty() {
            return true;
        }
        let is_met = |dep_id: u64| match q.dependency_requirement {
            DependencyRequirement::AllCompleted | DependencyRequirement::OneCompleted => {
                self.is_completed(dep_id)
            }
            DependencyRequirement::AllStarted | DependencyRequirement::OneStarted => {
                self.is_started(dep_id)
            }
        };
        if q.min_required_dependencies > 0 {
            let met = q.dependencies.iter().filter(|id| is_met(**id)).count();
            return met >= q.min_required_dependencies;
        }
        match q.dependency_requirement {
            DependencyRequirement::AllCompleted | DependencyRequirement::AllStarted => {
                q.dependencies.iter().all(|id| is_met(*id))
            }
            DependencyRequirement::OneCompleted | DependencyRequirement::OneStarted => {
                q.dependencies.iter().any(|id| is_met(*id))
            }
        }
    }

    /// Check whether a repeatable quest's cooldown has expired.
    pub fn can_repeat_quest(&self, file: &QuestFile, quest_id: u64, now_secs: u64) -> bool {
        let Some(q) = file.quests.get(&quest_id) else {
            return false;
        };
        if !q.repeatable {
            return false;
        }
        match self.completed.get(&quest_id) {
            Some(&done_at) => now_secs.saturating_sub(done_at) >= q.repeat_cooldown_secs,
            None => false,
        }
    }

    /// Advance task progress (clamped to `max_progress`), respecting `locked` and quest dependencies.
    pub fn set_task_progress(
        &mut self,
        file: &QuestFile,
        task_id: u64,
        new_value: u64,
        now_secs: u64,
    ) -> ProgressUpdate {
        let mut update = ProgressUpdate::default();
        let Some(task) = file.tasks.get(&task_id) else {
            return update;
        };
        if !self.can_start_quest(file, task.quest_id) {
            return update;
        }
        let max = task.kind.max_progress();
        let clamped = new_value.min(max);
        let prev = self.task_progress(task_id);
        if clamped <= prev {
            return update;
        }
        self.task_progress.insert(task_id, clamped);
        self.started.entry(task_id).or_insert(now_secs);
        self.started.entry(task.quest_id).or_insert(now_secs);
        if clamped >= max && prev < max {
            self.completed.entry(task_id).or_insert(now_secs);
            update.completed_tasks.push(task_id);
            self.try_complete_quest(file, task.quest_id, now_secs, &mut update);
        }
        update
    }

    /// Increment task progress by `delta`.
    pub fn add_task_progress(
        &mut self,
        file: &QuestFile,
        task_id: u64,
        delta: u64,
        now_secs: u64,
    ) -> ProgressUpdate {
        let next = self.task_progress(task_id).saturating_add(delta);
        self.set_task_progress(file, task_id, next, now_secs)
    }

    fn try_complete_quest(
        &mut self,
        file: &QuestFile,
        quest_id: u64,
        now_secs: u64,
        update: &mut ProgressUpdate,
    ) {
        if self.completed.contains_key(&quest_id) {
            return;
        }
        if !self.is_quest_complete(file, quest_id) {
            return;
        }
        self.completed.insert(quest_id, now_secs);
        update.completed_quests.push(quest_id);
        if let Some(q) = file.quests.get(&quest_id) {
            self.started.entry(q.chapter_id).or_insert(now_secs);
            for rid in &q.rewards {
                if let Some(r) = file.rewards.get(rid)
                    && r.auto_claim.should_auto_claim(file.default_auto_claim)
                {
                    update.auto_claim_rewards.push(*rid);
                }
            }
            // Check chapter completion
            if let Some(ch) = file.chapters.get(&q.chapter_id) {
                let req_quests: Vec<u64> = ch
                    .quests
                    .iter()
                    .copied()
                    .filter(|qid| file.quests.get(qid).is_some_and(|qq| !qq.optional))
                    .collect();
                if !req_quests.is_empty()
                    && req_quests.iter().all(|qid| self.completed.contains_key(qid))
                {
                    self.completed.entry(ch.id).or_insert(now_secs);
                }
            }
        }
    }

    fn update_chapter_completion(&mut self, file: &QuestFile, chapter_id: u64, now_secs: u64) {
        let Some(ch) = file.chapters.get(&chapter_id) else {
            return;
        };
        let req_quests: Vec<u64> = ch
            .quests
            .iter()
            .copied()
            .filter(|qid| file.quests.get(qid).is_some_and(|qq| !qq.optional))
            .collect();
        if !req_quests.is_empty() && req_quests.iter().all(|qid| self.completed.contains_key(qid)) {
            self.completed.entry(ch.id).or_insert(now_secs);
        } else {
            self.completed.remove(&ch.id);
        }
    }

    /// Evaluate all `TaskKind::GameStage` tasks matching `stage`.
    pub fn check_game_stage(&mut self, file: &QuestFile, stage: &str, now_secs: u64) -> ProgressUpdate {
        let mut combined = ProgressUpdate::default();
        if stage.is_empty() {
            return combined;
        }
        let tids: Vec<u64> = file
            .tasks
            .values()
            .filter_map(|t| match &t.kind {
                TaskKind::GameStage { stage: target } if target == stage => Some(t.id),
                _ => None,
            })
            .collect();
        for tid in tids {
            let u = self.set_task_progress(file, tid, 1, now_secs);
            combined.completed_tasks.extend(u.completed_tasks);
            combined.completed_quests.extend(u.completed_quests);
            combined.auto_claim_rewards.extend(u.auto_claim_rewards);
        }
        combined
    }

    /// Force-complete an object (file, chapter group, chapter, quest, or task).
    /// Returns number of tasks completed.
    pub fn force_complete(&mut self, file: &QuestFile, object_id: u64, now_secs: u64) -> usize {
        let task_ids = file.collect_tasks(object_id);
        let is_single_task = matches!(file.find_object(object_id), Some(QuestObjectRef::Task(_)));
        let mut affected_chapters = BTreeSet::new();
        let mut count = 0;
        for tid in task_ids {
            if let Some(t) = file.tasks.get(&tid) {
                let max = t.kind.max_progress();
                if self.task_progress(tid) < max || !self.completed.contains_key(&tid) {
                    self.task_progress.insert(tid, max);
                    self.started.entry(tid).or_insert(now_secs);
                    self.completed.insert(tid, now_secs);
                    count += 1;
                }
                if is_single_task {
                    let mut dummy = ProgressUpdate::default();
                    self.try_complete_quest(file, t.quest_id, now_secs, &mut dummy);
                } else {
                    self.started.entry(t.quest_id).or_insert(now_secs);
                    self.completed.insert(t.quest_id, now_secs);
                }
                if let Some(q) = file.quests.get(&t.quest_id) {
                    affected_chapters.insert(q.chapter_id);
                }
            }
        }
        for qid in file.collect_quests(object_id) {
            self.started.entry(qid).or_insert(now_secs);
            self.completed.insert(qid, now_secs);
            if let Some(q) = file.quests.get(&qid) {
                affected_chapters.insert(q.chapter_id);
            }
        }
        for cid in affected_chapters {
            self.update_chapter_completion(file, cid, now_secs);
        }
        count
    }

    /// Reset progress for an object (file, chapter group, chapter, quest, or task).
    /// Returns number of tasks cleared.
    pub fn reset_progress(&mut self, file: &QuestFile, object_id: u64) -> usize {
        if object_id == ROOT_FILE_ID {
            let n = self.task_progress.len();
            self.task_progress.clear();
            self.started.clear();
            self.completed.clear();
            self.claimed_rewards.clear();
            return n;
        }
        let task_ids = file.collect_tasks(object_id);
        let count = task_ids.len();
        let mut affected_chapters = BTreeSet::new();
        for tid in task_ids {
            if let Some(t) = file.tasks.get(&tid)
                && let Some(q) = file.quests.get(&t.quest_id)
            {
                affected_chapters.insert(q.chapter_id);
            }
            self.task_progress.remove(&tid);
            self.started.remove(&tid);
            self.completed.remove(&tid);
        }
        for qid in file.collect_quests(object_id) {
            self.started.remove(&qid);
            self.completed.remove(&qid);
            if let Some(q) = file.quests.get(&qid) {
                affected_chapters.insert(q.chapter_id);
                for rid in &q.rewards {
                    self.claimed_rewards.retain(|(r, _), _| r != rid);
                }
            }
        }
        if let Some(QuestObjectRef::Chapter(cid)) = file.find_object(object_id) {
            self.started.remove(&cid);
            self.completed.remove(&cid);
        }
        for cid in affected_chapters {
            self.completed.remove(&cid);
        }
        count
    }

    /// Check whether a reward has already been claimed by `player`.
    pub fn is_reward_claimed(&self, reward: &Reward, player: u128) -> bool {
        let key = if reward.team_reward { 0 } else { player };
        self.claimed_rewards.contains_key(&(reward.id, key))
    }

    /// Attempt to mark a reward as claimed. Returns `true` if newly claimed.
    pub fn claim_reward(
        &mut self,
        file: &QuestFile,
        reward_id: u64,
        player: u128,
        now_secs: u64,
    ) -> bool {
        if self.rewards_blocked {
            return false;
        }
        let Some(reward) = file.rewards.get(&reward_id) else {
            return false;
        };
        if !self.completed.contains_key(&reward.quest_id) {
            return false;
        }
        let key = if reward.team_reward { 0 } else { player };
        if self.claimed_rewards.contains_key(&(reward_id, key)) {
            return false;
        }
        self.claimed_rewards.insert((reward_id, key), now_secs);
        true
    }

    /// List all unclaimed, claimable reward IDs for `player` (respecting `exclude_from_claim_all`).
    pub fn claimable_rewards(&self, file: &QuestFile, player: u128, include_excluded: bool) -> Vec<u64> {
        if self.rewards_blocked {
            return Vec::new();
        }
        file.rewards
            .values()
            .filter(|r| {
                (include_excluded || !r.exclude_from_claim_all)
                    && self.completed.contains_key(&r.quest_id)
                    && !self.is_reward_claimed(r, player)
            })
            .map(|r| r.id)
            .collect()
    }

    /// Evaluate whether a `QuestBarrier` targeting `obj_str` is open for this team.
    pub fn is_quest_barrier_open(&self, obj_str: &str) -> bool {
        let Some(id) = parse_code_string(obj_str) else {
            return false;
        };
        self.is_completed(id)
    }

    /// Evaluate whether a `StageBarrier` requiring `stage` is open for this team.
    pub fn is_stage_barrier_open(&self, stage: &str) -> bool {
        !stage.is_empty() && self.stages.contains(stage)
    }

    /// Evaluate whether a `GameStage` task is satisfied.
    pub fn has_stage(&self, stage: &str) -> bool {
        self.stages.contains(stage)
    }
}

/// Detector AABB check (matches `new AABB(pos).inflate(radius)`).
pub fn is_in_detector_radius(block_pos: [i32; 3], player_pos: [f64; 3], radius: i32) -> bool {
    let r = f64::from(radius.max(0));
    let min_x = f64::from(block_pos[0]) - r;
    let max_x = f64::from(block_pos[0] + 1) + r;
    let min_y = f64::from(block_pos[1]) - r;
    let max_y = f64::from(block_pos[1] + 1) + r;
    let min_z = f64::from(block_pos[2]) - r;
    let max_z = f64::from(block_pos[2] + 1) + r;
    player_pos[0] >= min_x
        && player_pos[0] <= max_x
        && player_pos[1] >= min_y
        && player_pos[1] <= max_y
        && player_pos[2] >= min_z
        && player_pos[2] <= max_z
}

/// Compute whether a point is inside a `LocationTask` box.
pub fn is_in_location_box(
    dimension: &str,
    pos: [f64; 3],
    target_dim: &str,
    box_min: [i32; 3],
    box_size: [i32; 3],
) -> bool {
    if dimension != target_dim {
        return false;
    }
    let min_x = f64::from(box_min[0]);
    let min_y = f64::from(box_min[1]);
    let min_z = f64::from(box_min[2]);
    pos[0] >= min_x
        && pos[0] <= min_x + f64::from(box_size[0].max(1))
        && pos[1] >= min_y
        && pos[1] <= min_y + f64::from(box_size[1].max(1))
        && pos[2] >= min_z
        && pos[2] <= min_z + f64::from(box_size[2].max(1))
}

/// Output buffer for `LootCrateOpenerBlockEntity` (capped at `MAX_ITEM_TYPES = 64`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LootCrateOpenerBuffer {
    pub items: BTreeMap<String, u32>,
}

impl LootCrateOpenerBuffer {
    /// Insert items into the buffer. Returns `false` if inserting a new item type would exceed 64.
    pub fn insert(&mut self, item_id: &str, count: u32) -> bool {
        if count == 0 {
            return true;
        }
        if let Some(existing) = self.items.get_mut(item_id) {
            *existing = existing.saturating_add(count);
            return true;
        }
        if self.items.len() >= LOOT_CRATE_OPENER_MAX_ITEM_TYPES {
            return false;
        }
        self.items.insert(item_id.to_owned(), count);
        true
    }

    /// Remove and return up to `max_count` of the first stored item type.
    pub fn pop_first(&mut self, max_count: u32) -> Option<(String, u32)> {
        let key = self.items.keys().next()?.clone();
        let entry = self.items.get_mut(&key)?;
        let take = (*entry).min(max_count);
        *entry -= take;
        if *entry == 0 {
            self.items.remove(&key);
        }
        Some((key, take))
    }

    pub fn total_count(&self) -> u64 {
        self.items.values().map(|c| u64::from(*c)).sum()
    }
}

/// Facing direction for `TaskScreenBlock` multiblocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Facing {
    North,
    South,
    East,
    West,
}

impl Facing {
    pub fn from_name(s: &str) -> Self {
        match s {
            "south" => Self::South,
            "east" => Self::East,
            "west" => Self::West,
            _ => Self::North,
        }
    }

    /// Right-hand tangent offset vector along the screen face.
    fn right_vec(self) -> [i32; 3] {
        match self {
            Self::North => [1, 0, 0],
            Self::South => [-1, 0, 0],
            Self::East => [0, 0, 1],
            Self::West => [0, 0, -1],
        }
    }
}

/// Compute auxiliary block offsets (excluding `[0, 0, 0]` core) for a `size x size` Task Screen.
pub fn task_screen_aux_offsets(size: u8, facing: Facing) -> Vec<[i32; 3]> {
    let valid_size = match size {
        1 | 3 | 5 | 7 => i32::from(size),
        _ => return Vec::new(),
    };
    let half = valid_size / 2;
    let right = facing.right_vec();
    let mut offsets = Vec::new();
    for dy in 0..valid_size {
        for dx in -half..=half {
            let off = [right[0] * dx, dy, right[2] * dx];
            if off != [0, 0, 0] {
                offsets.push(off);
            }
        }
    }
    offsets
}

/// Screen size from a task screen block ID (`1`, `3`, `5`, `7`).
pub fn task_screen_size(block_id: &str) -> Option<u8> {
    match block_id {
        "ftbquests:screen_1" => Some(1),
        "ftbquests:screen_3" => Some(3),
        "ftbquests:screen_5" => Some(5),
        "ftbquests:screen_7" => Some(7),
        _ => None,
    }
}
