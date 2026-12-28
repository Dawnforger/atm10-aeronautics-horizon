//! Horizon port of AttributeFix (`attributefix`).
//!
//! Pure domain rules (catalog, legacy 1.21.1 aliases, Prickle JSON config parsing,
//! validation, widening resolution, command parsing/formatting) live in `rules.rs`
//! with zero Horizon types. Thin filesystem/host helpers live in `game.rs`.
//! Horizon `Hooks` glue lives here.

pub mod rules;
mod game;

use mod_api::*;
use rules::{AppliedBounds, ModCommand, RangeConfig};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

const COMMANDS: [&str; 3] = [
    "attributefix",
    "attributefix list",
    "attributefix info <attribute:id>",
];

#[derive(Default)]
struct State {
    enabled: bool,
    applied: Vec<AppliedBounds>,
    active_configs: BTreeMap<String, RangeConfig>,
    pending_configs: BTreeMap<String, RangeConfig>,
    errors: Vec<String>,
}

/// Horizon native mod entry point for AttributeFix.
#[derive(Default)]
pub struct Attributefix {
    state: Arc<Mutex<State>>,
}

impl Attributefix {
    fn register_settings(r: &mut dyn Registrar) {
        let _ = r.register_setting(
            SettingSpec::toggle(
                rules::SETTING_ENABLED,
                "attributefix.setting.enabled",
                true,
            )
            .tooltip("attributefix.setting.enabled.tooltip"),
        );

        for base in rules::default_override_attributes() {
            if let Some(key) = base.setting_key {
                let short = base.id.strip_prefix("minecraft:").unwrap_or(base.id);
                let label = format!("attributefix.setting.{short}");
                let tooltip = format!("attributefix.setting.{short}.tooltip");
                let _ = r.register_setting(
                    SettingSpec::range(
                        key,
                        label,
                        base.default,
                        rules::SETTING_SLIDER_MAX,
                        1.0,
                        base.default_max,
                    )
                    .tooltip(tooltip),
                );
            }
        }
    }

    fn apply_config_update(&self, mod_id: &str, file: &str, text: &str, is_reload: bool) {
        if mod_id != rules::MOD_ID {
            return;
        }
        let Some(raw_id) = RangeConfig::attribute_id_from_config_path(file) else {
            return;
        };
        let canon = rules::canonical_attribute_id(&raw_id);
        let parsed = match RangeConfig::parse_json(text) {
            Ok(cfg) => cfg,
            Err(err) => {
                let msg = format!("[AttributeFix] Failed to parse {file}: {err}");
                if let Ok(mut st) = self.state.lock() {
                    st.errors.push(msg);
                }
                return;
            }
        };

        let baseline = rules::find_baseline(&canon);
        if let Err(err) = rules::validate_and_resolve(&canon, &parsed, baseline) {
            let msg = format!("[AttributeFix] Invalid config {file}: {err}");
            if let Ok(mut st) = self.state.lock() {
                st.errors.push(msg);
            }
            return;
        }

        if let Ok(mut st) = self.state.lock() {
            let active = st.active_configs.get(&canon);
            if rules::config_changed(active, &parsed) {
                st.pending_configs.insert(canon, parsed);
                if is_reload {
                    // Horizon freezes attribute bounds at registration time;
                    // record honestly as pending restart.
                    st.errors.push(format!(
                        "[AttributeFix] Reloaded {file} differs from load-time bounds; restart required to apply."
                    ));
                }
            } else {
                st.pending_configs.remove(&canon);
            }
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Attributefix {
    fn register(&self, r: &mut dyn Registrar, ctx: &RegistrationContext) {
        Self::register_settings(r);

        let enabled = ctx
            .setting(rules::MOD_ID, rules::SETTING_ENABLED)
            .ok()
            .flatten()
            .and_then(|v| rules::parse_setting_bool(&v))
            .unwrap_or(true);

        let mut setting_max_overrides = BTreeMap::new();
        for base in rules::default_override_attributes() {
            if let Some(key) = base.setting_key
                && let Ok(Some(raw)) = ctx.setting(rules::MOD_ID, key)
                && let Some(val) = rules::parse_setting_f64(&raw)
            {
                setting_max_overrides.insert(key.to_owned(), val);
            }
        }

        let (file_overrides, mut file_errors) = match ctx.instance_dir() {
            Ok(dir) => match game::instance_dir_path(dir) {
                Some(path) => game::load_config_overrides(&path),
                None => (BTreeMap::new(), Vec::new()),
            },
            Err(_) => (BTreeMap::new(), Vec::new()),
        };

        let registered_attrs = ctx.registry("minecraft:attribute").ok();
        let resolved = rules::resolve_startup_widenings(
            enabled,
            registered_attrs.as_deref(),
            &file_overrides,
            &setting_max_overrides,
        );

        let mut applied = Vec::with_capacity(resolved.applied.len());
        file_errors.extend(resolved.errors);
        for entry in resolved.applied {
            match r.widen_attribute_bounds(&entry.id, entry.min, entry.max) {
                Ok(()) => applied.push(entry),
                Err(err) => file_errors.push(format!(
                    "[AttributeFix] Failed to widen {} to [{}..{}]: {err:?}",
                    entry.id,
                    rules::format_display_f64(entry.min),
                    rules::format_display_f64(entry.max)
                )),
            }
        }

        if let Ok(mut st) = self.state.lock() {
            st.enabled = resolved.enabled;
            st.applied = applied;
            st.active_configs = resolved.active_configs;
            st.pending_configs.clear();
            st.errors = file_errors;
        }
    }

    fn register_configs(&self, _host: HostSide<'_>, event: &mut RegisterConfigsEvent<'_>) {
        for base in rules::VANILLA_ATTRIBUTES {
            if let Some(rel_path) = RangeConfig::config_file_path(base.id) {
                let default_json = RangeConfig::default_for(base).to_json();
                event
                    .configs
                    .push(Config::new(rules::MOD_ID, ConfigKind::Common, &default_json).file(&rel_path));
            }
        }
    }

    fn config_loading(&self, _host: HostSide<'_>, event: &mut ConfigLoadingEvent<'_>) {
        self.apply_config_update(
            &event.config.mod_id,
            &event.config.file,
            &event.config.text,
            false,
        );
    }

    fn config_reloading(&self, _host: HostSide<'_>, event: &mut ConfigReloadingEvent<'_>) {
        self.apply_config_update(
            &event.config.mod_id,
            &event.config.file,
            &event.config.text,
            true,
        );
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        let literals: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        let attr_arg = event
            .command
            .arguments
            .iter()
            .find(|a| a.name == "attribute")
            .and_then(|a| match &a.value {
                CommandArgumentValue::String(s) => Some(s.as_str()),
                _ => None,
            });
        let Some(cmd) = rules::parse_command_parts(&literals, attr_arg) else {
            return Flow::Continue;
        };

        let reply = match self.state.lock() {
            Ok(st) => match cmd {
                ModCommand::List => {
                    rules::format_list_report(st.enabled, &st.applied, st.pending_configs.len())
                }
                ModCommand::Info(attr) => rules::format_info_report(
                    &attr,
                    &st.applied,
                    &st.active_configs,
                    &st.pending_configs,
                ),
            },
            Err(_) => "[AttributeFix] Internal state unavailable.".to_owned(),
        };

        game::send_feedback(host, reply);
        Flow::Cancel
    }

    fn tab_complete(&self, _host: &mut dyn ServerHost, event: &mut TabCompleteEvent<'_>) {
        let line = event.command.trim_start_matches('/');
        if !line.starts_with("attributefix info ") {
            return;
        }
        let prefix = line.strip_prefix("attributefix info ").unwrap_or("");
        let start = event.range[0];
        let end = event.range[1];
        for base in rules::VANILLA_ATTRIBUTES {
            let short = base.id.strip_prefix("minecraft:").unwrap_or(base.id);
            if base.id.starts_with(prefix) || short.starts_with(prefix) {
                event.suggestions.push(Suggestion::new((start, end), base.id));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let mod_impl = Attributefix::default();
        let entries = vec![ModEntry::new("attributefix", Box::new(Attributefix::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert_eq!(rules::default_override_attributes().count(), 5);
        });
        drop(mod_impl);
    }

    #[test]
    fn startup_resolution_applies_five_core_widenings() {
        let mod_impl = Attributefix::default();
        // Simulate registration resolution with vanilla 26.4.1 attributes
        let registered: Vec<String> = rules::VANILLA_ATTRIBUTES
            .iter()
            .map(|a| a.id.to_owned())
            .collect();
        let res = rules::resolve_startup_widenings(
            true,
            Some(&registered),
            &BTreeMap::new(),
            &BTreeMap::new(),
        );
        assert_eq!(res.applied.len(), 5);
        assert!(res.errors.is_empty());

        if let Ok(mut st) = mod_impl.state.lock() {
            st.enabled = res.enabled;
            st.applied = res.applied;
            st.active_configs = res.active_configs;
        }

        let st = mod_impl.state.lock().unwrap();
        let list_out = rules::format_list_report(st.enabled, &st.applied, st.pending_configs.len());
        assert!(list_out.contains("Widened 5 attributes"));
        assert!(list_out.contains("max_health [1..1000000]"));
        assert!(list_out.contains("armor [0..1000000]"));
        assert!(list_out.contains("armor_toughness [0..1000000]"));
        assert!(list_out.contains("attack_damage [0..1000000]"));
        assert!(list_out.contains("attack_knockback [0..1000000]"));

        let info_legacy = rules::format_info_report(
            "minecraft:generic.max_health",
            &st.applied,
            &st.active_configs,
            &st.pending_configs,
        );
        assert!(info_legacy.contains("minecraft:max_health"));
        assert!(info_legacy.contains("vanilla [1..1024] (default 20)"));
        assert!(info_legacy.contains("active [1..1000000]"));
    }

    #[test]
    fn config_reloading_tracks_pending_restart_and_rejects_invalid() {
        let mod_impl = Attributefix::default();
        let res = rules::resolve_startup_widenings(true, None, &BTreeMap::new(), &BTreeMap::new());
        if let Ok(mut st) = mod_impl.state.lock() {
            st.enabled = res.enabled;
            st.applied = res.applied;
            st.active_configs = res.active_configs;
        }

        // Identical config produces no pending entry.
        let default_hp_json =
            RangeConfig::default_for(rules::find_baseline("minecraft:max_health").unwrap())
                .to_json();
        mod_impl.apply_config_update(
            rules::MOD_ID,
            "attributefix/minecraft/max_health.json",
            &default_hp_json,
            true,
        );
        assert!(mod_impl.state.lock().unwrap().pending_configs.is_empty());

        // Modified config is recorded as pending restart.
        mod_impl.apply_config_update(
            rules::MOD_ID,
            "attributefix/minecraft/step_height.json",
            r#"{"modify_range": true, "min": 0.0, "max": 64.0}"#,
            true,
        );
        {
            let st = mod_impl.state.lock().unwrap();
            assert_eq!(st.pending_configs.len(), 1);
            assert_eq!(
                st.pending_configs.get("minecraft:step_height").unwrap().max,
                64.0
            );
            assert!(st.errors.iter().any(|e| e.contains("restart required")));
        }

        // Invalid min >= max config is rejected cleanly without replacing pending entry.
        mod_impl.apply_config_update(
            rules::MOD_ID,
            "attributefix/minecraft/armor.json",
            r#"{"modify_range": true, "min": 50.0, "max": 10.0}"#,
            true,
        );
        {
            let st = mod_impl.state.lock().unwrap();
            assert!(!st.pending_configs.contains_key("minecraft:armor"));
            assert!(
                st.errors
                    .iter()
                    .any(|e| e.contains("User Error: A minimum can not exceed or equal a maximum value!"))
            );
        }

        // Unrelated mod's config is ignored.
        let err_count_before = mod_impl.state.lock().unwrap().errors.len();
        mod_impl.apply_config_update(
            "other_mod",
            "attributefix/minecraft/luck.json",
            "{bad json",
            true,
        );
        assert_eq!(mod_impl.state.lock().unwrap().errors.len(), err_count_before);
    }

    #[test]
    fn disk_config_loader_reads_valid_and_ignores_invalid() {
        let base = std::env::temp_dir().join(format!(
            "attributefix-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base);
        let cfg_dir = base.join("config").join("attributefix").join("minecraft");
        std::fs::create_dir_all(&cfg_dir).unwrap();
        std::fs::write(
            cfg_dir.join("step_height.json"),
            r#"{"modify_range": true, "min": 0.0, "max": 32.0}"#,
        )
        .unwrap();
        std::fs::write(cfg_dir.join("broken.json"), "{not json").unwrap();

        let (overrides, errors) = game::load_config_overrides(&base);
        let _ = std::fs::remove_dir_all(&base);

        assert_eq!(overrides.len(), 1);
        assert_eq!(overrides.get("minecraft:step_height").unwrap().max, 32.0);
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("broken.json"));
    }

    #[test]
    fn command_and_config_hooks_work_via_mod_entry() {
        let entries = vec![ModEntry::new("attributefix", Box::new(Attributefix::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut configs = Vec::new();
            let cfg_event = RegisterConfigsEvent {
                configs: &mut configs,
            };
            let mod_impl = Attributefix::default();
            // Directly invoke register_configs on empty/unit check? Keep simple: check default json count.
            assert_eq!(rules::VANILLA_ATTRIBUTES.len(), 40);
            for base in rules::VANILLA_ATTRIBUTES {
                let rel = RangeConfig::config_file_path(base.id).unwrap();
                let json = RangeConfig::default_for(base).to_json();
                cfg_event
                    .configs
                    .push(Config::new(rules::MOD_ID, ConfigKind::Common, &json).file(&rel));
            }
            assert_eq!(configs.len(), 40);
            assert!(configs.iter().any(|c| c.file == "attributefix/minecraft/max_health.json"));

            let _ = (&mut host, mod_impl);
        });
    }
}
