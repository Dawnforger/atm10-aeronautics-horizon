//! Horizon port of BotanyTrees (`botanytrees`).
//!
//! Upstream BotanyTrees (LGPL v2.1, Darkhax) is a data addon providing 368
//! `botanypots:block_derived_crop` recipes and matching `minecraft:block` loot tables
//! across 47 mod namespaces. Horizon ships:
//! - Converted 26.4.1 loot tables under `data/botanytrees/loot_table/tree_drops/`
//! - Normalized recipes under `data/botanytrees/recipe/` (for Botany Pots interop)
//! - Pure-Rust catalog, soil compatibility, growth math, and deterministic loot roller
//!   in [`rules`] + generated [`tree_data`]
//! - Read-only diagnostic `/botanytrees` commands for inspecting active trees, soils,
//!   and simulated drops.

pub mod rules;
pub mod tree_data;
mod game;

use mod_api::*;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

/// Server commands registered by BotanyTrees.
pub const COMMANDS: [&str; 7] = [
    "botanytrees status",
    "botanytrees list",
    "botanytrees list <namespace:word>",
    "botanytrees info <tree:id>",
    "botanytrees soils <tree:id>",
    "botanytrees roll <tree:id>",
    "botanytrees roll <tree:id> <tool:word>",
];

/// Native mod state for BotanyTrees.
#[derive(Default)]
pub struct Botanytrees {
    roll_seq: AtomicU64,
    loaded_loot_tables: AtomicUsize,
}

impl Botanytrees {
    /// Handle one parsed `/botanytrees` command invocation against a live `ServerHost`.
    ///
    /// Returns `None` when the command does not belong to this mod, or `Some(Ok(msg))` /
    /// `Some(Err(msg))` with the feedback text to send back to the caller.
    pub fn handle_command(
        &self,
        host: &dyn ServerHost,
        command: &CommandInvocation,
    ) -> Option<Result<String, String>> {
        self.handle_command_with(|block| game::block_exists(host, block), command)
    }

    /// Handle one parsed `/botanytrees` command invocation with an injectable
    /// `bookshelf:block_exists` predicate (used directly in `FakeHost` tests running
    /// outside `ModPhase::World`).
    pub fn handle_command_with(
        &self,
        mut block_exists: impl FnMut(&str) -> bool,
        command: &CommandInvocation,
    ) -> Option<Result<String, String>> {
        let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
        if words.first() != Some(&rules::MOD_ID) {
            return None;
        }
        let result = match words.as_slice() {
            ["botanytrees", "status"] => {
                let stats = rules::catalog_stats(&mut block_exists);
                let tables = self.loaded_loot_tables.load(Ordering::Relaxed);
                let mut line = rules::format_status_line(&stats);
                if tables > 0 {
                    line.push_str(&format!("; server loot tables={tables}"));
                }
                Ok(line)
            }
            ["botanytrees", "list"] => {
                if let Some(CommandArgumentValue::String(ns)) = command.argument("namespace") {
                    let recipes = rules::recipes_for_namespace(ns);
                    Ok(rules::format_namespace_list(ns, &recipes))
                } else {
                    let namespaces = rules::unique_namespaces();
                    Ok(format!(
                        "BotanyTrees namespaces ({}): {}",
                        namespaces.len(),
                        namespaces.join(", ")
                    ))
                }
            }
            ["botanytrees", "info"] => {
                let query = string_arg(command, "tree")?;
                match rules::find_recipe(&query) {
                    Some(recipe) => {
                        let active = block_exists(recipe.block);
                        Ok(rules::format_tree_info(recipe, active))
                    }
                    None => Err(format!("BotanyTrees: unknown tree '{query}'")),
                }
            }
            ["botanytrees", "soils"] => {
                let query = string_arg(command, "tree")?;
                match rules::find_recipe(&query) {
                    Some(recipe) => {
                        let tag = rules::soil_tag(recipe);
                        let soils = rules::vanilla_soils_for_tag(tag);
                        let soil_list = if soils.is_empty() {
                            "(none)".to_string()
                        } else {
                            soils.join(", ")
                        };
                        Ok(format!("{}: soil tag {} -> [{}]", recipe.id, tag, soil_list))
                    }
                    None => Err(format!("BotanyTrees: unknown tree '{query}'")),
                }
            }
            ["botanytrees", "roll"] => {
                let query = string_arg(command, "tree")?;
                let Some(recipe) = rules::find_recipe(&query) else {
                    return Some(Err(format!("BotanyTrees: unknown tree '{query}'")));
                };
                let tool = match command.argument("tool") {
                    None => rules::ToolContext::none(),
                    Some(CommandArgumentValue::String(token)) => match rules::ToolContext::parse(token) {
                        Some(t) => t,
                        None => {
                            return Some(Err(format!(
                                "BotanyTrees: unknown tool '{token}' (expected hand, shears, silk_touch, or both)"
                            )));
                        }
                    },
                    Some(_) => return Some(Err("BotanyTrees: invalid tool argument".into())),
                };
                let seq = self.roll_seq.fetch_add(1, Ordering::Relaxed);
                let seed = seq.wrapping_mul(0x517c_c1b7_2722_0a95) ^ 0x6c62_272e_07bb_0142;
                let drops = rules::roll_tree_drops(recipe, tool, seed);
                Ok(rules::format_drops(recipe, tool, &drops))
            }
            _ => return None,
        };
        Some(result)
    }

    /// Last reported total loot table count observed in `loot_tables_all_loaded`.
    pub fn loaded_loot_tables(&self) -> usize {
        self.loaded_loot_tables.load(Ordering::Relaxed)
    }
}

fn string_arg(command: &CommandInvocation, name: &str) -> Option<String> {
    match command.argument(name) {
        Some(CommandArgumentValue::String(s)) => Some(s.clone()),
        Some(CommandArgumentValue::Id(id)) => Some(id.to_string()),
        _ => None,
    }
}

#[mod_api::horizon_mod]
impl Hooks for Botanytrees {
    fn register(&self, _r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

    fn loot_tables_all_loaded(&self, _host: &mut dyn ServerHost, event: &mut LootTablesAllLoadedEvent) {
        self.loaded_loot_tables.store(event.table_count, Ordering::Relaxed);
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match self.handle_command(&*host, event.command) {
            None => Flow::Continue,
            Some(Ok(line)) => {
                game::reply(host, line);
                Flow::Cancel
            }
            Some(Err(err)) => {
                game::reply_error(host, err);
                Flow::Cancel
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn make_invocation(literals: &[&str], args: &[(&str, &str)]) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_string()).collect(),
            args.iter()
                .map(|(k, v)| {
                    CommandArgument::new(
                        (*k).to_string(),
                        CommandArgumentValue::String((*v).to_string()),
                    )
                })
                .collect(),
            DimensionKey::OVERWORLD,
            [0.0; 3],
        )
    }

    #[test]
    fn registers_all_commands_on_fake_host() {
        let mod_impl = Botanytrees::default();
        let entries = vec![ModEntry::new("botanytrees", Box::new(Botanytrees::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut registered = Vec::new();
            let mut event = RegisterCommandsEvent { commands: &mut registered };
            mod_impl.register_commands(&mut host, &mut event);
            let usages: Vec<&str> = registered.iter().map(|c| c.usage.as_str()).collect();
            assert_eq!(usages, COMMANDS);
            for usage in usages {
                assert!(!usage.starts_with('/'), "command must not have leading '/': {usage}");
            }
        });
    }

    #[test]
    fn id_argument_variant_is_accepted_for_tree_commands() {
        let mod_impl = Botanytrees::default();
        let entries = vec![ModEntry::new("botanytrees", Box::new(Botanytrees::default()))];
        testing::with_mods(entries.into(), || {
            let only_mc = |b: &str| b.starts_with("minecraft:");
            let oak_id = Identifier::parse("minecraft:oak_sapling").unwrap();
            let make_id_cmd = |sub: &str, id: Identifier| {
                CommandInvocation::new(
                    vec!["botanytrees".into(), sub.into()],
                    vec![CommandArgument::new("tree".into(), CommandArgumentValue::Id(id))],
                    DimensionKey::OVERWORLD,
                    [0.0; 3],
                )
            };

            let info = mod_impl
                .handle_command_with(only_mc, &make_id_cmd("info", oak_id.clone()))
                .unwrap()
                .unwrap();
            assert!(info.contains("minecraft/oak [active]"), "{info}");

            let soils = mod_impl
                .handle_command_with(only_mc, &make_id_cmd("soils", oak_id.clone()))
                .unwrap()
                .unwrap();
            assert!(soils.contains("botanypots:soil/dirt"), "{soils}");

            let roll = mod_impl
                .handle_command_with(only_mc, &make_id_cmd("roll", oak_id))
                .unwrap()
                .unwrap();
            assert!(roll.contains("minecraft:oak_log"), "{roll}");
        });
    }

    #[test]
    fn inactive_render_options_all_soil_tags_and_tool_variants() {
        let mod_impl = Botanytrees::default();
        let entries = vec![ModEntry::new("botanytrees", Box::new(Botanytrees::default()))];
        testing::with_mods(entries.into(), || {
            let only_mc = |b: &str| b.starts_with("minecraft:");

            let cradle = mod_impl
                .handle_command_with(
                    only_mc,
                    &make_invocation(&["botanytrees", "info"], &[("tree", "eternal_starlight/cradlewood")]),
                )
                .unwrap()
                .unwrap();
            assert!(cradle.contains("[inactive (block missing)]"), "{cradle}");
            assert!(cradle.contains("rotation=X_180"), "{cradle}");

            let jingle = mod_impl
                .handle_command_with(
                    only_mc,
                    &make_invocation(&["botanytrees", "info"], &[("tree", "eternal_starlight:jinglestem_sapling")]),
                )
                .unwrap()
                .unwrap();
            assert!(jingle.contains("offset=[0, -0.3, 0]"), "{jingle}");
            assert!(jingle.contains("botanypots:soil/water"), "{jingle}");

            let sand = mod_impl
                .handle_command_with(
                    only_mc,
                    &make_invocation(&["botanytrees", "soils"], &[("tree", "biomeswevegone:palm_sapling")]),
                )
                .unwrap()
                .unwrap();
            assert!(sand.contains("botanypots:soil/sand"), "{sand}");
            assert!(sand.contains("minecraft:suspicious_sand"), "{sand}");

            let sculk = mod_impl
                .handle_command_with(
                    only_mc,
                    &make_invocation(&["botanytrees", "soils"], &[("tree", "deeperdarker:echo_sapling")]),
                )
                .unwrap()
                .unwrap();
            assert!(sculk.contains("botanypots:soil/sculk"), "{sculk}");

            let water = mod_impl
                .handle_command_with(
                    only_mc,
                    &make_invocation(&["botanytrees", "soils"], &[("tree", "eternal_starlight:jinglestem_sapling")]),
                )
                .unwrap()
                .unwrap();
            assert!(water.contains("botanypots:soil/water"), "{water}");
            assert!(water.contains("minecraft:water_bucket"), "{water}");

            let golden_silk = mod_impl
                .handle_command_with(
                    only_mc,
                    &make_invocation(
                        &["botanytrees", "roll"],
                        &[("tree", "aether/golden_oak"), ("tool", "silk_touch")],
                    ),
                )
                .unwrap()
                .unwrap();
            assert!(golden_silk.contains("aether:golden_oak_log"), "{golden_silk}");

            let golden_hand = mod_impl
                .handle_command_with(
                    only_mc,
                    &make_invocation(
                        &["botanytrees", "roll"],
                        &[("tree", "aether/golden_oak"), ("tool", "hand")],
                    ),
                )
                .unwrap()
                .unwrap();
            assert!(golden_hand.contains("aether:skyroot_log"), "{golden_hand}");

            let golden_both = mod_impl
                .handle_command_with(
                    only_mc,
                    &make_invocation(
                        &["botanytrees", "roll"],
                        &[("tree", "aether/golden_oak"), ("tool", "both")],
                    ),
                )
                .unwrap()
                .unwrap();
            assert!(golden_both.contains("aether:golden_oak_log"), "{golden_both}");
            assert!(golden_both.contains("aether:golden_oak_leaves"), "{golden_both}");

            let empty_ns = mod_impl
                .handle_command_with(
                    only_mc,
                    &make_invocation(&["botanytrees", "list"], &[("namespace", "does_not_exist")]),
                )
                .unwrap()
                .unwrap();
            assert!(empty_ns.contains("no recipes"), "{empty_ns}");
        });
    }

    #[test]
    fn status_command_reports_exact_catalog_counts() {
        let mod_impl = Botanytrees::default();
        let entries = vec![ModEntry::new("botanytrees", Box::new(Botanytrees::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut loot_evt = LootTablesAllLoadedEvent { reload: false, table_count: 742 };
            mod_impl.loot_tables_all_loaded(&mut host, &mut loot_evt);
            assert_eq!(mod_impl.loaded_loot_tables(), 742);

            let cmd = make_invocation(&["botanytrees", "status"], &[]);
            let out = mod_impl
                .handle_command_with(|b| b.starts_with("minecraft:"), &cmd)
                .expect("handled")
                .expect("ok");
            assert!(out.contains("368 recipes"), "unexpected output: {out}");
            assert!(out.contains("47 namespaces"), "unexpected output: {out}");
            assert!(out.contains("8 active"), "unexpected output: {out}");
            assert!(out.contains("10 custom soils"), "unexpected output: {out}");
            assert!(out.contains("2 render opts"), "unexpected output: {out}");
            assert!(out.contains("server loot tables=742"), "unexpected output: {out}");
        });
    }

    #[test]
    fn list_info_soils_and_roll_commands_work() {
        let mod_impl = Botanytrees::default();
        let entries = vec![ModEntry::new("botanytrees", Box::new(Botanytrees::default()))];
        testing::with_mods(entries.into(), || {
            let only_mc = |b: &str| b.starts_with("minecraft:");

            let list_all = mod_impl
                .handle_command_with(only_mc, &make_invocation(&["botanytrees", "list"], &[]))
                .unwrap()
                .unwrap();
            assert!(list_all.contains("namespaces (47)"), "{list_all}");
            assert!(list_all.contains("minecraft"), "{list_all}");

            let list_mc = mod_impl
                .handle_command_with(
                    only_mc,
                    &make_invocation(&["botanytrees", "list"], &[("namespace", "minecraft")]),
                )
                .unwrap()
                .unwrap();
            assert!(list_mc.contains("[minecraft] (8)"), "{list_mc}");
            assert!(list_mc.contains("mangrove"), "{list_mc}");

            let info = mod_impl
                .handle_command_with(
                    only_mc,
                    &make_invocation(&["botanytrees", "info"], &[("tree", "minecraft:oak_sapling")]),
                )
                .unwrap()
                .unwrap();
            assert!(info.contains("minecraft/oak [active]"), "{info}");
            assert!(info.contains("grow_time=2400 ticks"), "{info}");
            assert!(info.contains("botanypots:soil/dirt"), "{info}");

            let soils = mod_impl
                .handle_command_with(
                    only_mc,
                    &make_invocation(&["botanytrees", "soils"], &[("tree", "allthemodium/ancient")]),
                )
                .unwrap()
                .unwrap();
            assert!(soils.contains("botanypots:soil/nether"), "{soils}");
            assert!(soils.contains("minecraft:netherrack"), "{soils}");

            let roll_shears = mod_impl
                .handle_command_with(
                    only_mc,
                    &make_invocation(
                        &["botanytrees", "roll"],
                        &[("tree", "minecraft:oak_sapling"), ("tool", "shears")],
                    ),
                )
                .unwrap()
                .unwrap();
            assert!(roll_shears.contains("minecraft:oak_log"), "{roll_shears}");
            assert!(roll_shears.contains("minecraft:oak_leaves"), "{roll_shears}");

            let roll_bad_tool = mod_impl
                .handle_command_with(
                    only_mc,
                    &make_invocation(
                        &["botanytrees", "roll"],
                        &[("tree", "minecraft:oak_sapling"), ("tool", "diamond_sword")],
                    ),
                )
                .unwrap();
            assert!(roll_bad_tool.is_err());

            let unknown = mod_impl
                .handle_command_with(
                    only_mc,
                    &make_invocation(&["botanytrees", "info"], &[("tree", "minecraft:not_a_tree")]),
                )
                .unwrap();
            assert!(unknown.is_err());

            let foreign = mod_impl
                .handle_command_with(only_mc, &make_invocation(&["other", "status"], &[]));
            assert!(foreign.is_none());
        });
    }

    #[test]
    fn run_mod_command_routes_feedback_failure_and_continue() {
        let mod_impl = Botanytrees::default();
        let entries = vec![ModEntry::new("botanytrees", Box::new(Botanytrees::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let source = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };

            let ok_cmd = make_invocation(&["botanytrees", "list"], &[("namespace", "minecraft")]);
            let mut ok_evt = RunModCommandEvent {
                source: &source,
                command: &ok_cmd,
                cancelled: false,
            };
            assert!(matches!(mod_impl.run_mod_command(&mut host, &mut ok_evt), Flow::Cancel));
            assert_eq!(host.commands.feedback.len(), 1);
            assert!(host.commands.feedback[0].plain().contains("BotanyTrees [minecraft] (8)"));

            let err_cmd = make_invocation(
                &["botanytrees", "roll"],
                &[("tree", "minecraft:oak_sapling"), ("tool", "invalid")],
            );
            let mut err_evt = RunModCommandEvent {
                source: &source,
                command: &err_cmd,
                cancelled: false,
            };
            assert!(matches!(mod_impl.run_mod_command(&mut host, &mut err_evt), Flow::Cancel));
            assert_eq!(host.commands.failure.len(), 1);
            assert!(host.commands.failure[0].plain().contains("unknown tool"));

            let other_cmd = make_invocation(&["vanilla", "say"], &[]);
            let mut other_evt = RunModCommandEvent {
                source: &source,
                command: &other_cmd,
                cancelled: false,
            };
            assert!(matches!(mod_impl.run_mod_command(&mut host, &mut other_evt), Flow::Continue));
        });
    }
}
