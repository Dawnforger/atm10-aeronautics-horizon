#[cfg(test)]
mod tests {
    use mod_api::testing::{self, FakeHost};
    use mod_api::*;
    use retrofactorymanager::{COMMANDS, Retrofactorymanager, rules};

    fn make_inv(literals: &[&str], args: Vec<(&str, CommandArgumentValue)>) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| s.to_string()).collect(),
            args.into_iter()
                .map(|(k, v)| CommandArgument::new(k.to_string(), v))
                .collect(),
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        )
    }

    fn console_source() -> CommandSource {
        CommandSource::Console {
            permission: PermissionLevel::Owners,
        }
    }

    #[test]
    fn registers_commands_on_fake_host() {
        let entries = vec![ModEntry::new(
            "retrofactorymanager",
            Box::new(Retrofactorymanager::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut cmds = Vec::new();
            let mut event = RegisterCommandsEvent {
                commands: &mut cmds,
            };
            Retrofactorymanager::default().register_commands(&mut host, &mut event);
            assert_eq!(cmds.len(), COMMANDS.len());
            assert!(cmds.iter().any(|c| c.usage == "rfm status"));
            assert!(cmds.iter().any(|c| c.usage == "rfm editor <editor:id>"));
            assert!(cmds.iter().any(|c| c.usage == "rfm add timer <ticks:integer>"));
        });
    }

    #[test]
    fn end_to_end_command_workflow_and_cycle_rejection() {
        let rfm = Retrofactorymanager::default();
        let src = console_source();

        let out = rfm
            .state
            .execute_command(
                &src,
                &make_inv(
                    &["rfm", "new"],
                    vec![("name", CommandArgumentValue::String("sorter".into()))],
                ),
            )
            .unwrap();
        assert!(out.contains("sorter"));

        rfm.state.execute_command(
            &src,
            &make_inv(
                &["rfm", "add", "timer"],
                vec![("ticks", CommandArgumentValue::Integer(20))],
            ),
        );
        rfm.state.execute_command(
            &src,
            &make_inv(
                &["rfm", "add", "input"],
                vec![("label", CommandArgumentValue::String("chests".into()))],
            ),
        );
        rfm.state.execute_command(
            &src,
            &make_inv(
                &["rfm", "add", "output"],
                vec![("label", CommandArgumentValue::String("furnace".into()))],
            ),
        );

        let c1 = rfm
            .state
            .execute_command(
                &src,
                &make_inv(
                    &["rfm", "connect"],
                    vec![
                        ("from_index", CommandArgumentValue::Integer(1)),
                        ("pin", CommandArgumentValue::String("exec".into())),
                        ("to_index", CommandArgumentValue::Integer(2)),
                    ],
                ),
            )
            .unwrap();
        assert!(c1.contains("Connected #1"));

        let c2 = rfm
            .state
            .execute_command(
                &src,
                &make_inv(
                    &["rfm", "connect"],
                    vec![
                        ("from_index", CommandArgumentValue::Integer(2)),
                        ("pin", CommandArgumentValue::String("exec".into())),
                        ("to_index", CommandArgumentValue::Integer(3)),
                    ],
                ),
            )
            .unwrap();
        assert!(c2.contains("Connected #2"));

        let cycle = rfm
            .state
            .execute_command(
                &src,
                &make_inv(
                    &["rfm", "connect"],
                    vec![
                        ("from_index", CommandArgumentValue::Integer(3)),
                        ("pin", CommandArgumentValue::String("exec".into())),
                        ("to_index", CommandArgumentValue::Integer(2)),
                    ],
                ),
            )
            .unwrap();
        assert!(cycle.contains("loop"));

        let generated = rfm
            .state
            .execute_command(&src, &make_inv(&["rfm", "generate"], vec![]))
            .unwrap();
        assert!(generated.contains("NAME \"sorter\""));
        assert!(generated.contains("EVERY 20 TICKS DO"));
        assert!(generated.contains("INPUT FROM chests"));
        assert!(generated.contains("OUTPUT TO furnace"));

        let embed = rfm
            .state
            .execute_command(&src, &make_inv(&["rfm", "embed"], vec![]))
            .unwrap();
        assert!(embed.contains(rules::GRAPH_MARKER));

        let payload = embed.strip_prefix("[RFM] Embedded:\n").unwrap().to_string();
        let imp = rfm
            .state
            .execute_command(
                &src,
                &make_inv(
                    &["rfm", "import"],
                    vec![("sfml", CommandArgumentValue::String(payload))],
                ),
            )
            .unwrap();
        assert!(imp.contains("Imported 3 nodes (lossless)"));

        let val = rfm
            .state
            .execute_command(&src, &make_inv(&["rfm", "validate"], vec![]))
            .unwrap();
        assert!(val.contains("Validation OK"));
    }

    #[test]
    fn undo_redo_snap_and_editor_switching_work() {
        let rfm = Retrofactorymanager::default();
        let src = console_source();

        rfm.state.execute_command(
            &src,
            &make_inv(
                &["rfm", "add", "timer"],
                vec![("ticks", CommandArgumentValue::Integer(10))],
            ),
        );
        let warn = rfm
            .state
            .execute_command(&src, &make_inv(&["rfm", "validate"], vec![]))
            .unwrap();
        assert!(warn.contains("WARN"));
        assert!(warn.contains("20 tick"));

        let undone = rfm
            .state
            .execute_command(&src, &make_inv(&["rfm", "undo"], vec![]))
            .unwrap();
        assert!(undone.contains("0 nodes"));

        let redone = rfm
            .state
            .execute_command(&src, &make_inv(&["rfm", "redo"], vec![]))
            .unwrap();
        assert!(redone.contains("1 nodes"));

        let snap = rfm
            .state
            .execute_command(
                &src,
                &make_inv(
                    &["rfm", "snap"],
                    vec![("enabled", CommandArgumentValue::Boolean(false))],
                ),
            )
            .unwrap();
        assert!(snap.contains("Off"));

        let ed = rfm
            .state
            .execute_command(
                &src,
                &make_inv(
                    &["rfm", "editor"],
                    vec![("editor", CommandArgumentValue::String("sfm:v2".into()))],
                ),
            )
            .unwrap();
        assert!(ed.contains("setBlueprintAsDefaultEditor=false"));

        assert!(
            rfm.state
                .execute_command(&src, &make_inv(&["say", "hi"], vec![]))
                .is_none()
        );
    }

    #[test]
    fn run_mod_command_cancels_on_rfm_and_continues_otherwise() {
        let entries = vec![ModEntry::new(
            "retrofactorymanager",
            Box::new(Retrofactorymanager::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let rfm = Retrofactorymanager::default();
            let src = console_source();

            let ours = make_inv(&["rfm", "status"], vec![]);
            let mut ev = RunModCommandEvent {
                source: &src,
                command: &ours,
                cancelled: false,
            };
            assert_eq!(rfm.run_mod_command(&mut host, &mut ev), Flow::Cancel);

            let other = make_inv(&["minecraft:help"], vec![]);
            let mut ev2 = RunModCommandEvent {
                source: &src,
                command: &other,
                cancelled: false,
            };
            assert_eq!(rfm.run_mod_command(&mut host, &mut ev2), Flow::Continue);
        });
    }
}
