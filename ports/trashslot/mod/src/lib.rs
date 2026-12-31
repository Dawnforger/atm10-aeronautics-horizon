//! Horizon port of TrashSlot (`trashslot`).
//!
//! Pure rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here and in `game.rs`.
//! Asset policy: `ARR_USE_JAR` — zero upstream textures/models/sounds/lang files are copied.
//! All TrashSlot UI rendering uses clean-room procedural geometry via `DrawContext`.

mod game;
pub mod rules;

use mod_api::*;
use rules::{
    ClientMessage, ContentMessage, DeleteKeyDecision, HintKind, ItemSnapshot, Rect, SaveState,
    TrashClickOutcome, TrashConfig,
};
use std::sync::{Arc, Mutex};
use std::time::Instant;

const COMMANDS: [&str; 8] = [
    "trashslot",
    "trashslot clear",
    "trashslot restore",
    "trashslot trash <slot:integer>",
    "trashslot deny list",
    "trashslot deny add <item:id>",
    "trashslot deny remove <item:id>",
    "trashslot instant <enabled:boolean>",
];

/// Client-only runtime state shared across screen hooks and payload handlers.
struct ClientState {
    save: SaveState,
    trash_item: Option<ItemSnapshot>,
    server_synced: bool,
    dragging: bool,
    drag_offset: [f32; 2],
    drag_container: Option<String>,
    ignore_mouse_up: bool,
    last_frame_rect: Option<Rect>,
    last_screen_id: Option<String>,
    epoch: Instant,
}

impl Default for ClientState {
    fn default() -> Self {
        Self {
            save: SaveState::default(),
            trash_item: None,
            server_synced: false,
            dragging: false,
            drag_offset: [0.0, 0.0],
            drag_container: None,
            ignore_mouse_up: false,
            last_frame_rect: None,
            last_screen_id: None,
            epoch: Instant::now(),
        }
    }
}

impl ClientState {
    fn now_ms(&self) -> u64 {
        self.epoch.elapsed().as_millis() as u64
    }

    fn reset_session(&mut self) {
        self.trash_item = None;
        self.server_synced = false;
        self.dragging = false;
        self.drag_container = None;
        self.ignore_mouse_up = false;
        self.last_frame_rect = None;
        self.last_screen_id = None;
        self.save.hints.clear();
    }
}

/// Shared mod state across Hooks and IPayloadHandler callbacks.
#[derive(Default)]
pub struct State {
    config: Mutex<TrashConfig>,
    client: Mutex<ClientState>,
}

impl State {
    fn snapshot_config(&self) -> TrashConfig {
        self.config.lock().map(|c| c.clone()).unwrap_or_default()
    }
}

#[derive(Default)]
pub struct Trashslot {
    state: Arc<State>,
}

struct ClickPayloadHandler {
    state: Arc<State>,
}

impl IPayloadHandler for ClickPayloadHandler {
    fn handle(
        &self,
        payload: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        let msg = ClientMessage::decode_click(&payload.0)
            .map_err(|e| PayloadHandleError::Failed(e.to_owned()))?;
        let ClientMessage::TrashSlotClick {
            right_click,
            expected_item,
        } = msg
        else {
            return Err(PayloadHandleError::Failed("unexpected message variant".into()));
        };
        let player = context
            .player()
            .map_err(|e| PayloadHandleError::Failed(format!("player error: {e:?}")))?;
        let host = context
            .server_host()
            .map_err(|e| PayloadHandleError::Failed(format!("server host error: {e:?}")))?;
        handle_server_trash_click(&self.state, host, player, right_click, expected_item.as_deref());
        Ok(())
    }
}

struct DeletePayloadHandler {
    state: Arc<State>,
}

impl IPayloadHandler for DeletePayloadHandler {
    fn handle(
        &self,
        payload: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        let msg = ClientMessage::decode_delete(&payload.0)
            .map_err(|e| PayloadHandleError::Failed(e.to_owned()))?;
        let ClientMessage::DeleteFromSlot { slot, delete_all } = msg else {
            return Err(PayloadHandleError::Failed("unexpected message variant".into()));
        };
        let player = context
            .player()
            .map_err(|e| PayloadHandleError::Failed(format!("player error: {e:?}")))?;
        let host = context
            .server_host()
            .map_err(|e| PayloadHandleError::Failed(format!("server host error: {e:?}")))?;
        handle_server_delete_from_slot(&self.state, host, player, slot, delete_all);
        Ok(())
    }
}

struct ContentPayloadHandler {
    state: Arc<State>,
}

impl IPayloadHandler for ContentPayloadHandler {
    fn handle(
        &self,
        payload: PayloadBytes,
        _context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        let msg = ContentMessage::decode(&payload.0)
            .map_err(|e| PayloadHandleError::Failed(e.to_owned()))?;
        if let Ok(mut client) = self.state.client.lock() {
            client.server_synced = true;
            client.trash_item = msg.item;
        }
        Ok(())
    }
}

fn handle_server_trash_click(
    state: &State,
    host: &mut dyn ServerHost,
    player: PlayerRef,
    right_click: bool,
    expected_item: Option<&str>,
) {
    if player.is_spectator(host).unwrap_or(false) {
        return;
    }
    let Some(menu) = player.container_menu(host) else {
        return;
    };
    let is_creative = player.is_creative(host).unwrap_or(false);
    let cfg = state.snapshot_config();
    let instant_or_creative = cfg.instant_deletion || is_creative;

    let carried_stack = menu.carried(host).flatten();
    let carried_snap = carried_stack
        .as_ref()
        .and_then(|s| game::snapshot_of(host, s));

    // Strictly verify expected cursor item matches server's view to avoid stale clicks
    // deleting a newly picked-up stack or untrashing onto an occupied cursor.
    let actual_id = carried_snap.as_ref().map(|s| s.id.as_str());
    if !rules::expected_item_matches(expected_item, actual_id, is_creative) {
        let stored = game::load_trash_item(host, player);
        game::sync_trash_item(host, player, stored);
        return;
    }

    let can_delete_carried = match carried_stack.as_ref() {
        Some(stack) => {
            let id = stack.item().id(&*host);
            let tagged = game::is_in_cannot_delete_tag(&*host, stack.item());
            rules::can_delete(&id, tagged, &cfg.deletion_deny_list)
        }
        None => true,
    };

    let stored_stack = game::load_trash_stack(host, player);
    let stored = stored_stack.as_ref().and_then(|s| game::snapshot_of(host, s));
    match rules::plan_trash_click(
        carried_snap.as_ref(),
        stored.as_ref(),
        right_click,
        false,
        instant_or_creative,
        can_delete_carried,
    ) {
        TrashClickOutcome::NoOp => {}
        TrashClickOutcome::Denied => {
            game::action_bar(host, player.uuid(), "This item is protected from deletion.");
            game::sync_trash_item(host, player, stored);
        }
        TrashClickOutcome::Trash {
            trashed,
            remaining_cursor,
            instant_discard,
        } => {
            let Some(stack) = carried_stack else { return };
            let removed = match remaining_cursor {
                None => menu.discard_carried(host).unwrap_or(false),
                Some(_) => {
                    let cursor_place = menu.cursor();
                    let resource = ItemResource::of(&stack);
                    host.transaction::<(), ()>(|host, tx| {
                        let taken = cursor_place.extract(host, tx, &resource, trashed.count);
                        if taken == trashed.count {
                            Ok(())
                        } else {
                            Err(())
                        }
                    })
                    .is_ok()
                }
            };
            if removed {
                if instant_discard {
                    game::save_trash_stack(host, player, None);
                    game::sync_trash_item(host, player, None);
                } else {
                    // Preserve full components, damage, enchantments, and Horizon provenance.
                    let saved = stack.clone().split(trashed.count).taken;
                    game::save_trash_stack(host, player, saved.as_ref());
                    game::sync_trash_item(host, player, Some(trashed));
                }
            }
        }
        TrashClickOutcome::Untrash {
            restored,
            remaining_trash,
        } => {
            let Some(stored_stack) = stored_stack else { return };
            let split = stored_stack.split(restored.count);
            let Some(stack) = split.taken else { return };
            let cursor_place = menu.cursor();
            let resource = ItemResource::of(&stack);
            let placed_cursor = host
                .transaction::<u32, ()>(|host, tx| {
                    let n = cursor_place.insert(host, tx, &resource, restored.count);
                    if n == restored.count {
                        Ok(n)
                    } else {
                        Err(())
                    }
                })
                .is_ok();
            let gave = placed_cursor || player.give_stack(host, stack).is_ok();
            if gave {
                game::save_trash_stack(host, player, split.remainder.as_ref());
                game::sync_trash_item(host, player, remaining_trash);
            }
        }
    }
}

fn handle_server_delete_from_slot(
    state: &State,
    host: &mut dyn ServerHost,
    player: PlayerRef,
    slot: i32,
    delete_all: bool,
) {
    if player.is_spectator(host).unwrap_or(false) {
        return;
    }
    if slot == -1 {
        game::save_trash_stack(host, player, None);
        game::sync_trash_item(host, player, None);
        return;
    }
    let Ok(slot_idx) = usize::try_from(slot) else {
        return;
    };
    let Some(menu) = player.container_menu(host) else {
        return;
    };
    // Refuse if carrying an item on cursor (matches upstream MessageDeleteFromSlot).
    if menu.carried(host).flatten().is_some() {
        return;
    }
    let cfg = state.snapshot_config();
    let is_creative = player.is_creative(host).unwrap_or(false);
    let instant_or_creative = cfg.instant_deletion || is_creative;

    // Never delete from crafting result slot.
    if matches!(
        menu.slot_backing(host, slot_idx),
        Some(MenuSlotBacking::CraftResult) | None
    ) {
        let stored = game::load_trash_item(host, player);
        game::sync_trash_item(host, player, stored);
        return;
    }
    let Some(target_stack) = menu.slot(host, slot_idx).flatten() else {
        let stored = game::load_trash_item(host, player);
        game::sync_trash_item(host, player, stored);
        return;
    };
    let target_item = target_stack.item();
    let target_id = target_item.id(&*host);
    let tagged = game::is_in_cannot_delete_tag(&*host, target_item);
    if !rules::can_delete(&target_id, tagged, &cfg.deletion_deny_list) {
        game::action_bar(host, player.uuid(), "This item is protected from deletion.");
        let stored = game::load_trash_item(host, player);
        game::sync_trash_item(host, player, stored);
        return;
    }

    let mut last_trashed: Option<ItemStack> = None;
    let deleted_first =
        game::extract_menu_slot(host, menu, slot_idx, &target_stack, target_stack.count());
    if deleted_first > 0 {
        last_trashed = target_stack.clone().split(deleted_first).taken;
    }

    if delete_all && deleted_first > 0 {
        let total = menu.slot_count(host).unwrap_or(0);
        for i in 0..total {
            if i == slot_idx {
                continue;
            }
            if matches!(
                menu.slot_backing(host, i),
                Some(MenuSlotBacking::CraftResult) | None
            ) {
                continue;
            }
            let Some(other) = menu.slot(host, i).flatten() else {
                continue;
            };
            // Match upstream ItemStack.isSameItemSameComponents so enchanted/damaged/renamed
            // copies are not wiped when deleting plain stacks.
            if !other.is_stackable_with(&target_stack) {
                continue;
            }
            let other_id = other.item().id(&*host);
            let other_tagged = game::is_in_cannot_delete_tag(&*host, other.item());
            if !rules::can_delete(&other_id, other_tagged, &cfg.deletion_deny_list) {
                continue;
            }
            let removed = game::extract_menu_slot(host, menu, i, &other, other.count());
            if removed > 0 {
                last_trashed = other.split(removed).taken;
            }
        }
    }

    if let Some(trashed_stack) = last_trashed {
        if instant_or_creative {
            game::save_trash_stack(host, player, None);
            game::sync_trash_item(host, player, None);
        } else {
            let snap = game::snapshot_of(host, &trashed_stack);
            game::save_trash_stack(host, player, Some(&trashed_stack));
            game::sync_trash_item(host, player, snap);
        }
    } else {
        // Always reply with current trash slot content (matches upstream MessageDeleteFromSlot).
        let stored = game::load_trash_item(host, player);
        game::sync_trash_item(host, player, stored);
    }
}

fn read_item_arg(host: &dyn ServerHost, command: &CommandInvocation) -> Option<String> {
    match command.argument("item") {
        Some(CommandArgumentValue::Id(ident)) => Some(ident.to_string()),
        Some(CommandArgumentValue::String(s)) => Some(s.clone()),
        Some(CommandArgumentValue::Item(st)) => Some(st.item().id(host)),
        _ => None,
    }
}

fn run_command(
    state: &State,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    command: &CommandInvocation,
) -> Option<Option<Text>> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&rules::MOD_ID) {
        return None;
    }

    let player_opt = match source {
        CommandSource::Player { player, .. } => Some(*player),
        _ => command.player(),
    };

    let msg = match words.as_slice() {
        ["trashslot"] => {
            let cfg = state.snapshot_config();
            let stored = player_opt.and_then(|p| game::load_trash_item(host, p));
            let item_desc = stored
                .as_ref()
                .map(rules::format_stack)
                .unwrap_or_else(|| "empty".to_owned());
            format!(
                "[TrashSlot] slot={item_desc} instant_deletion={} deny_list={}",
                cfg.instant_deletion,
                cfg.deletion_deny_list.len()
            )
        }
        ["trashslot", "clear"] => {
            let Some(player) = player_opt else {
                return Some(Some(Text::literal("[TrashSlot] Only a player can clear their trash slot.")));
            };
            let prev = game::load_trash_item(host, player);
            game::save_trash_stack(host, player, None);
            game::sync_trash_item(host, player, None);
            match prev {
                Some(snap) => format!("[TrashSlot] Cleared {}.", rules::format_stack(&snap)),
                None => "[TrashSlot] Trash slot is already empty.".to_owned(),
            }
        }
        ["trashslot", "restore"] => {
            let Some(player) = player_opt else {
                return Some(Some(Text::literal("[TrashSlot] Only a player can restore their trash slot.")));
            };
            let cfg = state.snapshot_config();
            if cfg.instant_deletion || player.is_creative(host).unwrap_or(false) {
                return Some(Some(Text::literal(
                    "[TrashSlot] Restore is disabled in instant/creative deletion mode.",
                )));
            }
            let Some(stack) = game::load_trash_stack(host, player) else {
                return Some(Some(Text::literal("[TrashSlot] Trash slot is empty.")));
            };
            let stored = game::snapshot_of(host, &stack);
            if player.give_stack(host, stack).is_ok() {
                game::save_trash_stack(host, player, None);
                game::sync_trash_item(host, player, None);
                match stored {
                    Some(snap) => format!("[TrashSlot] Restored {}.", rules::format_stack(&snap)),
                    None => "[TrashSlot] Restored item.".to_owned(),
                }
            } else {
                "[TrashSlot] Could not give item back (inventory error).".to_owned()
            }
        }
        ["trashslot", "trash"] => {
            let Some(player) = player_opt else {
                return Some(Some(Text::literal("[TrashSlot] Only a player can trash inventory slots.")));
            };
            let Some(CommandArgumentValue::Integer(slot)) = command.argument("slot") else {
                return Some(Some(Text::literal("[TrashSlot] Missing slot index (0..40).")));
            };
            let slot = *slot;
            if !(0..=40).contains(&slot) {
                return Some(Some(Text::literal("[TrashSlot] Slot must be between 0 and 40.")));
            }
            let Some(slots) = player.inventory_slots(host) else {
                return Some(Some(Text::literal("[TrashSlot] Could not read player inventory.")));
            };
            let Some((_, stack)) = slots.into_iter().find(|(idx, _)| *idx == slot as u32) else {
                return Some(Some(Text::literal(format!("[TrashSlot] Slot {slot} is empty."))));
            };
            let cfg = state.snapshot_config();
            let id = stack.item().id(&*host);
            let tagged = game::is_in_cannot_delete_tag(&*host, stack.item());
            if !rules::can_delete(&id, tagged, &cfg.deletion_deny_list) {
                return Some(Some(Text::literal(format!(
                    "[TrashSlot] {id} cannot be trashed (denied)."
                ))));
            }
            let Some(snap) = game::snapshot_of(host, &stack) else {
                return Some(Some(Text::literal(format!("[TrashSlot] Slot {slot} is empty."))));
            };
            if !game::extract_player_slot(host, player.uuid(), slot, &stack) {
                return Some(Some(Text::literal(format!(
                    "[TrashSlot] Failed to remove item from slot {slot}."
                ))));
            }
            let instant_or_creative =
                cfg.instant_deletion || player.is_creative(host).unwrap_or(false);
            if instant_or_creative {
                game::save_trash_stack(host, player, None);
                game::sync_trash_item(host, player, None);
                format!(
                    "[TrashSlot] Destroyed {} from slot {slot}.",
                    rules::format_stack(&snap)
                )
            } else {
                game::save_trash_stack(host, player, Some(&stack));
                game::sync_trash_item(host, player, Some(snap.clone()));
                format!(
                    "[TrashSlot] Trashed {} from slot {slot}. Use /trashslot restore to undo.",
                    rules::format_stack(&snap)
                )
            }
        }
        ["trashslot", "deny", "list"] => {
            let cfg = state.snapshot_config();
            if cfg.deletion_deny_list.is_empty() {
                "[TrashSlot] Deny list is empty.".to_owned()
            } else {
                let items: Vec<&str> = cfg.deletion_deny_list.iter().map(String::as_str).collect();
                format!("[TrashSlot] Denied items: {}", items.join(", "))
            }
        }
        ["trashslot", "deny", "add"] => {
            let Some(raw) = read_item_arg(host, command) else {
                return Some(Some(Text::literal("[TrashSlot] Missing item id.")));
            };
            let Ok(mut cfg) = state.config.lock() else {
                return Some(Some(Text::literal("[TrashSlot] Config lock failed.")));
            };
            match cfg.deny_add(&raw) {
                Ok(id) => format!("[TrashSlot] Added {id} to deletion deny list."),
                Err(e) => format!("[TrashSlot] Could not add {raw}: {e}."),
            }
        }
        ["trashslot", "deny", "remove"] => {
            let Some(raw) = read_item_arg(host, command) else {
                return Some(Some(Text::literal("[TrashSlot] Missing item id.")));
            };
            let Ok(mut cfg) = state.config.lock() else {
                return Some(Some(Text::literal("[TrashSlot] Config lock failed.")));
            };
            match cfg.deny_remove(&raw) {
                Some(id) => format!("[TrashSlot] Removed {id} from deletion deny list."),
                None => format!("[TrashSlot] {raw} is not in the deletion deny list."),
            }
        }
        ["trashslot", "instant"] => {
            let Some(CommandArgumentValue::Boolean(enabled)) = command.argument("enabled") else {
                return Some(Some(Text::literal("[TrashSlot] Missing boolean value.")));
            };
            if let Ok(mut cfg) = state.config.lock() {
                cfg.instant_deletion = *enabled;
            }
            format!("[TrashSlot] Instant deletion set to {enabled}.")
        }
        _ => return None,
    };

    Some(Some(Text::literal(msg)))
}

fn current_layout(
    client: &mut ClientState,
    screen: &ScreenView<'_>,
    viewport: [f32; 2],
) -> (String, rules::ResolvedSlotLayout, bool, bool) {
    let cid = rules::container_id(screen.id, screen.menu, screen.slots);
    let default_on = rules::is_enabled_by_default(screen.id, screen.menu);
    let panel = Rect::from_array(screen.rect);
    let is_chest = rules::is_chest_menu(screen.menu);
    let settings = client.save.settings_mut(&cid, panel, default_on);
    let layout = rules::resolve_layout(panel, settings, is_chest, viewport[0], viewport[1]);
    (cid, layout, settings.enabled, settings.locked)
}

fn client_can_delete_stack(host: &dyn ClientHost, stack: &ItemStack) -> bool {
    let id = stack.item().id(host);
    let tagged = game::is_in_cannot_delete_tag(host, stack.item());
    let empty_deny = std::collections::BTreeSet::new();
    rules::can_delete(&id, tagged, &empty_deny)
}

#[mod_api::horizon_mod]
impl Hooks for Trashslot {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        // Key mappings shown in Options > Controls > TrashSlot
        r.register_key_mapping(
            KeyRegistration::new("toggle", "key.keyboard.t")
                .label("Show/Hide TrashSlot")
                .category("TrashSlot")
                .context(KeyConflictContext::Gui),
        );
        r.register_key_mapping(
            KeyRegistration::new("toggle_lock", "key.keyboard.unknown")
                .label("Lock/Unlock TrashSlot")
                .category("TrashSlot")
                .context(KeyConflictContext::Gui),
        );
        r.register_key_mapping(
            KeyRegistration::new("delete", "key.keyboard.delete")
                .label("Delete Item")
                .category("TrashSlot")
                .context(KeyConflictContext::Gui),
        );
        r.register_key_mapping(
            KeyRegistration::new("delete_all", "key.keyboard.delete")
                .label("Delete All Items of Type")
                .category("TrashSlot")
                .modifiers(ClientModifiers::new(1))
                .context(KeyConflictContext::Gui),
        );

        // Client settings shown in Options > Mods > TrashSlot
        let _ = r.register_setting(SettingSpec::toggle(
            "instant_deletion",
            "Instant Deletion",
            false,
        ));
        let _ = r.register_setting(SettingSpec::toggle(
            "enable_delete_keys_in_creative",
            "Allow Delete Shortcuts in Creative Mode",
            true,
        ));
        let _ = r.register_setting(SettingSpec::toggle(
            "enable_hints",
            "Enable Hints",
            true,
        ));
        let _ = r.register_setting(SettingSpec::toggle(
            "allow_deletion_while_invisible",
            "Allow Deletion While Hidden",
            false,
        ));

        // Client <-> Server raw payloads
        r.add_payload(
            PayloadDeclaration::new(
                PayloadId(rules::PAYLOAD_CLICK.to_owned()),
                "1".to_owned(),
                PayloadProtocol::Play,
                PayloadDirection::ToServer,
                true,
                HandlerThread::Main,
            ),
            Some(Arc::new(ClickPayloadHandler {
                state: self.state.clone(),
            })),
            None,
        );
        r.add_payload(
            PayloadDeclaration::new(
                PayloadId(rules::PAYLOAD_DELETE_FROM_SLOT.to_owned()),
                "1".to_owned(),
                PayloadProtocol::Play,
                PayloadDirection::ToServer,
                true,
                HandlerThread::Main,
            ),
            Some(Arc::new(DeletePayloadHandler {
                state: self.state.clone(),
            })),
            None,
        );
        r.add_payload(
            PayloadDeclaration::new(
                PayloadId(rules::PAYLOAD_CONTENT.to_owned()),
                "1".to_owned(),
                PayloadProtocol::Play,
                PayloadDirection::ToClient,
                true,
                HandlerThread::Main,
            ),
            None,
            Some(Arc::new(ContentPayloadHandler {
                state: self.state.clone(),
            })),
        );
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        if let Some(player) = host.player(event.player) {
            // Upstream TrashSlot clears the undo slot on login and syncs to client.
            game::save_trash_stack(host, player, None);
            game::sync_trash_item(host, player, None);
        }
    }

    fn player_respawned(&self, host: &mut dyn ServerHost, event: &mut PlayerRespawnedEvent<'_>) {
        if let Some(player) = host.player(event.player) {
            // Upstream TrashSlot clears the undo slot on respawn and syncs to client.
            game::save_trash_stack(host, player, None);
            game::sync_trash_item(host, player, None);
        }
    }

    fn container_opened(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ContainerOpenedEvent<'_>,
    ) -> Flow {
        if let Some(player) = host.player(event.player) {
            let stored = game::load_trash_item(host, player);
            game::sync_trash_item(host, player, stored);
        }
        Flow::Continue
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
        match run_command(&self.state, host, event.source, event.command) {
            None => Flow::Continue,
            Some(reply) => {
                if let Some(line) = reply {
                    let _ = host.commands().feedback(line);
                }
                Flow::Cancel
            }
        }
    }

    fn client_player_logging_in(
        &self,
        _host: &mut dyn ClientHost,
        _event: &mut ClientPlayerLoggingInEvent,
    ) {
        if let Ok(mut client) = self.state.client.lock() {
            client.reset_session();
        }
    }

    fn client_player_logging_out(
        &self,
        _host: &mut dyn ClientHost,
        _event: &mut ClientPlayerLoggingOutEvent,
    ) {
        if let Ok(mut client) = self.state.client.lock() {
            client.reset_session();
        }
    }

    fn screen_exclusion_areas(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenExclusionAreasEvent<'_>,
    ) {
        if !rules::is_supported_screen(event.screen.id) {
            return;
        }
        let is_creative = event.screen.id == "creative";
        if !is_creative && !host.has_channel(&PayloadId(rules::PAYLOAD_CLICK.to_owned())) {
            return;
        }
        let Ok(mut client) = self.state.client.lock() else {
            return;
        };
        let panel = Rect::from_array(event.screen.rect);
        let cid = rules::container_id(event.screen.id, event.screen.menu, event.screen.slots);
        let default_on = rules::is_enabled_by_default(event.screen.id, event.screen.menu);
        let settings = client.save.settings_mut(&cid, panel, default_on);
        if !settings.enabled {
            return;
        }
        let layout = rules::resolve_layout(
            panel,
            settings,
            rules::is_chest_menu(event.screen.menu),
            0.0,
            0.0,
        );
        event.areas.push(layout.frame.to_array());
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if !rules::is_supported_screen(event.screen.id) {
            if let Ok(mut client) = self.state.client.lock() {
                client.last_frame_rect = None;
                client.last_screen_id = None;
                client.dragging = false;
            }
            return;
        }

        let is_creative = event.screen.id == "creative";
        let has_server = is_creative
            || host.has_channel(&PayloadId(rules::PAYLOAD_CLICK.to_owned()));
        if !has_server {
            return;
        }

        let instant_deletion = game::read_bool_setting(host, "instant_deletion", false);
        let hints_enabled = game::read_bool_setting(host, "enable_hints", true);
        let (toggle_key, _) = game::keybind_for(host, "toggle", "key.keyboard.t");
        let viewport = event.draw.size();

        let (layout, enabled, locked, stored_item, hint_text, dragging) = {
            let Ok(mut client) = self.state.client.lock() else {
                return;
            };
            let screen_changed = client.last_screen_id.as_deref() != Some(event.screen.id);
            if screen_changed {
                client.last_screen_id = Some(event.screen.id.to_owned());
            }
            let now = client.now_ms();
            let (_cid, layout, enabled, locked) = current_layout(&mut client, event.screen, viewport);
            if !enabled {
                client.last_frame_rect = None;
                if screen_changed && hints_enabled && toggle_key != "key.keyboard.unknown" {
                    let msg = HintKind::ToggleOn.message(&rules::format_key_name(&toggle_key), "Unbound");
                    client.save.hints.show(
                        HintKind::ToggleOn,
                        msg,
                        now,
                        HintKind::ToggleOn.duration_ms(),
                        true,
                    );
                }
            } else {
                client.last_frame_rect = Some(layout.frame);
            }
            let hint_text = client.save.hints.current(now).map(|(_, s)| s.to_owned());
            let stored = client.trash_item.clone();
            (layout, enabled, locked, stored, hint_text, client.dragging)
        };

        // Render active hint pill even if toggled off.
        if let Some(hint) = hint_text {
            let tw = event.draw.text_width(&hint);
            let px = (event.screen.rect[0] + (event.screen.rect[2] - tw) * 0.5).max(4.0);
            let py = (event.screen.rect[1] - 18.0).max(4.0);
            event.draw.fill([px - 4.0, py - 3.0, tw + 8.0, 14.0], 0xD018_1818);
            event.draw.fill([px - 4.0, py - 3.0, tw + 8.0, 1.0], 0xFF55_5555);
            event.draw.text(&hint, [px, py], 0xFFFF_EE99, true);
        }

        if !enabled {
            return;
        }

        let f = layout.frame;
        let ir = layout.item_rect;
        let hovered = f.contains(event.screen.mouse[0], event.screen.mouse[1]);

        let carried_stack = host
            .screen_menu()
            .and_then(|m| m.carried(host).flatten());
        let carried_allowed = carried_stack
            .as_ref()
            .is_none_or(|s| client_can_delete_stack(host, s));

        // Clean-room bevelled frame matching vanilla container palette.
        let border_col = if dragging {
            0xFFFF_CC55
        } else if locked {
            0xFF88_AAFF
        } else {
            0xFF2B_2B2B
        };
        event.draw.fill([f.x, f.y, f.w, f.h], border_col);
        event.draw.fill([f.x + 1.0, f.y + 1.0, f.w - 2.0, f.h - 2.0], 0xFFC6_C6C6);
        // Subtle bevel highlights
        event.draw.fill([f.x + 1.0, f.y + 1.0, f.w - 3.0, 1.0], 0xFFFF_FFFF);
        event.draw.fill([f.x + 1.0, f.y + 1.0, 1.0, f.h - 3.0], 0xFFFF_FFFF);
        event.draw.fill([f.x + 2.0, f.y + f.h - 2.0, f.w - 3.0, 1.0], 0xFF55_5555);
        event.draw.fill([f.x + f.w - 2.0, f.y + 2.0, 1.0, f.h - 3.0], 0xFF55_5555);

        // Inner slot recess (18x18 centered around the 16x16 item rect)
        event.draw.fill([ir.x - 1.0, ir.y - 1.0, 18.0, 18.0], 0xFF37_3737);
        event.draw.fill([ir.x, ir.y, 17.0, 17.0], 0xFFFF_FFFF);
        event.draw.fill([ir.x, ir.y, 16.0, 16.0], 0xFF8B_8B8B);

        // Clean-room procedural trash-can icon when empty or in instant/creative mode.
        let show_stored = !instant_deletion && !is_creative && stored_item.is_some();
        let icon_tint = if !carried_allowed && hovered {
            0xFFDD_4444
        } else if hovered && carried_stack.is_some() {
            0xFFFF_6666
        } else if show_stored {
            0x5522_2222
        } else {
            0xFF4B_4B4B
        };
        let open_lid = hovered && carried_stack.is_some() && carried_allowed;
        let icon = rules::trash_icon_rects(open_lid, icon_tint);
        game::draw_icon_rects(event.draw, ir.x, ir.y, &icon);

        // Stored undo item icon & count overlay.
        if show_stored
            && let Some(ref snap) = stored_item
            && let Some(ident) = Identifier::parse_namespaced(&snap.id)
            && let Some(key) = host.item_key(&ident)
            && let Some(stack) = ItemStack::new(key, snap.count)
        {
            event.draw.item_stack(&stack, [ir.x, ir.y], 16.0);
            if snap.count > 1 {
                let count_str = snap.count.to_string();
                let cw = event.draw.text_width(&count_str);
                event.draw.text(
                    &count_str,
                    [ir.x + 17.0 - cw, ir.y + 9.0],
                    0xFFFF_FFFF,
                    true,
                );
            }
        }

        // Deny X overlay when hovering an undeletable cursor item.
        if hovered && carried_stack.is_some() && !carried_allowed {
            let cross = rules::deny_cross_rects(0xFFFF_2222);
            game::draw_icon_rects(event.draw, ir.x, ir.y, &cross);
        }

        // Tiny lock badge in top-right corner when locked.
        if locked {
            let lock = rules::lock_icon_rects(0xFFFF_DD66);
            game::draw_icon_rects(event.draw, f.x + f.w - 6.0, f.y + 1.0, &lock);
        }

        // Hover slot highlight & tooltip.
        if hovered {
            let hl = if !carried_allowed {
                0x66FF_3333
            } else {
                0x80FF_FFFF
            };
            event.draw.fill([ir.x, ir.y, 16.0, 16.0], hl);

            let tip = if !carried_allowed {
                "This item is protected from deletion.".to_owned()
            } else if is_creative || instant_deletion {
                "Destroy Item".to_owned()
            } else if carried_stack.is_some() {
                "Trash Item".to_owned()
            } else if let Some(ref snap) = stored_item {
                format!("Restore {} (Right-click: 1)", rules::format_stack(snap))
            } else {
                "Trash Item".to_owned()
            };
            let _ = event
                .draw
                .gui_tooltip(&[Text::literal(tip)], event.screen.mouse);
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if !rules::is_supported_screen(event.screen.id) {
            return Flow::Continue;
        }
        let is_creative = event.screen.id == "creative";
        if !is_creative && !host.has_channel(&PayloadId(rules::PAYLOAD_CLICK.to_owned())) {
            return Flow::Continue;
        }

        let Some(frame) = self
            .state
            .client
            .lock()
            .ok()
            .and_then(|c| c.last_frame_rect)
        else {
            return Flow::Continue;
        };

        if !frame.contains(event.screen.mouse[0], event.screen.mouse[1]) {
            return Flow::Continue;
        }

        let button = event.button;
        let shift = (event.modifiers & 1) != 0;

        // Shift + left click drags the slot (unless locked).
        if button == 0 && shift {
            if let Ok(mut client) = self.state.client.lock() {
                let cid =
                    rules::container_id(event.screen.id, event.screen.menu, event.screen.slots);
                let panel = Rect::from_array(event.screen.rect);
                let default_on = rules::is_enabled_by_default(event.screen.id, event.screen.menu);
                let settings = client.save.settings_mut(&cid, panel, default_on);
                if !settings.locked {
                    let (ox, oy) = settings.anchored_origin(panel);
                    client.dragging = true;
                    client.drag_container = Some(cid);
                    client.drag_offset = [event.screen.mouse[0] - ox, event.screen.mouse[1] - oy];
                    client.ignore_mouse_up = true;
                    return Flow::Cancel;
                }
            }
            return Flow::Cancel;
        }

        if button != 0 && button != 1 {
            return Flow::Continue;
        }

        let right_click = button == 1;
        let instant_deletion = game::read_bool_setting(host, "instant_deletion", false);
        let hints_enabled = game::read_bool_setting(host, "enable_hints", true);
        let (toggle_key, _) = game::keybind_for(host, "toggle", "key.keyboard.t");
        let (lock_key, _) = game::keybind_for(host, "toggle_lock", "key.keyboard.unknown");

        if let Some(menu) = host.screen_menu() {
            let carried = menu.carried(host).flatten();
            if let Some(ref stack) = carried
                && !client_can_delete_stack(host, stack)
            {
                if let Ok(mut client) = self.state.client.lock() {
                    let now = client.now_ms();
                    client.save.hints.show(
                        HintKind::DeletionDenied,
                        HintKind::DeletionDenied.message(
                            &rules::format_key_name(&toggle_key),
                            &rules::format_key_name(&lock_key),
                        ),
                        now,
                        HintKind::DeletionDenied.duration_ms(),
                        hints_enabled,
                    );
                }
                return Flow::Cancel;
            }
            let expected_item = carried.as_ref().map(|s| s.item().id(host));
            let msg = ClientMessage::TrashSlotClick {
                right_click,
                expected_item,
            };
            game::queue_client_message(host, &msg);

            // Optimistic client update matching DefaultDeletionProvider / CreativeDeletionProvider.
            if let Ok(mut client) = self.state.client.lock() {
                if carried.is_some() {
                    if instant_deletion || is_creative {
                        client.trash_item = None;
                    } else if let Some(ref s) = carried {
                        let c = if right_click && s.count() > 1 {
                            1
                        } else {
                            s.count()
                        };
                        client.trash_item = ItemSnapshot::new(s.item().id(host), c);
                    }
                } else if !instant_deletion && !is_creative {
                    if right_click {
                        if let Some(ref mut stored) = client.trash_item {
                            if stored.count > 1 {
                                stored.count -= 1;
                            } else {
                                client.trash_item = None;
                            }
                        }
                    } else {
                        client.trash_item = None;
                    }
                }
                client.ignore_mouse_up = true;
            }
            return Flow::Cancel;
        }

        // Fallback for creative screen where screen_menu() is None: tell server to clear cursor.
        if is_creative {
            let msg = ClientMessage::TrashSlotClick {
                right_click,
                expected_item: None,
            };
            game::queue_client_message(host, &msg);
            return Flow::Cancel;
        }

        Flow::Continue
    }

    fn screen_mouse_button_released_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        let Ok(mut client) = self.state.client.lock() else {
            return Flow::Continue;
        };
        if event.button == 0 && client.dragging {
            client.dragging = false;
            client.drag_container = None;
        }
        if client.ignore_mouse_up {
            client.ignore_mouse_up = false;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn screen_mouse_dragged_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenMouseDraggedPreEvent<'_>,
    ) -> Flow {
        let Ok(mut client) = self.state.client.lock() else {
            return Flow::Continue;
        };
        if !client.dragging {
            return Flow::Continue;
        }
        let Some(cid) = client.drag_container.clone() else {
            return Flow::Continue;
        };
        let panel = Rect::from_array(event.screen.rect);
        let raw_x = event.screen.mouse[0] - client.drag_offset[0];
        let raw_y = event.screen.mouse[1] - client.drag_offset[1];
        let (snapped_x, snapped_y, _style) = rules::snap_to_panel_edges(panel, raw_x, raw_y);
        if let Some(settings) = client.save.containers.get_mut(&cid) {
            settings.set_from_gui_pos(panel, snapped_x, snapped_y);
        }
        Flow::Cancel
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if event.repeat || !rules::is_supported_screen(event.screen.id) {
            return Flow::Continue;
        }
        let is_creative = event.screen.id == "creative";
        if !is_creative && !host.has_channel(&PayloadId(rules::PAYLOAD_CLICK.to_owned())) {
            return Flow::Continue;
        }

        let (toggle_key, toggle_mods) = game::keybind_for(host, "toggle", "key.keyboard.t");
        let (lock_key, lock_mods) =
            game::keybind_for(host, "toggle_lock", "key.keyboard.unknown");
        let (del_key, del_mods) = game::keybind_for(host, "delete", "key.keyboard.delete");
        let (del_all_key, del_all_mods) =
            game::keybind_for(host, "delete_all", "key.keyboard.delete");
        let del_all_mods = if del_all_mods == 0 && del_all_key == del_key {
            1 // Shift modifier fallback matching ModKeyMappings
        } else {
            del_all_mods
        };

        let hints_enabled = game::read_bool_setting(host, "enable_hints", true);
        let allow_hidden = game::read_bool_setting(host, "allow_deletion_while_invisible", false);
        let delete_in_creative =
            game::read_bool_setting(host, "enable_delete_keys_in_creative", true);

        // Toggle visibility (`T`).
        if toggle_key != "key.keyboard.unknown"
            && event.key == toggle_key
            && (event.modifiers & 7) == (toggle_mods & 7)
        {
            if let Ok(mut client) = self.state.client.lock() {
                let cid =
                    rules::container_id(event.screen.id, event.screen.menu, event.screen.slots);
                let panel = Rect::from_array(event.screen.rect);
                let default_on = rules::is_enabled_by_default(event.screen.id, event.screen.menu);
                let now = client.now_ms();
                let new_enabled = {
                    let s = client.save.settings_mut(&cid, panel, default_on);
                    s.enabled = !s.enabled;
                    s.enabled
                };
                if !new_enabled {
                    let msg = HintKind::ToggledOff.message(
                        &rules::format_key_name(&toggle_key),
                        &rules::format_key_name(&lock_key),
                    );
                    client.save.hints.show(
                        HintKind::ToggledOff,
                        msg,
                        now,
                        HintKind::ToggledOff.duration_ms(),
                        hints_enabled,
                    );
                }
            }
            return Flow::Cancel;
        }

        // Toggle lock.
        if lock_key != "key.keyboard.unknown"
            && event.key == lock_key
            && (event.modifiers & 7) == (lock_mods & 7)
        {
            if let Ok(mut client) = self.state.client.lock() {
                let cid =
                    rules::container_id(event.screen.id, event.screen.menu, event.screen.slots);
                let panel = Rect::from_array(event.screen.rect);
                let default_on = rules::is_enabled_by_default(event.screen.id, event.screen.menu);
                let now = client.now_ms();
                let new_locked = {
                    let s = client.save.settings_mut(&cid, panel, default_on);
                    s.locked = !s.locked;
                    s.locked
                };
                let kind = if new_locked {
                    HintKind::Locked
                } else {
                    HintKind::Unlocked
                };
                let msg = kind.message(
                    &rules::format_key_name(&toggle_key),
                    &rules::format_key_name(&lock_key),
                );
                client
                    .save
                    .hints
                    .show(kind, msg, now, kind.duration_ms(), hints_enabled);
            }
            return Flow::Cancel;
        }

        // Delete / Shift+Delete hovered slot (or empty trash slot when hovering trash slot).
        let matches_delete_all = del_all_key != "key.keyboard.unknown"
            && event.key == del_all_key
            && (event.modifiers & 7) == (del_all_mods & 7);
        let matches_delete = !matches_delete_all
            && del_key != "key.keyboard.unknown"
            && event.key == del_key
            && (event.modifiers & 7) == (del_mods & 7);
        if !matches_delete && !matches_delete_all {
            return Flow::Continue;
        }

        let (slot_visible, hovered_trash) = {
            let Ok(mut client) = self.state.client.lock() else {
                return Flow::Continue;
            };
            let cid = rules::container_id(event.screen.id, event.screen.menu, event.screen.slots);
            let panel = Rect::from_array(event.screen.rect);
            let default_on = rules::is_enabled_by_default(event.screen.id, event.screen.menu);
            let visible = client.save.settings_mut(&cid, panel, default_on).enabled;
            let on_trash = visible
                && client
                    .last_frame_rect
                    .is_some_and(|r| r.contains(event.screen.mouse[0], event.screen.mouse[1]));
            (visible, on_trash)
        };

        if hovered_trash {
            let msg = ClientMessage::DeleteFromSlot {
                slot: -1,
                delete_all: false,
            };
            game::queue_client_message(host, &msg);
            if let Ok(mut client) = self.state.client.lock() {
                client.trash_item = None;
            }
            return Flow::Cancel;
        }

        let cfg = TrashConfig {
            instant_deletion: game::read_bool_setting(host, "instant_deletion", false),
            enable_delete_keys_in_creative: delete_in_creative,
            enable_hints: hints_enabled,
            allow_deletion_while_invisible: allow_hidden,
            deletion_deny_list: Default::default(),
        };

        let Some(menu) = host.screen_menu() else {
            return Flow::Continue;
        };
        let cursor_empty = menu.carried(host).flatten().is_none();
        let Some(hovered_slot) = menu.hovered_slot(host) else {
            return Flow::Continue;
        };
        let is_result_slot = matches!(
            menu.slot_backing(host, hovered_slot),
            Some(MenuSlotBacking::CraftResult)
        );
        let decision = rules::plan_delete_key(
            matches_delete_all,
            is_creative,
            false,
            slot_visible,
            cursor_empty,
            is_result_slot,
            &cfg,
        );
        if decision == DeleteKeyDecision::Ignore {
            return Flow::Continue;
        }

        if let Some(stack) = menu.slot(host, hovered_slot).flatten()
            && !client_can_delete_stack(host, &stack)
        {
            if let Ok(mut client) = self.state.client.lock() {
                let now = client.now_ms();
                client.save.hints.show(
                    HintKind::DeletionDenied,
                    HintKind::DeletionDenied.message(
                        &rules::format_key_name(&toggle_key),
                        &rules::format_key_name(&lock_key),
                    ),
                    now,
                    HintKind::DeletionDenied.duration_ms(),
                    hints_enabled,
                );
            }
            return Flow::Cancel;
        }

        let msg = ClientMessage::DeleteFromSlot {
            slot: hovered_slot as i32,
            delete_all: decision == DeleteKeyDecision::DeleteAll,
        };
        game::queue_client_message(host, &msg);

        if !slot_visible && hints_enabled
            && let Ok(mut client) = self.state.client.lock()
        {
            let now = client.now_ms();
            client.save.hints.show(
                HintKind::DeletedWhileHidden,
                HintKind::DeletedWhileHidden.message(
                    &rules::format_key_name(&toggle_key),
                    &rules::format_key_name(&lock_key),
                ),
                now,
                HintKind::DeletedWhileHidden.duration_ms(),
                true,
            );
        }
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_keys_settings_and_payloads_on_fake_host() {
        let entries = vec![ModEntry::new(rules::MOD_ID, Box::new(Trashslot::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert_eq!(rules::MOD_ID, "trashslot");
            assert_eq!(COMMANDS.len(), 8);
        });
    }

    #[test]
    fn command_denies_and_lists_items_on_fake_host() {
        let mod_inst = Trashslot::default();
        let state = mod_inst.state.clone();
        let entries = vec![ModEntry::new(rules::MOD_ID, Box::new(mod_inst))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let dim = DimensionKey::OVERWORLD;
            let src = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };

            let add_cmd = CommandInvocation::new(
                vec!["trashslot".into(), "deny".into(), "add".into()],
                vec![CommandArgument::new(
                    "item".to_string(),
                    CommandArgumentValue::String("minecraft:diamond_block".into()),
                )],
                dim,
                [0.0; 3],
            );
            let res = run_command(&state, &mut host, &src, &add_cmd);
            assert!(res.is_some());
            assert!(state.snapshot_config().is_denied("minecraft:diamond_block"));

            let list_cmd = CommandInvocation::new(
                vec!["trashslot".into(), "deny".into(), "list".into()],
                vec![],
                dim,
                [0.0; 3],
            );
            let list_reply = run_command(&state, &mut host, &src, &list_cmd).flatten().unwrap();
            assert!(format!("{list_reply:?}").contains("minecraft:diamond_block"));

            let rm_cmd = CommandInvocation::new(
                vec!["trashslot".into(), "deny".into(), "remove".into()],
                vec![CommandArgument::new(
                    "item".to_string(),
                    CommandArgumentValue::String("minecraft:diamond_block".into()),
                )],
                dim,
                [0.0; 3],
            );
            let _ = run_command(&state, &mut host, &src, &rm_cmd);
            assert!(!state.snapshot_config().is_denied("minecraft:diamond_block"));
        });
    }

    #[test]
    fn command_toggles_instant_deletion_mode() {
        let mod_inst = Trashslot::default();
        let state = mod_inst.state.clone();
        let entries = vec![ModEntry::new(rules::MOD_ID, Box::new(mod_inst))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let dim = DimensionKey::OVERWORLD;
            let src = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };

            assert!(!state.snapshot_config().instant_deletion);
            let cmd = CommandInvocation::new(
                vec!["trashslot".into(), "instant".into()],
                vec![CommandArgument::new(
                    "enabled".to_string(),
                    CommandArgumentValue::Boolean(true),
                )],
                dim,
                [0.0; 3],
            );
            let _ = run_command(&state, &mut host, &src, &cmd);
            assert!(state.snapshot_config().instant_deletion);
        });
    }

    #[test]
    fn command_accepts_id_variant_and_rejects_duplicates_and_invalid_ids() {
        let mod_inst = Trashslot::default();
        let state = mod_inst.state.clone();
        let entries = vec![ModEntry::new(rules::MOD_ID, Box::new(mod_inst))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let dim = DimensionKey::OVERWORLD;
            let src = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };

            let ident = Identifier::parse_namespaced("minecraft:netherite_ingot").unwrap();
            let add_id = CommandInvocation::new(
                vec!["trashslot".into(), "deny".into(), "add".into()],
                vec![CommandArgument::new(
                    "item".to_string(),
                    CommandArgumentValue::Id(ident.clone()),
                )],
                dim,
                [0.0; 3],
            );
            let reply = run_command(&state, &mut host, &src, &add_id)
                .flatten()
                .unwrap();
            assert!(format!("{reply:?}").contains("Added minecraft:netherite_ingot"));
            assert!(state.snapshot_config().is_denied("minecraft:netherite_ingot"));

            // Duplicate add reports error cleanly.
            let dup = run_command(&state, &mut host, &src, &add_id)
                .flatten()
                .unwrap();
            assert!(format!("{dup:?}").contains("Could not add"));

            // Invalid id rejected cleanly.
            let bad = CommandInvocation::new(
                vec!["trashslot".into(), "deny".into(), "add".into()],
                vec![CommandArgument::new(
                    "item".to_string(),
                    CommandArgumentValue::String("INVALID:ID".into()),
                )],
                dim,
                [0.0; 3],
            );
            let bad_reply = run_command(&state, &mut host, &src, &bad)
                .flatten()
                .unwrap();
            assert!(format!("{bad_reply:?}").contains("invalid item id"));

            // Remove via Id variant works too.
            let rm_id = CommandInvocation::new(
                vec!["trashslot".into(), "deny".into(), "remove".into()],
                vec![CommandArgument::new(
                    "item".to_string(),
                    CommandArgumentValue::Id(ident),
                )],
                dim,
                [0.0; 3],
            );
            let rm_reply = run_command(&state, &mut host, &src, &rm_id)
                .flatten()
                .unwrap();
            assert!(format!("{rm_reply:?}").contains("Removed minecraft:netherite_ingot"));
            assert!(!state.snapshot_config().is_denied("minecraft:netherite_ingot"));
        });
    }

    #[test]
    fn command_status_and_console_player_guards() {
        let mod_inst = Trashslot::default();
        let state = mod_inst.state.clone();
        let entries = vec![ModEntry::new(rules::MOD_ID, Box::new(mod_inst))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let dim = DimensionKey::OVERWORLD;
            let src = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };

            let status = run_command(
                &state,
                &mut host,
                &src,
                &CommandInvocation::new(vec!["trashslot".into()], vec![], dim, [0.0; 3]),
            )
            .flatten()
            .unwrap();
            assert!(format!("{status:?}").contains("slot=empty"));

            let deny_empty = run_command(
                &state,
                &mut host,
                &src,
                &CommandInvocation::new(
                    vec!["trashslot".into(), "deny".into(), "list".into()],
                    vec![],
                    dim,
                    [0.0; 3],
                ),
            )
            .flatten()
            .unwrap();
            assert!(format!("{deny_empty:?}").contains("Deny list is empty"));

            for sub in ["clear", "restore", "trash"] {
                let res = run_command(
                    &state,
                    &mut host,
                    &src,
                    &CommandInvocation::new(
                        vec!["trashslot".into(), sub.into()],
                        vec![],
                        dim,
                        [0.0; 3],
                    ),
                )
                .flatten()
                .unwrap();
                assert!(format!("{res:?}").contains("Only a player"));
            }
        });
    }

    #[test]
    fn content_payload_handler_updates_and_clears_client_state() {
        struct DummyCtx;
        impl IPayloadContext for DummyCtx {
            fn flow(&self) -> PayloadDirection {
                PayloadDirection::ToClient
            }
            fn protocol(&self) -> PayloadProtocol {
                PayloadProtocol::Play
            }
            fn connection_type(&self) -> ConnectionType {
                ConnectionType::Horizon
            }
            fn player(&self) -> Result<PlayerRef, PayloadContextError> {
                Err(PayloadContextError::WrongSide)
            }
            fn reply(
                &mut self,
                _: &PayloadId,
                _: PayloadBytes,
            ) -> Result<PayloadAccepted, PayloadSendError> {
                Err(PayloadSendError::Disconnected)
            }
            fn check_payload_token(&self, _: &PayloadToken) -> Result<(), PayloadSendError> {
                Ok(())
            }
            fn disconnect(&mut self, _: Text) {}
            fn enqueue_work(
                &mut self,
                _: Arc<dyn PayloadWork + 'static>,
            ) -> Result<PayloadWorkStatus, PayloadContextError> {
                Err(PayloadContextError::WrongSide)
            }
            fn server_host(&mut self) -> Result<&mut dyn ServerHost, PayloadContextError> {
                Err(PayloadContextError::WrongSide)
            }
            fn client_host(&mut self) -> Result<&mut dyn ClientHost, PayloadContextError> {
                Err(PayloadContextError::WrongSide)
            }
        }

        let state = Arc::new(State::default());
        let handler = ContentPayloadHandler {
            state: state.clone(),
        };
        let mut ctx = DummyCtx;

        let msg = ContentMessage {
            item: ItemSnapshot::new("minecraft:cobblestone", 12),
        };
        handler
            .handle(PayloadBytes(msg.encode().unwrap()), &mut ctx)
            .unwrap();
        {
            let client = state.client.lock().unwrap();
            assert!(client.server_synced);
            assert_eq!(client.trash_item.as_ref().unwrap().count, 12);
            assert_eq!(
                client.trash_item.as_ref().unwrap().id,
                "minecraft:cobblestone"
            );
        }

        // Empty sync clears stored item while keeping server_synced true.
        let clear = ContentMessage { item: None };
        handler
            .handle(PayloadBytes(clear.encode().unwrap()), &mut ctx)
            .unwrap();
        {
            let client = state.client.lock().unwrap();
            assert!(client.server_synced);
            assert!(client.trash_item.is_none());
        }

        // Malformed payload is rejected without corrupting state.
        assert!(handler.handle(PayloadBytes(vec![9, 9]), &mut ctx).is_err());
    }

    #[test]
    fn command_prefix_does_not_shadow_subcommands() {
        for (i, a) in COMMANDS.iter().enumerate() {
            let ta: Vec<&str> = a
                .split_whitespace()
                .take_while(|t| !t.starts_with('<'))
                .collect();
            for b in &COMMANDS[i + 1..] {
                let tb: Vec<&str> = b
                    .split_whitespace()
                    .take_while(|t| !t.starts_with('<'))
                    .collect();
                assert_ne!(ta, tb, "duplicate literal prefix between {a:?} and {b:?}");
            }
        }
    }

    #[test]
    fn ignores_foreign_commands() {
        let mod_inst = Trashslot::default();
        let state = mod_inst.state.clone();
        let entries = vec![ModEntry::new(rules::MOD_ID, Box::new(mod_inst))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let cmd = CommandInvocation::new(
                vec!["other".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0; 3],
            );
            let src = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };
            assert!(run_command(&state, &mut host, &src, &cmd).is_none());
        });
    }
}
