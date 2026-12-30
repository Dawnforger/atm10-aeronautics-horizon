//! Horizon port of Domum Ornamentum (`domum_ornamentum`).
//!
//! - `catalog.rs`: exact table of all 100 blocks and 82 Architect's Cutter recipes extracted from the jar.
//! - `rules.rs`: pure-Rust domain rules, material texture data, and Architect's Cutter session logic.
//! - `game.rs`: thin Horizon host trait helpers (registry cache, NBT components, inventory transactions).
//! - `lib.rs`: Horizon `Hooks`, `BlockPart`, commands, and client tooltips.

pub mod catalog;
pub mod rules;
mod game;

use mod_api::*;
use rules::{CutterGroup, CutterSession};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Shared runtime state held across Horizon hook calls.
#[derive(Default)]
pub struct State {
    /// Per-player Architect's Cutter session (selected group, recipe cursor, material slots).
    sessions: Mutex<HashMap<u128, CutterSession>>,
}

impl State {
    fn session_snapshot(&self, player: u128) -> CutterSession {
        game::lock(&self.sessions).get(&player).cloned().unwrap_or_default()
    }

    fn update_session<R>(&self, player: u128, f: impl FnOnce(&mut CutterSession) -> R) -> R {
        let mut map = game::lock(&self.sessions);
        let session = map.entry(player).or_default();
        f(session)
    }

    fn drop_session(&self, player: u128) {
        game::lock(&self.sessions).remove(&player);
    }
}

/// Interactive `BlockPart` attached to `domum_ornamentum:architectscutter`.
///
/// - Right-click holding a block item: assigns that block to material slot 0 (or slot 1 when sneaking).
/// - Right-click with empty hand: prints the player's current Architect's Cutter session & quick commands.
#[derive(Clone)]
struct ArchitectsCutterPart(Arc<State>);

impl ArchitectsCutterPart {
    fn interact(&self, host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
        let player = click.player;
        if let Some(held_id) = game::held_item_id(host, player, click.hand) {
            if game::block_exists(host, held_id) {
                let slot = if host
                    .player(player)
                    .and_then(|p| p.entity().is_shift_key_down(host))
                    == Some(true)
                {
                    1
                } else {
                    0
                };
                match self.0.update_session(player, |s| s.set_slot(slot, held_id)) {
                    Ok(norm) => {
                        game::tell(
                            host,
                            player,
                            format!(
                                "[Domum Ornamentum] Set Architect's Cutter slot {slot} to {norm}. Use /do cut <recipe> <count> to craft."
                            ),
                        );
                        return Some(InteractionResult::Success);
                    }
                    Err(err) => {
                        game::tell(host, player, format!("[Domum Ornamentum] {err}"));
                        return Some(InteractionResult::Fail);
                    }
                }
            }
        }
        let status = self.0.session_snapshot(player).format_status();
        game::tell(
            host,
            player,
            format!(
                "[Domum Ornamentum] {status}\nCommands: /do groups | /do list <group> | /do set <slot> <material> | /do cut <recipe> <count>"
            ),
        );
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockPart for ArchitectsCutterPart {
    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        self.interact(host, event.click)
    }

    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        self.interact(host, event.click)
    }
}

/// Commands exposed by the mod (always `<name:id>` for resource ids and `<name:integer>` for integers).
const COMMANDS: [&str; 9] = [
    "do info",
    "do groups",
    "do cutter",
    "do list <group:id>",
    "do recipe <recipe:id>",
    "do variants <block:id>",
    "do set <slot:integer> <material:id>",
    "do clear <slot:integer>",
    "do cut <recipe:id> <count:integer>",
];

fn register_component_types(types: &mut Vec<String>) {
    types.push(rules::TEXTURE_DATA_KEY.to_string());
    types.push(rules::VARIANT_DATA_KEY.to_string());
}

fn register_commands_into(commands: &mut Vec<Command>) {
    for usage in COMMANDS {
        commands.push(Command::new(usage));
    }
}

/// Provide server-side tab completions for `/do` subcommands.
fn collect_tab_completions(event: &mut TabCompleteEvent<'_>) {
    let cmd = event.command.strip_prefix('/').unwrap_or(event.command);
    if !cmd.starts_with("do ") {
        return;
    }
    let start = event.range[0].min(event.command.len());
    let end = event.range[1].min(event.command.len());
    let prefix = if start <= end {
        event.command[start..end].to_ascii_lowercase()
    } else {
        String::new()
    };
    let tokens: Vec<&str> = cmd.split_whitespace().collect();
    let trailing_space = cmd.ends_with(' ');
    let arg_idx = if trailing_space {
        tokens.len()
    } else {
        tokens.len().saturating_sub(1)
    };
    let range = (start, end);
    match (tokens.get(1).copied(), arg_idx) {
        (Some("list"), 2) => {
            for g in CutterGroup::ALL {
                if g.slug().starts_with(&prefix) {
                    event.suggestions.push(Suggestion::new(range, g.slug()));
                }
            }
        }
        (Some("recipe") | Some("cut"), 2) => {
            for r in &rules::CUTTER_RECIPES {
                let short = r.id.split_once(':').map(|(_, p)| p).unwrap_or(r.id);
                if r.id.starts_with(&prefix) || short.starts_with(&prefix) {
                    event.suggestions.push(Suggestion::new(range, r.id));
                }
            }
        }
        (Some("variants"), 2) => {
            for b in &rules::BLOCKS {
                let short = b.id.split_once(':').map(|(_, p)| p).unwrap_or(b.id);
                if b.id.starts_with(&prefix) || short.starts_with(&prefix) {
                    event.suggestions.push(Suggestion::new(range, b.id));
                }
            }
        }
        (Some("set") | Some("clear"), 2) => {
            for slot in ["0", "1"] {
                if slot.starts_with(&prefix) {
                    event.suggestions.push(Suggestion::new(range, slot));
                }
            }
        }
        _ => {}
    }
}

fn arg_id(command: &CommandInvocation, name: &str) -> Option<String> {
    match command.argument(name)? {
        CommandArgumentValue::Id(id) => Some(id.to_string()),
        CommandArgumentValue::String(s) => Some(s.clone()),
        _ => None,
    }
}

fn arg_int(command: &CommandInvocation, name: &str) -> Option<i32> {
    match command.argument(name)? {
        CommandArgumentValue::Integer(n) => Some(*n),
        _ => None,
    }
}

fn execute_command(
    state: &State,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    command: &CommandInvocation,
) -> Option<Text> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"do") {
        return None;
    }

    let player_uuid = match source {
        CommandSource::Player { player, .. } => Some(player.uuid()),
        _ => None,
    };

    let reply = match words.as_slice() {
        ["do", "info"] => format!(
            "[Domum Ornamentum] blocks={} cutter_recipes={} cutter_groups={}",
            rules::BLOCKS.len(),
            rules::CUTTER_RECIPES.len(),
            CutterGroup::ALL.len(),
        ),
        ["do", "groups"] => {
            let parts: Vec<String> = CutterGroup::ALL
                .iter()
                .map(|g| format!("{}({})", g.slug(), rules::group_recipe_count(*g)))
                .collect();
            format!("[Domum Ornamentum] Groups: {}", parts.join(", "))
        }
        ["do", "cutter"] => match player_uuid {
            Some(uid) => format!("[Domum Ornamentum] {}", state.session_snapshot(uid).format_status()),
            None => "[Domum Ornamentum] /do cutter requires a player source.".to_string(),
        },
        ["do", "list"] => {
            let Some(raw_group) = arg_id(command, "group") else {
                return Some(Text::literal("[Domum Ornamentum] Missing group id."));
            };
            let Some(group) = CutterGroup::parse(&raw_group) else {
                return Some(Text::literal(format!(
                    "[Domum Ornamentum] Unknown group '{raw_group}'. Run /do groups."
                )));
            };
            if let Some(uid) = player_uuid {
                state.update_session(uid, |s| s.select_group(group));
            }
            let list = rules::recipes_in_group(group);
            if list.is_empty() {
                format!(
                    "[Domum Ornamentum] Group '{}' has 0 Architect's Cutter recipes (crafted directly).",
                    group.display_name()
                )
            } else {
                let sample: Vec<String> = list.iter().take(12).map(|r| rules::format_recipe_short(r)).collect();
                let more = if list.len() > 12 {
                    format!(" ... (+{} more)", list.len() - 12)
                } else {
                    String::new()
                };
                format!(
                    "[Domum Ornamentum] {} ({}): {}{more}",
                    group.display_name(),
                    list.len(),
                    sample.join("; ")
                )
            }
        }
        ["do", "recipe"] => {
            let Some(raw_id) = arg_id(command, "recipe") else {
                return Some(Text::literal("[Domum Ornamentum] Missing recipe id."));
            };
            let Some(recipe) = rules::find_recipe(&raw_id) else {
                return Some(Text::literal(format!(
                    "[Domum Ornamentum] Unknown Architect's Cutter recipe '{raw_id}'."
                )));
            };
            let spec = rules::find_block(recipe.block_id);
            let slots = spec.map(|b| b.slot_count).unwrap_or(0);
            let defaults = match spec {
                Some(b) if b.slot_count == 2 => format!(
                    "slot0={} slot1={}",
                    b.default_slot0.unwrap_or("-"),
                    b.default_slot1.unwrap_or("-")
                ),
                Some(b) if b.slot_count == 1 => format!("slot0={}", b.default_slot0.unwrap_or("-")),
                _ => "none".to_string(),
            };
            let var = recipe.variant.unwrap_or("default");
            format!(
                "[Domum Ornamentum] Recipe {} -> {} x{} (variant={var}, slots={slots}, defaults: {defaults})",
                recipe.id, recipe.block_id, recipe.count
            )
        }
        ["do", "variants"] => {
            let Some(raw_block) = arg_id(command, "block") else {
                return Some(Text::literal("[Domum Ornamentum] Missing block id."));
            };
            let Some(spec) = rules::find_block(&raw_block) else {
                return Some(Text::literal(format!(
                    "[Domum Ornamentum] Unknown Domum Ornamentum block '{raw_block}'."
                )));
            };
            let vars = rules::variants_for_block(spec.id);
            if vars.is_empty() {
                format!("[Domum Ornamentum] {} has no sub-variants.", spec.id)
            } else {
                format!(
                    "[Domum Ornamentum] {} variants ({}): {}",
                    spec.id,
                    vars.len(),
                    vars.join(", ")
                )
            }
        }
        ["do", "set"] => {
            let Some(uid) = player_uuid else {
                return Some(Text::literal("[Domum Ornamentum] /do set requires a player source."));
            };
            let (Some(slot), Some(raw_mat)) = (arg_int(command, "slot"), arg_id(command, "material")) else {
                return Some(Text::literal("[Domum Ornamentum] Usage: /do set <slot> <material>"));
            };
            let Some(norm_mat) = rules::normalize_id(&raw_mat, "minecraft") else {
                return Some(Text::literal(format!(
                    "[Domum Ornamentum] Invalid material id '{raw_mat}'."
                )));
            };
            if !game::block_exists(host, &norm_mat) {
                return Some(Text::literal(format!(
                    "[Domum Ornamentum] Unknown block '{norm_mat}'."
                )));
            }
            match state.update_session(uid, |s| s.set_slot(slot, &norm_mat)) {
                Ok(saved) => format!("[Domum Ornamentum] Cutter slot {slot} set to {saved}."),
                Err(e) => format!("[Domum Ornamentum] {e}"),
            }
        }
        ["do", "clear"] => {
            let Some(uid) = player_uuid else {
                return Some(Text::literal("[Domum Ornamentum] /do clear requires a player source."));
            };
            let Some(slot) = arg_int(command, "slot") else {
                return Some(Text::literal("[Domum Ornamentum] Usage: /do clear <slot>"));
            };
            match state.update_session(uid, |s| s.clear_slot(slot)) {
                Ok(()) => format!("[Domum Ornamentum] Cleared cutter slot {slot}."),
                Err(e) => format!("[Domum Ornamentum] {e}"),
            }
        }
        ["do", "cut"] => {
            let Some(uid) = player_uuid else {
                return Some(Text::literal("[Domum Ornamentum] /do cut requires a player source."));
            };
            let (Some(raw_recipe), Some(count)) = (arg_id(command, "recipe"), arg_int(command, "count")) else {
                return Some(Text::literal("[Domum Ornamentum] Usage: /do cut <recipe> <count>"));
            };
            let session = state.session_snapshot(uid);
            let plan = match session.plan_craft(&raw_recipe, count, false) {
                Ok(p) => p,
                Err(e) => return Some(Text::literal(format!("[Domum Ornamentum] {e}"))),
            };
            // Enforce upstream material tags when the server has loaded the block tag table.
            if let Some(spec) = rules::find_block(plan.output_block_id) {
                for (slot_idx, (tag_opt, def_opt)) in [
                    (spec.slot0_tag, spec.default_slot0),
                    (spec.slot1_tag, spec.default_slot1),
                ]
                .into_iter()
                .enumerate()
                .take(usize::from(spec.slot_count))
                {
                    if let (Some(tag), Some(def)) = (tag_opt, def_opt)
                        && let Some(mat) = session.slots[slot_idx].as_deref()
                        && game::block_in_tag(host, def, tag) == Some(true)
                        && game::block_in_tag(host, mat, tag) == Some(false)
                    {
                        return Some(Text::literal(format!(
                            "[Domum Ornamentum] Material {mat} is not valid for slot {slot_idx} (requires #{tag})."
                        )));
                    }
                }
            }
            let is_creative = host.player(uid).and_then(|p| p.is_creative(host)) == Some(true);
            if !is_creative {
                for (mat_id, needed) in &plan.materials {
                    let have = game::count_item(host, uid, mat_id);
                    if have < *needed {
                        return Some(Text::literal(format!(
                            "[Domum Ornamentum] Need {needed}x {mat_id} (have {have})."
                        )));
                    }
                }
                for (mat_id, needed) in &plan.materials {
                    if !game::take_item(host, uid, mat_id, *needed) {
                        return Some(Text::literal(format!(
                            "[Domum Ornamentum] Failed to consume {needed}x {mat_id}."
                        )));
                    }
                }
            }
            let Some(mut stack) = game::make_stack(host, plan.output_block_id, plan.output_count) else {
                return Some(Text::literal(format!(
                    "[Domum Ornamentum] Item '{}' is not registered.",
                    plan.output_block_id
                )));
            };
            let encoded = plan.texture_data.encode();
            game::apply_do_components(&mut stack, &encoded, plan.output_variant);
            let _leftover = game::give(host, uid, stack);
            let var_str = plan
                .output_variant
                .map(|v| format!(" ({v})"))
                .unwrap_or_default();
            format!(
                "[Domum Ornamentum] Cut {}x {}{var_str} [{}]",
                plan.output_count,
                plan.output_block_id,
                plan.texture_data.summary()
            )
        }
        _ => return None,
    };
    Some(Text::literal(reply))
}

#[derive(Default)]
pub struct DomumOrnamentum {
    state: Arc<State>,
}

#[mod_api::horizon_mod]
impl Hooks for DomumOrnamentum {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let cutter = r.block_key(rules::ARCHITECTS_CUTTER_ID);
        r.block_part(cutter, ArchitectsCutterPart(self.state.clone()));
    }

    fn component_types(&self, _context: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        register_component_types(event.types);
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        register_commands_into(event.commands);
    }

    fn tab_complete(&self, _host: &mut dyn ServerHost, event: &mut TabCompleteEvent<'_>) {
        collect_tab_completions(event);
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match execute_command(&self.state, host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(line);
                Flow::Cancel
            }
        }
    }

    fn player_logged_out(&self, _host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        self.state.drop_session(event.player);
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        let item_id = game::stack_item_id(host, event.stack);
        if !item_id.starts_with("domum_ornamentum:") {
            return;
        }
        let tex = game::read_texture_data(event.stack);
        let var = game::read_variant(event.stack);
        for line in rules::tooltip_lines_for_block(item_id, tex.as_deref(), var.as_deref()) {
            event.lines.push((Text::literal(line), 0xFFAAAAAA));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn console_source() -> CommandSource {
        CommandSource::Console {
            permission: PermissionLevel::Owners,
        }
    }

    fn cmd(literals: &[&str], args: Vec<(&str, CommandArgumentValue)>) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_string()).collect(),
            args.into_iter()
                .map(|(n, v)| CommandArgument::new(n.to_string(), v))
                .collect(),
            DimensionKey::OVERWORLD,
            [0.0; 3],
        )
    }

    #[test]
    fn registers_components_and_commands_cleanly() {
        let entries = vec![ModEntry::new("domum_ornamentum", Box::new(DomumOrnamentum::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut types = Vec::new();
            register_component_types(&mut types);
            assert!(types.contains(&rules::TEXTURE_DATA_KEY.to_string()));
            assert!(types.contains(&rules::VARIANT_DATA_KEY.to_string()));

            let mut cmds = Vec::new();
            let mut cmd_ev = RegisterCommandsEvent {
                commands: &mut cmds,
            };
            DomumOrnamentum::default().register_commands(&mut host, &mut cmd_ev);
            assert_eq!(cmds.len(), COMMANDS.len());
            assert!(cmds.iter().all(|c| c.level == 0));
        });
    }

    #[test]
    fn command_info_and_groups_return_exact_counts() {
        let entries = vec![ModEntry::new("domum_ornamentum", Box::new(DomumOrnamentum::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let state = State::default();
            let msg = execute_command(&state, &mut host, &console_source(), &cmd(&["do", "info"], vec![]))
                .expect("info reply")
                .plain()
                .to_string();
            assert!(msg.contains("blocks=100"), "got: {msg}");
            assert!(msg.contains("cutter_recipes=82"), "got: {msg}");
            assert!(msg.contains("cutter_groups=11"), "got: {msg}");

            let gmsg = execute_command(&state, &mut host, &console_source(), &cmd(&["do", "groups"], vec![]))
                .expect("groups reply")
                .plain()
                .to_string();
            assert!(gmsg.contains("panel(15)"), "got: {gmsg}");
            assert!(gmsg.contains("post(6)"), "got: {gmsg}");
            assert!(gmsg.contains("light(7)"), "got: {gmsg}");
        });
    }

    #[test]
    fn command_list_recipe_variants_accept_minecraft_defaulted_ids() {
        let entries = vec![ModEntry::new("domum_ornamentum", Box::new(DomumOrnamentum::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let state = State::default();

            // Horizon's `<name:id>` parses bare `post` as `minecraft:post`.
            let list_cmd = cmd(
                &["do", "list"],
                vec![("group", CommandArgumentValue::Id(Identifier::parse("minecraft:post").unwrap()))],
            );
            let lmsg = execute_command(&state, &mut host, &console_source(), &list_cmd)
                .expect("list reply")
                .plain()
                .to_string();
            assert!(lmsg.contains("Posts (6)"), "got: {lmsg}");

            let recipe_cmd = cmd(
                &["do", "recipe"],
                vec![("recipe", CommandArgumentValue::Id(Identifier::parse("minecraft:panel_boss").unwrap()))],
            );
            let rmsg = execute_command(&state, &mut host, &console_source(), &recipe_cmd)
                .expect("recipe reply")
                .plain()
                .to_string();
            assert!(rmsg.contains("domum_ornamentum:panel x4"), "got: {rmsg}");
            assert!(rmsg.contains("variant=boss"), "got: {rmsg}");

            let var_cmd = cmd(
                &["do", "variants"],
                vec![("block", CommandArgumentValue::Id(Identifier::parse("domum_ornamentum:fancy_door").unwrap()))],
            );
            let vmsg = execute_command(&state, &mut host, &console_source(), &var_cmd)
                .expect("variants reply")
                .plain()
                .to_string();
            assert!(vmsg.contains("creeper"), "got: {vmsg}");
            assert!(vmsg.contains("full"), "got: {vmsg}");
        });
    }

    #[test]
    fn player_only_commands_reject_console_cleanly() {
        let entries = vec![ModEntry::new("domum_ornamentum", Box::new(DomumOrnamentum::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let state = State::default();
            for sub in [
                cmd(&["do", "cutter"], vec![]),
                cmd(
                    &["do", "set"],
                    vec![
                        ("slot", CommandArgumentValue::Integer(0)),
                        ("material", CommandArgumentValue::Id(Identifier::parse("minecraft:oak_planks").unwrap())),
                    ],
                ),
                cmd(&["do", "clear"], vec![("slot", CommandArgumentValue::Integer(0))]),
                cmd(
                    &["do", "cut"],
                    vec![
                        ("recipe", CommandArgumentValue::Id(Identifier::parse("domum_ornamentum:panel_boss").unwrap())),
                        ("count", CommandArgumentValue::Integer(1)),
                    ],
                ),
            ] {
                let msg = execute_command(&state, &mut host, &console_source(), &sub)
                    .expect("reply")
                    .plain()
                    .to_string();
                assert!(msg.contains("requires a player source"), "got: {msg}");
            }
        });
    }

    #[test]
    fn tab_complete_suggests_groups_recipes_blocks_and_slots() {
        let mut suggestions = Vec::new();
        let mut ev = TabCompleteEvent {
            player: 0,
            name: "tester",
            command: "/do list p",
            range: [9, 10],
            suggestions: &mut suggestions,
        };
        collect_tab_completions(&mut ev);
        assert!(suggestions.iter().any(|s| s.text == "panel"));
        assert!(suggestions.iter().any(|s| s.text == "post"));
        assert!(suggestions.iter().any(|s| s.text == "pillar"));
        assert!(suggestions.iter().any(|s| s.text == "paperwall"));

        let mut slot_sug = Vec::new();
        let mut ev2 = TabCompleteEvent {
            player: 0,
            name: "tester",
            command: "/do clear ",
            range: [10, 10],
            suggestions: &mut slot_sug,
        };
        collect_tab_completions(&mut ev2);
        assert_eq!(slot_sug.len(), 2);
    }

    #[test]
    fn session_cleanup_and_unrelated_command() {
        let entries = vec![ModEntry::new("domum_ornamentum", Box::new(DomumOrnamentum::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let state = State::default();
            state.update_session(42, |s| s.set_slot(0, "minecraft:spruce_planks").unwrap());
            assert_eq!(state.session_snapshot(42).slots[0].as_deref(), Some("minecraft:spruce_planks"));
            state.drop_session(42);
            assert!(state.session_snapshot(42).slots[0].is_none());

            let unrelated = cmd(&["say", "hello"], vec![]);
            assert!(execute_command(&state, &mut host, &console_source(), &unrelated).is_none());
        });
    }

    #[test]
    fn command_error_paths_and_no_variant_blocks_behave_cleanly() {
        let entries = vec![ModEntry::new("domum_ornamentum", Box::new(DomumOrnamentum::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let state = State::default();

            let bad_group = cmd(
                &["do", "list"],
                vec![("group", CommandArgumentValue::Id(Identifier::parse("minecraft:nonexistent").unwrap()))],
            );
            let msg = execute_command(&state, &mut host, &console_source(), &bad_group)
                .expect("reply")
                .plain()
                .to_string();
            assert!(msg.contains("Unknown group"), "got: {msg}");

            let bad_recipe = cmd(
                &["do", "recipe"],
                vec![("recipe", CommandArgumentValue::Id(Identifier::parse("domum_ornamentum:nope").unwrap()))],
            );
            let rmsg = execute_command(&state, &mut host, &console_source(), &bad_recipe)
                .expect("reply")
                .plain()
                .to_string();
            assert!(rmsg.contains("Unknown Architect's Cutter recipe"), "got: {rmsg}");

            let no_var = cmd(
                &["do", "variants"],
                vec![("block", CommandArgumentValue::Id(Identifier::parse("domum_ornamentum:beige_bricks").unwrap()))],
            );
            let vmsg = execute_command(&state, &mut host, &console_source(), &no_var)
                .expect("reply")
                .plain()
                .to_string();
            assert!(vmsg.contains("no sub-variants"), "got: {vmsg}");

            let bad_block = cmd(
                &["do", "variants"],
                vec![("block", CommandArgumentValue::Id(Identifier::parse("domum_ornamentum:missing_block").unwrap()))],
            );
            let bmsg = execute_command(&state, &mut host, &console_source(), &bad_block)
                .expect("reply")
                .plain()
                .to_string();
            assert!(bmsg.contains("Unknown Domum Ornamentum block"), "got: {bmsg}");
        });
    }

    #[test]
    fn tab_complete_covers_recipes_and_variants() {
        let mut recipe_sug = Vec::new();
        let mut ev = TabCompleteEvent {
            player: 0,
            name: "tester",
            command: "/do cut panel_b",
            range: [8, 15],
            suggestions: &mut recipe_sug,
        };
        collect_tab_completions(&mut ev);
        assert!(recipe_sug.iter().any(|s| s.text == "domum_ornamentum:panel_boss"));

        let mut var_sug = Vec::new();
        let mut ev2 = TabCompleteEvent {
            player: 0,
            name: "tester",
            command: "/do variants fancy_",
            range: [13, 19],
            suggestions: &mut var_sug,
        };
        collect_tab_completions(&mut ev2);
        assert!(var_sug.iter().any(|s| s.text == "domum_ornamentum:fancy_door"));
        assert!(var_sug.iter().any(|s| s.text == "domum_ornamentum:fancy_trapdoors"));
        assert!(var_sug.iter().any(|s| s.text == "domum_ornamentum:fancy_light"));

        let mut other = Vec::new();
        let mut ev3 = TabCompleteEvent {
            player: 0,
            name: "tester",
            command: "/say hi",
            range: [5, 7],
            suggestions: &mut other,
        };
        collect_tab_completions(&mut ev3);
        assert!(other.is_empty());
    }
}
