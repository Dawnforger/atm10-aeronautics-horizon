//! Horizon port of Rechiseled: Chipped (`rechiseled_chipped`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, tested in `tests/logic`).
//! Horizon host glue and commands live here and in `game.rs`.
//!
//! Asset policy: `ARR_USE_JAR`. No upstream files are copied into `mod/` or `.hmod`.
//! `horizon-mod.toml` declares an external `[[jar]]` passive data layer taking
//! `data/rechiseled_chipped/chiseling_recipes` (275 `rechiseled:chiseling` JSON files).

pub mod rules;
mod game;

use game::SyncSnapshot;
use mod_api::*;
use rules::{ChiselingIndex, ScrollState};
use std::sync::{Mutex, MutexGuard};

/// Server command usages registered by this mod.
pub const COMMANDS: [&str; 4] = [
    "rechiseled_chipped status",
    "rechiseled_chipped lookup <item:item>",
    "rechiseled_chipped check <from:item> <to:item>",
    "rechiseled_chipped list <page:integer(1,1000)>",
];

/// Shared mod state across hooks.
#[derive(Default)]
pub struct State {
    index: Mutex<ChiselingIndex>,
    sync: Mutex<SyncSnapshot>,
    scroll: Mutex<ScrollState>,
}

impl State {
    fn lock_index(&self) -> MutexGuard<'_, ChiselingIndex> {
        self.index.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn lock_sync(&self) -> MutexGuard<'_, SyncSnapshot> {
        self.sync.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn lock_scroll(&self) -> MutexGuard<'_, ScrollState> {
        self.scroll.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn refresh(&self, host: &dyn Host) {
        let mut idx = self.lock_index();
        let snap = game::sync_from_host(host, &mut idx);
        *self.lock_sync() = snap;
    }
}

#[derive(Default)]
pub struct RechiseledChipped {
    state: State,
}

impl RechiseledChipped {
    /// Execute a parsed command invocation, returning `Some(line)` if handled.
    pub fn handle_command(
        &self,
        host: &dyn Host,
        command: &CommandInvocation,
    ) -> Option<String> {
        let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
        match words.as_slice() {
            ["rechiseled_chipped", "status"] => {
                let snap = self.state.lock_sync().clone();
                Some(game::format_status(&snap))
            }
            ["rechiseled_chipped", "lookup"] => {
                let Some(CommandArgumentValue::Item(stack)) = command.argument("item") else {
                    return Some("rechiseled_chipped: missing <item> argument".into());
                };
                let id = game::item_arg_id(host, stack);
                let idx = self.state.lock_index();
                Some(game::format_lookup(&id, &idx))
            }
            ["rechiseled_chipped", "check"] => {
                let (Some(CommandArgumentValue::Item(from)), Some(CommandArgumentValue::Item(to))) =
                    (command.argument("from"), command.argument("to"))
                else {
                    return Some("rechiseled_chipped: missing <from> or <to> argument".into());
                };
                let from_id = game::item_arg_id(host, from);
                let to_id = game::item_arg_id(host, to);
                let idx = self.state.lock_index();
                Some(game::format_check(&from_id, &to_id, &idx))
            }
            ["rechiseled_chipped", "list"] => {
                let page = match command.argument("page") {
                    Some(CommandArgumentValue::Integer(p)) if *p >= 1 => *p as usize,
                    _ => 1,
                };
                let idx = self.state.lock_index();
                Some(game::format_list(page, &idx))
            }
            _ => None,
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for RechiseledChipped {
    fn register(&self, _r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        // Intentionally does NOT register `rechiseled:chiseling` because that recipe type
        // belongs to the `rechiseled` namespace. When `rechiseled` is loaded, we read its
        // merged `rechiseled:chiseling` recipes via `host.recipes_of_type`.
        let mut scroll = self.state.lock_scroll();
        *scroll = ScrollState::new(9, 4, 0);
    }

    fn level_load(&self, host: &mut dyn ServerHost, _event: &mut LevelLoadEvent<'_>) {
        self.state.refresh(&*host);
    }

    fn tags_updated(&self, host: HostSide, _event: &mut TagsUpdatedEvent) {
        if let HostSide::Server(server) = host {
            self.state.refresh(&*server);
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let Some(line) = self.handle_command(&*host, event.command) else {
            return Flow::Continue;
        };
        game::feedback(host, line);
        Flow::Cancel
    }

    fn screen_mouse_scrolled_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        // Track clean-room scroll offset when a wheel event fires; never swallow the event
        // because Horizon does not expose Rechiseled's client widget tree for cross-mod injection.
        let dy = event.scroll[1];
        if dy != 0.0 {
            let step = if dy > 0.0 { -1 } else { 1 };
            self.state.lock_scroll().scroll_by(step);
        }
        Flow::Continue
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::prelude::ItemsHost;
    use mod_api::testing::{self, FakeHost};

    fn console_source() -> CommandSource {
        CommandSource::Console {
            permission: PermissionLevel::Admins,
        }
    }

    fn make_invocation(literals: &[&str], arguments: Vec<CommandArgument>) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_owned()).collect(),
            arguments,
            DimensionKey::OVERWORLD,
            [0.0; 3],
        )
    }

    #[test]
    fn registers_cleanly_and_pushes_all_commands() {
        let entries = vec![ModEntry::new(
            "rechiseled_chipped",
            Box::new(RechiseledChipped::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mod_impl = RechiseledChipped::default();
            let mut host = FakeHost::new();
            let mut cmds = Vec::new();
            let mut event = RegisterCommandsEvent { commands: &mut cmds };
            mod_impl.register_commands(&mut host, &mut event);
            let usages: Vec<&str> = cmds.iter().map(|c| c.usage.as_str()).collect();
            assert_eq!(usages, COMMANDS);
        });
    }

    #[test]
    fn status_command_reports_feedback_on_fake_host() {
        let entries = vec![ModEntry::new(
            "rechiseled_chipped",
            Box::new(RechiseledChipped::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mod_impl = RechiseledChipped::default();
            let mut host = FakeHost::new();
            let inv = make_invocation(&["rechiseled_chipped", "status"], Vec::new());
            let src = console_source();
            let mut event = RunModCommandEvent {
                source: &src,
                command: &inv,
                cancelled: false,
            };
            let flow = mod_impl.run_mod_command(&mut host, &mut event);
            assert_eq!(flow, Flow::Cancel);
            assert_eq!(host.commands.feedback.len(), 1);
            let msg = format!("{:?}", host.commands.feedback[0]);
            assert!(msg.contains("rechiseled_chipped"), "msg={msg}");
            assert!(msg.contains("275"), "msg={msg}");
            assert!(msg.contains("6865"), "msg={msg}");
        });
    }

    #[test]
    fn lookup_check_and_list_commands_use_indexed_recipes() {
        let entries = vec![ModEntry::new(
            "rechiseled_chipped",
            Box::new(RechiseledChipped::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mod_impl = RechiseledChipped::default();
            let mut host = FakeHost::new();
            host.registries
                .resolve_items([
                    Identifier::parse("minecraft:acacia_planks").unwrap(),
                    Identifier::parse("chipped:boxed_acacia_planks").unwrap(),
                    Identifier::parse("minecraft:stone").unwrap(),
                ])
                .unwrap();

            // Seed the in-memory index directly to simulate loaded recipes.
            {
                let mut idx = mod_impl.state.lock_index();
                idx.insert_recipe(
                    rules::parse_chiseling_recipe_json(
                        "rechiseled_chipped:acacia_planks",
                        r#"{"type":"rechiseled:chiseling","entries":[{"item":"minecraft:acacia_planks"},{"item":"chipped:boxed_acacia_planks"}],"overwrite":false}"#,
                    )
                    .unwrap(),
                );
            }

            let src = console_source();

            // lookup
            let acacia = host
                .item_key(&Identifier::parse("minecraft:acacia_planks").unwrap())
                .unwrap();
            let lookup_inv = make_invocation(
                &["rechiseled_chipped", "lookup"],
                vec![CommandArgument::new(
                    "item".into(),
                    CommandArgumentValue::Item(ItemStack::new(acacia, 1).unwrap()),
                )],
            );
            let mut ev = RunModCommandEvent {
                source: &src,
                command: &lookup_inv,
                cancelled: false,
            };
            assert_eq!(mod_impl.run_mod_command(&mut host, &mut ev), Flow::Cancel);
            let last = format!("{:?}", host.commands.feedback.last().unwrap());
            assert!(last.contains("chipped:boxed_acacia_planks"), "last={last}");

            // check OK
            let boxed = host
                .item_key(&Identifier::parse("chipped:boxed_acacia_planks").unwrap())
                .unwrap();
            let ok_inv = make_invocation(
                &["rechiseled_chipped", "check"],
                vec![
                    CommandArgument::new(
                        "from".into(),
                        CommandArgumentValue::Item(ItemStack::new(acacia, 1).unwrap()),
                    ),
                    CommandArgument::new(
                        "to".into(),
                        CommandArgumentValue::Item(ItemStack::new(boxed, 1).unwrap()),
                    ),
                ],
            );
            let mut ev = RunModCommandEvent {
                source: &src,
                command: &ok_inv,
                cancelled: false,
            };
            assert_eq!(mod_impl.run_mod_command(&mut host, &mut ev), Flow::Cancel);
            let last = format!("{:?}", host.commands.feedback.last().unwrap());
            assert!(last.contains("OK"), "last={last}");

            // check NO
            let stone = host
                .item_key(&Identifier::parse("minecraft:stone").unwrap())
                .unwrap();
            let no_inv = make_invocation(
                &["rechiseled_chipped", "check"],
                vec![
                    CommandArgument::new(
                        "from".into(),
                        CommandArgumentValue::Item(ItemStack::new(acacia, 1).unwrap()),
                    ),
                    CommandArgument::new(
                        "to".into(),
                        CommandArgumentValue::Item(ItemStack::new(stone, 1).unwrap()),
                    ),
                ],
            );
            let mut ev = RunModCommandEvent {
                source: &src,
                command: &no_inv,
                cancelled: false,
            };
            assert_eq!(mod_impl.run_mod_command(&mut host, &mut ev), Flow::Cancel);
            let last = format!("{:?}", host.commands.feedback.last().unwrap());
            assert!(last.contains("NO shared"), "last={last}");

            // list
            let list_inv = make_invocation(
                &["rechiseled_chipped", "list"],
                vec![CommandArgument::new(
                    "page".into(),
                    CommandArgumentValue::Integer(1),
                )],
            );
            let mut ev = RunModCommandEvent {
                source: &src,
                command: &list_inv,
                cancelled: false,
            };
            assert_eq!(mod_impl.run_mod_command(&mut host, &mut ev), Flow::Cancel);
            let last = format!("{:?}", host.commands.feedback.last().unwrap());
            assert!(last.contains("rechiseled_chipped:acacia_planks"), "last={last}");
        });
    }

    #[test]
    fn unrelated_command_returns_continue() {
        let entries = vec![ModEntry::new(
            "rechiseled_chipped",
            Box::new(RechiseledChipped::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mod_impl = RechiseledChipped::default();
            let mut host = FakeHost::new();
            let inv = make_invocation(&["other_mod", "ping"], Vec::new());
            let src = console_source();
            let mut ev = RunModCommandEvent {
                source: &src,
                command: &inv,
                cancelled: false,
            };
            assert_eq!(mod_impl.run_mod_command(&mut host, &mut ev), Flow::Continue);
            assert!(host.commands.feedback.is_empty());
        });
    }
}
