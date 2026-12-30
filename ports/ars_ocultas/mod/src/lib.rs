//! Horizon port of Ars Ocultas (`ars_ocultas`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, unit-tested in `tests/logic`).
//! Horizon host wiring lives here and in `game.rs`:
//! - `ars_ocultas:altar` block entity + 27-slot single-stack container + menu + screen.
//! - `ars_ocultas:spirit_set_filter` serverbound payload handler.
//! - Soul Gem ↔ Containment Jar `use_item_on_block` hook respecting `ServerConfig` and entity tags.
//! - `/ars_ocultas` diagnostic & configuration command (`status`, `config`, `recipes`, `altar`).

mod game;
pub mod rules;

use game::lock;
use mod_api::*;
use rules::{
    ALTAR_BLOCK, ALTAR_CONTAINER_SIZE, ALTAR_DATA_SLOTS, ALTAR_MENU, ALTAR_SEARCH_RANGE,
    ALTAR_SOURCE_COST, ALTAR_SOURCE_RADIUS, CommandAction, FILTER_CHANNEL, GOLDEN_SACRIFICIAL_BOWL,
    MOB_JAR_BLOCK, SOURCE_JAR_BLOCK, ServerConfig, SoulGemAction, SoulGemDenyReason, SoulGemKind,
    SpiritFilterPacket,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Commands registered with Horizon (no leading slash so players type `/ars_ocultas ...`).
const COMMANDS: &[&str] = &[
    "ars_ocultas",
    "ars_ocultas status",
    "ars_ocultas config",
    "ars_ocultas config pickup <enabled:boolean>",
    "ars_ocultas config place <enabled:boolean>",
    "ars_ocultas recipes",
    "ars_ocultas altar",
];

/// Shared mod state across global hooks, Parts, and payload handlers.
#[derive(Default)]
pub struct State {
    config: Mutex<ServerConfig>,
    /// Tracks blacklist filter mode per jarred spirit block position (`dimension`, `pos`).
    /// Also mirrors `MessageSpiritSetFilter` when Ars Nouveau / Occultism expose jar APIs.
    spirit_filters: Mutex<HashMap<(String, [i32; 3]), bool>>,
    /// Last known Sacrificial Altar summary per loaded position for `/ars_ocultas altar`.
    altars: Mutex<HashMap<(String, [i32; 3]), AltarSnapshot>>,
}

/// Snapshot of a loaded Sacrificial Altar recorded on tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct AltarSnapshot {
    occupied_slots: usize,
    has_bowl_above: bool,
    status_code: i32,
    nearby_source: i32,
    last_tick: u64,
}

impl State {
    pub fn config(&self) -> ServerConfig {
        *lock(&self.config)
    }

    pub fn set_pickup(&self, enabled: bool) {
        lock(&self.config).containment_jar_soul_gem_pickup = enabled;
    }

    pub fn set_place(&self, enabled: bool) {
        lock(&self.config).containment_jar_soul_gem_place = enabled;
    }

    pub fn set_spirit_filter(&self, dimension: String, pos: [i32; 3], is_blacklist: bool) {
        lock(&self.spirit_filters).insert((dimension, pos), is_blacklist);
    }

    pub fn spirit_filter(&self, dimension: &str, pos: [i32; 3]) -> Option<bool> {
        lock(&self.spirit_filters)
            .get(&(dimension.to_owned(), pos))
            .copied()
    }
}

/// Root mod entry point implementing Horizon's `Hooks`.
#[derive(Default)]
pub struct ArsOcultas {
    s: Arc<State>,
}

fn filter_channel() -> PayloadId {
    PayloadId(FILTER_CHANNEL.into())
}

/// `ModContainer` definition for `ars_ocultas:altar`: 27 slots accessible from all faces.
fn altar_container() -> ModContainer {
    let all_slots: Vec<usize> = (0..ALTAR_CONTAINER_SIZE).collect();
    ModContainer {
        slots: ALTAR_CONTAINER_SIZE,
        faces: std::array::from_fn(|_| all_slots.clone()),
        inputs: all_slots.clone(),
        outputs: all_slots,
        menu: Some(ALTAR_MENU.into()),
        ..Default::default()
    }
}

/// Payload handler matching `com.mystchonky.arsocultas.content.spirit_jar.MessageSpiritSetFilter`.
struct SpiritFilterHandler(Arc<State>);

impl IPayloadHandler for SpiritFilterHandler {
    fn handle(
        &self,
        bytes: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        let pkt = SpiritFilterPacket::decode(&bytes.0)
            .map_err(|e| PayloadHandleError::Failed(e.to_owned()))?;
        let dim = match (context.player(), context.server_host()) {
            (Ok(player), Ok(server)) => player
                .dimension(&*server)
                .map(|id| id.to_string())
                .unwrap_or_else(|| server.dimension().to_owned()),
            (_, Ok(server)) => server.dimension().to_owned(),
            _ => "minecraft:overworld".to_owned(),
        };
        self.0
            .set_spirit_filter(dim, pkt.block_pos, pkt.is_blacklist_filter);
        Ok(())
    }
}

/// Sacrificial Altar block entity Part.
struct AltarPart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for AltarPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for AltarPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let dim = host.dimension().to_owned();
        let Some(level) = host.level(&dim) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let game_time = level.game_time(&*host).unwrap_or(0).max(0) as u64;
        if event.entity.items.len() < ALTAR_CONTAINER_SIZE {
            event.entity.items.resize(ALTAR_CONTAINER_SIZE, None);
        }
        if event.entity.data.len() < ALTAR_DATA_SLOTS {
            event.entity.data.resize(ALTAR_DATA_SLOTS, 0);
        }

        let pos = event.pos;
        let bowl_pos = rules::altar_bowl_pos(pos);
        let has_bowl_above =
            game::block_at(&*host, level, bowl_pos).as_deref() == Some(GOLDEN_SACRIFICIAL_BOWL);

        // Read Occultism ritual state from the bowl's NBT when present.
        let (has_active_ritual, sacrifice_fulfilled, item_use_fulfilled, required_item) =
            if has_bowl_above {
                read_bowl_ritual_state(&*host, level, bowl_pos)
            } else {
                (false, false, false, None)
            };

        let nearby_source = if has_active_ritual {
            estimate_nearby_source(&*host, level, pos)
        } else {
            0
        };

        let new_data = rules::altar_status_data(
            has_bowl_above,
            has_active_ritual,
            sacrifice_fulfilled,
            item_use_fulfilled,
            nearby_source,
        );
        let occupied_slots = rules::count_occupied_slots(&event.entity.items);

        let mut changed = false;
        if event.entity.data[0] != new_data[0] || event.entity.data[1] != new_data[1] {
            event.entity.data[0] = new_data[0];
            event.entity.data[1] = new_data[1];
            changed = true;
        }

        // Update snapshot for `/ars_ocultas altar`.
        lock(&self.0.altars).insert(
            (dim, pos),
            AltarSnapshot {
                occupied_slots,
                has_bowl_above,
                status_code: new_data[0],
                nearby_source: new_data[1],
                last_tick: game_time,
            },
        );

        if !rules::altar_should_tick(game_time) || !has_active_ritual {
            if !changed {
                *event.reply = BlockEntityTickReply::Unchanged;
            }
            return;
        }

        let matching_jar_pos = if !sacrifice_fulfilled {
            find_nearby_mob_jar(&*host, level, pos)
        } else {
            None
        };

        let matching_slot = if sacrifice_fulfilled && !item_use_fulfilled {
            let slot_ids: Vec<Option<String>> = event
                .entity
                .items
                .iter()
                .map(|s| s.as_ref().map(|st| game::item_name(&*host, st)))
                .collect();
            let slot_refs: Vec<Option<&str>> = slot_ids.iter().map(|s| s.as_deref()).collect();
            required_item
                .as_deref()
                .and_then(|req| rules::find_matching_altar_slot(&slot_refs, req))
        } else {
            None
        };

        let action = rules::decide_altar_action(
            game_time,
            has_active_ritual,
            sacrifice_fulfilled,
            item_use_fulfilled,
            matching_jar_pos,
            matching_slot,
            nearby_source,
        );

        match action {
            rules::AltarAction::FulfillSacrifice { .. } => {
                // Record fulfillment marker in altar NBT; live cross-mod dispatch completes
                // once Occultism exposes a native `notify_sacrifice` API.
                event.entity.nbt.insert(
                    "last_action".into(),
                    Tag::String("fulfill_sacrifice".into()),
                );
                event.entity.nbt.insert(
                    "last_source_cost".into(),
                    Tag::Int(ALTAR_SOURCE_COST),
                );
                changed = true;
            }
            rules::AltarAction::FulfillItemUse { slot, .. } => {
                event
                    .entity
                    .nbt
                    .insert("last_action".into(), Tag::String("fulfill_item_use".into()));
                event
                    .entity
                    .nbt
                    .insert("last_slot".into(), Tag::Int(slot as i32));
                event.entity.nbt.insert(
                    "last_source_cost".into(),
                    Tag::Int(ALTAR_SOURCE_COST),
                );
                changed = true;
            }
            rules::AltarAction::Idle => {}
        }

        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }

    fn screen(&self, _host: &dyn Host, _event: &mut ScreenEvent<'_>) -> Option<Screen> {
        let mut slots = Vec::with_capacity(ALTAR_CONTAINER_SIZE);
        for row in 0..3 {
            for col in 0..9 {
                slots.push(Some([8.0 + col as f32 * 18.0, 18.0 + row as f32 * 18.0]));
            }
        }
        Some(Screen {
            width: 176.0,
            height: 166.0,
            slots,
            inventory_x: 8.0,
            inventory_y: 84.0,
            own_labels: false,
            own_background: false,
            recipe_book: None,
            recipe_book_toggle: None,
            ..Default::default()
        })
    }

    fn screen_draw(&self, _host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        let [ox, oy] = event.origin;
        let status_code = event.data.first().copied().unwrap_or(0);
        let source = event.data.get(1).copied().unwrap_or(0);
        let (label, color) = match status_code {
            1 => ("Bowl ready (idle)", 0xFF5A5A5A),
            2 => ("Ritual waiting...", 0xFF9C6ADE),
            3 => ("Ritual fulfilled", 0xFF2E8B57),
            _ => ("No golden bowl above", 0xFF707070),
        };
        event
            .draw
            .text(label, [ox + 8.0, oy + 73.0], color, false);
        if source > 0 {
            let src_text = format!("{source}/{ALTAR_SOURCE_COST}");
            event
                .draw
                .text(&src_text, [ox + 122.0, oy + 73.0], 0xFF6A2C91, false);
        }
    }
}

/// Menu slot rules enforcing upstream `AltarBlockEntity.getMaxStackSize() == 1`.
struct AltarMenuPart;

#[mod_api::horizon_part]
impl MenuPart for AltarMenuPart {
    fn menu_slot_rules(&self, _host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        let (allowed, max_stack) = rules::altar_slot_rule(event.slot);
        event.may_place = allowed;
        event.max_stack = max_stack.max(0) as u32;
    }
}

/// Reads active ritual metadata from a Golden Sacrificial Bowl block entity above the altar.
fn read_bowl_ritual_state(
    host: &dyn Host,
    level: LevelRef,
    bowl_pos: [i32; 3],
) -> (bool, bool, bool, Option<String>) {
    let Some(nbt) = game::block_entity_nbt(host, level, bowl_pos) else {
        return (false, false, false, None);
    };
    let has_active = nbt.get(&"ritual".into()).is_some();
    let sacrifice_done = game::nbt_bool(&nbt, "sacrifice_fulfilled").unwrap_or(false);
    let item_use_done = game::nbt_bool(&nbt, "item_use_fulfilled").unwrap_or(false);
    let req_item = game::nbt_str(&nbt, "item_to_use");
    (has_active, sacrifice_done, item_use_done, req_item)
}

/// Scans loaded block entities within `ALTAR_SOURCE_RADIUS` for Ars Nouveau Source Jars.
fn estimate_nearby_source(host: &dyn Host, level: LevelRef, altar_pos: [i32; 3]) -> i32 {
    let r = ALTAR_SOURCE_RADIUS;
    let min = [
        altar_pos[0].saturating_sub(r),
        altar_pos[1].saturating_sub(r),
        altar_pos[2].saturating_sub(r),
    ];
    let max = [
        altar_pos[0].saturating_add(r).saturating_add(1),
        altar_pos[1].saturating_add(r).saturating_add(1),
        altar_pos[2].saturating_add(r).saturating_add(1),
    ];
    let Some(entities) = level.block_entities(host, min, max) else {
        return 0;
    };
    let mut total: i32 = 0;
    for be in entities {
        if !rules::in_source_radius(altar_pos, be.pos) {
            continue;
        }
        let is_source_jar = be.id == SOURCE_JAR_BLOCK
            || game::block_at(host, level, be.pos).as_deref() == Some(SOURCE_JAR_BLOCK);
        if !is_source_jar {
            continue;
        }
        if let Some(nbt) = game::block_entity_nbt(host, level, be.pos) {
            let amt = game::nbt_i32(&nbt, "source").unwrap_or(0).max(0);
            total = total.saturating_add(amt);
            if total >= ALTAR_SOURCE_COST {
                return total;
            }
        }
    }
    total
}

/// Scans loaded block entities in `withinManhattan(pos + (0, 3, 0), 10, 6, 10)` for an
/// `ars_nouveau:mob_jar` containing a mob, selecting the closest by Manhattan distance.
fn find_nearby_mob_jar(host: &dyn Host, level: LevelRef, altar_pos: [i32; 3]) -> Option<[i32; 3]> {
    let center = rules::altar_search_center(altar_pos);
    let [rx, ry, rz] = ALTAR_SEARCH_RANGE;
    let min = [
        center[0].saturating_sub(rx),
        center[1].saturating_sub(ry),
        center[2].saturating_sub(rz),
    ];
    let max = [
        center[0].saturating_add(rx).saturating_add(1),
        center[1].saturating_add(ry).saturating_add(1),
        center[2].saturating_add(rz).saturating_add(1),
    ];
    let mut entities = level.block_entities(host, min, max)?;
    entities.sort_by_key(|be| rules::altar_search_distance(altar_pos, be.pos));
    for be in entities {
        if !rules::in_altar_search_box(altar_pos, be.pos) {
            continue;
        }
        let is_mob_jar = be.id == MOB_JAR_BLOCK
            || game::block_at(host, level, be.pos).as_deref() == Some(MOB_JAR_BLOCK);
        if !is_mob_jar {
            continue;
        }
        if let Some(nbt) = game::block_entity_nbt(host, level, be.pos)
            && game::jar_entity_id(&nbt).is_some()
        {
            return Some(be.pos);
        }
    }
    None
}

/// Executes a `CommandAction` and returns feedback lines.
fn execute_action(state: &State, dim: &str, action: CommandAction) -> Vec<String> {
    match action {
        CommandAction::Status => vec![rules::format_status(state.config())],
        CommandAction::ShowConfig => vec![rules::format_config(state.config())],
        CommandAction::SetPickup(val) => {
            state.set_pickup(val);
            vec![format!("Set containment_jar.soul_gem.pickup = {val}")]
        }
        CommandAction::SetPlace(val) => {
            state.set_place(val);
            vec![format!("Set containment_jar.soul_gem.place = {val}")]
        }
        CommandAction::Recipes => rules::format_recipes(),
        CommandAction::InspectAltar => {
            let mut snapshots: Vec<([i32; 3], AltarSnapshot)> = lock(&state.altars)
                .iter()
                .filter(|((d, _), _)| d == dim)
                .map(|((_, pos), snap)| (*pos, *snap))
                .collect();
            snapshots.sort_by_key(|(pos, _)| *pos);
            if snapshots.is_empty() {
                vec!["No ticking Sacrificial Altars recorded in this dimension.".to_owned()]
            } else {
                snapshots
                    .into_iter()
                    .map(|(pos, s)| {
                        format!(
                            "Altar at [{}, {}, {}]: slots={}/{ALTAR_CONTAINER_SIZE}, bowl_above={}, status={}, source={}, last_tick={}",
                            pos[0],
                            pos[1],
                            pos[2],
                            s.occupied_slots,
                            s.has_bowl_above,
                            s.status_code,
                            s.nearby_source,
                            s.last_tick
                        )
                    })
                    .collect()
            }
        }
    }
}

/// Parses a structured `CommandInvocation` from Horizon's Brigadier dispatcher.
fn parse_invocation(command: &CommandInvocation) -> Option<CommandAction> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["ars_ocultas"] | ["ars_ocultas", "status"] => Some(CommandAction::Status),
        ["ars_ocultas", "config"] => Some(CommandAction::ShowConfig),
        ["ars_ocultas", "config", "pickup"] => match command.argument("enabled") {
            Some(CommandArgumentValue::Boolean(v)) => Some(CommandAction::SetPickup(*v)),
            _ => None,
        },
        ["ars_ocultas", "config", "place"] => match command.argument("enabled") {
            Some(CommandArgumentValue::Boolean(v)) => Some(CommandAction::SetPlace(*v)),
            _ => None,
        },
        ["ars_ocultas", "recipes"] => Some(CommandAction::Recipes),
        ["ars_ocultas", "altar"] => Some(CommandAction::InspectAltar),
        _ => None,
    }
}

#[cfg(test)]
fn run_command(state: &State, dim: &str, raw: &str) -> Option<Vec<String>> {
    let action = rules::parse_command(raw)?;
    Some(execute_action(state, dim, action))
}

#[mod_api::horizon_mod]
impl Hooks for ArsOcultas {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        r.payload_handlers()
            .registrar("1")
            .play_to_server(filter_channel(), Arc::new(SpiritFilterHandler(self.s.clone())));

        let altar_be = r.block_entity_type("altar").blocks(&[ALTAR_BLOCK]).build();
        let _ = r.block_entity_part(&altar_be, AltarPart(self.s.clone()));

        let altar_block = r.block_key(ALTAR_BLOCK);
        r.block_container(&altar_block, altar_container());
        r.menu_part(ALTAR_MENU, AltarMenuPart);
    }

    fn use_item_on_block(&self, host: HostSide, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
        let HostSide::Server(server) = host else {
            return Flow::Continue;
        };
        if event.phase != UsePhase::Block {
            return Flow::Continue;
        }
        let Some(stack) = event.click.stack else {
            return Flow::Continue;
        };
        let item_id = game::item_name(&*server, stack);
        let Some(gem_kind) = SoulGemKind::from_item_id(&item_id) else {
            return Flow::Continue;
        };
        let dim_id = event.click.dimension.key().id();
        let Some(level) = server.level(dim_id) else {
            return Flow::Continue;
        };
        let pos = event.click.pos;
        if game::block_at(&*server, level, pos).as_deref() != Some(MOB_JAR_BLOCK) {
            return Flow::Continue;
        }
        let jar_nbt = game::block_entity_nbt(&*server, level, pos).unwrap_or_default();
        let jar_entity = game::jar_entity_id(&jar_nbt);
        let gem_entity = game::stack_entity_data_id(stack);
        let checked_entity = gem_entity.as_deref().or(jar_entity.as_deref());
        let tags = checked_entity
            .map(|id| game::entity_tag_flags(&*server, id))
            .unwrap_or_default();

        let decision = rules::decide_soul_gem_jar_interaction(
            self.s.config(),
            gem_kind,
            gem_entity.as_deref(),
            jar_entity.as_deref(),
            tags,
        );

        match decision {
            SoulGemAction::Ignore => Flow::Continue,
            SoulGemAction::Denied(reason) => {
                let msg = match reason {
                    SoulGemDenyReason::DisabledByConfig => {
                        "Soul Gem containment jar interaction is disabled by server config."
                    }
                    SoulGemDenyReason::JarBlacklist => {
                        "This entity cannot be transferred with a Containment Jar."
                    }
                    SoulGemDenyReason::SoulGemDenyList => {
                        "This entity cannot be stored in a Soul Gem."
                    }
                    SoulGemDenyReason::TrinityGemDenyList => {
                        "This entity cannot be stored in a Trinity Gem."
                    }
                };
                game::tell(server, event.click.player, msg);
                *event.cancellation_result = InteractionResult::Fail;
                Flow::Cancel
            }
            SoulGemAction::PickupToGem { entity_id } => {
                game::tell(
                    server,
                    event.click.player,
                    format!(
                        "Ars Ocultas: Soul Gem pickup for {entity_id} requires Ars Nouveau MobJarTile API."
                    ),
                );
                *event.cancellation_result = InteractionResult::Fail;
                Flow::Cancel
            }
            SoulGemAction::PlaceIntoJar {
                entity_id,
                shatter_gem,
                ..
            } => {
                // Do not play the fragile shatter sound while placement is rejected
                // awaiting Ars Nouveau's MobJarTile API.
                let suffix = if shatter_gem {
                    " (gem would shatter on success)"
                } else {
                    ""
                };
                game::tell(
                    server,
                    event.click.player,
                    format!(
                        "Ars Ocultas: Soul Gem placement of {entity_id} requires Ars Nouveau MobJarTile API{suffix}."
                    ),
                );
                *event.cancellation_result = InteractionResult::Fail;
                Flow::Cancel
            }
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
        let Some(action) = parse_invocation(event.command) else {
            return Flow::Continue;
        };
        let dim = if matches!(action, CommandAction::InspectAltar) {
            event
                .command
                .dimension
                .id(&*host)
                .unwrap_or_else(|| host.dimension().to_owned())
        } else {
            String::new()
        };
        for line in execute_action(&self.s, &dim, action) {
            let _ = host.commands().feedback(Text::literal(line));
        }
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};
    use rules::{ALTAR_TICK_INTERVAL, MOD_ID};

    #[test]
    fn registers_altar_container_menu_payload_and_commands() {
        let mod_impl = ArsOcultas::default();
        let state = mod_impl.s.clone();
        let entries = vec![ModEntry::new(MOD_ID, Box::new(mod_impl))];
        testing::with_mods(entries.into(), || {
            let _world =
                mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
            let mut host = FakeHost::new();

            // Verify command registration has no leading slashes and uses typed arguments
            let mut reg_cmds = Vec::new();
            let hooks = ArsOcultas { s: state.clone() };
            hooks.register_commands(
                &mut host,
                &mut RegisterCommandsEvent {
                    commands: &mut reg_cmds,
                },
            );
            assert_eq!(reg_cmds.len(), COMMANDS.len());
            assert!(reg_cmds.iter().all(|c| !c.usage.starts_with('/')));

            // Verify command parsing & live config mutation through state + run_command
            let lines = run_command(&state, "minecraft:overworld", "/ars_ocultas status").unwrap();
            assert!(lines[0].contains("altar_cost=5000"));
            assert!(lines[0].contains("soul_gem.pickup=true"));

            let lines = run_command(&state, "minecraft:overworld", "/ars_ocultas config").unwrap();
            assert!(lines[0].contains("containment_jar.soul_gem.pickup=true"));

            let lines =
                run_command(&state, "minecraft:overworld", "/ars_ocultas config pickup false")
                    .unwrap();
            assert!(lines[0].contains("false"));
            assert!(!state.config().containment_jar_soul_gem_pickup);

            let lines =
                run_command(&state, "minecraft:overworld", "/ars_ocultas config place false")
                    .unwrap();
            assert!(lines[0].contains("false"));
            assert!(!state.config().containment_jar_soul_gem_place);

            let lines = run_command(&state, "minecraft:overworld", "/ars_ocultas recipes").unwrap();
            assert_eq!(lines.len(), 6);
            assert!(lines.iter().any(|l| l.contains("ars_ocultas:altar")));
            assert!(lines.iter().any(|l| l.contains("craft_stabilizer_tier4")));

            let lines = run_command(&state, "minecraft:overworld", "/ars_ocultas altar").unwrap();
            assert_eq!(lines.len(), 1);
            assert!(lines[0].contains("No ticking Sacrificial Altars"));

            // Verify recorded altar snapshot is reported by `/ars_ocultas altar`
            lock(&state.altars).insert(
                ("minecraft:overworld".to_owned(), [4, 65, -2]),
                AltarSnapshot {
                    occupied_slots: 3,
                    has_bowl_above: true,
                    status_code: 2,
                    nearby_source: 5000,
                    last_tick: 300,
                },
            );
            let lines = run_command(&state, "minecraft:overworld", "/ars_ocultas altar").unwrap();
            assert_eq!(lines.len(), 1);
            assert!(lines[0].contains("slots=3/27"));
            assert!(lines[0].contains("bowl_above=true"));
            assert!(lines[0].contains("source=5000"));
            // Other dimension sees no altar
            let nether_lines =
                run_command(&state, "minecraft:the_nether", "/ars_ocultas altar").unwrap();
            assert!(nether_lines[0].contains("No ticking Sacrificial Altars"));

            // Dispatch a real `RunModCommandEvent` through `Hooks::run_mod_command`
            let inv = CommandInvocation::new(
                vec!["ars_ocultas".into(), "config".into(), "pickup".into()],
                vec![CommandArgument::new(
                    "enabled".to_string(),
                    CommandArgumentValue::Boolean(true),
                )],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let mut cmd_event = RunModCommandEvent {
                command: &inv,
                source: &CommandSource::Console {
                    permission: PermissionLevel::Owners,
                },
                cancelled: false,
            };
            assert_eq!(hooks.run_mod_command(&mut host, &mut cmd_event), Flow::Cancel);
            assert!(state.config().containment_jar_soul_gem_pickup);
            assert_eq!(host.commands.feedback.len(), 1);

            assert!(run_command(&state, "minecraft:overworld", "/other_mod status").is_none());
        });
    }

    #[test]
    fn command_invocation_parsing_and_no_leading_slash() {
        for usage in COMMANDS {
            assert!(
                !usage.starts_with('/'),
                "command usage must not start with '/': {usage}"
            );
        }
        let dim = DimensionKey::OVERWORLD;
        let inv = CommandInvocation::new(
            vec!["ars_ocultas".into(), "status".into()],
            vec![],
            dim,
            [0.0, 64.0, 0.0],
        );
        assert_eq!(parse_invocation(&inv), Some(CommandAction::Status));

        let inv_pickup = CommandInvocation::new(
            vec!["ars_ocultas".into(), "config".into(), "pickup".into()],
            vec![CommandArgument::new(
                "enabled".to_string(),
                CommandArgumentValue::Boolean(false),
            )],
            dim,
            [0.0, 64.0, 0.0],
        );
        assert_eq!(
            parse_invocation(&inv_pickup),
            Some(CommandAction::SetPickup(false))
        );

        let inv_place = CommandInvocation::new(
            vec!["ars_ocultas".into(), "config".into(), "place".into()],
            vec![CommandArgument::new(
                "enabled".to_string(),
                CommandArgumentValue::Boolean(true),
            )],
            dim,
            [0.0, 64.0, 0.0],
        );
        assert_eq!(
            parse_invocation(&inv_place),
            Some(CommandAction::SetPlace(true))
        );

        let inv_recipes = CommandInvocation::new(
            vec!["ars_ocultas".into(), "recipes".into()],
            vec![],
            dim,
            [0.0, 64.0, 0.0],
        );
        assert_eq!(parse_invocation(&inv_recipes), Some(CommandAction::Recipes));

        let inv_other = CommandInvocation::new(
            vec!["other".into(), "status".into()],
            vec![],
            dim,
            [0.0, 64.0, 0.0],
        );
        assert_eq!(parse_invocation(&inv_other), None);
    }

    #[test]
    fn altar_container_matches_upstream_27_single_stack_slots() {
        let c = altar_container();
        assert_eq!(c.slots, 27);
        assert_eq!(c.inputs.len(), 27);
        assert_eq!(c.outputs.len(), 27);
        assert_eq!(c.menu.as_deref(), Some(ALTAR_MENU));
        for face in &c.faces {
            assert_eq!(face.len(), 27);
        }
        assert_eq!(rules::altar_slot_rule(0), (true, 1));
        assert_eq!(rules::altar_slot_rule(26), (true, 1));
        assert_eq!(rules::altar_slot_rule(27), (false, 0));
    }

    #[test]
    fn spirit_filter_state_updates_cleanly() {
        let state = State::default();
        assert_eq!(state.spirit_filter("minecraft:overworld", [1, 64, 2]), None);
        state.set_spirit_filter("minecraft:overworld".into(), [1, 64, 2], true);
        assert_eq!(
            state.spirit_filter("minecraft:overworld", [1, 64, 2]),
            Some(true)
        );
        // Same position in another dimension is tracked independently
        assert_eq!(state.spirit_filter("minecraft:the_nether", [1, 64, 2]), None);
        state.set_spirit_filter("minecraft:the_nether".into(), [1, 64, 2], false);
        assert_eq!(
            state.spirit_filter("minecraft:the_nether", [1, 64, 2]),
            Some(false)
        );
        assert_eq!(
            state.spirit_filter("minecraft:overworld", [1, 64, 2]),
            Some(true)
        );
        assert_eq!(ALTAR_TICK_INTERVAL, 300);
    }

    #[test]
    fn inspect_altar_sorts_deterministically_and_filters_dimension() {
        let state = State::default();
        lock(&state.altars).insert(
            ("minecraft:overworld".to_owned(), [10, 100, 0]),
            AltarSnapshot {
                occupied_slots: 1,
                has_bowl_above: false,
                status_code: 0,
                nearby_source: 0,
                last_tick: 10,
            },
        );
        lock(&state.altars).insert(
            ("minecraft:overworld".to_owned(), [-2, 100, 5]),
            AltarSnapshot {
                occupied_slots: 4,
                has_bowl_above: true,
                status_code: 3,
                nearby_source: 5000,
                last_tick: 300,
            },
        );
        lock(&state.altars).insert(
            ("minecraft:the_end".to_owned(), [0, 64, 0]),
            AltarSnapshot {
                occupied_slots: 0,
                has_bowl_above: false,
                status_code: 0,
                nearby_source: 0,
                last_tick: 20,
            },
        );
        let lines = execute_action(&state, "minecraft:overworld", CommandAction::InspectAltar);
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains("[-2, 100, 5]"), "expected sorted first: {}", lines[0]);
        assert!(lines[1].contains("[10, 100, 0]"), "expected sorted second: {}", lines[1]);
        let end_lines = execute_action(&state, "minecraft:the_end", CommandAction::InspectAltar);
        assert_eq!(end_lines.len(), 1);
        assert!(end_lines[0].contains("[0, 64, 0]"));
    }

    #[test]
    fn run_mod_command_dispatches_place_recipes_and_ignores_other_mods() {
        let mod_impl = ArsOcultas::default();
        let state = mod_impl.s.clone();
        let entries = vec![ModEntry::new(MOD_ID, Box::new(mod_impl))];
        testing::with_mods(entries.into(), || {
            let _world =
                mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
            let mut host = FakeHost::new();
            let hooks = ArsOcultas { s: state.clone() };

            // `config place false` mutates config and emits feedback
            let place_inv = CommandInvocation::new(
                vec!["ars_ocultas".into(), "config".into(), "place".into()],
                vec![CommandArgument::new(
                    "enabled".to_string(),
                    CommandArgumentValue::Boolean(false),
                )],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            let mut ev = RunModCommandEvent {
                command: &place_inv,
                source: &CommandSource::Console {
                    permission: PermissionLevel::Owners,
                },
                cancelled: false,
            };
            assert_eq!(hooks.run_mod_command(&mut host, &mut ev), Flow::Cancel);
            assert!(!state.config().containment_jar_soul_gem_place);

            // `recipes` outputs header + 5 recipes
            let recipes_inv = CommandInvocation::new(
                vec!["ars_ocultas".into(), "recipes".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            let mut ev2 = RunModCommandEvent {
                command: &recipes_inv,
                source: &CommandSource::Console {
                    permission: PermissionLevel::Owners,
                },
                cancelled: false,
            };
            assert_eq!(hooks.run_mod_command(&mut host, &mut ev2), Flow::Cancel);
            assert_eq!(host.commands.feedback.len(), 7);

            // Unknown mod command passes through
            let other_inv = CommandInvocation::new(
                vec!["other_mod".into(), "status".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            let mut ev3 = RunModCommandEvent {
                command: &other_inv,
                source: &CommandSource::Console {
                    permission: PermissionLevel::Owners,
                },
                cancelled: false,
            };
            assert_eq!(hooks.run_mod_command(&mut host, &mut ev3), Flow::Continue);
        });
    }
}
