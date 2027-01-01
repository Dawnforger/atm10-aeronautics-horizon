//! Thin helpers bridging `rules::TeamManager` and Horizon host traits.

use crate::rules::{self, TeamManager};
use mod_api::*;

/// The teams' file in the world's `horizon-mod-data/ftbteams/`, the same on native and wasm builds.
pub const STATE_FILE: &str = "state.json";

/// The world's age in milliseconds (for message timestamps): a wasm mod has no system clock.
#[cfg(not(test))]
pub fn now_ms(host: &dyn ServerHost) -> u64 {
    host.level("minecraft:overworld")
        .and_then(|level| level.game_time(host))
        .and_then(|ticks| u64::try_from(ticks).ok())
        .unwrap_or(0)
        * 50
}

/// `FakeHost` has no game time.
#[cfg(test)]
pub fn now_ms(_: &dyn ServerHost) -> u64 {
    0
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

/// This mod's files in the open world.
#[cfg(not(test))]
fn world_files(host: &dyn ServerHost) -> &dyn ConfigFiles {
    host.world_data_files()
}

/// `FakeHost` has no files, so the tests' world is in memory.
#[cfg(test)]
fn world_files(_: &dyn ServerHost) -> &dyn ConfigFiles {
    &test_world::Files
}

/// The open world's teams, none when it has no file yet.
pub fn load_state(host: &dyn ServerHost) -> Result<Option<TeamManager>, String> {
    let path = ConfigPath::new(STATE_FILE).map_err(|e| format!("{e:?}"))?;
    let bytes = match world_files(host).read(&path) {
        Ok(bytes) => bytes,
        Err(ConfigFileError::NotFound) => match earlier_state(host) {
            Some(bytes) => bytes,
            None => return Ok(None),
        },
        Err(e) => return Err(format!("{e:?}")),
    };
    TeamManager::from_json(&String::from_utf8_lossy(&bytes)).map(Some)
}

/// What 0.1.0-alpha.1 saved in `<world>/ftbteams/`; the next save writes it to the new place.
#[cfg(not(target_arch = "wasm32"))]
fn earlier_state(host: &dyn ServerHost) -> Option<Vec<u8>> {
    std::fs::read(host.world_dir()?.join("ftbteams").join(STATE_FILE)).ok()
}

/// A wasm mod has no path in the game's file system, and no wasm build saved there.
#[cfg(target_arch = "wasm32")]
fn earlier_state(_: &dyn ServerHost) -> Option<Vec<u8>> {
    None
}

/// Persist the teams with the world; the host replaces the file at once.
pub fn save_state(host: &dyn ServerHost, mgr: &mut TeamManager) -> Result<(), String> {
    let path = ConfigPath::new(STATE_FILE).map_err(|e| format!("{e:?}"))?;
    world_files(host)
        .write(&path, mgr.to_json().as_bytes())
        .map_err(|e| format!("{e:?}"))?;
    mgr.dirty = false;
    Ok(())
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

/// The open world of a test: its files by path, nothing while no world is open.
#[cfg(test)]
pub mod test_world {
    use super::*;
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    pub type Saved = BTreeMap<String, Vec<u8>>;

    thread_local! {
        static OPEN: RefCell<Option<Saved>> = const { RefCell::new(None) };
    }

    /// Opens `next` (none: no world) and hands back the files of the world before.
    pub fn open(next: Option<Saved>) -> Option<Saved> {
        OPEN.with(|world| world.replace(next))
    }

    pub struct Files;

    impl ConfigFiles for Files {
        fn read(&self, file: &ConfigPath) -> Result<Vec<u8>, ConfigFileError> {
            OPEN.with_borrow(|world| {
                let files = world.as_ref().ok_or(ConfigFileError::NoWorld)?;
                files.get(file.as_str()).cloned().ok_or(ConfigFileError::NotFound)
            })
        }

        fn write(&self, file: &ConfigPath, bytes: &[u8]) -> Result<(), ConfigFileError> {
            OPEN.with_borrow_mut(|world| {
                let files = world.as_mut().ok_or(ConfigFileError::NoWorld)?;
                files.insert(file.as_str().to_string(), bytes.to_vec());
                Ok(())
            })
        }

        fn list(&self, _: &ConfigPath, _: Option<&str>, _: u32) -> Result<Vec<ConfigEntry>, ConfigFileError> {
            unimplemented!("the mod lists no folder")
        }

        fn stat(&self, _: &ConfigPath) -> Result<Option<ConfigStat>, ConfigFileError> {
            unimplemented!("the mod asks for no file's state")
        }

        fn delete(&self, _: &ConfigPath) -> Result<(), ConfigFileError> {
            unimplemented!("the mod deletes no file")
        }
    }
}
