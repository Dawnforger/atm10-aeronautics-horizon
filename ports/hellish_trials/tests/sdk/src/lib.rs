#[cfg(test)]
mod tests {
    use hellish_trials::{HellishTrials, game, loot_compat, nbt_compat, rules};
    use mod_api::serde_json::json;
    use mod_api::testing::{self, FakeHost};
    use mod_api::{CommandArgument, CommandArgumentValue, Compound, DimensionKey, ModEntry, Tag};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let mod_impl = HellishTrials::default();
        assert!(!mod_impl.snapshot().nether_loaded);
        let entries = vec![ModEntry::new("hellish_trials", Box::new(mod_impl))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert_eq!(game::COMMANDS.len(), 9);
            assert!(game::COMMANDS.contains(&"hellish_trials scan"));
        });
    }

    #[test]
    fn fake_host_command_dispatch_and_loot_upgrade_smoke() {
        let entries = vec![ModEntry::new("hellish_trials", Box::new(HellishTrials::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            let state = game::RuntimeState::default();
            state.on_level_load("minecraft:the_nether");
            let cmd = mod_api::CommandInvocation::new(
                vec!["hellish_trials".to_owned(), "region".to_owned()],
                vec![
                    CommandArgument::new("chunk_x".to_owned(), CommandArgumentValue::Integer(0)),
                    CommandArgument::new("chunk_z".to_owned(), CommandArgumentValue::Integer(0)),
                ],
                DimensionKey::NETHER,
                [0.0, 10.0, 0.0],
            );
            let out = game::handle_command(&state, &cmd).unwrap();
            assert!(out.contains("region=(0,0)"));
            assert!(out.contains("salt=666888666"));

            let compat_cmd = mod_api::CommandInvocation::new(
                vec!["hellish_trials".to_owned(), "compat".to_owned()],
                Vec::new(),
                DimensionKey::NETHER,
                [0.0, 10.0, 0.0],
            );
            let compat = game::handle_command(&state, &compat_cmd).unwrap();
            assert!(compat.contains("bridged=5/5"));

            let mut table = json!({
                "pools": [{
                    "rolls": 1,
                    "entries": [{
                        "type": "item",
                        "name": "minecraft:ominous_trial_key",
                        "functions": [
                            { "function": "minecraft:set_components", "components": { "minecraft:fire_resistant": {} } },
                            { "function": "set_name", "name": [{ "text": "Nether Trial Ominous Key" }] },
                            { "function": "minecraft:set_count", "count": { "min": 1, "max": 2 } }
                        ]
                    }]
                }]
            });
            let stats = loot_compat::upgrade_loot_table(&mut table);
            assert!(stats.changed());
            assert_eq!(table["pools"][0]["entries"][0]["type"], "minecraft:item");
            assert_eq!(
                table["pools"][0]["entries"][0]["modifier"][0]["components"]["minecraft:damage_resistant"]["types"],
                "#minecraft:is_fire"
            );
            assert_eq!(
                table["pools"][0]["entries"][0]["modifier"][1]["name"]["text"],
                "Nether Trial Ominous Key"
            );
            assert_eq!(
                table["pools"][0]["entries"][0]["modifier"][1]["target"],
                "custom_name"
            );
            assert_eq!(
                table["pools"][0]["entries"][0]["modifier"][2]["count"]["type"],
                "minecraft:uniform"
            );
        });
    }

    #[test]
    fn fake_host_nbt_compat_upgrades_spawner_and_vault() {
        let entries = vec![ModEntry::new("hellish_trials", Box::new(HellishTrials::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();

            let mut vault = Compound::new();
            vault.insert(
                "config".into(),
                Tag::compound([
                    ("loot_table", Tag::String("hellish_trials:chests/nether_trial/nether_trial_vault_normal".into())),
                    (
                        "key_item",
                        Tag::compound([
                            ("id", Tag::String("minecraft:trial_key".into())),
                            ("count", Tag::Int(1)),
                            (
                                "components",
                                Tag::compound([
                                    ("minecraft:fire_resistant", Tag::Compound(Compound::new())),
                                    ("minecraft:custom_name", Tag::String(r#"{"text":"Nether Trial Key","color":"red","bold":true,"italic":false}"#.into())),
                                ]),
                            ),
                        ]),
                    ),
                ]),
            );
            let vs = nbt_compat::upgrade_vault_nbt(&mut vault);
            assert_eq!(vs.components_upgraded, 1);
            assert_eq!(vs.custom_names_converted, 1);
            assert!(!nbt_compat::upgrade_vault_nbt(&mut vault).changed());

            let mut spawner = Compound::new();
            spawner.insert(
                "normal_config".into(),
                Tag::compound([
                    (
                        "loot_tables_to_eject",
                        Tag::List(vec![Tag::compound([
                            ("data", Tag::String("hellish_trials:spawners/nether_trial/nether_trial_normal".into())),
                            ("weight", Tag::Int(1)),
                        ])]),
                    ),
                    (
                        "spawn_potentials",
                        Tag::List(vec![Tag::compound([(
                            "data",
                            Tag::compound([(
                                "entity",
                                Tag::compound([
                                    ("id", Tag::String("minecraft:cave_spider".into())),
                                    (
                                        "attributes",
                                        Tag::List(vec![Tag::compound([
                                            ("id", Tag::String("minecraft:generic.scale".into())),
                                            ("base", Tag::Double(0.35f64.to_bits())),
                                        ])]),
                                    ),
                                ]),
                            )]),
                        )])]),
                    ),
                ]),
            );
            let ss = nbt_compat::upgrade_trial_spawner_nbt(&mut spawner);
            assert_eq!(ss.attributes_renamed, 1);
            assert!(!nbt_compat::upgrade_trial_spawner_nbt(&mut spawner).changed());
        });
    }
}
