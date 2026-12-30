//! Horizon port of Colorful Hearts (`colorfulhearts`, MIT, Terrails).
//!
//! Replaces multiple vanilla heart rows with a single compact row using colored hearts
//! (plus compact absorption hearts), honoring upstream default palettes, Overlay+Screen
//! pre-baked sprites, runtime-tinted custom hex colors, Options -> Mods settings,
//! `config/colorfulhearts.toml` hot-reload, and `/colorfulhearts` commands.
//!
//! Pure rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here.

pub mod rules;
mod game;

use std::sync::Mutex;

use mod_api::client::hud_layout::GuiDraw;
use mod_api::*;

use rules::{
    CONFIG_FILE, ColorfulConfig, CommandAction, DEFAULT_ABSORPTION_COLORS, DEFAULT_HEALTH_COLORS,
    HealthHudState, HeartEffect, MOD_ID,
};

const SERVER_COMMANDS: &[&str] = &[
    "colorfulhearts",
    "colorfulhearts status",
    "colorfulhearts toggle",
    "colorfulhearts reset",
    "colorfulhearts vanilla <section:word> <enabled:boolean>",
    "colorfulhearts color <section:word> <effect:word> <slot:integer> <hex:text>",
    "colorfulhearts preview <hp:integer> <max_hp:integer> <absorption:integer>",
];

const CLIENT_COMMANDS: &[&str] = &[
    "ch",
    "ch status",
    "ch toggle",
    "ch reset",
    "ch vanilla <section:word> <enabled:boolean>",
    "ch color <section:word> <effect:word> <slot:integer> <hex:text>",
    "ch preview <hp:integer> <max_hp:integer> <absorption:integer>",
];

/// Stateful native Horizon mod instance for Colorful Hearts.
#[derive(Default)]
pub struct Colorfulhearts {
    config: Mutex<ColorfulConfig>,
    hud_state: Mutex<HealthHudState>,
}

impl Colorfulhearts {
    fn lock_config(&self) -> std::sync::MutexGuard<'_, ColorfulConfig> {
        self.config.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn lock_hud(&self) -> std::sync::MutexGuard<'_, HealthHudState> {
        self.hud_state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn apply_toml(&self, text: &str) {
        let parsed = ColorfulConfig::parse_toml(text);
        *self.lock_config() = parsed;
    }

    fn execute_action(&self, action: CommandAction) -> (String, bool) {
        let mut cfg = self.lock_config();
        match action {
            CommandAction::Status => (cfg.summary(), false),
            CommandAction::Toggle => {
                cfg.enabled = !cfg.enabled;
                (
                    format!("Colorful Hearts enabled = {}", cfg.enabled),
                    true,
                )
            }
            CommandAction::Reset => {
                *cfg = ColorfulConfig::default();
                ("Colorful Hearts config reset to defaults.".to_owned(), true)
            }
            CommandAction::SetVanilla { absorption, enabled } => {
                if absorption {
                    cfg.absorption_vanilla_hearts = enabled;
                    (
                        format!("Colorful Hearts absorption.vanillaHearts = {enabled}"),
                        true,
                    )
                } else {
                    cfg.health_vanilla_hearts = enabled;
                    (
                        format!("Colorful Hearts health.vanillaHearts = {enabled}"),
                        true,
                    )
                }
            }
            CommandAction::SetColor {
                absorption,
                effect,
                index,
                rgb,
            } => {
                if cfg.set_color(absorption, effect, index, rgb) {
                    let kind = if absorption { "absorption" } else { "health" };
                    (
                        format!(
                            "Set {kind} {} color #{} to {}",
                            effect.as_str(),
                            index + 1,
                            rules::format_hex_color(rgb)
                        ),
                        true,
                    )
                } else {
                    (
                        format!("Color slot #{} is out of range for that palette.", index + 1),
                        false,
                    )
                }
            }
            CommandAction::Preview {
                health,
                max_health,
                absorption,
            } => (
                rules::format_preview(&cfg, HeartEffect::Normal, health, max_health, absorption),
                false,
            ),
        }
    }

    fn register_all_settings(r: &mut dyn Registrar) {
        let _ = r.register_setting(
            SettingSpec::toggle("enabled", "colorfulhearts.setting.enabled", true)
                .tooltip("colorfulhearts.setting.enabled.tooltip"),
        );
        let _ = r.categorize_setting("enabled", "General");

        let _ = r.register_setting(
            SettingSpec::toggle(
                "health.vanilla_hearts",
                "colorfulhearts.setting.health_vanilla_hearts",
                true,
            )
            .tooltip("colorfulhearts.setting.health_vanilla_hearts.tooltip"),
        );
        let _ = r.categorize_setting("health.vanilla_hearts", "Health Colors");

        for (i, &rgb) in DEFAULT_HEALTH_COLORS.iter().enumerate() {
            let key = format!("health.color_{}", i + 1);
            let _ = r.register_setting(SettingSpec::color(
                key.clone(),
                format!("colorfulhearts.setting.health_color_{}", i + 1),
                rgb,
            ));
            let _ = r.categorize_setting(&key, "Health Colors");
        }

        let _ = r.register_setting(
            SettingSpec::toggle(
                "absorption.vanilla_hearts",
                "colorfulhearts.setting.absorption_vanilla_hearts",
                true,
            )
            .tooltip("colorfulhearts.setting.absorption_vanilla_hearts.tooltip"),
        );
        let _ = r.categorize_setting("absorption.vanilla_hearts", "Absorption Colors");

        for (i, &rgb) in DEFAULT_ABSORPTION_COLORS.iter().enumerate() {
            let key = format!("absorption.color_{}", i + 1);
            let _ = r.register_setting(SettingSpec::color(
                key.clone(),
                format!("colorfulhearts.setting.absorption_color_{}", i + 1),
                rgb,
            ));
            let _ = r.categorize_setting(&key, "Absorption Colors");
        }
    }

    fn apply_setting_change(&self, host: &dyn ClientHost, key: &str) -> bool {
        let mut cfg = self.lock_config();
        let changed = match key {
            "enabled" => {
                if let Some(v) = host.setting_bool(key) {
                    cfg.enabled = v;
                    true
                } else {
                    false
                }
            }
            "health.vanilla_hearts" => {
                if let Some(v) = host.setting_bool(key) {
                    cfg.health_vanilla_hearts = v;
                    true
                } else {
                    false
                }
            }
            "absorption.vanilla_hearts" => {
                if let Some(v) = host.setting_bool(key) {
                    cfg.absorption_vanilla_hearts = v;
                    true
                } else {
                    false
                }
            }
            _ => {
                if let Some(rest) = key.strip_prefix("health.color_") {
                    if let (Ok(slot), Some(rgb)) = (rest.parse::<usize>(), host.setting_color(key)) {
                        slot >= 1 && cfg.set_color(false, HeartEffect::Normal, slot - 1, rgb)
                    } else {
                        false
                    }
                } else if let Some(rest) = key.strip_prefix("absorption.color_") {
                    if let (Ok(slot), Some(rgb)) = (rest.parse::<usize>(), host.setting_color(key)) {
                        slot >= 1 && cfg.set_color(true, HeartEffect::Normal, slot - 1, rgb)
                    } else {
                        false
                    }
                } else {
                    false
                }
            }
        };
        if changed && game::can_write_config() {
            let _ = game::save_config(host.config_files(), &cfg);
        }
        changed
    }
}

#[mod_api::horizon_mod]
impl Hooks for Colorfulhearts {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        Self::register_all_settings(r);
    }

    fn register_configs(&self, _host: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        let default_toml = ColorfulConfig::default().to_toml();
        event
            .configs
            .push(Config::new(MOD_ID, ConfigKind::Client, &default_toml).file(CONFIG_FILE));
    }

    fn config_loading(&self, _host: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        if event.config.mod_id == MOD_ID && event.config.file == CONFIG_FILE {
            self.apply_toml(&event.config.text);
        }
    }

    fn config_reloading(&self, _host: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        if event.config.mod_id == MOD_ID && event.config.file == CONFIG_FILE {
            self.apply_toml(&event.config.text);
        }
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, event: &mut SettingChangedEvent<'_>) {
        if event.mod_id == MOD_ID {
            self.apply_setting_change(host, event.key);
        }
    }

    fn health_hud(
        &self,
        host: &mut dyn ClientHost,
        event: &mut HealthHudEvent<'_>,
    ) -> Option<Vec<GuiDraw>> {
        let cfg = self.lock_config().clone();
        if !cfg.enabled {
            return None;
        }
        let snapshot = game::snapshot_from_inputs(event.inputs);
        let (elements, bubble_pop) = {
            let mut hud = self.lock_hud();
            let elements = hud.layout(&cfg, &snapshot, event.wi, event.hi);
            (elements, hud.bubble_pop_sound.take())
        };
        if let Some((volume, pitch)) = bubble_pop {
            game::play_bubble_pop(host, volume, pitch);
        }
        let draws: Vec<GuiDraw> = elements
            .into_iter()
            .filter_map(game::element_to_gui_draw)
            .collect();
        Some(draws)
    }

    fn register_client_commands(
        &self,
        _host: &mut dyn ClientHost,
        event: &mut RegisterClientCommandsEvent<'_>,
    ) {
        for usage in CLIENT_COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn command(&self, host: &mut dyn ClientHost, event: &mut CommandEvent<'_>) -> Flow {
        let Some(parsed) = rules::parse_command_line(event.command) else {
            return Flow::Continue;
        };
        let (msg, dirty) = match parsed {
            Ok(action) => self.execute_action(action),
            Err(err) => (err, false),
        };
        if dirty && game::can_write_config() {
            let cfg = self.lock_config().clone();
            let _ = game::save_config(host.config_files(), &cfg);
        }
        game::chat_feedback(host, msg);
        Flow::Cancel
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        for usage in SERVER_COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let lits: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        let action = match lits.as_slice() {
            ["colorfulhearts"] | ["colorfulhearts", "status"] => CommandAction::Status,
            ["colorfulhearts", "toggle"] => CommandAction::Toggle,
            ["colorfulhearts", "reset"] => CommandAction::Reset,
            ["colorfulhearts", "vanilla"] => {
                let section = game::arg_str(event.command, "section").unwrap_or("");
                let enabled = game::arg_bool(event.command, "enabled").unwrap_or(true);
                let absorption = match section.to_ascii_lowercase().as_str() {
                    "health" => false,
                    "absorption" | "absorb" => true,
                    _ => {
                        let _ = host.commands().feedback(Text::literal(
                            "Section must be 'health' or 'absorption'.",
                        ));
                        return Flow::Cancel;
                    }
                };
                CommandAction::SetVanilla {
                    absorption,
                    enabled,
                }
            }
            ["colorfulhearts", "color"] => {
                let section = game::arg_str(event.command, "section").unwrap_or("");
                let absorption = match section.to_ascii_lowercase().as_str() {
                    "health" => false,
                    "absorption" | "absorb" => true,
                    _ => {
                        let _ = host.commands().feedback(Text::literal(
                            "Section must be 'health' or 'absorption'.",
                        ));
                        return Flow::Cancel;
                    }
                };
                let effect_s = game::arg_str(event.command, "effect").unwrap_or("");
                let Some(effect) = HeartEffect::parse(effect_s) else {
                    let _ = host.commands().feedback(Text::literal(
                        "Invalid effect (normal|poisoned|withered|frozen).",
                    ));
                    return Flow::Cancel;
                };
                let slot_1 = game::arg_int(event.command, "slot").unwrap_or(0);
                if slot_1 <= 0 {
                    let _ = host
                        .commands()
                        .feedback(Text::literal("Slot index is 1-based (minimum 1)."));
                    return Flow::Cancel;
                }
                let hex = game::arg_str(event.command, "hex").unwrap_or("");
                let Some(rgb) = rules::parse_hex_color(hex) else {
                    let _ = host
                        .commands()
                        .feedback(Text::literal("Invalid hex color (expected #RRGGBB)."));
                    return Flow::Cancel;
                };
                CommandAction::SetColor {
                    absorption,
                    effect,
                    index: (slot_1 - 1) as usize,
                    rgb,
                }
            }
            ["colorfulhearts", "preview"] => CommandAction::Preview {
                health: game::arg_int(event.command, "hp").unwrap_or(45),
                max_health: game::arg_int(event.command, "max_hp").unwrap_or(60),
                absorption: game::arg_int(event.command, "absorption").unwrap_or(12),
            },
            _ => return Flow::Continue,
        };
        let (msg, _dirty) = self.execute_action(action);
        let _ = host.commands().feedback(Text::literal(msg));
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::client::hud_layout::{HealthInputs, HeartKind};
    use mod_api::testing::{self, FakeHost};

    fn sample_inputs(health: f32, max_health: f32, absorption: f32) -> HealthInputs {
        HealthInputs {
            tick: 100,
            millis: 2000,
            health,
            max_health,
            absorption,
            armor: 12,
            food: 18,
            saturation: 4.0,
            kind: HeartKind::Normal,
            regeneration: false,
            hunger: false,
            hardcore: false,
            damage_cooldown: false,
            air: 300,
            max_air: 300,
            under_water: false,
            vehicle_hearts: 0,
        }
    }

    #[test]
    fn registers_cleanly_and_exposes_settings_on_fake_host() {
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Colorfulhearts::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(MOD_ID));
            assert_eq!(SERVER_COMMANDS.len(), 7);
            assert_eq!(CLIENT_COMMANDS.len(), 7);
            assert!(
                SERVER_COMMANDS.iter().all(|c| c.starts_with("colorfulhearts")),
                "server commands must use colorfulhearts prefix"
            );
            assert!(
                CLIENT_COMMANDS
                    .iter()
                    .all(|c| *c == "ch" || c.starts_with("ch ")),
                "client commands must use ch alias to avoid server root collision"
            );
        });
    }

    #[test]
    fn health_hud_replaces_multi_row_hearts_with_single_row() {
        let m = Colorfulhearts::default();
        let mut host = FakeHost::new();
        let inputs = sample_inputs(85.0, 100.0, 0.0);
        let mut event = HealthHudEvent {
            inputs: &inputs,
            wi: 427,
            hi: 240,
        };
        let draws = m
            .health_hud(&mut host, &mut event)
            .expect("should return replacement draws when enabled");

        // All heart draws must share y = hi - 39 (201) even at 100 max HP!
        let heart_ys: Vec<i32> = draws
            .iter()
            .filter_map(|d| match d {
                GuiDraw::Sprite { sprite, y, .. }
                    if sprite.starts_with("hud/heart/")
                        || sprite.starts_with("colorfulhearts:heart/") =>
                {
                    Some(*y)
                }
                _ => None,
            })
            .collect();
        assert!(!heart_ys.is_empty());
        assert!(heart_ys.iter().all(|&y| y == 201), "got ys: {heart_ys:?}");
    }

    #[test]
    fn health_hud_uses_tinted_texture_for_custom_hex_color() {
        let m = Colorfulhearts::default();
        m.apply_toml("[health]\nvanillaHearts = false\ncolors = [\"#112233\"]\n");
        let mut host = FakeHost::new();
        let inputs = sample_inputs(20.0, 20.0, 0.0);
        let mut event = HealthHudEvent {
            inputs: &inputs,
            wi: 427,
            hi: 240,
        };
        let draws = m.health_hud(&mut host, &mut event).expect("draws");
        let custom_count = draws
            .iter()
            .filter(|d| matches!(d, GuiDraw::Texture { color: 0xFF11_2233, .. }))
            .count();
        assert_eq!(custom_count, 10);
    }

    #[test]
    fn health_hud_returns_none_when_disabled() {
        let m = Colorfulhearts::default();
        m.apply_toml("enabled = false\n");
        let mut host = FakeHost::new();
        let inputs = sample_inputs(20.0, 20.0, 0.0);
        let mut event = HealthHudEvent {
            inputs: &inputs,
            wi: 427,
            hi: 240,
        };
        assert!(m.health_hud(&mut host, &mut event).is_none());
    }

    #[test]
    fn commands_register_and_execute_on_fake_host() {
        let m = Colorfulhearts::default();
        let mut host = FakeHost::new();
        let mut cmds = Vec::new();
        let mut reg_ev = RegisterCommandsEvent {
            commands: &mut cmds,
        };
        m.register_commands(&mut host, &mut reg_ev);
        assert_eq!(cmds.len(), SERVER_COMMANDS.len());

        let (msg, dirty) = m.execute_action(CommandAction::Status);
        assert!(!dirty);
        assert!(msg.contains("enabled=true"));

        let (msg, dirty) = m.execute_action(CommandAction::Toggle);
        assert!(dirty);
        assert!(msg.contains("enabled = false"));

        let (msg, dirty) = m.execute_action(CommandAction::Preview {
            health: 45,
            max_health: 60,
            absorption: 0,
        });
        assert!(!dirty);
        assert!(msg.contains("rows=1"));
        assert!(msg.contains("over20=5"));

        let (msg, dirty) = m.execute_action(CommandAction::Reset);
        assert!(dirty);
        assert!(msg.contains("reset"));
        assert!(m.lock_config().enabled);
    }

    #[test]
    fn register_configs_emits_colorfulhearts_toml() {
        let m = Colorfulhearts::default();
        let mut host = FakeHost::new();
        let mut configs = Vec::new();
        let mut event = RegisterConfigsEvent {
            configs: &mut configs,
        };
        m.register_configs(HostSide::Server(&mut host), &mut event);
        assert_eq!(configs.len(), 1);
        assert_eq!(configs[0].mod_id, MOD_ID);
        assert_eq!(configs[0].file, CONFIG_FILE);
        assert!(configs[0].default.contains("#F06E14"));
    }

    #[test]
    fn client_command_handles_colorfulhearts_and_ignores_others() {
        let m = Colorfulhearts::default();
        let mut host = FakeHost::new();

        let mut other = CommandEvent {
            command: "say hello",
            cancelled: false,
        };
        assert_eq!(m.command(&mut host, &mut other), Flow::Continue);

        let mut ours = CommandEvent {
            command: "colorfulhearts vanilla health false",
            cancelled: false,
        };
        assert_eq!(m.command(&mut host, &mut ours), Flow::Cancel);
        assert!(!m.lock_config().health_vanilla_hearts);

        let mut alias = CommandEvent {
            command: "ch color health normal 1 #123456",
            cancelled: false,
        };
        assert_eq!(m.command(&mut host, &mut alias), Flow::Cancel);
        assert_eq!(m.lock_config().health_colors[0], 0x12_3456);
    }

    #[test]
    fn run_mod_command_dispatches_all_server_subcommands() {
        let m = Colorfulhearts::default();
        let mut host = FakeHost::new();
        let src = CommandSource::Console {
            permission: PermissionLevel::Owners,
        };

        let run = |host: &mut FakeHost, lits: &[&str], args: Vec<(&str, CommandArgumentValue)>| {
            let cmd = CommandInvocation::new(
                lits.iter().map(|s| (*s).to_owned()).collect(),
                args.into_iter()
                    .map(|(k, v)| CommandArgument::new(k.to_owned(), v))
                    .collect(),
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            let mut ev = RunModCommandEvent {
                source: &src,
                command: &cmd,
                cancelled: false,
            };
            m.run_mod_command(host, &mut ev)
        };

        assert_eq!(run(&mut host, &["colorfulhearts", "status"], vec![]), Flow::Cancel);

        assert_eq!(
            run(
                &mut host,
                &["colorfulhearts", "vanilla"],
                vec![
                    ("section", CommandArgumentValue::String("health".into())),
                    ("enabled", CommandArgumentValue::Boolean(false)),
                ],
            ),
            Flow::Cancel
        );
        assert!(!m.lock_config().health_vanilla_hearts);

        assert_eq!(
            run(
                &mut host,
                &["colorfulhearts", "color"],
                vec![
                    ("section", CommandArgumentValue::String("health".into())),
                    ("effect", CommandArgumentValue::String("normal".into())),
                    ("slot", CommandArgumentValue::Integer(1)),
                    ("hex", CommandArgumentValue::String("#ABCDEF".into())),
                ],
            ),
            Flow::Cancel
        );
        assert_eq!(m.lock_config().health_colors[0], 0xAB_CDEF);

        // Invalid slot / effect leave config untouched.
        assert_eq!(
            run(
                &mut host,
                &["colorfulhearts", "color"],
                vec![
                    ("section", CommandArgumentValue::String("health".into())),
                    ("effect", CommandArgumentValue::String("normal".into())),
                    ("slot", CommandArgumentValue::Integer(0)),
                    ("hex", CommandArgumentValue::String("#111111".into())),
                ],
            ),
            Flow::Cancel
        );
        assert_eq!(m.lock_config().health_colors[0], 0xAB_CDEF);

        assert_eq!(
            run(
                &mut host,
                &["colorfulhearts", "color"],
                vec![
                    ("section", CommandArgumentValue::String("health".into())),
                    ("effect", CommandArgumentValue::String("bogus".into())),
                    ("slot", CommandArgumentValue::Integer(1)),
                    ("hex", CommandArgumentValue::String("#111111".into())),
                ],
            ),
            Flow::Cancel
        );
        assert_eq!(m.lock_config().health_colors[0], 0xAB_CDEF);

        assert_eq!(
            run(
                &mut host,
                &["colorfulhearts", "preview"],
                vec![
                    ("hp", CommandArgumentValue::Integer(85)),
                    ("max_hp", CommandArgumentValue::Integer(100)),
                    ("absorption", CommandArgumentValue::Integer(16)),
                ],
            ),
            Flow::Cancel
        );

        assert_eq!(run(&mut host, &["colorfulhearts", "toggle"], vec![]), Flow::Cancel);
        assert!(!m.lock_config().enabled);

        assert_eq!(run(&mut host, &["colorfulhearts", "reset"], vec![]), Flow::Cancel);
        assert!(m.lock_config().enabled);
        assert_eq!(m.lock_config().health_colors[0], DEFAULT_HEALTH_COLORS[0]);
    }

    #[test]
    fn health_hud_emits_half_containers_and_blinking_containers() {
        let m = Colorfulhearts::default();
        let mut host = FakeHost::new();
        // Odd max_health (19) and odd absorption (5) -> both emit container_half sprites.
        let inputs = sample_inputs(19.0, 19.0, 5.0);
        let mut ev = HealthHudEvent {
            inputs: &inputs,
            wi: 427,
            hi: 240,
        };
        let draws = m.health_hud(&mut host, &mut ev).expect("draws");
        let half_containers = draws
            .iter()
            .filter(|d| matches!(d, GuiDraw::Sprite { sprite, .. } if sprite == "colorfulhearts:heart/container_half"))
            .count();
        assert_eq!(half_containers, 2, "expected container_half under both odd health and odd absorption");

        // Trigger damage blink -> all containers (including container_half) blink.
        let mut dmg = sample_inputs(15.0, 19.0, 5.0);
        dmg.tick = 101;
        dmg.damage_cooldown = true;
        let mut ev2 = HealthHudEvent {
            inputs: &dmg,
            wi: 427,
            hi: 240,
        };
        let _ = m.health_hud(&mut host, &mut ev2);

        let mut blink_frame = sample_inputs(15.0, 19.0, 5.0);
        blink_frame.tick = 104; // (121 - 104) / 3 % 2 == 1
        let mut ev3 = HealthHudEvent {
            inputs: &blink_frame,
            wi: 427,
            hi: 240,
        };
        let draws3 = m.health_hud(&mut host, &mut ev3).expect("draws");
        let blinking_half = draws3
            .iter()
            .filter(|d| matches!(
                d,
                GuiDraw::Sprite { sprite, .. } if sprite == "colorfulhearts:heart/container_half_blinking"
            ))
            .count();
        assert_eq!(blinking_half, 2, "expected blinking container_half under both odd health and odd absorption");
    }

    #[test]
    fn client_commands_status_effects_and_bubble_pop_on_fake_host() {
        let m = Colorfulhearts::default();
        let mut host = FakeHost::new();

        let mut client_cmds = Vec::new();
        let mut ev = RegisterClientCommandsEvent {
            commands: &mut client_cmds,
        };
        m.register_client_commands(&mut host, &mut ev);
        assert_eq!(client_cmds.len(), CLIENT_COMMANDS.len());

        // Trigger bubble pop sound path on FakeHost underwater; ensure it's consumed.
        let mut inputs = sample_inputs(20.0, 20.0, 12.0);
        inputs.under_water = true;
        inputs.air = 182;
        inputs.kind = HeartKind::Poisoned;
        let mut hud_ev = HealthHudEvent {
            inputs: &inputs,
            wi: 427,
            hi: 240,
        };
        let draws = m.health_hud(&mut host, &mut hud_ev).expect("draws");
        assert!(draws.iter().any(|d| matches!(
            d,
            GuiDraw::Sprite { sprite, .. } if sprite.starts_with("hud/heart/poisoned_")
        )));
        assert!(draws.iter().any(|d| matches!(
            d,
            GuiDraw::Sprite { sprite, .. } if sprite.starts_with("colorfulhearts:heart/baked/absorbing_poisoned_")
        )));
        assert!(draws.iter().any(|d| matches!(
            d,
            GuiDraw::Sprite { sprite, .. } if sprite == "hud/air_bursting"
        )));
        assert_eq!(m.lock_hud().bubble_pop_sound, None);
        assert_eq!(m.lock_hud().last_bubble_pop_sound, 7);

        // apply_toml disables/enables cleanly.
        m.apply_toml("enabled = false\n[health]\nvanillaHearts = false\n");
        assert!(!m.lock_config().enabled);
        assert!(!m.lock_config().health_vanilla_hearts);
        m.apply_toml("enabled = true\n");
        assert!(m.lock_config().enabled);
    }
}
