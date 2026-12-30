//! Thin helpers bridging pure `rules` and Horizon `ServerHost` / `ItemStack` traits.

use mod_api::*;

use crate::rules::{
    QuestFile, Reward, RewardKind, TeamData, format_code_string,
};

/// Custom component IDs matching upstream `ModDataComponents` (all 8).
pub const COMP_CUSTOM_ICON: &str = "ftbquests:icon";
pub const COMP_ENTITY_FACE: &str = "ftbquests:entity_face";
pub const COMP_LOOT_CRATE: &str = "ftbquests:loot_crate";
pub const COMP_LOOT_CRATE_ITEMS: &str = "ftbquests:loot_crate_items";
pub const COMP_SCREEN_POS: &str = "ftbquests:screen_pos";
pub const COMP_MISSING_ITEM: &str = "ftbquests:missing_item";
pub const COMP_TASK_SCREEN_SAVED: &str = "ftbquests:task_screen_saved";
pub const COMP_BARRIER_SAVED: &str = "ftbquests:barrier_saved";

/// NBT-backed Horizon item component wrapper.
pub struct StrComponent(pub &'static str);

impl Component for StrComponent {
    type Value = String;

    fn id(&self) -> &str {
        self.0
    }

    fn decode(&self, value: &Tag) -> Option<String> {
        match value {
            Tag::String(s) => Some(s.to_string_lossy()),
            _ => None,
        }
    }

    fn encode(&self, value: String) -> Tag {
        Tag::String(value.as_str().into())
    }
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    let line = Text::literal(text.into());
    #[cfg(not(test))]
    {
        if let Some(p) = host.player(player) {
            let _ = p.tell(host, line);
        }
    }
    #[cfg(test)]
    {
        // Horizon 0342a42's FakeHost leaves BackendMut::player_tell unimplemented;
        // route through FakeCommands::feedback so tests run without panicking.
        let _ = player;
        let _ = host.commands().feedback(line);
    }
}

/// Resolve an item's registry ID string (`minecraft:oak_log`, `ftbquests:book`, etc.).
pub fn item_id(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host)
}

/// Look up an `ItemKey` by its string ID on `host`.
pub fn find_item_key(host: &dyn Host, id: &str) -> Option<ItemKey> {
    host.item_keys().into_iter().find(|k| k.id(host) == id)
}

/// Create an `ItemStack` for `item_id` with `count`, or `None` if unknown/zero.
pub fn make_stack(host: &dyn Host, item_id: &str, count: u32) -> Option<ItemStack> {
    if count == 0 {
        return None;
    }
    let key = find_item_key(host, item_id)?;
    ItemStack::new(key, count)
}

/// Give `count` of `item_id` to `player` via `ENTITY_ITEMS`. Returns how many fit.
pub fn give_item(host: &mut dyn ServerHost, player: u128, item_id: &str, count: u32) -> u32 {
    let Some(stack) = make_stack(host, item_id, count) else {
        return 0;
    };
    give_stack(host, player, &stack)
}

/// Give a prepared `ItemStack` to `player` via `ENTITY_ITEMS`. Returns how many fit.
pub fn give_stack(host: &mut dyn ServerHost, player: u128, stack: &ItemStack) -> u32 {
    let Some(entity) = host.player(player).map(PlayerRef::entity) else {
        return 0;
    };
    let Some(items) = entity.capability(host, &ENTITY_ITEMS, ()) else {
        return 0;
    };
    let resource = ItemResource::of(stack);
    let count = stack.count();
    host.transaction(|host, tx| Ok::<u32, ()>(items.insert_any(host, tx, &resource, count)))
        .unwrap_or(0)
}

/// Give a `ftbquests:lootcrate` tagged with `crate_key`.
pub fn give_loot_crate(host: &mut dyn ServerHost, player: u128, crate_key: &str, count: u32) -> u32 {
    let Some(mut stack) = make_stack(host, "ftbquests:lootcrate", count) else {
        return 0;
    };
    let _ = stack.set(&StrComponent(COMP_LOOT_CRATE), crate_key.to_owned());
    give_stack(host, player, &stack)
}

/// Read the loot crate key stored on a `ftbquests:lootcrate` stack.
pub fn read_loot_crate_key(stack: &ItemStack) -> Option<String> {
    let key = stack.get(&StrComponent(COMP_LOOT_CRATE))?;
    if key.is_empty() { None } else { Some(key) }
}

/// Consume 1 item from `player`'s `hand` (unless creative).
pub fn consume_one_in_hand(host: &mut dyn ServerHost, player: u128, hand: Hand) -> bool {
    let Some(p) = host.player(player) else {
        return false;
    };
    if p.is_creative(host) == Some(true) {
        return true;
    }
    let Some(living) = host.living(p.entity()) else {
        return false;
    };
    let Some(held) = living.hand_item(host, hand) else {
        return false;
    };
    let left = held.shrink(1);
    living.set_hand_item(host, hand, left).is_ok_and(|c| c)
}

/// Apply a claimed quest reward to `player` and return a short feedback string.
pub fn apply_reward(
    host: &mut dyn ServerHost,
    player: u128,
    player_name: &str,
    reward: &Reward,
    file: &QuestFile,
    team: &mut TeamData,
    seed: u64,
) -> String {
    match &reward.kind {
        RewardKind::Item { item, count } => {
            let given = give_item(host, player, item, *count);
            if given > 0 {
                format!("Claimed {given}x {item}")
            } else {
                format!("Claimed reward '{}' ({count}x {item})", reward.title)
            }
        }
        RewardKind::Xp { amount } => {
            if !player_name.is_empty() {
                let _ = host
                    .commands()
                    .run_command(&format!("xp add {player_name} {amount} points"));
            }
            format!("Claimed +{amount} XP")
        }
        RewardKind::XpLevels { levels } => {
            if !player_name.is_empty() {
                let _ = host
                    .commands()
                    .run_command(&format!("xp add {player_name} {levels} levels"));
            }
            format!("Claimed +{levels} XP levels")
        }
        RewardKind::Loot { table_id } => {
            if let Some(table) = file.reward_tables.get(table_id) {
                let crate_key = table
                    .loot_crate
                    .as_ref()
                    .map(|c| c.string_id.clone())
                    .unwrap_or_else(|| format_code_string(*table_id));
                let given = give_loot_crate(host, player, &crate_key, 1);
                if given > 0 {
                    format!("Claimed Loot Crate: {}", table.title)
                } else {
                    format!("Claimed Loot Crate '{}' (inventory full)", table.title)
                }
            } else {
                format!("Claimed reward '{}'", reward.title)
            }
        }
        RewardKind::Random { table_id } | RewardKind::Choice { table_id } => {
            if let Some(table) = file.reward_tables.get(table_id) {
                let drops = table.roll(seed);
                let mut summary = Vec::new();
                for (item, count) in drops {
                    let _ = give_item(host, player, &item, count);
                    summary.push(format!("{count}x {item}"));
                }
                if summary.is_empty() {
                    format!("Rolled '{}' (empty)", table.title)
                } else {
                    format!("Rolled '{}': {}", table.title, summary.join(", "))
                }
            } else {
                format!("Claimed reward '{}'", reward.title)
            }
        }
        RewardKind::AllTable { table_id } => {
            if let Some(table) = file.reward_tables.get(table_id) {
                for entry in &table.rewards {
                    let _ = give_item(host, player, &entry.item, entry.count);
                }
                format!("Claimed all {} rewards from '{}'", table.rewards.len(), table.title)
            } else {
                format!("Claimed reward '{}'", reward.title)
            }
        }
        RewardKind::Command { command, silent } => {
            let expanded = command.replace("@p", player_name);
            let cmd = expanded.trim_start_matches('/');
            if !cmd.is_empty() {
                let _ = host.commands().run_command(cmd);
            }
            if *silent {
                format!("Claimed '{}'", reward.title)
            } else {
                format!("Executed command reward '{}'", reward.title)
            }
        }
        RewardKind::Advancement { advancement } => {
            if !player_name.is_empty() && !advancement.is_empty() {
                let _ = host
                    .commands()
                    .run_command(&format!("advancement grant {player_name} only {advancement}"));
            }
            format!("Granted advancement {advancement}")
        }
        RewardKind::Toast { description } => {
            format!("[Toast] {description}")
        }
        RewardKind::GameStage { stage, remove } => {
            if *remove {
                team.stages.remove(stage);
                format!("Removed stage '{stage}'")
            } else {
                team.stages.insert(stage.clone());
                format!("Added stage '{stage}'")
            }
        }
        RewardKind::Currency { amount } => {
            format!("Reward '{}' ({amount} currency; external economy mod absent)", reward.title)
        }
        RewardKind::Custom { id } => {
            format!("Claimed custom reward '{}' ({id})", reward.title)
        }
    }
}

/// Set a block state by id at `pos`.
#[allow(dead_code)]
pub fn set_block(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], name: &str) -> bool {
    let Some(state) = host.block_state_id(name) else {
        return false;
    };
    level
        .set_block(
            host,
            pos,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        )
        .unwrap_or(false)
}

/// Format a concise chat summary of the quest book for a player.
pub fn format_book_summary(file: &QuestFile, team: &TeamData, player: u128) -> String {
    let total_q = file.quests.len();
    let done_q = file
        .quests
        .keys()
        .filter(|qid| team.is_completed(**qid))
        .count();
    let claimable = team.claimable_rewards(file, player, true).len();
    let mut lines = vec![format!(
        "[FTB Quests] {} — {done_q}/{total_q} quests complete, {claimable} claimable rewards (locked={}, editing={}, blocked={})",
        file.title, team.locked, team.editing_mode, team.rewards_blocked
    )];
    for ch in file.chapters.values() {
        let ch_total = ch.quests.len();
        let ch_done = ch
            .quests
            .iter()
            .filter(|qid| team.is_completed(**qid))
            .count();
        lines.push(format!(
            "  [{}] {} ({ch_done}/{ch_total})",
            format_code_string(ch.id),
            ch.title
        ));
    }
    lines.join("\n")
}

/// Format details for a single quest object ID.
pub fn format_object_detail(
    file: &QuestFile,
    team: &TeamData,
    player: u128,
    id: u64,
) -> Option<String> {
    if let Some(ch) = file.chapters.get(&id) {
        let mut out = vec![format!(
            "[FTB Quests] Chapter {} — {}",
            format_code_string(ch.id),
            ch.title
        )];
        for qid in &ch.quests {
            if let Some(q) = file.quests.get(qid) {
                let status = if team.is_completed(*qid) {
                    "DONE"
                } else if team.can_start_quest(file, *qid) {
                    "OPEN"
                } else {
                    "LOCKED"
                };
                out.push(format!(
                    "  [{status}] {} {} — {}",
                    format_code_string(*qid),
                    q.title,
                    q.subtitle
                ));
            }
        }
        return Some(out.join("\n"));
    }
    if let Some(q) = file.quests.get(&id) {
        let status = if team.is_completed(id) {
            "DONE"
        } else if team.can_start_quest(file, id) {
            "OPEN"
        } else {
            "LOCKED"
        };
        let mut out = vec![format!(
            "[FTB Quests] Quest [{status}] {} — {}",
            format_code_string(id),
            q.title
        )];
        for tid in &q.tasks {
            if let Some(t) = file.tasks.get(tid) {
                let prog = team.task_progress(*tid);
                let max = t.kind.max_progress();
                out.push(format!(
                    "  Task {} ({}): {} [{prog}/{max}]",
                    format_code_string(*tid),
                    t.kind.type_id(),
                    t.title
                ));
            }
        }
        for rid in &q.rewards {
            if let Some(r) = file.rewards.get(rid) {
                let claimed = if team.is_reward_claimed(r, player) {
                    "claimed"
                } else {
                    "unclaimed"
                };
                out.push(format!(
                    "  Reward {} ({}): {} [{claimed}]",
                    format_code_string(*rid),
                    r.kind.type_id(),
                    r.title
                ));
            }
        }
        return Some(out.join("\n"));
    }
    None
}
