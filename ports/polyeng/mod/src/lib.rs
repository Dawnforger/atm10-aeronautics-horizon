//! Horizon port of Polymorphic Energistics (`polyeng`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, tested in `tests/logic/`).
//! Horizon hooks, custom payloads, commands, and GUI overlay live here.

pub mod rules;
mod game;

use mod_api::*;
use rules::{
    AE2WTLIB_MOD_ID, AE2_MOD_ID, ConflictSnapshot, EncodingMode, POLYMORPH_MOD_ID, SELECT_CHANNEL,
    SelectMessage, SelectOutcome, SelectionStore, TerminalKind,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Default crafting result slot offset in AE2 crafting/pattern terminals (GUI pixels relative to screen origin).
const DEFAULT_OUTPUT_SLOT_REL: [i32; 2] = [124, 35];

/// Sentinel UUID used only for server-console `/polyeng` commands without an executing player.
const CONSOLE_PLAYER_ID: u128 = 0;

/// Client-side overlay tracking state derived from `screen_init_post_v2` and `crafting_recipe_choice`.
#[derive(Default)]
struct ClientOverlay {
    active_kind: Option<TerminalKind>,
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
    /// Exact Horizon `ItemKey` outputs for each player's latest conflict snapshot (for GUI icon rendering).
    result_keys: Mutex<HashMap<u128, Vec<ItemKey>>>,
    client: Mutex<ClientOverlay>,
    compat: Mutex<CompatFlags>,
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
        if let Ok(mut store) = self.0.selection.lock() {
            match msg {
                SelectMessage::SelectRecipe(id) => {
                    let _ = store.select_recipe(player, &id, false);
                }
                SelectMessage::Clear => {
                    let _ = store.clear_player(player);
                }
                SelectMessage::SetMode(mode) => {
                    store.set_encoding_mode(player, mode);
                }
            }
        }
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
                if let Ok(mut client) = self.state.client.lock() {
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
        let Ok(mut store) = self.state.selection.lock() else {
            return;
        };
        if event.recipes.len() > 1 {
            // Fast deterministic signature from slot counts & recipe ids (LoopContext has no item_key_id).
            let mut sig: u64 = 0xcbf2_9ce4_8422_2325;
            for b in event.width.to_le_bytes() {
                sig ^= u64::from(b);
                sig = sig.wrapping_mul(0x0000_0100_0000_01b3);
            }
            for r in event.recipes {
                for b in r.as_bytes() {
                    sig ^= u64::from(*b);
                    sig = sig.wrapping_mul(0x0000_0100_0000_01b3);
                }
            }
            let result_labels: Vec<String> = event.recipes.to_vec();
            store.record_conflicts(player, event.recipes, &result_labels, sig, event.width);
            if let Ok(mut keys) = self.state.result_keys.lock() {
                keys.insert(player, event.results.iter().map(ItemStack::item).collect());
            }
        } else {
            store.record_conflicts(player, &[], &[], 0, event.width);
            if let Ok(mut keys) = self.state.result_keys.lock() {
                keys.remove(&player);
            }
        }

        // Only override when polyeng holds an explicit selection present in event.recipes.
        // This lets polymorph (or vanilla index 0) stay in charge otherwise.
        if let Some(choice) = store.choose_index(player, event.recipes) {
            event.choice = choice;
        }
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
        if let Ok(mut keys) = self.state.result_keys.lock() {
            keys.remove(&event.uuid);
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

        let (popup_open, encoding_mode) = self
            .state
            .client
            .lock()
            .map_or((false, EncodingMode::Crafting), |c| {
                (c.popup_open, c.encoding_mode)
            });
        if kind == TerminalKind::PatternEncodingTerminal
            && encoding_mode != EncodingMode::Crafting
        {
            return Flow::Continue;
        }

        let local_uuid = host.local_player().map(PlayerRef::uuid);
        let conflicts: Option<ConflictSnapshot> = local_uuid
            .and_then(|uuid| self.state.selection.lock().ok()?.last_conflicts(uuid).cloned());
        let Some(conflicts) = conflicts else {
            return Flow::Continue;
        };
        if conflicts.recipes.len() <= 1 {
            return Flow::Continue;
        }

        let origin = [event.screen.rect[0], event.screen.rect[1]];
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
                        let _ = store.select_recipe(uuid, recipe_id, false);
                    }
                }
                if let Ok(mut client) = self.state.client.lock() {
                    client.popup_open = false;
                }
                return Flow::Cancel;
            }
        }
        Flow::Continue
    }

    fn gui_render_post(&self, host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
        if event.gui_hidden {
            return;
        }
        let (kind, origin, mouse, popup_open, encoding_mode) = {
            let Ok(mut client) = self.state.client.lock() else {
                return;
            };
            client.offsets_dirty = false;
            (
                client.active_kind,
                client.screen_origin,
                client.mouse,
                client.popup_open,
                client.encoding_mode,
            )
        };
        let Some(kind) = kind else {
            return;
        };
        if kind == TerminalKind::PatternEncodingTerminal
            && encoding_mode != EncodingMode::Crafting
        {
            return;
        }
        let Some(uuid) = host.local_player().map(PlayerRef::uuid) else {
            return;
        };
        let (conflicts, preferred) = {
            let Ok(store) = self.state.selection.lock() else {
                return;
            };
            (
                store.last_conflicts(uuid).cloned(),
                store.preferred(uuid).map(str::to_owned),
            )
        };
        let Some(conflicts) = conflicts else {
            return;
        };
        if conflicts.recipes.len() <= 1 {
            return;
        }
        let result_keys = self
            .state
            .result_keys
            .lock()
            .ok()
            .and_then(|m| m.get(&uuid).cloned())
            .unwrap_or_default();
        let ae2wtlib_loaded = self.state.compat.lock().map_or(false, |c| c.ae2wtlib);
        game::draw_terminal_widget(
            host,
            event.batch,
            kind,
            origin,
            DEFAULT_OUTPUT_SLOT_REL,
            mouse,
            ae2wtlib_loaded,
            &conflicts,
            &result_keys,
            preferred.as_deref(),
            popup_open,
        );
    }

    fn client_disconnecting(
        &self,
        _host: &dyn ClientHost,
        _event: &mut ClientDisconnectingEvent,
    ) {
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
}
