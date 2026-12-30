//! Horizon port of Better Advancements (`betteradvancements`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here
//! and in `game.rs`.
//!
//! Clean-room ARR implementation: copies NO upstream textures, models, sounds, or lang files.
//! Uses Horizon's `DrawContext`, `ScreenWidget`, `SettingSpec`, command, and advancement APIs.

pub mod rules;
mod game;

use game::{PendingClientAction, UiState};
use mod_api::*;
use rules::{BetterAdvancementsConfig, ProgressSnapshot};
use std::sync::Mutex;

struct ModState {
    config: BetterAdvancementsConfig,
    progress: ProgressSnapshot,
    ui: UiState,
    pending_action: Option<PendingClientAction>,
    events_done: usize,
    events_progress: usize,
}

impl Default for ModState {
    fn default() -> Self {
        Self {
            config: BetterAdvancementsConfig::default(),
            progress: ProgressSnapshot::default(),
            ui: UiState::default(),
            pending_action: None,
            events_done: 0,
            events_progress: 0,
        }
    }
}

/// Better Advancements mod entrypoint.
#[derive(Default)]
pub struct Betteradvancements {
    state: Mutex<ModState>,
}

impl Betteradvancements {}

#[mod_api::horizon_mod]
impl Hooks for Betteradvancements {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        game::register_settings(r);
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, event: &mut SettingChangedEvent<'_>) {
        if event.mod_id != rules::MOD_ID {
            return;
        }
        if let Ok(mut st) = self.state.lock() {
            game::sync_config_from_client(host, &mut st.config);
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.extend(game::build_commands());
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> runtime::Flow {
        let Ok(mut st) = self.state.lock() else {
            return runtime::Flow::Continue;
        };
        let ModState {
            config, progress, ..
        } = &mut *st;
        game::handle_command(host, event.source, event.command, config, progress)
    }

    fn player_advancement_done(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut PlayerAdvancementDoneEvent<'_>,
    ) {
        if let Ok(mut st) = self.state.lock() {
            st.progress.record_done(event.advancement);
            st.events_done += 1;
        }
    }

    fn player_advancement_progress(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut PlayerAdvancementProgressEvent<'_>,
    ) {
        let mut obtained = Vec::new();
        let mut unobtained = Vec::new();
        for c in &event.progress.criteria {
            if c.obtained_at.is_some() {
                obtained.push(c.name.clone());
            } else {
                unobtained.push(c.name.clone());
            }
        }
        let done = event.progress.done;
        if let Ok(mut st) = self.state.lock() {
            st.progress
                .record_criterion(event.advancement, obtained, unobtained, done);
            st.events_progress += 1;
        }
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPreEvent) {
        let action = self.state.lock().ok().and_then(|mut st| st.pending_action.take());
        match action {
            Some(PendingClientAction::OpenModScreen) => {
                if let Ok(mut st) = self.state.lock() {
                    game::sync_config_from_client(host, &mut st.config);
                }
                let _ = host.mod_screen_open(rules::MOD_ID);
            }
            Some(PendingClientAction::CloseModScreen) => {
                if let Ok(mut st) = self.state.lock() {
                    st.ui.store_scroll();
                }
                host.mod_screen_close(rules::MOD_ID);
            }
            Some(PendingClientAction::OpenModSettings) => {
                let _ = host.open_mod_settings(rules::MOD_ID);
            }
            None => {}
        }
    }

    fn screen_widgets(&self, host: &dyn ClientHost, event: &mut ScreenWidgetsEvent<'_>) {
        let is_own = event.screen.id == "mod" && host.mod_screen() == Some(rules::MOD_ID);
        if let Ok(st) = self.state.lock() {
            game::populate_screen_widgets(event.screen, is_own, &st.config, &st.ui, event.widgets);
        }
    }

    fn screen_widget_click(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenWidgetClickEvent<'_>,
    ) -> Option<bool> {
        if event.owner != rules::MOD_ID {
            return None;
        }
        let Ok(mut st) = self.state.lock() else {
            return None;
        };
        let ModState {
            config,
            ui,
            pending_action,
            ..
        } = &mut *st;
        let (consumed, action) = game::handle_widget_click(event.id, config, ui);
        if let Some(a) = action {
            *pending_action = Some(a);
        }
        consumed
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        let is_own = event.screen.id == "mod" && host.mod_screen() == Some(rules::MOD_ID);
        let Ok(mut st) = self.state.lock() else {
            return;
        };
        st.ui.last_mouse = event.screen.mouse;
        match event.screen.id {
            "advancements" => {
                game::draw_advancements_overlay(
                    event.draw,
                    event.screen,
                    &st.config,
                    &st.progress,
                    &st.ui,
                );
            }
            "mod" if is_own => {
                let ModState {
                    config,
                    progress,
                    ui,
                    ..
                } = &mut *st;
                game::draw_ba_mod_screen(event.draw, event.screen, config, progress, ui);
            }
            _ => {}
        }
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> runtime::Flow {
        let is_own = event.screen.id == "mod" && host.mod_screen() == Some(rules::MOD_ID);
        let Ok(mut st) = self.state.lock() else {
            return runtime::Flow::Continue;
        };
        game::handle_screen_scroll(
            event.screen.id,
            is_own,
            event.scroll,
            event.modifiers,
            &mut st.ui,
        )
    }

    fn screen_mouse_dragged_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseDraggedPreEvent<'_>,
    ) -> runtime::Flow {
        let is_own = event.screen.id == "mod" && host.mod_screen() == Some(rules::MOD_ID);
        let Ok(mut st) = self.state.lock() else {
            return runtime::Flow::Continue;
        };
        game::handle_screen_drag(
            event.screen.id,
            is_own,
            event.button,
            event.delta,
            &mut st.ui,
        )
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> runtime::Flow {
        if event.screen.id == "mod" && host.mod_screen() == Some(rules::MOD_ID) && event.button == 0 {
            if let Ok(mut st) = self.state.lock() {
                let ModState { config, ui, .. } = &mut *st;
                return game::handle_mod_tab_click(event.screen.rect, event.screen.mouse, config, ui);
            }
        }
        runtime::Flow::Continue
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> runtime::Flow {
        let is_own = event.screen.id == "mod" && host.mod_screen() == Some(rules::MOD_ID);
        if let Ok(mut st) = self.state.lock() {
            let (flow, action) = game::handle_screen_key_pressed(
                event.screen.id,
                is_own,
                event.key,
                event.modifiers,
                &mut st.ui,
            );
            if let Some(a) = action {
                st.pending_action = Some(a);
            }
            return flow;
        }
        runtime::Flow::Continue
    }

    fn screen_key_released_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenKeyReleasedPreEvent<'_>,
    ) -> runtime::Flow {
        if game::is_shift_key(event.key) {
            if let Ok(mut st) = self.state.lock() {
                st.ui.shift_down = false;
            }
        }
        runtime::Flow::Continue
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn make_screen_view<'a>(id: &'static str, rect: [f32; 4], mouse: [f32; 2]) -> ScreenView<'a> {
        ScreenView::from(mod_api::__private::built::ScreenView {
            id,
            menu: None,
            title: None,
            rect,
            slots: 0,
            mouse,
            partial_tick: 0.0,
        })
    }

    fn make_invocation(
        literals: Vec<&str>,
        args: Vec<command::CommandArgument>,
    ) -> command::CommandInvocation {
        command::CommandInvocation::new(
            literals.into_iter().map(str::to_string).collect(),
            args,
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        )
    }

    #[test]
    fn registers_all_16_valid_settings_and_loads_with_mods() {
        let specs = game::build_settings();
        assert_eq!(specs.len(), 16);
        let keys: Vec<&str> = specs.iter().map(|s| s.key.as_str()).collect();
        for spec in &specs {
            assert!(spec.check().is_ok(), "setting failed validation: {}", spec.key);
        }
        for expected in rules::keys::ALL {
            assert!(keys.contains(&expected), "missing setting key {expected}");
        }

        // Verify full mod registration lifecycle on FakeHost/with_mods.
        let entries = vec![ModEntry::new(
            rules::MOD_ID,
            Box::new(Betteradvancements::default()),
        )];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
        });
    }

    #[test]
    fn builds_command_tree_with_alias() {
        let entries = vec![ModEntry::new(
            rules::MOD_ID,
            Box::new(Betteradvancements::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut commands = Vec::new();
            let mut event = RegisterCommandsEvent {
                commands: &mut commands,
            };
            Betteradvancements::default().register_commands(&mut host, &mut event);
            assert!(commands.len() >= 7);
        });
    }

    #[test]
    fn tracks_advancement_done_and_progress_events() {
        let mut host = FakeHost::new();
        let mod_impl = Betteradvancements::default();

        let progress = AdvancementProgress::new(
            vec![
                CriterionProgress::new("stone".into(), Some("2026-12-27 12:00:00 +0000".into())),
                CriterionProgress::new("iron".into(), None),
            ],
            vec![vec!["stone".into()], vec!["iron".into()]],
            1,
            false,
        );
        let mut p_ev = PlayerAdvancementProgressEvent {
            player: 1,
            player_entity_id: 1,
            name: "Tester",
            advancement: "minecraft:story/upgrade_tools",
            criterion: "stone",
            progress_type: ProgressType::Grant,
            progress: &progress,
        };
        mod_impl.player_advancement_progress(&mut host, &mut p_ev);

        let mut d_ev = PlayerAdvancementDoneEvent {
            player: 1,
            name: "Tester",
            advancement: "minecraft:story/root",
        };
        mod_impl.player_advancement_done(&mut host, &mut d_ev);

        let st = mod_impl.state.lock().unwrap();
        assert_eq!(st.events_progress, 1);
        assert_eq!(st.events_done, 1);
        assert_eq!(st.progress.completed_count(), 1);
        assert_eq!(st.progress.in_progress_count(), 1);
        assert_eq!(st.progress.total_criteria_obtained(), 1);
    }

    #[test]
    fn server_commands_status_config_set_cycle_progress() {
        let mut host = FakeHost::new();
        let mod_impl = Betteradvancements::default();
        let source = command::CommandSource::Console {
            permission: PermissionLevel::Owners,
        };

        // status
        let inv = make_invocation(vec!["betteradvancements", "status"], vec![]);
        let mut ev = RunModCommandEvent {
            source: &source,
            command: &inv,
            cancelled: false,
        };
        assert_eq!(mod_impl.run_mod_command(&mut host, &mut ev), runtime::Flow::Cancel);
        assert!(host.commands.feedback.iter().any(|t| t.plain().contains("v0.4.3-alpha.1")));

        // config
        let inv = make_invocation(vec!["betteradvancements", "config"], vec![]);
        let mut ev = RunModCommandEvent {
            source: &source,
            command: &inv,
            cancelled: false,
        };
        assert_eq!(mod_impl.run_mod_command(&mut host, &mut ev), runtime::Flow::Cancel);
        assert!(host.commands.feedback.iter().any(|t| t.plain().contains("default_completed_icon_color = #DBA213")));

        // set ui_scaling 75
        let inv = make_invocation(
            vec!["betteradvancements", "set"],
            vec![
                command::CommandArgument::new("key".into(), command::CommandArgumentValue::String("ui_scaling".into())),
                command::CommandArgument::new("value".into(), command::CommandArgumentValue::String("75".into())),
            ],
        );
        let mut ev = RunModCommandEvent {
            source: &source,
            command: &inv,
            cancelled: false,
        };
        assert_eq!(mod_impl.run_mod_command(&mut host, &mut ev), runtime::Flow::Cancel);
        assert_eq!(mod_impl.state.lock().unwrap().config.ui_scaling, 75);
        assert!(host.commands.feedback.iter().any(|t| t.plain().contains("Set ui_scaling = 75")));

        // cycle lines -> Direct
        let inv = make_invocation(
            vec!["betteradvancements", "cycle"],
            vec![command::CommandArgument::new(
                "mode".into(),
                command::CommandArgumentValue::String("lines".into()),
            )],
        );
        let mut ev = RunModCommandEvent {
            source: &source,
            command: &inv,
            cancelled: false,
        };
        assert_eq!(mod_impl.run_mod_command(&mut host, &mut ev), runtime::Flow::Cancel);
        assert_eq!(
            mod_impl.state.lock().unwrap().config.line_mode(),
            rules::LineMode::Direct
        );

        // progress
        let inv = make_invocation(vec!["ba", "progress"], vec![]);
        let mut ev = RunModCommandEvent {
            source: &source,
            command: &inv,
            cancelled: false,
        };
        assert_eq!(mod_impl.run_mod_command(&mut host, &mut ev), runtime::Flow::Cancel);

        // non-matching command continues
        let inv = make_invocation(vec!["other"], vec![]);
        let mut ev = RunModCommandEvent {
            source: &source,
            command: &inv,
            cancelled: false,
        };
        assert_eq!(mod_impl.run_mod_command(&mut host, &mut ev), runtime::Flow::Continue);
    }

    #[test]
    fn screen_widgets_inventory_button_respects_config() {
        let mut cfg = BetterAdvancementsConfig::default();
        let ui = UiState::default();
        let view = make_screen_view("inventory", [100.0, 50.0, 176.0, 166.0], [0.0, 0.0]);

        let mut widgets = Vec::new();
        game::populate_screen_widgets(&view, false, &cfg, &ui, &mut widgets);
        assert!(widgets.is_empty(), "inventory button should be hidden by default");

        cfg.add_to_inventory = true;
        game::populate_screen_widgets(&view, false, &cfg, &ui, &mut widgets);
        assert_eq!(widgets.len(), 1);
        assert_eq!(widgets[0].id, game::widgets::INV_OPEN_BA);
        assert_eq!(widgets[0].rect, [276.0, 50.0, 28.0, 32.0]);
    }

    #[test]
    fn or_requirement_advancement_uses_progress_done_flag() {
        let mut host = FakeHost::new();
        let mod_impl = Betteradvancements::default();

        // OR-requirement advancement (e.g. mine_stone): 1 obtained, 2 unobtained, yet done == true.
        let progress = AdvancementProgress::new(
            vec![
                CriterionProgress::new("cobblestone".into(), Some("2026-12-28 10:00:00 +0000".into())),
                CriterionProgress::new("cobbled_deepslate".into(), None),
                CriterionProgress::new("blackstone".into(), None),
            ],
            vec![vec!["cobblestone".into(), "cobbled_deepslate".into(), "blackstone".into()]],
            1,
            true,
        );
        let mut p_ev = PlayerAdvancementProgressEvent {
            player: 1,
            player_entity_id: 1,
            name: "Tester",
            advancement: "minecraft:story/mine_stone",
            criterion: "cobblestone",
            progress_type: ProgressType::Grant,
            progress: &progress,
        };
        mod_impl.player_advancement_progress(&mut host, &mut p_ev);

        let st = mod_impl.state.lock().unwrap();
        assert_eq!(st.progress.completed_count(), 1);
        assert_eq!(st.progress.in_progress_count(), 0);
        let entry = st.progress.entries.get("minecraft:story/mine_stone").unwrap();
        assert!(entry.done);
        assert_eq!(entry.obtained_criteria, vec!["cobblestone".to_string()]);
        assert_eq!(entry.unobtained_criteria.len(), 2);
    }

    #[test]
    fn mod_screen_tab_scroll_history_and_pagination_widgets() {
        let mut ui = UiState::default();
        ui.cached_tabs = vec!["minecraft".into(), "allthemods".into(), "create".into()];
        ui.scroll_x = -42.0;
        ui.scroll_y = -18.0;
        ui.switch_tab(1);
        assert_eq!(ui.selected_tab, 1);
        assert_eq!((ui.scroll_x, ui.scroll_y), (0.0, 0.0));

        ui.scroll_x = -12.0;
        ui.scroll_y = -6.0;
        ui.switch_tab(0);
        assert_eq!((ui.scroll_x, ui.scroll_y), (-42.0, -18.0));

        ui.switch_tab(1);
        assert_eq!((ui.scroll_x, ui.scroll_y), (-12.0, -6.0));

        // Reset clears active tab scroll and zoom only.
        ui.zoom = 1.6;
        ui.reset_active_view();
        assert_eq!((ui.zoom, ui.scroll_x, ui.scroll_y), (1.0, 0.0, 0.0));
        ui.switch_tab(0);
        assert_eq!((ui.scroll_x, ui.scroll_y), (-42.0, -18.0));

        // Pagination widgets appear only when max_pages > 0.
        let cfg = BetterAdvancementsConfig::default();
        let view = make_screen_view("mod", [30.0, 40.0, 400.0, 200.0], [0.0, 0.0]);
        let mut w_single = Vec::new();
        game::populate_screen_widgets(&view, true, &cfg, &ui, &mut w_single);
        assert!(!w_single.iter().any(|w| w.id == game::widgets::MOD_PAGE_NEXT));

        ui.max_pages = 2;
        ui.tab_page = 0;
        let mut w_multi = Vec::new();
        game::populate_screen_widgets(&view, true, &cfg, &ui, &mut w_multi);
        assert!(w_multi.iter().any(|w| w.id == game::widgets::MOD_PAGE_PREV));
        assert!(w_multi.iter().any(|w| w.id == game::widgets::MOD_PAGE_NEXT));

        let mut cfg_mut = cfg;
        assert_eq!(game::handle_widget_click(game::widgets::MOD_PAGE_NEXT, &mut cfg_mut, &mut ui), (Some(true), None));
        assert_eq!(ui.tab_page, 1);
        game::handle_widget_click(game::widgets::MOD_PAGE_NEXT, &mut cfg_mut, &mut ui);
        assert_eq!(ui.tab_page, 2);
        game::handle_widget_click(game::widgets::MOD_PAGE_NEXT, &mut cfg_mut, &mut ui);
        assert_eq!(ui.tab_page, 2);
        game::handle_widget_click(game::widgets::MOD_PAGE_PREV, &mut cfg_mut, &mut ui);
        assert_eq!(ui.tab_page, 1);
    }

    #[test]
    fn command_reset_and_recipe_progress_reporting() {
        let mut host = FakeHost::new();
        let mod_impl = Betteradvancements::default();
        mod_impl.state.lock().unwrap().progress.record_done("minecraft:recipes/misc/stick");
        let source = command::CommandSource::Console {
            permission: PermissionLevel::Owners,
        };

        // progress hides recipes but reports hidden count clearly
        let inv = make_invocation(vec!["betteradvancements", "progress"], vec![]);
        let mut ev = RunModCommandEvent { source: &source, command: &inv, cancelled: false };
        assert_eq!(mod_impl.run_mod_command(&mut host, &mut ev), runtime::Flow::Cancel);
        assert!(host.commands.feedback.iter().any(|t| t.plain().contains("recipes_hidden=1")));

        // progress recipes reveals recipe unlocks
        let inv = make_invocation(
            vec!["betteradvancements", "progress"],
            vec![command::CommandArgument::new("filter".into(), command::CommandArgumentValue::String("recipes".into()))],
        );
        let mut ev = RunModCommandEvent { source: &source, command: &inv, cancelled: false };
        assert_eq!(mod_impl.run_mod_command(&mut host, &mut ev), runtime::Flow::Cancel);
        assert!(host.commands.feedback.iter().any(|t| t.plain().contains("minecraft:recipes/misc/stick")));

        // set + reset restores defaults
        let inv = make_invocation(
            vec!["ba", "set"],
            vec![
                command::CommandArgument::new("key".into(), command::CommandArgumentValue::String("ui_scaling".into())),
                command::CommandArgument::new("value".into(), command::CommandArgumentValue::String("60".into())),
            ],
        );
        let mut ev = RunModCommandEvent { source: &source, command: &inv, cancelled: false };
        mod_impl.run_mod_command(&mut host, &mut ev);
        assert_eq!(mod_impl.state.lock().unwrap().config.ui_scaling, 60);

        let inv = make_invocation(vec!["ba", "reset"], vec![]);
        let mut ev = RunModCommandEvent { source: &source, command: &inv, cancelled: false };
        assert_eq!(mod_impl.run_mod_command(&mut host, &mut ev), runtime::Flow::Cancel);
        assert_eq!(mod_impl.state.lock().unwrap().config.ui_scaling, 100);
        assert!(host.commands.feedback.iter().any(|t| t.plain().contains("Reset all 16 options")));
    }

    #[test]
    fn screen_input_scroll_drag_keys_tab_click_and_shift() {
        let mod_impl = Betteradvancements::default();
        let host = FakeHost::new();
        let adv_view = make_screen_view("advancements", [50.0, 40.0, 252.0, 140.0], [60.0, 60.0]);

        // Shift key tracking through full Hooks::screen_key_*_pre on FakeHost
        let mut kp = ScreenKeyPressedPreEvent {
            screen: &adv_view,
            key: "key.keyboard.left.shift",
            modifiers: 0x1,
            repeat: false,
            cancelled: false,
        };
        mod_impl.screen_key_pressed_pre(&host, &mut kp);
        assert!(mod_impl.state.lock().unwrap().ui.shift_down);

        let mut kr = ScreenKeyReleasedPreEvent {
            screen: &adv_view,
            key: "key.keyboard.left.shift",
            modifiers: 0,
            cancelled: false,
        };
        mod_impl.screen_key_released_pre(&host, &mut kr);
        assert!(!mod_impl.state.lock().unwrap().ui.shift_down);

        // Vanilla advancements screen Ctrl-scroll zoom through Hooks on FakeHost
        let mut adv_zoom = ScreenMouseScrolledPreEvent {
            screen: &adv_view,
            scroll: [0.0, 1.0],
            modifiers: 0x2,
            cancelled: false,
        };
        assert_eq!(mod_impl.screen_mouse_scrolled_pre(&host, &mut adv_zoom), runtime::Flow::Continue);
        assert_eq!(mod_impl.state.lock().unwrap().ui.zoom, 1.2);

        // Own mod screen input handlers (FakeHost has no client mod_screen backend)
        let mut ui = UiState::default();
        assert_eq!(game::handle_screen_scroll("mod", true, [0.0, 1.0], 0x2, &mut ui), runtime::Flow::Cancel);
        assert_eq!(ui.zoom, 1.2);
        assert_eq!(game::handle_screen_scroll("mod", true, [2.0, -1.0], 0, &mut ui), runtime::Flow::Cancel);
        assert_eq!((ui.scroll_x, ui.scroll_y), (32.0, -16.0));
        assert_eq!(game::handle_screen_drag("mod", true, 0, [-10.0, 5.0], &mut ui), runtime::Flow::Cancel);
        assert_eq!((ui.scroll_x, ui.scroll_y), (22.0, -11.0));
        assert_eq!(game::handle_screen_key_pressed("mod", true, "key.keyboard.equal", 0, &mut ui), (runtime::Flow::Cancel, None));
        assert_eq!(ui.zoom, 1.4);
        assert_eq!(game::handle_screen_key_pressed("mod", true, "key.keyboard.minus", 0, &mut ui), (runtime::Flow::Cancel, None));
        assert_eq!(ui.zoom, 1.2);

        ui.max_pages = 1;
        assert_eq!(game::handle_screen_key_pressed("mod", true, "key.keyboard.page.down", 0, &mut ui), (runtime::Flow::Cancel, None));
        assert_eq!(ui.tab_page, 1);
        assert_eq!(game::handle_screen_key_pressed("mod", true, "key.keyboard.page.up", 0, &mut ui), (runtime::Flow::Cancel, None));
        assert_eq!(ui.tab_page, 0);

        ui.cached_tabs = vec!["minecraft".into(), "allthemods".into()];
        let cfg = BetterAdvancementsConfig::default();
        let layout = rules::ScreenLayout::compute(580, 290, cfg.ui_scaling, ui.zoom);
        // Click tab 1 (Above slot 1)
        let tab1_x = (layout.window_x + rules::TabType::Above.get_x(1, layout.window_w, layout.window_h) + 10) as f32;
        let tab1_y = (layout.window_y + rules::TabType::Above.get_y(1, layout.window_w, layout.window_h) + 10) as f32;
        assert_eq!(game::handle_mod_tab_click([0.0, 0.0, 580.0, 290.0], [tab1_x, tab1_y], &cfg, &mut ui), runtime::Flow::Cancel);
        assert_eq!(ui.selected_tab, 1);
        assert_eq!(ui.scroll_history.get("minecraft"), Some(&(22.0, -11.0)));

        // Escape stores active tab scroll and requests CloseModScreen
        ui.scroll_x = -8.0;
        ui.scroll_y = -4.0;
        assert_eq!(
            game::handle_screen_key_pressed("mod", true, "key.keyboard.escape", 0, &mut ui),
            (runtime::Flow::Cancel, Some(PendingClientAction::CloseModScreen))
        );
        assert_eq!(ui.scroll_history.get("allthemods"), Some(&(-8.0, -4.0)));
    }

    #[test]
    fn screen_widgets_and_clicks_on_advancements_screen() {
        let mod_impl = Betteradvancements::default();
        let host = FakeHost::new();
        let view = make_screen_view("advancements", [50.0, 40.0, 252.0, 140.0], [60.0, 60.0]);

        let mut widgets = Vec::new();
        let mut ev = ScreenWidgetsEvent {
            screen: &view,
            widgets: &mut widgets,
        };
        mod_impl.screen_widgets(&host, &mut ev);
        assert_eq!(widgets.len(), 5);

        let mut click = ScreenWidgetClickEvent {
            screen: &view,
            owner: rules::MOD_ID,
            id: game::widgets::ADV_CYCLE_CRITERIA,
        };
        assert_eq!(mod_impl.screen_widget_click(&host, &mut click), Some(true));
        assert_eq!(
            mod_impl.state.lock().unwrap().config.detail_level,
            rules::CriteriaDetail::Spoiler
        );

        let mut open_click = ScreenWidgetClickEvent {
            screen: &view,
            owner: rules::MOD_ID,
            id: game::widgets::ADV_OPEN_VIEW,
        };
        assert_eq!(mod_impl.screen_widget_click(&host, &mut open_click), Some(true));
        assert_eq!(
            mod_impl.state.lock().unwrap().pending_action,
            Some(PendingClientAction::OpenModScreen)
        );
    }

    #[test]
    fn widget_click_ignores_other_owners() {
        let mod_impl = Betteradvancements::default();
        let host = FakeHost::new();
        let view = make_screen_view("advancements", [0.0, 0.0, 252.0, 140.0], [0.0, 0.0]);
        let mut click = ScreenWidgetClickEvent {
            screen: &view,
            owner: "other_mod",
            id: game::widgets::ADV_CYCLE_CRITERIA,
        };
        assert_eq!(mod_impl.screen_widget_click(&host, &mut click), None);
    }
}
