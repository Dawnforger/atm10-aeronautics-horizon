//! Horizon port of Polymorphic Energistics (`polyeng`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, tested in `tests/logic/`).
//! Horizon hooks, custom payloads, commands, and GUI overlay live here.

pub mod rules;
mod game;

use mod_api::*;
use rules::{
    AE2WTLIB_MOD_ID, AE2_MOD_ID, ConflictSnapshot, EncodingMode, Fnv1aHasher, POLYMORPH_MOD_ID,
    SELECT_CHANNEL, SelectMessage, SelectOutcome, SelectionStore, TerminalKind,
};
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Arc, Mutex};

/// Default crafting result slot offset in AE2 crafting/pattern terminals (GUI pixels relative to screen origin).
const DEFAULT_OUTPUT_SLOT_REL: [i32; 2] = [124, 35];

/// Sentinel UUID used only for server-console `/polyeng` commands without an executing player.
const CONSOLE_PLAYER_ID: u128 = 0;

/// Client-side overlay tracking state derived from `screen_init_post_v2` and `crafting_recipe_choice`.
#[derive(Default)]
struct ClientOverlay {
    active_kind: Option<TerminalKind>,
    last_local_uuid: Option<u128>,
    screen_origin: [f32; 2],
    mouse: [f32; 2],
    popup_open: bool,
    encoding_mode: EncodingMode,
    offsets_dirty: bool,
}

/// Runtime presence of optional companion mods (`ae2`, `ae2wtlib`, `polymorph`).
#[derive(Clone, Copy, Debug, Default)]
struct CompatFlags {
    ae2: bool,
    ae2wtlib: bool,
    polymorph: bool,
}

impl CompatFlags {
    fn from_mods(mods: &LoadedMods) -> Self {
        Self {
            ae2: mods.get(AE2_MOD_ID).is_some(),
            ae2wtlib: mods.get(AE2WTLIB_MOD_ID).is_some(),
            polymorph: mods.get(POLYMORPH_MOD_ID).is_some(),
        }
    }
}

/// Shared state across hooks and registered payload handlers.
#[derive(Default)]
pub struct PolyengState {
    selection: Mutex<SelectionStore>,
    /// Exact Horizon `ItemStack` outputs for each player's latest conflict snapshot (for GUI icon & tooltip rendering).
    result_stacks: Mutex<HashMap<u128, Vec<ItemStack>>>,
    client: Mutex<ClientOverlay>,
    compat: Mutex<CompatFlags>,
}

/// Shared deterministic `crafting_recipe_choice` handler body.
///
/// Updates the player's conflict snapshot and result stacks, then overrides `choice`
/// only when `polyeng` holds an explicit preference present in `recipes`.
fn apply_crafting_recipe_choice(
    state: &PolyengState,
    player: u128,
    width: u32,
    grid: &[Option<ItemStack>],
    recipes: &[String],
    results: &[ItemStack],
    choice: &mut u32,
) {
    let Ok(mut store) = state.selection.lock() else {
        return;
    };
    if recipes.len() > 1 {
        // Deterministic signature from width, grid items/counts, and matching recipe IDs.
        let mut hasher = Fnv1aHasher::default();
        hasher.write_bytes(&width.to_le_bytes());
        for cell in grid {
            match cell {
                Some(stack) => {
                    hasher.write_bytes(&[1]);
                    stack.item().hash(&mut hasher);
                    hasher.write_bytes(&stack.count().to_le_bytes());
                }
                None => hasher.write_bytes(&[0]),
            }
        }
        for r in recipes {
            hasher.write_bytes(r.as_bytes());
            hasher.write_bytes(&[0]);
        }
        let sig = hasher.finish_u64();
        let result_labels: Vec<String> = recipes.to_vec();
        store.record_conflicts(player, recipes, &result_labels, sig, width);
        if let Ok(mut stacks) = state.result_stacks.lock() {
            stacks.insert(player, results.to_vec());
        }
    } else {
        store.record_conflicts(player, &[], &[], 0, width);
        if let Ok(mut stacks) = state.result_stacks.lock() {
            stacks.remove(&player);
        }
    }

    // Only override when polyeng holds an explicit selection present in recipes.
    // This lets polymorph (or vanilla index 0) stay in charge otherwise.
    if let Some(selected) = store.choose_index(player, recipes) {
        *choice = selected;
    }
}

/// Apply a decoded client->server `SelectMessage` with strict server authority.
///
/// Recipe selections must match the player's currently recorded conflict snapshot,
/// mirroring `BaseTerminalWidget.selectRecipe` validating against active recipes.
fn apply_payload_message(state: &PolyengState, player: u128, msg: SelectMessage) -> SelectOutcome {
    let Ok(mut store) = state.selection.lock() else {
        return SelectOutcome::AlreadyClear;
    };
    match msg {
        SelectMessage::SelectRecipe(id) => store.select_recipe(player, &id, true),
        SelectMessage::Clear => store.clear_player(player),
        SelectMessage::SetMode(mode) => {
            store.set_encoding_mode(player, mode);
            SelectOutcome::Unchanged(mode.as_str().to_owned())
        }
    }
}

/// Serverbound handler for `polyeng:select_recipe`.
struct SelectRecipePayload(Arc<PolyengState>);

impl IPayloadHandler for SelectRecipePayload {
    fn handle(
        &self,
        bytes: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        let failed = |e| PayloadHandleError::Failed(format!("{e:?}"));
        let player = context.player().map_err(failed)?.uuid();
        let Some(msg) = SelectMessage::decode(&bytes.0) else {
            return Ok(());
        };
        let _ = apply_payload_message(&self.0, player, msg);
        Ok(())
    }
}

fn select_channel() -> PayloadId {
    PayloadId(SELECT_CHANNEL.into())
}

const COMMANDS: &[&str] = &[
    "polyeng status",
    "polyeng list",
    "polyeng select <recipe:id>",
    "polyeng pick <index:integer>",
    "polyeng clear",
    "polyeng mode <mode:word>",
];

#[derive(Default)]
pub struct Polyeng {
    state: Arc<PolyengState>,
}

impl Polyeng {
    fn reset_client_screen_overlay(&self) {
        if let Ok(mut client) = self.state.client.lock() {
            client.active_kind = None;
            client.popup_open = false;
        }
    }

    fn command_target_uuid(
        _host: &mut dyn ServerHost,
        source: &CommandSource,
        invocation: &CommandInvocation,
    ) -> u128 {
        if let Some(p) = invocation.player() {
            return p.uuid();
        }
        if let CommandSource::Player { player, .. } = source {
            return player.uuid();
        }
        CONSOLE_PLAYER_ID
    }

    fn execute_command(
        &self,
        host: &mut dyn ServerHost,
        source: &CommandSource,
        invocation: &CommandInvocation,
    ) -> Option<String> {
        let lits = &invocation.literals;
        if lits.first().map(String::as_str) != Some(rules::MOD_ID) {
            return None;
        }
        let target = Self::command_target_uuid(host, source, invocation);
        let compat = self.state.compat.lock().map(|c| *c).unwrap_or_default();
        let sub = lits.get(1).map(String::as_str).unwrap_or("status");
        let mut store = self.state.selection.lock().ok()?;
        match sub {
            "status" => {
                let conflict_count = store
                    .last_conflicts(target)
                    .map_or(0, |c| c.recipes.len());
                let mode = store
                    .terminal(target)
                    .map_or(EncodingMode::Crafting, |t| t.encoding_mode);
                Some(rules::format_status(
                    compat.ae2,
                    compat.ae2wtlib,
                    compat.polymorph,
                    store.preferred(target),
                    conflict_count,
                    mode,
                ))
            }
            "list" => Some(rules::format_conflict_list(
                store.last_conflicts(target),
                store.preferred(target),
            )),
            "select" => {
                let Some(CommandArgumentValue::String(id)) = invocation.argument("recipe") else {
                    return Some("polyeng: missing <recipe:id>".to_owned());
                };
                match store.select_recipe(target, id, false) {
                    SelectOutcome::Applied(r) => {
                        Some(format!("polyeng: selected {r}"))
                    }
                    SelectOutcome::Unchanged(r) => {
                        Some(format!("polyeng: already selected {r}"))
                    }
                    SelectOutcome::InvalidId => {
                        Some(format!("polyeng: invalid recipe id '{id}'"))
                    }
                    SelectOutcome::NotInAvailableRecipes => {
                        Some(format!("polyeng: recipe '{id}' not in current conflicts"))
                    }
                    SelectOutcome::Cleared | SelectOutcome::AlreadyClear => {
                        Some("polyeng: cleared selection".to_owned())
                    }
                }
            }
            "pick" => {
                let Some(CommandArgumentValue::Integer(idx)) = invocation.argument("index") else {
                    return Some("polyeng: missing <index:integer>".to_owned());
                };
                match store.pick_index(target, *idx) {
                    Ok(r) => Some(format!("polyeng: selected [{idx}] {r}")),
                    Err(msg) => Some(format!("polyeng: {msg}")),
                }
            }
            "clear" => match store.clear_player(target) {
                SelectOutcome::Cleared => Some("polyeng: cleared selection".to_owned()),
                _ => Some("polyeng: no active selection to clear".to_owned()),
            },
            "mode" => {
                let Some(CommandArgumentValue::String(raw)) = invocation.argument("mode") else {
                    return Some("polyeng: missing <mode:word>".to_owned());
                };
                let Some(mode) = EncodingMode::parse(raw) else {
                    return Some(
                        "polyeng: unknown mode (use crafting, processing, smithing, stonecutting)"
                            .to_owned(),
                    );
                };
                store.set_encoding_mode(target, mode);
                if target == CONSOLE_PLAYER_ID
                    && let Ok(mut client) = self.state.client.lock()
                {
                    client.encoding_mode = mode;
                    if mode != EncodingMode::Crafting {
                        client.popup_open = false;
                    }
                }
                Some(format!("polyeng: pattern mode set to {}", mode.as_str()))
            }
            _ => None,
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Polyeng {
    fn register(&self, r: &mut dyn Registrar, ctx: &RegistrationContext) {
        if let Ok(mut compat) = self.state.compat.lock() {
            *compat = CompatFlags::from_mods(ctx.mods());
        }
        r.payload_handlers()
            .registrar("1")
            .play_to_server(select_channel(), Arc::new(SelectRecipePayload(self.state.clone())));
    }

    fn crafting_recipe_choice(
        &self,
        context: &dyn LoopContext,
        event: &mut CraftingRecipeChoiceEvent<'_>,
    ) {
        let Some(player) = event.player else {
            return;
        };
        if let Ok(mut compat) = self.state.compat.lock() {
            *compat = CompatFlags::from_mods(&context.mods());
        }
        apply_crafting_recipe_choice(
            &self.state,
            player,
            event.width,
            event.grid,
            event.recipes,
            event.results,
            &mut event.choice,
        );
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        match self.execute_command(host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                game::feedback(host, line);
                Flow::Cancel
            }
        }
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _event: &mut ServerTickEvent<'_>) {
        let pending = self
            .state
            .selection
            .lock()
            .map(|mut store| store.take_pending_refreshes())
            .unwrap_or_default();
        if !pending.is_empty() {
            game::flush_pending_refreshes(host, pending);
        }
    }

    fn menu_closed(&self, _host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        if let Ok(mut store) = self.state.selection.lock() {
            store.on_menu_closed(event.uuid);
        }
        if let Ok(mut stacks) = self.state.result_stacks.lock() {
            stacks.remove(&event.uuid);
        }
    }

    fn screen_init_post_v2(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenInitPostV2Event<'_>,
    ) {
        let kind = rules::classify_terminal_menu(event.screen.menu);
        if let Ok(mut client) = self.state.client.lock() {
            client.active_kind = kind;
            client.screen_origin = [event.screen.rect[0], event.screen.rect[1]];
            client.mouse = event.screen.mouse;
            client.offsets_dirty = true;
            if kind.is_none() {
                client.popup_open = false;
            }
        }
    }

    fn screen_closing(&self, _host: &dyn ClientHost, _event: &mut ScreenClosingEvent<'_>) {
        self.reset_client_screen_overlay();
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        // Only handle left-click on active AE2 crafting/pattern terminals.
        if event.button != 0 {
            return Flow::Continue;
        }
        let Some(kind) = rules::classify_terminal_menu(event.screen.menu) else {
            return Flow::Continue;
        };
        let ae2wtlib_loaded = self.state.compat.lock().map_or(false, |c| c.ae2wtlib);

        let local_uuid = host.local_player().map(PlayerRef::uuid);
        if let Some(uuid) = local_uuid
            && let Ok(mut client) = self.state.client.lock()
        {
            client.last_local_uuid = Some(uuid);
        }
        let (popup_open, fallback_mode) = self
            .state
            .client
            .lock()
            .map_or((false, EncodingMode::Crafting), |c| {
                (c.popup_open, c.encoding_mode)
            });
        let encoding_mode = local_uuid
            .and_then(|uuid| {
                self.state
                    .selection
                    .lock()
                    .ok()?
                    .terminal(uuid)
                    .map(|t| t.encoding_mode)
            })
            .unwrap_or(fallback_mode);
        if kind == TerminalKind::PatternEncodingTerminal
            && encoding_mode != EncodingMode::Crafting
        {
            return Flow::Continue;
        }

        let conflicts: Option<ConflictSnapshot> = local_uuid
            .and_then(|uuid| self.state.selection.lock().ok()?.last_conflicts(uuid).cloned());
        let Some(conflicts) = conflicts else {
            return Flow::Continue;
        };
        if conflicts.recipes.len() <= 1 {
            return Flow::Continue;
        }

        let origin = [event.screen.rect[0], event.screen.rect[1]];
        if let Ok(mut client) = self.state.client.lock() {
            client.screen_origin = origin;
            client.mouse = event.screen.mouse;
        }
        let layout = rules::compute_widget_layout(
            kind,
            origin,
            DEFAULT_OUTPUT_SLOT_REL,
            ae2wtlib_loaded,
            conflicts.recipes.len(),
            popup_open,
        );

        if layout.selector.contains(event.screen.mouse) {
            if let Ok(mut client) = self.state.client.lock() {
                client.popup_open = !client.popup_open;
            }
            return Flow::Cancel;
        }

        for (idx, rect) in &layout.popup_buttons {
            if rect.contains(event.screen.mouse) {
                if let Some(recipe_id) = conflicts.recipes.get(*idx) {
                    if let Some(encoded) = SelectMessage::SelectRecipe(recipe_id.clone()).encode() {
                        let _ = host.queue_payload_to_server(&select_channel(), PayloadBytes(encoded));
                    }
                    if let Some(uuid) = local_uuid
                        && let Ok(mut store) = self.state.selection.lock()
                    {
                        let _ = store.select_recipe(uuid, recipe_id, true);
                    }
                }
                if let Ok(mut client) = self.state.client.lock() {
                    client.popup_open = false;
                }
                return Flow::Cancel;
            }
        }

        // Clicking outside an open popup dismisses it without swallowing the container click.
        if popup_open
            && let Ok(mut client) = self.state.client.lock()
        {
            client.popup_open = false;
        }
        Flow::Continue
    }

    fn screen_render_foreground(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenRenderForegroundEvent<'_>,
    ) {
        let Some(kind) = rules::classify_terminal_menu(event.screen.menu) else {
            return;
        };
        let origin = [event.screen.rect[0], event.screen.rect[1]];
        let mouse = event.screen.mouse;
        let (popup_open, fallback_mode) = {
            let Ok(mut client) = self.state.client.lock() else {
                return;
            };
            client.active_kind = Some(kind);
            client.screen_origin = origin;
            client.mouse = mouse;
            client.offsets_dirty = false;
            (client.popup_open, client.encoding_mode)
        };
        let Some(uuid) = host.local_player().map(PlayerRef::uuid) else {
            return;
        };
        if let Ok(mut client) = self.state.client.lock() {
            client.last_local_uuid = Some(uuid);
        }
        let (conflicts, preferred, encoding_mode) = {
            let Ok(store) = self.state.selection.lock() else {
                return;
            };
            (
                store.last_conflicts(uuid).cloned(),
                store.preferred(uuid).map(str::to_owned),
                store
                    .terminal(uuid)
                    .map_or(fallback_mode, |t| t.encoding_mode),
            )
        };
        if kind == TerminalKind::PatternEncodingTerminal
            && encoding_mode != EncodingMode::Crafting
        {
            return;
        }
        let Some(conflicts) = conflicts else {
            return;
        };
        if conflicts.recipes.len() <= 1 {
            return;
        }
        let result_stacks = self
            .state
            .result_stacks
            .lock()
            .ok()
            .and_then(|m| m.get(&uuid).cloned())
            .unwrap_or_default();
        let ae2wtlib_loaded = self.state.compat.lock().map_or(false, |c| c.ae2wtlib);
        game::draw_terminal_widget(
            host,
            event.draw,
            kind,
            origin,
            DEFAULT_OUTPUT_SLOT_REL,
            mouse,
            ae2wtlib_loaded,
            &conflicts,
            &result_stacks,
            preferred.as_deref(),
            popup_open,
        );
    }

    fn client_disconnecting(
        &self,
        _host: &dyn ClientHost,
        _event: &mut ClientDisconnectingEvent,
    ) {
        let local_uuid = self.state.client.lock().ok().and_then(|c| c.last_local_uuid);
        if let Some(uuid) = local_uuid
            && let Ok(mut stacks) = self.state.result_stacks.lock()
        {
            stacks.remove(&uuid);
        }
        if let Ok(mut client) = self.state.client.lock() {
            *client = ClientOverlay::default();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("polyeng", Box::new(Polyeng::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert!(rules::is_valid_resource_id(rules::SELECT_CHANNEL));
        });
    }

    #[test]
    fn commands_register_and_execute_status_select_clear() {
        let poly = Polyeng::default();
        let entries = vec![ModEntry::new("polyeng", Box::new(Polyeng::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut cmds = Vec::new();
            let mut reg_event = RegisterCommandsEvent { commands: &mut cmds };
            poly.register_commands(&mut host, &mut reg_event);
            assert_eq!(cmds.len(), COMMANDS.len());

            let source = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };
            let dim = DimensionKey::OVERWORLD;

            let status_inv = CommandInvocation::new(
                vec!["polyeng".into(), "status".into()],
                vec![],
                dim,
                [0.0, 64.0, 0.0],
            );
            let out = poly
                .execute_command(&mut host, &source, &status_inv)
                .expect("status handled");
            assert!(out.contains("polyeng ready"));
            assert!(out.contains("selected=none"));

            let sel_inv = CommandInvocation::new(
                vec!["polyeng".into(), "select".into()],
                vec![CommandArgument::new(
                    "recipe".into(),
                    CommandArgumentValue::String("minecraft:oak_planks".into()),
                )],
                dim,
                [0.0, 64.0, 0.0],
            );
            let sel_out = poly
                .execute_command(&mut host, &source, &sel_inv)
                .expect("select handled");
            assert_eq!(sel_out, "polyeng: selected minecraft:oak_planks");

            let clear_inv = CommandInvocation::new(
                vec!["polyeng".into(), "clear".into()],
                vec![],
                dim,
                [0.0, 64.0, 0.0],
            );
            let clr_out = poly
                .execute_command(&mut host, &source, &clear_inv)
                .expect("clear handled");
            assert_eq!(clr_out, "polyeng: cleared selection");
        });
    }

    #[test]
    fn command_mode_updates_pattern_terminal_state() {
        let poly = Polyeng::default();
        let entries = vec![ModEntry::new("polyeng", Box::new(Polyeng::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let source = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };
            let dim = DimensionKey::OVERWORLD;
            let inv = CommandInvocation::new(
                vec!["polyeng".into(), "mode".into()],
                vec![CommandArgument::new(
                    "mode".into(),
                    CommandArgumentValue::String("processing".into()),
                )],
                dim,
                [0.0, 64.0, 0.0],
            );
            let out = poly.execute_command(&mut host, &source, &inv).unwrap();
            assert_eq!(out, "polyeng: pattern mode set to processing");
            assert_eq!(
                poly.state.client.lock().unwrap().encoding_mode,
                EncodingMode::Processing
            );
        });
    }

    #[test]
    fn menu_closed_clears_transient_conflicts() {
        let poly = Polyeng::default();
        let player = 0x1234_5678u128;
        {
            let mut store = poly.state.selection.lock().unwrap();
            store.record_conflicts(
                player,
                &["a:one".into(), "b:two".into()],
                &["a:out".into(), "b:out".into()],
                42,
                3,
            );
            store.terminal_mut(player, TerminalKind::CraftingTerminal).popup_open = true;
            assert!(store.last_conflicts(player).is_some());
        }
        let entries = vec![ModEntry::new("polyeng", Box::new(Polyeng::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut event = MenuClosedEvent {
                uuid: player,
                window: 1,
            };
            poly.menu_closed(&mut host, &mut event);
            let store = poly.state.selection.lock().unwrap();
            assert!(store.last_conflicts(player).is_none());
            assert!(!store.terminal(player).unwrap().popup_open);
        });
    }

    #[test]
    fn command_pick_and_list_use_recorded_conflicts() {
        let poly = Polyeng::default();
        {
            let mut store = poly.state.selection.lock().unwrap();
            store.record_conflicts(
                CONSOLE_PLAYER_ID,
                &["mod_a:ingot".into(), "mod_b:ingot".into()],
                &["mod_a:ingot".into(), "mod_b:ingot".into()],
                7,
                3,
            );
        }
        let entries = vec![ModEntry::new("polyeng", Box::new(Polyeng::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let source = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };
            let list_inv = CommandInvocation::new(
                vec!["polyeng".into(), "list".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let list_out = poly.execute_command(&mut host, &source, &list_inv).unwrap();
            assert!(list_out.contains("[0] mod_a:ingot"));
            assert!(list_out.contains("[1] mod_b:ingot"));

            let pick_inv = CommandInvocation::new(
                vec!["polyeng".into(), "pick".into()],
                vec![CommandArgument::new(
                    "index".into(),
                    CommandArgumentValue::Integer(1),
                )],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let pick_out = poly.execute_command(&mut host, &source, &pick_inv).unwrap();
            assert_eq!(pick_out, "polyeng: selected [1] mod_b:ingot");

            let marked = poly.execute_command(&mut host, &source, &list_inv).unwrap();
            assert!(marked.contains("[1]* mod_b:ingot"));

            let bad_sel = CommandInvocation::new(
                vec!["polyeng".into(), "select".into()],
                vec![CommandArgument::new(
                    "recipe".into(),
                    CommandArgumentValue::String("NOT_VALID".into()),
                )],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let bad_out = poly.execute_command(&mut host, &source, &bad_sel).unwrap();
            assert!(bad_out.contains("invalid recipe id"));
        });
    }

    #[test]
    fn client_disconnecting_resets_overlay() {
        let poly = Polyeng::default();
        {
            let mut c = poly.state.client.lock().unwrap();
            c.active_kind = Some(TerminalKind::CraftingTerminal);
            c.popup_open = true;
            c.offsets_dirty = true;
        }
        let entries = vec![ModEntry::new("polyeng", Box::new(Polyeng::default()))];
        testing::with_mods(entries.into(), || {
            let host = FakeHost::new();
            let mut event = ClientDisconnectingEvent {};
            poly.client_disconnecting(&host, &mut event);
            let c = poly.state.client.lock().unwrap();
            assert_eq!(c.active_kind, None);
            assert!(!c.popup_open);
            assert!(!c.offsets_dirty);
        });
    }

    #[test]
    fn screen_closing_resets_overlay_and_popup() {
        let poly = Polyeng::default();
        {
            let mut c = poly.state.client.lock().unwrap();
            c.active_kind = Some(TerminalKind::WirelessCraftingTerminal);
            c.popup_open = true;
        }
        poly.reset_client_screen_overlay();
        let c = poly.state.client.lock().unwrap();
        assert_eq!(c.active_kind, None);
        assert!(!c.popup_open);
    }

    #[test]
    fn apply_payload_enforces_active_conflicts_and_handles_clear_and_mode() {
        let state = PolyengState::default();
        let p = 0xCAFE_BABEu128;
        // Without active conflicts, forged client payload selections are refused server-side.
        assert_eq!(
            apply_payload_message(&state, p, SelectMessage::SelectRecipe("forged:recipe".into())),
            SelectOutcome::NotInAvailableRecipes
        );
        {
            let mut store = state.selection.lock().unwrap();
            store.record_conflicts(
                p,
                &["mod_a:gear".into(), "mod_b:gear".into()],
                &["mod_a:gear".into(), "mod_b:gear".into()],
                123,
                3,
            );
        }
        assert_eq!(
            apply_payload_message(&state, p, SelectMessage::SelectRecipe("mod_c:other".into())),
            SelectOutcome::NotInAvailableRecipes
        );
        assert_eq!(
            apply_payload_message(&state, p, SelectMessage::SelectRecipe("mod_b:gear".into())),
            SelectOutcome::Applied("mod_b:gear".into())
        );
        assert_eq!(
            apply_payload_message(&state, p, SelectMessage::SetMode(EncodingMode::Stonecutting)),
            SelectOutcome::Unchanged("stonecutting".into())
        );
        assert_eq!(
            state.selection.lock().unwrap().terminal(p).unwrap().encoding_mode,
            EncodingMode::Stonecutting
        );
        assert_eq!(
            apply_payload_message(&state, p, SelectMessage::Clear),
            SelectOutcome::Cleared
        );
        assert_eq!(
            apply_payload_message(&state, p, SelectMessage::Clear),
            SelectOutcome::AlreadyClear
        );
    }

    #[test]
    fn command_mode_rejects_invalid_and_select_clear_idempotent() {
        let poly = Polyeng::default();
        let entries = vec![ModEntry::new("polyeng", Box::new(Polyeng::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let source = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };
            let dim = DimensionKey::OVERWORLD;

            let bad_mode = CommandInvocation::new(
                vec!["polyeng".into(), "mode".into()],
                vec![CommandArgument::new(
                    "mode".into(),
                    CommandArgumentValue::String("bogus".into()),
                )],
                dim,
                [0.0, 64.0, 0.0],
            );
            assert!(
                poly.execute_command(&mut host, &source, &bad_mode)
                    .unwrap()
                    .contains("unknown mode")
            );

            let sel = CommandInvocation::new(
                vec!["polyeng".into(), "select".into()],
                vec![CommandArgument::new(
                    "recipe".into(),
                    CommandArgumentValue::String("minecraft:oak_planks".into()),
                )],
                dim,
                [0.0, 64.0, 0.0],
            );
            assert_eq!(
                poly.execute_command(&mut host, &source, &sel).unwrap(),
                "polyeng: selected minecraft:oak_planks"
            );
            assert_eq!(
                poly.execute_command(&mut host, &source, &sel).unwrap(),
                "polyeng: already selected minecraft:oak_planks"
            );

            let neg_pick = CommandInvocation::new(
                vec!["polyeng".into(), "pick".into()],
                vec![CommandArgument::new("index".into(), CommandArgumentValue::Integer(-1))],
                dim,
                [0.0, 64.0, 0.0],
            );
            assert!(
                poly.execute_command(&mut host, &source, &neg_pick)
                    .unwrap()
                    .contains("index must be >= 0")
            );

            let oob_pick = CommandInvocation::new(
                vec!["polyeng".into(), "pick".into()],
                vec![CommandArgument::new("index".into(), CommandArgumentValue::Integer(5))],
                dim,
                [0.0, 64.0, 0.0],
            );
            assert!(
                poly.execute_command(&mut host, &source, &oob_pick)
                    .unwrap()
                    .contains("no conflicting recipe at that index")
            );

            let clr = CommandInvocation::new(
                vec!["polyeng".into(), "clear".into()],
                vec![],
                dim,
                [0.0, 64.0, 0.0],
            );
            assert_eq!(
                poly.execute_command(&mut host, &source, &clr).unwrap(),
                "polyeng: cleared selection"
            );
            assert_eq!(
                poly.execute_command(&mut host, &source, &clr).unwrap(),
                "polyeng: no active selection to clear"
            );
        });
    }

    #[test]
    fn crafting_recipe_choice_records_and_overrides_coexisting() {
        let state = PolyengState::default();
        let player = 0xDEAD_BEEFu128;
        let recipes = vec!["mod_a:ingot".to_owned(), "mod_b:ingot".to_owned()];

        // No explicit choice -> leaves choice untouched (e.g. polymorph keeps choice=1).
        let mut choice = 1u32;
        apply_crafting_recipe_choice(&state, player, 3, &[], &recipes, &[], &mut choice);
        assert_eq!(choice, 1);
        assert!(state.selection.lock().unwrap().last_conflicts(player).is_some());

        // Explicit polyeng selection overrides choice to matching index (0).
        let _ = state
            .selection
            .lock()
            .unwrap()
            .select_recipe(player, "mod_a:ingot", true);
        let mut choice2 = 1u32;
        apply_crafting_recipe_choice(&state, player, 3, &[], &recipes, &[], &mut choice2);
        assert_eq!(choice2, 0);

        // Changing width produces a distinct grid signature.
        let sig_3 = state
            .selection
            .lock()
            .unwrap()
            .last_conflicts(player)
            .unwrap()
            .grid_signature;
        let mut choice_w2 = 1u32;
        apply_crafting_recipe_choice(&state, player, 2, &[], &recipes, &[], &mut choice_w2);
        let sig_2 = state
            .selection
            .lock()
            .unwrap()
            .last_conflicts(player)
            .unwrap()
            .grid_signature;
        assert_ne!(sig_3, sig_2);

        // Single-recipe lookup clears transient conflicts while keeping preference.
        let one = vec!["minecraft:stick".to_owned()];
        let mut choice3 = 0u32;
        apply_crafting_recipe_choice(&state, player, 2, &[], &one, &[], &mut choice3);
        let store = state.selection.lock().unwrap();
        assert!(store.last_conflicts(player).is_none());
        assert_eq!(store.preferred(player), Some("mod_a:ingot"));
    }

    #[test]
    fn menu_closed_preserves_preference_and_clears_stacks() {
        let poly = Polyeng::default();
        let player = 0x5555u128;
        {
            let mut store = poly.state.selection.lock().unwrap();
            store.record_conflicts(
                player,
                &["a:one".into(), "b:two".into()],
                &["a:one".into(), "b:two".into()],
                1,
                3,
            );
            let _ = store.select_recipe(player, "b:two", true);
        }
        let entries = vec![ModEntry::new("polyeng", Box::new(Polyeng::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut event = MenuClosedEvent {
                uuid: player,
                window: 2,
            };
            poly.menu_closed(&mut host, &mut event);
            let store = poly.state.selection.lock().unwrap();
            assert!(store.last_conflicts(player).is_none());
            assert_eq!(store.preferred(player), Some("b:two"));
            assert!(!poly.state.result_stacks.lock().unwrap().contains_key(&player));
        });
    }
}
