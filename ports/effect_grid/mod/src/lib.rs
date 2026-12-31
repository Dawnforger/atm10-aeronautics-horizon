//! Horizon port of Effect Grid (`effectgrid`).
//!
//! Client-side mod that renders active mob effects as a configurable icon grid with a
//! clockwise radial cooldown sweep, plus native config and drag-to-position screens.

pub mod config;
pub mod hud;
pub mod layout;
pub mod screens;

use config::EffectGridConfig;
use mod_api::{
    ClientHost, ClientLevelUnloadEvent, ClientTickPostEvent, Command, CommandEvent, ConfigPath,
    Flow, GuiLayer, GuiLayerDrawEvent, GuiLayerPlacement, GuiLayerPreEvent, Hooks,
    KeyConflictContext, KeyRegistration, RegisterClientCommandsEvent, RegisterGuiLayersEvent,
    Registrar, RegistrationContext, ScreenClosingEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenMouseButtonReleasedPreEvent,
    ScreenMouseDraggedPreEvent, ScreenRenderPostEvent, SettingChangedEvent, SettingSpec, Text,
};
use std::sync::{Mutex, MutexGuard, PoisonError};

pub const MOD_ID: &str = "effectgrid";
pub const LAYER_ID: &str = "effectgrid:effect_grid";
const VANILLA_EFFECTS_LAYER: &str = "minecraft:effects";
const CONFIG_FILE: &str = "effectgrid.json";
const KEY_CONFIG: &str = "config";
const KEY_TOGGLE: &str = "toggle";

static CONFIG: Mutex<Option<EffectGridConfig>> = Mutex::new(None);
static LOADED_FROM_DISK: Mutex<bool> = Mutex::new(false);
static PENDING_CLOSE: Mutex<bool> = Mutex::new(false);
static PENDING_OPEN: Mutex<Option<PendingOpen>> = Mutex::new(None);

#[derive(Clone, Copy)]
enum PendingOpen {
    Config,
    Position,
}

fn config_guard() -> MutexGuard<'static, Option<EffectGridConfig>> {
    CONFIG.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn config_snapshot() -> EffectGridConfig {
    config_guard().get_or_insert_with(EffectGridConfig::default).clone()
}

pub fn set_config(host: &dyn ClientHost, mut cfg: EffectGridConfig) {
    cfg.sanitize();
    save_config(host, &cfg);
    *config_guard() = Some(cfg);
}

pub fn request_close_screen() {
    *PENDING_CLOSE.lock().unwrap_or_else(PoisonError::into_inner) = true;
}

fn request_open_screen(which: PendingOpen) {
    *PENDING_OPEN.lock().unwrap_or_else(PoisonError::into_inner) = Some(which);
}

fn ensure_loaded(host: &dyn ClientHost) {
    let mut loaded = LOADED_FROM_DISK.lock().unwrap_or_else(PoisonError::into_inner);
    if *loaded {
        return;
    }
    *loaded = true;
    drop(loaded);

    let mut cfg = EffectGridConfig::default();
    if let Ok(path) = ConfigPath::new(CONFIG_FILE)
        && let Ok(bytes) = host.config_files().read(&path)
        && let Ok(text) = std::str::from_utf8(&bytes)
    {
        cfg = EffectGridConfig::from_json(text);
    }
    if let Some(enabled) = host.setting_bool("enabled") {
        cfg.enabled = enabled;
    }
    if let Some(hide) = host.setting_bool("hide_vanilla_hud") {
        cfg.hide_vanilla_hud = hide;
    }
    cfg.sanitize();
    *config_guard() = Some(cfg);
}

fn save_config(host: &dyn ClientHost, cfg: &EffectGridConfig) {
    if let Ok(path) = ConfigPath::new(CONFIG_FILE) {
        let _ = host.config_files().write(&path, cfg.to_json().as_bytes());
    }
}

#[derive(Default)]
pub struct EffectGridMod;

#[mod_api::horizon_mod]
impl Hooks for EffectGridMod {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        let _ = r.register_setting(SettingSpec::toggle("enabled", "effectgrid.option.enabled", true));
        let _ = r.register_setting(SettingSpec::toggle(
            "hide_vanilla_hud",
            "effectgrid.option.hideVanillaHud",
            true,
        ));
        r.register_key_mapping(
            KeyRegistration::new(KEY_CONFIG, "key.keyboard.k")
                .label("key.effectgrid.config")
                .category("key.categories.effectgrid")
                .context(KeyConflictContext::InGame),
        );
        r.register_key_mapping(
            KeyRegistration::new(KEY_TOGGLE, "key.keyboard.unknown")
                .label("key.effectgrid.toggle")
                .category("key.categories.effectgrid")
                .context(KeyConflictContext::InGame),
        );
    }

    fn register_gui_layers(&self, _cx: &RegistrationContext, event: &mut RegisterGuiLayersEvent<'_>) {
        event.layers.push(GuiLayer {
            id: LAYER_ID.to_owned(),
            placement: GuiLayerPlacement::Above(VANILLA_EFFECTS_LAYER.to_owned()),
        });
    }

    fn register_client_commands(
        &self,
        _host: &mut dyn ClientHost,
        event: &mut RegisterClientCommandsEvent<'_>,
    ) {
        event.commands.push(Command::new("effectgrid"));
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, event: &mut SettingChangedEvent<'_>) {
        if event.mod_id != MOD_ID {
            return;
        }
        let mut cfg = config_snapshot();
        match event.key {
            "enabled" => {
                if let Some(v) = host.setting_bool("enabled") {
                    cfg.enabled = v;
                }
            }
            "hide_vanilla_hud" => {
                if let Some(v) = host.setting_bool("hide_vanilla_hud") {
                    cfg.hide_vanilla_hud = v;
                }
            }
            _ => return,
        }
        set_config(host, cfg);
    }

    fn command(&self, host: &mut dyn ClientHost, event: &mut CommandEvent<'_>) -> Flow {
        let mut parts = event.command.split_whitespace();
        if parts.next() != Some("effectgrid") {
            return Flow::Continue;
        }
        ensure_loaded(host);
        let sub = parts.next().unwrap_or("status");
        let reply = match sub {
            "status" => {
                let cfg = config_snapshot();
                let active = hud::collect(host, &cfg).len();
                format!(
                    "[EffectGrid] enabled={} hide_vanilla={} anchor={} offset=({}, {}) scale={:.2}x active={active}",
                    cfg.enabled,
                    cfg.hide_vanilla_hud,
                    cfg.anchor.as_str(),
                    cfg.offset_x,
                    cfg.offset_y,
                    cfg.scale
                )
            }
            "toggle" => {
                let mut cfg = config_snapshot();
                cfg.enabled = !cfg.enabled;
                host.set_setting(MOD_ID, "enabled", if cfg.enabled { "true" } else { "false" });
                let state_str = if cfg.enabled { "shown" } else { "hidden" };
                set_config(host, cfg);
                format!("[EffectGrid] Effect Grid {state_str}")
            }
            "config" => {
                request_open_screen(PendingOpen::Config);
                "[EffectGrid] Opening settings screen".to_owned()
            }
            "position" => {
                request_open_screen(PendingOpen::Position);
                "[EffectGrid] Opening position screen".to_owned()
            }
            "reset" => {
                let cfg = EffectGridConfig::default();
                host.set_setting(MOD_ID, "enabled", "true");
                host.set_setting(MOD_ID, "hide_vanilla_hud", "true");
                set_config(host, cfg);
                "[EffectGrid] Config reset to defaults".to_owned()
            }
            "set" => {
                let key = parts.next().unwrap_or("");
                let val = parts.next().unwrap_or("");
                if key.is_empty() || val.is_empty() {
                    "[EffectGrid] Usage: /effectgrid set <key> <value>".to_owned()
                } else {
                    let mut cfg = config_snapshot();
                    match cfg.set_field(key, val) {
                        Ok(()) => {
                            if key.eq_ignore_ascii_case("enabled") {
                                host.set_setting(
                                    MOD_ID,
                                    "enabled",
                                    if cfg.enabled { "true" } else { "false" },
                                );
                            }
                            set_config(host, cfg);
                            format!("[EffectGrid] Set {key} = {val}")
                        }
                        Err(e) => format!("[EffectGrid] Error: {e}"),
                    }
                }
            }
            _ => "[EffectGrid] Subcommands: status | toggle | config | position | reset | set <k> <v>".to_owned(),
        };
        let _ = host.chat_line(Text::literal(reply));
        Flow::Cancel
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        ensure_loaded(host);

        if *PENDING_CLOSE.lock().unwrap_or_else(PoisonError::into_inner) {
            *PENDING_CLOSE.lock().unwrap_or_else(PoisonError::into_inner) = false;
            screens::on_closing();
            host.mod_screen_close(MOD_ID);
        }

        if let Some(which) = PENDING_OPEN
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            match which {
                PendingOpen::Config => screens::open_config(host, MOD_ID),
                PendingOpen::Position => screens::open_position(host, MOD_ID),
            }
        }

        if host.consume_click(MOD_ID, KEY_CONFIG) {
            screens::open_config(host, MOD_ID);
        }
        if host.consume_click(MOD_ID, KEY_TOGGLE) {
            let mut cfg = config_snapshot();
            cfg.enabled = !cfg.enabled;
            let msg = if cfg.enabled {
                "Effect Grid shown"
            } else {
                "Effect Grid hidden"
            };
            host.set_setting(MOD_ID, "enabled", if cfg.enabled { "true" } else { "false" });
            set_config(host, cfg);
            let _ = host.show_action_bar(Text::literal(msg));
        }
    }

    fn client_level_unload(&self, _host: &mut dyn ClientHost, _event: &mut ClientLevelUnloadEvent<'_>) {
        hud::reset_tracking();
    }

    fn gui_layer_pre(&self, host: &dyn ClientHost, event: &mut GuiLayerPreEvent<'_>) -> Flow {
        if event.layer != VANILLA_EFFECTS_LAYER || !host.on(MOD_ID) {
            return Flow::Continue;
        }
        ensure_loaded(host);
        let cfg = config_snapshot();
        if cfg.enabled && cfg.hide_vanilla_hud {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn gui_layer_draw(&self, host: &dyn ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
        if event.layer != LAYER_ID || !host.on(MOD_ID) || screens::is_position_open() {
            return;
        }
        ensure_loaded(host);
        let cfg = config_snapshot();
        if !cfg.enabled {
            return;
        }
        let effects = hud::collect(host, &cfg);
        if !effects.is_empty() {
            let _ = hud::render_grid(event.draw, &effects, &cfg, hud::now_millis());
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if event.screen.id == "mod" && host.mod_screen() == Some(MOD_ID) && screens::is_open() {
            screens::render(host, event.draw, event.screen);
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if event.screen.id == "mod"
            && host.mod_screen() == Some(MOD_ID)
            && screens::mouse_pressed(host, event.screen, event.button)
        {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn screen_mouse_dragged_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseDraggedPreEvent<'_>,
    ) -> Flow {
        if event.screen.id == "mod"
            && host.mod_screen() == Some(MOD_ID)
            && screens::mouse_dragged(host, event.screen)
        {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        if event.screen.id == "mod"
            && host.mod_screen() == Some(MOD_ID)
            && screens::mouse_released()
        {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if event.screen.id == "mod"
            && host.mod_screen() == Some(MOD_ID)
            && screens::key_pressed(host, event.key, event.modifiers)
        {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn screen_closing(&self, _host: &dyn ClientHost, event: &mut ScreenClosingEvent<'_>) {
        if event.screen.id == "mod" {
            screens::on_closing();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layer_id_and_gui_layer_placement() {
        assert_eq!(LAYER_ID, "effectgrid:effect_grid");
        assert_eq!(VANILLA_EFFECTS_LAYER, "minecraft:effects");
        let cfg = EffectGridConfig::default();
        assert!(cfg.enabled && cfg.hide_vanilla_hud);
    }

    #[test]
    fn config_roundtrip_and_commands() {
        let mut cfg = EffectGridConfig::default();
        cfg.set_field("columns", "4").unwrap();
        cfg.set_field("anchor", "BOTTOM_LEFT").unwrap();
        *config_guard() = Some(cfg);
        let snap = config_snapshot();
        assert_eq!(snap.columns, 4);
        assert_eq!(snap.anchor, config::Anchor::BottomLeft);
        // Verify JSON serialization/deserialization without requiring a World phase host.
        let roundtrip = EffectGridConfig::from_json(&snap.to_json());
        assert_eq!(roundtrip.columns, 4);
        assert_eq!(roundtrip.anchor, config::Anchor::BottomLeft);
        // Reset global test state cleanly.
        *config_guard() = Some(EffectGridConfig::default());
        assert!(config_snapshot().enabled);
        assert_eq!(config_snapshot().columns, 6);
    }
}
