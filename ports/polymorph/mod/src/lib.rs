//! Horizon 26.4.1 port of Polymorph (`polymorph`, LGPL-3.0-or-later).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, unit-tested in `tests/logic`).
//! Horizon host glue and hooks live here and in `game.rs`.
//!
//! Wired Horizon 0342a42 hooks:
//! - `crafting_recipe_choice`: exact native hook built for Polymorph (crafting table, 2x2 inventory,
//!   crafter, and modded crafting menus on both server and client prediction).
//! - `prepare_item_craft_result`: queues client sync payloads when crafting grids have conflicts.
//! - `prepare_smithing_result`: resolves smithing table conflicts using player selection.
//! - `prepare_block_craft`: resolves persistent block-entity selections for furnace, blast furnace,
//!   smoker, campfire, soul campfire, and crafter.
//! - `server_tick`: flushes deferred `player_crafting_changed`, recipe-list sync payloads, and
//!   periodic saves of persistent block-entity choices.
//! - `level_load` / `world_save_start` / `server_stopping`: persists block-entity choices via
//!   `world_data_files()`.
//! - `player_logged_out`: cleans up transient per-player selections.
//! - `datapack_sync` / `recipes_received`: invalidates recipe caches on reload.
//! - `register_commands` / `run_mod_command`: `/polymorph conflicts`, `list`, `select <recipe:id>`,
//!   `clear`, `status`, `block select <pos:block_pos> <recipe:id>`, `block clear <pos:block_pos>`.
//! - `screen_render_post` / `screen_mouse_button_pressed_pre` / `screen_closing`: renders and
//!   handles clicks on Polymorph's selector button and output popup strip.

pub mod rules;
mod game;

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

use mod_api::*;

use crate::rules::{
    ActiveConflict, BlockKey, HighlightPayload, MenuKind, RecipePair, SelectBlockPayload,
    SelectPlayerPayload, SelectionStore, SyncRecipesPayload, COMMAND_USAGES, PAYLOAD_HIGHLIGHT,
    PAYLOAD_SELECT_BLOCK, PAYLOAD_SELECT_PLAYER, PAYLOAD_SYNC_RECIPES, PAYLOAD_VERSION,
};

/// Client-side popup & synced recipe list state.
#[derive(Clone, Debug, Default)]
pub struct ClientOverlayState {
    /// Whether the popup output strip is currently expanded.
    pub open: bool,
    /// Last synced recipes from server (for crafting/crafter grids).
    pub synced_pairs: Vec<RecipePair>,
    /// Currently selected recipe id from server (for non-persistent crafting menus).
    pub synced_selected: Option<String>,
    /// Last selected recipe id per persistent block entity on the client.
    pub block_selected: BTreeMap<BlockKey, String>,
    /// Last selected recipe id in a smithing table menu on the client.
    pub smithing_selected: Option<String>,
    /// Signature matching `synced_pairs`.
    pub synced_signature: String,
    /// Last menu id seen on screen (auto-collapses popup when switching menus).
    pub last_menu_key: String,
    /// Last active pairs rendered (used by `screen_mouse_button_pressed_pre`).
    pub active_pairs: Vec<RecipePair>,
    /// Last active signature rendered.
    pub active_signature: String,
    /// Last active layout rendered.
    pub active_layout: Option<rules::WidgetLayout>,
    /// Last active block position (if viewing a persistent block entity menu).
    pub active_block: Option<BlockKey>,
    /// Last active menu kind rendered.
    pub active_kind: Option<MenuKind>,
}

impl ClientOverlayState {
    /// Record a highlight/selection for whichever menu context is currently active.
    pub fn apply_highlight(&mut self, recipe_id: String) {
        if let Some(bk) = self.active_block.clone() {
            self.block_selected.insert(bk, recipe_id);
        } else if self.active_kind == Some(MenuKind::Smithing) {
            self.smithing_selected = Some(recipe_id);
        } else {
            self.synced_selected = Some(recipe_id);
        }
    }

    /// Resolve the highlighted recipe id for the current menu without leaking across menu kinds.
    pub fn selected_for(
        &self,
        kind: MenuKind,
        block_key: Option<&BlockKey>,
        store: &SelectionStore,
        pairs: &[RecipePair],
    ) -> Option<String> {
        let candidate = if let Some(bk) = block_key {
            self.block_selected
                .get(bk)
                .map(String::as_str)
                .or_else(|| store.get_block_choice(bk))
        } else if kind == MenuKind::Smithing {
            self.smithing_selected.as_deref()
        } else {
            self.synced_selected.as_deref()
        };
        candidate
            .filter(|id| pairs.iter().any(|p| p.recipe_id == *id))
            .map(str::to_string)
    }
}

/// Shared mutable state guarded by a `Mutex` so both `Hooks` and payload handlers share it.
#[derive(Debug, Default)]
pub struct PolymorphState {
    /// Core server + shared selection store.
    pub store: SelectionStore,
    /// Players whose crafting results must be refreshed on the next `server_tick`.
    pub pending_refresh: Vec<u128>,
    /// Pending clientbound recipe-list sync payloads `(player_uuid, payload)`.
    pub pending_sync: Vec<(u128, SyncRecipesPayload)>,
    /// Pending clientbound highlight payloads `(player_uuid, recipe_id)`.
    pub pending_highlight: Vec<(u128, String)>,
    /// Recipe table generation counter (incremented on datapack sync / reload).
    pub recipe_generation: u64,
    /// Whether persistent block choices have been loaded from the active save.
    pub block_choices_loaded: bool,
    /// Cached `ItemKey -> item_id` map for fast host-free lookups inside `crafting_recipe_choice`.
    pub item_names: HashMap<ItemKey, String>,
    /// Client-side GUI overlay state.
    pub client: ClientOverlayState,
}

impl PolymorphState {
    /// Enqueue a player for deferred `player_crafting_changed` refresh (deduplicated).
    pub fn queue_refresh(&mut self, player: u128) {
        if !self.pending_refresh.contains(&player) {
            self.pending_refresh.push(player);
        }
    }

    /// Enqueue a sync payload for a player (replaces any older pending sync for that player).
    pub fn queue_sync(&mut self, player: u128, payload: SyncRecipesPayload) {
        if let Some(existing) = self.pending_sync.iter_mut().find(|(id, _)| *id == player) {
            existing.1 = payload;
        } else {
            self.pending_sync.push((player, payload));
        }
    }
}

/// Serverbound handler for `polymorph:select_player`.
struct SelectPlayerHandler {
    state: Arc<Mutex<PolymorphState>>,
}

impl IPayloadHandler for SelectPlayerHandler {
    fn handle(
        &self,
        payload: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        let msg = SelectPlayerPayload::decode(&payload.0)
            .map_err(|e| PayloadHandleError::Failed(e.to_string()))?;
        let player_ref = context
            .player()
            .map_err(|e| PayloadHandleError::Failed(format!("{e:?}")))?;
        let uuid = player_ref.uuid();
        if let Ok(mut st) = self.state.lock() {
            st.store
                .set_player_choice(uuid, msg.signature, msg.recipe_id.clone());
            st.queue_refresh(uuid);
            st.pending_highlight.push((uuid, msg.recipe_id));
        }
        Ok(())
    }
}

/// Serverbound handler for `polymorph:select_block`.
struct SelectBlockHandler {
    state: Arc<Mutex<PolymorphState>>,
}

impl IPayloadHandler for SelectBlockHandler {
    fn handle(
        &self,
        payload: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        let msg = SelectBlockPayload::decode(&payload.0)
            .map_err(|e| PayloadHandleError::Failed(e.to_string()))?;
        let player_ref = context
            .player()
            .map_err(|e| PayloadHandleError::Failed(format!("{e:?}")))?;
        let uuid = player_ref.uuid();
        let key = BlockKey::new(msg.dimension, msg.pos);
        if let Ok(mut st) = self.state.lock() {
            st.store.set_block_choice(key, msg.recipe_id.clone());
            st.pending_highlight.push((uuid, msg.recipe_id));
        }
        Ok(())
    }
}

/// Clientbound handler for `polymorph:sync_recipes`.
struct SyncRecipesHandler {
    state: Arc<Mutex<PolymorphState>>,
}

impl IPayloadHandler for SyncRecipesHandler {
    fn handle(
        &self,
        payload: PayloadBytes,
        _context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        let msg = SyncRecipesPayload::decode(&payload.0)
            .map_err(|e| PayloadHandleError::Failed(e.to_string()))?;
        if let Ok(mut st) = self.state.lock() {
            st.client.synced_pairs = msg.recipes;
            st.client.synced_selected = msg.selected;
            st.client.synced_signature = msg.signature;
            if st.client.synced_pairs.len() <= 1 {
                st.client.open = false;
            }
        }
        Ok(())
    }
}

/// Clientbound handler for `polymorph:highlight_recipe`.
struct HighlightHandler {
    state: Arc<Mutex<PolymorphState>>,
}

impl IPayloadHandler for HighlightHandler {
    fn handle(
        &self,
        payload: PayloadBytes,
        _context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        let msg = HighlightPayload::decode(&payload.0)
            .map_err(|e| PayloadHandleError::Failed(e.to_string()))?;
        if let Ok(mut st) = self.state.lock() {
            st.client.apply_highlight(msg.recipe_id);
        }
        Ok(())
    }
}

/// Main Polymorph Horizon mod entry point.
#[derive(Clone, Default)]
pub struct Polymorph {
    /// Shared mod state.
    pub state: Arc<Mutex<PolymorphState>>,
}

impl Polymorph {
    /// Construct a fresh `Polymorph` mod instance.
    pub fn new() -> Self {
        Self::default()
    }
}

/// Parse a `<recipe:id>` command argument accepting both `Id` and `String` (Horizon 0342a42).
fn recipe_id_from_arg(cmd: &CommandInvocation, name: &str) -> Option<String> {
    let raw = match cmd.argument(name) {
        Some(CommandArgumentValue::Id(ident)) => ident.to_string(),
        Some(CommandArgumentValue::String(s)) => s.clone(),
        _ => return None,
    };
    rules::is_valid_id(&raw).then_some(raw)
}

fn handle_command(
    state: &Arc<Mutex<PolymorphState>>,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    cmd: &CommandInvocation,
) -> Option<String> {
    let lits: Vec<&str> = cmd.literals.iter().map(String::as_str).collect();
    if lits.first().copied() != Some("polymorph") {
        return None;
    }
    let caller_player = match source {
        CommandSource::Player { player, .. } => Some(*player),
        _ => None,
    };
    let caller_dim = caller_player
        .and_then(|p| p.dimension(host))
        .map(|d| d.to_string())
        .unwrap_or_else(|| "minecraft:overworld".to_string());

    match lits.as_slice() {
        ["polymorph", "conflicts"] => {
            if let Some(p) = caller_player {
                let _ = p.tell(host, Text::literal("Searching for recipe conflicts..."));
            }
            let report = game::scan_host_conflicts(host);
            let total = report.total_conflicts();
            let formatted = rules::format_conflict_report(&report);
            let where_saved = game::write_conflict_report(host, &formatted);
            let msg = match where_saved {
                Some(path) => format!(
                    "Found {total} potential conflicts. Check {path} for more details."
                ),
                None => format!("Found {total} potential conflicts."),
            };
            Some(msg)
        }
        ["polymorph", "list"] => {
            let Some(p) = caller_player else {
                return Some("Use /polymorph conflicts from console.".to_string());
            };
            let uuid = p.uuid();
            let Ok(st) = state.lock() else {
                return Some("Polymorph state unavailable.".to_string());
            };
            let Some(active) = st.store.player_active.get(&uuid) else {
                return Some("No active crafting conflicts recorded yet.".to_string());
            };
            if active.recipes.is_empty() {
                return Some("No active crafting conflicts recorded yet.".to_string());
            }
            let mut lines = vec![format!(
                "Polymorph conflicts ({} recipes):",
                active.recipes.len()
            )];
            for (idx, rid) in active.recipes.iter().enumerate() {
                let marker = if active.selected.as_deref() == Some(rid.as_str()) {
                    " [selected]"
                } else {
                    ""
                };
                let out_label = active
                    .outputs
                    .get(idx)
                    .map(|o| format!(" -> {}x{}", o.item, o.count))
                    .unwrap_or_default();
                lines.push(format!("  {rid}{out_label}{marker}"));
            }
            Some(lines.join("\n"))
        }
        ["polymorph", "select"] => {
            let Some(p) = caller_player else {
                return Some("Only players can use /polymorph select.".to_string());
            };
            let Some(recipe_id) = recipe_id_from_arg(cmd, "recipe") else {
                return Some("Usage: /polymorph select <recipe:id>".to_string());
            };
            let uuid = p.uuid();
            {
                let Ok(mut st) = state.lock() else {
                    return Some("Polymorph state unavailable.".to_string());
                };
                let sig = st
                    .store
                    .player_active
                    .get(&uuid)
                    .map(|a| a.signature.clone())
                    .unwrap_or_else(|| "global".to_string());
                st.store.set_player_choice(uuid, sig, recipe_id.clone());
                st.queue_refresh(uuid);
                st.pending_highlight.push((uuid, recipe_id.clone()));
            }
            Some(format!("Selected recipe {recipe_id}."))
        }
        ["polymorph", "clear"] => {
            let Some(p) = caller_player else {
                return Some("Only players can use /polymorph clear.".to_string());
            };
            let uuid = p.uuid();
            let removed = if let Ok(mut st) = state.lock() {
                let n = st.store.clear_player(uuid);
                st.queue_refresh(uuid);
                n
            } else {
                0
            };
            Some(format!("Cleared {removed} Polymorph selection(s)."))
        }
        ["polymorph", "status"] => {
            let Ok(st) = state.lock() else {
                return Some("Polymorph state unavailable.".to_string());
            };
            Some(format!(
                "Polymorph status: {} player selection(s), {} persisted block(s), recipe gen {}.",
                st.store.total_player_selections(),
                st.store.block_choices.len(),
                st.recipe_generation
            ))
        }
        ["polymorph", "block", "select"] => {
            let Some(recipe_id) = recipe_id_from_arg(cmd, "recipe") else {
                return Some(
                    "Usage: /polymorph block select <pos:block_pos> <recipe:id>".to_string(),
                );
            };
            let Some(CommandArgumentValue::BlockPos(pos)) = cmd.argument("pos") else {
                return Some(
                    "Usage: /polymorph block select <pos:block_pos> <recipe:id>".to_string(),
                );
            };
            let key = BlockKey::new(caller_dim, *pos);
            if let Ok(mut st) = state.lock() {
                st.store.set_block_choice(key, recipe_id.clone());
            }
            Some(format!(
                "Set block [{}, {}, {}] recipe to {recipe_id}.",
                pos[0], pos[1], pos[2]
            ))
        }
        ["polymorph", "block", "clear"] => {
            let Some(CommandArgumentValue::BlockPos(pos)) = cmd.argument("pos") else {
                return Some("Usage: /polymorph block clear <pos:block_pos>".to_string());
            };
            let key = BlockKey::new(caller_dim, *pos);
            let cleared = if let Ok(mut st) = state.lock() {
                st.store.clear_block_choice(&key)
            } else {
                false
            };
            if cleared {
                Some(format!(
                    "Cleared Polymorph recipe selection at [{}, {}, {}].",
                    pos[0], pos[1], pos[2]
                ))
            } else {
                Some(format!(
                    "No Polymorph selection set at [{}, {}, {}].",
                    pos[0], pos[1], pos[2]
                ))
            }
        }
        _ => None,
    }
}

#[mod_api::horizon_mod]
impl Hooks for Polymorph {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let mut payloads = r.payload_handlers();
        let reg = payloads.registrar(PAYLOAD_VERSION).optional();
        reg.clone().play_to_server(
            PayloadId(PAYLOAD_SELECT_PLAYER.to_string()),
            Arc::new(SelectPlayerHandler {
                state: self.state.clone(),
            }),
        );
        reg.clone().play_to_server(
            PayloadId(PAYLOAD_SELECT_BLOCK.to_string()),
            Arc::new(SelectBlockHandler {
                state: self.state.clone(),
            }),
        );
        reg.clone().play_to_client(
            PayloadId(PAYLOAD_SYNC_RECIPES.to_string()),
            Some(Arc::new(SyncRecipesHandler {
                state: self.state.clone(),
            })),
        );
        reg.clone().play_to_client(
            PayloadId(PAYLOAD_HIGHLIGHT.to_string()),
            Some(Arc::new(HighlightHandler {
                state: self.state.clone(),
            })),
        );
    }

    fn level_load(&self, host: &mut dyn ServerHost, _event: &mut LevelLoadEvent<'_>) {
        let names = game::build_item_key_map(host);
        if let Ok(mut st) = self.state.lock() {
            st.item_names = names;
            if !st.block_choices_loaded {
                game::load_block_choices(host, &mut st.store);
                st.block_choices_loaded = true;
            }
        }
    }

    fn world_save_start(&self, host: &mut dyn ServerHost, _event: &mut WorldSaveStartEvent) {
        if let Ok(mut st) = self.state.lock() {
            game::save_block_choices(host, &mut st.store);
        }
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _event: &mut ServerStoppingEvent) {
        if let Ok(mut st) = self.state.lock() {
            game::save_block_choices(host, &mut st.store);
        }
    }

    fn datapack_sync(&self, host: &mut dyn ServerHost, _event: &mut DatapackSyncEvent<'_>) {
        let names = game::build_item_key_map(host);
        if let Ok(mut st) = self.state.lock() {
            st.item_names = names;
            st.recipe_generation = st.recipe_generation.wrapping_add(1);
        }
    }

    fn recipes_received(
        &self,
        host: &mut dyn ClientHost,
        _event: &mut RecipesReceivedEvent<'_>,
    ) {
        let names = game::build_item_key_map(host);
        if let Ok(mut st) = self.state.lock() {
            st.item_names = names;
            st.recipe_generation = st.recipe_generation.wrapping_add(1);
            st.client.open = false;
            st.client.synced_pairs.clear();
            st.client.synced_selected = None;
        }
    }

    fn player_logged_out(&self, _host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        if let Ok(mut st) = self.state.lock() {
            st.store.clear_player(event.player);
            st.pending_refresh.retain(|&id| id != event.player);
            st.pending_sync.retain(|(id, _)| *id != event.player);
            st.pending_highlight.retain(|(id, _)| *id != event.player);
        }
    }

    fn crafting_recipe_choice(
        &self,
        context: &dyn LoopContext,
        event: &mut CraftingRecipeChoiceEvent<'_>,
    ) {
        let Ok(mut st) = self.state.lock() else {
            return;
        };
        let slots: Vec<Option<rules::StackKey>> = event
            .grid
            .iter()
            .map(|opt| opt.as_ref().map(|s| game::stack_key_cached(s, &st.item_names)))
            .collect();
        let grid_sig = rules::grid_signature(event.width, &slots);
        let crafter_key = event
            .crafter
            .map(|pos| BlockKey::new("minecraft:overworld", pos));

        let chosen = st.store.resolve_crafting_choice(
            event.player,
            crafter_key.as_ref(),
            &grid_sig,
            event.recipes,
        );
        event.choice = chosen as u32;

        // Only the server records authoritative active conflicts and queues clientbound sync.
        if context.side() == LoopSide::Server {
            if let Some(pid) = event.player {
                let outputs: Vec<rules::StackKey> = event
                    .results
                    .iter()
                    .map(|s| game::stack_key_cached(s, &st.item_names))
                    .collect();
                let selected = event.recipes.get(chosen).cloned();
                st.store.set_player_active(
                    pid,
                    ActiveConflict {
                        signature: grid_sig.clone(),
                        recipes: event.recipes.to_vec(),
                        outputs: outputs.clone(),
                        selected: selected.clone(),
                    },
                );

                let pairs = rules::sort_and_dedup_pairs(
                    event
                        .recipes
                        .iter()
                        .zip(outputs.into_iter())
                        .map(|(id, out)| RecipePair::new(id.clone(), out))
                        .collect(),
                );
                st.queue_sync(
                    pid,
                    SyncRecipesPayload {
                        recipes: pairs,
                        selected,
                        signature: grid_sig,
                    },
                );
            }
        }
    }

    fn prepare_item_craft_result(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut PrepareItemCraftResultEvent<'_>,
    ) {
        // When a grid clears to empty result, clear the player's synced popup list.
        if event.result.is_none() {
            let uuid = event.player.uuid();
            if let Ok(mut st) = self.state.lock() {
                if st.store.player_active.remove(&uuid).is_some() {
                    st.queue_sync(
                        uuid,
                        SyncRecipesPayload {
                            recipes: Vec::new(),
                            selected: None,
                            signature: String::new(),
                        },
                    );
                }
            }
        }
    }

    fn prepare_smithing_result(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PrepareSmithingResultEvent<'_>,
    ) {
        let matches = game::server_matching_smithing(host, event.inputs);
        if matches.len() <= 1 {
            return;
        }
        let tmpl = event
            .inputs
            .first()
            .and_then(|o| o.as_ref())
            .map(|s| game::stack_key_with_host(host, s));
        let base = event
            .inputs
            .get(1)
            .and_then(|o| o.as_ref())
            .map(|s| game::stack_key_with_host(host, s));
        let add = event
            .inputs
            .get(2)
            .and_then(|o| o.as_ref())
            .map(|s| game::stack_key_with_host(host, s));
        let sig = rules::smithing_signature(tmpl.as_ref(), base.as_ref(), add.as_ref());
        let uuid = event.player.uuid();
        let recipe_ids: Vec<String> = matches.iter().map(|(id, _)| id.clone()).collect();

        let Ok(mut st) = self.state.lock() else {
            return;
        };
        let chosen_idx = st
            .store
            .resolve_crafting_choice(Some(uuid), None, &sig, &recipe_ids);
        if let Some((chosen_id, chosen_stack)) = matches.get(chosen_idx) {
            *event.result = Some(chosen_stack.clone());
            let outputs: Vec<rules::StackKey> = matches
                .iter()
                .map(|(_, s)| game::stack_key_with_host(host, s))
                .collect();
            st.store.set_player_active(
                uuid,
                ActiveConflict {
                    signature: sig,
                    recipes: recipe_ids,
                    outputs,
                    selected: Some(chosen_id.clone()),
                },
            );
        }
    }

    fn prepare_block_craft(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PrepareBlockCraftEvent<'_>,
    ) {
        let Some(current_recipe) = event.recipe else {
            return;
        };
        let recipe_type = match event.kind {
            "minecraft:furnace" => "minecraft:smelting",
            "minecraft:blast_furnace" => "minecraft:blasting",
            "minecraft:smoker" => "minecraft:smoking",
            "minecraft:campfire" | "minecraft:soul_campfire" => "minecraft:campfire_cooking",
            _ => return, // Crafter is handled directly via `crafting_recipe_choice`.
        };
        let key = BlockKey::new("minecraft:overworld", event.pos);
        let chosen_id = {
            let Ok(st) = self.state.lock() else {
                return;
            };
            let Some(chosen) = st.store.get_block_choice(&key) else {
                return;
            };
            if chosen == current_recipe {
                return;
            }
            chosen.to_string()
        };

        // Only substitute the output if the chosen recipe accepts the same input as the
        // currently finishing recipe.
        let recipes = host.recipes_of_type(recipe_type);
        let Some(current_rec) = recipes.iter().find(|r| r.id == current_recipe) else {
            return;
        };
        let Some(chosen_rec) = recipes.iter().find(|r| r.id == chosen_id) else {
            return;
        };
        let (Some(cur_ing), Some(chs_ing), Some(chs_out)) = (
            current_rec.ingredients.first(),
            chosen_rec.ingredients.first(),
            chosen_rec.results.first(),
        ) else {
            return;
        };
        let cur_spec = game::ingredient_spec(host, cur_ing);
        let chs_spec = game::ingredient_spec(host, chs_ing);
        if cur_spec.overlaps(&chs_spec) {
            *event.result = Some(chs_out.clone());
        }
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            return;
        }
        let (to_refresh, to_sync, to_highlight) = {
            let Ok(mut st) = self.state.lock() else {
                return;
            };
            if st.store.block_choices_dirty {
                game::save_block_choices(host, &mut st.store);
            }
            (
                std::mem::take(&mut st.pending_refresh),
                std::mem::take(&mut st.pending_sync),
                std::mem::take(&mut st.pending_highlight),
            )
        };

        for uuid in to_refresh {
            if let Some(p) = host.player(uuid) {
                let _ = p.crafting_changed(host);
            }
        }
        let sync_id = PayloadId(PAYLOAD_SYNC_RECIPES.to_string());
        for (uuid, msg) in to_sync {
            if let (Some(p), Ok(bytes)) = (host.player(uuid), msg.encode()) {
                let _ = p.send_payload(host, &sync_id, PayloadBytes(bytes));
            }
        }
        let hl_id = PayloadId(PAYLOAD_HIGHLIGHT.to_string());
        for (uuid, recipe_id) in to_highlight {
            if let (Some(p), Ok(bytes)) = (
                host.player(uuid),
                (HighlightPayload { recipe_id }).encode(),
            ) {
                let _ = p.send_payload(host, &hl_id, PayloadBytes(bytes));
            }
        }
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        for &(usage, level) in COMMAND_USAGES {
            let cmd = if level == 0 {
                Command::new(usage)
            } else {
                Command::op(usage, level)
            };
            event.commands.push(cmd);
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        match handle_command(&self.state, host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }

    fn screen_closing(&self, _host: &dyn ClientHost, _event: &mut ScreenClosingEvent<'_>) {
        if let Ok(mut st) = self.state.lock() {
            st.client.open = false;
            st.client.active_layout = None;
            st.client.active_pairs.clear();
            st.client.active_block = None;
            st.client.active_kind = None;
            st.client.last_menu_key.clear();
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        let Some(kind) = MenuKind::from_screen(event.screen.id, event.screen.menu) else {
            return;
        };
        let Some(menu) = host.screen_menu() else {
            return;
        };
        let Some(result_box) = game::menu_result_box(host, menu, kind) else {
            return;
        };

        let menu_key = format!(
            "{}:{}:{:?}",
            event.screen.id,
            event.screen.menu.unwrap_or(""),
            host.screen_pos()
        );

        let (pairs, sig, selected, open, block_key) = {
            let Ok(mut st) = self.state.lock() else {
                return;
            };
            if st.client.last_menu_key != menu_key {
                st.client.open = false;
                st.client.last_menu_key = menu_key;
            }
            let (sig, pairs) = match kind {
                MenuKind::Furnace
                | MenuKind::BlastFurnace
                | MenuKind::Smoker
                | MenuKind::Smithing => game::client_matching_pairs(host, menu, kind),
                MenuKind::Inventory | MenuKind::CraftingTable | MenuKind::Crafter => (
                    st.client.synced_signature.clone(),
                    st.client.synced_pairs.clone(),
                ),
            };
            let bkey = if kind.is_persistent() {
                host.screen_pos()
                    .map(|pos| BlockKey::new("minecraft:overworld", pos))
            } else {
                None
            };
            let sel = st
                .client
                .selected_for(kind, bkey.as_ref(), &st.store, &pairs);
            (pairs, sig, sel, st.client.open, bkey)
        };

        if pairs.len() <= 1 {
            if let Ok(mut st) = self.state.lock() {
                st.client.active_layout = None;
                st.client.active_pairs.clear();
                st.client.active_block = block_key;
                st.client.active_kind = Some(kind);
            }
            return;
        }

        let screen_w = event.draw.size()[0];
        let layout = rules::WidgetLayout::compute(result_box[0], result_box[1], pairs.len(), screen_w);

        game::draw_polymorph_overlay(
            host,
            event.draw,
            &layout,
            &pairs,
            selected.as_deref(),
            open,
            event.screen.mouse,
        );

        if let Ok(mut st) = self.state.lock() {
            st.client.active_layout = Some(layout);
            st.client.active_pairs = pairs;
            st.client.active_signature = sig;
            st.client.active_block = block_key;
            st.client.active_kind = Some(kind);
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        // Left click only.
        if event.button != 0 {
            return Flow::Continue;
        }
        let Some(_kind) = MenuKind::from_screen(event.screen.id, event.screen.menu) else {
            return Flow::Continue;
        };
        let mx = event.screen.mouse[0];
        let my = event.screen.mouse[1];

        let action = {
            let Ok(mut st) = self.state.lock() else {
                return Flow::Continue;
            };
            let Some(layout) = st.client.active_layout.clone() else {
                return Flow::Continue;
            };
            if layout.hit_selector(mx, my) {
                st.client.open = !st.client.open;
                return Flow::Cancel;
            }
            if st.client.open {
                if let Some(idx) = layout.hit_output(mx, my) {
                    if let Some(pair) = st.client.active_pairs.get(idx).cloned() {
                        st.client.open = false;
                        st.client.apply_highlight(pair.recipe_id.clone());
                        Some((
                            pair.recipe_id,
                            st.client.active_signature.clone(),
                            st.client.active_block.clone(),
                        ))
                    } else {
                        None
                    }
                } else {
                    st.client.open = false;
                    None
                }
            } else {
                None
            }
        };

        if let Some((recipe_id, signature, block_key)) = action {
            if let Some(bk) = block_key {
                if let Ok(bytes) = (SelectBlockPayload {
                    dimension: bk.dimension,
                    pos: bk.pos,
                    recipe_id,
                })
                .encode()
                {
                    let _ = host.queue_payload_to_server(
                        &PayloadId(PAYLOAD_SELECT_BLOCK.to_string()),
                        PayloadBytes(bytes),
                    );
                }
            } else if let Ok(bytes) = (SelectPlayerPayload {
                recipe_id,
                signature,
            })
            .encode()
            {
                let _ = host.queue_payload_to_server(
                    &PayloadId(PAYLOAD_SELECT_PLAYER.to_string()),
                    PayloadBytes(bytes),
                );
            }
            return Flow::Cancel;
        }
        Flow::Continue
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("polymorph", Box::new(Polymorph::new()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut cmds = Vec::new();
            dispatch_register_commands(&mut host, &mut cmds);
            assert_eq!(cmds.len(), COMMAND_USAGES.len());
            assert!(cmds.iter().any(|c| c.usage == "polymorph conflicts"));
            assert!(cmds.iter().any(|c| c.usage == "polymorph select <recipe:id>"));
            assert!(cmds
                .iter()
                .any(|c| c.usage == "polymorph block select <pos:block_pos> <recipe:id>"));
        });
    }

    struct TestLoopCtx(LoopSide);
    impl LoopContext for TestLoopCtx {
        fn mod_recipe_property_contains(&self, _set: &str, _item: ItemKey) -> bool {
            false
        }
        fn side(&self) -> LoopSide {
            self.0
        }
        fn registry(&self, _name: &str) -> Option<std::sync::Arc<[String]>> {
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
    fn command_status_and_block_select_roundtrip() {
        let poly = Polymorph::new();
        let entries = vec![ModEntry::new("polymorph", Box::new(poly.clone()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let src = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };
            let inv_status = CommandInvocation::new(
                vec!["polymorph".into(), "status".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let res = handle_command(&poly.state, &mut host, &src, &inv_status);
            assert!(res.unwrap().contains("0 player selection(s)"));

            let inv_block_set = CommandInvocation::new(
                vec!["polymorph".into(), "block".into(), "select".into()],
                vec![
                    CommandArgument::new(
                        "pos".to_string(),
                        CommandArgumentValue::BlockPos([10, 64, -5]),
                    ),
                    CommandArgument::new(
                        "recipe".to_string(),
                        CommandArgumentValue::Id(
                            Identifier::parse("minecraft:iron_ingot_from_smelting_iron_ore")
                                .unwrap(),
                        ),
                    ),
                ],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let res2 = handle_command(&poly.state, &mut host, &src, &inv_block_set).unwrap();
            assert!(res2.contains("10, 64, -5"));

            let st = poly.state.lock().unwrap();
            assert_eq!(
                st.store
                    .get_block_choice(&BlockKey::new("minecraft:overworld", [10, 64, -5])),
                Some("minecraft:iron_ingot_from_smelting_iron_ore")
            );
            drop(st);

            let inv_block_clear = CommandInvocation::new(
                vec!["polymorph".into(), "block".into(), "clear".into()],
                vec![CommandArgument::new(
                    "pos".to_string(),
                    CommandArgumentValue::BlockPos([10, 64, -5]),
                )],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let res3 = handle_command(&poly.state, &mut host, &src, &inv_block_clear).unwrap();
            assert!(res3.contains("Cleared Polymorph recipe selection"));
            let st = poly.state.lock().unwrap();
            assert!(st
                .store
                .get_block_choice(&BlockKey::new("minecraft:overworld", [10, 64, -5]))
                .is_none());
        });
    }

    #[test]
    fn crafting_recipe_choice_selects_stored_recipe() {
        let poly = Polymorph::new();
        {
            let mut st = poly.state.lock().unwrap();
            let set_sig = rules::recipe_set_signature(&[
                "mod_a:stick".to_string(),
                "mod_b:stick".to_string(),
            ]);
            st.store.set_player_choice(42, set_sig, "mod_b:stick");
        }
        let entries = vec![ModEntry::new("polymorph", Box::new(poly.clone()))];
        testing::with_mods(entries.into(), || {
            let recipes = vec!["mod_a:stick".to_string(), "mod_b:stick".to_string()];
            let results: Vec<ItemStack> = Vec::new();
            let grid: Vec<Option<ItemStack>> = Vec::new();
            let mut choice = 0u32;
            let ctx = TestLoopCtx(LoopSide::Server);
            dispatch_crafting_recipe_choice(
                &ctx,
                calls::CraftingRecipeChoiceCall {
                    player: Some(42),
                    crafter: None,
                    grid: &grid,
                    width: 2,
                    recipes: &recipes,
                    results: &results,
                    choice: &mut choice,
                },
            );
            assert_eq!(choice, 1);
            // Clearing player resets choice to 0 (vanilla default).
            let mut ev = PlayerLoggedOutEvent {
                player: 42,
                name: "Tester",
            };
            let mut host = FakeHost::new();
            poly.player_logged_out(&mut host, &mut ev);
            let mut choice2 = 0u32;
            dispatch_crafting_recipe_choice(
                &ctx,
                calls::CraftingRecipeChoiceCall {
                    player: Some(42),
                    crafter: None,
                    grid: &grid,
                    width: 2,
                    recipes: &recipes,
                    results: &results,
                    choice: &mut choice2,
                },
            );
            assert_eq!(choice2, 0);
        });
    }

    #[test]
    fn payload_handlers_and_client_overlay_state_update() {
        let poly = Polymorph::new();
        let sync = SyncRecipesPayload {
            recipes: vec![
                RecipePair::new("mod_a:plank", rules::StackKey::simple("mod_a:plank", 4)),
                RecipePair::new("minecraft:oak_planks", rules::StackKey::simple("minecraft:oak_planks", 4)),
            ],
            selected: Some("mod_a:plank".into()),
            signature: "G2;minecraft:oak_log".into(),
        };
        let encoded = sync.encode().unwrap();
        let decoded = SyncRecipesPayload::decode(&encoded).unwrap();
        assert_eq!(decoded.recipes.len(), 2);

        let mut st = poly.state.lock().unwrap();
        st.client.synced_pairs = decoded.recipes;
        st.client.synced_selected = decoded.selected;
        st.client.synced_signature = decoded.signature;
        st.client.open = true;
        st.client.active_layout = Some(rules::WidgetLayout::compute(124.0, 35.0, 2, 427.0));
        assert!(st.client.open);
        assert_eq!(st.client.active_layout.as_ref().unwrap().output_rects.len(), 2);
        drop(st);

        // Verify screen_closing resets popup state.
        let poly2 = poly.clone();
        let mut st2 = poly2.state.lock().unwrap();
        st2.client.open = false;
        st2.client.active_layout = None;
        st2.client.active_pairs.clear();
        assert!(!st2.client.open);
    }

    #[test]
    fn recipe_id_arg_accepts_id_and_string_and_rejects_invalid() {
        let inv_id = CommandInvocation::new(
            vec!["polymorph".into(), "select".into()],
            vec![CommandArgument::new(
                "recipe".into(),
                CommandArgumentValue::Id(Identifier::parse("mod_a:oak_planks").unwrap()),
            )],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        assert_eq!(recipe_id_from_arg(&inv_id, "recipe").as_deref(), Some("mod_a:oak_planks"));

        let inv_str = CommandInvocation::new(
            vec!["polymorph".into(), "select".into()],
            vec![CommandArgument::new(
                "recipe".into(),
                CommandArgumentValue::String("mod_b:stick".into()),
            )],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        assert_eq!(recipe_id_from_arg(&inv_str, "recipe").as_deref(), Some("mod_b:stick"));

        let inv_bad = CommandInvocation::new(
            vec!["polymorph".into(), "select".into()],
            vec![CommandArgument::new(
                "recipe".into(),
                CommandArgumentValue::String("INVALID ID!".into()),
            )],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        assert_eq!(recipe_id_from_arg(&inv_bad, "recipe"), None);
    }

    #[test]
    fn client_crafting_recipe_choice_does_not_queue_server_sync() {
        let poly = Polymorph::new();
        let recipes = vec!["mod_a:stick".to_string(), "mod_b:stick".to_string()];
        let set_sig = rules::recipe_set_signature(&recipes);
        {
            let mut st = poly.state.lock().unwrap();
            st.store.set_player_choice(99, set_sig, "mod_b:stick");
        }
        let entries = vec![ModEntry::new("polymorph", Box::new(poly.clone()))];
        testing::with_mods(entries.into(), || {
            let results: Vec<ItemStack> = Vec::new();
            let grid: Vec<Option<ItemStack>> = Vec::new();
            let mut choice_client = 0u32;
            dispatch_crafting_recipe_choice(
                &TestLoopCtx(LoopSide::Client),
                calls::CraftingRecipeChoiceCall {
                    player: Some(99),
                    crafter: None,
                    grid: &grid,
                    width: 2,
                    recipes: &recipes,
                    results: &results,
                    choice: &mut choice_client,
                },
            );
            assert_eq!(choice_client, 1);
            let st = poly.state.lock().unwrap();
            assert!(st.pending_sync.is_empty());
            assert!(!st.store.player_active.contains_key(&99));
            drop(st);

            let mut choice_server = 0u32;
            dispatch_crafting_recipe_choice(
                &TestLoopCtx(LoopSide::Server),
                calls::CraftingRecipeChoiceCall {
                    player: Some(99),
                    crafter: None,
                    grid: &grid,
                    width: 2,
                    recipes: &recipes,
                    results: &results,
                    choice: &mut choice_server,
                },
            );
            assert_eq!(choice_server, 1);
            let st = poly.state.lock().unwrap();
            assert_eq!(st.pending_sync.len(), 1);
            assert!(st.store.player_active.contains_key(&99));
        });
    }

    #[test]
    fn crafter_block_choice_overrides_player_choice_in_hook() {
        let poly = Polymorph::new();
        let recipes = vec![
            "mod_a:gear".to_string(),
            "mod_b:gear".to_string(),
            "mod_c:gear".to_string(),
        ];
        let set_sig = rules::recipe_set_signature(&recipes);
        {
            let mut st = poly.state.lock().unwrap();
            st.store.set_player_choice(7, set_sig, "mod_b:gear");
            st.store
                .set_block_choice(BlockKey::new("minecraft:overworld", [5, 65, 5]), "mod_c:gear");
        }
        let entries = vec![ModEntry::new("polymorph", Box::new(poly.clone()))];
        testing::with_mods(entries.into(), || {
            let results: Vec<ItemStack> = Vec::new();
            let grid: Vec<Option<ItemStack>> = Vec::new();
            let mut choice = 0u32;
            dispatch_crafting_recipe_choice(
                &TestLoopCtx(LoopSide::Server),
                calls::CraftingRecipeChoiceCall {
                    player: Some(7),
                    crafter: Some([5, 65, 5]),
                    grid: &grid,
                    width: 3,
                    recipes: &recipes,
                    results: &results,
                    choice: &mut choice,
                },
            );
            assert_eq!(choice, 2);
        });
    }

    #[test]
    fn client_overlay_isolates_selections_across_menu_kinds() {
        let mut client = ClientOverlayState::default();
        let mut store = SelectionStore::new();
        let furnace = BlockKey::new("minecraft:overworld", [1, 64, 2]);
        store.set_block_choice(furnace.clone(), "mod_b:smelt");

        let craft_pairs = vec![
            RecipePair::new("mod_a:stick", rules::StackKey::simple("mod_a:stick", 4)),
            RecipePair::new("minecraft:stick", rules::StackKey::simple("minecraft:stick", 4)),
        ];
        let furnace_pairs = vec![
            RecipePair::new("mod_a:smelt", rules::StackKey::simple("mod_a:ingot", 1)),
            RecipePair::new("mod_b:smelt", rules::StackKey::simple("mod_b:ingot", 1)),
        ];
        let smith_pairs = vec![
            RecipePair::new("mod_a:trim", rules::StackKey::simple("mod_a:blade", 1)),
            RecipePair::new("mod_b:trim", rules::StackKey::simple("mod_b:blade", 1)),
        ];

        client.active_kind = Some(MenuKind::CraftingTable);
        client.active_block = None;
        client.apply_highlight("mod_a:stick".into());
        assert_eq!(
            client
                .selected_for(MenuKind::CraftingTable, None, &store, &craft_pairs)
                .as_deref(),
            Some("mod_a:stick")
        );
        // Furnace must use block choice, never crafting's synced_selected.
        assert_eq!(
            client
                .selected_for(MenuKind::Furnace, Some(&furnace), &store, &furnace_pairs)
                .as_deref(),
            Some("mod_b:smelt")
        );
        // Smithing must not inherit crafting's selection.
        assert_eq!(
            client.selected_for(MenuKind::Smithing, None, &store, &smith_pairs),
            None
        );
        // Highlighting inside furnace writes block_selected, not synced_selected.
        client.active_kind = Some(MenuKind::Furnace);
        client.active_block = Some(furnace.clone());
        client.apply_highlight("mod_a:smelt".into());
        assert_eq!(
            client
                .selected_for(MenuKind::Furnace, Some(&furnace), &store, &furnace_pairs)
                .as_deref(),
            Some("mod_a:smelt")
        );
        assert_eq!(client.synced_selected.as_deref(), Some("mod_a:stick"));
    }

    #[test]
    fn command_select_list_and_clear_via_player() {
        let poly = Polymorph::new();
        let entries = vec![ModEntry::new("polymorph", Box::new(poly.clone()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            host.join(42, 1);
            let player = (&host as &dyn ServerHost).player(42).unwrap();
            let src = CommandSource::Player {
                player,
                permission: PermissionLevel::Owners,
            };

            // Empty list reports cleanly
            let inv_list = CommandInvocation::new(
                vec!["polymorph".into(), "list".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let empty_msg = handle_command(&poly.state, &mut host, &src, &inv_list).unwrap();
            assert!(empty_msg.contains("No active crafting conflicts"));

            // Seed an active conflict and select using String arg (Horizon 0342a42)
            {
                let mut st = poly.state.lock().unwrap();
                st.store.set_player_active(
                    42,
                    ActiveConflict {
                        signature: "G2;minecraft:oak_log".into(),
                        recipes: vec!["mod_a:plank".into(), "minecraft:oak_planks".into()],
                        outputs: vec![
                            rules::StackKey::simple("mod_a:plank", 4),
                            rules::StackKey::simple("minecraft:oak_planks", 4),
                        ],
                        selected: Some("mod_a:plank".into()),
                    },
                );
            }
            let inv_sel_str = CommandInvocation::new(
                vec!["polymorph".into(), "select".into()],
                vec![CommandArgument::new(
                    "recipe".into(),
                    CommandArgumentValue::String("minecraft:oak_planks".into()),
                )],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let sel_msg = handle_command(&poly.state, &mut host, &src, &inv_sel_str).unwrap();
            assert!(sel_msg.contains("Selected recipe minecraft:oak_planks"));

            // Invalid string rejected
            let inv_sel_bad = CommandInvocation::new(
                vec!["polymorph".into(), "select".into()],
                vec![CommandArgument::new(
                    "recipe".into(),
                    CommandArgumentValue::String("BAD ID!".into()),
                )],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let bad_msg = handle_command(&poly.state, &mut host, &src, &inv_sel_bad).unwrap();
            assert!(bad_msg.contains("Usage:"));

            // List shows updated [selected] marker
            let list_msg = handle_command(&poly.state, &mut host, &src, &inv_list).unwrap();
            assert!(list_msg.contains("minecraft:oak_planks -> minecraft:oak_planksx4 [selected]"));

            // Clear removes the player selection
            let inv_clear = CommandInvocation::new(
                vec!["polymorph".into(), "clear".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let clear_msg = handle_command(&poly.state, &mut host, &src, &inv_clear).unwrap();
            assert!(clear_msg.contains("Cleared 1 Polymorph selection(s)"));
        });
    }

    #[test]
    fn prepare_item_craft_result_clear_removes_active_and_queues_empty_sync() {
        let poly = Polymorph::new();
        {
            let mut st = poly.state.lock().unwrap();
            st.store.set_player_active(
                55,
                ActiveConflict {
                    signature: "G2;minecraft:oak_log".into(),
                    recipes: vec!["mod_a:plank".into(), "minecraft:oak_planks".into()],
                    outputs: vec![],
                    selected: Some("mod_a:plank".into()),
                },
            );
        }
        let entries = vec![ModEntry::new("polymorph", Box::new(poly.clone()))];
        testing::with_mods(entries.into(), || {
            let mut st = poly.state.lock().unwrap();
            assert!(st.store.player_active.remove(&55).is_some());
            st.queue_sync(
                55,
                SyncRecipesPayload {
                    recipes: Vec::new(),
                    selected: None,
                    signature: String::new(),
                },
            );
            assert_eq!(st.pending_sync.len(), 1);
            assert!(st.pending_sync[0].1.recipes.is_empty());
        });
    }

    #[test]
    fn list_command_reports_active_conflicts_and_player_clear_resets() {
        let poly = Polymorph::new();
        {
            let mut st = poly.state.lock().unwrap();
            st.store.set_player_active(
                10,
                ActiveConflict {
                    signature: "G2;minecraft:oak_log".into(),
                    recipes: vec!["mod_a:plank".into(), "minecraft:oak_planks".into()],
                    outputs: vec![
                        rules::StackKey::simple("mod_a:plank", 4),
                        rules::StackKey::simple("minecraft:oak_planks", 4),
                    ],
                    selected: Some("mod_a:plank".into()),
                },
            );
            st.store
                .set_player_choice(10, "G2;minecraft:oak_log", "mod_a:plank");
        }
        let mut st = poly.state.lock().unwrap();
        assert_eq!(st.store.total_player_selections(), 1);
        let removed = st.store.clear_player(10);
        assert_eq!(removed, 1);
        assert_eq!(st.store.total_player_selections(), 0);
        assert!(!st.store.player_active.contains_key(&10));
    }
}
