//! Horizon port of FTB Teams (`ftbteams`).
//!
//! Clean-room Rust rewrite matching FTB Teams 2101.1.10 (ATM10 Aeronautics).
//! Pure rules live in `rules.rs` (zero Horizon types); Horizon host glue lives in `game.rs` and here.

mod game;
pub mod rules;

use mod_api::*;
use rules::{TeamError, TeamEvent, TeamManager, TeamRank, TeamType};
use std::sync::{Arc, Mutex};

/// The FTB Teams Horizon mod instance.
#[derive(Default)]
pub struct Ftbteams {
    manager: Arc<Mutex<TeamManager>>,
}

impl Ftbteams {
    /// Access the inner team manager lock (for tests and internal helpers).
    pub fn manager(&self) -> &Arc<Mutex<TeamManager>> {
        &self.manager
    }
}

/// All commands registered by `/ftbteams` (`(usage, op_level)`).
const COMMANDS: &[(&str, u8)] = &[
    // Party management (player-facing)
    ("ftbteams party create [name:text]", 0),
    ("ftbteams party join <team:text>", 0),
    ("ftbteams party decline <team:text>", 0),
    ("ftbteams party leave", 0),
    ("ftbteams party invite <players:players>", 0),
    ("ftbteams party kick <players:players>", 0),
    ("ftbteams party promote <players:players>", 0),
    ("ftbteams party demote <players:players>", 0),
    ("ftbteams party transfer_ownership <player:player>", 0),
    ("ftbteams party transfer_ownership_for <team:word> <player:player>", 2),
    ("ftbteams party settings <key:id> [value:text]", 0),
    ("ftbteams party settings_for <team:word> <key:id> [value:text]", 2),
    // Party allies
    ("ftbteams party allies add <player:word>", 0),
    ("ftbteams party allies remove <player:word>", 0),
    ("ftbteams party allies list", 0),
    // Server teams (admin)
    ("ftbteams server create <name:text>", 2),
    ("ftbteams server delete <team:text>", 2),
    ("ftbteams server settings <team:word> <key:id> [value:text]", 2),
    // Messaging & chat redirect
    ("ftbteams msg <text:text>", 0),
    ("ftbteams redirect_chat", 0),
    // Info & listing
    ("ftbteams info", 0),
    ("ftbteams info server_id", 0),
    ("ftbteams info <team:text>", 0),
    ("ftbteams list", 0),
    ("ftbteams list parties", 0),
    ("ftbteams list server_teams", 0),
    ("ftbteams list players", 0),
    // Admin overrides
    ("ftbteams force-disband <team:text>", 2),
    ("ftbteams force-add <team:word> <players:players>", 2),
    ("ftbteams force-remove <team:word> <players:players>", 2),
    // Team stages (admin, matching TeamStagesHelper)
    ("ftbteams teamstage <player:player> add <stage:word>", 2),
    ("ftbteams teamstage <player:player> remove <stage:word>", 2),
    ("ftbteams teamstage <player:player> list", 2),
    // Config management (admin, matching ServerConfig.LIMITED_LIVES)
    ("ftbteams config limited_lives [value:integer]", 2),
];

fn arg<'a>(cmd: &'a CommandInvocation, name: &str) -> Option<&'a CommandArgumentValue> {
    cmd.arguments
        .iter()
        .find(|a| a.name == name)
        .map(|a| &a.value)
}

fn arg_str(cmd: &CommandInvocation, name: &str) -> Option<String> {
    match arg(cmd, name)? {
        CommandArgumentValue::String(s) => Some(s.clone()),
        CommandArgumentValue::Id(id) => Some(id.to_string()),
        CommandArgumentValue::Integer(n) => Some(n.to_string()),
        _ => None,
    }
}

fn arg_int(cmd: &CommandInvocation, name: &str) -> Option<i32> {
    match arg(cmd, name)? {
        CommandArgumentValue::Integer(n) => Some(*n),
        _ => None,
    }
}

fn arg_player(cmd: &CommandInvocation, name: &str) -> Option<u128> {
    match arg(cmd, name)? {
        CommandArgumentValue::Player(p) => Some(p.uuid()),
        _ => None,
    }
}

fn arg_players(cmd: &CommandInvocation, name: &str) -> Vec<u128> {
    match arg(cmd, name) {
        Some(CommandArgumentValue::Players(list)) => list.iter().map(|p| p.uuid()).collect(),
        Some(CommandArgumentValue::Player(p)) => vec![p.uuid()],
        _ => Vec::new(),
    }
}

fn source_player(source: &CommandSource) -> Option<u128> {
    match source {
        CommandSource::Player { player, .. } => Some(player.uuid()),
        _ => None,
    }
}

fn is_admin_source(source: &CommandSource) -> bool {
    source.permission().level() >= 2
}

fn persist_if_dirty(host: &dyn ServerHost, mgr: &mut TeamManager) {
    if mgr.dirty && !mgr.unread {
        if let Err(err) = game::save_state(host, mgr) {
            game::log_warn(host, &format!("failed to save state: {err}"));
        }
    }
}

fn fail(host: &mut dyn ServerHost, msg: impl Into<String>) -> Flow {
    let _ = host.commands().failure(game::plain(msg));
    Flow::Cancel
}

fn succeed(host: &mut dyn ServerHost, msg: Text) -> Flow {
    let _ = host.commands().feedback(msg);
    Flow::Cancel
}

fn succeed_lines(host: &mut dyn ServerHost, lines: Vec<Text>) -> Flow {
    for line in lines {
        let _ = host.commands().feedback(line);
    }
    Flow::Cancel
}

fn err_flow(host: &mut dyn ServerHost, err: TeamError) -> Flow {
    fail(host, err.to_string())
}

fn emit_death_notifications(
    host: &mut dyn ServerHost,
    mgr: &TeamManager,
    events: &[TeamEvent],
    dead_player: u128,
) {
    let dead_name = mgr.player_name(dead_player);
    for ev in events {
        match ev {
            TeamEvent::LifeLost {
                party_id,
                remaining,
                max_lives,
            } => {
                let line = game::colored(
                    format!("Lost a party life! Remaining: {remaining}/{max_lives}"),
                    "red",
                );
                game::notify_team(host, mgr, *party_id, line);
            }
            TeamEvent::KickedNoLives {
                party_id,
                disbanded,
                ..
            } => {
                if *disbanded {
                    game::tell(
                        host,
                        dead_player,
                        game::colored(
                            "Your party ran out of lives and was disbanded!",
                            "red",
                        ),
                    );
                } else {
                    let line = game::colored(
                        format!("{dead_name} was kicked from the party (no lives remaining)!"),
                        "red",
                    );
                    game::notify_team(host, mgr, *party_id, line);
                    game::tell(
                        host,
                        dead_player,
                        game::colored(
                            "You were kicked from your party because it has no lives remaining!",
                            "red",
                        ),
                    );
                }
            }
            TeamEvent::OwnershipTransferred {
                party_id,
                new_owner,
                ..
            } => {
                let new_name = mgr.player_name(*new_owner);
                let line = game::colored(
                    format!("Party ownership transferred to {new_name}."),
                    "yellow",
                );
                game::notify_team(host, mgr, *party_id, line);
            }
            _ => {}
        }
    }
}

fn dispatch_command(
    manager: &Arc<Mutex<TeamManager>>,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    cmd: &CommandInvocation,
) -> Option<Flow> {
    if cmd.literals.first().map(String::as_str) != Some("ftbteams") {
        return None;
    }

    let lits: Vec<&str> = cmd.literals.iter().map(String::as_str).collect();
    let res = match lits.as_slice() {
        // ---- party create [name] ----
        ["ftbteams", "party", "create"] => {
            let Some(actor) = source_player(source) else {
                return Some(fail(host, "Only players can create a party team."));
            };
            let actor_name = game::resolve_online_name(host, actor);
            let name = arg_str(cmd, "name").unwrap_or_default();
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            match mgr.create_party(actor, &actor_name, &name, None) {
                Ok((party_id, _)) => {
                    let (display, short) = mgr
                        .get_team(party_id)
                        .map(|t| (t.display_name().to_owned(), t.short_name()))
                        .unwrap_or_default();
                    persist_if_dirty(host, &mut mgr);
                    succeed(
                        host,
                        game::colored(format!("Created new party team '{display}' ({short})!"), "green"),
                    )
                }
                Err(e) => err_flow(host, e),
            }
        }

        // ---- party join <team> ----
        ["ftbteams", "party", "join"] => {
            let Some(actor) = source_player(source) else {
                return Some(fail(host, "Only players can join a party team."));
            };
            let actor_name = game::resolve_online_name(host, actor);
            let Some(query) = arg_str(cmd, "team") else {
                return Some(fail(host, "Missing team name or id."));
            };
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            let Some(party_id) = mgr.resolve_team(&query) else {
                return Some(fail(host, format!("Team not found: {query}")));
            };
            match mgr.join_party(actor, &actor_name, party_id) {
                Ok(_) => {
                    let display = mgr
                        .get_team(party_id)
                        .map(|t| t.display_name().to_owned())
                        .unwrap_or(query);
                    let notice = game::colored(format!("{actor_name} joined the party!"), "green");
                    game::notify_team(host, &mgr, party_id, notice);
                    persist_if_dirty(host, &mut mgr);
                    succeed(host, game::colored(format!("Joined party '{display}'!"), "green"))
                }
                Err(e) => err_flow(host, e),
            }
        }

        // ---- party decline <team> ----
        ["ftbteams", "party", "decline"] => {
            let Some(actor) = source_player(source) else {
                return Some(fail(host, "Only players can decline invitations."));
            };
            let Some(query) = arg_str(cmd, "team") else {
                return Some(fail(host, "Missing team name or id."));
            };
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            let Some(party_id) = mgr.resolve_team(&query) else {
                return Some(fail(host, format!("Team not found: {query}")));
            };
            match mgr.decline_invitation(actor, party_id) {
                Ok(_) => {
                    let display = mgr
                        .get_team(party_id)
                        .map(|t| t.display_name().to_owned())
                        .unwrap_or(query);
                    persist_if_dirty(host, &mut mgr);
                    succeed(
                        host,
                        game::colored(format!("Declined invitation to '{display}'."), "yellow"),
                    )
                }
                Err(e) => err_flow(host, e),
            }
        }

        // ---- party leave ----
        ["ftbteams", "party", "leave"] => {
            let Some(actor) = source_player(source) else {
                return Some(fail(host, "Only players can leave a party team."));
            };
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            let old_party = mgr.get_player_team_id(actor);
            let actor_name = mgr.player_name(actor);
            match mgr.leave_party(actor) {
                Ok(events) => {
                    let disbanded = events
                        .iter()
                        .any(|e| matches!(e, TeamEvent::TeamDeleted { .. }));
                    if !disbanded {
                        if let Some(pid) = old_party {
                            let line = game::colored(
                                format!("{actor_name} left the party."),
                                "yellow",
                            );
                            game::notify_team(host, &mgr, pid, line);
                            for ev in &events {
                                if let TeamEvent::OwnershipTransferred { new_owner, .. } = ev {
                                    let new_name = mgr.player_name(*new_owner);
                                    game::notify_team(
                                        host,
                                        &mgr,
                                        pid,
                                        game::colored(
                                            format!("Ownership transferred to {new_name}."),
                                            "yellow",
                                        ),
                                    );
                                }
                            }
                        }
                    }
                    persist_if_dirty(host, &mut mgr);
                    if disbanded {
                        succeed(host, game::colored("Party disbanded.", "yellow"))
                    } else {
                        succeed(host, game::colored("Left your party.", "yellow"))
                    }
                }
                Err(e) => err_flow(host, e),
            }
        }

        // ---- party invite <players> ----
        ["ftbteams", "party", "invite"] => {
            let Some(actor) = source_player(source) else {
                return Some(fail(host, "Only players can invite to a party."));
            };
            let targets = arg_players(cmd, "players");
            if targets.is_empty() {
                return Some(fail(host, "No target players specified."));
            }
            let target_names: Vec<(u128, String)> = targets
                .iter()
                .map(|&u| (u, game::resolve_online_name(host, u)))
                .collect();
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            for (u, name) in &target_names {
                mgr.player_logged_in(*u, name);
            }
            match mgr.invite_to_party(actor, &targets) {
                Ok(_) => {
                    let (party_name, party_short) = mgr
                        .get_team_for_player(actor)
                        .map(|t| (t.display_name().to_owned(), t.short_name()))
                        .unwrap_or_default();
                    let actor_name = mgr.player_name(actor);
                    for (u, _) in &target_names {
                        game::tell(
                            host,
                            *u,
                            game::colored(
                                format!(
                                    "{actor_name} invited you to join '{party_name}'! Use /ftbteams party join {party_short}"
                                ),
                                "aqua",
                            ),
                        );
                    }
                    persist_if_dirty(host, &mut mgr);
                    succeed(
                        host,
                        game::colored(
                            format!("Invited {} player(s) to '{party_name}'.", targets.len()),
                            "green",
                        ),
                    )
                }
                Err(e) => err_flow(host, e),
            }
        }

        // ---- party kick <players> ----
        ["ftbteams", "party", "kick"] => {
            let Some(actor) = source_player(source) else {
                return Some(fail(host, "Only players can kick party members."));
            };
            let targets = arg_players(cmd, "players");
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            let party_id = mgr.get_player_team_id(actor);
            let party_name = party_id
                .and_then(|pid| mgr.get_team(pid))
                .map(|t| t.display_name().to_owned())
                .unwrap_or_default();
            match mgr.kick_from_party(actor, &targets) {
                Ok(events) => {
                    let kicked: Vec<u128> = events
                        .iter()
                        .filter_map(|e| match e {
                            TeamEvent::PlayerLeftParty { player_id, .. } => Some(*player_id),
                            _ => None,
                        })
                        .collect();
                    for u in &kicked {
                        let kname = mgr.player_name(*u);
                        if let Some(pid) = party_id {
                            game::notify_team(
                                host,
                                &mgr,
                                pid,
                                game::colored(
                                    format!("Kicked {kname} from {party_name}!"),
                                    "gold",
                                ),
                            );
                        }
                        game::tell(
                            host,
                            *u,
                            game::colored("You were kicked from your party.", "red"),
                        );
                    }
                    persist_if_dirty(host, &mut mgr);
                    succeed(
                        host,
                        game::colored(format!("Kicked {} player(s).", kicked.len()), "yellow"),
                    )
                }
                Err(e) => err_flow(host, e),
            }
        }

        // ---- party promote <players> ----
        ["ftbteams", "party", "promote"] => {
            let Some(actor) = source_player(source) else {
                return Some(fail(host, "Only players can promote party members."));
            };
            let targets = arg_players(cmd, "players");
            if targets.is_empty() {
                return Some(fail(host, "No target players specified."));
            }
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            match mgr.promote_members(actor, &targets) {
                Ok(events) => {
                    let mut names = Vec::new();
                    for ev in &events {
                        if let TeamEvent::MemberPromoted {
                            party_id,
                            player_id,
                        } = ev
                        {
                            let n = mgr.player_name(*player_id);
                            game::notify_team(
                                host,
                                &mgr,
                                *party_id,
                                game::colored(format!("Promoted {n} to Officer!"), "green"),
                            );
                            names.push(n);
                        }
                    }
                    persist_if_dirty(host, &mut mgr);
                    succeed(
                        host,
                        game::colored(
                            format!("Promoted {} to Officer!", names.join(", ")),
                            "green",
                        ),
                    )
                }
                Err(e) => err_flow(host, e),
            }
        }

        // ---- party demote <players> ----
        ["ftbteams", "party", "demote"] => {
            let Some(actor) = source_player(source) else {
                return Some(fail(host, "Only players can demote party officers."));
            };
            let targets = arg_players(cmd, "players");
            if targets.is_empty() {
                return Some(fail(host, "No target players specified."));
            }
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            match mgr.demote_members(actor, &targets) {
                Ok(events) => {
                    let mut names = Vec::new();
                    for ev in &events {
                        if let TeamEvent::MemberDemoted {
                            party_id,
                            player_id,
                        } = ev
                        {
                            let n = mgr.player_name(*player_id);
                            game::notify_team(
                                host,
                                &mgr,
                                *party_id,
                                game::colored(format!("Demoted {n} to Member!"), "gold"),
                            );
                            names.push(n);
                        }
                    }
                    persist_if_dirty(host, &mut mgr);
                    succeed(
                        host,
                        game::colored(
                            format!("Demoted {} to Member!", names.join(", ")),
                            "yellow",
                        ),
                    )
                }
                Err(e) => err_flow(host, e),
            }
        }

        // ---- party transfer_ownership <player> ----
        ["ftbteams", "party", "transfer_ownership"] => {
            let Some(actor) = source_player(source) else {
                return Some(fail(host, "Only players can transfer their party."));
            };
            let Some(new_owner) = arg_player(cmd, "player") else {
                return Some(fail(host, "Missing target player."));
            };
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            let Some(party_id) = mgr.get_player_team_id(actor) else {
                return Some(fail(host, TeamError::NotInParty.to_string()));
            };
            match mgr.transfer_ownership(Some(actor), party_id, new_owner) {
                Ok(_) => {
                    let new_name = mgr.player_name(new_owner);
                    let notice = game::colored(
                        format!("Party ownership transferred to {new_name}!"),
                        "yellow",
                    );
                    game::notify_team(host, &mgr, party_id, notice);
                    persist_if_dirty(host, &mut mgr);
                    succeed(
                        host,
                        game::colored(format!("Transferred ownership to {new_name}."), "green"),
                    )
                }
                Err(e) => err_flow(host, e),
            }
        }

        // ---- party transfer_ownership_for <team> <player> ----
        ["ftbteams", "party", "transfer_ownership_for"] => {
            let (Some(query), Some(new_owner)) =
                (arg_str(cmd, "team"), arg_player(cmd, "player"))
            else {
                return Some(fail(host, "Missing team or player."));
            };
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            let Some(party_id) = mgr.resolve_team(&query) else {
                return Some(fail(host, format!("Team not found: {query}")));
            };
            match mgr.transfer_ownership(None, party_id, new_owner) {
                Ok(_) => {
                    let new_name = mgr.player_name(new_owner);
                    persist_if_dirty(host, &mut mgr);
                    succeed(
                        host,
                        game::colored(format!("Transferred ownership to {new_name}."), "green"),
                    )
                }
                Err(e) => err_flow(host, e),
            }
        }

        // ---- party settings <key:id> [value] ----
        ["ftbteams", "party", "settings"] => {
            let Some(actor) = source_player(source) else {
                return Some(fail(host, "Only players can edit their own party settings."));
            };
            let Some(key) = arg_str(cmd, "key") else {
                return Some(fail(host, "Missing property key."));
            };
            let value_opt = arg_str(cmd, "value");
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            let Some(team) = mgr.get_team_for_player(actor) else {
                return Some(fail(host, TeamError::NotInParty.to_string()));
            };
            if team.team_type != TeamType::Party {
                return Some(fail(host, TeamError::NotInParty.to_string()));
            }
            let party_id = team.id;
            let rank = team.rank_for_player(actor);
            if let Some(value) = value_opt {
                if !rank.is_owner() && !is_admin_source(source) {
                    return Some(err_flow(
                        host,
                        TeamError::InvalidRank {
                            required: TeamRank::Owner,
                            actual: rank,
                        },
                    ));
                }
                match mgr.set_property(party_id, &key, &value, is_admin_source(source)) {
                    Ok((formatted, _)) => {
                        persist_if_dirty(host, &mut mgr);
                        succeed(
                            host,
                            game::colored(format!("{key} = {formatted}"), "green"),
                        )
                    }
                    Err(e) => err_flow(host, e),
                }
            } else {
                match team.properties.get_str(&key) {
                    Some(v) => succeed(host, game::plain(format!("{key} = {v}"))),
                    None => fail(host, format!("Unknown property: {key}")),
                }
            }
        }

        // ---- party settings_for <team> <key:id> [value] ----
        ["ftbteams", "party", "settings_for"] => {
            let (Some(query), Some(key)) = (arg_str(cmd, "team"), arg_str(cmd, "key")) else {
                return Some(fail(host, "Missing team or property key."));
            };
            let value_opt = arg_str(cmd, "value");
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            let Some(team_id) = mgr.resolve_team(&query) else {
                return Some(fail(host, format!("Team not found: {query}")));
            };
            if let Some(value) = value_opt {
                match mgr.set_property(team_id, &key, &value, true) {
                    Ok((formatted, _)) => {
                        persist_if_dirty(host, &mut mgr);
                        succeed(
                            host,
                            game::colored(format!("{key} = {formatted}"), "green"),
                        )
                    }
                    Err(e) => err_flow(host, e),
                }
            } else {
                let val = mgr
                    .get_team(team_id)
                    .and_then(|t| t.properties.get_str(&key));
                match val {
                    Some(v) => succeed(host, game::plain(format!("{key} = {v}"))),
                    None => fail(host, format!("Unknown property: {key}")),
                }
            }
        }

        // ---- party allies add <player> ----
        ["ftbteams", "party", "allies", "add"] => {
            let Some(actor) = source_player(source) else {
                return Some(fail(host, "Only players can manage party allies."));
            };
            let Some(target_q) = arg_str(cmd, "player") else {
                return Some(fail(host, "Missing target player."));
            };
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            let target_id = game::find_online_player_by_name(host, &target_q)
                .map(|u| {
                    let n = game::resolve_online_name(host, u);
                    mgr.player_logged_in(u, &n);
                    u
                })
                .or_else(|| mgr.resolve_player(&target_q))
                .or_else(|| rules::parse_uuid(&target_q));
            let Some(target_id) = target_id else {
                return Some(fail(host, format!("Player not found: {target_q}")));
            };
            match mgr.add_ally(actor, target_id) {
                Ok(events) => {
                    let name = mgr.player_name(target_id);
                    if let Some(TeamEvent::AllyChanged { team_id, .. }) = events.first() {
                        let party_name = mgr
                            .get_team(*team_id)
                            .map(|t| t.display_name().to_owned())
                            .unwrap_or_default();
                        game::notify_team(
                            host,
                            &mgr,
                            *team_id,
                            game::colored(
                                format!("Player {name} is now an ally of your team!"),
                                "green",
                            ),
                        );
                        game::tell(
                            host,
                            target_id,
                            game::colored(
                                format!("You are now an ally of '{party_name}'!"),
                                "green",
                            ),
                        );
                    }
                    persist_if_dirty(host, &mut mgr);
                    succeed(
                        host,
                        game::colored(format!("Added {name} as an ally."), "green"),
                    )
                }
                Err(e) => err_flow(host, e),
            }
        }

        // ---- party allies remove <player> ----
        ["ftbteams", "party", "allies", "remove"] => {
            let Some(actor) = source_player(source) else {
                return Some(fail(host, "Only players can manage party allies."));
            };
            let Some(target_q) = arg_str(cmd, "player") else {
                return Some(fail(host, "Missing target player."));
            };
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            let target_id = game::find_online_player_by_name(host, &target_q)
                .or_else(|| mgr.resolve_player(&target_q))
                .or_else(|| rules::parse_uuid(&target_q));
            let Some(target_id) = target_id else {
                return Some(fail(host, format!("Player not found: {target_q}")));
            };
            match mgr.remove_ally(actor, target_id) {
                Ok(events) => {
                    let name = mgr.player_name(target_id);
                    if let Some(TeamEvent::AllyChanged { team_id, .. }) = events.first() {
                        let party_name = mgr
                            .get_team(*team_id)
                            .map(|t| t.display_name().to_owned())
                            .unwrap_or_default();
                        game::notify_team(
                            host,
                            &mgr,
                            *team_id,
                            game::colored(
                                format!("Player {name} is no longer an ally of your team!"),
                                "gold",
                            ),
                        );
                        game::tell(
                            host,
                            target_id,
                            game::colored(
                                format!("You are no longer an ally of '{party_name}'!"),
                                "gold",
                            ),
                        );
                    }
                    persist_if_dirty(host, &mut mgr);
                    succeed(
                        host,
                        game::colored(format!("Removed {name} from allies."), "yellow"),
                    )
                }
                Err(e) => err_flow(host, e),
            }
        }

        // ---- party allies list ----
        ["ftbteams", "party", "allies", "list"] => {
            let Some(actor) = source_player(source) else {
                return Some(fail(host, "Only players can list party allies."));
            };
            let mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            let Some(team) = mgr.get_team_for_player(actor) else {
                return Some(fail(host, TeamError::NotInParty.to_string()));
            };
            if team.team_type != TeamType::Party {
                return Some(fail(host, TeamError::NotInParty.to_string()));
            }
            let allies = team.allies();
            if allies.is_empty() {
                succeed(host, game::plain("Allies: (none)"))
            } else {
                let names: Vec<String> = allies.iter().map(|&u| mgr.player_name(u)).collect();
                succeed(host, game::plain(format!("Allies ({}): {}", names.len(), names.join(", "))))
            }
        }

        // ---- server create <name> ----
        ["ftbteams", "server", "create"] => {
            let Some(name) = arg_str(cmd, "name") else {
                return Some(fail(host, "Missing server team name."));
            };
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            match mgr.create_server_team(&name) {
                Ok((id, _)) => {
                    let short = mgr.get_team(id).map(|t| t.short_name()).unwrap_or_default();
                    persist_if_dirty(host, &mut mgr);
                    succeed(
                        host,
                        game::colored(
                            format!("Created new server team '{name}' ({short})!"),
                            "light_purple",
                        ),
                    )
                }
                Err(e) => err_flow(host, e),
            }
        }

        // ---- server delete <team> ----
        ["ftbteams", "server", "delete"] => {
            let Some(query) = arg_str(cmd, "team") else {
                return Some(fail(host, "Missing server team."));
            };
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            let Some(team_id) = mgr.resolve_team(&query) else {
                return Some(fail(host, format!("Server team not found: {query}")));
            };
            match mgr.delete_server_team(team_id) {
                Ok(_) => {
                    persist_if_dirty(host, &mut mgr);
                    succeed(
                        host,
                        game::colored(format!("Deleted server team '{query}'."), "yellow"),
                    )
                }
                Err(e) => err_flow(host, e),
            }
        }

        // ---- server settings <team> <key:id> [value] ----
        ["ftbteams", "server", "settings"] => {
            let (Some(query), Some(key)) = (arg_str(cmd, "team"), arg_str(cmd, "key")) else {
                return Some(fail(host, "Missing team or property key."));
            };
            let value_opt = arg_str(cmd, "value");
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            let Some(team_id) = mgr.resolve_team(&query) else {
                return Some(fail(host, format!("Server team not found: {query}")));
            };
            if let Some(team) = mgr.get_team(team_id) {
                if team.team_type != TeamType::Server {
                    return Some(err_flow(
                        host,
                        TeamError::InvalidTeamType {
                            expected: TeamType::Server,
                            actual: team.team_type,
                        },
                    ));
                }
            }
            if let Some(value) = value_opt {
                match mgr.set_property(team_id, &key, &value, true) {
                    Ok((formatted, _)) => {
                        persist_if_dirty(host, &mut mgr);
                        succeed(host, game::colored(format!("{key} = {formatted}"), "green"))
                    }
                    Err(e) => err_flow(host, e),
                }
            } else {
                let val = mgr
                    .get_team(team_id)
                    .and_then(|t| t.properties.get_str(&key));
                match val {
                    Some(v) => succeed(host, game::plain(format!("{key} = {v}"))),
                    None => fail(host, format!("Unknown property: {key}")),
                }
            }
        }

        // ---- msg <text> ----
        ["ftbteams", "msg"] => {
            let Some(text) = arg_str(cmd, "text") else {
                return Some(fail(host, "Missing message text."));
            };
            let Some(actor) = source_player(source) else {
                return Some(fail(host, "Only players can send team messages."));
            };
            let actor_name = game::resolve_online_name(host, actor);
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            mgr.player_logged_in(actor, &actor_name);
            let Some(team_id) = mgr.get_player_team_id(actor) else {
                return Some(fail(host, "No team found for player."));
            };
            match mgr.send_message(actor, team_id, &text, game::now_ms(host)) {
                Ok(_) => {
                    game::broadcast_to_team(host, &mgr, team_id, actor, &text);
                    persist_if_dirty(host, &mut mgr);
                    Flow::Cancel
                }
                Err(e) => err_flow(host, e),
            }
        }

        // ---- redirect_chat ----
        ["ftbteams", "redirect_chat"] => {
            let Some(actor) = source_player(source) else {
                return Some(fail(host, "Only players can toggle team chat redirection."));
            };
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            let on = mgr.toggle_chat_redirected(actor);
            persist_if_dirty(host, &mut mgr);
            if on {
                succeed(
                    host,
                    game::colored("Team chat redirection: ON (all chat goes to your team)", "aqua"),
                )
            } else {
                succeed(
                    host,
                    game::colored("Team chat redirection: OFF (chat is public)", "yellow"),
                )
            }
        }

        // ---- info / info server_id / info <team> ----
        ["ftbteams", "info", "server_id"] => {
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            let sid = mgr.server_id();
            persist_if_dirty(host, &mut mgr);
            succeed(
                host,
                game::plain(format!("Server ID: {}", rules::format_uuid(sid))),
            )
        }
        ["ftbteams", "info"] => {
            if let Some(query) = arg_str(cmd, "team") {
                let mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
                let Some(team_id) = mgr.resolve_team(&query) else {
                    return Some(fail(host, format!("Team not found: {query}")));
                };
                match mgr.info_lines(team_id) {
                    Ok(lines) => succeed_lines(host, lines.into_iter().map(game::plain).collect()),
                    Err(e) => err_flow(host, e),
                }
            } else {
                let Some(actor) = source_player(source) else {
                    return Some(fail(host, "Usage: /ftbteams info <team>"));
                };
                let actor_name = game::resolve_online_name(host, actor);
                let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
                mgr.player_logged_in(actor, &actor_name);
                let Some(team_id) = mgr.get_player_team_id(actor) else {
                    return Some(fail(host, "No team found."));
                };
                match mgr.info_lines(team_id) {
                    Ok(lines) => succeed_lines(host, lines.into_iter().map(game::plain).collect()),
                    Err(e) => err_flow(host, e),
                }
            }
        }

        // ---- list / list parties / list server_teams / list players ----
        ["ftbteams", "list"]
        | ["ftbteams", "list", "parties"]
        | ["ftbteams", "list", "server_teams"]
        | ["ftbteams", "list", "players"] => {
            let filter = match lits.get(2).copied() {
                Some("parties") => Some(TeamType::Party),
                Some("server_teams") => Some(TeamType::Server),
                Some("players") => Some(TeamType::Player),
                _ => None,
            };
            let label = match filter {
                Some(TeamType::Party) => "party",
                Some(TeamType::Server) => "server",
                Some(TeamType::Player) => "player",
                None => "all",
            };
            let mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            let teams = mgr.list_teams(filter);
            if teams.is_empty() {
                succeed(host, game::plain(format!("FTB Teams ({label}): 0 team(s)")))
            } else {
                let mut lines = vec![game::plain(format!(
                    "FTB Teams ({label}): {} team(s)",
                    teams.len()
                ))];
                for t in teams {
                    lines.push(game::colored(
                        format!(" - {} [{}]", t.short_name(), t.team_type.as_str()),
                        t.team_type.color_name(),
                    ));
                }
                succeed_lines(host, lines)
            }
        }

        // ---- force-disband <team> ----
        ["ftbteams", "force-disband"] => {
            let Some(query) = arg_str(cmd, "team") else {
                return Some(fail(host, "Missing party team."));
            };
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            let Some(team_id) = mgr.resolve_team(&query) else {
                return Some(fail(host, format!("Party not found: {query}")));
            };
            match mgr.force_disband_party(team_id) {
                Ok(events) => {
                    let mut display = query.clone();
                    for ev in &events {
                        match ev {
                            TeamEvent::PlayerLeftParty { player_id, .. } => {
                                game::tell(
                                    host,
                                    *player_id,
                                    game::colored("Your party was disbanded by an operator.", "red"),
                                );
                            }
                            TeamEvent::TeamDeleted { display_name, .. } => {
                                display = display_name.clone();
                            }
                            _ => {}
                        }
                    }
                    persist_if_dirty(host, &mut mgr);
                    succeed(
                        host,
                        game::colored(
                            format!("Forcibly disbanded party team '{display}' ({})!", rules::format_uuid(team_id)),
                            "yellow",
                        ),
                    )
                }
                Err(e) => err_flow(host, e),
            }
        }

        // ---- force-add <team> <players> ----
        ["ftbteams", "force-add"] => {
            let Some(query) = arg_str(cmd, "team") else {
                return Some(fail(host, "Missing party team."));
            };
            let players = arg_players(cmd, "players");
            let pairs: Vec<(u128, String)> = players
                .iter()
                .map(|&u| (u, game::resolve_online_name(host, u)))
                .collect();
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            let Some(team_id) = mgr.resolve_team(&query) else {
                return Some(fail(host, format!("Party not found: {query}")));
            };
            match mgr.force_add_to_party(team_id, &pairs) {
                Ok(_) => {
                    persist_if_dirty(host, &mut mgr);
                    succeed(
                        host,
                        game::colored(
                            format!("Force-added {} player(s) to '{query}'.", pairs.len()),
                            "green",
                        ),
                    )
                }
                Err(e) => err_flow(host, e),
            }
        }

        // ---- force-remove <team> <players> ----
        ["ftbteams", "force-remove"] => {
            let Some(query) = arg_str(cmd, "team") else {
                return Some(fail(host, "Missing party team."));
            };
            let players = arg_players(cmd, "players");
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            let Some(team_id) = mgr.resolve_team(&query) else {
                return Some(fail(host, format!("Party not found: {query}")));
            };
            match mgr.force_remove_from_party(team_id, &players) {
                Ok(_) => {
                    persist_if_dirty(host, &mut mgr);
                    succeed(
                        host,
                        game::colored(
                            format!("Force-removed {} player(s) from '{query}'.", players.len()),
                            "yellow",
                        ),
                    )
                }
                Err(e) => err_flow(host, e),
            }
        }

        // ---- teamstage <player> add/remove/list ----
        ["ftbteams", "teamstage", "add"] => {
            let (Some(target), Some(stage)) = (arg_player(cmd, "player"), arg_str(cmd, "stage"))
            else {
                return Some(fail(host, "Missing player or stage."));
            };
            let target_name = game::resolve_online_name(host, target);
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            mgr.player_logged_in(target, &target_name);
            let Some(team_id) = mgr.get_player_team_id(target) else {
                return Some(fail(host, "Team not found for player."));
            };
            match mgr.add_team_stage(team_id, &stage) {
                Ok(added) => {
                    persist_if_dirty(host, &mut mgr);
                    if added {
                        succeed(
                            host,
                            game::colored(format!("Added team stage '{stage}'."), "green"),
                        )
                    } else {
                        succeed(
                            host,
                            game::colored(format!("Team already has stage '{stage}'."), "yellow"),
                        )
                    }
                }
                Err(e) => err_flow(host, e),
            }
        }
        ["ftbteams", "teamstage", "remove"] => {
            let (Some(target), Some(stage)) = (arg_player(cmd, "player"), arg_str(cmd, "stage"))
            else {
                return Some(fail(host, "Missing player or stage."));
            };
            let target_name = game::resolve_online_name(host, target);
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            mgr.player_logged_in(target, &target_name);
            let Some(team_id) = mgr.get_player_team_id(target) else {
                return Some(fail(host, "Team not found for player."));
            };
            match mgr.remove_team_stage(team_id, &stage) {
                Ok(removed) => {
                    persist_if_dirty(host, &mut mgr);
                    if removed {
                        succeed(
                            host,
                            game::colored(format!("Removed team stage '{stage}'."), "yellow"),
                        )
                    } else {
                        succeed(
                            host,
                            game::colored(format!("Team does not have stage '{stage}'."), "gray"),
                        )
                    }
                }
                Err(e) => err_flow(host, e),
            }
        }
        ["ftbteams", "teamstage", "list"] => {
            let Some(target) = arg_player(cmd, "player") else {
                return Some(fail(host, "Missing player."));
            };
            let target_name = game::resolve_online_name(host, target);
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            mgr.player_logged_in(target, &target_name);
            let Some(team_id) = mgr.get_player_team_id(target) else {
                return Some(fail(host, "Team not found for player."));
            };
            match mgr.team_stages(team_id) {
                Ok(stages) if stages.is_empty() => {
                    succeed(host, game::plain("Team stages: (none)"))
                }
                Ok(stages) => succeed(
                    host,
                    game::plain(format!("Team stages ({}): {}", stages.len(), stages.join(", "))),
                ),
                Err(e) => err_flow(host, e),
            }
        }

        // ---- config limited_lives [value:integer] ----
        ["ftbteams", "config", "limited_lives"] => {
            let mut mgr = manager.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(val) = arg_int(cmd, "value") {
                if val < 0 {
                    return Some(fail(host, "limited_lives must be >= 0."));
                }
                mgr.config.limited_lives = val as u32;
                mgr.dirty = true;
                persist_if_dirty(host, &mut mgr);
                succeed(
                    host,
                    game::colored(format!("ftbteams limited_lives = {val}"), "green"),
                )
            } else {
                succeed(
                    host,
                    game::plain(format!(
                        "ftbteams limited_lives = {}",
                        mgr.config.limited_lives
                    )),
                )
            }
        }

        _ => return None,
    };
    Some(res)
}

#[mod_api::horizon_mod]
impl Hooks for Ftbteams {
    fn register(&self, _r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

    /// The game keeps one value of a mod for every world it opens: forget the world before.
    fn server_about_to_start(
        &self,
        _host: &mut dyn ServerHost,
        _event: &mut ServerAboutToStartEvent,
    ) {
        *self.manager.lock().unwrap_or_else(|e| e.into_inner()) = TeamManager::new();
    }

    fn server_started(&self, host: &mut dyn ServerHost, _event: &mut ServerStartedEvent) {
        let loaded = game::load_state(host);
        let mut mgr = self.manager.lock().unwrap_or_else(|e| e.into_inner());
        match loaded {
            Ok(Some(saved)) => {
                *mgr = saved;
                game::log_info(host, &format!("loaded {} team(s) from world data", mgr.teams.len()));
            }
            Ok(None) => {}
            Err(err) => {
                mgr.unread = true;
                game::log_warn(host, &format!("the team state could not be read and is left alone: {err}"));
            }
        }
    }

    fn level_save(&self, host: &mut dyn ServerHost, _event: &mut LevelSaveEvent<'_>) {
        let mut mgr = self.manager.lock().unwrap_or_else(|e| e.into_inner());
        persist_if_dirty(host, &mut mgr);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _event: &mut ServerStoppingEvent) {
        let mut mgr = self.manager.lock().unwrap_or_else(|e| e.into_inner());
        persist_if_dirty(host, &mut mgr);
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        for &(usage, level) in COMMANDS {
            if level == 0 {
                event.commands.push(Command::new(usage));
            } else {
                event.commands.push(Command::op(usage, level));
            }
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        dispatch_command(&self.manager, host, event.source, event.command)
            .unwrap_or(Flow::Continue)
    }

    fn player_logged_in(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerLoggedInEvent<'_>,
    ) {
        let mut mgr = self.manager.lock().unwrap_or_else(|e| e.into_inner());
        mgr.player_logged_in(event.player, event.name);
        persist_if_dirty(host, &mut mgr);
    }

    fn player_logged_out(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut PlayerLoggedOutEvent<'_>,
    ) {
        let mut mgr = self.manager.lock().unwrap_or_else(|e| e.into_inner());
        mgr.player_logged_out(event.player);
    }

    fn player_died(&self, host: &mut dyn ServerHost, event: &mut PlayerDiedEvent<'_>) {
        let mut mgr = self.manager.lock().unwrap_or_else(|e| e.into_inner());
        let events = mgr.on_player_death(event.player);
        if !events.is_empty() {
            emit_death_notifications(host, &mgr, &events, event.player);
            persist_if_dirty(host, &mut mgr);
        }
    }

    fn server_chat(&self, host: &mut dyn ServerHost, event: &mut ServerChatEvent<'_>) -> Flow {
        let mut mgr = self.manager.lock().unwrap_or_else(|e| e.into_inner());
        if !mgr.is_chat_redirected(event.player) {
            return Flow::Continue;
        }
        mgr.player_logged_in(event.player, event.username);
        let Some(team_id) = mgr.get_player_team_id(event.player) else {
            return Flow::Continue;
        };
        if mgr
            .send_message(event.player, team_id, event.raw_text, game::now_ms(host))
            .is_ok()
        {
            game::broadcast_to_team(host, &mgr, team_id, event.player, event.raw_text);
            persist_if_dirty(host, &mut mgr);
            return Flow::Cancel;
        }
        Flow::Continue
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::prelude::PlayersHost;
    use mod_api::testing::{self, FakeHost};

    fn with_mod(f: impl FnOnce(Ftbteams)) {
        let entries = vec![ModEntry::new("ftbteams", Box::new(Ftbteams::default()))];
        testing::with_mods(entries.into(), || f(Ftbteams::default()));
    }

    fn console_cmd(literals: &[&str], args: Vec<CommandArgument>) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_owned()).collect(),
            args,
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        )
    }

    fn player_source(player: PlayerRef) -> CommandSource {
        CommandSource::Player {
            player,
            permission: PermissionLevel::All,
        }
    }

    fn op_console_source() -> CommandSource {
        CommandSource::Console {
            permission: PermissionLevel::Owners,
        }
    }

    #[test]
    fn registers_all_ftbteams_commands_cleanly() {
        with_mod(|m| {
            let mut host = FakeHost::new();
            let mut cmds = Vec::new();
            let mut ev = RegisterCommandsEvent {
                commands: &mut cmds,
            };
            m.register_commands(&mut host, &mut ev);
            assert!(cmds.len() >= 30, "expected full command tree, got {}", cmds.len());
            assert!(cmds.iter().any(|c| c.usage == "ftbteams party create [name:text]"));
            assert!(cmds.iter().any(|c| c.usage == "ftbteams party promote <players:players>"));
            assert!(cmds.iter().any(|c| c.usage == "ftbteams party demote <players:players>"));
            assert!(cmds.iter().any(|c| c.usage == "ftbteams party settings <key:id> [value:text]"));
            assert!(cmds.iter().any(|c| c.usage == "ftbteams config limited_lives [value:integer]"));
            // Verify no bare placeholders or `:int`
            for c in &cmds {
                assert!(!c.usage.contains(":int>"), "bad usage: {}", c.usage);
                assert!(!c.usage.contains(":int]"), "bad usage: {}", c.usage);
            }
        });
    }

    #[test]
    fn player_login_party_create_msg_and_redirect_chat() {
        with_mod(|m| {
            let mut host = FakeHost::new();
            let alice_uuid = 0xAAAAu128;
            let bob_uuid = 0xBBBBu128;
            host.join(alice_uuid, 1).name = "Alice".to_owned();
            host.join(bob_uuid, 2).name = "Bob".to_owned();

            // Trigger player_logged_in
            let mut ev_a = PlayerLoggedInEvent {
                player: alice_uuid,
                name: "Alice",
            };
            m.player_logged_in(&mut host, &mut ev_a);
            let mut ev_b = PlayerLoggedInEvent {
                player: bob_uuid,
                name: "Bob",
            };
            m.player_logged_in(&mut host, &mut ev_b);

            let alice_player = host.player(alice_uuid).unwrap();
            let cmd = console_cmd(
                &["ftbteams", "party", "create"],
                vec![CommandArgument::new(
                    "name".into(),
                    CommandArgumentValue::String("SkyBuilders".into()),
                )],
            );
            let mut run = RunModCommandEvent {
                source: &player_source(alice_player),
                command: &cmd,
                cancelled: false,
            };
            assert_eq!(m.run_mod_command(&mut host, &mut run), Flow::Cancel);
            assert!(
                host.commands
                    .feedback
                    .last()
                    .unwrap()
                    .plain()
                    .contains("SkyBuilders")
            );

            // Toggle redirect_chat on
            let toggle = console_cmd(&["ftbteams", "redirect_chat"], vec![]);
            let mut run = RunModCommandEvent {
                source: &player_source(alice_player),
                command: &toggle,
                cancelled: false,
            };
            assert_eq!(m.run_mod_command(&mut host, &mut run), Flow::Cancel);
            assert!(
                host.commands
                    .feedback
                    .last()
                    .unwrap()
                    .plain()
                    .contains("ON")
            );

            // Chat message should be intercepted and cancelled from public broadcast
            let mut msg = Text::literal("secret plan");
            let mut replies = Vec::new();
            let mut chat = ServerChatEvent {
                player_id: 1,
                player: alice_uuid,
                username: "Alice",
                raw_text: "secret plan",
                message: &mut msg,
                replies: &mut replies,
                cancelled: false,
            };
            assert_eq!(m.server_chat(&mut host, &mut chat), Flow::Cancel);

            let mgr = m.manager().lock().unwrap();
            let team = mgr.get_team_for_player(alice_uuid).unwrap();
            assert_eq!(team.team_type, TeamType::Party);
            assert_eq!(team.message_history.len(), 1);
            assert_eq!(team.message_history[0].text, "secret plan");
        });
    }

    #[test]
    fn server_team_and_list_commands_and_persistence_roundtrip() {
        with_mod(|m| {
            game::test_world::open(Some(Default::default()));
            let mut host = FakeHost::new();

            let create = console_cmd(
                &["ftbteams", "server", "create"],
                vec![CommandArgument::new(
                    "name".into(),
                    CommandArgumentValue::String("ServerHub".into()),
                )],
            );
            let mut run = RunModCommandEvent {
                source: &op_console_source(),
                command: &create,
                cancelled: false,
            };
            assert_eq!(m.run_mod_command(&mut host, &mut run), Flow::Cancel);

            let list = console_cmd(&["ftbteams", "list", "server_teams"], vec![]);
            let mut run = RunModCommandEvent {
                source: &op_console_source(),
                command: &list,
                cancelled: false,
            };
            assert_eq!(m.run_mod_command(&mut host, &mut run), Flow::Cancel);
            assert!(
                host.commands
                    .feedback
                    .iter()
                    .any(|t| t.plain().contains("ServerHub"))
            );

            // Configure limited_lives via command
            let cfg = console_cmd(
                &["ftbteams", "config", "limited_lives"],
                vec![CommandArgument::new(
                    "value".into(),
                    CommandArgumentValue::Integer(3),
                )],
            );
            let mut run = RunModCommandEvent {
                source: &op_console_source(),
                command: &cfg,
                cancelled: false,
            };
            assert_eq!(m.run_mod_command(&mut host, &mut run), Flow::Cancel);

            // info <team> and info server_id
            let info_team = console_cmd(
                &["ftbteams", "info"],
                vec![CommandArgument::new(
                    "team".into(),
                    CommandArgumentValue::String("ServerHub".into()),
                )],
            );
            let mut run = RunModCommandEvent {
                source: &op_console_source(),
                command: &info_team,
                cancelled: false,
            };
            assert_eq!(m.run_mod_command(&mut host, &mut run), Flow::Cancel);
            assert!(
                host.commands
                    .feedback
                    .iter()
                    .any(|t| t.plain().contains("== ServerHub (server) =="))
            );

            let info_srv = console_cmd(&["ftbteams", "info", "server_id"], vec![]);
            let mut run = RunModCommandEvent {
                source: &op_console_source(),
                command: &info_srv,
                cancelled: false,
            };
            assert_eq!(m.run_mod_command(&mut host, &mut run), Flow::Cancel);
            let srv_line = host.commands.feedback.last().unwrap().plain();
            let srv_uuid_str = srv_line.strip_prefix("Server ID: ").expect("expected Server ID prefix");
            let srv_uuid = rules::parse_uuid(srv_uuid_str).expect("expected valid UUID");
            assert_ne!(srv_uuid, rules::UUID_NIL, "server_id must be a persistent non-nil UUID");

            // Load into a brand-new instance from the saved world
            let m2 = Ftbteams::default();
            let mut started = ServerStartedEvent { dedicated: false };
            m2.server_started(&mut host, &mut started);
            let mgr2 = m2.manager().lock().unwrap();
            assert_eq!(mgr2.server_id, srv_uuid);
            assert_eq!(mgr2.config.limited_lives, 3);
            assert_eq!(mgr2.list_teams(Some(TeamType::Server)).len(), 1);
            assert_eq!(
                mgr2.list_teams(Some(TeamType::Server))[0].display_name(),
                "ServerHub"
            );
        });
    }

    #[test]
    fn party_promote_demote_owner_cant_leave_and_allies_checks() {
        with_mod(|m| {
            let mut host = FakeHost::new();
            let alice_id = 0x1111u128;
            let bob_id = 0x2222u128;
            let carol_id = 0x3333u128;
            host.join(alice_id, 1).name = "Alice".to_owned();
            host.join(bob_id, 2).name = "Bob".to_owned();
            host.join(carol_id, 3).name = "Carol".to_owned();
            let alice = host.player(alice_id).unwrap();
            let bob = host.player(bob_id).unwrap();

            for (u, n) in [(alice_id, "Alice"), (bob_id, "Bob"), (carol_id, "Carol")] {
                let mut ev = PlayerLoggedInEvent { player: u, name: n };
                m.player_logged_in(&mut host, &mut ev);
            }

            // allies list must reject players not in a party
            let allies_list = console_cmd(&["ftbteams", "party", "allies", "list"], vec![]);
            let mut run = RunModCommandEvent {
                source: &player_source(alice),
                command: &allies_list,
                cancelled: false,
            };
            assert_eq!(m.run_mod_command(&mut host, &mut run), Flow::Cancel);
            assert!(
                host.commands
                    .failure
                    .last()
                    .unwrap()
                    .plain()
                    .contains("not in a party")
            );

            // Create party, invite Bob, Bob joins
            let create = console_cmd(
                &["ftbteams", "party", "create"],
                vec![CommandArgument::new(
                    "name".into(),
                    CommandArgumentValue::String("CrewAlpha".into()),
                )],
            );
            let mut run = RunModCommandEvent {
                source: &player_source(alice),
                command: &create,
                cancelled: false,
            };
            assert_eq!(m.run_mod_command(&mut host, &mut run), Flow::Cancel);

            let invite = console_cmd(
                &["ftbteams", "party", "invite"],
                vec![CommandArgument::new(
                    "players".into(),
                    CommandArgumentValue::Players(vec![bob]),
                )],
            );
            let mut run = RunModCommandEvent {
                source: &player_source(alice),
                command: &invite,
                cancelled: false,
            };
            assert_eq!(m.run_mod_command(&mut host, &mut run), Flow::Cancel);

            let join = console_cmd(
                &["ftbteams", "party", "join"],
                vec![CommandArgument::new(
                    "team".into(),
                    CommandArgumentValue::String("CrewAlpha".into()),
                )],
            );
            let mut run = RunModCommandEvent {
                source: &player_source(bob),
                command: &join,
                cancelled: false,
            };
            assert_eq!(m.run_mod_command(&mut host, &mut run), Flow::Cancel);

            // Promote Bob -> Officer
            let promote = console_cmd(
                &["ftbteams", "party", "promote"],
                vec![CommandArgument::new(
                    "players".into(),
                    CommandArgumentValue::Players(vec![bob]),
                )],
            );
            let mut run = RunModCommandEvent {
                source: &player_source(alice),
                command: &promote,
                cancelled: false,
            };
            assert_eq!(m.run_mod_command(&mut host, &mut run), Flow::Cancel);
            assert!(
                host.commands
                    .feedback
                    .last()
                    .unwrap()
                    .plain()
                    .contains("Promoted Bob to Officer!")
            );

            // Owner cannot leave while Bob is still in the party
            let leave = console_cmd(&["ftbteams", "party", "leave"], vec![]);
            let mut run = RunModCommandEvent {
                source: &player_source(alice),
                command: &leave,
                cancelled: false,
            };
            assert_eq!(m.run_mod_command(&mut host, &mut run), Flow::Cancel);
            assert!(
                host.commands
                    .failure
                    .last()
                    .unwrap()
                    .plain()
                    .contains("Hand over team leadership")
            );

            // Demote Bob -> Member
            let demote = console_cmd(
                &["ftbteams", "party", "demote"],
                vec![CommandArgument::new(
                    "players".into(),
                    CommandArgumentValue::Players(vec![bob]),
                )],
            );
            let mut run = RunModCommandEvent {
                source: &player_source(alice),
                command: &demote,
                cancelled: false,
            };
            assert_eq!(m.run_mod_command(&mut host, &mut run), Flow::Cancel);
            assert!(
                host.commands
                    .feedback
                    .last()
                    .unwrap()
                    .plain()
                    .contains("Demoted Bob to Member!")
            );

            // Add/list/remove ally Carol
            let ally_add = console_cmd(
                &["ftbteams", "party", "allies", "add"],
                vec![CommandArgument::new(
                    "player".into(),
                    CommandArgumentValue::String("Carol".into()),
                )],
            );
            let mut run = RunModCommandEvent {
                source: &player_source(alice),
                command: &ally_add,
                cancelled: false,
            };
            assert_eq!(m.run_mod_command(&mut host, &mut run), Flow::Cancel);

            let mut run = RunModCommandEvent {
                source: &player_source(alice),
                command: &allies_list,
                cancelled: false,
            };
            assert_eq!(m.run_mod_command(&mut host, &mut run), Flow::Cancel);
            assert!(
                host.commands
                    .feedback
                    .last()
                    .unwrap()
                    .plain()
                    .contains("Carol")
            );

            let ally_rm = console_cmd(
                &["ftbteams", "party", "allies", "remove"],
                vec![CommandArgument::new(
                    "player".into(),
                    CommandArgumentValue::String("Carol".into()),
                )],
            );
            let mut run = RunModCommandEvent {
                source: &player_source(alice),
                command: &ally_rm,
                cancelled: false,
            };
            assert_eq!(m.run_mod_command(&mut host, &mut run), Flow::Cancel);
            assert!(
                host.commands
                    .feedback
                    .last()
                    .unwrap()
                    .plain()
                    .contains("Removed Carol")
            );

            // Force-disband displays actual party name
            let disband = console_cmd(
                &["ftbteams", "force-disband"],
                vec![CommandArgument::new(
                    "team".into(),
                    CommandArgumentValue::String("CrewAlpha".into()),
                )],
            );
            let mut run = RunModCommandEvent {
                source: &op_console_source(),
                command: &disband,
                cancelled: false,
            };
            assert_eq!(m.run_mod_command(&mut host, &mut run), Flow::Cancel);
            assert!(
                host.commands
                    .feedback
                    .last()
                    .unwrap()
                    .plain()
                    .contains("Forcibly disbanded party team 'CrewAlpha'")
            );
        });
    }

    #[test]
    fn player_died_consumes_party_lives_and_kicks_at_zero() {
        with_mod(|m| {
            let mut host = FakeHost::new();
            let alice = 0x101u128;
            let bob = 0x202u128;
            host.join(alice, 1).name = "Alice".to_owned();
            host.join(bob, 2).name = "Bob".to_owned();

            {
                let mut mgr = m.manager().lock().unwrap();
                mgr.config.limited_lives = 1;
                mgr.player_logged_in(alice, "Alice");
                mgr.player_logged_in(bob, "Bob");
                let (pid, _) = mgr.create_party(alice, "Alice", "Hardcore", None).unwrap();
                mgr.invite_to_party(alice, &[bob]).unwrap();
                mgr.join_party(bob, "Bob", pid).unwrap();
            }

            let mut d1 = PlayerDiedEvent {
                player: bob,
                cause: Some("fall"),
            };
            m.player_died(&mut host, &mut d1);
            assert_eq!(
                m.manager()
                    .lock()
                    .unwrap()
                    .get_team_for_player(bob)
                    .unwrap()
                    .properties
                    .lives_remaining,
                0
            );

            // Second death kicks Bob back to personal team
            let mut d2 = PlayerDiedEvent {
                player: bob,
                cause: Some("lava"),
            };
            m.player_died(&mut host, &mut d2);
            let mgr = m.manager().lock().unwrap();
            assert_eq!(
                mgr.get_team_for_player(bob).unwrap().team_type,
                TeamType::Player
            );
            assert_eq!(
                mgr.get_team_for_player(alice).unwrap().team_type,
                TeamType::Party
            );
        });
    }

    fn open_world(m: &Ftbteams, host: &mut FakeHost, files: game::test_world::Saved) -> Option<game::test_world::Saved> {
        m.server_about_to_start(host, &mut ServerAboutToStartEvent { dedicated: false });
        let before = game::test_world::open(Some(files));
        m.server_started(host, &mut ServerStartedEvent { dedicated: false });
        before
    }

    fn server_teams(m: &Ftbteams) -> Vec<String> {
        let mgr = m.manager().lock().unwrap();
        mgr.list_teams(Some(TeamType::Server)).iter().map(|t| t.display_name().to_owned()).collect()
    }

    fn create_server_team(m: &Ftbteams, host: &mut FakeHost, name: &str) {
        let create = console_cmd(
            &["ftbteams", "server", "create"],
            vec![CommandArgument::new("name".into(), CommandArgumentValue::String(name.into()))],
        );
        let mut run = RunModCommandEvent {
            source: &op_console_source(),
            command: &create,
            cancelled: false,
        };
        assert_eq!(m.run_mod_command(host, &mut run), Flow::Cancel);
    }

    #[test]
    fn each_world_keeps_its_own_teams() {
        with_mod(|m| {
            let mut host = FakeHost::new();
            open_world(&m, &mut host, Default::default());
            create_server_team(&m, &mut host, "InA");

            // The same value of the mod goes on to world B.
            let a = open_world(&m, &mut host, Default::default()).unwrap();
            assert!(server_teams(&m).is_empty(), "world B shows {:?}", server_teams(&m));
            create_server_team(&m, &mut host, "InB");

            open_world(&m, &mut host, a);
            assert_eq!(server_teams(&m), ["InA"]);
        });
    }

    #[test]
    fn a_state_that_was_not_read_is_not_saved_over() {
        with_mod(|m| {
            let mut host = FakeHost::new();
            let broken = game::test_world::Saved::from([(game::STATE_FILE.to_owned(), b"{\"teams\": [".to_vec())]);
            open_world(&m, &mut host, broken.clone());
            create_server_team(&m, &mut host, "New");
            m.server_stopping(&mut host, &mut ServerStoppingEvent { dedicated: false });
            assert_eq!(game::test_world::open(None), Some(broken));
        });
    }
}
