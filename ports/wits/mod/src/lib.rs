//! Horizon port of Wits (`wits`).
//!
//! Pure rules live in `rules.rs` (zero Horizon types); Horizon host glue lives in `game.rs`.

pub mod rules;
mod game;

use mod_api::*;

/// Wits mod entry point implementing Horizon server command hooks.
#[derive(Default)]
pub struct Wits;

#[mod_api::horizon_mod]
impl Hooks for Wits {
    fn register(&self, _r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.extend(game::command_specs());
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        game::handle_command(host, event.source, event.command)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::prelude::PlayersHost;
    use mod_api::testing::{self, FakeHost};
    use std::collections::HashMap;

    struct TestLevels {
        levels: Vec<LevelRef>,
    }

    impl Levels for TestLevels {
        fn list_levels(&self) -> Vec<LevelRef> {
            self.levels.clone()
        }
    }

    struct TestHost {
        inner: FakeHost,
        levels: TestLevels,
        structures: HashMap<(DimensionKey, [i32; 3]), Option<Vec<StructureAt>>>,
        entity_block_positions: HashMap<u32, [i32; 3]>,
        failures: Vec<Text>,
    }

    impl TestHost {
        fn new() -> Self {
            let inner = FakeHost::new();
            let overworld = inner.level.level();
            Self {
                inner,
                levels: TestLevels {
                    levels: vec![overworld],
                },
                structures: HashMap::new(),
                entity_block_positions: HashMap::new(),
                failures: Vec::new(),
            }
        }

        fn add_level(&mut self, level: LevelRef) {
            if !self.levels.levels.contains(&level) {
                self.levels.levels.push(level);
            }
        }

        fn set_structures(
            &mut self,
            dim: DimensionKey,
            pos: [i32; 3],
            value: Option<Vec<StructureAt>>,
        ) {
            self.structures.insert((dim, pos), value);
        }

        fn join_player_at(&mut self, uuid: u128, entity: u32, pos: [i32; 3]) -> PlayerRef {
            self.inner.join(uuid, entity);
            self.entity_block_positions.insert(entity, pos);
            self.inner.player(uuid).expect("player joined")
        }
    }

    impl Host for TestHost {
        fn backend(&self) -> Option<BackendRef<'_>> {
            use mod_api::__private::game::BackendRefOf;
            Some(BackendRef::of(self))
        }
    }
    impl prelude::PlayersHost for TestHost {
        fn item_cooldown_group(&self, stack: &ItemStack) -> String {
            self.inner.item_cooldown_group(stack)
        }
        fn player(&self, uuid: u128) -> Option<PlayerRef> {
            self.inner.player(uuid)
        }
        fn acting_player(&self) -> Option<PlayerRef> {
            self.inner.acting_player()
        }
    }
    impl prelude::LevelsHost for TestHost {
        fn is_loaded(&self, id: &str) -> bool {
            self.inner.is_loaded(id)
        }
        fn chunk(&self, level: LevelRef, pos: [i32; 2]) -> Option<ChunkRef> {
            self.inner.chunk(level, pos)
        }
    }
    mod_api::impl_host_areas!(TestHost, except(levels, players));

    impl ServerHost for TestHost {
        fn backend_mut(&mut self) -> Option<BackendMutRef<'_>> {
            use mod_api::__private::game::BackendMutRefOf;
            Some(BackendMutRef::of(self))
        }
    }
    impl prelude::PlayersServerHost for TestHost {
        fn mod_command_fail(&mut self, message: Text) -> Result<bool, TextFormError> {
            message.validate_depth()?;
            self.failures.push(message);
            Ok(true)
        }
    }
    impl prelude::ServicesServerHost for TestHost {
        fn commands(&mut self) -> &mut dyn Commands {
            &mut self.inner.commands
        }
        fn levels(&self) -> &dyn Levels {
            &self.levels
        }
        fn messages(&self) -> &dyn Messages {
            &self.inner.messages
        }
        fn players(&self) -> &dyn Players {
            &self.inner.players
        }
    }
    mod_api::impl_server_host_areas!(TestHost, except(players, services));

    impl Backend for TestHost {}
    impl prelude::LevelsBackend for TestHost {
        fn level_in_place(&self, level: LevelRef) -> bool {
            self.inner.level_in_place(level)
        }
        fn level_structures_at(&self, level: LevelRef, pos: [i32; 3]) -> Option<Vec<StructureAt>> {
            self.structures
                .get(&(level.dimension(), pos))
                .cloned()
                .flatten()
        }
    }
    impl prelude::EntitiesBackend for TestHost {
        fn entity_block_position(&self, entity: EntityRef) -> Option<[i32; 3]> {
            self.entity_block_positions.get(&entity.id()).copied()
        }
    }
    mod_api::impl_backend_areas!(TestHost, except(entities, levels));

    impl BackendMut for TestHost {}
    mod_api::impl_backend_mut_areas!(TestHost, except());
    impl prelude::LevelsClientBackend for TestHost {}

    fn with_wits<R>(f: impl FnOnce(&Wits) -> R) -> R {
        let entries = vec![ModEntry::new("wits", Box::new(Wits::default()))];
        let wits = Wits::default();
        testing::with_mods(entries.into(), || f(&wits))
    }

    fn run_cmd(
        wits: &Wits,
        host: &mut TestHost,
        source: &CommandSource,
        command: &CommandInvocation,
    ) -> Flow {
        let mut event = RunModCommandEvent {
            source,
            command,
            cancelled: false,
        };
        wits.run_mod_command(host, &mut event)
    }

    #[test]
    fn registers_both_commands_with_expected_permissions() {
        with_wits(|wits| {
            let mut host = TestHost::new();
            let mut commands = Vec::new();
            let mut event = RegisterCommandsEvent {
                commands: &mut commands,
            };
            wits.register_commands(&mut host, &mut event);
            assert_eq!(commands.len(), 2);
            assert_eq!(commands[0].usage, "wits");
            assert_eq!(commands[0].level, 0);
            assert_eq!(commands[1].usage, "witsop <dimension:dimension> <location:vec3>");
            assert_eq!(commands[1].level, 2);
        });
    }

    #[test]
    fn ignores_unrelated_commands() {
        with_wits(|wits| {
            let mut host = TestHost::new();
            let overworld = host.levels.levels[0].dimension();
            let source = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };
            let inv = CommandInvocation::new(vec!["other".into()], vec![], overworld, [0.0; 3]);
            let flow = run_cmd(wits, &mut host, &source, &inv);
            assert_eq!(flow, Flow::Continue);
            assert!(host.inner.commands.feedback.is_empty());
            assert!(host.failures.is_empty());
        });
    }

    #[test]
    fn wits_player_reports_no_structures_without_broadcast() {
        with_wits(|wits| {
            let mut host = TestHost::new();
            let overworld = host.levels.levels[0].dimension();
            let player = host.join_player_at(1, 10, [100, 64, -50]);
            host.set_structures(overworld, [100, 64, -50], Some(vec![]));

            let source = CommandSource::Player {
                player,
                permission: PermissionLevel::All,
            };
            let inv = CommandInvocation::new(
                vec!["wits".into()],
                vec![],
                overworld,
                [100.5, 64.0, -49.5],
            )
            .with_player(player);
            let flow = run_cmd(wits, &mut host, &source, &inv);

            assert_eq!(flow, Flow::Cancel);
            assert_eq!(host.inner.commands.feedback.len(), 1);
            assert_eq!(
                host.inner.commands.feedback[0].plain(),
                "There's no structures at your location."
            );
            assert_eq!(host.inner.commands.feedback_broadcast, vec![false]);
        });
    }

    #[test]
    fn wits_player_lists_gold_copyable_structures_in_box_only() {
        with_wits(|wits| {
            let mut host = TestHost::new();
            let overworld = host.levels.levels[0].dimension();
            let player = host.join_player_at(2, 20, [10, 70, 20]);
            host.set_structures(
                overworld,
                [10, 70, 20],
                Some(vec![
                    StructureAt::new("minecraft:village_plains".into(), true, false),
                    StructureAt::new("minecraft:shipwreck".into(), false, true),
                    StructureAt::new("minecraft:ruined_portal".into(), true, true),
                ]),
            );

            let source = CommandSource::Player {
                player,
                permission: PermissionLevel::All,
            };
            let inv = CommandInvocation::new(
                vec!["wits".into()],
                vec![],
                overworld,
                [10.2, 70.0, 20.8],
            )
            .with_player(player);
            let flow = run_cmd(wits, &mut host, &source, &inv);

            assert_eq!(flow, Flow::Cancel);
            assert_eq!(host.inner.commands.feedback_broadcast, vec![false]);
            let text = &host.inner.commands.feedback[0];
            assert_eq!(
                text.plain(),
                "Structure(s) at your location:\n - minecraft:village_plains\n - minecraft:ruined_portal"
            );
            // Verify gold color, copy-to-clipboard click event, hover tooltip, and insertion.
            let first_entry = &text.children[2];
            assert_eq!(first_entry.style.color.as_deref(), Some("gold"));
            assert_eq!(
                first_entry.style.click,
                Some(text::TextClick::CopyToClipboard("minecraft:village_plains".into()))
            );
            assert_eq!(
                first_entry.style.insertion.as_deref(),
                Some("minecraft:village_plains")
            );
            assert!(matches!(first_entry.style.hover, Some(TextHover::Text(_))));
        });
    }

    #[test]
    fn wits_console_queries_origin_and_broadcasts() {
        with_wits(|wits| {
            let mut host = TestHost::new();
            let overworld = host.levels.levels[0].dimension();
            host.set_structures(
                overworld,
                [0, 0, 0],
                Some(vec![StructureAt::new("minecraft:stronghold".into(), true, true)]),
            );

            let source = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };
            let inv = CommandInvocation::new(
                vec!["wits".into()],
                vec![],
                overworld,
                [999.0, 100.0, 999.0],
            );
            let flow = run_cmd(wits, &mut host, &source, &inv);

            assert_eq!(flow, Flow::Cancel);
            assert_eq!(host.inner.commands.feedback_broadcast, vec![true]);
            assert_eq!(
                host.inner.commands.feedback[0].plain(),
                "Structure(s) at your location:\n - minecraft:stronghold"
            );
        });
    }

    #[test]
    fn wits_unloaded_chunk_fails_honestly() {
        with_wits(|wits| {
            let mut host = TestHost::new();
            let overworld = host.levels.levels[0].dimension();
            let player = host.join_player_at(3, 30, [5000, 64, 5000]);
            host.set_structures(overworld, [5000, 64, 5000], None);

            let source = CommandSource::Player {
                player,
                permission: PermissionLevel::All,
            };
            let inv = CommandInvocation::new(
                vec!["wits".into()],
                vec![],
                overworld,
                [5000.0, 64.0, 5000.0],
            )
            .with_player(player);
            let flow = run_cmd(wits, &mut host, &source, &inv);

            assert_eq!(flow, Flow::Cancel);
            assert!(host.inner.commands.feedback.is_empty());
            assert_eq!(host.failures.len(), 1);
            assert!(host.failures[0].plain().contains("chunk not loaded"));
        });
    }

    #[test]
    fn witsop_queries_target_dimension_and_floored_coords() {
        with_wits(|wits| {
            let mut host = TestHost::new();
            let overworld = host.levels.levels[0].dimension();
            let nether_level = testing::FakeLevel::new("minecraft:the_nether").level();
            host.add_level(nether_level);
            host.set_structures(
                nether_level.dimension(),
                [12, 64, -1],
                Some(vec![StructureAt::new("minecraft:fortress".into(), true, false)]),
            );

            let player = host.join_player_at(4, 40, [0, 64, 0]);
            let source = CommandSource::Player {
                player,
                permission: PermissionLevel::Gamemasters,
            };
            let inv = CommandInvocation::new(
                vec!["witsop".into()],
                vec![
                    CommandArgument::new(
                        "dimension".into(),
                        CommandArgumentValue::Dimension(nether_level),
                    ),
                    CommandArgument::new(
                        "location".into(),
                        CommandArgumentValue::Vec3([12.9, 64.0, -0.2]),
                    ),
                ],
                overworld,
                [0.0, 64.0, 0.0],
            )
            .with_player(player);
            let flow = run_cmd(wits, &mut host, &source, &inv);

            assert_eq!(flow, Flow::Cancel);
            assert_eq!(host.inner.commands.feedback_broadcast, vec![false]);
            assert_eq!(
                host.inner.commands.feedback[0].plain(),
                "Structure(s) at 12, 64, -1:\n - minecraft:fortress"
            );
        });
    }

    #[test]
    fn witsop_console_empty_broadcasts_exact_message() {
        with_wits(|wits| {
            let mut host = TestHost::new();
            let overworld_level = host.levels.levels[0];
            host.set_structures(overworld_level.dimension(), [0, 64, 0], Some(vec![]));

            let source = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };
            let inv = CommandInvocation::new(
                vec!["witsop".into()],
                vec![
                    CommandArgument::new(
                        "dimension".into(),
                        CommandArgumentValue::Dimension(overworld_level),
                    ),
                    CommandArgument::new(
                        "location".into(),
                        CommandArgumentValue::Vec3([0.5, 64.0, 0.5]),
                    ),
                ],
                overworld_level.dimension(),
                [0.0; 3],
            );
            let flow = run_cmd(wits, &mut host, &source, &inv);

            assert_eq!(flow, Flow::Cancel);
            assert_eq!(host.inner.commands.feedback_broadcast, vec![true]);
            assert_eq!(
                host.inner.commands.feedback[0].plain(),
                "There's no structures at the location."
            );
        });
    }
}
