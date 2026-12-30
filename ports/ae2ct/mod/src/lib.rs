//! Horizon port of AE2:Crafting Tree (`ae2ct`).
//!
//! Clean-room Rust rewrite of `ae2ct-1.21.1-1.1.1.jar`:
//! - Pure-Rust domain rules, tree builder, compact/loose layouts, missing-only pruning,
//!   wire codec, viewport pan/zoom/navigation, tooltips, config TOML, and PNG diagram
//!   exporter live in `rules.rs` (zero Horizon types; unit-tested in `tests/logic/`).
//! - Horizon host glue, commands, settings, configs, and clean-room procedural UI live
//!   in `lib.rs`, `game.rs`, and `ui.rs`.

pub mod rules;

mod game;
mod ui;

use game::{feedback, lock};
use mod_api::*;
use rules::{CONFIG_FILE, Config, CraftingTreeBuilder, MOD_ID, Point, node_tooltip_lines, render_tree_png, sample_plan};
use std::sync::{Arc, Mutex};
use ui::{Page, PendingAction, TreeUi};

/// Shared runtime state kept across Horizon hook calls.
#[derive(Default)]
pub struct State {
    config: Mutex<Config>,
    ui: TreeUi,
}

/// Horizon mod entry point for `ae2ct`.
#[derive(Default)]
pub struct Ae2ct {
    s: Arc<State>,
}

const SERVER_COMMANDS: [&str; 9] = [
    "ae2ct info",
    "ae2ct tree",
    "ae2ct tree missing",
    "ae2ct tree compact",
    "ae2ct tree loose",
    "ae2ct config",
    "ae2ct config set <key:word> <value:boolean>",
    "ae2ct screenshot",
    "ae2ct tooltip <x:integer> <y:integer>",
];

// Root literal must differ from server command root `ae2ct`, otherwise Horizon drops
// client commands because the root name is already owned by `/ae2ct`.
const CLIENT_COMMANDS: [&str; 2] = ["ae2ctgui open", "ae2ctgui settings"];

#[mod_api::horizon_mod]
impl Hooks for Ae2ct {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let mut settings = [
            SettingSpec::toggle(
                Config::KEY_USE_COMPACT_TREE,
                "ae2ct.setting.use_compact_tree",
                false,
            ),
            SettingSpec::toggle(
                Config::KEY_SCREENSHOT_SHOW_COUNT,
                "ae2ct.setting.screenshot_show_count",
                false,
            ),
            SettingSpec::toggle(
                Config::KEY_SHOW_MISSING_ONLY_BY_DEFAULT,
                "ae2ct.setting.show_missing_only_by_default",
                false,
            ),
        ];
        settings[0].tooltip = Some("ae2ct.setting.use_compact_tree.tooltip".into());
        settings[1].tooltip = Some("ae2ct.setting.screenshot_show_count.tooltip".into());
        settings[2].tooltip = Some("ae2ct.setting.show_missing_only_by_default.tooltip".into());
        for spec in settings {
            let _ = r.register_setting(spec);
        }
    }

    fn register_configs(&self, _host: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        let mut cfg = mod_api::Config::new(MOD_ID, ConfigKind::Client, &Config::default().to_toml());
        cfg.file = CONFIG_FILE.to_owned();
        event.configs.push(cfg);
    }

    fn config_loading(&self, _host: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        apply_config_text(&self.s, &event.config.mod_id, &event.config.text);
    }

    fn config_reloading(&self, _host: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        apply_config_text(&self.s, &event.config.mod_id, &event.config.text);
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, event: &mut SettingChangedEvent<'_>) {
        if event.mod_id != MOD_ID {
            return;
        }
        let cfg = {
            let mut c = lock(&self.s.config);
            if let Some(val) = host.setting_bool(event.key) {
                let _ = c.set_key(event.key, val);
            }
            *c
        };
        self.s.ui.sync_config(cfg);
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in SERVER_COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        let Some(reply) = run_server_command(&self.s, event.command) else {
            return Flow::Continue;
        };
        if event.command.literals.iter().map(String::as_str).collect::<Vec<_>>() == ["ae2ct", "config", "set"]
            && let Some(key) = find_word_arg(event.command, "key")
            && let Some(val) = find_bool_arg(event.command, "value")
            && lock(&self.s.config).get_key(key).is_some()
        {
            host.set_setting(MOD_ID, key, if val { "true" } else { "false" });
        }
        for line in reply.lines() {
            feedback(host, line);
        }
        Flow::Cancel
    }

    fn register_client_commands(&self, _host: &mut dyn ClientHost, event: &mut RegisterClientCommandsEvent<'_>) {
        for usage in CLIENT_COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn command(&self, _host: &mut dyn ClientHost, event: &mut CommandEvent<'_>) -> Flow {
        let cmd = event.command.trim();
        let cfg = *lock(&self.s.config);
        match cmd {
            // Queue open for client_tick_pre so the chat screen finishes closing first.
            "ae2ctgui open" => {
                self.s.ui.queue_open(Page::Tree, cfg);
                Flow::Cancel
            }
            "ae2ctgui settings" => {
                self.s.ui.queue_open(Page::Settings, cfg);
                Flow::Cancel
            }
            _ => Flow::Continue,
        }
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPreEvent) {
        let Some(action) = self.s.ui.take_pending() else {
            return;
        };
        match action {
            PendingAction::Open(_) => {
                if host.mod_screen_open(MOD_ID) {
                    self.s.ui.set_open(true);
                }
            }
            PendingAction::Close => {
                host.mod_screen_close(MOD_ID);
                self.s.ui.set_open(false);
            }
            PendingAction::ExportScreenshot => {
                let cfg = *lock(&self.s.config);
                match self.s.ui.export_png(cfg) {
                    Ok(msg) | Err(msg) => self.s.ui.set_status(msg),
                }
            }
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if self.s.ui.is_open() || host.mod_screen() == Some(MOD_ID) {
            let cfg = *lock(&self.s.config);
            self.s.ui.draw(host, &mut *event.draw, event.screen, cfg);
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() == Some(MOD_ID) {
            return self.s.ui.press(host, event.screen, event.button, &self.s.config);
        }
        Flow::Continue
    }

    fn screen_mouse_dragged_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseDraggedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() == Some(MOD_ID) {
            return self.s.ui.drag(host, event.screen, event.button, event.delta);
        }
        Flow::Continue
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() == Some(MOD_ID) {
            return self.s.ui.scroll(host, event.screen, event.scroll);
        }
        Flow::Continue
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() == Some(MOD_ID) {
            return self.s.ui.key(host, event.key);
        }
        Flow::Continue
    }

    fn screen_closing(&self, _host: &dyn ClientHost, _event: &mut ScreenClosingEvent<'_>) {
        self.s.ui.on_screen_closing();
    }
}

/// Dispatch `/ae2ct ...` server commands purely against `State` and `rules`.
fn run_server_command(state: &State, cmd: &CommandInvocation) -> Option<String> {
    let lits: Vec<&str> = cmd.literals.iter().map(String::as_str).collect();
    if lits.first() != Some(&"ae2ct") {
        return None;
    }
    let cfg = *lock(&state.config);
    let plan = sample_plan();

    match lits.as_slice() {
        ["ae2ct", "info"] => Some(format!(
            "ae2ct (AE2:Crafting Tree) | compact={} | screenshot_show_count={} | show_missing_only_by_default={}",
            cfg.use_compact_tree, cfg.screenshot_show_count, cfg.show_missing_only_by_default
        )),
        ["ae2ct", "tree"] => format_tree_output(&plan, cfg.show_missing_only_by_default, cfg.use_compact_tree),
        ["ae2ct", "tree", "missing"] => format_tree_output(&plan, true, cfg.use_compact_tree),
        ["ae2ct", "tree", "compact"] => format_tree_output(&plan, cfg.show_missing_only_by_default, true),
        ["ae2ct", "tree", "loose"] => format_tree_output(&plan, cfg.show_missing_only_by_default, false),
        ["ae2ct", "config"] => Some(cfg.to_toml().trim_end().to_owned()),
        ["ae2ct", "config", "set"] => {
            let key = find_word_arg(cmd, "key")?;
            let val = find_bool_arg(cmd, "value")?;
            let updated = {
                let mut c = lock(&state.config);
                if !c.set_key(key, val) {
                    return Some(format!("ae2ct: unknown config key '{key}'"));
                }
                *c
            };
            state.ui.sync_config(updated);
            Some(format!("ae2ct config updated: {key} = {val}"))
        }
        ["ae2ct", "screenshot"] => {
            let Some(mgr) = CraftingTreeBuilder::build(&plan, cfg.show_missing_only_by_default, cfg.use_compact_tree) else {
                return Some("ae2ct: Waiting for craft confirm calculation to complete".to_owned());
            };
            let png = render_tree_png(&mgr, cfg.screenshot_show_count);
            let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
            match game::save_screenshot_png(cwd, &png) {
                Ok(path) => Some(format!(
                    "ae2ct screenshot saved: {} ({} bytes, show_count={})",
                    path.display(),
                    png.len(),
                    cfg.screenshot_show_count
                )),
                Err(e) => Some(format!("ae2ct screenshot failed: {e}")),
            }
        }
        ["ae2ct", "tooltip"] => {
            let x = find_int_arg(cmd, "x")?;
            let y = find_int_arg(cmd, "y")?;
            let mgr = CraftingTreeBuilder::build(&plan, false, cfg.use_compact_tree)?;
            let Some(id) = mgr.node_id_at(Point::new(x, y)) else {
                let mode = if cfg.use_compact_tree { "compact" } else { "loose" };
                return Some(format!("ae2ct: no node at ({x},{y}) in {mode} layout"));
            };
            let lines = node_tooltip_lines(&mgr, id, &plan.recipes.output.what);
            Some(lines.join(" | "))
        }
        _ => None,
    }
}

fn format_tree_output(plan: &rules::CraftingPlan, missing_only: bool, compact: bool) -> Option<String> {
    let Some(mgr) = CraftingTreeBuilder::build(plan, missing_only, compact) else {
        return Some("ae2ct: empty plan".to_owned());
    };
    let mode = if compact { "compact" } else { "loose" };
    Some(format!(
        "ae2ct tree ({mode}, missing_only={missing_only}, nodes={}, missing={}, grid={}x{})\n{}",
        mgr.total_nodes(),
        mgr.missing_nodes(),
        mgr.max_x,
        mgr.max_y,
        mgr.render_text_tree()
    ))
}

fn apply_config_text(state: &State, mod_id: &str, text: &str) {
    if mod_id == MOD_ID {
        let parsed = Config::from_toml(text);
        *lock(&state.config) = parsed;
        state.ui.sync_config(parsed);
    }
}

fn find_word_arg<'a>(cmd: &'a CommandInvocation, name: &str) -> Option<&'a str> {
    cmd.arguments.iter().find(|a| a.name == name).and_then(|a| match &a.value {
        CommandArgumentValue::String(s) => Some(s.as_str()),
        _ => None,
    })
}

fn find_bool_arg(cmd: &CommandInvocation, name: &str) -> Option<bool> {
    cmd.arguments.iter().find(|a| a.name == name).and_then(|a| match a.value {
        CommandArgumentValue::Boolean(b) => Some(b),
        _ => None,
    })
}

fn find_int_arg(cmd: &CommandInvocation, name: &str) -> Option<i32> {
    cmd.arguments.iter().find(|a| a.name == name).and_then(|a| match a.value {
        CommandArgumentValue::Integer(n) => Some(n),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn make_invocation(literals: &[&str], arguments: Vec<CommandArgument>) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_owned()).collect(),
            arguments,
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        )
    }

    #[test]
    fn registers_settings_and_commands_on_fake_host() {
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Ae2ct::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mod_impl = Ae2ct::default();

            let mut cmds = Vec::new();
            let mut reg_event = RegisterCommandsEvent { commands: &mut cmds };
            mod_impl.register_commands(&mut host, &mut reg_event);
            assert_eq!(cmds.len(), SERVER_COMMANDS.len());

            let mut client_cmds = Vec::new();
            let mut client_reg = RegisterClientCommandsEvent { commands: &mut client_cmds };
            mod_impl.register_client_commands(&mut host, &mut client_reg);
            assert_eq!(client_cmds.len(), CLIENT_COMMANDS.len());

            let mut configs = Vec::new();
            let mut cfg_event = RegisterConfigsEvent { configs: &mut configs };
            mod_impl.register_configs(HostSide::Client(&mut host), &mut cfg_event);
            assert_eq!(configs.len(), 1);
            assert_eq!(configs[0].file, CONFIG_FILE);
            assert_eq!(configs[0].mod_id, MOD_ID);
        });
    }

    #[test]
    fn config_loading_and_reloading_update_state() {
        let mod_impl = Ae2ct::default();
        apply_config_text(
            &mod_impl.s,
            MOD_ID,
            "use_compact_tree = true\nscreenshot_show_count = true\n",
        );
        let cfg = *lock(&mod_impl.s.config);
        assert!(cfg.use_compact_tree);
        assert!(cfg.screenshot_show_count);
        assert!(!cfg.show_missing_only_by_default);

        apply_config_text(
            &mod_impl.s,
            MOD_ID,
            "use_compact_tree = false\nshow_missing_only_by_default = true\n",
        );
        let cfg2 = *lock(&mod_impl.s.config);
        assert!(!cfg2.use_compact_tree);
        assert!(cfg2.show_missing_only_by_default);
    }

    fn with_world_mods<R>(f: impl FnOnce(&mut FakeHost, &Ae2ct) -> R) -> R {
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Ae2ct::default()))];
        testing::with_mods(entries.into(), || {
            let _phase = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
            let mut host = FakeHost::new();
            let mod_impl = Ae2ct::default();
            f(&mut host, &mod_impl)
        })
    }

    #[test]
    fn server_commands_info_tree_and_config_set() {
        with_world_mods(|host, mod_impl| {
            let source = CommandSource::Console { permission: PermissionLevel::Owners };

            // /ae2ct info via Hooks::run_mod_command
            let inv_info = make_invocation(&["ae2ct", "info"], vec![]);
            let mut ev = RunModCommandEvent { source: &source, command: &inv_info, cancelled: false };
            assert!(matches!(mod_impl.run_mod_command(host, &mut ev), Flow::Cancel));

            // /ae2ct config set use_compact_tree true (FakeHost stubs set_setting as unimplemented,
            // so verify command dispatch logic directly)
            let inv_set = make_invocation(
                &["ae2ct", "config", "set"],
                vec![
                    CommandArgument::new(
                        "key".into(),
                        CommandArgumentValue::String("use_compact_tree".into()),
                    ),
                    CommandArgument::new("value".into(), CommandArgumentValue::Boolean(true)),
                ],
            );
            let set_reply = run_server_command(&mod_impl.s, &inv_set).unwrap();
            assert_eq!(set_reply, "ae2ct config updated: use_compact_tree = true");
            assert!(lock(&mod_impl.s.config).use_compact_tree);

            // /ae2ct tree missing
            let inv_missing = make_invocation(&["ae2ct", "tree", "missing"], vec![]);
            let out = run_server_command(&mod_impl.s, &inv_missing).unwrap();
            assert!(out.contains("missing_only=true"));
            assert!(out.contains("minecraft:raw_iron"));
            assert!(!out.contains("minecraft:oak_log"));

            // /ae2ct tree compact vs loose
            let out_compact = run_server_command(&mod_impl.s, &make_invocation(&["ae2ct", "tree", "compact"], vec![])).unwrap();
            let out_loose = run_server_command(&mod_impl.s, &make_invocation(&["ae2ct", "tree", "loose"], vec![])).unwrap();
            assert!(out_compact.contains("(compact,"));
            assert!(out_loose.contains("(loose,"));
        });
    }

    #[test]
    fn tooltip_command_formats_root_and_missing_leaf() {
        let mod_impl = Ae2ct::default();
        // Loose layout root is at (1, 1)
        let root_tip = run_server_command(
            &mod_impl.s,
            &make_invocation(
                &["ae2ct", "tooltip"],
                vec![
                    CommandArgument::new("x".into(), CommandArgumentValue::Integer(1)),
                    CommandArgument::new("y".into(), CommandArgumentValue::Integer(1)),
                ],
            ),
        )
        .unwrap();
        assert!(root_tip.contains("minecraft:iron_pickaxe"));
        assert!(root_tip.contains("Output: 2"));
    }

    #[test]
    fn ignore_unrelated_mod_config() {
        let mod_impl = Ae2ct::default();
        apply_config_text(&mod_impl.s, "other_mod", "use_compact_tree = true\n");
        assert!(!lock(&mod_impl.s.config).use_compact_tree);
    }

    #[test]
    fn unknown_config_key_reports_error() {
        let mod_impl = Ae2ct::default();
        let inv = make_invocation(
            &["ae2ct", "config", "set"],
            vec![
                CommandArgument::new("key".into(), CommandArgumentValue::String("nope".into())),
                CommandArgument::new("value".into(), CommandArgumentValue::Boolean(true)),
            ],
        );
        let msg = run_server_command(&mod_impl.s, &inv).unwrap();
        assert!(msg.contains("unknown config key"));
    }

    #[test]
    fn client_commands_open_tree_and_settings() {
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Ae2ct::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mod_impl = Ae2ct::default();
            let mut ev_open = CommandEvent { command: "ae2ctgui open", cancelled: false };
            assert!(matches!(mod_impl.command(&mut host, &mut ev_open), Flow::Cancel));
            assert_eq!(mod_impl.s.ui.take_pending(), Some(PendingAction::Open(Page::Tree)));

            let mut ev_settings = CommandEvent { command: "ae2ctgui settings", cancelled: false };
            assert!(matches!(mod_impl.command(&mut host, &mut ev_settings), Flow::Cancel));
            assert_eq!(mod_impl.s.ui.take_pending(), Some(PendingAction::Open(Page::Settings)));

            let mut ev_other = CommandEvent { command: "say hi", cancelled: false };
            assert!(matches!(mod_impl.command(&mut host, &mut ev_other), Flow::Continue));
        });
    }

    #[test]
    fn client_and_server_command_roots_do_not_collide() {
        let server_roots: std::collections::BTreeSet<&str> = SERVER_COMMANDS
            .iter()
            .filter_map(|s| s.split_whitespace().next())
            .collect();
        let client_roots: std::collections::BTreeSet<&str> = CLIENT_COMMANDS
            .iter()
            .filter_map(|s| s.split_whitespace().next())
            .collect();
        assert!(
            server_roots.is_disjoint(&client_roots),
            "client command roots {client_roots:?} collide with server roots {server_roots:?}"
        );
    }

    #[test]
    fn tooltip_command_tracks_compact_vs_loose_and_misses() {
        let mod_impl = Ae2ct::default();
        let tip = |s: &State, x: i32, y: i32| {
            run_server_command(
                s,
                &make_invocation(
                    &["ae2ct", "tooltip"],
                    vec![
                        CommandArgument::new("x".into(), CommandArgumentValue::Integer(x)),
                        CommandArgument::new("y".into(), CommandArgumentValue::Integer(y)),
                    ],
                ),
            )
            .unwrap()
        };

        // Loose mode: root pickaxe is at (1, 1)
        assert!(tip(&mod_impl.s, 1, 1).contains("minecraft:iron_pickaxe | Output: 2"));
        assert!(tip(&mod_impl.s, 99, 99).contains("no node at (99,99) in loose layout"));

        // Switch to compact mode: root moves to (0, 0), stick lands at (1, 1)
        apply_config_text(&mod_impl.s, MOD_ID, "use_compact_tree = true\n");
        assert!(tip(&mod_impl.s, 0, 0).contains("minecraft:iron_pickaxe | Output: 2"));
        assert!(tip(&mod_impl.s, 1, 1).contains("minecraft:stick | Use: 4 | Info: | Crafting: 4"));
        assert!(tip(&mod_impl.s, 99, 99).contains("no node at (99,99) in compact layout"));
    }

    #[test]
    fn default_tree_and_config_commands_respect_state() {
        let mod_impl = Ae2ct::default();
        let default_tree = run_server_command(&mod_impl.s, &make_invocation(&["ae2ct", "tree"], vec![])).unwrap();
        assert!(default_tree.contains("(loose, missing_only=false, nodes=7, missing=1, grid=4x5)"));

        apply_config_text(
            &mod_impl.s,
            MOD_ID,
            "use_compact_tree = true\nshow_missing_only_by_default = true\n",
        );
        let updated_tree = run_server_command(&mod_impl.s, &make_invocation(&["ae2ct", "tree"], vec![])).unwrap();
        assert!(updated_tree.contains("(compact, missing_only=true, nodes=3, missing=1, grid=1x3)"));

        let cfg_text = run_server_command(&mod_impl.s, &make_invocation(&["ae2ct", "config"], vec![])).unwrap();
        assert!(cfg_text.contains("use_compact_tree = true"));
        assert!(cfg_text.contains("show_missing_only_by_default = true"));
        assert!(cfg_text.contains("screenshot_show_count = false"));
    }

    #[test]
    fn ui_interactions_toolbar_settings_and_escape_flow() {
        let mod_impl = Ae2ct::default();
        let cfg = *lock(&mod_impl.s.config);
        mod_impl.s.ui.queue_open(Page::Tree, cfg);
        assert_eq!(mod_impl.s.ui.take_pending(), Some(PendingAction::Open(Page::Tree)));

        let size = [640.0f32, 480.0];
        let ox = ((640.0 - rules::layout::SCREEN_W) * 0.5_f32).floor();
        let oy = ((480.0 - rules::layout::SCREEN_H) * 0.5_f32).floor();

        // Click compact-layout toolbar button (index 3, y_offset = 86.0)
        let mut persisted = Vec::new();
        assert!(matches!(
            mod_impl.s.ui.press_inner(true, size, [ox - 12.0, oy + 92.0], 0, &mod_impl.s.config, |k, v| {
                persisted.push((k.to_owned(), v));
            }),
            Flow::Cancel
        ));
        assert!(lock(&mod_impl.s.config).use_compact_tree);
        assert_eq!(persisted, vec![(Config::KEY_USE_COMPACT_TREE.to_owned(), true)]);

        // Click settings toolbar button (index 0, y_offset = 20.0)
        assert!(matches!(
            mod_impl.s.ui.press_inner(true, size, [ox - 12.0, oy + 26.0], 0, &mod_impl.s.config, |_, _| {}),
            Flow::Cancel
        ));
        assert_eq!(mod_impl.s.ui.page(), Page::Settings);

        // Toggle screenshot_show_count checkbox on Settings screen (row y = 50.0)
        let sx = ((640.0 - rules::layout::SETTING_W) * 0.5_f32).floor();
        let sy = ((480.0 - rules::layout::SETTING_H) * 0.5_f32).floor();
        assert!(matches!(
            mod_impl.s.ui.press_inner(true, size, [sx + 30.0, sy + 58.0], 0, &mod_impl.s.config, |k, v| {
                persisted.push((k.to_owned(), v));
            }),
            Flow::Cancel
        ));
        assert!(lock(&mod_impl.s.config).screenshot_show_count);
        assert_eq!(
            persisted.last(),
            Some(&(Config::KEY_SCREENSHOT_SHOW_COUNT.to_owned(), true))
        );

        // Escape in Settings returns to Tree (does NOT queue Close)
        assert!(matches!(mod_impl.s.ui.key_inner(true, "Escape"), Flow::Cancel));
        assert_eq!(mod_impl.s.ui.page(), Page::Tree);
        assert_eq!(mod_impl.s.ui.take_pending(), None);

        // Escape in Tree queues Close
        assert!(matches!(mod_impl.s.ui.key_inner(true, "Escape"), Flow::Cancel));
        assert_eq!(mod_impl.s.ui.take_pending(), Some(PendingAction::Close));

        // Events ignored when mod screen is not active
        assert!(matches!(mod_impl.s.ui.key_inner(false, "Escape"), Flow::Continue));
    }

    #[test]
    fn ui_node_click_selects_node_and_notes_xei_gap() {
        let mod_impl = Ae2ct::default();
        mod_impl.s.ui.queue_open(Page::Tree, Config::default());

        let size = [640.0f32, 480.0];
        let ox = ((640.0 - rules::layout::SCREEN_W) * 0.5_f32).floor();
        let oy = ((480.0 - rules::layout::SCREEN_H) * 0.5_f32).floor();
        // Loose root node at (1, 1) -> local (50..66, 60..76)
        assert!(matches!(
            mod_impl.s.ui.press_inner(true, size, [ox + 58.0, oy + 68.0], 0, &mod_impl.s.config, |_, _| {}),
            Flow::Cancel
        ));
        assert_eq!(mod_impl.s.ui.selected_node(), Some(0));
        let status = mod_impl.s.ui.last_status().unwrap();
        assert!(status.contains("minecraft:iron_pickaxe"));
        assert!(status.contains("recipes"));

        // ArrowDown moves from root (0) to first child (iron_ingot = 1)
        assert!(matches!(mod_impl.s.ui.key_inner(true, "ArrowDown"), Flow::Cancel));
        assert_ne!(mod_impl.s.ui.selected_node(), Some(0));

        // Middle-click resets viewport scroll/offset
        assert!(matches!(
            mod_impl.s.ui.press_inner(true, size, [ox + 58.0, oy + 68.0], 2, &mod_impl.s.config, |_, _| {}),
            Flow::Cancel
        ));
    }

    #[test]
    fn config_set_command_updates_only_requested_key() {
        let mod_impl = Ae2ct::default();
        let inv_set = make_invocation(
            &["ae2ct", "config", "set"],
            vec![
                CommandArgument::new(
                    "key".into(),
                    CommandArgumentValue::String("screenshot_show_count".into()),
                ),
                CommandArgument::new("value".into(), CommandArgumentValue::Boolean(true)),
            ],
        );
        let msg = run_server_command(&mod_impl.s, &inv_set).unwrap();
        assert_eq!(msg, "ae2ct config updated: screenshot_show_count = true");
        assert!(lock(&mod_impl.s.config).screenshot_show_count);
        assert!(!lock(&mod_impl.s.config).use_compact_tree);
        assert!(!lock(&mod_impl.s.config).show_missing_only_by_default);
    }
}
