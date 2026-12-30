//! Horizon port of Camol (`camol`).
//!
//! Clean-room Rust rewrite matching ATM10 Aeronautics `camol-1.21.1-0.4.0`:
//! - Pure domain rules, coordinate bit-packing, persistence, wire codecs, and recipe matching live
//!   in [`rules`] (zero Horizon types, unit-tested in `tests/logic`).
//! - Horizon host helpers and `camol:block` NBT component live in `game`.
//! - Custom crafting serializers (`camol:simple_camo_crafting`, `camol:convert_camo_crafting`)
//!   live in `recipes`.
//! - Client-side chunk section geometry overlay renderer lives in `render`.

mod game;
mod recipes;
mod render;
pub mod rules;

use game::lock;
use mod_api::*;
use render::{CamoSectionRenderer, ClientCamoState};
use rules::{
    BLOCK_COMPONENT, CAMO_ITEM, CLEAR_CHANNEL, CamoPosition, CamoStore, CamoType,
    CONVERT_CAMO_RECIPE_TYPE, MOD_VERSION, PROTOCOL_VERSION, SIMPLE_CAMO_RECIPE_TYPE,
    SOLID_CAMO_ITEM, SYNC_CHANNEL, UseOnOutcome,
};
use std::sync::{Arc, Mutex};

/// Shared mod state across hooks, parts, and payload handlers.
#[derive(Default)]
pub struct State {
    pub server_store: Mutex<CamoStore>,
    pub loaded_world: Mutex<bool>,
    pub client: Arc<ClientCamoState>,
}

impl State {
    /// Ensure world persistence file has been loaded once when a server host is available.
    fn ensure_loaded(&self, host: &dyn ServerHost) {
        let mut loaded = lock(&self.loaded_world);
        if *loaded {
            return;
        }
        if host.world_dir().is_some() {
            if let Some(loaded_store) = game::load_store(host) {
                *lock(&self.server_store) = loaded_store;
            }
            *loaded = true;
        }
    }

    /// Persist server store to `<world_dir>/data/camol_state.txt` if dirty.
    fn persist_if_dirty(&self, host: &dyn ServerHost) {
        let mut store = lock(&self.server_store);
        if store.is_dirty() {
            let _ = game::save_store(host, &mut store);
        }
    }

    /// Handle a right-click use-on action with a camo item.
    pub fn handle_use_on(
        &self,
        host: &mut dyn ServerHost,
        camo_type: CamoType,
        stack: &ItemStack,
        pos: [i32; 3],
        hand: Hand,
        player: u128,
    ) -> InteractionResult {
        self.ensure_loaded(host);
        let dimension = host.dimension().to_string();
        let level = host.level(&dimension);
        let target_block = level.and_then(|lvl| lvl.block_state(&*host, pos).map(|s| s.block()));
        let blacklisted = target_block
            .map(|b| game::block_is_disallowed(&*host, b))
            .unwrap_or(false);
        let is_creative = host
            .player(player)
            .and_then(|p| p.is_creative(&*host))
            .unwrap_or(false);
        let tuned_block = game::read_tuned_block(stack);

        let (outcome, chunk_entries) = {
            let mut store = lock(&self.server_store);
            let outcome = store.apply_use_on(
                &dimension,
                pos,
                camo_type,
                tuned_block.as_deref(),
                blacklisted,
                is_creative,
            );
            let chunk = rules::chunk_coords(pos);
            let entries = store.entries_in_chunk(&dimension, chunk);
            (outcome, entries)
        };

        let chunk = rules::chunk_coords(pos);
        match outcome {
            UseOnOutcome::Blacklisted => InteractionResult::Pass,
            UseOnOutcome::NoOpUntuned => {
                game::tell(
                    host,
                    player,
                    "Camo is untuned. Combine with a block in a crafting grid or use /camol tune <block>.",
                );
                InteractionResult::Pass
            }
            UseOnOutcome::Removed { dropped } => {
                game::pop_camo_drop(host, &dimension, pos, Some(player), &dropped);
                game::broadcast_chunk_sync(host, &dimension, chunk, chunk_entries);
                self.persist_if_dirty(&*host);
                InteractionResult::Success
            }
            UseOnOutcome::Applied {
                entry: _,
                consume_one,
            } => {
                if consume_one {
                    let _ = game::consume_one(host, player, hand);
                }
                game::broadcast_chunk_sync(host, &dimension, chunk, chunk_entries);
                self.persist_if_dirty(&*host);
                InteractionResult::Success
            }
        }
    }

    /// Handle block break: drop any active camo item and clear its stored entry.
    pub fn handle_block_break(&self, host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<CamoPosition> {
        self.ensure_loaded(host);
        let dimension = host.dimension().to_string();
        let (dropped, chunk_entries) = {
            let mut store = lock(&self.server_store);
            let dropped = store.apply_block_break(&dimension, pos)?;
            let chunk = rules::chunk_coords(pos);
            (dropped, store.entries_in_chunk(&dimension, chunk))
        };
        game::pop_camo_drop(host, &dimension, pos, None, &dropped);
        game::broadcast_chunk_sync(host, &dimension, rules::chunk_coords(pos), chunk_entries);
        self.persist_if_dirty(&*host);
        Some(dropped)
    }
}

/// Item behaviour attached to `camol:camo_item` and `camol:solid_camo_item`.
struct CamoItemPart {
    camo_type: CamoType,
    state: Arc<State>,
}

#[mod_api::horizon_part]
impl ItemPart for CamoItemPart {
    fn use_on(
        &self,
        host: HostSide<'_>,
        event: &mut UseOnEvent<'_>,
    ) -> Option<InteractionResult> {
        match host {
            HostSide::Server(server) => Some(self.state.handle_use_on(
                server,
                self.camo_type,
                event.stack,
                event.pos,
                event.hand,
                event.player,
            )),
            HostSide::Client(_) => Some(InteractionResult::Success),
        }
    }

    fn item_name(&self, _host: &dyn Host, event: &mut ItemNameEvent<'_>) {
        let tuned = game::read_tuned_block(event.stack);
        if tuned.is_some() {
            *event.name = Some(Text::literal(rules::format_item_display_name(
                self.camo_type,
                tuned.as_deref(),
            )));
        }
    }
}

/// Clientbound handler for `camol:sync_chunk_camo_data`.
struct SyncChunkHandler(Arc<ClientCamoState>);

impl IPayloadHandler for SyncChunkHandler {
    fn handle(
        &self,
        bytes: PayloadBytes,
        _context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        if let Some(payload) = rules::decode_chunk_sync(&bytes.0) {
            self.0.apply_sync(payload);
        }
        Ok(())
    }
}

/// Clientbound handler for `camol:camo_clear_data`.
struct ClearCamoHandler(Arc<ClientCamoState>);

impl IPayloadHandler for ClearCamoHandler {
    fn handle(
        &self,
        bytes: PayloadBytes,
        _context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        let _source = rules::decode_clear(&bytes.0);
        self.0.clear();
        Ok(())
    }
}

/// Command usages registered under `/camol`.
const COMMANDS: [&str; 8] = [
    "camol info",
    "camol get <pos:block_pos>",
    "camol set <pos:block_pos> <mode:word> <block:resource:minecraft:block>",
    "camol clear <pos:block_pos>",
    "camol clear_all",
    "camol give <mode:word>",
    "camol give <mode:word> <block:resource:minecraft:block>",
    "camol tune <block:resource:minecraft:block>",
];

const CONVERT_COMMAND: &str = "camol convert";

/// Extract a normalized block resource ID argument accepting both `Id` and `String` values.
fn block_arg(command: &CommandInvocation, name: &str) -> Option<String> {
    match command.argument(name)? {
        CommandArgumentValue::Id(id) => rules::normalize_id(&id.to_string()),
        CommandArgumentValue::String(s) => rules::normalize_id(s),
        _ => None,
    }
}

fn run_command(
    state: &State,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    command: &CommandInvocation,
) -> Option<String> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"camol") {
        return None;
    }
    let dim_owned = command
        .dimension
        .id(&*host)
        .unwrap_or_else(|| host.dimension().to_string());
    run_command_in_dim(state, host, source, command, &dim_owned)
}

fn run_command_in_dim(
    state: &State,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    command: &CommandInvocation,
    dim: &str,
) -> Option<String> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"camol") {
        return None;
    }
    state.ensure_loaded(host);

    let msg = match words.as_slice() {
        ["camol", "info"] => {
            let store = lock(&state.server_store);
            let total = store.total_count();
            let dim_count = store.dimension_count(dim);
            format!(
                "Camol {MOD_VERSION} | dimension={dim} | active={dim_count} | total={total}"
            )
        }
        ["camol", "get"] => {
            let Some(CommandArgumentValue::BlockPos(pos)) = command.argument("pos") else {
                return Some("Usage: /camol get <pos>".into());
            };
            let store = lock(&state.server_store);
            match store.get(dim, *pos) {
                Some(entry) => format!(
                    "Camo at [{}, {}, {}]: {} -> {}",
                    pos[0],
                    pos[1],
                    pos[2],
                    entry.camo_type.as_str(),
                    entry.block_id
                ),
                None => format!("No camo at [{}, {}, {}]", pos[0], pos[1], pos[2]),
            }
        }
        ["camol", "set"] => {
            let Some(CommandArgumentValue::BlockPos(pos)) = command.argument("pos") else {
                return Some("Usage: /camol set <pos> <normal|solid> <block>".into());
            };
            let Some(CommandArgumentValue::String(mode_s)) = command.argument("mode") else {
                return Some("Usage: /camol set <pos> <normal|solid> <block>".into());
            };
            let Some(camo_type) = CamoType::parse_strict(mode_s) else {
                return Some(format!("Unknown camo mode '{mode_s}'. Use 'normal' or 'solid'."));
            };
            let Some(block_str) = block_arg(command, "block") else {
                return Some("Usage: /camol set <pos> <normal|solid> <block>".into());
            };
            let chunk = rules::chunk_coords(*pos);
            let entries = {
                let mut store = lock(&state.server_store);
                store.set(dim, *pos, CamoPosition::new(camo_type, block_str.clone()));
                store.entries_in_chunk(dim, chunk)
            };
            game::broadcast_chunk_sync(host, dim, chunk, entries);
            state.persist_if_dirty(&*host);
            format!(
                "Set {} camo at [{}, {}, {}] -> {block_str}",
                camo_type.as_str(),
                pos[0],
                pos[1],
                pos[2]
            )
        }
        ["camol", "clear"] => {
            let Some(CommandArgumentValue::BlockPos(pos)) = command.argument("pos") else {
                return Some("Usage: /camol clear <pos>".into());
            };
            let chunk = rules::chunk_coords(*pos);
            let (removed, entries) = {
                let mut store = lock(&state.server_store);
                let removed = store.remove(dim, *pos);
                (removed, store.entries_in_chunk(dim, chunk))
            };
            match removed {
                Some(_) => {
                    game::broadcast_chunk_sync(host, dim, chunk, entries);
                    state.persist_if_dirty(&*host);
                    format!("Cleared camo at [{}, {}, {}]", pos[0], pos[1], pos[2])
                }
                None => format!("No camo at [{}, {}, {}]", pos[0], pos[1], pos[2]),
            }
        }
        ["camol", "clear_all"] => {
            let removed = lock(&state.server_store).clear_dimension(dim);
            if removed > 0 {
                game::broadcast_clear(host, "clear_all");
                state.persist_if_dirty(&*host);
            }
            format!("Cleared {removed} camo entries in {dim}")
        }
        ["camol", "give"] => {
            let CommandSource::Player { player, .. } = source else {
                return Some("This subcommand must be run by a player.".into());
            };
            let Some(CommandArgumentValue::String(mode_s)) = command.argument("mode") else {
                return Some("Usage: /camol give <normal|solid> [block]".into());
            };
            let Some(camo_type) = CamoType::parse_strict(mode_s) else {
                return Some(format!("Unknown camo mode '{mode_s}'. Use 'normal' or 'solid'."));
            };
            let block_opt = block_arg(command, "block");
            let Some(stack) = game::make_camo_stack(&*host, camo_type, block_opt.as_deref(), 1)
            else {
                return Some("Failed to construct camo item.".into());
            };
            let _ = game::give_to_player(host, player.uuid(), stack);
            match block_opt {
                Some(b) => format!("Gave {} ({b})", rules::format_item_display_name(camo_type, None)),
                None => format!("Gave {}", rules::format_item_display_name(camo_type, None)),
            }
        }
        ["camol", "tune"] => {
            let CommandSource::Player { player, .. } = source else {
                return Some("This subcommand must be run by a player.".into());
            };
            let Some(block_str) = block_arg(command, "block") else {
                return Some("Usage: /camol tune <block>".into());
            };
            let Some(living) = host.living(player.entity()) else {
                return Some("Unable to access player inventory.".into());
            };
            let Some(mut held) = living.hand_item(&*host, Hand::Main) else {
                return Some("Hold a camo item in your main hand.".into());
            };
            let held_id = game::stack_id(&*host, &held);
            let Some(camo_type) = CamoType::from_item_id(held_id) else {
                return Some("Hold a camo item in your main hand.".into());
            };
            if game::item_key(&*host, &block_str).is_some_and(|k| game::item_is_disallowed(&*host, k)) {
                return Some(format!("Block '{block_str}' is disallowed for camo tuning."));
            }
            if !game::write_tuned_block(&mut held, &block_str) {
                return Some(format!("Invalid block id '{block_str}'."));
            }
            let _ = living.set_hand_item(host, Hand::Main, Some(held));
            format!("Tuned to {}", rules::format_item_display_name(camo_type, Some(&block_str)))
        }
        ["camol", "convert"] => {
            let CommandSource::Player { player, .. } = source else {
                return Some("This subcommand must be run by a player.".into());
            };
            let Some(living) = host.living(player.entity()) else {
                return Some("Unable to access player inventory.".into());
            };
            let Some(held) = living.hand_item(&*host, Hand::Main) else {
                return Some("Hold a camo item in your main hand.".into());
            };
            let held_id = game::stack_id(&*host, &held);
            let Some(camo_type) = CamoType::from_item_id(held_id) else {
                return Some("Hold a camo item in your main hand.".into());
            };
            let next = camo_type.toggle();
            let tuned = game::read_tuned_block(&held);
            let count = held.count();
            let Some(converted) = game::make_camo_stack(&*host, next, tuned.as_deref(), count)
            else {
                return Some("Failed to convert camo item.".into());
            };
            let _ = living.set_hand_item(host, Hand::Main, Some(converted));
            format!("Converted to {}", rules::format_item_display_name(next, tuned.as_deref()))
        }
        _ => return None,
    };
    Some(msg)
}

#[derive(Default)]
pub struct Camol {
    pub state: Arc<State>,
}

#[mod_api::horizon_mod]
impl Hooks for Camol {
    fn component_types(&self, _ctx: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        event.types.push(BLOCK_COMPONENT.to_string());
    }

    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let camo_key = r.item_key(CAMO_ITEM);
        let solid_key = r.item_key(SOLID_CAMO_ITEM);
        r.item_part(
            camo_key,
            CamoItemPart {
                camo_type: CamoType::Normal,
                state: self.state.clone(),
            },
        );
        r.item_part(
            solid_key,
            CamoItemPart {
                camo_type: CamoType::Solid,
                state: self.state.clone(),
            },
        );

        let simple_kind = recipes::SimpleCamoKind::new(r);
        let convert_kind = recipes::ConvertCamoKind::new(r);
        r.register_crafting_recipe_serializer_v2(SIMPLE_CAMO_RECIPE_TYPE, simple_kind);
        r.register_crafting_recipe_serializer_v2(CONVERT_CAMO_RECIPE_TYPE, convert_kind);

        r.payload_handlers()
            .registrar(PROTOCOL_VERSION)
            .optional()
            .play_to_client(
                PayloadId(SYNC_CHANNEL.into()),
                Some(Arc::new(SyncChunkHandler(self.state.client.clone()))),
            )
            .play_to_client(
                PayloadId(CLEAR_CHANNEL.into()),
                Some(Arc::new(ClearCamoHandler(self.state.client.clone()))),
            );
    }

    fn add_section_geometry(
        &self,
        _ctx: &RegistrationContext,
        event: &mut AddSectionGeometryEvent<'_>,
    ) {
        event.renderers.register(Arc::new(CamoSectionRenderer {
            state: self.state.client.clone(),
        }));
    }

    fn build_creative_mode_tab_contents(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BuildCreativeModeTabContentsEvent<'_>,
    ) {
        game::warm_caches(&*host);
        if event.tab == "minecraft:functional_blocks" {
            for id in [CAMO_ITEM, SOLID_CAMO_ITEM] {
                if let Some(key) = game::item_key(&*host, id)
                    && let Some(stack) = ItemStack::new(key, 1)
                {
                    event.items.push(stack);
                }
            }
        }
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        let id = game::stack_id(host, event.stack);
        let Some(camo_type) = CamoType::from_item_id(id) else {
            return;
        };
        let tuned = game::read_tuned_block(event.stack);
        for line in rules::format_tooltip_lines(camo_type, tuned.as_deref()) {
            event.lines.push((Text::literal(line), 0xFF55_FF55)); // ChatFormatting.GREEN
        }
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        let _ = self.state.handle_block_break(host, event.pos);
        Flow::Continue
    }

    fn chunk_load(&self, host: &mut dyn ServerHost, event: &mut ChunkLoadEvent<'_>) {
        self.state.ensure_loaded(host);
        let mut store = lock(&self.state.server_store);
        let _ = store.normalize_chunk(event.dimension, event.chunk);
    }

    fn chunk_sent(&self, host: &mut dyn ServerHost, event: &mut ChunkSentEvent) {
        self.state.ensure_loaded(host);
        let dimension = host.dimension().to_string();
        let chunk = event.chunk.pos();
        let entries = lock(&self.state.server_store).entries_in_chunk(&dimension, chunk);
        if !entries.is_empty() {
            game::sync_chunk_to_player(host, event.player, &dimension, chunk, entries);
        }
    }

    fn player_changed_dimension(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerChangedDimensionEvent<'_>,
    ) {
        game::send_clear_to_player(host, event.player, "dimension_change");
    }

    fn client_tick_post(
        &self,
        host: &mut dyn ClientHost,
        _event: &mut ClientTickPostEvent,
    ) {
        game::warm_caches(&*host);
        let Some(player) = host.local_player() else {
            self.state.client.set_transparent(false);
            return;
        };
        let Some(living) = host.living(player.entity()) else {
            self.state.client.set_transparent(false);
            return;
        };
        let main = living
            .hand_item(host, Hand::Main)
            .map(|s| game::stack_id(host, &s));
        let off = living
            .hand_item(host, Hand::Off)
            .map(|s| game::stack_id(host, &s));
        self.state
            .client
            .set_transparent(rules::should_be_transparent(main, off));
    }

    fn server_started(&self, host: &mut dyn ServerHost, _event: &mut ServerStartedEvent) {
        game::warm_caches(&*host);
        self.state.ensure_loaded(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _event: &mut ServerStoppingEvent) {
        self.state.persist_if_dirty(host);
    }

    fn world_save_start(&self, host: &mut dyn ServerHost, _event: &mut WorldSaveStartEvent) {
        self.state.persist_if_dirty(host);
    }

    fn level_save(&self, host: &mut dyn ServerHost, _event: &mut LevelSaveEvent<'_>) {
        self.state.persist_if_dirty(host);
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
        event.commands.push(Command::new(CONVERT_COMMAND));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        game::warm_caches(&*host);
        match run_command(&self.state, host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("camol", Box::new(Camol::default()))];
        testing::with_mods(entries.into(), || {
            let host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert!(host.players.server_players().is_empty());
        });
    }

    #[test]
    fn server_store_apply_remove_and_break_flow() {
        let state = State::default();
        let pos = [4, 65, -3];
        let mut store = lock(&state.server_store);

        // Untuned click is a no-op
        let untuned = store.apply_use_on(
            rules::OVERWORLD,
            pos,
            CamoType::Normal,
            None,
            false,
            false,
        );
        assert_eq!(untuned, UseOnOutcome::NoOpUntuned);

        // Applying tuned solid camo stores it and consumes 1 in survival
        let applied = store.apply_use_on(
            rules::OVERWORLD,
            pos,
            CamoType::Solid,
            Some("minecraft:oak_planks"),
            false,
            false,
        );
        assert_eq!(
            applied,
            UseOnOutcome::Applied {
                entry: CamoPosition::new(CamoType::Solid, "minecraft:oak_planks"),
                consume_one: true,
            }
        );

        // Creative mode does not consume
        let pos2 = [5, 65, -3];
        let creative = store.apply_use_on(
            rules::OVERWORLD,
            pos2,
            CamoType::Normal,
            Some("stone"),
            false,
            true,
        );
        assert_eq!(
            creative,
            UseOnOutcome::Applied {
                entry: CamoPosition::new(CamoType::Normal, "minecraft:stone"),
                consume_one: false,
            }
        );

        // Clicking again removes and drops the stored camo
        let removed = store.apply_use_on(
            rules::OVERWORLD,
            pos,
            CamoType::Normal,
            Some("minecraft:dirt"),
            false,
            false,
        );
        assert_eq!(
            removed,
            UseOnOutcome::Removed {
                dropped: CamoPosition::new(CamoType::Solid, "minecraft:oak_planks"),
            }
        );
        assert!(store.get(rules::OVERWORLD, pos).is_none());

        // Breaking block drops remaining entry
        let dropped = store.apply_block_break(rules::OVERWORLD, pos2);
        assert_eq!(
            dropped,
            Some(CamoPosition::new(CamoType::Normal, "minecraft:stone"))
        );
        assert_eq!(store.total_count(), 0);
    }

    #[test]
    fn client_state_sync_and_clear_lifecycle() {
        let client = ClientCamoState::default();
        let payload = rules::ChunkSyncPayload {
            dimension: rules::OVERWORLD.into(),
            chunk: [0, 0],
            entries: vec![(
                [2, 64, 3],
                CamoPosition::new(CamoType::Solid, "minecraft:gold_block"),
            )],
        };
        let bytes = rules::encode_chunk_sync(&payload);
        let decoded = rules::decode_chunk_sync(&bytes).expect("decode sync payload");
        client.apply_sync(decoded);
        assert_eq!(lock(&client.store).total_count(), 1);
        assert_eq!(
            lock(&client.store).get(rules::OVERWORLD, [2, 64, 3]),
            Some(&CamoPosition::new(CamoType::Solid, "minecraft:gold_block"))
        );

        let clear_bytes = rules::encode_clear("dimension_change");
        assert_eq!(
            rules::decode_clear(&clear_bytes).as_deref(),
            Some("dimension_change")
        );
        client.clear();
        assert_eq!(lock(&client.store).total_count(), 0);
    }

    #[test]
    fn commands_registered_without_panics() {
        let camol = Camol::default();
        let entries = vec![ModEntry::new("camol", Box::new(Camol::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut commands = Vec::new();
            let mut event = RegisterCommandsEvent {
                commands: &mut commands,
            };
            camol.register_commands(&mut host, &mut event);
            assert_eq!(commands.len(), COMMANDS.len() + 1);
            assert!(commands.iter().any(|c| c.usage == "camol info"));
            assert!(commands.iter().any(|c| c.usage == CONVERT_COMMAND));
        });
    }

    #[test]
    fn component_codec_round_trips_string_and_blockstate_nbt() {
        use crate::game::CamoBlockComponent;
        let comp = CamoBlockComponent;
        assert_eq!(comp.id(), BLOCK_COMPONENT);

        let encoded = comp.encode("minecraft:oak_planks".to_string());
        assert_eq!(
            comp.decode(&encoded),
            Some("minecraft:oak_planks".to_string())
        );

        // Vanilla serialized BlockState compound form: { Name: "minecraft:stone" }
        let mut c = Compound::new();
        c.insert("Name".into(), Tag::String("stone".into()));
        assert_eq!(
            comp.decode(&Tag::Compound(c)),
            Some("minecraft:stone".to_string())
        );
    }

    #[test]
    fn payload_handlers_apply_sync_and_clear_client_state() {
        let client = Arc::new(ClientCamoState::default());
        let sync_handler = SyncChunkHandler(client.clone());
        let clear_handler = ClearCamoHandler(client.clone());
        let payload = rules::ChunkSyncPayload {
            dimension: rules::OVERWORLD.into(),
            chunk: [1, -2],
            entries: vec![(
                [17, 70, -20],
                CamoPosition::new(CamoType::Normal, "minecraft:stone_bricks"),
            )],
        };
        let bytes = rules::encode_chunk_sync(&payload);
        // Apply directly via the same decode path used by SyncChunkHandler::handle.
        let decoded = rules::decode_chunk_sync(&bytes).expect("decode sync");
        sync_handler.0.apply_sync(decoded);
        assert_eq!(lock(&client.store).chunk_count(rules::OVERWORLD, [1, -2]), 1);
        assert_eq!(
            lock(&client.active_dimension).as_str(),
            rules::OVERWORLD
        );

        let clear_bytes = rules::encode_clear("dimension_change");
        assert_eq!(
            rules::decode_clear(&clear_bytes).as_deref(),
            Some("dimension_change")
        );
        clear_handler.0.clear();
        assert_eq!(lock(&client.store).total_count(), 0);
        assert!(lock(&client.active_dimension).is_empty());
    }

    #[test]
    fn hooks_server_store_persistence_and_commands_on_fake_host() {
        let camol = Camol::default();
        let entries = vec![ModEntry::new("camol", Box::new(Camol::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();

            // Register commands populates all 9 command usages cleanly.
            let mut commands = Vec::new();
            let mut event = RegisterCommandsEvent {
                commands: &mut commands,
            };
            camol.register_commands(&mut host, &mut event);
            assert_eq!(commands.len(), COMMANDS.len() + 1);

            // Store set + break transition + dirty tracking + text persistence round-trip.
            let pos = [10, 64, 10];
            {
                let mut store = lock(&camol.state.server_store);
                store.set(
                    rules::OVERWORLD,
                    pos,
                    CamoPosition::new(CamoType::Solid, "minecraft:iron_block"),
                );
                assert!(store.is_dirty());
                let saved = store.serialize_text();
                let reloaded = CamoStore::deserialize_text(&saved).expect("reload store");
                assert_eq!(
                    reloaded.get(rules::OVERWORLD, pos),
                    Some(&CamoPosition::new(CamoType::Solid, "minecraft:iron_block"))
                );
                let dropped = store.apply_block_break(rules::OVERWORLD, pos);
                assert_eq!(
                    dropped,
                    Some(CamoPosition::new(CamoType::Solid, "minecraft:iron_block"))
                );
                assert!(store.get(rules::OVERWORLD, pos).is_none());
            }

            // World save / server stopping safely no-op when FakeHost has no world_dir.
            let mut save_ev = WorldSaveStartEvent { wait: false };
            camol.world_save_start(&mut host, &mut save_ev);
            let mut stopping = ServerStoppingEvent { dedicated: false };
            camol.server_stopping(&mut host, &mut stopping);
        });
    }

    #[test]
    fn command_usage_syntax_valid() {
        for usage in COMMANDS.into_iter().chain(std::iter::once(CONVERT_COMMAND)) {
            assert!(usage.starts_with("camol "), "unexpected usage: {usage}");
            let cmd = Command::new(usage);
            assert_eq!(cmd.usage, usage);
        }
    }

    #[test]
    fn commands_execute_on_fake_host_with_string_and_id_args() {
        let camol = Camol::default();
        let entries = vec![ModEntry::new("camol", Box::new(Camol::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let source = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };

            let invoke = |literals: Vec<&str>, args: Vec<(&str, CommandArgumentValue)>| {
                CommandInvocation::new(
                    literals.into_iter().map(String::from).collect(),
                    args.into_iter()
                        .map(|(k, v)| CommandArgument::new(k.to_string(), v))
                        .collect(),
                    DimensionKey::OVERWORLD,
                    [0.0, 100.0, 0.0],
                )
            };

            // /camol info starts empty
            let info = run_command_in_dim(
                &camol.state,
                &mut host,
                &source,
                &invoke(vec!["camol", "info"], vec![]),
                rules::OVERWORLD,
            );
            assert!(info.as_deref().is_some_and(|s| s.contains("active=0")));

            // /camol set accepts CommandArgumentValue::String and normalizes un-namespaced IDs
            let set_cmd = invoke(
                vec!["camol", "set"],
                vec![
                    ("pos", CommandArgumentValue::BlockPos([2, 100, 3])),
                    ("mode", CommandArgumentValue::String("solid".into())),
                    ("block", CommandArgumentValue::String("stone".into())),
                ],
            );
            let set_out = run_command_in_dim(&camol.state, &mut host, &source, &set_cmd, rules::OVERWORLD).unwrap();
            assert_eq!(set_out, "Set solid camo at [2, 100, 3] -> minecraft:stone");

            // /camol set also accepts CommandArgumentValue::Id
            let set_id_cmd = invoke(
                vec!["camol", "set"],
                vec![
                    ("pos", CommandArgumentValue::BlockPos([3, 100, 3])),
                    ("mode", CommandArgumentValue::String("normal".into())),
                    (
                        "block",
                        CommandArgumentValue::Id(Identifier::parse("minecraft:gold_block").unwrap()),
                    ),
                ],
            );
            let set_id_out = run_command_in_dim(&camol.state, &mut host, &source, &set_id_cmd, rules::OVERWORLD).unwrap();
            assert_eq!(
                set_id_out,
                "Set normal camo at [3, 100, 3] -> minecraft:gold_block"
            );

            // Invalid mode is rejected
            let bad_mode = invoke(
                vec!["camol", "set"],
                vec![
                    ("pos", CommandArgumentValue::BlockPos([4, 100, 3])),
                    ("mode", CommandArgumentValue::String("liquid".into())),
                    ("block", CommandArgumentValue::String("stone".into())),
                ],
            );
            assert!(
                run_command_in_dim(&camol.state, &mut host, &source, &bad_mode, rules::OVERWORLD)
                    .unwrap()
                    .contains("Unknown camo mode")
            );

            // /camol get returns stored entry
            let get_out = run_command_in_dim(
                &camol.state,
                &mut host,
                &source,
                &invoke(
                    vec!["camol", "get"],
                    vec![("pos", CommandArgumentValue::BlockPos([2, 100, 3]))],
                ),
                rules::OVERWORLD,
            )
            .unwrap();
            assert!(get_out.contains("solid -> minecraft:stone"));

            // /camol clear removes single entry
            let clear_out = run_command_in_dim(
                &camol.state,
                &mut host,
                &source,
                &invoke(
                    vec!["camol", "clear"],
                    vec![("pos", CommandArgumentValue::BlockPos([2, 100, 3]))],
                ),
                rules::OVERWORLD,
            )
            .unwrap();
            assert_eq!(clear_out, "Cleared camo at [2, 100, 3]");

            // /camol clear_all removes remaining entries and safely broadcasts clear
            let clear_all_out = run_command_in_dim(
                &camol.state,
                &mut host,
                &source,
                &invoke(vec!["camol", "clear_all"], vec![]),
                rules::OVERWORLD,
            )
            .unwrap();
            assert!(clear_all_out.contains("Cleared 1 camo entries"));
            assert_eq!(lock(&camol.state.server_store).total_count(), 0);
        });
    }

    #[test]
    fn component_and_block_arg_edge_cases() {
        use crate::game::CamoBlockComponent;
        let comp = CamoBlockComponent;
        assert_eq!(comp.decode(&Tag::Int(42)), None);
        assert_eq!(comp.decode(&Tag::String("".into())), None);
        assert_eq!(
            comp.decode(&Tag::String("OAK_PLANKS".into())),
            Some("minecraft:oak_planks".to_string())
        );

        let inv_str = CommandInvocation::new(
            vec!["camol".into(), "tune".into()],
            vec![CommandArgument::new(
                "block".into(),
                CommandArgumentValue::String("oak_planks".into()),
            )],
            DimensionKey::OVERWORLD,
            [0.0, 100.0, 0.0],
        );
        assert_eq!(block_arg(&inv_str, "block").as_deref(), Some("minecraft:oak_planks"));

        let inv_id = CommandInvocation::new(
            vec!["camol".into(), "tune".into()],
            vec![CommandArgument::new(
                "block".into(),
                CommandArgumentValue::Id(Identifier::parse("camol:camo_configurator").unwrap()),
            )],
            DimensionKey::OVERWORLD,
            [0.0, 100.0, 0.0],
        );
        assert_eq!(
            block_arg(&inv_id, "block").as_deref(),
            Some("camol:camo_configurator")
        );
    }
}
