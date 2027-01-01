//! Horizon port of FTB Essentials (`ftbessentials`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types); Horizon host helpers live in
//! `game.rs`; hooks and command dispatch live here.

pub mod rules;
mod game;

use mod_api::*;
use rules::{
    DurationSpec, FtbeConfig, Kit, KitClaimCheck, LeaderboardKind, RecordingStatus, TeleportPos,
    TpaStore, WarmupEntry, WarmupQueue, WorldData,
};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// Shared runtime state held by the mod instance.
#[derive(Default)]
struct RuntimeState {
    config: FtbeConfig,
    world: WorldData,
    warmups: WarmupQueue,
    tpa: TpaStore,
    /// The window of each player's open trash can.
    trash: BTreeMap<u128, i32>,
    /// The open world's data was read. Until then nothing is saved, so a file that could not be
    /// read is not replaced by an empty one.
    loaded: bool,
    tick_counter: u64,
    dirty: bool,
    rtp_seed: u64,
}

impl RuntimeState {
    fn next_seed(&mut self, now: u64) -> u64 {
        self.rtp_seed = self.rtp_seed.wrapping_add(now).wrapping_add(self.tick_counter).wrapping_add(0x9E37_79B9_7F4A_7C15);
        rules::next_u64(&mut self.rtp_seed)
    }
}

/// FTB Essentials Horizon native mod.
#[derive(Clone, Default)]
pub struct Ftbessentials {
    state: Arc<Mutex<RuntimeState>>,
}

impl Ftbessentials {
    /// Saves the world's data when it changed; a failed write is tried again with the next save.
    fn save(&self, host: &dyn ServerHost) {
        let mut s = self.state.lock().unwrap();
        if !s.loaded || !s.dirty {
            return;
        }
        match game::save_world_data(host, &s.world) {
            Ok(()) => s.dirty = false,
            Err(e) => eprintln!("[ftbessentials] the world's data could not be saved: {e:?}"),
        }
    }
}

/// Register a list of command definitions cleanly.
///
/// A duration is a `text`: a `word` takes no `*`, which stands for one-time and for good.
fn all_commands() -> Vec<Command> {
    vec![
        // Teleportation (player)
        Command::new("home [name:word]"),
        Command::new("sethome [name:word]"),
        Command::new("delhome [name:word]"),
        Command::new("listhomes"),
        Command::op("listhomes <player:player>", 2),
        Command::new("warp <name:word>"),
        Command::new("listwarps"),
        Command::new("spawn"),
        Command::new("playerspawn"),
        Command::new("back"),
        Command::new("tpa <target:player>"),
        Command::new("tpahere <target:player>"),
        Command::new("tpaccept [id:word]"),
        Command::new("tpdeny [id:word]"),
        Command::new("rtp [first:integer] [second:integer]"),
        // Teleportation (admin / op level 2)
        Command::op("setwarp <name:word>", 2),
        Command::op("delwarp <name:word>", 2),
        Command::op("tpx <dimension:dimension>", 2),
        Command::op("tpl <player:word>", 2).alias("teleport_last"),
        Command::op("tp_offline <player:word>", 2),
        Command::op("tp_offline <player:word> <pos:vec3>", 2),
        Command::op("jump", 2),
        // Cheat / Admin (op level 2)
        Command::op("heal [player:player]", 2),
        Command::op("feed [player:player]", 2),
        Command::op("extinguish [player:player]", 2),
        Command::op("fly [player:player]", 2),
        Command::op("god [player:player]", 2),
        Command::op("speed [boost_percent:integer]", 2),
        Command::op("speed <player:player> <boost_percent:integer>", 2),
        Command::op("invsee <player:player>", 2),
        Command::op("mute <player:player> [duration:text]", 2),
        Command::op("unmute <player:player>", 2),
        Command::op("nicknamefor <player:player> [nickname:text]", 2),
        // Kits
        Command::new("give_me_kit <name:word>"),
        Command::op("kit list", 2),
        Command::op("kit show <name:word>", 2),
        Command::op("kit delete <name:word>", 2),
        Command::op("kit create_from_player_inv <name:word> [cooldown:text]", 2),
        Command::op("kit create_from_player_hotbar <name:word> [cooldown:text]", 2),
        Command::op("kit create_from_block_inv <name:word> [cooldown:text]", 2),
        Command::op("kit put_in_block_inv <name:word>", 2),
        Command::op("kit give <players:players> <name:word>", 2),
        Command::op("kit cooldown <name:word> [cooldown:text]", 2),
        Command::op("kit reset_cooldown <name:word>", 2),
        Command::op("kit reset_cooldown <name:word> <player:player>", 2),
        Command::op("kit set_autogrant <name:word> <grant:boolean>", 2),
        // Chat & Misc (player)
        Command::new("nickname [nickname:text]").alias("nick"),
        Command::new("recording").alias("rec"),
        Command::new("streaming"),
        Command::new("kickme"),
        Command::new("hat"),
        Command::new("enderchest").alias("ec"),
        Command::new("trashcan").alias("trash"),
        Command::new("crafting").alias("craft"),
        Command::new("anvil"),
        Command::new("smithing"),
        Command::new("stonecutter"),
        Command::op("open anvil", 2),
        Command::op("open crafting", 2),
        Command::op("open smithing", 2),
        Command::op("open stonecutter", 2),
        Command::new("near [radius:integer]"),
        Command::op("near <player:player> [radius:integer]", 2),
        Command::new("leaderboard [kind:word]"),
        // Mod summary / status probe & config reload
        Command::new("ftbessentials"),
        Command::op("ftbessentials reload", 2),
    ]
}

fn arg_str<'a>(cmd: &'a CommandInvocation, name: &str) -> Option<&'a str> {
    match cmd.argument(name)? {
        CommandArgumentValue::String(s) => Some(s.as_str()),
        _ => None,
    }
}

fn arg_int(cmd: &CommandInvocation, name: &str) -> Option<i32> {
    match cmd.argument(name)? {
        CommandArgumentValue::Integer(v) => Some(*v),
        _ => None,
    }
}

fn arg_bool(cmd: &CommandInvocation, name: &str) -> Option<bool> {
    match cmd.argument(name)? {
        CommandArgumentValue::Boolean(v) => Some(*v),
        _ => None,
    }
}

fn arg_player(cmd: &CommandInvocation, name: &str) -> Option<PlayerRef> {
    match cmd.argument(name)? {
        CommandArgumentValue::Player(p) => Some(*p),
        _ => None,
    }
}

fn arg_players(cmd: &CommandInvocation, name: &str) -> Option<Vec<PlayerRef>> {
    match cmd.argument(name)? {
        CommandArgumentValue::Players(ps) => Some(ps.clone()),
        _ => None,
    }
}

fn arg_dim(cmd: &CommandInvocation, name: &str) -> Option<LevelRef> {
    match cmd.argument(name)? {
        CommandArgumentValue::Dimension(l) => Some(*l),
        _ => None,
    }
}

fn arg_vec3(cmd: &CommandInvocation, name: &str) -> Option<[f64; 3]> {
    match cmd.argument(name)? {
        CommandArgumentValue::Vec3(v) => Some(*v),
        _ => None,
    }
}

fn is_admin(source: &CommandSource) -> bool {
    source.permission().level() >= 2
}

/// Execute a timed teleport (checking blacklist, cooldown, and scheduling warmup if needed).
fn initiate_timed_teleport(
    state: &Arc<Mutex<RuntimeState>>,
    host: &mut dyn ServerHost,
    player: PlayerRef,
    uuid: u128,
    admin: bool,
    command_key: &str,
    timed: &rules::TimedCommandConfig,
    target: TeleportPos,
    pop_history: bool,
) -> Result<String, String> {
    if !timed.enabled {
        return Err(format!("/{command_key} is disabled."));
    }
    let cur = game::player_pos(host, player).ok_or_else(|| "Player position unavailable.".to_owned())?;
    let now = game::now_ms(host);

    let (cd_secs, warmup_secs, max_back, back_on_death_only) = {
        let s = state.lock().unwrap();
        s.config
            .can_teleport(&cur.dimension, &target.dimension, admin)
            .map_err(|e| e.to_owned())?;
        let last_run = s
            .world
            .player(uuid)
            .and_then(|p| p.cooldowns.get(command_key).copied());
        let rem = rules::remaining_cooldown_secs(last_run, timed.cooldown_secs, now);
        if rem > 0 && !admin {
            return Err(format!(
                "/{command_key} is on cooldown ({} remaining).",
                rules::format_duration_secs(rem)
            ));
        }
        (
            timed.cooldown_secs,
            timed.warmup_secs,
            s.config.max_back,
            s.config.back_on_death_only,
        )
    };

    if warmup_secs > 0 && !admin {
        let start_health = game::player_health(host, player);
        let mut s = state.lock().unwrap();
        s.warmups.schedule(WarmupEntry {
            player: uuid,
            command_key: command_key.to_owned(),
            start_pos: cur,
            start_health,
            target,
            ready_at_ms: now.saturating_add(warmup_secs.saturating_mul(1_000)),
            pop_history,
        });
        return Ok(format!(
            "Teleporting in {}s — do not move!",
            warmup_secs
        ));
    }

    // Immediate teleport: only mutate history/cooldowns if the teleport succeeds.
    if game::teleport_player(host, player, &target) {
        let mut s = state.lock().unwrap();
        if pop_history {
            let _ = s.world.player_mut(uuid).pop_history();
        } else if !back_on_death_only {
            s.world.player_mut(uuid).push_history(cur, max_back);
        }
        if cd_secs > 0 {
            s.world
                .player_mut(uuid)
                .cooldowns
                .insert(command_key.to_owned(), now);
        }
        s.dirty = true;
        Ok(format!("Teleported to {}.", target.format_short()))
    } else {
        Err("Teleport failed.".to_owned())
    }
}

fn dispatch_command(
    state: &Arc<Mutex<RuntimeState>>,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    cmd: &CommandInvocation,
) -> Option<Result<String, String>> {
    let root = cmd.literals.first()?.as_str();
    let sub = cmd.literals.get(1).map(|s| s.as_str());
    let admin = is_admin(source);
    let sender_player = cmd.player().or_else(|| match source {
        CommandSource::Player { player, .. } => Some(*player),
        _ => None,
    });

    match root {
        "ftbessentials" => {
            if sub == Some("reload") {
                let (cfg, loaded) = match game::load_config(host) {
                    Ok(read) => read,
                    Err(e) => return Some(Err(format!("config.toml could not be read: {e:?}"))),
                };
                state.lock().unwrap().config = cfg;
                return Some(Ok(if loaded {
                    "Reloaded FTB Essentials config.toml.".to_owned()
                } else {
                    "Created default FTB Essentials config.toml.".to_owned()
                }));
            }
            let s = state.lock().unwrap();
            Some(Ok(format!(
                "FTB Essentials (Horizon clean-room port): {} warps, {} kits, {} tracked players.",
                s.world.warps.len(),
                s.world.kits.len(),
                s.world.players.len()
            )))
        }

        // ---- Homes ----
        "sethome" => {
            let player = sender_player?;
            let uuid = game::player_uuid(host, player)?;
            let name = arg_str(cmd, "name").unwrap_or(rules::DEFAULT_HOME_NAME);
            let pos = game::player_pos(host, player)?;
            let res = {
                let mut s = state.lock().unwrap();
                if !s.config.home.enabled {
                    return Some(Err("Homes are disabled.".to_owned()));
                }
                let max_homes = if admin { usize::MAX } else { s.config.max_homes };
                let min_y = s.config.home_min_y;
                let r = s.world.player_mut(uuid).set_home(name, pos.clone(), max_homes, min_y);
                if r.is_ok() {
                    s.dirty = true;
                }
                r
            };
            Some(match res {
                Ok(()) => Ok(format!("Home '{name}' set at {}.", pos.format_short())),
                Err(e) => Err(e.to_owned()),
            })
        }
        "home" => {
            let player = sender_player?;
            let uuid = game::player_uuid(host, player)?;
            let name = arg_str(cmd, "name").unwrap_or(rules::DEFAULT_HOME_NAME);
            let (timed, target) = {
                let s = state.lock().unwrap();
                let target = s
                    .world
                    .player(uuid)
                    .and_then(|p| p.get_home(name).cloned());
                (s.config.home.clone(), target)
            };
            let Some(target) = target else {
                return Some(Err(format!("Home '{name}' not found.")));
            };
            Some(initiate_timed_teleport(
                state, host, player, uuid, admin, "home", &timed, target, false,
            ))
        }
        "delhome" => {
            let player = sender_player?;
            let uuid = game::player_uuid(host, player)?;
            let name = arg_str(cmd, "name").unwrap_or(rules::DEFAULT_HOME_NAME);
            let deleted = {
                let mut s = state.lock().unwrap();
                let ok = s.world.player_mut(uuid).delete_home(name);
                if ok {
                    s.dirty = true;
                }
                ok
            };
            if deleted {
                Some(Ok(format!("Home '{name}' deleted.")))
            } else {
                Some(Err(format!("Home '{name}' not found.")))
            }
        }
        "listhomes" => {
            let target = arg_player(cmd, "player").or(sender_player)?;
            let uuid = game::player_uuid(host, target)?;
            let target_name = game::player_name(host, target);
            let homes = {
                let s = state.lock().unwrap();
                s.world
                    .player(uuid)
                    .map(|p| {
                        p.homes
                            .iter()
                            .map(|(k, v)| format!("• {k}: {}", v.format_short()))
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default()
            };
            if homes.is_empty() {
                Some(Ok(format!("Homes for {target_name}: none.")))
            } else {
                Some(Ok(format!("Homes for {target_name}:\n{}", homes.join("\n"))))
            }
        }

        // ---- Warps ----
        "setwarp" => {
            let player = sender_player?;
            let name = arg_str(cmd, "name")?;
            let pos = game::player_pos(host, player)?;
            let res = {
                let mut s = state.lock().unwrap();
                let r = s.world.set_warp(name, pos.clone());
                if r.is_ok() {
                    s.dirty = true;
                }
                r
            };
            Some(match res {
                Ok(()) => Ok(format!("Warp '{name}' set at {}.", pos.format_short())),
                Err(e) => Err(e.to_owned()),
            })
        }
        "delwarp" => {
            let name = arg_str(cmd, "name")?;
            let ok = {
                let mut s = state.lock().unwrap();
                let removed = s.world.delete_warp(name);
                if removed {
                    s.dirty = true;
                }
                removed
            };
            if ok {
                Some(Ok(format!("Warp '{name}' deleted.")))
            } else {
                Some(Err(format!("Warp '{name}' not found.")))
            }
        }
        "warp" => {
            let player = sender_player?;
            let uuid = game::player_uuid(host, player)?;
            let name = arg_str(cmd, "name")?;
            let (timed, target) = {
                let s = state.lock().unwrap();
                (s.config.warp.clone(), s.world.get_warp(name).cloned())
            };
            let Some(target) = target else {
                return Some(Err(format!("Warp '{name}' not found.")));
            };
            Some(initiate_timed_teleport(
                state, host, player, uuid, admin, "warp", &timed, target, false,
            ))
        }
        "listwarps" => {
            let warps = {
                let s = state.lock().unwrap();
                s.world
                    .warps
                    .iter()
                    .map(|(k, v)| format!("• {k}: {}", v.format_short()))
                    .collect::<Vec<_>>()
            };
            if warps.is_empty() {
                Some(Ok("Warps: none.".to_owned()))
            } else {
                Some(Ok(format!("Warps:\n{}", warps.join("\n"))))
            }
        }

        // ---- Spawn / PlayerSpawn / Back ----
        "spawn" => {
            let player = sender_player?;
            let uuid = game::player_uuid(host, player)?;
            let overworld = host.level("minecraft:overworld")?;
            let respawn = overworld.respawn_data(host)?;
            let target = TeleportPos::new(
                "minecraft:overworld",
                f64::from(respawn.pos[0]) + 0.5,
                f64::from(respawn.pos[1]),
                f64::from(respawn.pos[2]) + 0.5,
                respawn.yaw,
                respawn.pitch,
            );
            let timed = state.lock().unwrap().config.spawn.clone();
            Some(initiate_timed_teleport(
                state, host, player, uuid, admin, "spawn", &timed, target, false,
            ))
        }
        "playerspawn" => {
            let player = sender_player?;
            let uuid = game::player_uuid(host, player)?;
            let target = if let Some(rc) = player.respawn_config(host).flatten() {
                let bp = rc.position.pos();
                TeleportPos::new(
                    rc.position.dimension().to_string(),
                    f64::from(bp.x) + 0.5,
                    f64::from(bp.y) + 0.1,
                    f64::from(bp.z) + 0.5,
                    rc.yaw,
                    0.0,
                )
            } else {
                let overworld = host.level("minecraft:overworld")?;
                let respawn = overworld.respawn_data(host)?;
                TeleportPos::new(
                    "minecraft:overworld",
                    f64::from(respawn.pos[0]) + 0.5,
                    f64::from(respawn.pos[1]),
                    f64::from(respawn.pos[2]) + 0.5,
                    respawn.yaw,
                    respawn.pitch,
                )
            };
            let timed = state.lock().unwrap().config.playerspawn.clone();
            Some(initiate_timed_teleport(
                state,
                host,
                player,
                uuid,
                admin,
                "playerspawn",
                &timed,
                target,
                false,
            ))
        }
        "back" => {
            let player = sender_player?;
            let uuid = game::player_uuid(host, player)?;
            let (timed, target) = {
                let s = state.lock().unwrap();
                let pos = s
                    .world
                    .player(uuid)
                    .and_then(|p| p.teleport_history.last().cloned());
                (s.config.back.clone(), pos)
            };
            let Some(target) = target else {
                return Some(Err("Teleport history is empty.".to_owned()));
            };
            Some(initiate_timed_teleport(
                state, host, player, uuid, admin, "back", &timed, target, true,
            ))
        }

        // ---- TPA ----
        "tpa" | "tpahere" => {
            let player = sender_player?;
            let uuid = game::player_uuid(host, player)?;
            let target = arg_player(cmd, "target")?;
            let target_uuid = game::player_uuid(host, target)?;
            let here = root == "tpahere";
            let now = game::now_ms(host);
            let src_name = game::player_name(host, player);
            let dst_name = game::player_name(host, target);
            let res = {
                let mut s = state.lock().unwrap();
                if !s.config.tpa.enabled {
                    return Some(Err("TPA is disabled.".to_owned()));
                }
                s.tpa.create(uuid, target_uuid, here, now)
            };
            Some(match res {
                Ok(req) => {
                    let msg = if here {
                        format!("{src_name} requested that you teleport to them. Use /tpaccept {} or /tpdeny {}.", req.id, req.id)
                    } else {
                        format!("{src_name} requested to teleport to you. Use /tpaccept {} or /tpdeny {}.", req.id, req.id)
                    };
                    game::tell(host, target_uuid, msg);
                    Ok(format!("Teleport request #{} sent to {dst_name}.", req.id))
                }
                Err(e) => Err(e.to_owned()),
            })
        }
        "tpaccept" => {
            let player = sender_player?;
            let target_uuid = game::player_uuid(host, player)?;
            let id = arg_str(cmd, "id");
            let now = game::now_ms(host);
            let req = {
                let mut s = state.lock().unwrap();
                s.tpa.take_for_target_at(target_uuid, id, now, rules::TPA_TIMEOUT_MS)
            };
            let Some(req) = req else {
                return Some(Err("No matching pending teleport request.".to_owned()));
            };
            let Some(src_player) = host.player(req.source) else {
                return Some(Err("That player is no longer online.".to_owned()));
            };
            let timed = state.lock().unwrap().config.tpa.clone();
            if req.here {
                let Some(dest) = game::player_pos(host, src_player) else {
                    return Some(Err("Requester position unavailable.".to_owned()));
                };
                let res = initiate_timed_teleport(
                    state, host, player, target_uuid, admin, "tpa", &timed, dest, false,
                );
                if let Err(ref e) = res {
                    game::tell(host, req.source, format!("Teleport request failed: {e}"));
                }
                Some(res)
            } else {
                let Some(dest) = game::player_pos(host, player) else {
                    return Some(Err("Your position unavailable.".to_owned()));
                };
                let src_res = initiate_timed_teleport(
                    state,
                    host,
                    src_player,
                    req.source,
                    false,
                    "tpa",
                    &timed,
                    dest,
                    false,
                );
                match &src_res {
                    Ok(m) => game::tell(host, req.source, m.clone()),
                    Err(e) => game::tell(host, req.source, format!("Teleport request failed: {e}")),
                }
                Some(src_res.map(|_| "Teleport request accepted.".to_owned()))
            }
        }
        "tpdeny" => {
            let player = sender_player?;
            let target_uuid = game::player_uuid(host, player)?;
            let id = arg_str(cmd, "id");
            let now = game::now_ms(host);
            let req = {
                let mut s = state.lock().unwrap();
                s.tpa.take_for_target_at(target_uuid, id, now, rules::TPA_TIMEOUT_MS)
            };
            let Some(req) = req else {
                return Some(Err("No matching pending teleport request.".to_owned()));
            };
            game::tell(host, req.source, "Your teleport request was denied.");
            Some(Ok(format!("Denied teleport request #{}.", req.id)))
        }

        // ---- RTP ----
        "rtp" => {
            let player = sender_player?;
            let uuid = game::player_uuid(host, player)?;
            let dim = player
                .dimension(host)
                .map(|d| d.to_string())
                .unwrap_or_else(|| "minecraft:overworld".to_owned());
            let now = game::now_ms(host);
            let (timed, min_d, max_d, max_tries, seed) = {
                let mut s = state.lock().unwrap();
                if !s.config.rtp.enabled {
                    return Some(Err("/rtp is disabled.".to_owned()));
                }
                if !s.config.can_rtp(&dim, admin) {
                    return Some(Err(format!("/rtp is not allowed in {dim}.")));
                }
                let (custom_min, custom_max) = match (arg_int(cmd, "first"), arg_int(cmd, "second")) {
                    (Some(min_v), Some(max_v)) => (Some(min_v), Some(max_v)),
                    (Some(max_v), None) => (None, Some(max_v)),
                    _ => (None, None),
                };
                let min_d = if let Some(v) = custom_min {
                    if !admin && !s.config.rtp_allow_custom_min_max {
                        return Some(Err("Custom RTP min distance is not allowed.".to_owned()));
                    }
                    v
                } else {
                    s.config.rtp_min_distance
                };
                let max_d = if let Some(v) = custom_max {
                    if !admin && !s.config.rtp_allow_custom_max && !s.config.rtp_allow_custom_min_max {
                        return Some(Err("Custom RTP max distance is not allowed.".to_owned()));
                    }
                    v
                } else {
                    s.config.rtp_max_distance
                };
                if let Err(e) = s.config.validate_rtp_range(min_d, max_d) {
                    return Some(Err(e.to_owned()));
                }
                let seed = s.next_seed(now);
                (s.config.rtp.clone(), min_d, max_d, s.config.rtp_max_tries, seed)
            };
            let Some(level) = player.level(host) else {
                return Some(Err("Current level unavailable.".to_owned()));
            };
            let spawn = level
                .respawn_data(host)
                .map(|d| [d.pos[0], d.pos[2]])
                .unwrap_or([0, 0]);
            let Some(spot) = game::find_safe_rtp_spot(
                host, level, &dim, spawn[0], spawn[1], min_d, max_d, max_tries, seed,
            ) else {
                return Some(Err(
                    "Could not find a safe random teleport location.".to_owned(),
                ));
            };
            Some(initiate_timed_teleport(
                state, host, player, uuid, admin, "rtp", &timed, spot, false,
            ))
        }

        // ---- Admin Teleportation ----
        "tpx" => {
            let player = sender_player?;
            let uuid = game::player_uuid(host, player)?;
            let target_level = arg_dim(cmd, "dimension")?;
            let cur = game::player_pos(host, player)?;
            let dim_id = target_level
                .dimension()
                .id(host)
                .unwrap_or_else(|| "minecraft:overworld".to_owned());
            let target = TeleportPos::new(dim_id, cur.x, cur.y, cur.z, cur.yaw, cur.pitch);
            if !state.lock().unwrap().config.tpx {
                return Some(Err("/tpx is disabled.".to_owned()));
            }
            if game::teleport_player(host, player, &target) {
                let mut s = state.lock().unwrap();
                let max_back = s.config.max_back;
                s.world.player_mut(uuid).push_history(cur, max_back);
                s.dirty = true;
                Some(Ok(format!("Teleported to {}.", target.format_short())))
            } else {
                Some(Err("Dimension teleport failed.".to_owned()))
            }
        }
        "tpl" | "teleport_last" => {
            let player = sender_player?;
            let name = arg_str(cmd, "player")?;
            let target = {
                let s = state.lock().unwrap();
                if !s.config.tpl {
                    return Some(Err("/tpl is disabled.".to_owned()));
                }
                s.world
                    .find_player_by_name(name)
                    .and_then(|(_, p)| p.last_seen.clone())
            };
            let Some(target) = target else {
                return Some(Err(format!("No saved location found for '{name}'.")));
            };
            if game::teleport_player(host, player, &target) {
                Some(Ok(format!(
                    "Teleported to {name}'s last location: {}.",
                    target.format_short()
                )))
            } else {
                Some(Err("Teleport failed.".to_owned()))
            }
        }
        "tp_offline" => {
            let name = arg_str(cmd, "player")?;
            let new_pos = arg_vec3(cmd, "pos");
            if let Some(pos_arr) = new_pos {
                let cur_dim = cmd
                    .dimension
                    .id(host)
                    .unwrap_or_else(|| "minecraft:overworld".to_owned());
                let updated = {
                    let mut s = state.lock().unwrap();
                    if !s.config.tp_offline {
                        return Some(Err("/tp_offline is disabled.".to_owned()));
                    }
                    let Some((uuid, _)) = s.world.find_player_by_name(name) else {
                        return Some(Err(format!("Unknown player '{name}'.")));
                    };
                    let tp = TeleportPos::new(cur_dim, pos_arr[0], pos_arr[1], pos_arr[2], 0.0, 0.0);
                    s.world.player_mut(uuid).last_seen = Some(tp.clone());
                    s.dirty = true;
                    tp
                };
                Some(Ok(format!(
                    "Updated offline player '{name}' destination to {}.",
                    updated.format_short()
                )))
            } else {
                let player = sender_player?;
                let target = {
                    let s = state.lock().unwrap();
                    s.world
                        .find_player_by_name(name)
                        .and_then(|(_, p)| p.last_seen.clone())
                };
                let Some(target) = target else {
                    return Some(Err(format!("No offline location recorded for '{name}'.")));
                };
                if game::teleport_player(host, player, &target) {
                    Some(Ok(format!("Teleported to '{name}': {}.", target.format_short())))
                } else {
                    Some(Err("Teleport failed.".to_owned()))
                }
            }
        }
        "jump" => {
            let player = sender_player?;
            if !state.lock().unwrap().config.jump {
                return Some(Err("/jump is disabled.".to_owned()));
            }
            let entity = EntityRef::from(player);
            let Some(hit) = entity.pick(host, rules::JUMP_MAX_DISTANCE) else {
                return Some(Err("No block in sight.".to_owned()));
            };
            if hit.miss {
                return Some(Err("No block in sight.".to_owned()));
            }
            let cur = game::player_pos(host, player)?;
            let dest = TeleportPos::new(
                cur.dimension,
                f64::from(hit.block[0]) + 0.5,
                f64::from(hit.block[1]) + 1.0,
                f64::from(hit.block[2]) + 0.5,
                cur.yaw,
                cur.pitch,
            );
            if game::teleport_player(host, player, &dest) {
                Some(Ok(format!("Jumped to {}.", dest.format_short())))
            } else {
                Some(Err("Jump failed.".to_owned()))
            }
        }

        // ---- Cheat / Admin ----
        "heal" => {
            if !state.lock().unwrap().config.heal {
                return Some(Err("/heal is disabled.".to_owned()));
            }
            let target = arg_player(cmd, "player").or(sender_player)?;
            let living = LivingRef::new(EntityRef::from(target));
            let max_hp = living.max_health(host).unwrap_or(20.0);
            let _ = living.set_health(host, max_hp);
            let _ = target.set_food_level(host, 20);
            let _ = target.set_saturation(host, 20.0);
            let _ = EntityRef::from(target).clear_fire(host);
            let _ = living.remove_all_effects(host);
            Some(Ok(format!("Healed {}.", game::player_name(host, target))))
        }
        "feed" => {
            if !state.lock().unwrap().config.feed {
                return Some(Err("/feed is disabled.".to_owned()));
            }
            let target = arg_player(cmd, "player").or(sender_player)?;
            let _ = target.set_food_level(host, 20);
            let _ = target.set_saturation(host, 20.0);
            Some(Ok(format!("Fed {}.", game::player_name(host, target))))
        }
        "extinguish" => {
            if !state.lock().unwrap().config.extinguish {
                return Some(Err("/extinguish is disabled.".to_owned()));
            }
            let target = arg_player(cmd, "player").or(sender_player)?;
            let _ = EntityRef::from(target).clear_fire(host);
            Some(Ok(format!("Extinguished {}.", game::player_name(host, target))))
        }
        "fly" => {
            if !state.lock().unwrap().config.fly {
                return Some(Err("/fly is disabled.".to_owned()));
            }
            let target = arg_player(cmd, "player").or(sender_player)?;
            let uuid = game::player_uuid(host, target)?;
            let new_state = {
                let mut s = state.lock().unwrap();
                let val = {
                    let p = s.world.player_mut(uuid);
                    p.fly = !p.fly;
                    p.fly
                };
                s.dirty = true;
                val
            };
            game::apply_fly(host, target, new_state);
            let label = if new_state { "enabled" } else { "disabled" };
            Some(Ok(format!("Flight {label} for {}.", game::player_name(host, target))))
        }
        "god" => {
            if !state.lock().unwrap().config.god {
                return Some(Err("/god is disabled.".to_owned()));
            }
            let target = arg_player(cmd, "player").or(sender_player)?;
            let uuid = game::player_uuid(host, target)?;
            let new_state = {
                let mut s = state.lock().unwrap();
                let val = {
                    let p = s.world.player_mut(uuid);
                    p.god = !p.god;
                    p.god
                };
                s.dirty = true;
                val
            };
            game::apply_god(host, target, new_state);
            let label = if new_state { "enabled" } else { "disabled" };
            Some(Ok(format!("God mode {label} for {}.", game::player_name(host, target))))
        }
        "speed" => {
            if !state.lock().unwrap().config.speed {
                return Some(Err("/speed is disabled.".to_owned()));
            }
            let target = arg_player(cmd, "player").or(sender_player)?;
            let name = game::player_name(host, target);
            let Some(percent) = arg_int(cmd, "boost_percent") else {
                let living = LivingRef::new(EntityRef::from(target));
                let cur = living
                    .attribute_modifiers(host, "minecraft:movement_speed")
                    .and_then(|mods| {
                        mods.into_iter()
                            .find(|m| m.id.to_string() == rules::SPEED_MODIFIER_ID)
                    });
                return Some(match cur {
                    Some(m) => Ok(format!("{name} speed boost: {:.0}%.", m.amount * 100.0)),
                    None => Ok(format!("{name} has no speed boost.")),
                });
            };
            if let Err(e) = rules::speed_percent_to_modifier(percent) {
                return Some(Err(e.to_owned()));
            }
            if game::apply_speed_modifier(host, target, percent) {
                Some(Ok(format!("Set {name}'s speed boost to {percent}%.")))
            } else {
                Some(Err("Failed to update speed modifier.".to_owned()))
            }
        }
        "invsee" => {
            if !state.lock().unwrap().config.invsee {
                return Some(Err("/invsee is disabled.".to_owned()));
            }
            let viewer = sender_player?;
            let viewer_uuid = game::player_uuid(host, viewer)?;
            let target = arg_player(cmd, "player")?;
            let target_name = game::player_name(host, target);
            let mut items: Vec<Option<ItemStack>> = vec![None; 45];
            if let Some(slots) = target.inventory_slots(host) {
                for (slot, stack) in slots {
                    if (slot as usize) < items.len() {
                        items[slot as usize] = Some(stack);
                    }
                }
            }
            match host.open_menu(
                viewer_uuid,
                5,
                Text::literal(format!("Inventory: {target_name}")),
                items,
                MenuReplace::CloseFirst,
            ) {
                Ok(_) => Some(Ok(format!("Viewing {target_name}'s inventory (snapshot)."))),
                Err(e) => Some(Err(format!("Failed to open inventory view: {e:?}"))),
            }
        }
        "mute" => {
            if !state.lock().unwrap().config.mute {
                return Some(Err("/mute is disabled.".to_owned()));
            }
            let target = arg_player(cmd, "player")?;
            let uuid = game::player_uuid(host, target)?;
            let name = game::player_name(host, target);
            let spec = match arg_str(cmd, "duration") {
                Some(raw) => match DurationSpec::parse(raw) {
                    Ok(d) => d,
                    Err(e) => return Some(Err(e.to_owned())),
                },
                None => DurationSpec::Indefinite,
            };
            let now = game::now_ms(host);
            let until = match spec {
                DurationSpec::Indefinite => None,
                DurationSpec::Seconds(secs) => Some(now.saturating_add(secs.saturating_mul(1_000))),
            };
            {
                let mut s = state.lock().unwrap();
                let p = s.world.player_mut(uuid);
                p.muted = true;
                p.muted_until_ms = until;
                s.dirty = true;
            }
            Some(Ok(format!("Muted {name} ({}).", spec.format())))
        }
        "unmute" => {
            let target = arg_player(cmd, "player")?;
            let uuid = game::player_uuid(host, target)?;
            let name = game::player_name(host, target);
            {
                let mut s = state.lock().unwrap();
                let p = s.world.player_mut(uuid);
                p.muted = false;
                p.muted_until_ms = None;
                s.dirty = true;
            }
            Some(Ok(format!("Unmuted {name}.")))
        }
        "nicknamefor" => {
            let max_len = {
                let s = state.lock().unwrap();
                if !s.config.nick {
                    return Some(Err("/nicknamefor is disabled.".to_owned()));
                }
                s.config.max_nickname_len
            };
            let target = arg_player(cmd, "player")?;
            let uuid = game::player_uuid(host, target)?;
            let name = game::player_name(host, target);
            let raw = arg_str(cmd, "nickname").unwrap_or("");
            let nick = match rules::validate_nickname(raw, max_len) {
                Ok(n) => n,
                Err(e) => return Some(Err(e)),
            };
            {
                let mut s = state.lock().unwrap();
                s.world.player_mut(uuid).nickname = nick.clone();
                s.dirty = true;
            }
            game::apply_nickname(host, target, &nick);
            if nick.is_empty() {
                Some(Ok(format!("Reset {name}'s nickname.")))
            } else {
                Some(Ok(format!("Set {name}'s nickname to '{nick}'.")))
            }
        }

        // ---- Kits ----
        "give_me_kit" => {
            let player = sender_player?;
            let uuid = game::player_uuid(host, player)?;
            let name = arg_str(cmd, "name")?;
            let key = name.trim().to_ascii_lowercase();
            let now = game::now_ms(host);
            let kit = {
                let s = state.lock().unwrap();
                if !s.config.kit {
                    return Some(Err("Kits are disabled.".to_owned()));
                }
                let Some(kit) = s.world.kits.get(&key).cloned() else {
                    return Some(Err(format!("Kit '{name}' does not exist.")));
                };
                if let Some(p) = s.world.player(uuid) {
                    match p.check_kit_claim(&kit, now) {
                        KitClaimCheck::Allowed => {}
                        KitClaimCheck::OneTimeAlreadyClaimed => {
                            return Some(Err(format!("Kit '{name}' is one-time only and already claimed.")));
                        }
                        KitClaimCheck::OnCooldown { remaining_secs } => {
                            return Some(Err(format!(
                                "Kit '{name}' is on cooldown ({}).",
                                rules::format_duration_secs(remaining_secs)
                            )));
                        }
                    }
                }
                kit
            };
            let count = game::give_kit_items(host, player, &kit);
            if count == 0 && !kit.items.is_empty() {
                return Some(Err(format!("Failed to give items from kit '{}'.", kit.name)));
            }
            {
                let mut s = state.lock().unwrap();
                s.world.player_mut(uuid).mark_kit_claimed(&kit.name, now);
                s.dirty = true;
            }
            Some(Ok(format!("Claimed kit '{}' ({count} stacks).", kit.name)))
        }
        "kit" => match sub {
            Some("list") => {
                let lines = {
                    let s = state.lock().unwrap();
                    s.world
                        .kits
                        .values()
                        .map(|k| {
                            format!(
                                "• {} ({} items, cooldown: {}{})",
                                k.name,
                                k.items.len(),
                                k.cooldown_display(),
                                if k.autogrant { ", autogrant" } else { "" }
                            )
                        })
                        .collect::<Vec<_>>()
                };
                if lines.is_empty() {
                    Some(Ok("Kits: none.".to_owned()))
                } else {
                    Some(Ok(format!("Kits:\n{}", lines.join("\n"))))
                }
            }
            Some("show") => {
                let name = arg_str(cmd, "name")?;
                let key = name.trim().to_ascii_lowercase();
                let kit = state.lock().unwrap().world.kits.get(&key).cloned();
                let Some(kit) = kit else {
                    return Some(Err(format!("Kit '{name}' does not exist.")));
                };
                let items: Vec<String> = kit
                    .items
                    .iter()
                    .map(|i| format!("  • {} x{}", i.id, i.count))
                    .collect();
                Some(Ok(format!(
                    "Kit '{}' (cooldown: {}, autogrant: {}):\n{}",
                    kit.name,
                    kit.cooldown_display(),
                    kit.autogrant,
                    if items.is_empty() {
                        "  (empty)".to_owned()
                    } else {
                        items.join("\n")
                    }
                )))
            }
            Some("delete") => {
                let name = arg_str(cmd, "name")?;
                let key = name.trim().to_ascii_lowercase();
                let removed = {
                    let mut s = state.lock().unwrap();
                    let ok = s.world.kits.remove(&key).is_some();
                    if ok {
                        s.dirty = true;
                    }
                    ok
                };
                if removed {
                    Some(Ok(format!("Deleted kit '{name}'.")))
                } else {
                    Some(Err(format!("Kit '{name}' does not exist.")))
                }
            }
            Some("create_from_player_inv") | Some("create_from_player_hotbar") => {
                let player = sender_player?;
                let name = arg_str(cmd, "name")?;
                let key = match rules::validate_kit_name(name) {
                    Ok(k) => k,
                    Err(e) => return Some(Err(e.to_owned())),
                };
                let hotbar_only = sub == Some("create_from_player_hotbar");
                let cooldown_secs = match arg_str(cmd, "cooldown") {
                    Some(raw) => match DurationSpec::parse(raw) {
                        Ok(d) => d.to_secs_i64(),
                        Err(e) => return Some(Err(e.to_owned())),
                    },
                    None => 0,
                };
                let mut items = Vec::new();
                if let Some(slots) = player.inventory_slots(host) {
                    for (slot, stack) in slots {
                        if hotbar_only && slot >= 9 {
                            continue;
                        }
                        items.push(game::stack_to_kit_item(host, &stack));
                    }
                }
                if items.is_empty() {
                    return Some(Err("No items found to save into kit.".to_owned()));
                }
                let item_count = items.len();
                let mut s = state.lock().unwrap();
                if s.world.kits.contains_key(&key) {
                    return Some(Err(format!("Kit '{name}' already exists.")));
                }
                s.world.kits.insert(
                    key.clone(),
                    Kit {
                        name: key,
                        items,
                        cooldown_secs,
                        autogrant: false,
                    },
                );
                s.dirty = true;
                Some(Ok(format!("Created kit '{name}' with {item_count} item stacks.")))
            }
            Some("create_from_block_inv") => {
                let player = sender_player?;
                let name = arg_str(cmd, "name")?;
                let key = match rules::validate_kit_name(name) {
                    Ok(k) => k,
                    Err(e) => return Some(Err(e.to_owned())),
                };
                let cooldown_secs = match arg_str(cmd, "cooldown") {
                    Some(raw) => match DurationSpec::parse(raw) {
                        Ok(d) => d.to_secs_i64(),
                        Err(e) => return Some(Err(e.to_owned())),
                    },
                    None => 0,
                };
                let Some((level, pos)) = game::focused_block(host, player, 6.0) else {
                    return Some(Err("No target block in view.".to_owned()));
                };
                let items = match game::read_block_container_items(host, level, pos) {
                    Ok(items) => items,
                    Err(e) => return Some(Err(e.to_owned())),
                };
                if items.is_empty() {
                    return Some(Err("No items found in focused block inventory.".to_owned()));
                }
                let item_count = items.len();
                let mut s = state.lock().unwrap();
                if s.world.kits.contains_key(&key) {
                    return Some(Err(format!("Kit '{name}' already exists.")));
                }
                s.world.kits.insert(
                    key.clone(),
                    Kit {
                        name: key,
                        items,
                        cooldown_secs,
                        autogrant: false,
                    },
                );
                s.dirty = true;
                Some(Ok(format!(
                    "Created kit '{name}' from block inventory with {item_count} item stacks."
                )))
            }
            Some("put_in_block_inv") => {
                let player = sender_player?;
                let name = arg_str(cmd, "name")?;
                let key = name.trim().to_ascii_lowercase();
                let kit = state.lock().unwrap().world.kits.get(&key).cloned();
                let Some(kit) = kit else {
                    return Some(Err(format!("Kit '{name}' does not exist.")));
                };
                let Some((level, pos)) = game::focused_block(host, player, 6.0) else {
                    return Some(Err("No target block in view.".to_owned()));
                };
                match game::put_kit_in_block_container(host, level, pos, &kit) {
                    Ok((inserted, skipped)) if skipped == 0 => Some(Ok(format!(
                        "Added {inserted} item(s) from kit '{}' to focused inventory.",
                        kit.name
                    ))),
                    Ok((inserted, skipped)) => Some(Ok(format!(
                        "Added {inserted} item(s) from kit '{}' to focused inventory ({skipped} did not fit).",
                        kit.name
                    ))),
                    Err(e) => Some(Err(e)),
                }
            }
            Some("give") => {
                let name = arg_str(cmd, "name")?;
                let key = name.trim().to_ascii_lowercase();
                let players = arg_players(cmd, "players")?;
                let kit = state.lock().unwrap().world.kits.get(&key).cloned();
                let Some(kit) = kit else {
                    return Some(Err(format!("Kit '{name}' does not exist.")));
                };
                for p in &players {
                    game::give_kit_items(host, *p, &kit);
                }
                Some(Ok(format!("Gave kit '{}' to {} player(s).", kit.name, players.len())))
            }
            Some("cooldown") => {
                let name = arg_str(cmd, "name")?;
                let key = name.trim().to_ascii_lowercase();
                let cd_secs = match arg_str(cmd, "cooldown") {
                    Some(raw) => match DurationSpec::parse(raw) {
                        Ok(d) => d.to_secs_i64(),
                        Err(e) => return Some(Err(e.to_owned())),
                    },
                    None => 0,
                };
                let updated = {
                    let mut s = state.lock().unwrap();
                    if let Some(kit) = s.world.kits.get_mut(&key) {
                        kit.cooldown_secs = cd_secs;
                        let disp = kit.cooldown_display();
                        s.dirty = true;
                        Some(disp)
                    } else {
                        None
                    }
                };
                match updated {
                    Some(disp) => Some(Ok(format!("Updated cooldown for kit '{name}' to {disp}."))),
                    None => Some(Err(format!("Kit '{name}' does not exist."))),
                }
            }
            Some("reset_cooldown") => {
                let name = arg_str(cmd, "name")?;
                let target = arg_player(cmd, "player");
                if let Some(t) = target {
                    let uuid = game::player_uuid(host, t)?;
                    let mut s = state.lock().unwrap();
                    s.world.player_mut(uuid).reset_kit_cooldown(name);
                    s.dirty = true;
                    Some(Ok(format!(
                        "Reset cooldown for kit '{name}' on {}.",
                        game::player_name(host, t)
                    )))
                } else {
                    let mut s = state.lock().unwrap();
                    for p in s.world.players.values_mut() {
                        p.reset_kit_cooldown(name);
                    }
                    s.dirty = true;
                    Some(Ok(format!("Reset cooldown for kit '{name}' for all players.")))
                }
            }
            Some("set_autogrant") => {
                let name = arg_str(cmd, "name")?;
                let grant = arg_bool(cmd, "grant")?;
                let key = name.trim().to_ascii_lowercase();
                let ok = {
                    let mut s = state.lock().unwrap();
                    if let Some(kit) = s.world.kits.get_mut(&key) {
                        kit.autogrant = grant;
                        s.dirty = true;
                        true
                    } else {
                        false
                    }
                };
                if ok {
                    Some(Ok(format!("Set autogrant for kit '{name}' to {grant}.")))
                } else {
                    Some(Err(format!("Kit '{name}' does not exist.")))
                }
            }
            _ => None,
        },

        // ---- Chat & Misc ----
        "nickname" | "nick" => {
            let max_len = {
                let s = state.lock().unwrap();
                if !s.config.nick {
                    return Some(Err("/nickname is disabled.".to_owned()));
                }
                s.config.max_nickname_len
            };
            let player = sender_player?;
            let uuid = game::player_uuid(host, player)?;
            let raw = arg_str(cmd, "nickname").unwrap_or("");
            let nick = match rules::validate_nickname(raw, max_len) {
                Ok(n) => n,
                Err(e) => return Some(Err(e)),
            };
            {
                let mut s = state.lock().unwrap();
                s.world.player_mut(uuid).nickname = nick.clone();
                s.dirty = true;
            }
            game::apply_nickname(host, player, &nick);
            if nick.is_empty() {
                Some(Ok("Nickname reset.".to_owned()))
            } else {
                Some(Ok(format!("Nickname set to '{nick}'.")))
            }
        }
        "recording" | "rec" => {
            if !state.lock().unwrap().config.rec {
                return Some(Err("/recording is disabled.".to_owned()));
            }
            let player = sender_player?;
            let uuid = game::player_uuid(host, player)?;
            let name = game::player_name(host, player);
            let now_rec = {
                let mut s = state.lock().unwrap();
                let val = {
                    let p = s.world.player_mut(uuid);
                    p.recording = if p.recording == RecordingStatus::Recording {
                        RecordingStatus::None
                    } else {
                        RecordingStatus::Recording
                    };
                    p.recording == RecordingStatus::Recording
                };
                s.dirty = true;
                val
            };
            let msg = if now_rec {
                format!("{name} is now recording!")
            } else {
                format!("{name} is no longer recording.")
            };
            game::broadcast(host, msg.clone());
            Some(Ok(msg))
        }
        "streaming" => {
            if !state.lock().unwrap().config.rec {
                return Some(Err("/streaming is disabled.".to_owned()));
            }
            let player = sender_player?;
            let uuid = game::player_uuid(host, player)?;
            let name = game::player_name(host, player);
            let now_stream = {
                let mut s = state.lock().unwrap();
                let val = {
                    let p = s.world.player_mut(uuid);
                    p.recording = if p.recording == RecordingStatus::Streaming {
                        RecordingStatus::None
                    } else {
                        RecordingStatus::Streaming
                    };
                    p.recording == RecordingStatus::Streaming
                };
                s.dirty = true;
                val
            };
            let msg = if now_stream {
                format!("{name} is now streaming!")
            } else {
                format!("{name} is no longer streaming.")
            };
            game::broadcast(host, msg.clone());
            Some(Ok(msg))
        }
        "kickme" => {
            if !state.lock().unwrap().config.kickme {
                return Some(Err("/kickme is disabled.".to_owned()));
            }
            let player = sender_player?;
            let _ = player.disconnect(host, Text::literal("You kicked yourself."));
            Some(Ok("Disconnected.".to_owned()))
        }
        "hat" => {
            if !state.lock().unwrap().config.hat {
                return Some(Err("/hat is disabled.".to_owned()));
            }
            let player = sender_player?;
            let living = LivingRef::new(EntityRef::from(player));
            let main = living.hand_item(host, Hand::Main);
            let head = living.equipment(host, EquipmentSlot::Head);
            let _ = living.set_equipment(host, EquipmentSlot::Head, main);
            let _ = living.set_hand_item(host, Hand::Main, head);
            Some(Ok("Swapped held item with head slot.".to_owned()))
        }
        "enderchest" | "ec" => {
            if !state.lock().unwrap().config.enderchest {
                return Some(Err("/enderchest is disabled.".to_owned()));
            }
            let player = sender_player?;
            if player.open_ender_chest(host) {
                Some(Ok("Opened ender chest.".to_owned()))
            } else {
                Some(Err("Could not open ender chest.".to_owned()))
            }
        }
        "trashcan" | "trash" => {
            if !state.lock().unwrap().config.trashcan {
                return Some(Err("/trashcan is disabled.".to_owned()));
            }
            let player = sender_player?;
            let uuid = game::player_uuid(host, player)?;
            match host.open_menu(
                uuid,
                game::TRASH_ROWS,
                Text::literal("Trash Can"),
                Vec::new(),
                MenuReplace::CloseFirst,
            ) {
                Ok(window) => {
                    // The menu it replaced is closed by now, so this entry is the new one's.
                    if let Some(window) = window {
                        state.lock().unwrap().trash.insert(uuid, window);
                    }
                    Some(Ok("Opened trash can (items placed inside are discarded on close).".to_owned()))
                }
                Err(e) => Some(Err(format!("Failed to open trash can: {e:?}"))),
            }
        }
        "crafting" | "craft" => {
            if !state.lock().unwrap().config.crafting {
                return Some(Err("/crafting is disabled.".to_owned()));
            }
            let player = sender_player?;
            Some(game::open_virtual_station(host, player, "minecraft:crafting").map(|_| "Opened crafting table.".to_owned()))
        }
        "anvil" => {
            if !state.lock().unwrap().config.anvil {
                return Some(Err("/anvil is disabled.".to_owned()));
            }
            let player = sender_player?;
            Some(game::open_virtual_station(host, player, "minecraft:anvil").map(|_| "Opened anvil.".to_owned()))
        }
        "smithing" => {
            if !state.lock().unwrap().config.smithing {
                return Some(Err("/smithing is disabled.".to_owned()));
            }
            let player = sender_player?;
            Some(game::open_virtual_station(host, player, "minecraft:smithing").map(|_| "Opened smithing table.".to_owned()))
        }
        "stonecutter" => {
            if !state.lock().unwrap().config.stonecutter {
                return Some(Err("/stonecutter is disabled.".to_owned()));
            }
            let player = sender_player?;
            Some(game::open_virtual_station(host, player, "minecraft:stonecutter").map(|_| "Opened stonecutter.".to_owned()))
        }
        "open" => {
            let player = sender_player?;
            let (enabled, menu_id, label) = {
                let s = state.lock().unwrap();
                match sub {
                    Some("crafting") => (s.config.crafting, "minecraft:crafting", "crafting table"),
                    Some("anvil") => (s.config.anvil, "minecraft:anvil", "anvil"),
                    Some("smithing") => (s.config.smithing, "minecraft:smithing", "smithing table"),
                    Some("stonecutter") => (s.config.stonecutter, "minecraft:stonecutter", "stonecutter"),
                    _ => return None,
                }
            };
            if !enabled {
                return Some(Err(format!("/open {} is disabled.", sub.unwrap_or(""))));
            }
            Some(game::open_virtual_station(host, player, menu_id).map(|_| format!("Opened {label}.")))
        }
        "near" => {
            let max_non_op = {
                let s = state.lock().unwrap();
                if !s.config.near {
                    return Some(Err("/near is disabled.".to_owned()));
                }
                s.config.near_non_op_max_radius
            };
            let target = arg_player(cmd, "player").or(sender_player)?;
            let target_uuid = game::player_uuid(host, target)?;
            let target_pos = game::player_pos(host, target)?;
            let requested = arg_int(cmd, "radius").unwrap_or(rules::NEAR_DEFAULT_RADIUS);
            let (radius, clamped) = rules::resolve_near_radius_with_max(requested, admin, max_non_op);
            let r_sq = f64::from(radius) * f64::from(radius);
            let online = host.players().server_players();
            let mut found = Vec::new();
            for other in online {
                let Some(ou) = game::player_uuid(host, other) else {
                    continue;
                };
                if ou == target_uuid {
                    continue;
                }
                let Some(op) = game::player_pos(host, other) else {
                    continue;
                };
                if op.same_dimension(&target_pos) && op.distance_sq(&target_pos) <= r_sq {
                    let dist = op.distance_to(&target_pos);
                    found.push((dist, game::player_name(host, other)));
                }
            }
            found.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut header = format!("{} player(s) within {radius}m:", found.len());
            if clamped {
                header.push_str(" (radius capped)");
            }
            if found.is_empty() {
                Some(Ok(header))
            } else {
                let lines: Vec<String> = found
                    .into_iter()
                    .map(|(d, n)| format!("• {n} - {d:.2}m"))
                    .collect();
                Some(Ok(format!("{header}\n{}", lines.join("\n"))))
            }
        }
        "leaderboard" => {
            if !state.lock().unwrap().config.leaderboard {
                return Some(Err("/leaderboard is disabled.".to_owned()));
            }
            let kind = match arg_str(cmd, "kind") {
                None => {
                    let names: Vec<&str> = LeaderboardKind::ALL.iter().map(|k| k.id()).collect();
                    return Some(Ok(format!("Leaderboards: {}", names.join(", "))));
                }
                Some(raw) => match LeaderboardKind::parse(raw) {
                    Some(k) => k,
                    None => {
                        let names: Vec<&str> = LeaderboardKind::ALL.iter().map(|k| k.id()).collect();
                        return Some(Err(format!("Unknown leaderboard '{raw}'. Available: {}", names.join(", "))));
                    }
                },
            };
            let online = host.players().server_players();
            let mut entries: Vec<(f64, String, String)> = Vec::new();
            for p in online {
                if kind == LeaderboardKind::DeathsPerHour {
                    let deaths = p.stat(host, StatType::Custom, "minecraft:deaths").unwrap_or(0);
                    let play_time = p.stat(host, StatType::Custom, "minecraft:play_time").unwrap_or(0);
                    if let Some((score, formatted)) = rules::compute_deaths_per_hour(deaths, play_time) {
                        entries.push((score, formatted, game::player_name(host, p)));
                    }
                } else {
                    let val = p.stat(host, StatType::Custom, kind.stat_key()).unwrap_or(0);
                    if val > 0 {
                        entries.push((
                            f64::from(val),
                            kind.format_value(val),
                            game::player_name(host, p),
                        ));
                    }
                }
            }
            entries.sort_by(|a, b| b.0.total_cmp(&a.0));
            if entries.is_empty() {
                Some(Ok(format!("== {} ==\nNo data yet.", kind.display_name())))
            } else {
                let lines: Vec<String> = entries
                    .into_iter()
                    .take(20)
                    .enumerate()
                    .map(|(i, (_, formatted, name))| format!("{:02}. {name}: {formatted}", i + 1))
                    .collect();
                Some(Ok(format!("== {} ==\n{}", kind.display_name(), lines.join("\n"))))
            }
        }
        _ => None,
    }
}

#[mod_api::horizon_mod]
impl Hooks for Ftbessentials {
    fn register(&self, _r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

    /// The game keeps one value of a mod for every world it opens: forget the world before.
    fn server_about_to_start(
        &self,
        _host: &mut dyn ServerHost,
        _event: &mut ServerAboutToStartEvent,
    ) {
        *self.state.lock().unwrap() = RuntimeState::default();
    }

    fn server_started(&self, host: &mut dyn ServerHost, _event: &mut ServerStartedEvent) {
        let config = game::load_config(host);
        let world = game::load_world_data(host);
        let mut s = self.state.lock().unwrap();
        match config {
            Ok((config, _)) => s.config = config,
            Err(e) => eprintln!("[ftbessentials] config.toml could not be read, using the defaults: {e:?}"),
        }
        match world {
            Ok(world) => {
                s.world = world;
                s.loaded = true;
            }
            Err(e) => eprintln!("[ftbessentials] the world's data could not be read and is left alone: {e:?}"),
        }
        s.dirty = false;
    }

    fn world_save_start(&self, host: &mut dyn ServerHost, _event: &mut WorldSaveStartEvent) {
        self.save(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _event: &mut ServerStoppingEvent) {
        self.save(host);
    }

    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        let ours = self.state.lock().unwrap().trash.get(&event.uuid) == Some(&event.window);
        if ours && let Some(menu) = host.menu(event.uuid, event.window) {
            game::click_trash(host, menu, event);
        }
    }

    fn menu_closed(&self, _host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        let mut s = self.state.lock().unwrap();
        if s.trash.get(&event.uuid) == Some(&event.window) {
            s.trash.remove(&event.uuid);
        }
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        event.commands.extend(all_commands());
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        match dispatch_command(&self.state, host, event.source, event.command) {
            None => Flow::Continue,
            Some(Ok(msg)) => {
                game::feedback(host, msg);
                Flow::Cancel
            }
            Some(Err(err)) => {
                game::fail(host, err);
                Flow::Cancel
            }
        }
    }

    fn player_logged_in(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerLoggedInEvent<'_>,
    ) {
        let now = game::now_ms(host);
        let login_pos = host
            .player(event.player)
            .and_then(|p| game::player_pos(host, p));
        let (nick, fly, god, autogrants) = {
            let mut s = self.state.lock().unwrap();
            let kits_snapshot: Vec<Kit> = s
                .world
                .kits
                .values()
                .filter(|k| k.autogrant)
                .cloned()
                .collect();
            let p = s.world.player_mut(event.player);
            p.last_known_name = event.name.to_owned();
            if let Some(pos) = login_pos {
                p.last_seen = Some(pos);
            }
            let nick = p.nickname.clone();
            let fly = p.fly;
            let god = p.god;
            let autogrants: Vec<Kit> = kits_snapshot
                .into_iter()
                .filter(|k| p.check_kit_claim(k, now) == KitClaimCheck::Allowed)
                .collect();
            for k in &autogrants {
                p.mark_kit_claimed(&k.name, now);
            }
            s.dirty = true;
            (nick, fly, god, autogrants)
        };
        if let Some(player) = host.player(event.player) {
            if !nick.is_empty() {
                game::apply_nickname(host, player, &nick);
            }
            if fly {
                game::apply_fly(host, player, true);
            }
            if god {
                game::apply_god(host, player, true);
            }
            for kit in &autogrants {
                game::give_kit_items(host, player, kit);
            }
        }
    }

    fn player_logged_out(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerLoggedOutEvent<'_>,
    ) {
        let pos = host
            .player(event.player)
            .and_then(|p| game::player_pos(host, p));
        let mut s = self.state.lock().unwrap();
        s.warmups.cancel(event.player);
        s.tpa.remove_player(event.player);
        let p = s.world.player_mut(event.player);
        p.last_known_name = event.name.to_owned();
        if let Some(pos) = pos {
            p.last_seen = Some(pos);
        }
        s.dirty = true;
    }

    fn player_died(&self, host: &mut dyn ServerHost, event: &mut PlayerDiedEvent<'_>) {
        let pos = host
            .player(event.player)
            .and_then(|p| game::player_pos(host, p));
        let mut s = self.state.lock().unwrap();
        let _ = s.warmups.cancel(event.player);
        if let Some(pos) = pos {
            let max_back = s.config.max_back;
            s.world.player_mut(event.player).push_history(pos, max_back);
            s.dirty = true;
        }
    }

    fn player_changed_dimension(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerChangedDimensionEvent<'_>,
    ) {
        let cancelled = self.state.lock().unwrap().warmups.cancel(event.player).is_some();
        if cancelled {
            game::tell(host, event.player, "Teleportation interrupted!");
        }
    }

    fn player_teleport_cause(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut PlayerTeleportCauseEvent<'_>,
    ) {
        let mut s = self.state.lock().unwrap();
        if s.config.back_on_death_only {
            return;
        }
        let max_back = s.config.max_back;
        let from_pos = TeleportPos::new(
            event.dimension,
            event.from[0],
            event.from[1],
            event.from[2],
            0.0,
            0.0,
        );
        s.world.player_mut(event.player).push_history(from_pos, max_back);
        s.dirty = true;
    }

    fn server_chat(&self, host: &mut dyn ServerHost, event: &mut ServerChatEvent<'_>) -> Flow {
        let now = game::now_ms(host);
        let muted = {
            let mut s = self.state.lock().unwrap();
            let was_muted = s.world.player(event.player).is_some_and(|p| p.muted);
            let res = s
                .world
                .player_mut(event.player)
                .check_muted(now);
            if was_muted && res.is_none() {
                s.dirty = true;
            }
            res
        };
        if let Some(remaining) = muted {
            let msg = match remaining {
                Some(secs) => format!(
                    "You are muted ({} remaining).",
                    rules::format_duration_secs(secs)
                ),
                None => "You are muted indefinitely.".to_owned(),
            };
            game::tell(host, event.player, msg);
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { world_running: true }) {
            return;
        }
        let now = game::now_ms(host);
        let (has_warmups, do_prune) = {
            let mut s = self.state.lock().unwrap();
            s.tick_counter += 1;
            (!s.warmups.is_empty(), s.tick_counter % 20 == 0)
        };

        if do_prune {
            let (expired, persist_flags) = {
                let mut s = self.state.lock().unwrap();
                let expired = s.tpa.prune_expired(now, rules::TPA_TIMEOUT_MS);
                let persist_flags: Vec<(u128, bool, bool)> = s
                    .world
                    .players
                    .iter()
                    .filter(|(_, p)| p.fly || p.god)
                    .map(|(&u, p)| (u, p.fly, p.god))
                    .collect();
                (expired, persist_flags)
            };
            for req in expired {
                game::tell(host, req.source, format!("Teleport request #{} expired.", req.id));
            }
            // Match upstream FTBEEventHandler.playerTickPost: keep fly/god enabled if cleared.
            for (uuid, fly, god) in persist_flags {
                if let Some(player) = host.player(uuid)
                    && let Some(abilities) = player.abilities(host)
                {
                    if god && !abilities.invulnerable {
                        game::apply_god(host, player, true);
                    }
                    if fly && !abilities.may_fly {
                        game::apply_fly(host, player, true);
                    }
                }
            }
        }

        if !has_warmups {
            return;
        }

        let online = host.players().server_players();
        let mut positions = BTreeMap::new();
        let mut healths = BTreeMap::new();
        for p in online {
            if let (Some(u), Some(pos)) = (game::player_uuid(host, p), game::player_pos(host, p)) {
                positions.insert(u, pos);
                if let Some(hp) = game::player_health(host, p) {
                    healths.insert(u, hp);
                }
            }
        }

        let result = {
            let mut s = self.state.lock().unwrap();
            let threshold = rules::WARMUP_MOVE_THRESHOLD;
            s.warmups.tick_with_health(now, &positions, &healths, threshold)
        };

        for entry in result.cancelled_moved {
            game::tell(host, entry.player, "Teleport cancelled because you moved.");
        }

        for entry in result.cancelled_damaged {
            game::tell(host, entry.player, "Teleportation interrupted!");
        }

        for entry in result.completed {
            let Some(player) = host.player(entry.player) else {
                continue;
            };
            if game::teleport_player(host, player, &entry.target) {
                {
                    let mut s = self.state.lock().unwrap();
                    let max_back = s.config.max_back;
                    let back_on_death_only = s.config.back_on_death_only;
                    if entry.pop_history {
                        let _ = s.world.player_mut(entry.player).pop_history();
                    } else if !back_on_death_only {
                        s.world
                            .player_mut(entry.player)
                            .push_history(entry.start_pos.clone(), max_back);
                    }
                    s.world
                        .player_mut(entry.player)
                        .cooldowns
                        .insert(entry.command_key.clone(), now);
                    s.dirty = true;
                }
                game::tell(host, entry.player, format!("Teleported to {}.", entry.target.format_short()));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_all_commands_on_fake_host() {
        let mod_inst = Ftbessentials::default();
        let entries = vec![ModEntry::new("ftbessentials", Box::new(mod_inst.clone()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut cmds = Vec::new();
            let mut ev = RegisterCommandsEvent { commands: &mut cmds };
            mod_inst.register_commands(&mut host, &mut ev);
            assert!(cmds.len() >= 45, "expected comprehensive command set, got {}", cmds.len());
            assert!(cmds.iter().any(|c| c.usage == "home [name:word]"));
            assert!(cmds.iter().any(|c| c.usage == "sethome [name:word]"));
            assert!(cmds.iter().any(|c| c.usage == "rtp [first:integer] [second:integer]"));
            assert!(cmds.iter().any(|c| c.usage == "kit create_from_player_inv <name:word> [cooldown:text]"));
            assert!(cmds.iter().any(|c| c.usage == "kit create_from_block_inv <name:word> [cooldown:text]"));
            assert!(cmds.iter().any(|c| c.usage == "kit put_in_block_inv <name:word>"));
            assert!(cmds.iter().any(|c| c.usage == "open anvil"));
            assert!(cmds.iter().any(|c| c.usage == "open crafting"));
            assert!(cmds.iter().any(|c| c.usage == "open smithing"));
            assert!(cmds.iter().any(|c| c.usage == "open stonecutter"));
            assert!(cmds.iter().any(|c| c.usage == "near <player:player> [radius:integer]"));
            assert!(cmds.iter().any(|c| c.usage == "ftbessentials reload"));
            assert!(cmds.iter().any(|c| c.usage == "trashcan"));
            assert!(cmds.iter().any(|c| c.usage == "enderchest"));
        });
    }

    #[test]
    fn status_command_and_mute_state_roundtrip() {
        let mod_inst = Ftbessentials::default();
        let entries = vec![ModEntry::new("ftbessentials", Box::new(mod_inst.clone()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let src = CommandSource::Console {
                permission: PermissionLevel::from_level(4),
            };
            let dim = host.level.level().dimension();
            let inv = CommandInvocation::new(
                vec!["ftbessentials".to_owned()],
                vec![],
                dim,
                [0.0, 64.0, 0.0],
            );
            let res = dispatch_command(&mod_inst.state, &mut host, &src, &inv);
            assert!(matches!(res, Some(Ok(ref s)) if s.contains("FTB Essentials")));

            // Verify warp set/list/delete flow through dispatch_command
            let mut s = mod_inst.state.lock().unwrap();
            s.world
                .set_warp("spawn_hub", TeleportPos::new("minecraft:overworld", 0.5, 70.0, 0.5, 0.0, 0.0))
                .unwrap();
            drop(s);

            let list_inv = CommandInvocation::new(
                vec!["listwarps".to_owned()],
                vec![],
                dim,
                [0.0, 64.0, 0.0],
            );
            let listed = dispatch_command(&mod_inst.state, &mut host, &src, &list_inv);
            assert!(matches!(listed, Some(Ok(ref s)) if s.contains("spawn_hub")));

            let del_inv = CommandInvocation::new(
                vec!["delwarp".to_owned()],
                vec![CommandArgument::new(
                    "name".to_owned(),
                    CommandArgumentValue::String("spawn_hub".to_owned()),
                )],
                dim,
                [0.0, 64.0, 0.0],
            );
            let deleted = dispatch_command(&mod_inst.state, &mut host, &src, &del_inv);
            assert!(matches!(deleted, Some(Ok(_))));
            assert!(mod_inst.state.lock().unwrap().world.warps.is_empty());
        });
    }

    #[test]
    fn mute_blocks_server_chat_and_expires() {
        let mod_inst = Ftbessentials::default();
        let entries = vec![ModEntry::new("ftbessentials", Box::new(mod_inst.clone()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let uuid = 0xDEAD_BEEF_u128;
            {
                let mut s = mod_inst.state.lock().unwrap();
                let p = s.world.player_mut(uuid);
                p.muted = true;
                p.muted_until_ms = None;
            }
            let mut msg = Text::literal("hello");
            let mut replies = Vec::new();
            let mut ev = ServerChatEvent {
                player_id: 1,
                player: uuid,
                username: "Tester",
                raw_text: "hello",
                message: &mut msg,
                replies: &mut replies,
                cancelled: false,
            };
            assert!(matches!(mod_inst.server_chat(&mut host, &mut ev), Flow::Cancel));
            assert!(ev.cancelled);

            // Expired timed mute unmutes automatically and lets chat through.
            {
                let mut s = mod_inst.state.lock().unwrap();
                let p = s.world.player_mut(uuid);
                p.muted = true;
                p.muted_until_ms = Some(1);
            }
            let mut msg2 = Text::literal("back");
            let mut replies2 = Vec::new();
            let mut ev2 = ServerChatEvent {
                player_id: 1,
                player: uuid,
                username: "Tester",
                raw_text: "back",
                message: &mut msg2,
                replies: &mut replies2,
                cancelled: false,
            };
            assert!(matches!(mod_inst.server_chat(&mut host, &mut ev2), Flow::Continue));
            assert!(!ev2.cancelled);
            assert!(!mod_inst.state.lock().unwrap().world.player(uuid).unwrap().muted);
        });
    }

    #[test]
    fn kit_admin_commands_manage_lifecycle() {
        let mod_inst = Ftbessentials::default();
        let entries = vec![ModEntry::new("ftbessentials", Box::new(mod_inst.clone()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let dim = host.level.level().dimension();
            let src = CommandSource::Console {
                permission: PermissionLevel::from_level(4),
            };
            mod_inst.state.lock().unwrap().world.kits.insert(
                "starter".to_owned(),
                Kit {
                    name: "starter".to_owned(),
                    items: vec![rules::KitItem {
                        id: "minecraft:bread".to_owned(),
                        count: 8,
                        snbt: None,
                    }],
                    cooldown_secs: 60,
                    autogrant: false,
                },
            );

            let list_inv = CommandInvocation::new(
                vec!["kit".to_owned(), "list".to_owned()],
                vec![],
                dim,
                [0.0, 64.0, 0.0],
            );
            let listed = dispatch_command(&mod_inst.state, &mut host, &src, &list_inv);
            assert!(matches!(listed, Some(Ok(ref s)) if s.contains("starter")));

            let ag_inv = CommandInvocation::new(
                vec!["kit".to_owned(), "set_autogrant".to_owned()],
                vec![
                    CommandArgument::new("name".to_owned(), CommandArgumentValue::String("starter".to_owned())),
                    CommandArgument::new("grant".to_owned(), CommandArgumentValue::Boolean(true)),
                ],
                dim,
                [0.0, 64.0, 0.0],
            );
            assert!(matches!(dispatch_command(&mod_inst.state, &mut host, &src, &ag_inv), Some(Ok(_))));
            assert!(mod_inst.state.lock().unwrap().world.kits["starter"].autogrant);

            let cd_inv = CommandInvocation::new(
                vec!["kit".to_owned(), "cooldown".to_owned()],
                vec![
                    CommandArgument::new("name".to_owned(), CommandArgumentValue::String("starter".to_owned())),
                    CommandArgument::new("cooldown".to_owned(), CommandArgumentValue::String("*".to_owned())),
                ],
                dim,
                [0.0, 64.0, 0.0],
            );
            assert!(matches!(dispatch_command(&mod_inst.state, &mut host, &src, &cd_inv), Some(Ok(_))));
            assert_eq!(mod_inst.state.lock().unwrap().world.kits["starter"].cooldown_secs, -1);

            let del_inv = CommandInvocation::new(
                vec!["kit".to_owned(), "delete".to_owned()],
                vec![CommandArgument::new("name".to_owned(), CommandArgumentValue::String("starter".to_owned()))],
                dim,
                [0.0, 64.0, 0.0],
            );
            assert!(matches!(dispatch_command(&mod_inst.state, &mut host, &src, &del_inv), Some(Ok(_))));
            assert!(mod_inst.state.lock().unwrap().world.kits.is_empty());
        });
    }

    #[test]
    fn command_usages_have_unique_argument_prefixes() {
        let mut seen = std::collections::BTreeSet::new();
        for cmd in all_commands() {
            let mut key = Vec::new();
            for tok in cmd.usage.split_whitespace() {
                if (tok.starts_with('<') && tok.ends_with('>'))
                    || (tok.starts_with('[') && tok.ends_with(']'))
                {
                    let inner = &tok[1..tok.len() - 1];
                    let (_, kind) = inner.split_once(':').unwrap();
                    key.push(format!("<{kind}>"));
                } else {
                    key.push(tok.to_owned());
                }
            }
            let sig = key.join(" ");
            assert!(seen.insert(sig.clone()), "duplicate command signature: {sig} ({})", cmd.usage);
        }
    }

    #[test]
    fn command_names_have_valid_horizon_argument_kinds() {
        let valid_kinds = [
            "word",
            "text",
            "integer",
            "number",
            "boolean",
            "player",
            "players",
            "entity",
            "entities",
            "item",
            "block_pos",
            "vec3",
            "vec3_uncentered",
            "vec2",
            "vec2_uncentered",
            "dimension",
            "id",
            "mod_id",
        ];
        for cmd in all_commands() {
            for tok in cmd.usage.split_whitespace() {
                if (tok.starts_with('<') && tok.ends_with('>'))
                    || (tok.starts_with('[') && tok.ends_with(']'))
                {
                    let inner = &tok[1..tok.len() - 1];
                    let Some((_, kind)) = inner.split_once(':') else {
                        panic!("argument missing kind in usage: {}", cmd.usage);
                    };
                    assert!(
                        valid_kinds.contains(&kind),
                        "invalid argument kind '{kind}' in usage: {}",
                        cmd.usage
                    );
                }
            }
        }
    }

    #[test]
    fn leaderboard_lists_and_accepts_all_nine_upstream_kinds() {
        let mod_inst = Ftbessentials::default();
        let entries = vec![ModEntry::new("ftbessentials", Box::new(mod_inst.clone()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let dim = host.level.level().dimension();
            let src = CommandSource::Console {
                permission: PermissionLevel::from_level(4),
            };
            let list_inv = CommandInvocation::new(
                vec!["leaderboard".to_owned()],
                vec![],
                dim,
                [0.0, 64.0, 0.0],
            );
            let res = dispatch_command(&mod_inst.state, &mut host, &src, &list_inv);
            let msg = res.unwrap().unwrap();
            for kind in LeaderboardKind::ALL {
                assert!(msg.contains(kind.id()), "missing leaderboard {} in '{msg}'", kind.id());
                let inv = CommandInvocation::new(
                    vec!["leaderboard".to_owned()],
                    vec![CommandArgument::new(
                        "kind".to_owned(),
                        CommandArgumentValue::String(kind.id().to_owned()),
                    )],
                    dim,
                    [0.0, 64.0, 0.0],
                );
                let out = dispatch_command(&mod_inst.state, &mut host, &src, &inv).unwrap().unwrap();
                assert!(out.contains(kind.display_name()), "unexpected output for {}: {out}", kind.id());
            }
            let bad = CommandInvocation::new(
                vec!["leaderboard".to_owned()],
                vec![CommandArgument::new(
                    "kind".to_owned(),
                    CommandArgumentValue::String("nonexistent".to_owned()),
                )],
                dim,
                [0.0, 64.0, 0.0],
            );
            assert!(matches!(dispatch_command(&mod_inst.state, &mut host, &src, &bad), Some(Err(_))));
        });
    }

    #[test]
    fn warmup_cancelled_by_dimension_change_and_death() {
        let mod_inst = Ftbessentials::default();
        let entries = vec![ModEntry::new("ftbessentials", Box::new(mod_inst.clone()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let uuid = 0xCAFE_BABE_u128;
            let start = TeleportPos::new("minecraft:overworld", 0.0, 64.0, 0.0, 0.0, 0.0);
            let dest = TeleportPos::new("minecraft:overworld", 20.0, 64.0, 20.0, 0.0, 0.0);
            mod_inst.state.lock().unwrap().warmups.schedule(WarmupEntry {
                player: uuid,
                command_key: "home".to_owned(),
                start_pos: start.clone(),
                start_health: Some(20.0),
                target: dest.clone(),
                ready_at_ms: 999_999,
                pop_history: false,
            });
            let mut dim_ev = PlayerChangedDimensionEvent {
                player: uuid,
                name: "Tester",
                from: "minecraft:overworld",
                to: "minecraft:the_nether",
            };
            mod_inst.player_changed_dimension(&mut host, &mut dim_ev);
            assert!(!mod_inst.state.lock().unwrap().warmups.is_pending(uuid));

            mod_inst.state.lock().unwrap().warmups.schedule(WarmupEntry {
                player: uuid,
                command_key: "spawn".to_owned(),
                start_pos: start,
                start_health: Some(20.0),
                target: dest,
                ready_at_ms: 999_999,
                pop_history: false,
            });
            let mut death_ev = PlayerDiedEvent {
                player: uuid,
                cause: Some("fell"),
            };
            mod_inst.player_died(&mut host, &mut death_ev);
            assert!(!mod_inst.state.lock().unwrap().warmups.is_pending(uuid));
        });
    }

    #[test]
    fn open_command_and_block_kit_guards() {
        let mod_inst = Ftbessentials::default();
        let entries = vec![ModEntry::new("ftbessentials", Box::new(mod_inst.clone()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let dim = host.level.level().dimension();
            let src = CommandSource::Console {
                permission: PermissionLevel::from_level(4),
            };
            // Console has no player ref, so /open and /kit *_block_inv return None cleanly.
            let open_inv = CommandInvocation::new(
                vec!["open".to_owned(), "crafting".to_owned()],
                vec![],
                dim,
                [0.0, 64.0, 0.0],
            );
            assert!(dispatch_command(&mod_inst.state, &mut host, &src, &open_inv).is_none());

            let block_inv = CommandInvocation::new(
                vec!["kit".to_owned(), "create_from_block_inv".to_owned()],
                vec![CommandArgument::new(
                    "name".to_owned(),
                    CommandArgumentValue::String("chest_kit".to_owned()),
                )],
                dim,
                [0.0, 64.0, 0.0],
            );
            assert!(dispatch_command(&mod_inst.state, &mut host, &src, &block_inv).is_none());

            let put_inv = CommandInvocation::new(
                vec!["kit".to_owned(), "put_in_block_inv".to_owned()],
                vec![CommandArgument::new(
                    "name".to_owned(),
                    CommandArgumentValue::String("missing".to_owned()),
                )],
                dim,
                [0.0, 64.0, 0.0],
            );
            assert!(dispatch_command(&mod_inst.state, &mut host, &src, &put_inv).is_none());
        });
    }
}
