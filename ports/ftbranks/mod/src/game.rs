//! Thin helpers bridging pure `rules` types and Horizon `mod_api` host traits.

use crate::rules::{
    self, ChatStyle, PermValue, PlayerSnapshot, RankStore, StyledSpan, parse_json,
};
use mod_api::*;
use std::collections::BTreeMap;

/// Storage file paths inside `world_data_files()` (scoped strictly to `ftbranks`).
pub const RANKS_FILE: &str = "ranks.json";
pub const PLAYERS_FILE: &str = "players.json";
pub const README_FILE: &str = "README.txt";

/// Apply non-empty fields of `ChatStyle` onto an existing Horizon `Text`.
pub fn apply_chat_style(text: &mut Text, style: &ChatStyle) -> bool {
    if style.is_empty() {
        return false;
    }
    let mut merged = text.style.clone();
    if let Some(c) = &style.color {
        merged.color = Some(c.clone());
    }
    if let Some(b) = style.bold {
        merged.bold = Some(b);
    }
    if let Some(i) = style.italic {
        merged.italic = Some(i);
    }
    if let Some(u) = style.underlined {
        merged.underlined = Some(u);
    }
    if let Some(s) = style.strikethrough {
        merged.strikethrough = Some(s);
    }
    if let Some(o) = style.obfuscated {
        merged.obfuscated = Some(o);
    }
    text.style = merged;
    true
}

/// Convert a single styled span into a Horizon `Text`.
fn span_to_text(span: &StyledSpan) -> Text {
    let mut t = Text::literal(span.text.clone());
    apply_chat_style(&mut t, &span.style);
    t
}

/// Convert styled spans into a single Horizon `Text` component tree.
pub fn spans_to_text(spans: &[StyledSpan]) -> Text {
    let mut iter = spans.iter();
    let Some(first) = iter.next() else {
        return Text::literal("");
    };
    let mut root = span_to_text(first);
    for span in iter {
        root = root.append(span_to_text(span));
    }
    root
}

/// Convert a `PermValue` into Horizon's typed `PermissionValue` matching `expected`.
pub fn perm_to_horizon(val: &PermValue, expected: PermissionValueType) -> Option<PermissionValue> {
    match expected {
        PermissionValueType::Boolean => val.as_bool().map(PermissionValue::Boolean),
        PermissionValueType::Integer => val.as_i64().map(PermissionValue::Integer),
        PermissionValueType::String => val.as_str().map(PermissionValue::String),
        PermissionValueType::Text => val.as_str().map(|s| {
            let text = match rules::parse_formatted_name(&s, "") {
                Ok(spans) => spans_to_text(&spans),
                Err(_) => Text::literal(s),
            };
            PermissionValue::Text(text)
        }),
        _ => None,
    }
}

/// Evaluate a Horizon `NodeDefault` when FTB Ranks has no rule overriding a node.
pub fn evaluate_default(
    default: &NodeDefault,
    op_level: u8,
) -> Result<PermissionValue, PermissionError> {
    match default {
        NodeDefault::Level(required) => {
            let ok = u8::from(op_level) >= required.level();
            Ok(PermissionValue::Boolean(ok))
        }
        NodeDefault::Nobody => Ok(PermissionValue::Boolean(false)),
        NodeDefault::Value(val) => Ok(val.clone()),
        _ => Err(PermissionError::InvalidInput),
    }
}

/// Build a pure `PlayerSnapshot` for an online player from Horizon host queries.
pub fn snapshot_online_player(
    host: &dyn ServerHost,
    player: PlayerRef,
    cached_stats: Option<&BTreeMap<String, i64>>,
    spawn_protection_radius: i32,
) -> PlayerSnapshot {
    let uuid = player.uuid();
    let name = player.name(host).unwrap_or_default();
    let op_level = player
        .permission_level(host)
        .or_else(|| host.operator_level(uuid))
        .unwrap_or_else(|| {
            if player.is_singleplayer_owner(host) {
                4
            } else {
                0
            }
        });
    let is_creative = player.is_creative(host).unwrap_or(false);
    let is_fake = player.is_fake(host).unwrap_or(false);
    let dimension = player
        .dimension(host)
        .map(|id| id.to_string())
        .unwrap_or_else(|| host.dimension().to_owned());
    let pos = player.entity().position(host).unwrap_or([0.0; 3]);
    let spawn_pos = player
        .level(host)
        .and_then(|lvl| lvl.respawn_data(host))
        .map(|rd| rd.pos)
        .unwrap_or([0, 64, 0]);
    let playtime_ticks = player
        .stat(host, StatType::Custom, "minecraft:play_time")
        .map(i64::from)
        .unwrap_or(0);

    let mut stats = cached_stats.cloned().unwrap_or_default();
    if let Some(json_str) = player.statistics(host) {
        ingest_vanilla_stats_json(&json_str, &mut stats);
    }
    stats
        .entry("minecraft:play_time".to_owned())
        .and_modify(|v| *v = (*v).max(playtime_ticks))
        .or_insert(playtime_ticks);

    PlayerSnapshot {
        uuid,
        name,
        op_level,
        is_creative,
        is_fake,
        dimension,
        pos,
        spawn_pos,
        spawn_protection_radius,
        playtime_ticks: stats
            .get("minecraft:play_time")
            .copied()
            .unwrap_or(playtime_ticks),
        stats,
    }
}

/// Build a pure `PlayerSnapshot` for an offline player (for permission queries while offline).
pub fn snapshot_offline_player(host: &dyn ServerHost, uuid: u128, name: String) -> PlayerSnapshot {
    let op_level = host.operator_level(uuid).unwrap_or(0);
    let mut stats = BTreeMap::new();
    if let Some(json_str) = host.offline_player_statistics(uuid) {
        ingest_vanilla_stats_json(&json_str, &mut stats);
    }
    let playtime_ticks = stats.get("minecraft:play_time").copied().unwrap_or(0);
    PlayerSnapshot {
        uuid,
        name,
        op_level,
        is_creative: false,
        is_fake: false,
        dimension: "minecraft:overworld".to_owned(),
        pos: [0.0; 3],
        spawn_pos: [0, 64, 0],
        spawn_protection_radius: 0,
        playtime_ticks,
        stats,
    }
}

/// Parse Horizon/vanilla player statistics JSON (`{"stats":{"minecraft:custom":{"minecraft:jump":5}}}`)
/// into flat keys (both `"minecraft:jump"` for custom stats and `"<type>:<id>"` for all categories).
fn ingest_vanilla_stats_json(json_str: &str, out: &mut BTreeMap<String, i64>) {
    let Ok(root) = parse_json(json_str) else {
        return;
    };
    let Some(stats_obj) = root
        .as_object()
        .and_then(|m| m.get("stats"))
        .and_then(|v| v.as_object())
    else {
        return;
    };
    for (cat, entries_val) in stats_obj {
        let Some(entries) = entries_val.as_object() else {
            continue;
        };
        for (id, num) in entries {
            let Some(v) = num.as_i64() else {
                continue;
            };
            if cat == "minecraft:custom" {
                out.insert(id.clone(), v);
            }
            out.insert(format!("{cat}:{id}"), v);
        }
    }
}

/// Load `ranks.json` and `players.json` from the world's `ftbranks` data directory.
/// Creates default ranks and writes initial files when none exist yet.
pub fn load_store(host: &dyn ServerHost, store: &mut RankStore) {
    let files = host.world_data_files();

    if let Ok(path) = ConfigPath::new(RANKS_FILE) {
        match files.read(&path) {
            Ok(bytes) => match std::str::from_utf8(&bytes) {
                Ok(text) => {
                    if let Err(err) = store.load_ranks_json(text) {
                        eprintln!("[ftbranks] Failed to parse {RANKS_FILE}: {err}");
                        store.create_default_ranks();
                    }
                }
                Err(err) => {
                    eprintln!("[ftbranks] Invalid UTF-8 in {RANKS_FILE}: {err}");
                    store.create_default_ranks();
                }
            },
            Err(_) => {
                store.create_default_ranks();
                let json = store.ranks_to_json();
                if files.write(&path, json.as_bytes()).is_ok() {
                    store.clear_ranks_dirty();
                }
            }
        }
    }

    if let Ok(path) = ConfigPath::new(PLAYERS_FILE) {
        match files.read(&path) {
            Ok(bytes) => match std::str::from_utf8(&bytes) {
                Ok(text) => {
                    if let Err(err) = store.load_players_json(text) {
                        eprintln!("[ftbranks] Failed to parse {PLAYERS_FILE}: {err}");
                    }
                }
                Err(err) => {
                    eprintln!("[ftbranks] Invalid UTF-8 in {PLAYERS_FILE}: {err}");
                }
            },
            Err(_) => {
                let json = store.players_to_json();
                if files.write(&path, json.as_bytes()).is_ok() {
                    store.clear_players_dirty();
                }
            }
        }
    }
}

/// Transactionally reload `ranks.json` and `players.json` from disk into `store`.
/// On parse or UTF-8 failure, leaves `store` untouched and returns the error message.
pub fn reload_store(host: &dyn ServerHost, store: &mut RankStore) -> Result<(usize, usize), String> {
    let files = host.world_data_files();
    let mut candidate = RankStore::new_empty();
    let mut create_ranks = false;
    let mut create_players = false;

    let ranks_path = ConfigPath::new(RANKS_FILE).map_err(|e| format!("{e:?}"))?;
    let rank_count = match files.read(&ranks_path) {
        Ok(bytes) => {
            let text = std::str::from_utf8(&bytes)
                .map_err(|e| format!("Invalid UTF-8 in {RANKS_FILE}: {e}"))?;
            candidate
                .load_ranks_json(text)
                .map_err(|e| format!("Failed to parse {RANKS_FILE}: {e}"))?
        }
        Err(_) => {
            candidate.create_default_ranks();
            create_ranks = true;
            candidate.rank_count()
        }
    };

    let players_path = ConfigPath::new(PLAYERS_FILE).map_err(|e| format!("{e:?}"))?;
    let player_count = match files.read(&players_path) {
        Ok(bytes) => {
            let text = std::str::from_utf8(&bytes)
                .map_err(|e| format!("Invalid UTF-8 in {PLAYERS_FILE}: {e}"))?;
            candidate
                .load_players_json(text)
                .map_err(|e| format!("Failed to parse {PLAYERS_FILE}: {e}"))?
        }
        Err(_) => {
            create_players = true;
            0
        }
    };

    if create_ranks {
        let json = candidate.ranks_to_json();
        if files.write(&ranks_path, json.as_bytes()).is_ok() {
            candidate.clear_ranks_dirty();
        }
    }
    if create_players {
        let json = candidate.players_to_json();
        if files.write(&players_path, json.as_bytes()).is_ok() {
            candidate.clear_players_dirty();
        }
    }

    *store = candidate;
    Ok((rank_count, player_count))
}

/// Persist `ranks.json` and/or `players.json` when dirty (or always when `force` is true).
pub fn save_store(host: &dyn ServerHost, store: &mut RankStore, force: bool) {
    let files = host.world_data_files();

    if (force || store.is_ranks_dirty())
        && let Ok(path) = ConfigPath::new(RANKS_FILE)
    {
        let json = store.ranks_to_json();
        if files.write(&path, json.as_bytes()).is_ok() {
            store.clear_ranks_dirty();
        }
    }

    if (force || store.is_players_dirty())
        && let Ok(path) = ConfigPath::new(PLAYERS_FILE)
    {
        let json = store.players_to_json();
        if files.write(&path, json.as_bytes()).is_ok() {
            store.clear_players_dirty();
        }
    }
}

/// Write `README.txt` listing all registered command nodes.
pub fn write_readme(host: &mut dyn ServerHost) -> Result<usize, String> {
    let mut cmds = host.commands().command_names();
    cmds.sort();
    cmds.dedup();
    let count = cmds.len();
    let text = rules::generate_readme(&cmds);
    let path = ConfigPath::new(README_FILE).map_err(|e| format!("{e:?}"))?;
    host.world_data_files()
        .write(&path, text.as_bytes())
        .map_err(|e| format!("Failed to write {README_FILE}: {e:?}"))?;
    Ok(count)
}

/// Send updated command trees to all online players after rank/permission mutations.
pub fn refresh_all_command_trees(host: &mut dyn ServerHost) {
    for p in host.players().server_players() {
        let _ = host.player_resend_command_tree(p);
    }
}

/// Read the server's `spawn-protection` radius from `server.properties` (defaults to 16).
pub fn read_spawn_protection_radius(host: &dyn ServerHost) -> i32 {
    let path = host.instance_dir().join("server.properties");
    let Ok(text) = std::fs::read_to_string(path) else {
        return 16;
    };
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(val) = trimmed.strip_prefix("spawn-protection=")
            && let Ok(radius) = val.trim().parse::<i32>()
        {
            return radius.max(0);
        }
    }
    16
}

/// Current unix timestamp in seconds (used for `added_ranks` timestamps).
pub fn now_unix_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Send a plain feedback line from a command invocation.
pub fn reply(host: &mut dyn ServerHost, msg: impl Into<String>) {
    let _ = host.commands().feedback(Text::literal(msg.into()));
}

/// Send a failure line from a command invocation and fail the command.
pub fn fail(host: &mut dyn ServerHost, msg: impl Into<String>) {
    let t = Text::literal(msg.into());
    let _ = host.mod_command_fail(t.clone());
    let _ = host.commands().failure(t);
}
