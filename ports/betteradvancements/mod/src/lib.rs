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

impl Betteradvancements {
    fn is_shift_key(key: &str) -> bool {
        matches!(key, "key.keyboard.left.shift" | "key.keyboard.right.shift" | "left_shift" | "right_shift" | "shift")
    }
}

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
        let done = !event.progress.criteria.is_empty() && unobtained.is_empty();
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
            game::populate_screen_widgets(event.screen, is_own, &st.config, event.widgets);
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
        let ctrl_held = (event.modifiers & 0x2) != 0;
        let dy = event.scroll[1];
        if event.screen.id == "mod" && is_own {
            if ctrl_held {
                let step = if dy > 0.0 { 1 } else if dy < 0.0 { -1 } else { 0 };
                st.ui.zoom = rules::step_zoom(st.ui.zoom, step);
            } else {
                st.ui.scroll_x += event.scroll[0] * rules::SCROLL_WHEEL_STEP;
                st.ui.scroll_y += dy * rules::SCROLL_WHEEL_STEP;
            }
            return runtime::Flow::Cancel;
        }
        if event.screen.id == "advancements" && ctrl_held {
            let step = if dy > 0.0 { 1 } else if dy < 0.0 { -1 } else { 0 };
            st.ui.zoom = rules::step_zoom(st.ui.zoom, step);
        }
        runtime::Flow::Continue
    }

    fn screen_mouse_dragged_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseDraggedPreEvent<'_>,
    ) -> runtime::Flow {
        if event.screen.id == "mod" && host.mod_screen() == Some(rules::MOD_ID) && event.button == 0 {
            if let Ok(mut st) = self.state.lock() {
                st.ui.scroll_x += event.delta[0] as f64;
                st.ui.scroll_y += event.delta[1] as f64;
                return runtime::Flow::Cancel;
            }
        }
        runtime::Flow::Continue
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> runtime::Flow {
        if event.screen.id == "mod" && host.mod_screen() == Some(rules::MOD_ID) && event.button == 0 {
            let [mx, my] = event.screen.mouse;
            let [sw, sh] = [
                event.screen.rect[2].max(320.0) as i32,
                event.screen.rect[3].max(240.0) as i32,
            ];
            if let Ok(mut st) = self.state.lock() {
                let layout = rules::ScreenLayout::compute(sw, sh, st.config.ui_scaling, st.ui.zoom);
                for (idx, _ns) in st.ui.cached_tabs.iter().enumerate() {
                    let (tab_type, slot) = rules::TabType::tab_type_for_index(
                        layout.window_w,
                        layout.window_h,
                        idx as i32,
                        st.config.only_use_above_tabs,
                    );
                    if tab_type.is_mouse_over(
                        layout.window_x,
                        layout.window_y,
                        slot,
                        layout.window_w,
                        layout.window_h,
                        mx as f64,
                        my as f64,
                    ) {
                        st.ui.selected_tab = idx;
                        st.ui.scroll_x = 0.0;
                        st.ui.scroll_y = 0.0;
                        return runtime::Flow::Cancel;
                    }
                }
            }
        }
        runtime::Flow::Continue
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> runtime::Flow {
        if let Ok(mut st) = self.state.lock() {
            if Self::is_shift_key(event.key) || (event.modifiers & 0x1) != 0 {
                st.ui.shift_down = true;
            }
            if event.screen.id == "mod" && host.mod_screen() == Some(rules::MOD_ID) {
                match event.key {
                    "key.keyboard.escape" | "escape" => {
                        st.pending_action = Some(PendingClientAction::CloseModScreen);
                        return runtime::Flow::Cancel;
                    }
                    "key.keyboard.equal" | "equal" => {
                        st.ui.zoom = rules::step_zoom(st.ui.zoom, 1);
                        return runtime::Flow::Cancel;
                    }
                    "key.keyboard.minus" | "minus" => {
                        st.ui.zoom = rules::step_zoom(st.ui.zoom, -1);
                        return runtime::Flow::Cancel;
                    }
                    _ => {}
                }
            }
        }
        runtime::Flow::Continue
    }

    fn screen_key_released_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenKeyReleasedPreEvent<'_>,
    ) -> runtime::Flow {
        if Self::is_shift_key(event.key) {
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
        let view = make_screen_view("inventory", [100.0, 50.0, 176.0, 166.0], [0.0, 0.0]);

        let mut widgets = Vec::new();
        game::populate_screen_widgets(&view, false, &cfg, &mut widgets);
        assert!(widgets.is_empty(), "inventory button should be hidden by default");

        cfg.add_to_inventory = true;
        game::populate_screen_widgets(&view, false, &cfg, &mut widgets);
        assert_eq!(widgets.len(), 1);
        assert_eq!(widgets[0].id, game::widgets::INV_OPEN_BA);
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
