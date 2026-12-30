//! Horizon port of Retro Factory Manager (`retrofactorymanager`).
//!
//! Pure blueprint graph, SFML codegen/import, JSON+gzip+base64 serde, layout, validation,
//! and editor session logic live in [`rules`] (zero Horizon types, tested in `tests/logic`).
//! Horizon `Hooks`, command registration, and per-player workspace glue live here.
//!
//! Note on upstream SFM integration gaps on Horizon `0342a42`:
//! - Upstream registers `ISFMTextEditorRegistration` inside Super Factory Manager's
//!   (`sfm`) client registry (`SFMTextEditors.REGISTRY_ID`), which does not exist in Horizon.
//! - Horizon `0342a42` exposes `screen` / `menu_screen` hooks only for mod blocks or
//!   content menus, not arbitrary standalone client screens.
//! This port therefore provides the complete clean-room RFM engine plus full in-game
//! `/rfm` command access to create, wire, validate, undo/redo, generate, embed, import,
//! and configure blueprint programs.

mod game;
pub mod rules;

use mod_api::*;
use rules::{
    BLUEPRINT_EDITOR_ID, EditorSession, IoSettings, KNOWN_EDITOR_IDS, NodeSettings, PinRole,
    Severity, graph_serde, sfml_gen, sfml_import, summary_lines, validate_graph,
};
use std::collections::BTreeMap;
use std::sync::Mutex;

/// All command usages registered by Retro Factory Manager.
pub const COMMANDS: [&str; 23] = [
    "rfm status",
    "rfm new <name:word>",
    "rfm rename <name:word>",
    "rfm add timer <ticks:integer>",
    "rfm add redstone",
    "rfm add input <label:word>",
    "rfm add output <label:word>",
    "rfm add forget",
    "rfm add if <condition:text>",
    "rfm add comment <text:text>",
    "rfm connect <from_index:integer> <pin:word> <to_index:integer>",
    "rfm disconnect <from_index:integer> <pin:word>",
    "rfm remove <index:integer>",
    "rfm nodes",
    "rfm edges",
    "rfm undo",
    "rfm redo",
    "rfm snap <enabled:boolean>",
    "rfm generate",
    "rfm embed",
    "rfm import <sfml:text>",
    "rfm validate",
    "rfm editor <editor:id>",
];

/// Server-side workspace holding each player's active blueprint editor session.
#[derive(Default)]
pub struct State {
    sessions: Mutex<BTreeMap<u128, EditorSession>>,
}

impl State {
    /// Runs a closure against the session for `key`, creating a default session if missing.
    pub fn with_session<R>(&self, key: u128, f: impl FnOnce(&mut EditorSession) -> R) -> R {
        let mut map = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        let session = map.entry(key).or_default();
        f(session)
    }

    /// Dispatches a `/rfm` command invocation and returns feedback text, or `None` if not ours.
    pub fn execute_command(&self, source: &CommandSource, command: &CommandInvocation) -> Option<String> {
        let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
        if words.first() != Some(&"rfm") {
            return None;
        }
        let key = game::session_key(source);
        let msg = self.with_session(key, |session| handle_rfm(session, &words, command));
        Some(msg)
    }
}

fn handle_rfm(session: &mut EditorSession, words: &[&str], command: &CommandInvocation) -> String {
    match words {
        ["rfm", "status"] => {
            let diags = validate_graph(&session.graph, None);
            let errors = diags.iter().filter(|d| d.severity == Severity::Error).count();
            let warns = diags.iter().filter(|d| d.severity == Severity::Warning).count();
            format!(
                "[RFM] '{}' | {} | undo:{} redo:{} | snap:{} | editor:{} (default:{}) | {} err, {} warn",
                session.graph.name,
                session.stats_line(),
                session.undo_depth(),
                session.redo_depth(),
                if session.snap_enabled { "on" } else { "off" },
                session.config.preferred_editor,
                session.config.set_blueprint_as_default_editor,
                errors,
                warns
            )
        }
        ["rfm", "new"] => {
            let Some(CommandArgumentValue::String(name)) = command.argument("name") else {
                return "[RFM] Missing program name".to_string();
            };
            session.push_undo();
            session.graph = rules::BlueprintGraph::new(name.as_str());
            format!("[RFM] Created blueprint '{name}'")
        }
        ["rfm", "rename"] => {
            let Some(CommandArgumentValue::String(name)) = command.argument("name") else {
                return "[RFM] Missing program name".to_string();
            };
            session.push_undo();
            session.graph.name = name.clone();
            format!("[RFM] Renamed blueprint to '{name}'")
        }
        ["rfm", "add", "timer"] => {
            let Some(CommandArgumentValue::Integer(ticks)) = command.argument("ticks") else {
                return "[RFM] Missing tick interval".to_string();
            };
            let y = session.graph.triggers().len() as f64 * rules::TRIGGER_SPACING_Y;
            let id = session.add_node_settings(
                NodeSettings::Timer {
                    amount: *ticks,
                    seconds: false,
                    global: false,
                    offset: 0,
                },
                0.0,
                y,
            );
            let idx = session.graph.index_of(&id).unwrap_or(0);
            format!("[RFM] Added Timer ({ticks} ticks) as node #{idx}")
        }
        ["rfm", "add", "redstone"] => {
            let y = session.graph.triggers().len() as f64 * rules::TRIGGER_SPACING_Y;
            let id = session.add_node_settings(NodeSettings::RedstonePulse, 0.0, y);
            let idx = session.graph.index_of(&id).unwrap_or(0);
            format!("[RFM] Added Redstone Pulse as node #{idx}")
        }
        ["rfm", "add", "input"] => {
            let Some(CommandArgumentValue::String(label)) = command.argument("label") else {
                return "[RFM] Missing label".to_string();
            };
            let x = session.graph.node_count() as f64 * rules::NODE_SPACING_X;
            let io = IoSettings {
                labels: vec![label.clone()],
                ..IoSettings::default()
            };
            let id = session.add_node_settings(NodeSettings::Input(io), x, 0.0);
            let idx = session.graph.index_of(&id).unwrap_or(0);
            format!("[RFM] Added Input from '{label}' as node #{idx}")
        }
        ["rfm", "add", "output"] => {
            let Some(CommandArgumentValue::String(label)) = command.argument("label") else {
                return "[RFM] Missing label".to_string();
            };
            let x = session.graph.node_count() as f64 * rules::NODE_SPACING_X;
            let io = IoSettings {
                labels: vec![label.clone()],
                ..IoSettings::default()
            };
            let id = session.add_node_settings(NodeSettings::Output(io), x, 0.0);
            let idx = session.graph.index_of(&id).unwrap_or(0);
            format!("[RFM] Added Output to '{label}' as node #{idx}")
        }
        ["rfm", "add", "forget"] => {
            let x = session.graph.node_count() as f64 * rules::NODE_SPACING_X;
            let id = session.add_node_settings(NodeSettings::Forget { labels: Vec::new() }, x, 0.0);
            let idx = session.graph.index_of(&id).unwrap_or(0);
            format!("[RFM] Added Forget (all labels) as node #{idx}")
        }
        ["rfm", "add", "if"] => {
            let Some(CommandArgumentValue::String(condition)) = command.argument("condition") else {
                return "[RFM] Missing condition".to_string();
            };
            let x = session.graph.node_count() as f64 * rules::NODE_SPACING_X;
            let id = session.add_node_settings(
                NodeSettings::If {
                    condition: condition.clone(),
                    rows: Vec::new(),
                    join_or: false,
                    use_text: true,
                },
                x,
                0.0,
            );
            let idx = session.graph.index_of(&id).unwrap_or(0);
            format!("[RFM] Added If ({condition}) as node #{idx}")
        }
        ["rfm", "add", "comment"] => {
            let Some(CommandArgumentValue::String(text)) = command.argument("text") else {
                return "[RFM] Missing comment text".to_string();
            };
            let x = session.graph.node_count() as f64 * rules::NODE_SPACING_X;
            let id = session.add_node_settings(NodeSettings::Comment { text: text.clone() }, x, 0.0);
            let idx = session.graph.index_of(&id).unwrap_or(0);
            format!("[RFM] Added Comment as node #{idx}")
        }
        ["rfm", "connect"] => {
            let (
                Some(CommandArgumentValue::Integer(from_i)),
                Some(CommandArgumentValue::String(pin_s)),
                Some(CommandArgumentValue::Integer(to_i)),
            ) = (
                command.argument("from_index"),
                command.argument("pin"),
                command.argument("to_index"),
            )
            else {
                return "[RFM] Usage: /rfm connect <from_index> <pin> <to_index>".to_string();
            };
            let Some(pin) = PinRole::parse_alias(pin_s) else {
                return format!("[RFM] Unknown pin '{pin_s}' (use exec, true, false, or after)");
            };
            let Some(from_id) = session.graph.node_id_at_index((*from_i).max(0) as usize) else {
                return format!("[RFM] Node #{from_i} not found");
            };
            let Some(to_id) = session.graph.node_id_at_index((*to_i).max(0) as usize) else {
                return format!("[RFM] Node #{to_i} not found");
            };
            let mut candidate = session.graph.copy();
            match candidate.connect(&from_id, pin, &to_id) {
                Ok(()) => {
                    session.push_undo();
                    session.graph = candidate;
                    format!("[RFM] Connected #{from_i} ({pin:?}) -> #{to_i}")
                }
                Err(err_key) => format!("[RFM] Error: {}", game::format_connect_error(err_key)),
            }
        }
        ["rfm", "disconnect"] => {
            let (
                Some(CommandArgumentValue::Integer(from_i)),
                Some(CommandArgumentValue::String(pin_s)),
            ) = (command.argument("from_index"), command.argument("pin"))
            else {
                return "[RFM] Usage: /rfm disconnect <from_index> <pin>".to_string();
            };
            let Some(pin) = PinRole::parse_alias(pin_s) else {
                return format!("[RFM] Unknown pin '{pin_s}' (use exec, true, false, after, or in)");
            };
            let Some(from_id) = session.graph.node_id_at_index((*from_i).max(0) as usize) else {
                return format!("[RFM] Node #{from_i} not found");
            };
            let mut candidate = session.graph.copy();
            if candidate.disconnect(&from_id, pin) {
                session.push_undo();
                session.graph = candidate;
                format!("[RFM] Disconnected #{from_i} ({pin:?})")
            } else {
                format!("[RFM] No wire on #{from_i} ({pin:?})")
            }
        }
        ["rfm", "remove"] => {
            let Some(CommandArgumentValue::Integer(idx)) = command.argument("index") else {
                return "[RFM] Usage: /rfm remove <index>".to_string();
            };
            let Some(node_id) = session.graph.node_id_at_index((*idx).max(0) as usize) else {
                return format!("[RFM] Node #{idx} not found");
            };
            let name = session
                .graph
                .node(&node_id)
                .map(|n| n.node_type().display_name())
                .unwrap_or("Node");
            session.push_undo();
            session.graph.remove_nodes(&[node_id]);
            format!("[RFM] Removed node #{idx} ({name})")
        }
        ["rfm", "nodes"] => {
            if session.graph.is_empty() {
                return "[RFM] (empty program)".to_string();
            }
            let lines: Vec<String> = session
                .graph
                .nodes()
                .enumerate()
                .map(|(i, n)| {
                    let sum = summary_lines(&n.settings).join(" | ");
                    format!(
                        "#{} {} ({:.0},{:.0}): {sum}",
                        i + 1,
                        n.node_type().display_name(),
                        n.x,
                        n.y
                    )
                })
                .collect();
            format!("[RFM] Nodes:\n{}", lines.join("\n"))
        }
        ["rfm", "edges"] => {
            if session.graph.edges().is_empty() {
                return "[RFM] No wires".to_string();
            }
            let lines: Vec<String> = session
                .graph
                .edges()
                .iter()
                .map(|e| {
                    let from_idx = session.graph.index_of(&e.from_node).unwrap_or(0);
                    let to_idx = session.graph.index_of(&e.to_node).unwrap_or(0);
                    format!("#{from_idx} ({:?}) -> #{to_idx}", e.from_pin)
                })
                .collect();
            format!("[RFM] Wires:\n{}", lines.join("\n"))
        }
        ["rfm", "undo"] => {
            if session.undo() {
                format!("[RFM] Undone ({})", session.stats_line())
            } else {
                "[RFM] Nothing to undo".to_string()
            }
        }
        ["rfm", "redo"] => {
            if session.redo() {
                format!("[RFM] Redone ({})", session.stats_line())
            } else {
                "[RFM] Nothing to redo".to_string()
            }
        }
        ["rfm", "snap"] => {
            let Some(CommandArgumentValue::Boolean(enabled)) = command.argument("enabled") else {
                return "[RFM] Missing boolean".to_string();
            };
            session.snap_enabled = *enabled;
            format!("[RFM] Snap to grid: {}", if *enabled { "On" } else { "Off" })
        }
        ["rfm", "generate"] => {
            let text = sfml_gen::generate(&session.graph);
            if text.is_empty() {
                "[RFM] (empty program)".to_string()
            } else {
                format!("[RFM] SFML:\n{text}")
            }
        }
        ["rfm", "embed"] => {
            let text = sfml_gen::generate(&session.graph);
            match graph_serde::embed_into_program(&text, &session.graph) {
                Ok(embedded) => format!("[RFM] Embedded:\n{embedded}"),
                Err(e) => format!("[RFM] Failed to embed graph: {e}"),
            }
        }
        ["rfm", "import"] => {
            let Some(CommandArgumentValue::String(sfml)) = command.argument("sfml") else {
                return "[RFM] Missing SFML program".to_string();
            };
            match sfml_import::import_program(sfml) {
                Some(res) => {
                    session.push_undo();
                    let count = res.graph.node_count();
                    let lossless = res.lossless;
                    let notes = res.notes;
                    session.graph = res.graph;
                    if lossless {
                        format!("[RFM] Imported {count} nodes (lossless)")
                    } else {
                        format!(
                            "[RFM] Imported {count} nodes (approximate: {})",
                            notes.join("; ")
                        )
                    }
                }
                None => "[RFM] Failed to parse SFML program".to_string(),
            }
        }
        ["rfm", "validate"] => {
            let diags = validate_graph(&session.graph, None);
            if diags.is_empty() {
                "[RFM] Validation OK (0 errors, 0 warnings)".to_string()
            } else {
                let lines: Vec<String> = diags
                    .iter()
                    .map(|d| {
                        let sev = match d.severity {
                            Severity::Error => "ERROR",
                            Severity::Warning => "WARN",
                        };
                        format!("{sev}: {}", d.message)
                    })
                    .collect();
                format!("[RFM] Validation:\n{}", lines.join("\n"))
            }
        }
        ["rfm", "editor"] => {
            let Some(CommandArgumentValue::String(editor_id)) = command.argument("editor") else {
                return "[RFM] Missing editor id".to_string();
            };
            if !KNOWN_EDITOR_IDS.contains(&editor_id.as_str()) {
                return format!(
                    "[RFM] Unknown editor '{editor_id}'. Known: {}",
                    KNOWN_EDITOR_IDS.join(", ")
                );
            }
            session.config.select_editor(editor_id.as_str());
            let note = if editor_id == BLUEPRINT_EDITOR_ID {
                "blueprint active"
            } else {
                "setBlueprintAsDefaultEditor=false"
            };
            format!("[RFM] Preferred editor set to {editor_id} ({note})")
        }
        _ => "[RFM] Unknown subcommand".to_string(),
    }
}

/// Horizon mod entry point for Retro Factory Manager.
#[derive(Default)]
pub struct Retrofactorymanager {
    pub state: State,
}

#[mod_api::horizon_mod]
impl Hooks for Retrofactorymanager {
    fn register(&self, _r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match self.state.execute_command(event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }

    fn server_stopped(&self, _host: &mut dyn ServerHost, _event: &mut ServerStoppedEvent) {
        if let Ok(mut map) = self.state.sessions.lock() {
            map.clear();
        }
    }
}
