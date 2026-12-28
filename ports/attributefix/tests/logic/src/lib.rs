#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{
        self, ConfigParseError, ModCommand, RangeConfig, RangeError, DEFAULT_NEW_MAX,
        VANILLA_ATTRIBUTES,
    };
    use std::collections::BTreeMap;

    #[test]
    fn mod_id_and_identifier_validation() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert_eq!(rules::MOD_NAME, "AttributeFix");
        assert_eq!(rules::SETTING_ENABLED, "enabled");
        assert!(rules::MAX_CONFIG_BYTES >= 1 << 20);
        assert!(rules::SETTING_SLIDER_MAX >= rules::DEFAULT_NEW_MAX);
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("UpperCase"));
        assert!(rules::is_valid_namespaced_id("minecraft:max_health"));
        assert!(rules::is_valid_namespaced_id("minecraft:generic.max_health"));
        assert!(rules::is_valid_namespaced_id("modid:nested/attr"));
        assert!(!rules::is_valid_namespaced_id("max_health"));
        assert!(!rules::is_valid_namespaced_id("minecraft:"));
        assert!(!rules::is_valid_namespaced_id(":max_health"));
        assert!(!rules::is_valid_namespaced_id("a:b:c"));
    }

    #[test]
    fn vanilla_catalog_has_all_40_attributes_and_5_default_overrides() {
        assert_eq!(VANILLA_ATTRIBUTES.len(), 40);
        let core: Vec<&str> = rules::default_override_attributes().map(|a| a.id).collect();
        assert_eq!(
            core,
            vec![
                "minecraft:armor",
                "minecraft:armor_toughness",
                "minecraft:attack_damage",
                "minecraft:attack_knockback",
                "minecraft:max_health",
            ]
        );
        for a in rules::default_override_attributes() {
            assert_eq!(a.default_max, DEFAULT_NEW_MAX);
            assert!(a.setting_key.is_some());
            assert!(a.legacy_id.is_some());
        }
        // Every baseline's default must be strictly within its vanilla bounds.
        for a in VANILLA_ATTRIBUTES {
            assert!(a.vanilla_min < a.vanilla_max, "bad bounds for {}", a.id);
            assert!(
                (a.vanilla_min..=a.vanilla_max).contains(&a.default),
                "default outside bounds for {}",
                a.id
            );
        }
    }

    #[test]
    fn legacy_1211_aliases_canonicalize_cleanly() {
        assert_eq!(
            rules::canonical_attribute_id("minecraft:generic.max_health"),
            "minecraft:max_health"
        );
        assert_eq!(
            rules::canonical_attribute_id("generic.armor"),
            "minecraft:armor"
        );
        assert_eq!(
            rules::canonical_attribute_id("minecraft:generic.armor_toughness"),
            "minecraft:armor_toughness"
        );
        assert_eq!(
            rules::canonical_attribute_id("minecraft:generic.attack_damage"),
            "minecraft:attack_damage"
        );
        assert_eq!(
            rules::canonical_attribute_id("minecraft:generic.attack_knockback"),
            "minecraft:attack_knockback"
        );
        assert_eq!(
            rules::canonical_attribute_id("minecraft:player.block_interaction_range"),
            "minecraft:block_interaction_range"
        );
        assert_eq!(
            rules::canonical_attribute_id("minecraft:zombie.spawn_reinforcements"),
            "minecraft:spawn_reinforcements"
        );
        assert_eq!(
            rules::canonical_attribute_id("apothic_attributes:crit_chance"),
            "apothic_attributes:crit_chance"
        );
    }

    #[test]
    fn config_path_round_trip() {
        let p = RangeConfig::config_file_path("minecraft:max_health").unwrap();
        assert_eq!(p, "attributefix/minecraft/max_health.json");
        assert_eq!(
            RangeConfig::attribute_id_from_config_path(&p).as_deref(),
            Some("minecraft:max_health")
        );
        let mod_p = RangeConfig::config_file_path("other:sub/power").unwrap();
        assert_eq!(mod_p, "attributefix/other/sub/power.json");
        assert_eq!(
            RangeConfig::attribute_id_from_config_path(&mod_p).as_deref(),
            Some("other:sub/power")
        );
        assert!(RangeConfig::config_file_path("bad:../escape").is_none());
        assert!(RangeConfig::config_file_path("no_namespace").is_none());
    }

    #[test]
    fn prickle_json_round_trip_and_scientific_notation() {
        let cfg = RangeConfig {
            modify_range: true,
            min: 1.0,
            max: 1_000_000.0,
        };
        let text = cfg.to_json();
        assert_eq!(RangeConfig::parse_json(&text).unwrap(), cfg);

        let sci = r#"{"max": 1.5e7, "modify_range": false, "min": -1024, "extra": [1, {"a": true}]}"#;
        let parsed = RangeConfig::parse_json(sci).unwrap();
        assert_eq!(
            parsed,
            RangeConfig {
                modify_range: false,
                min: -1024.0,
                max: 15_000_000.0,
            }
        );
    }

    #[test]
    fn json_parser_rejects_malformed_inputs() {
        assert!(matches!(
            RangeConfig::parse_json("{}"),
            Err(ConfigParseError::MissingField("modify_range"))
        ));
        assert!(matches!(
            RangeConfig::parse_json(r#"{"modify_range": true, "min": 1.0}"#),
            Err(ConfigParseError::MissingField("max"))
        ));
        assert!(matches!(
            RangeConfig::parse_json(r#"{"modify_range": "yes", "min": 1.0, "max": 2.0}"#),
            Err(ConfigParseError::InvalidBool)
        ));
        assert!(matches!(
            RangeConfig::parse_json(r#"{"modify_range": true, "min": 1.0, "max": 2.0,}"#),
            Err(ConfigParseError::Syntax(_))
        ));
        assert!(matches!(
            RangeConfig::parse_json(r#"{"modify_range": true, "min": 1.0, "max": 1e999}"#),
            Err(ConfigParseError::InvalidNumber)
        ));
    }

    #[test]
    fn validation_enforces_upstream_min_lt_max_and_horizon_invariants() {
        let hp = rules::find_baseline("minecraft:max_health").unwrap();
        let err = rules::validate_and_resolve(
            hp.id,
            &RangeConfig {
                modify_range: true,
                min: 100.0,
                max: 100.0,
            },
            Some(hp),
        )
        .unwrap_err();
        assert!(matches!(err, RangeError::MinNotLessThanMax { .. }));
        assert_eq!(
            err.to_string(),
            "User Error: A minimum can not exceed or equal a maximum value! Attribute=minecraft:max_health Min=100 Max=100"
        );

        let err_default = rules::validate_and_resolve(
            hp.id,
            &RangeConfig {
                modify_range: true,
                min: 50.0,
                max: 1000.0,
            },
            Some(hp),
        )
        .unwrap_err();
        assert!(matches!(err_default, RangeError::DefaultOutsideBounds { .. }));

        let err_nan = rules::validate_and_resolve(
            hp.id,
            &RangeConfig {
                modify_range: true,
                min: 1.0,
                max: f64::NAN,
            },
            Some(hp),
        )
        .unwrap_err();
        assert!(matches!(err_nan, RangeError::NotFinite { .. }));

        let disabled = rules::validate_and_resolve(
            hp.id,
            &RangeConfig {
                modify_range: false,
                min: 500.0,
                max: 1.0,
            },
            Some(hp),
        )
        .unwrap();
        assert!(disabled.is_none());
    }

    #[test]
    fn horizon_widening_union_reports_narrowing_honestly() {
        let hp = rules::find_baseline("minecraft:max_health").unwrap();
        let out = rules::validate_and_resolve(
            hp.id,
            &RangeConfig {
                modify_range: true,
                min: 5.0,
                max: 500.0,
            },
            Some(hp),
        )
        .unwrap()
        .unwrap();
        assert_eq!(out.min, 1.0);
        assert_eq!(out.max, 1024.0);
        assert!(out.narrowed_min);
        assert!(out.narrowed_max);
        assert!(out.log_lines.iter().any(|l| l.contains("cannot narrow")));
    }

    #[test]
    fn startup_resolution_filters_missing_registry_ids_and_supports_legacy_registry() {
        let only_two = vec![
            "minecraft:max_health".to_owned(),
            "minecraft:generic.armor".to_owned(),
        ];
        let mut overrides = BTreeMap::new();
        overrides.insert(
            "modid:missing_attr".to_owned(),
            RangeConfig {
                modify_range: true,
                min: 0.0,
                max: 500.0,
            },
        );
        let res = rules::resolve_startup_widenings(true, Some(&only_two), &overrides, &BTreeMap::new());
        let ids: Vec<&str> = res.applied.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, vec!["minecraft:generic.armor", "minecraft:max_health"]);
        assert!(res.errors.is_empty());
    }

    #[test]
    fn startup_resolution_honors_enabled_flag_and_slider_overrides() {
        let disabled = rules::resolve_startup_widenings(false, None, &BTreeMap::new(), &BTreeMap::new());
        assert!(!disabled.enabled);
        assert!(disabled.applied.is_empty());

        let mut sliders = BTreeMap::new();
        sliders.insert("max.max_health".to_owned(), 5_000_000.0);
        let res = rules::resolve_startup_widenings(true, None, &BTreeMap::new(), &sliders);
        let hp = res
            .applied
            .iter()
            .find(|a| a.id == "minecraft:max_health")
            .unwrap();
        assert_eq!(hp.max, 5_000_000.0);
    }

    #[test]
    fn command_parsing_and_formatting() {
        assert_eq!(rules::parse_command("attributefix"), Some(ModCommand::List));
        assert_eq!(rules::parse_command("/attributefix list"), Some(ModCommand::List));
        assert_eq!(
            rules::parse_command("attributefix info minecraft:max_health"),
            Some(ModCommand::Info("minecraft:max_health".to_owned()))
        );
        assert_eq!(rules::parse_command("attributefix info"), None);
        assert_eq!(rules::parse_command("other list"), None);

        assert_eq!(
            rules::parse_command_parts(&["attributefix"], None),
            Some(ModCommand::List)
        );
        assert_eq!(
            rules::parse_command_parts(&["attributefix", "list"], None),
            Some(ModCommand::List)
        );
        assert_eq!(
            rules::parse_command_parts(&["attributefix", "info"], Some("minecraft:armor")),
            Some(ModCommand::Info("minecraft:armor".to_owned()))
        );
        assert_eq!(
            rules::parse_command_parts(&["attributefix", "info"], None),
            None
        );
        assert_eq!(rules::parse_command_parts(&["other"], None), None);

        let res = rules::resolve_startup_widenings(true, None, &BTreeMap::new(), &BTreeMap::new());
        let list = rules::format_list_report(true, &res.applied, 2);
        assert!(list.contains("Widened 5 attributes"));
        assert!(list.contains("2 config changes pending restart"));

        let mut pending = BTreeMap::new();
        pending.insert(
            "minecraft:max_health".to_owned(),
            RangeConfig {
                modify_range: true,
                min: 1.0,
                max: 2_000_000.0,
            },
        );
        let info = rules::format_info_report(
            "minecraft:generic.max_health",
            &res.applied,
            &res.active_configs,
            &pending,
        );
        assert!(info.contains("minecraft:max_health"));
        assert!(info.contains("active [1..1000000]"));
        assert!(info.contains("pending restart: modify_range=true, [1..2000000]"));
    }

    #[test]
    fn setting_parsers_handle_expected_inputs() {
        assert_eq!(rules::parse_setting_f64("1000000"), Some(1_000_000.0));
        assert_eq!(rules::parse_setting_f64("2500.5"), Some(2500.5));
        assert_eq!(rules::parse_setting_f64("NaN"), None);
        assert_eq!(rules::parse_setting_f64("inf"), None);
        assert_eq!(rules::parse_setting_bool("true"), Some(true));
        assert_eq!(rules::parse_setting_bool("false"), Some(false));
        assert_eq!(rules::parse_setting_bool("maybe"), None);
    }

    #[test]
    fn config_changed_detects_edits() {
        let a = RangeConfig {
            modify_range: true,
            min: 1.0,
            max: 1_000_000.0,
        };
        assert!(!rules::config_changed(Some(&a), &a));
        assert!(rules::config_changed(
            Some(&a),
            &RangeConfig {
                modify_range: true,
                min: 1.0,
                max: 2_000_000.0,
            }
        ));
        assert!(rules::config_changed(
            Some(&a),
            &RangeConfig {
                modify_range: false,
                min: 1.0,
                max: 1_000_000.0,
            }
        ));
        assert!(!rules::config_changed(
            None,
            &RangeConfig {
                modify_range: false,
                min: 0.0,
                max: 10.0,
            }
        ));
        assert!(rules::config_changed(None, &a));
    }
}
