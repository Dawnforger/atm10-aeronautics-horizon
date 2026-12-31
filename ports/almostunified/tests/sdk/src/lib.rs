#[cfg(test)]
mod tests {
    use almostunified::rules::{
        self, AlmostUnifiedConfig, UnificationLookup, build_custom_tag_pack_files,
        format_help_lines, format_lookup, format_status, format_tag,
    };
    use almostunified::{Almostunified, State};
    use mod_api::testing::{self, FakeHost};
    use mod_api::*;
    use mod_api::prelude::PlayersHost;
    use std::collections::{BTreeMap, BTreeSet};
    use std::sync::Arc;

    fn with_world_mods<R>(state: &Arc<State>, f: impl FnOnce() -> R) -> R {
        let entries = vec![ModEntry::new(
            rules::MOD_ID,
            Box::new(Almostunified::with_state(Arc::clone(state))),
        )];
        testing::with_mods(entries.into(), || {
            let _phase = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
            f()
        })
    }

    struct DummyDataCtx;
    impl DataLoadContext for DummyDataCtx {
        fn origin(&self) -> DataLoadOrigin {
            DataLoadOrigin::ServerDataLoad
        }
        fn registry(&self, _name: &str) -> Option<Arc<[String]>> {
            None
        }
        fn fluid_key(&self, _id: &str) -> Option<FluidKey> {
            None
        }
        fn setting(&self, _mod_id: &str, _key: &str) -> Option<String> {
            None
        }
        fn mods(&self) -> LoadedMods {
            mod_api::__private::loaded_mods()
        }
    }

    struct DummyLoopCtx;
    impl LoopContext for DummyLoopCtx {
        fn mod_recipe_property_contains(&self, _set: &str, _item: ItemKey) -> bool {
            false
        }
        fn side(&self) -> LoopSide {
            LoopSide::Server
        }
        fn registry(&self, _name: &str) -> Option<Arc<[String]>> {
            None
        }
        fn setting(&self, _mod_id: &str, _key: &str) -> Option<String> {
            None
        }
        fn mods(&self) -> LoadedMods {
            mod_api::__private::loaded_mods()
        }
    }

    #[test]
    fn registers_commands_on_fake_host() {
        let state = Arc::new(State::default());
        with_world_mods(&state, || {
            let mut host = FakeHost::new();
            let mut commands = Vec::new();
            let mut event = RegisterCommandsEvent {
                commands: &mut commands,
            };
            Almostunified::with_state(Arc::clone(&state)).register_commands(&mut host, &mut event);

            let usages: Vec<&str> = commands.iter().map(|c| c.usage.as_str()).collect();
            assert!(usages.contains(&"almostunified"));
            assert!(usages.contains(&"almostunified help"));
            assert!(usages.contains(&"almostunified status"));
            assert!(usages.contains(&"almostunified lookup <item:id>"));
            assert!(usages.contains(&"almostunified tag <tag:id>"));
            assert!(usages.contains(&"almostunified duplicates"));
            assert!(usages.contains(&"almostunified dump"));
            assert!(usages.contains(&"almostunified strip"));
            assert!(usages.contains(&"almostunified strip <radius:integer>"));
            assert!(usages.contains(&"almostunified reload"));

            // Ensure op-only usages enforce level 2
            for op_usage in [
                "almostunified dump",
                "almostunified strip",
                "almostunified strip <radius:integer>",
                "almostunified reload",
            ] {
                let cmd = commands.iter().find(|c| c.usage == op_usage).unwrap();
                assert_eq!(cmd.level, 2, "{op_usage} should require op level 2");
            }
        });
    }

    #[test]
    fn command_formatting_and_arg_parsers_cover_all_subcommands() {
        let state = Arc::new(State::default());
        let mut tags = BTreeMap::new();
        let mut members = BTreeSet::new();
        members.insert("minecraft:iron_ingot".to_owned());
        members.insert("mekanism:ingot_iron".to_owned());
        tags.insert("c:ingots/iron".to_owned(), members);
        let lookup = UnificationLookup::build(&AlmostUnifiedConfig::default(), &tags);

        let inv_lookup = CommandInvocation::new(
            vec!["almostunified".into(), "lookup".into()],
            vec![CommandArgument::new(
                "item".into(),
                CommandArgumentValue::Id(
                    Identifier::from_parts("mekanism", "ingot_iron").unwrap(),
                ),
            )],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let item = almostunified::arg_id(&inv_lookup, "item").unwrap();
        assert_eq!(item, "mekanism:ingot_iron");
        assert!(format_lookup(&item, &lookup).contains("target=minecraft:iron_ingot"));

        let inv_tag = CommandInvocation::new(
            vec!["almostunified".into(), "tag".into()],
            vec![CommandArgument::new(
                "tag".into(),
                CommandArgumentValue::Id(Identifier::from_parts("c", "ingots/iron").unwrap()),
            )],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let tag = almostunified::arg_id(&inv_tag, "tag").unwrap();
        assert!(format_tag(&tag, &lookup).contains("target=minecraft:iron_ingot"));

        let inv_strip = CommandInvocation::new(
            vec!["almostunified".into(), "strip".into()],
            vec![CommandArgument::new(
                "radius".into(),
                CommandArgumentValue::Integer(24),
            )],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        assert_eq!(almostunified::arg_int(&inv_strip, "radius"), Some(24));

        assert!(format_help_lines().iter().any(|l| l.contains("AlmostUnified Commands")));
        assert!(
            format_status(lookup.stats(), 10, false, 0, 0, 0, None)
                .contains("AlmostUnified: tags=1")
        );
        assert!(rules::is_valid_id(rules::MOD_ID));
        let _ = state;
    }

    #[test]
    fn crafting_recipe_choice_picks_unified_winner_and_breaks_ties() {
        let state = Arc::new(State::default());
        let mut tags = BTreeMap::new();
        let mut members = BTreeSet::new();
        members.insert("mekanism:ingot_tin".to_owned());
        members.insert("thermal:tin_ingot".to_owned());
        tags.insert("c:ingots/tin".to_owned(), members);
        let entries = vec![ModEntry::new(
            rules::MOD_ID,
            Box::new(Almostunified::with_state(Arc::clone(&state))),
        )];
        testing::with_mods(entries.into(), || {
            let hook = Almostunified::with_state(Arc::clone(&state));
            let empty_grid: [Option<ItemStack>; 0] = [];
            let recipes_single = vec!["mekanism:tin".to_owned()];
            let results_single: Vec<ItemStack> = Vec::new();
            let mut ev_single = CraftingRecipeChoiceEvent {
                player: None,
                crafter: None,
                grid: &empty_grid,
                width: 0,
                recipes: &recipes_single,
                results: &results_single,
                choice: 0,
            };
            hook.crafting_recipe_choice(&DummyLoopCtx, &mut ev_single);
            assert_eq!(ev_single.choice, 0);

            let lookup = UnificationLookup::build(&AlmostUnifiedConfig::default(), &tags);
            assert_eq!(
                lookup.choose_crafting_recipe_with_ids(
                    &["mekanism:tin", "thermal:tin"],
                    &["mekanism:ingot_tin", "thermal:tin_ingot"],
                ),
                1
            );
        });
    }

    #[test]
    fn loot_table_load_respects_config_toggle() {
        let state = Arc::new(State::default());
        let mut tags = BTreeMap::new();
        let mut members = BTreeSet::new();
        members.insert("mekanism:ingot_tin".to_owned());
        members.insert("thermal:tin_ingot".to_owned());
        tags.insert("c:ingots/tin".to_owned(), members);

        let mut cfg = AlmostUnifiedConfig::default();
        cfg.unify.loot_unification = false;
        let lookup = Arc::new(UnificationLookup::build(&cfg, &tags));
        state.set_for_test(cfg.clone(), Arc::clone(&lookup));

        let hook = Almostunified::with_state(Arc::clone(&state));
        let mut table = serde_json::json!({
            "pools": [{
                "rolls": 1,
                "entries": [{ "type": "minecraft:item", "name": "mekanism:ingot_tin" }]
            }]
        });
        let mut ev_off = LootTableLoadEvent {
            id: "test:chests/a",
            table: &mut table,
        };
        hook.loot_table_load(&DummyDataCtx, &mut ev_off);
        assert_eq!(
            table["pools"][0]["entries"][0]["name"],
            "mekanism:ingot_tin"
        );
        assert_eq!(state.loot_tables_unified(), 0);

        cfg.unify.loot_unification = true;
        state.set_for_test(cfg, lookup);
        let mut ev_on = LootTableLoadEvent {
            id: "test:chests/a",
            table: &mut table,
        };
        hook.loot_table_load(&DummyDataCtx, &mut ev_on);
        assert_eq!(table["pools"][0]["entries"][0]["name"], "thermal:tin_ingot");
        assert_eq!(state.loot_tables_unified(), 1);
    }

    #[test]
    fn data_pack_files_emits_custom_tags_from_config() {
        let cfg_json = r#"{"custom_tags":{"c:ingots/testium":["mod_a:testium","mod_b:testium"]}}"#;
        let tags_cfg: rules::TagConfig = AlmostUnifiedConfig::parse_or_default(cfg_json);
        let files = build_custom_tag_pack_files(&tags_cfg);
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].0, "tags/c:item/ingots/testium");
    }

    #[test]
    fn run_mod_command_handles_subcommands_and_strip_validation() {
        let state = Arc::new(State::default());
        let mut tags = BTreeMap::new();
        let mut members = BTreeSet::new();
        members.insert("minecraft:iron_ingot".to_owned());
        members.insert("mekanism:ingot_iron".to_owned());
        tags.insert("c:ingots/iron".to_owned(), members);
        let lookup = Arc::new(UnificationLookup::build(&AlmostUnifiedConfig::default(), &tags));
        state.set_for_test(AlmostUnifiedConfig::default(), lookup);

        with_world_mods(&state, || {
            let mut host = FakeHost::new();
            let _ = host.join(1, 1);
            let player_ref = host.player(1).unwrap();
            let hook = Almostunified::with_state(Arc::clone(&state));
            let console = CommandSource::Console {
                permission: PermissionLevel::Gamemasters,
            };

            for (lits, args, source, want_flow) in [
                (
                    vec!["almostunified", "help"],
                    vec![],
                    console.clone(),
                    Flow::Cancel,
                ),
                (
                    vec!["almostunified", "status"],
                    vec![],
                    console.clone(),
                    Flow::Cancel,
                ),
                (
                    vec!["almostunified", "duplicates"],
                    vec![],
                    console.clone(),
                    Flow::Cancel,
                ),
                (
                    vec!["almostunified", "lookup"],
                    vec![CommandArgument::new(
                        "item".into(),
                        CommandArgumentValue::String("mekanism:ingot_iron".into()),
                    )],
                    console.clone(),
                    Flow::Cancel,
                ),
                (
                    vec!["almostunified", "tag"],
                    vec![CommandArgument::new(
                        "tag".into(),
                        CommandArgumentValue::Id(
                            Identifier::from_parts("c", "ingots/iron").unwrap(),
                        ),
                    )],
                    console.clone(),
                    Flow::Cancel,
                ),
                (
                    vec!["almostunified", "strip"],
                    vec![],
                    console.clone(),
                    Flow::Cancel,
                ),
                (
                    vec!["almostunified", "strip"],
                    vec![CommandArgument::new(
                        "radius".into(),
                        CommandArgumentValue::Integer(999),
                    )],
                    CommandSource::Player {
                        player: player_ref,
                        permission: PermissionLevel::Gamemasters,
                    },
                    Flow::Cancel,
                ),
                (
                    vec!["almostunified", "unknown_sub"],
                    vec![],
                    console,
                    Flow::Continue,
                ),
            ] {
                let cmd = CommandInvocation::new(
                    lits.into_iter().map(str::to_owned).collect(),
                    args,
                    DimensionKey::OVERWORLD,
                    [0.0, 100.0, 0.0],
                );
                let mut ev = RunModCommandEvent {
                    source: &source,
                    command: &cmd,
                    cancelled: false,
                };
                assert_eq!(hook.handle_command(&mut host, &mut ev), want_flow);
            }

            let joined = host
                .commands
                .feedback
                .iter()
                .map(|t| format!("{t:?}"))
                .collect::<Vec<_>>()
                .join("\n");
            assert!(joined.contains("AlmostUnified Commands"));
            assert!(joined.contains("crafts=0 block_crafts=0"));
            assert!(joined.contains("AlmostUnified duplicates: groups=0"));
            assert!(joined.contains("target=minecraft:iron_ingot"));
            assert!(joined.contains("Run this command as a connected player."));
            assert!(joined.contains("Enter a numeric radius within range. (0..128)"));
        });
    }

    #[test]
    fn new_hooks_respect_guards_and_empty_inputs() {
        let state = Arc::new(State::default());
        let mut tags = BTreeMap::new();
        let mut members = BTreeSet::new();
        members.insert("mekanism:ingot_tin".to_owned());
        members.insert("thermal:tin_ingot".to_owned());
        tags.insert("c:ingots/tin".to_owned(), members);
        let lookup = Arc::new(UnificationLookup::build(&AlmostUnifiedConfig::default(), &tags));
        state.set_for_test(AlmostUnifiedConfig::default(), lookup);

        with_world_mods(&state, || {
            let mut host = FakeHost::new();
            let _ = host.join(1, 1);
            let player_ref = host.player(1).unwrap();
            let hook = Almostunified::with_state(Arc::clone(&state));

            // prepare_block_craft ignores campfire items with recipe = None
            let mut none_result = None;
            let mut ev_block = PrepareBlockCraftEvent {
                pos: [0, 100, 0],
                kind: "minecraft:campfire",
                recipe: None,
                result: &mut none_result,
            };
            hook.handle_prepare_block_craft(&mut host, &mut ev_block);
            assert_eq!(state.block_crafts_unified(), 0);

            // prepare_item_craft_result ignores empty results cleanly
            let empty_grid: [Option<ItemStack>; 0] = [];
            let mut craft_result = None;
            let mut ev_craft = PrepareItemCraftResultEvent {
                player: player_ref,
                name: "minecraft:iron_ingot",
                pos: None,
                inputs: &empty_grid,
                result: &mut craft_result,
            };
            hook.handle_prepare_item_craft_result(&mut host, &mut ev_craft);
            assert_eq!(state.crafts_unified(), 0);
        });
    }

    #[test]
    fn format_tooltip_respects_unified_tags() {
        let mut tags = BTreeMap::new();
        let mut members = BTreeSet::new();
        members.insert("mekanism:ingot_tin".to_owned());
        members.insert("thermal:tin_ingot".to_owned());
        tags.insert("c:ingots/tin".to_owned(), members);
        let lookup = UnificationLookup::build(&AlmostUnifiedConfig::default(), &tags);
        assert!(
            rules::format_tooltip_line("mekanism:ingot_tin", &lookup)
                .unwrap()
                .contains("thermal:tin_ingot")
        );
        assert!(rules::format_tooltip_line("minecraft:stone", &lookup).is_none());
    }
}
