//! Horizon port of Chipped (`chipped`).
//!
//! Clean-room Rust rewrite of Chipped 4.0.2 (asset policy: `CLEAN_ROOM_ORIGINAL`):
//! - Compact Atlas Mode: registers 2,139 blocks (7 workbenches, 2,118 palette variants across
//!   all 277 palettes, 14 wall torches) and all 6 portable workbench items (`alchemy_book`,
//!   `chisel`, `multimeter`, `needles`, `saw`, `watering_can`).
//! - Standalone clean-room 16x16 pixel-art textures, blockstates, models, MC 26.4.1 items/*.json,
//!   and lang/en_us.json synthesized via `tools/generate_cleanroom_assets.py` (zero `[[jar]]`,
//!   zero upstream assets copied).
//! - Emits filtered `data/chipped/tags` + `data/minecraft/tags` containing only registered IDs.
//! - Pure rules live in `rules.rs` and generated metadata in `catalog.rs` (zero Horizon types).

pub mod catalog;
mod game;
pub mod rules;

use mod_api::*;
use std::sync::{Arc, Mutex};

/// Shared runtime state across hooks and parts.
pub struct State {
    pub index: rules::PaletteIndex,
    pub sessions: Mutex<rules::SessionStore>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            index: rules::PaletteIndex::new(),
            sessions: Mutex::new(rules::SessionStore::default()),
        }
    }
}

/// Read a namespaced id argument whether Horizon delivers it as `Id` or `String`.
fn arg_id(command: &CommandInvocation, name: &str) -> Option<String> {
    match command.argument(name) {
        Some(CommandArgumentValue::String(s)) => Some(s.clone()),
        Some(CommandArgumentValue::Id(id)) => Some(id.to_string()),
        _ => None,
    }
}

/// Extract a typed `ChippedCommand` from a Horizon `CommandInvocation`.
fn parse_invocation(command: &CommandInvocation) -> Option<rules::ChippedCommand> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["chipped", "info"] => Some(rules::ChippedCommand::Info),
        ["chipped", "bench"] => Some(rules::ChippedCommand::Bench(arg_id(command, "bench")?)),
        ["chipped", "list"] => {
            let page = match command.argument("page") {
                Some(CommandArgumentValue::Integer(p)) => (*p).max(1) as usize,
                None => 1,
                _ => return None,
            };
            Some(rules::ChippedCommand::List { page })
        }
        ["chipped", "filter"] => match command.argument("query") {
            None => Some(rules::ChippedCommand::ClearFilter),
            Some(CommandArgumentValue::String(q)) if q.trim().is_empty() => {
                Some(rules::ChippedCommand::ClearFilter)
            }
            Some(CommandArgumentValue::String(q)) => {
                Some(rules::ChippedCommand::Filter(q.trim().to_owned()))
            }
            _ => None,
        },
        ["chipped", "convert"] => {
            let target = arg_id(command, "target")?;
            let count = match command.argument("count") {
                None => None,
                Some(CommandArgumentValue::Integer(n)) if *n > 0 => Some(*n as u32),
                _ => return None,
            };
            Some(rules::ChippedCommand::Convert { target, count })
        }
        ["chipped", "replace"] => Some(rules::ChippedCommand::Replace {
            target: arg_id(command, "target")?,
        }),
        ["chipped", "next"] => Some(rules::ChippedCommand::Next),
        ["chipped", "palette"] => Some(rules::ChippedCommand::Palette(arg_id(command, "item")?)),
        ["chipped", "lookup"] => Some(rules::ChippedCommand::Lookup(arg_id(command, "block")?)),
        _ => None,
    }
}

/// Extract the executing player UUID from a `CommandSource`, if any.
fn source_player(source: &CommandSource) -> Option<u128> {
    match source {
        CommandSource::Player { player, .. } => Some(player.uuid()),
        _ => None,
    }
}

impl State {
    fn open_bench_for(&self, host: &mut dyn ServerHost, player: u128, wb_idx: usize) {
        let Some(wb) = rules::workbench_def(wb_idx) else {
            return;
        };
        if let Ok(mut s) = self.sessions.lock() {
            s.open(player, wb_idx);
        }
        let held_summary = match game::main_hand_stack(host, player) {
            Some(stack) if stack.count() > 0 => {
                let held_id = game::stack_id(host, &stack);
                let variants = self.index.variants_for(wb_idx, &held_id, "");
                if variants.is_empty() {
                    format!(
                        "{} has no variants at this bench.",
                        rules::human_name(&held_id)
                    )
                } else {
                    format!(
                        "{} has {} variants! Use /chipped list, /chipped next, or /chipped convert <target:id>.",
                        rules::human_name(&held_id),
                        variants.len()
                    )
                }
            }
            _ => "Hold a convertible block and run /chipped list or /chipped convert <target:id>."
                .into(),
        };
        game::tell(
            host,
            player,
            format!("[Chipped] Opened {}. {}", rules::human_name(wb.id), held_summary),
        );
    }

    fn cycle_next_for(&self, host: &mut dyn ServerHost, player: u128, wb_idx: usize) -> bool {
        let Some(stack) = game::main_hand_stack(host, player) else {
            game::tell(host, player, "[Chipped] Hold a block/item in your main hand.");
            return false;
        };
        let source_id = game::stack_id(host, &stack);
        let Some(next_id) = self.index.next_variant(wb_idx, &source_id) else {
            let wb_name = rules::workbench_def(wb_idx).map(|w| w.id).unwrap_or("workbench");
            game::tell(
                host,
                player,
                format!(
                    "[Chipped] {} has no variants at {}.",
                    rules::human_name(&source_id),
                    rules::human_name(wb_name)
                ),
            );
            return false;
        };
        let count = stack.count();
        let Some(new_stack) = game::make_stack(host, next_id, count) else {
            game::tell(host, player, format!("[Chipped] Unknown item id: {next_id}"));
            return false;
        };
        if game::set_main_hand(host, player, Some(new_stack)) {
            game::tell(
                host,
                player,
                format!(
                    "[Chipped] Converted {}x {} -> {}.",
                    count,
                    rules::human_name(&source_id),
                    rules::human_name(next_id)
                ),
            );
            true
        } else {
            false
        }
    }

    fn execute_command(
        &self,
        host: &mut dyn ServerHost,
        source: &CommandSource,
        command: &CommandInvocation,
    ) -> Option<String> {
        let cmd = parse_invocation(command)?;
        self.execute_parsed_command(host, source_player(source), cmd)
    }

    fn execute_parsed_command(
        &self,
        host: &mut dyn ServerHost,
        player: Option<u128>,
        cmd: rules::ChippedCommand,
    ) -> Option<String> {
        match cmd {
            rules::ChippedCommand::Info => Some(format!(
                "[Chipped] {} blocks, {} palettes, {} workbenches, {} tools, {} indexed items.",
                catalog::BLOCK_COUNT,
                catalog::PALETTE_COUNT,
                catalog::WORKBENCHES.len(),
                catalog::PORTABLE_TOOLS.len(),
                self.index.indexed_item_count()
            )),
            rules::ChippedCommand::Bench(bench_id) => {
                let Some(wb_idx) = rules::workbench_index(&bench_id) else {
                    return Some(format!(
                        "[Chipped] Unknown workbench '{bench_id}'. Valid: alchemy_bench, botanist_workbench, carpenters_table, glassblower, loom_table, mason_table, tinkering_table."
                    ));
                };
                if let Some(uuid) = player {
                    if let Ok(mut s) = self.sessions.lock() {
                        s.open(uuid, wb_idx);
                    }
                }
                let wb_name = rules::workbench_def(wb_idx).unwrap().id;
                Some(format!(
                    "[Chipped] Active workbench set to {} (chipped:{wb_name}).",
                    rules::human_name(wb_name)
                ))
            }
            rules::ChippedCommand::List { page } => {
                let Some(uuid) = player else {
                    return Some("[Chipped] This command requires a player.".into());
                };
                let (wb_idx, filter) = {
                    let s = self.sessions.lock().ok()?;
                    match s.get(uuid) {
                        Some(sess) => (sess.workbench, sess.filter.clone()),
                        None => return Some("[Chipped] Open a workbench first (right-click a bench/tool or run /chipped bench <bench:id>).".into()),
                    }
                };
                let Some(stack) = game::main_hand_stack(host, uuid) else {
                    return Some("[Chipped] Hold a block/item in your main hand.".into());
                };
                let source_id = game::stack_id(host, &stack);
                let variants = self.index.variants_for(wb_idx, &source_id, &filter);
                if variants.is_empty() {
                    let wb_name = rules::workbench_def(wb_idx).unwrap().id;
                    return Some(format!(
                        "[Chipped] No {} variants for {}{}.",
                        rules::human_name(wb_name),
                        rules::human_name(&source_id),
                        if filter.is_empty() {
                            String::new()
                        } else {
                            format!(" matching '{filter}'")
                        }
                    ));
                }
                let (cur, total, slice) = rules::paginate(&variants, page, rules::PAGE_SIZE);
                if let Ok(mut s) = self.sessions.lock() {
                    if let Some(sess) = s.get_mut(uuid) {
                        sess.page = cur;
                    }
                }
                let list_str = slice.join(", ");
                Some(format!(
                    "[Chipped] Variants for {} ({}, page {}/{}): {}",
                    rules::human_name(&source_id),
                    variants.len(),
                    cur,
                    total,
                    list_str
                ))
            }
            rules::ChippedCommand::ClearFilter => {
                let Some(uuid) = player else {
                    return Some("[Chipped] This command requires a player.".into());
                };
                if self.sessions.lock().ok()?.set_filter(uuid, String::new()) {
                    Some("[Chipped] Cleared variant filter.".into())
                } else {
                    Some("[Chipped] No active workbench session.".into())
                }
            }
            rules::ChippedCommand::Filter(q) => {
                let Some(uuid) = player else {
                    return Some("[Chipped] This command requires a player.".into());
                };
                if self.sessions.lock().ok()?.set_filter(uuid, q.clone()) {
                    Some(format!("[Chipped] Filter set to '{q}'. Run /chipped list."))
                } else {
                    Some("[Chipped] No active workbench session.".into())
                }
            }
            rules::ChippedCommand::Convert { target, count } => {
                let Some(uuid) = player else {
                    return Some("[Chipped] This command requires a player.".into());
                };
                let Some(wb_idx) = self.active_or_inferred_bench(host, uuid) else {
                    return Some("[Chipped] Hold a convertible block or open a workbench first.".into());
                };
                let Some(stack) = game::main_hand_stack(host, uuid) else {
                    return Some("[Chipped] Hold a block/item in your main hand.".into());
                };
                let source_id = game::stack_id(host, &stack);
                let available = stack.count();
                let plan = match rules::plan_craft(
                    &self.index,
                    wb_idx,
                    &source_id,
                    available,
                    count,
                    &target,
                    false,
                ) {
                    Ok(p) => p,
                    Err(e) => return Some(format!("[Chipped] {}", e.message())),
                };
                let Some(out_stack) = game::make_stack(host, plan.target, plan.count) else {
                    return Some(format!("[Chipped] Unknown item id: {}", plan.target));
                };
                let remaining = available.saturating_sub(plan.count);
                if remaining == 0 {
                    game::set_main_hand(host, uuid, Some(out_stack));
                } else {
                    let rem_stack = game::make_stack(host, &source_id, remaining);
                    game::set_main_hand(host, uuid, rem_stack);
                    if let Some(leftover) = game::give(host, uuid, out_stack) {
                        game::tell(
                            host,
                            uuid,
                            format!(
                                "[Chipped] Inventory full; {}x {} did not fit.",
                                leftover.count(),
                                rules::human_name(plan.target)
                            ),
                        );
                    }
                }
                Some(format!(
                    "[Chipped] Converted {}x {} -> {}.",
                    plan.count,
                    rules::human_name(&source_id),
                    rules::human_name(plan.target)
                ))
            }
            rules::ChippedCommand::Replace { target } => {
                let Some(uuid) = player else {
                    return Some("[Chipped] This command requires a player.".into());
                };
                let Some(wb_idx) = self.active_or_inferred_bench(host, uuid) else {
                    return Some("[Chipped] Hold a convertible block or open a workbench first.".into());
                };
                let Some(stack) = game::main_hand_stack(host, uuid) else {
                    return Some("[Chipped] Hold a block/item in your main hand.".into());
                };
                let source_id = game::stack_id(host, &stack);
                if let Err(e) = rules::plan_craft(
                    &self.index,
                    wb_idx,
                    &source_id,
                    stack.count(),
                    None,
                    &target,
                    true,
                ) {
                    return Some(format!("[Chipped] {}", e.message()));
                }
                let resolved = self
                    .index
                    .resolve_target(wb_idx, &source_id, &target)
                    .unwrap();
                let count = game::replace_all_matching(host, uuid, &source_id, resolved);
                Some(format!(
                    "[Chipped] Replaced {}x {} -> {} across inventory.",
                    count,
                    rules::human_name(&source_id),
                    rules::human_name(resolved)
                ))
            }
            rules::ChippedCommand::Next => {
                let Some(uuid) = player else {
                    return Some("[Chipped] This command requires a player.".into());
                };
                let Some(wb_idx) = self.active_or_inferred_bench(host, uuid) else {
                    return Some("[Chipped] Hold a convertible block or open a workbench first.".into());
                };
                let _ = self.cycle_next_for(host, uuid, wb_idx);
                Some(String::new())
            }
            rules::ChippedCommand::Palette(item) => {
                let norm = rules::normalize_vanilla_id(&item);
                let pals = self.index.palette_defs_for(&norm);
                if pals.is_empty() {
                    // Fallback: bare chipped id canonicalized to minecraft:<path> by <item:id>
                    let chipped_id = format!("{}:{}", rules::MOD_ID, rules::short_path(&norm));
                    let cpals = self.index.palette_defs_for(&chipped_id);
                    if cpals.is_empty() {
                        return Some(format!("[Chipped] {} is not in any Chipped palette.", norm));
                    }
                    let desc = cpals
                        .iter()
                        .map(|p| {
                            let wb = rules::workbench_def(p.workbench as usize)
                                .map(|w| w.id)
                                .unwrap_or("none");
                            format!("{} ({} variants, bench={wb})", p.tag, p.members.len())
                        })
                        .collect::<Vec<_>>()
                        .join("; ");
                    return Some(format!("[Chipped] {chipped_id}: {desc}"));
                }
                let desc = pals
                    .iter()
                    .map(|p| {
                        let wb = rules::workbench_def(p.workbench as usize)
                            .map(|w| w.id)
                            .unwrap_or("none");
                        format!("{} ({} variants, bench={wb})", p.tag, p.members.len())
                    })
                    .collect::<Vec<_>>()
                    .join("; ");
                Some(format!("[Chipped] {norm}: {desc}"))
            }
            rules::ChippedCommand::Lookup(block) => {
                let path = rules::short_path(&block);
                let norm = format!("{}:{}", rules::MOD_ID, path);
                let Some(def) = catalog::BLOCKS.iter().find(|b| b.id == path) else {
                    return Some(format!("[Chipped] Block '{block}' not in Chipped catalog."));
                };
                let pals = self.index.palette_defs_for(&norm);
                let pal_str = pals
                    .iter()
                    .map(|p| p.tag)
                    .collect::<Vec<_>>()
                    .join(", ");
                Some(format!(
                    "[Chipped] {norm} (template={}, item={}, light={}, palettes=[{}])",
                    def.template, def.has_item, def.light, pal_str
                ))
            }
        }
    }

    fn active_or_inferred_bench(&self, host: &dyn Host, player: u128) -> Option<usize> {
        if let Some(sess) = self.sessions.lock().ok().and_then(|s| s.get(player).cloned()) {
            return Some(sess.workbench);
        }
        let stack = game::main_hand_stack(host, player)?;
        let id = game::stack_id(host, &stack);
        self.index.workbenches_for(&id).into_iter().next()
    }
}

/// Build all compact Chipped block declarations from `catalog::BLOCKS`.
fn build_block_decls() -> Vec<Block> {
    let mut out = Vec::with_capacity(catalog::BLOCKS.len());
    for def in catalog::BLOCKS {
        let mut b = Block::new(def.id, def.template).with_item(def.has_item);
        if !def.wall_block.is_empty() {
            b.wall_block = Some(def.wall_block.to_owned());
        }
        if def.light >= 0 {
            b.properties.light = Some(def.light as u8);
        }
        if def.occludes == 0 {
            b.properties.occludes = Some(false);
        } else if def.occludes == 1 {
            b.properties.occludes = Some(true);
        }
        if !def.sounds.is_empty() {
            b.properties.sounds = Some(def.sounds.to_owned());
        }
        if def.hardness >= 0.0 {
            b.properties.hardness = Some(def.hardness);
        }
        if def.resistance >= 0.0 {
            b.properties.explosion_resistance = Some(def.resistance);
        }
        match def.props {
            catalog::PropsKind::None => {}
            catalog::PropsKind::Workbench => {
                b.state_properties.insert(
                    "facing".into(),
                    BlockStateProperty::Enum {
                        values: vec!["north".into(), "east".into(), "south".into(), "west".into()],
                    },
                );
                b.state_properties.insert(
                    "model".into(),
                    BlockStateProperty::Enum {
                        values: vec!["main".into(), "side".into()],
                    },
                );
                b.default_state.insert("facing".into(), "north".into());
                b.default_state.insert("model".into(), "main".into());
            }
            catalog::PropsKind::Facing => {
                b.state_properties.insert(
                    "facing".into(),
                    BlockStateProperty::Enum {
                        values: vec!["north".into(), "east".into(), "south".into(), "west".into()],
                    },
                );
                b.default_state.insert("facing".into(), "north".into());
            }
        }
        out.push(b);
    }
    out
}

/// Build all 6 portable workbench tool item declarations.
fn build_item_decls() -> Vec<Item> {
    catalog::PORTABLE_TOOLS
        .iter()
        .map(|&(tool_id, _wb_id)| Item::new(tool_id, "minecraft:stick"))
        .collect()
}

/// BlockPart attached to all 7 Chipped workbenches (2-wide placement & right-click interaction).
struct WorkbenchPart {
    wb_idx: usize,
    state: Arc<State>,
}

#[mod_api::horizon_part]
impl BlockPart for WorkbenchPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = rules::HorizontalFacing::placement_from_yaw(event.context.yaw);
        let side_pos = rules::workbench_partner_pos(
            [event.context.pos.x, event.context.pos.y, event.context.pos.z],
            facing,
            true,
        );
        // Only allow placement if the clockwise partner cell is air/replaceable.
        if let Some(existing) = level.block_state(side_pos) {
            if let Some(name) = level.state_block(existing) {
                if !matches!(
                    name,
                    "minecraft:air"
                        | "minecraft:cave_air"
                        | "minecraft:void_air"
                        | "minecraft:short_grass"
                        | "minecraft:water"
                ) {
                    return Some(None);
                }
            }
        }
        let with_facing = level.state_with_property(event.state, "facing", facing.as_str())?;
        let final_state = level
            .state_with_property(with_facing, "model", "main")
            .unwrap_or(with_facing);
        Some(Some(final_state))
    }

    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        let model = level.state_property(event.state, "model");
        if model != Some("main") {
            return Flow::Continue;
        }
        let facing = level
            .state_property(event.state, "facing")
            .and_then(rules::HorizontalFacing::from_str)
            .unwrap_or(rules::HorizontalFacing::North);
        let side_pos = rules::workbench_partner_pos(
            [event.pos.x, event.pos.y, event.pos.z],
            facing,
            true,
        );
        if let Some(side_state) = level.state_with_property(event.state, "model", "side") {
            let _ = level.set_block(
                side_pos,
                side_state,
                BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
            );
        }
        Flow::Continue
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        self.state.open_bench_for(host, event.click.player, self.wb_idx);
        Some(InteractionResult::SuccessServer)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        self.state.open_bench_for(host, event.click.player, self.wb_idx);
        Some(InteractionResult::SuccessServer)
    }
}

/// BlockPart attached to all 104 `PropsKind::Facing` blocks (`DirectionBlock` & `SpecialLanternBlock`).
struct FacingBlockPart;

#[mod_api::horizon_part]
impl BlockPart for FacingBlockPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = rules::HorizontalFacing::placement_from_yaw(event.context.yaw);
        let final_state = level.state_with_property(event.state, "facing", facing.as_str())?;
        Some(Some(final_state))
    }
}

/// BlockPart attached to all `chipped:soul_sand` variants (mirrors `NetherWartBlockMixin`).
struct SoulSandPart;

#[mod_api::horizon_part]
impl BlockPart for SoulSandPart {
    fn can_sustain_plant(
        &self,
        level: &dyn LevelHost,
        event: &mut CanSustainPlantEvent,
    ) -> Option<bool> {
        if level.state_block(event.state) == Some("minecraft:nether_wart") {
            Some(true)
        } else {
            None
        }
    }
}

/// ItemPart attached to all 6 portable workbench tools (`alchemy_book`, `chisel`, etc.).
struct ToolPart {
    wb_idx: usize,
    state: Arc<State>,
}

#[mod_api::horizon_part]
impl ItemPart for ToolPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        match host {
            HostSide::Server(server) => {
                self.state.open_bench_for(server, event.player, self.wb_idx);
                Some(InteractionResult::SuccessServer)
            }
            HostSide::Client(_) => Some(InteractionResult::Success),
        }
    }
}

/// Horizon command usages registered with `RegisterCommandsEvent`.
/// Uses `<name:id>` for namespaced identifiers and `<name:integer>` for integers.
const COMMANDS: &[&str] = &[
    "chipped info",
    "chipped bench <bench:id>",
    "chipped list",
    "chipped list <page:integer>",
    "chipped filter",
    "chipped filter <query:text>",
    "chipped convert <target:id>",
    "chipped convert <target:id> <count:integer>",
    "chipped replace <target:id>",
    "chipped next",
    "chipped palette <item:id>",
    "chipped lookup <block:id>",
];

#[derive(Default)]
pub struct Chipped {
    pub state: Arc<State>,
}

#[mod_api::horizon_mod]
impl Hooks for Chipped {
    fn blocks(&self, _ctx: &RegistrationContext, event: &mut BlocksEvent<'_>) {
        event.blocks.extend(build_block_decls());
    }

    fn items(&self, _ctx: &RegistrationContext, event: &mut ItemsEvent<'_>) {
        event.items.extend(build_item_decls());
    }

    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        // Register the custom chipped:workbench recipe type & raw serializer (matching Occultism).
        r.register_recipe_type("chipped:workbench");
        r.register_raw_recipe_serializer("chipped:workbench", "chipped:workbench");

        for (wb_idx, wb) in catalog::WORKBENCHES.iter().enumerate() {
            let block_key = r.block_key(&format!("{}:{}", rules::MOD_ID, wb.id));
            r.block_part(
                block_key,
                WorkbenchPart {
                    wb_idx,
                    state: self.state.clone(),
                },
            );
        }
        for &(tool_id, wb_id) in catalog::PORTABLE_TOOLS {
            if let Some(wb_idx) = rules::workbench_index(wb_id) {
                let item_key = r.item_key(&format!("{}:{}", rules::MOD_ID, tool_id));
                r.item_part(
                    item_key,
                    ToolPart {
                        wb_idx,
                        state: self.state.clone(),
                    },
                );
            }
        }
        // Mirror DirectionBlock & SpecialLanternBlock horizontal facing on placement.
        for def in catalog::BLOCKS {
            if def.props == catalog::PropsKind::Facing {
                let block_key = r.block_key(&format!("{}:{}", rules::MOD_ID, def.id));
                r.block_part(block_key, FacingBlockPart);
            }
        }
        // Mirror NetherWartBlockMixin: allow nether wart on every chipped:soul_sand variant block.
        if let Some(soul_pal) = catalog::PALETTES.iter().find(|p| p.tag == "chipped:soul_sand") {
            for &member in soul_pal.members {
                if member.starts_with("chipped:") {
                    let block_key = r.block_key(member);
                    r.block_part(block_key, SoulSandPart);
                }
            }
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for &usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        match self.state.execute_command(host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                if !line.is_empty() {
                    let _ = host.commands().feedback(Text::literal(line));
                }
                Flow::Cancel
            }
        }
    }

    fn player_destroyed_block(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerDestroyedBlockEvent,
    ) {
        // Mirror WorkbenchBlock.playerWillDestroy: remove partner half of 2-wide bench
        // only after the player's break actually removed the block.
        let bname = game::block_id(host, event.state.block());
        let path = rules::short_path(&bname);
        if rules::workbench_index(path).is_none() {
            return;
        }
        let facing = event
            .state
            .property(&host.block_states(), "facing")
            .ok()
            .flatten()
            .and_then(rules::HorizontalFacing::from_str)
            .unwrap_or(rules::HorizontalFacing::North);
        let is_main = event
            .state
            .property(&host.block_states(), "model")
            .ok()
            .flatten()
            != Some("side");
        let partner = rules::workbench_partner_pos(event.pos, facing, is_main);
        let Some(level) = host.level(host.dimension()) else {
            return;
        };
        if let Some(pstate) = level.block_state(&*host, partner) {
            if game::block_id(host, pstate.block()) == bname {
                let _ = game::set_block(host, level, partner, "minecraft:air");
            }
        }
    }

    fn loot_drops(&self, host: &mut dyn ServerHost, event: &mut LootDropsEvent<'_>) {
        // Mirror BlockBehaviourMixin: ensure Chipped variant blocks drop themselves when broken
        // without requiring 6,967 individual loot-table JSON files.
        let Some((_pos, state)) = event.context.block else {
            return;
        };
        if !event.drops.is_empty() {
            return;
        }
        let bname = game::block_id(host, state.block());
        if self.state.index.is_chipped_block_with_item(&bname) {
            if let Some(drop) = game::make_stack(host, &bname, 1) {
                event.drops.push(drop);
            }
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

    fn cmd_invocation(literals: &[&str], args: Vec<CommandArgument>) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_owned()).collect(),
            args,
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        )
    }

    #[test]
    fn declares_compact_blocks_and_6_portable_tools() {
        let blocks = build_block_decls();
        let items = build_item_decls();

        assert_eq!(blocks.len(), catalog::BLOCK_COUNT);
        assert_eq!(blocks.len(), 2139);
        assert_eq!(items.len(), 6);

        let mason = blocks
            .iter()
            .find(|b| b.id == "mason_table")
            .expect("mason_table declared");
        assert!(mason.state_properties.contains_key("facing"));
        assert!(mason.state_properties.contains_key("model"));
        assert_eq!(mason.default_state.get("model").map(String::as_str), Some("main"));

        let wall_torch = blocks
            .iter()
            .find(|b| b.id == "acacia_wall_torch")
            .expect("acacia_wall_torch declared");
        assert!(!wall_torch.item);
        assert_eq!(wall_torch.template, "minecraft:wall_torch");

        let standing_torch = blocks
            .iter()
            .find(|b| b.id == "acacia_torch")
            .expect("acacia_torch declared");
        assert_eq!(standing_torch.wall_block.as_deref(), Some("acacia_wall_torch"));

        let big_lantern = blocks
            .iter()
            .find(|b| b.id == "big_lantern")
            .expect("big_lantern declared");
        assert_eq!(big_lantern.properties.light, Some(15));
        assert_eq!(big_lantern.properties.occludes, Some(false));
        assert_eq!(big_lantern.properties.sounds.as_deref(), Some("minecraft:lantern"));
        assert_eq!(big_lantern.properties.hardness, Some(3.5));
        assert_eq!(big_lantern.properties.explosion_resistance, Some(3.5));
        assert!(big_lantern.state_properties.contains_key("facing"));

        let basalt = blocks
            .iter()
            .find(|b| b.id == "angry_basalt")
            .expect("angry_basalt declared");
        assert_eq!(basalt.template, "minecraft:blackstone");
        assert_eq!(basalt.properties.sounds.as_deref(), Some("minecraft:basalt"));
        assert_eq!(basalt.properties.hardness, Some(1.25));
        assert_eq!(basalt.properties.explosion_resistance, Some(4.2));

        let deepslate = blocks
            .iter()
            .find(|b| b.id == "angry_deepslate")
            .expect("angry_deepslate declared");
        assert_eq!(deepslate.template, "minecraft:cobbled_deepslate");
        assert_eq!(deepslate.properties.sounds.as_deref(), Some("minecraft:deepslate"));
        assert_eq!(deepslate.properties.hardness, Some(3.0));
        assert_eq!(deepslate.properties.explosion_resistance, Some(6.0));

        let froglight = blocks
            .iter()
            .find(|b| b.id == "ad_astra_ochre_froglight")
            .expect("ad_astra_ochre_froglight declared");
        assert_eq!(froglight.template, "minecraft:glowstone");
        assert_eq!(froglight.properties.sounds.as_deref(), Some("minecraft:ochre_froglight"));
        assert_eq!(froglight.properties.light, Some(15));
        assert_eq!(froglight.properties.hardness, Some(0.3));
        assert_eq!(froglight.properties.explosion_resistance, Some(0.3));

        let mushroom = blocks
            .iter()
            .find(|b| b.id == "dark_dusted_brown_mushroom_block")
            .expect("dark_dusted_brown_mushroom_block declared");
        assert_eq!(mushroom.template, "minecraft:melon");
        assert_eq!(mushroom.properties.sounds.as_deref(), Some("minecraft:brown_mushroom_block"));
        assert_eq!(mushroom.properties.hardness, Some(0.2));
        assert_eq!(mushroom.properties.explosion_resistance, Some(0.2));

        let facing_count = catalog::BLOCKS
            .iter()
            .filter(|b| b.props == catalog::PropsKind::Facing)
            .count();
        assert_eq!(facing_count, 40);
    }

    #[test]
    fn parse_invocation_accepts_both_id_and_string_arguments() {
        let bench_id = Identifier::parse("chipped:mason_table").unwrap();
        assert_eq!(
            parse_invocation(&cmd_invocation(
                &["chipped", "bench"],
                vec![CommandArgument::new("bench".into(), CommandArgumentValue::Id(bench_id))],
            )),
            Some(rules::ChippedCommand::Bench("chipped:mason_table".into()))
        );
        let target_id = Identifier::parse("chipped:stone_mini_tiles").unwrap();
        assert_eq!(
            parse_invocation(&cmd_invocation(
                &["chipped", "convert"],
                vec![
                    CommandArgument::new("target".into(), CommandArgumentValue::Id(target_id.clone())),
                    CommandArgument::new("count".into(), CommandArgumentValue::Integer(8)),
                ],
            )),
            Some(rules::ChippedCommand::Convert {
                target: "chipped:stone_mini_tiles".into(),
                count: Some(8),
            })
        );
        assert_eq!(
            parse_invocation(&cmd_invocation(
                &["chipped", "replace"],
                vec![CommandArgument::new("target".into(), CommandArgumentValue::Id(target_id))],
            )),
            Some(rules::ChippedCommand::Replace {
                target: "chipped:stone_mini_tiles".into(),
            })
        );
        let item_id = Identifier::parse("minecraft:stone").unwrap();
        assert_eq!(
            parse_invocation(&cmd_invocation(
                &["chipped", "palette"],
                vec![CommandArgument::new("item".into(), CommandArgumentValue::Id(item_id))],
            )),
            Some(rules::ChippedCommand::Palette("minecraft:stone".into()))
        );
        let block_id = Identifier::parse("chipped:big_lantern").unwrap();
        assert_eq!(
            parse_invocation(&cmd_invocation(
                &["chipped", "lookup"],
                vec![CommandArgument::new("block".into(), CommandArgumentValue::Id(block_id))],
            )),
            Some(rules::ChippedCommand::Lookup("chipped:big_lantern".into()))
        );
    }

    #[test]
    fn registers_commands_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("chipped", Box::new(Chipped::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let chipped = Chipped::default();
            let mut cmds = Vec::new();
            let mut ev = RegisterCommandsEvent {
                commands: &mut cmds,
            };
            chipped.register_commands(&mut host, &mut ev);
            assert_eq!(cmds.len(), COMMANDS.len());
            assert!(rules::is_valid_id("chipped"));
        });
    }

    #[test]
    fn executes_info_bench_palette_and_lookup_commands_on_fake_host() {
        let mut host = FakeHost::new();
        let chipped = Chipped::default();
        let src = console_source();

        let info = chipped
            .state
            .execute_command(&mut host, &src, &cmd_invocation(&["chipped", "info"], vec![]))
            .expect("info handled");
        assert!(info.contains(&format!("{} blocks", catalog::BLOCK_COUNT)));
        assert!(info.contains("277 palettes"));

        let bench = chipped
            .state
            .execute_command(
                &mut host,
                &src,
                &cmd_invocation(
                    &["chipped", "bench"],
                    vec![CommandArgument::new(
                        "bench".into(),
                        CommandArgumentValue::String("chipped:mason_table".into()),
                    )],
                ),
            )
            .expect("bench handled");
        assert!(bench.contains("Mason Table"));

        let pal = chipped
            .state
            .execute_command(
                &mut host,
                &src,
                &cmd_invocation(
                    &["chipped", "palette"],
                    vec![CommandArgument::new(
                        "item".into(),
                        CommandArgumentValue::String("minecraft:stone".into()),
                    )],
                ),
            )
            .expect("palette handled");
        assert!(pal.contains("chipped:stone"));
        assert!(pal.contains("mason_table"));

        // Bare id canonicalized to minecraft:<path> by Horizon's <block:id> parser still resolves.
        let lookup = chipped
            .state
            .execute_command(
                &mut host,
                &src,
                &cmd_invocation(
                    &["chipped", "lookup"],
                    vec![CommandArgument::new(
                        "block".into(),
                        CommandArgumentValue::String("minecraft:big_lantern".into()),
                    )],
                ),
            )
            .expect("lookup handled");
        assert!(lookup.contains("chipped:big_lantern"));
        assert!(lookup.contains("light=15"));
    }

    #[test]
    fn parse_invocation_handles_all_chipped_usages() {
        assert_eq!(
            parse_invocation(&cmd_invocation(&["chipped", "info"], vec![])),
            Some(rules::ChippedCommand::Info)
        );
        assert_eq!(
            parse_invocation(&cmd_invocation(
                &["chipped", "list"],
                vec![CommandArgument::new(
                    "page".into(),
                    CommandArgumentValue::Integer(2),
                )],
            )),
            Some(rules::ChippedCommand::List { page: 2 })
        );
        assert_eq!(
            parse_invocation(&cmd_invocation(&["chipped", "filter"], vec![])),
            Some(rules::ChippedCommand::ClearFilter)
        );
        assert_eq!(
            parse_invocation(&cmd_invocation(
                &["chipped", "filter"],
                vec![CommandArgument::new(
                    "query".into(),
                    CommandArgumentValue::String("mini tile".into()),
                )],
            )),
            Some(rules::ChippedCommand::Filter("mini tile".into()))
        );
        assert_eq!(
            parse_invocation(&cmd_invocation(
                &["chipped", "convert"],
                vec![
                    CommandArgument::new(
                        "target".into(),
                        CommandArgumentValue::String("chipped:stone_mini_tiles".into()),
                    ),
                    CommandArgument::new("count".into(), CommandArgumentValue::Integer(16)),
                ],
            )),
            Some(rules::ChippedCommand::Convert {
                target: "chipped:stone_mini_tiles".into(),
                count: Some(16),
            })
        );
        assert_eq!(
            parse_invocation(&cmd_invocation(
                &["chipped", "convert"],
                vec![
                    CommandArgument::new(
                        "target".into(),
                        CommandArgumentValue::String("chipped:stone_mini_tiles".into()),
                    ),
                    CommandArgument::new("count".into(), CommandArgumentValue::Integer(0)),
                ],
            )),
            None
        );
        assert_eq!(
            parse_invocation(&cmd_invocation(&["chipped", "next"], vec![])),
            Some(rules::ChippedCommand::Next)
        );
        assert_eq!(
            parse_invocation(&cmd_invocation(&["other", "info"], vec![])),
            None
        );
    }

    #[test]
    fn executes_error_paths_on_fake_host() {
        let mut host = FakeHost::new();
        let chipped = Chipped::default();
        let src = console_source();

        let bad_bench = chipped
            .state
            .execute_command(
                &mut host,
                &src,
                &cmd_invocation(
                    &["chipped", "bench"],
                    vec![CommandArgument::new(
                        "bench".into(),
                        CommandArgumentValue::String("chipped:no_such_bench".into()),
                    )],
                ),
            )
            .expect("bad bench handled");
        assert!(bad_bench.contains("Unknown workbench"));

        let bad_lookup = chipped
            .state
            .execute_command(
                &mut host,
                &src,
                &cmd_invocation(
                    &["chipped", "lookup"],
                    vec![CommandArgument::new(
                        "block".into(),
                        CommandArgumentValue::String("chipped:nonexistent".into()),
                    )],
                ),
            )
            .expect("bad lookup handled");
        assert!(bad_lookup.contains("not in Chipped catalog"));

        let bad_pal = chipped
            .state
            .execute_command(
                &mut host,
                &src,
                &cmd_invocation(
                    &["chipped", "palette"],
                    vec![CommandArgument::new(
                        "item".into(),
                        CommandArgumentValue::String("minecraft:bedrock".into()),
                    )],
                ),
            )
            .expect("bad palette handled");
        assert!(bad_pal.contains("not in any Chipped palette"));
    }

    #[test]
    fn soul_sand_palette_contains_chipped_variants() {
        let soul = catalog::PALETTES
            .iter()
            .find(|p| p.tag == "chipped:soul_sand")
            .expect("soul_sand palette exists");
        let chipped_count = soul
            .members
            .iter()
            .filter(|m| m.starts_with("chipped:"))
            .count();
        assert!(chipped_count > 0);
    }
}
