#[cfg(test)]
mod tests {
    use hellish_trials::{HellishTrials, game, loot_compat, rules};
    use mod_api::testing::{self, FakeHost};
    use mod_api::{CommandArgument, CommandArgumentValue, DimensionKey, ModEntry};
    use mod_api::serde_json::json;

    #[test]
    fn registers_cleanly_on_fake_host() {
        let mod_impl = HellishTrials::default();
        assert!(!mod_impl.snapshot().nether_loaded);
        let entries = vec![ModEntry::new("hellish_trials", Box::new(mod_impl))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert_eq!(game::COMMANDS.len(), 8);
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

            let mut table = json!({
                "pools": [{
                    "rolls": 1,
                    "entries": [{
                        "type": "item",
                        "name": "minecraft:ominous_trial_key",
                        "functions": [
                            { "function": "minecraft:set_components", "components": { "minecraft:fire_resistant": {} } },
                            { "function": "set_name", "name": [{ "text": "Nether Trial Ominous Key" }] }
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
        });
    }
}
