//! Horizon port of Connected Glass (`connectedglass`).
//!
//! Pure rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here.
//!
//! Architecture:
//! - All 119 blocks/items (borderless, clear, scratched, tinted_borderless × colorless + 16 dyes,
//!   plus panes for the 3 non-tinted families) are declared via `data/connectedglass/horizon/block/*.json`
//!   copying the matching vanilla glass / stained glass / pane / tinted glass template.
//! - Connected-texture visuals (Fusion `fusion:connecting` + `pieced` layout) and lang/models/textures
//!   come from the player's local jar via `[[jar]]` (client-only external layer; zero ARR assets in `.hmod`).
//! - Colored blocks and panes implement `BlockPart::beacon_color_multiplier` because Horizon's built-in
//!   `beam_color()` only matches `minecraft:`-prefixed stained glass IDs.
//! - The `/connectedglass` command exposes catalog info, type list, and per-block inspection.

pub mod rules;
mod game;

use mod_api::*;

const COMMANDS: [&str; 3] = [
    "connectedglass info",
    "connectedglass list",
    "connectedglass inspect <block:id>",
];

/// Block part supplying the exact vanilla `DyeColor` beacon beam RGB for colored glass & panes.
#[derive(Clone, Copy, Debug)]
struct GlassBeaconPart {
    color_rgb: u32,
}

#[mod_api::horizon_part]
impl BlockPart for GlassBeaconPart {
    fn beacon_color_multiplier(
        &self,
        _host: &dyn Host,
        event: &mut BeaconColorMultiplierEvent<'_>,
    ) {
        *event.color = Some(self.color_rgb & 0xFF_FFFF);
    }
}

#[derive(Default)]
pub struct Connectedglass;

#[mod_api::horizon_mod]
impl Hooks for Connectedglass {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        // Every colored Connected Glass block and pane implements BeaconBeamBlock.
        // Horizon's built-in beam_color() only recognizes `minecraft:` stained glass IDs,
        // so attach a BlockPart returning the exact DyeColor RGB on both client and server.
        for variant in rules::all_variants() {
            if let Some(rgb) = variant.beacon_color_rgb() {
                let key = r.block_key(&variant.full_id());
                r.block_part(key, GlassBeaconPart { color_rgb: rgb });
            }
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match run_command(event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }
}

/// Dispatch `/connectedglass` subcommands. Returns `None` if the command is not ours.
pub(crate) fn run_command(command: &CommandInvocation) -> Option<String> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"connectedglass") {
        return None;
    }
    match words.as_slice() {
        ["connectedglass", "info"] => Some(rules::format_info_line()),
        ["connectedglass", "list"] => {
            let parts: Vec<String> = rules::GlassType::ALL
                .into_iter()
                .map(|t| format!("{} ({})", t.id(), t.variant_count()))
                .collect();
            Some(format!("Connected Glass types: {}", parts.join(", ")))
        }
        ["connectedglass", "inspect"] => {
            let id = match command.argument("block") {
                Some(CommandArgumentValue::Id(id)) => id.to_string(),
                Some(CommandArgumentValue::String(s)) => s.clone(),
                _ => return Some("Usage: /connectedglass inspect <block:id>".to_owned()),
            };
            Some(rules::format_inspect_line(&id))
        }
        _ => None,
    }
}

/// Helper used by tests and diagnostics to touch `game::tell` / `game::set_block` cleanly.
#[allow(dead_code)]
fn _keep_game_helpers(host: &mut dyn ServerHost, player: u128, level: LevelRef) {
    game::tell(host, player, rules::MOD_ID);
    let _ = game::set_block(host, level, [0, 64, 0], "connectedglass:borderless_glass");
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn test_invocation(literals: &[&str], args: Vec<CommandArgument>) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_owned()).collect(),
            args,
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        )
    }

    #[test]
    fn registers_all_112_beacon_beam_parts_on_fake_host() {
        let entries = vec![ModEntry::new(
            rules::MOD_ID,
            Box::new(Connectedglass::default()),
        )];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            let stats = rules::catalog_stats();
            assert_eq!(stats.total_blocks, 119);
            assert_eq!(stats.beacon_beam_blocks, 112);
            assert_eq!(stats.colorless_blocks, 7);
            assert_eq!(stats.panes, 51);
            assert_eq!(stats.tinted_blocks, 17);
        });
    }

    fn fake_block_state() -> BlockState {
        let key = std::sync::Arc::new(std::sync::Mutex::new(None));
        struct Capture(std::sync::Arc<std::sync::Mutex<Option<BlockKey>>>);
        #[mod_api::__subscriptions]
        impl Hooks for Capture {
            fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
                *self.0.lock().unwrap() = Some(r.block_key("connectedglass:borderless_glass_red"));
            }
        }
        let entries = vec![ModEntry::new(rules::MOD_ID, Box::new(Capture(key.clone())))];
        let mut block_key = None;
        testing::with_mods(entries.into(), || {
            let entries = vec![ModEntry::new(rules::MOD_ID, Box::new(Capture(key.clone())))];
            mod_api::__private::part_tests::install_parts_fixture(&entries).unwrap();
            block_key = *key.lock().unwrap();
        });
        BlockState::from(BlockStateRecord::new(block_key.expect("captured block key"), 0))
    }

    #[test]
    fn beacon_part_returns_exact_dye_rgb() {
        let host = FakeHost::new();
        let part = GlassBeaconPart {
            color_rgb: rules::DyeColor::Red.beacon_rgb(),
        };
        let mut color = None;
        let state = fake_block_state();
        let mut event = BeaconColorMultiplierEvent {
            state,
            pos: BlockPos::new(0, 65, 0),
            beacon_pos: BlockPos::new(0, 64, 0),
            color: &mut color,
        };
        part.beacon_color_multiplier(&host, &mut event);
        assert_eq!(color, Some(0xB0_2E26));
    }

    #[test]
    fn beacon_part_overrides_alpha_channel() {
        let host = FakeHost::new();
        let part = GlassBeaconPart {
            color_rgb: 0xFF_3A_B3DA,
        };
        let mut color = Some(0x00_0000);
        let state = fake_block_state();
        let mut event = BeaconColorMultiplierEvent {
            state,
            pos: BlockPos::new(1, 70, 1),
            beacon_pos: BlockPos::new(1, 64, 1),
            color: &mut color,
        };
        part.beacon_color_multiplier(&host, &mut event);
        assert_eq!(color, Some(0x3A_B3DA));
    }

    #[test]
    fn commands_register_with_valid_id_arg_kind() {
        let entries = vec![ModEntry::new(
            rules::MOD_ID,
            Box::new(Connectedglass::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut commands = Vec::new();
            let mut event = RegisterCommandsEvent {
                commands: &mut commands,
            };
            Connectedglass.register_commands(&mut host, &mut event);
            assert_eq!(commands.len(), 3);
            let usages: Vec<&str> = commands.iter().map(|c| c.usage.as_str()).collect();
            assert!(usages.contains(&"connectedglass info"));
            assert!(usages.contains(&"connectedglass list"));
            assert!(usages.contains(&"connectedglass inspect <block:id>"));
        });
    }

    #[test]
    fn run_mod_command_info_list_inspect_via_fake_host() {
        let entries = vec![ModEntry::new(
            rules::MOD_ID,
            Box::new(Connectedglass::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let source = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };

            let info_cmd = test_invocation(&["connectedglass", "info"], vec![]);
            let flow = Connectedglass.run_mod_command(
                &mut host,
                &mut RunModCommandEvent {
                    source: &source,
                    command: &info_cmd,
                    cancelled: false,
                },
            );
            assert_eq!(flow, Flow::Cancel);
            let info = format!("{:?}", host.commands.feedback.last().unwrap());
            assert!(info.contains("4 types"), "got {info}");
            assert!(info.contains("119 blocks"), "got {info}");
            assert!(info.contains("51 panes"), "got {info}");
            assert!(info.contains("17 tinted"), "got {info}");
            assert!(info.contains("112 beacon-tinting"), "got {info}");

            let list_cmd = test_invocation(&["connectedglass", "list"], vec![]);
            let flow = Connectedglass.run_mod_command(
                &mut host,
                &mut RunModCommandEvent {
                    source: &source,
                    command: &list_cmd,
                    cancelled: false,
                },
            );
            assert_eq!(flow, Flow::Cancel);
            let list = format!("{:?}", host.commands.feedback.last().unwrap());
            assert!(list.contains("borderless_glass (34)"), "got {list}");
            assert!(list.contains("clear_glass (34)"), "got {list}");
            assert!(list.contains("scratched_glass (34)"), "got {list}");
            assert!(list.contains("tinted_borderless_glass (17)"), "got {list}");

            let id = Identifier::parse("connectedglass:clear_glass_red_pane").expect("valid id");
            let inspect_cmd = test_invocation(
                &["connectedglass", "inspect"],
                vec![CommandArgument::new(
                    "block".to_owned(),
                    CommandArgumentValue::Id(id),
                )],
            );
            let flow = Connectedglass.run_mod_command(
                &mut host,
                &mut RunModCommandEvent {
                    source: &source,
                    command: &inspect_cmd,
                    cancelled: false,
                },
            );
            assert_eq!(flow, Flow::Cancel);
            let inspect = format!("{:?}", host.commands.feedback.last().unwrap());
            assert!(inspect.contains("minecraft:red_stained_glass_pane"), "got {inspect}");
            assert!(inspect.contains("#B02E26"), "got {inspect}");
            assert!(inspect.contains("silk_touch=true"), "got {inspect}");
            assert!(
                inspect.contains("next_2x2=connectedglass:scratched_glass_red_pane"),
                "got {inspect}"
            );

            let unknown_id = Identifier::parse("connectedglass:nope").expect("valid id");
            let unknown_cmd = test_invocation(
                &["connectedglass", "inspect"],
                vec![CommandArgument::new(
                    "block".to_owned(),
                    CommandArgumentValue::Id(unknown_id),
                )],
            );
            let flow = Connectedglass.run_mod_command(
                &mut host,
                &mut RunModCommandEvent {
                    source: &source,
                    command: &unknown_cmd,
                    cancelled: false,
                },
            );
            assert_eq!(flow, Flow::Cancel);
            let unknown = format!("{:?}", host.commands.feedback.last().unwrap());
            assert!(unknown.contains("unknown block"), "got {unknown}");
        });
    }

    #[test]
    fn run_command_ignores_other_roots() {
        let res = run_command(&test_invocation(&["other", "info"], vec![]));
        assert!(res.is_none());
    }

    #[test]
    fn hook_registration_executes_without_panic() {
        let entries = vec![ModEntry::new(
            rules::MOD_ID,
            Box::new(Connectedglass::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut cmds = Vec::new();
            Connectedglass.register_commands(
                &mut host,
                &mut RegisterCommandsEvent {
                    commands: &mut cmds,
                },
            );
            assert_eq!(cmds.len(), 3);
        });
    }

    #[test]
    fn registrar_accepts_all_112_glass_beacon_parts() {
        let make = || {
            vec![ModEntry::new(
                rules::MOD_ID,
                Box::new(Connectedglass::default()),
            )]
        };
        testing::with_mods(make().into(), || {
            mod_api::__private::part_tests::install_parts_fixture(&make())
                .expect("all 112 GlassBeaconPart registrations should succeed");
        });
    }

    #[test]
    fn beacon_part_matches_all_16_vanilla_dye_colors() {
        let host = FakeHost::new();
        let state = fake_block_state();
        for dye in rules::DyeColor::ALL {
            let part = GlassBeaconPart {
                color_rgb: dye.beacon_rgb(),
            };
            let mut color = None;
            let mut event = BeaconColorMultiplierEvent {
                state,
                pos: BlockPos::new(0, 101, 0),
                beacon_pos: BlockPos::new(0, 100, 0),
                color: &mut color,
            };
            part.beacon_color_multiplier(&host, &mut event);
            assert_eq!(color, Some(dye.beacon_rgb()), "mismatch for {:?}", dye);
        }
    }

    #[test]
    fn inspect_accepts_string_arg_and_handles_missing_arg_and_colorless() {
        let entries = vec![ModEntry::new(
            rules::MOD_ID,
            Box::new(Connectedglass::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let source = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };

            let string_cmd = test_invocation(
                &["connectedglass", "inspect"],
                vec![CommandArgument::new(
                    "block".to_owned(),
                    CommandArgumentValue::String("connectedglass:tinted_borderless_glass_blue".to_owned()),
                )],
            );
            let flow = Connectedglass.run_mod_command(
                &mut host,
                &mut RunModCommandEvent {
                    source: &source,
                    command: &string_cmd,
                    cancelled: false,
                },
            );
            assert_eq!(flow, Flow::Cancel);
            let out = format!("{:?}", host.commands.feedback.last().unwrap());
            assert!(out.contains("light_block=15"), "got {out}");
            assert!(out.contains("#3C44AA"), "got {out}");
            assert!(out.contains("silk_touch=false"), "got {out}");

            let colorless_cmd = test_invocation(
                &["connectedglass", "inspect"],
                vec![CommandArgument::new(
                    "block".to_owned(),
                    CommandArgumentValue::String("connectedglass:borderless_glass".to_owned()),
                )],
            );
            let flow = Connectedglass.run_mod_command(
                &mut host,
                &mut RunModCommandEvent {
                    source: &source,
                    command: &colorless_cmd,
                    cancelled: false,
                },
            );
            assert_eq!(flow, Flow::Cancel);
            let out = format!("{:?}", host.commands.feedback.last().unwrap());
            assert!(out.contains("beacon=none"), "got {out}");
            assert!(out.contains("silk_touch=true"), "got {out}");

            let missing_cmd = test_invocation(&["connectedglass", "inspect"], vec![]);
            let flow = Connectedglass.run_mod_command(
                &mut host,
                &mut RunModCommandEvent {
                    source: &source,
                    command: &missing_cmd,
                    cancelled: false,
                },
            );
            assert_eq!(flow, Flow::Cancel);
            let out = format!("{:?}", host.commands.feedback.last().unwrap());
            assert!(out.contains("Usage: /connectedglass inspect <block:id>"), "got {out}");
        });
    }
}
