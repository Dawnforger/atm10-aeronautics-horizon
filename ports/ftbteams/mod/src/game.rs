//! Thin helpers bridging `rules::TeamManager` and Horizon host traits.

use crate::rules::{self, TeamManager};
use mod_api::*;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Relative file path inside `<world_dir>/` for FTB Teams persistence.
pub const STATE_SUBDIR: &str = "ftbteams";
pub const STATE_FILE: &str = "state.json";

/// Current wall-clock time in milliseconds since UNIX epoch (for message timestamps).
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Build a colored literal `Text` component using a named Minecraft color or `#RRGGBB`.
pub fn colored(text: impl Into<String>, color: &str) -> Text {
    let mut t = Text::literal(text.into());
    t.style.color = Some(color.to_owned());
    t
}

/// Build a plain literal `Text` component.
pub fn plain(text: impl Into<String>) -> Text {
    Text::literal(text.into())
}

/// Send a chat message to an online player if present.
///
/// Production builds call `PlayerRef::tell`. `FakeHost` in Horizon 0342a42 does not implement
/// `PlayersBackendMut::player_tell`, so unit tests record the message on `action_bar` instead.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: Text) {
    if let Some(p) = host.player(player) {
        #[cfg(not(test))]
        let _ = p.tell(host, text);
        #[cfg(test)]
        let _ = p.action_bar(host, text);
    }
}

/// Send a formatted team chat line to every online member of `team_id`.
pub fn broadcast_to_team(
    host: &mut dyn ServerHost,
    mgr: &TeamManager,
    team_id: u128,
    sender: u128,
    body: &str,
) {
    let Some(team) = mgr.get_team(team_id) else {
        return;
    };
    let team_color = rules::format_color(team.color());
    let sender_name = mgr.player_name(sender);
    let prefix = if sender == rules::UUID_NIL {
        colored(format!("[{}] ", team.display_name()), &team_color)
    } else {
        colored(format!("[{}] <{}> ", team.display_name(), sender_name), &team_color)
    };
    let line = prefix.append(plain(body.to_owned()));
    let members = team.members();
    for member in members {
        tell(host, member, line.clone());
    }
}

/// Send a plain notification to every online member of `team_id`.
pub fn notify_team(host: &mut dyn ServerHost, mgr: &TeamManager, team_id: u128, line: Text) {
    let Some(team) = mgr.get_team(team_id) else {
        return;
    };
    for member in team.members() {
        tell(host, member, line.clone());
    }
}

/// Look up a connected player by username (case-insensitive) via `Players::player_by_name`.
///
/// `FakeHost` in Horizon 0342a42 does not override `player_by_name` (it falls through to
/// `phase::unprovided`), so unit tests rely on `TeamManager::resolve_player` instead.
pub fn find_online_player_by_name(host: &dyn ServerHost, name: &str) -> Option<u128> {
    #[cfg(not(test))]
    {
        return host.players().player_by_name(name).map(|p| p.uuid());
    }
    #[cfg(test)]
    {
        let _ = (host, name);
        None
    }
}

/// Look up a player's username via `PlayerRef::name` (works on both real servers and `FakeHost`),
/// falling back to `host.profile_by_uuid` for offline/cached users on real servers.
pub fn resolve_online_name(host: &dyn ServerHost, uuid: u128) -> String {
    if let Some(name) = host.player(uuid).and_then(|p| p.name(host)) {
        return name;
    }
    #[cfg(not(test))]
    if let Some(profile) = host.profile_by_uuid(uuid) {
        return profile.name;
    }
    rules::format_uuid(uuid)
}

/// Path to `<world_dir>/ftbteams/state.json`, if a world is open.
pub fn state_path(host: &dyn ServerHost) -> Option<PathBuf> {
    host.world_dir().map(|dir| dir.join(STATE_SUBDIR).join(STATE_FILE))
}

/// Load `TeamManager` from `<world_dir>/ftbteams/state.json` if it exists.
pub fn load_state(host: &dyn ServerHost) -> Option<Result<TeamManager, String>> {
    let path = state_path(host)?;
    if !path.exists() {
        return None;
    }
    let data = match fs::read_to_string(&path) {
        Ok(d) => d,
        Err(e) => return Some(Err(format!("read {}: {e}", path.display()))),
    };
    Some(TeamManager::from_json(&data))
}

/// Persist `TeamManager` atomically (write `.tmp`, then rename) into `<world_dir>/ftbteams/state.json`.
pub fn save_state(host: &dyn ServerHost, mgr: &mut TeamManager) -> Result<bool, String> {
    let Some(path) = state_path(host) else {
        return Ok(false);
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
    }
    let tmp = path.with_extension("json.tmp");
    let json = mgr.to_json();
    fs::write(&tmp, json.as_bytes()).map_err(|e| format!("write {}: {e}", tmp.display()))?;
    fs::rename(&tmp, &path).map_err(|e| format!("rename {}: {e}", path.display()))?;
    mgr.dirty = false;
    Ok(true)
}

/// Emit a warning log line via Horizon's messages service.
pub fn log_warn(host: &dyn ServerHost, msg: &str) {
    #[cfg(not(test))]
    let _ = host
        .messages()
        .console_log(rules::MOD_ID, ConsoleLevel::Warn, msg);
    #[cfg(test)]
    let _ = (host, msg);
}

/// Emit an info log line via Horizon's messages service.
pub fn log_info(host: &dyn ServerHost, msg: &str) {
    #[cfg(not(test))]
    let _ = host
        .messages()
        .console_log(rules::MOD_ID, ConsoleLevel::Info, msg);
    #[cfg(test)]
    let _ = (host, msg);
}
