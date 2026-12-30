//! Horizon port of Ars Énergistique (`arseng`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, unit-tested in `tests/logic`).
//! Horizon `Hooks`, `Parts`, commands, tooltips, and block/item interactions live here.

pub mod rules;
mod game;
mod optional_data;

use game::{facing_from_yaw, give, item_id, living, lock, read_cell, stack, tell, write_cell};
use mod_api::*;
use rules::{
    ALL_CELL_ITEMS, ArsengCommand, BLOCK_ME_SOURCE_JAR, BLOCK_SOURCE_ACCEPTOR,
    ITEM_CABLE_SOURCE_ACCEPTOR, ITEM_SOURCE_ACCEPTOR, ITEM_SOURCE_P2P_TUNNEL,
    ITEM_SPELL_P2P_TUNNEL, SPELL_P2P_POWER_DRAIN_PER_TICK, SourceCell, WorldState, converter,
    format_source, jar_comparator_output, jar_connectable_sides, parse_command, spell_p2p_speed,
    spell_p2p_velocity, swap_converter_form,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Horizon command tree usages registered via `Hooks::register_commands`.
const COMMANDS: &[&str] = &[
    "arseng",
    "arseng status",
    "arseng cell info",
    "arseng cell fill <amount:long>",
    "arseng cell drain <amount:long>",
    "arseng cell void <enabled:boolean>",
    "arseng convert <source_amount:integer>",
    "arseng p2p source",
    "arseng p2p source <frequency:integer>",
    "arseng p2p spell",
    "arseng p2p spell <accel:integer>",
    "arseng p2p spell <accel:integer> <decel:integer>",
    "arseng config ae_per_source",
    "arseng config ae_per_source <value:number>",
    "arseng config output_p2p_buffer",
    "arseng config output_p2p_buffer <value:integer>",
];

/// Shared runtime state held across hooks and Parts.
#[derive(Default)]
pub struct State {
    pub world: Mutex<WorldState>,
    /// Cached during `Hooks::register` (`ctx.mods()` is unavailable during `Packages` phase).
    pub ae2_loaded: AtomicBool,
}

/// Root mod entry point.
#[derive(Default)]
pub struct Arseng {
    s: Arc<State>,
}

impl Arseng {
    pub fn with_state(s: Arc<State>) -> Self {
        Self { s }
    }
}

/// Part attached to `arseng:me_source_jar` (block entity + block hooks).
pub struct JarPart(pub Arc<State>);

#[mod_api::horizon_part]
impl BlockEntityPart for JarPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let dim = host.dimension().to_owned();
        let mut world = lock(&self.0.world);
        if !world.jars.contains_key(&(dim.clone(), event.pos)) {
            world.place_jar(dim, event.pos, rules::Facing::North);
        } else {
            let _ = world.sync_jar_fills();
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for JarPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = facing_from_yaw(event.context.yaw);
        level
            .state_with_property(event.state, "facing", facing.as_str())
            .map(Some)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = event.click.player;
        let hand = event.click.hand;
        let pos = event.click.pos;
        let sneaking = host
            .player(player)
            .and_then(|p| p.entity().is_shift_key_down(&*host))
            .unwrap_or(false);
        let held = living(&*host, player).and_then(|l| l.hand_item(&*host, hand));
        let dim = host.dimension().to_owned();

        if let Some(mut stack_in_hand) = held
            && let Some(mut cell) = read_cell(&*host, &stack_in_hand)
        {
            let msg = {
                let mut world = lock(&self.0.world);
                if !world.jars.contains_key(&(dim.clone(), pos)) {
                    world.place_jar(dim, pos, rules::Facing::North);
                }
                if sneaking {
                    // Sneak-right-click drains from ME Source Jar network into the held cell.
                    let room = cell.free_space();
                    let drawn = world.extract_network_source(room);
                    let stored = cell.insert(drawn, false);
                    format!(
                        "ME Source Jar -> Cell: +{} Source ({})",
                        format_source(stored),
                        cell.summary()
                    )
                } else {
                    // Right-click deposits from held cell into ME Source Jar network.
                    let avail = cell.amount;
                    let deposited = world.insert_network_source(avail);
                    cell.extract(deposited, false);
                    format!(
                        "Cell -> ME Source Jar: -{} Source (network {}/{})",
                        format_source(deposited),
                        format_source(world.network_source),
                        format_source(world.network_capacity()),
                    )
                }
            };
            write_cell(&mut stack_in_hand, &cell);
            if let Some(l) = living(&*host, player) {
                let _ = l.set_hand_item(host, hand, Some(stack_in_hand));
            }
            tell(host, player, msg);
            return Some(InteractionResult::SuccessServer);
        }

        let summary = {
            let mut world = lock(&self.0.world);
            if !world.jars.contains_key(&(dim.clone(), pos)) {
                world.place_jar(dim.clone(), pos, rules::Facing::North);
            }
            let facing = world
                .jars
                .get(&(dim, pos))
                .map(|j| j.facing)
                .unwrap_or(rules::Facing::North);
            let sides = jar_connectable_sides(facing);
            let signal = jar_comparator_output(world.network_source);
            format!(
                "ME Source Jar: {} / {} Source ({} jars, comparator {signal}/15, connectable: {}, {}, {})",
                format_source(world.network_source),
                format_source(world.network_capacity()),
                world.jar_count(),
                sides[0].as_str(),
                sides[1].as_str(),
                sides[2].as_str(),
            )
        };
        tell(host, player, summary);
        Some(InteractionResult::SuccessServer)
    }
}

/// Part attached to `arseng:source_acceptor` (ME Source Converter).
pub struct ConverterPart(pub Arc<State>);

#[mod_api::horizon_part]
impl BlockEntityPart for ConverterPart {}

#[mod_api::horizon_part]
impl BlockPart for ConverterPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = event.click.player;
        let hand = event.click.hand;
        let pos = event.click.pos;
        let dim = host.dimension().to_owned();
        let held = living(&*host, player).and_then(|l| l.hand_item(&*host, hand));

        if let Some(mut stack_in_hand) = held
            && let Some(mut cell) = read_cell(&*host, &stack_in_hand)
            && cell.amount > 0
        {
            let take = cell.extract(rules::SOURCE_AMOUNT_PER_OPERATION, false) as i32;
            let ae = lock(&self.0.world).convert_at(&dim, pos, take);
            write_cell(&mut stack_in_hand, &cell);
            if let Some(l) = living(&*host, player) {
                let _ = l.set_hand_item(host, hand, Some(stack_in_hand));
            }
            tell(
                host,
                player,
                format!(
                    "ME Source Converter: converted {} Source -> {:.1} AE ({})",
                    format_source(i64::from(take)),
                    ae,
                    cell.summary(),
                ),
            );
            return Some(InteractionResult::SuccessServer);
        }

        let (ratio, total) = {
            let world = lock(&self.0.world);
            (world.config.ae_per_source, world.total_ae_generated)
        };
        tell(
            host,
            player,
            format!(
                "ME Source Converter: {:.1} AE/Source, {:.1} AE generated total",
                ratio, total
            ),
        );
        Some(InteractionResult::SuccessServer)
    }
}

/// Part attached to all 10 ME Source Storage Cells and Portable Source Cells.
pub struct CellItemPart(pub Arc<State>);

#[mod_api::horizon_part]
impl ItemPart for CellItemPart {
    fn use_item(
        &self,
        host: HostSide,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let player = host.players().acting_player()?.uuid();
        let sneaking = host
            .player(player)
            .and_then(|p| p.entity().is_shift_key_down(&*host))
            .unwrap_or(false);
        let cell = read_cell(&*host, event.stack)?;

        if sneaking && cell.can_disassemble() {
            let items = cell.disassembly_items();
            let mut resolved = Vec::with_capacity(items.len());
            let mut missing = Vec::new();
            for (id, count) in items {
                if let Some(s) = stack(&*host, id, count) {
                    resolved.push((id, count, s));
                } else {
                    missing.push(format!("{count}x {id}"));
                }
            }
            // Do not destroy the cell if external mod components (e.g. `ae2:*`) are absent.
            if !missing.is_empty() {
                tell(
                    host,
                    player,
                    format!(
                        "Cannot disassemble cell without missing mod items: {}",
                        missing.join(", ")
                    ),
                );
                return Some(InteractionResult::SuccessServer);
            }
            let mut returned = Vec::with_capacity(resolved.len());
            for (id, count, s) in resolved {
                let _ = give(host, player, s);
                returned.push(format!("{count}x {id}"));
            }
            if let Some(l) = living(&*host, player) {
                let _ = l.set_hand_item(host, event.hand, None);
            }
            tell(
                host,
                player,
                format!("Disassembled cell -> {}", returned.join(", ")),
            );
            return Some(InteractionResult::SuccessServer);
        }

        tell(
            host,
            player,
            format!(
                "{} | {} | idle {:.1} AE/t",
                cell.summary(),
                cell.status().label(),
                cell.idle_drain(),
            ),
        );
        Some(InteractionResult::SuccessServer)
    }

    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let Some(cell) = read_cell(&*host, event.stack) else {
            return;
        };
        event
            .lines
            .push((Text::literal(cell.summary()), cell.status().led_color()));
        event.lines.push((
            Text::literal(format!(
                "Idle drain: {:.1} AE/t | Upgrades: {}",
                cell.idle_drain(),
                cell.kind.upgrade_slots()
            )),
            0xFFAAAAAA,
        ));
        if let Some(rate) = cell.charge_rate() {
            event.lines.push((
                Text::literal(format!("Portable charge rate: {:.0} AE/t", rate)),
                rules::PORTABLE_CELL_TINT | 0xFF00_0000,
            ));
        }
    }
}

/// Part attached to `arseng:source_acceptor` and `arseng:cable_source_acceptor`.
pub struct ConverterItemPart(pub Arc<State>);

#[mod_api::horizon_part]
impl ItemPart for ConverterItemPart {
    fn use_item(
        &self,
        host: HostSide,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Pass);
        };
        let player = host.players().acting_player()?.uuid();
        let sneaking = host
            .player(player)
            .and_then(|p| p.entity().is_shift_key_down(&*host))
            .unwrap_or(false);
        if !sneaking {
            return None;
        }
        let id = item_id(&*host, event.stack);
        let target_id = swap_converter_form(id)?;
        let swapped = stack(&*host, target_id, event.stack.count())?;
        if let Some(l) = living(&*host, player) {
            let _ = l.set_hand_item(host, event.hand, Some(swapped));
        }
        tell(host, player, format!("Converted {id} -> {target_id}"));
        Some(InteractionResult::SuccessServer)
    }

    fn tooltip(&self, _host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let ratio = lock(&self.0.world).config.ae_per_source;
        event.lines.push((
            Text::literal(format!("Converts Source to AE ({:.1} AE/Source)", ratio)),
            0xFFAA88FF,
        ));
        event.lines.push((
            Text::literal("Sneak-use to toggle block / cable part form"),
            0xFFAAAAAA,
        ));
    }
}

/// Part attached to `arseng:source_p2p_tunnel` and `arseng:spell_p2p_tunnel`.
pub struct TunnelItemPart(pub Arc<State>);

#[mod_api::horizon_part]
impl ItemPart for TunnelItemPart {
    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let id = item_id(&*host, event.stack);
        if id == ITEM_SOURCE_P2P_TUNNEL {
            let buf = lock(&self.0.world).config.output_p2p_buffer;
            event.lines.push((
                Text::literal(format!(
                    "Source P2P output buffer: {} Source",
                    format_source(i64::from(buf))
                )),
                0xFFCC77FF,
            ));
            event.lines.push((
                Text::literal("Attune with Source Gem, Archwood, or magic plants"),
                0xFFAAAAAA,
            ));
        } else if id == ITEM_SPELL_P2P_TUNNEL {
            event.lines.push((
                Text::literal(format!(
                    "Spell P2P base speed: {:.1} (max {:.1} with Accelerate, {:.1} AE/t)",
                    spell_p2p_speed(0, 0),
                    spell_p2p_speed(2, 0),
                    SPELL_P2P_POWER_DRAIN_PER_TICK,
                )),
                0xFF77DDFF,
            ));
            event.lines.push((
                Text::literal("Attune with Spell Book, Prism, Parchment, or Spell Bow"),
                0xFFAAAAAA,
            ));
        }
    }
}

/// Map a structured Horizon `CommandInvocation` to our pure `ArsengCommand`.
fn decode_invocation(cmd: &CommandInvocation) -> Result<ArsengCommand, &'static str> {
    let words: Vec<&str> = cmd.literals.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["arseng"] | ["arseng", "status"] => Ok(ArsengCommand::Status),
        ["arseng", "cell", "info"] => Ok(ArsengCommand::CellInfo),
        ["arseng", "cell", "fill"] => match cmd.argument("amount") {
            Some(CommandArgumentValue::Long(v)) => Ok(ArsengCommand::CellFill(*v)),
            Some(CommandArgumentValue::Integer(v)) => Ok(ArsengCommand::CellFill(i64::from(*v))),
            _ => Err("usage: /arseng cell fill <amount>"),
        },
        ["arseng", "cell", "drain"] => match cmd.argument("amount") {
            Some(CommandArgumentValue::Long(v)) => Ok(ArsengCommand::CellDrain(*v)),
            Some(CommandArgumentValue::Integer(v)) => Ok(ArsengCommand::CellDrain(i64::from(*v))),
            _ => Err("usage: /arseng cell drain <amount>"),
        },
        ["arseng", "cell", "void"] => match cmd.argument("enabled") {
            Some(CommandArgumentValue::Boolean(v)) => Ok(ArsengCommand::CellVoid(*v)),
            _ => Err("usage: /arseng cell void <true|false>"),
        },
        ["arseng", "convert"] => match cmd.argument("source_amount") {
            Some(CommandArgumentValue::Integer(v)) => Ok(ArsengCommand::Convert(*v)),
            _ => Err("usage: /arseng convert <source_amount>"),
        },
        ["arseng", "p2p", "source"] => {
            let freq = match cmd.argument("frequency") {
                Some(CommandArgumentValue::Integer(v)) if (0..=65535).contains(v) => {
                    Some(*v as u16)
                }
                Some(_) => return Err("frequency must be 0..=65535"),
                None => None,
            };
            Ok(ArsengCommand::P2pSource(freq))
        }
        ["arseng", "p2p", "spell"] => {
            let accel = match cmd.argument("accel") {
                Some(CommandArgumentValue::Integer(v)) => *v,
                _ => 0,
            };
            let decel = match cmd.argument("decel") {
                Some(CommandArgumentValue::Integer(v)) => *v,
                _ => 0,
            };
            Ok(ArsengCommand::P2pSpell { accel, decel })
        }
        ["arseng", "config", "ae_per_source"] => match cmd.argument("value") {
            Some(CommandArgumentValue::Number(v)) => Ok(ArsengCommand::ConfigSetAe(*v)),
            None => Ok(ArsengCommand::ConfigGetAe),
            _ => Err("ae_per_source must be a number"),
        },
        ["arseng", "config", "output_p2p_buffer"] => match cmd.argument("value") {
            Some(CommandArgumentValue::Integer(v)) => Ok(ArsengCommand::ConfigSetBuffer(*v)),
            None => Ok(ArsengCommand::ConfigGetBuffer),
            _ => Err("output_p2p_buffer must be an integer"),
        },
        _ => Err("usage: /arseng <status|cell|convert|p2p|config>"),
    }
}

/// Execute a text command string (used by unit tests & CLI helpers).
pub fn run_command_text(
    state: &Arc<State>,
    host: &mut dyn ServerHost,
    source: Option<u128>,
    raw: &str,
) -> String {
    match parse_command(raw) {
        Ok(cmd) => exec_command(state, host, source, cmd),
        Err(err) => format!("arseng: {err}"),
    }
}

/// Execute a parsed `ArsengCommand` and return its feedback message.
pub fn exec_command(
    state: &Arc<State>,
    host: &mut dyn ServerHost,
    source: Option<u128>,
    cmd: ArsengCommand,
) -> String {
    match cmd {
        ArsengCommand::Status => {
            let w = lock(&state.world);
            format!(
                "arseng: {} jars, {}/{} Source, {:.1} AE/Source, P2P buffer {}, {:.1} AE generated",
                w.jar_count(),
                format_source(w.network_source),
                format_source(w.network_capacity()),
                w.config.ae_per_source,
                format_source(i64::from(w.config.output_p2p_buffer)),
                w.total_ae_generated,
            )
        }
        ArsengCommand::CellInfo => {
            let Some(player) = source else {
                return "arseng: run as a player holding a Source Cell".into();
            };
            let Some(held) = living(&*host, player).and_then(|l| l.hand_item(&*host, Hand::Main))
            else {
                return "arseng: hold a Source Cell in your main hand".into();
            };
            match read_cell(&*host, &held) {
                Some(cell) => format!("arseng: {} [{}]", cell.summary(), cell.status().label()),
                None => "arseng: main-hand item is not a Source Cell".into(),
            }
        }
        ArsengCommand::CellFill(amount) => match source {
            Some(player) => edit_held_cell(host, player, |cell| {
                let added = cell.insert(amount, false);
                format!(
                    "arseng: filled +{} Source -> {}",
                    format_source(added),
                    cell.summary()
                )
            }),
            None => "arseng: run as a player holding a Source Cell".into(),
        },
        ArsengCommand::CellDrain(amount) => match source {
            Some(player) => edit_held_cell(host, player, |cell| {
                let taken = cell.extract(amount, false);
                format!(
                    "arseng: drained -{} Source -> {}",
                    format_source(taken),
                    cell.summary()
                )
            }),
            None => "arseng: run as a player holding a Source Cell".into(),
        },
        ArsengCommand::CellVoid(enabled) => match source {
            Some(player) => edit_held_cell(host, player, |cell| {
                cell.has_void_card = enabled;
                format!(
                    "arseng: void card {} -> {}",
                    if enabled { "enabled" } else { "disabled" },
                    cell.summary()
                )
            }),
            None => "arseng: run as a player holding a Source Cell".into(),
        },
        ArsengCommand::Convert(amount) => {
            let ratio = lock(&state.world).config.ae_per_source;
            let ae = converter::source_to_ae(amount, ratio);
            format!(
                "arseng: {} Source = {:.1} AE (ratio {:.1} AE/Source)",
                format_source(i64::from(amount)),
                ae,
                ratio,
            )
        }
        ArsengCommand::P2pSource(freq) => {
            let mut w = lock(&state.world);
            match freq {
                Some(f) => {
                    let t = w.tunnel_mut(f);
                    format!(
                        "arseng: Source P2P freq {f}: {}/{} Source",
                        format_source(i64::from(t.buffer)),
                        format_source(i64::from(t.max_buffer)),
                    )
                }
                None => format!(
                    "arseng: Source P2P output buffer = {} Source ({} active tunnels)",
                    format_source(i64::from(w.config.output_p2p_buffer)),
                    w.p2p_tunnels.len(),
                ),
            }
        }
        ArsengCommand::P2pSpell { accel, decel } => {
            let vel = spell_p2p_velocity(rules::Direction::North, accel, decel);
            let speed = spell_p2p_speed(accel, decel);
            format!(
                "arseng: Spell P2P accel={accel} decel={decel} -> speed={speed:.2} (north vel [{:.2}, {:.2}, {:.2}])",
                vel[0], vel[1], vel[2],
            )
        }
        ArsengCommand::ConfigGetAe => {
            let v = lock(&state.world).config.ae_per_source;
            format!("arseng: ae_per_source = {v:.2}")
        }
        ArsengCommand::ConfigSetAe(value) => match lock(&state.world).config.set_ae_per_source(value)
        {
            Ok(v) => format!("arseng: set ae_per_source = {v:.2}"),
            Err(e) => format!("arseng: {e}"),
        },
        ArsengCommand::ConfigGetBuffer => {
            let v = lock(&state.world).config.output_p2p_buffer;
            format!("arseng: output_p2p_buffer = {v}")
        }
        ArsengCommand::ConfigSetBuffer(value) => {
            match lock(&state.world).config.set_output_p2p_buffer(value) {
                Ok(v) => format!("arseng: set output_p2p_buffer = {v}"),
                Err(e) => format!("arseng: {e}"),
            }
        }
    }
}

fn edit_held_cell(
    host: &mut dyn ServerHost,
    player: u128,
    f: impl FnOnce(&mut SourceCell) -> String,
) -> String {
    let Some(mut held) = living(&*host, player).and_then(|l| l.hand_item(&*host, Hand::Main))
    else {
        return "arseng: hold a Source Cell in your main hand".into();
    };
    let Some(mut cell) = read_cell(&*host, &held) else {
        return "arseng: main-hand item is not a Source Cell".into();
    };
    let msg = f(&mut cell);
    write_cell(&mut held, &cell);
    if let Some(l) = living(&*host, player) {
        let _ = l.set_hand_item(host, Hand::Main, Some(held));
    }
    msg
}

/// Collect AE2-dependent data pack files only when `ae2` is installed.
pub fn collect_optional_data_pack_files(ae2_loaded: bool) -> Vec<(String, Vec<u8>)> {
    if !ae2_loaded {
        return Vec::new();
    }
    optional_data::AE2_RECIPES
        .iter()
        .chain(optional_data::AE2_ADVANCEMENTS.iter())
        .map(|(key, body)| ((*key).to_owned(), body.as_bytes().to_vec()))
        .collect()
}

#[mod_api::horizon_mod]
impl Hooks for Arseng {
    fn data_pack_files(&self, _host: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        let ae2_loaded = self.s.ae2_loaded.load(Ordering::Relaxed);
        event
            .files
            .extend(collect_optional_data_pack_files(ae2_loaded));
    }

    fn register(&self, r: &mut dyn Registrar, ctx: &RegistrationContext) {
        let s = &self.s;
        s.ae2_loaded
            .store(ctx.mods().get("ae2").is_some(), Ordering::Relaxed);

        // Block entities & block Parts for the two Ars Énergistique blocks.
        let jar_be = r
            .block_entity_type("me_source_jar")
            .blocks(&[BLOCK_ME_SOURCE_JAR])
            .build();
        let converter_be = r
            .block_entity_type("source_acceptor")
            .blocks(&[BLOCK_SOURCE_ACCEPTOR])
            .build();
        let _ = r.block_entity_part(&jar_be, JarPart(s.clone()));
        let _ = r.block_entity_part(&converter_be, ConverterPart(s.clone()));

        // Item Parts for all 10 source storage & portable cells.
        for id in ALL_CELL_ITEMS {
            let key = r.item_key(id);
            let _ = r.item_part(key, CellItemPart(s.clone()));
        }

        // Item Parts for block/cable converter swap and P2P tunnels.
        for id in [ITEM_SOURCE_ACCEPTOR, ITEM_CABLE_SOURCE_ACCEPTOR] {
            let key = r.item_key(id);
            let _ = r.item_part(key, ConverterItemPart(s.clone()));
        }
        for id in [ITEM_SOURCE_P2P_TUNNEL, ITEM_SPELL_P2P_TUNNEL] {
            let key = r.item_key(id);
            let _ = r.item_part(key, TunnelItemPart(s.clone()));
        }
    }

    fn block_changed(&self, level: &dyn LevelHost, event: &mut BlockChangedEvent) {
        let old_id = level.state_block(event.old).unwrap_or("");
        let new_id = level.state_block(event.new).unwrap_or("");
        let dim = event.dimension.key().to_string();
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        if old_id == BLOCK_ME_SOURCE_JAR && new_id != BLOCK_ME_SOURCE_JAR {
            lock(&self.s.world).remove_jar(&dim, pos);
        } else if new_id == BLOCK_ME_SOURCE_JAR && old_id != BLOCK_ME_SOURCE_JAR {
            lock(&self.s.world).place_jar(dim.clone(), pos, rules::Facing::North);
        }
        if old_id == BLOCK_SOURCE_ACCEPTOR && new_id != BLOCK_SOURCE_ACCEPTOR {
            lock(&self.s.world).remove_converter(&dim, pos);
        } else if new_id == BLOCK_SOURCE_ACCEPTOR && old_id != BLOCK_SOURCE_ACCEPTOR {
            lock(&self.s.world).place_converter(dim, pos);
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
        if event.command.literals.first().map(String::as_str) != Some("arseng") {
            return Flow::Continue;
        }
        let player = match event.source {
            CommandSource::Player { player, .. } => Some(player.uuid()),
            _ => None,
        };
        let line = match decode_invocation(event.command) {
            Ok(cmd) => exec_command(&self.s, host, player, cmd),
            Err(err) => format!("arseng: {err}"),
        };
        let _ = host.commands().feedback(Text::literal(line));
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let state = Arc::new(State::default());
        let entries = vec![ModEntry::new("arseng", Box::new(Arseng::with_state(state)))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert_eq!(COMMANDS.len(), 16);
        });
    }

    #[test]
    fn decode_invocation_handles_commands_and_arguments() {
        let dim = DimensionKey::OVERWORLD;
        let inv = CommandInvocation::new(
            vec!["arseng".into(), "p2p".into(), "spell".into()],
            vec![
                CommandArgument::new("accel".into(), CommandArgumentValue::Integer(2)),
                CommandArgument::new("decel".into(), CommandArgumentValue::Integer(1)),
            ],
            dim.clone(),
            [0.0; 3],
        );
        assert_eq!(
            decode_invocation(&inv),
            Ok(ArsengCommand::P2pSpell { accel: 2, decel: 1 })
        );

        let inv_fill = CommandInvocation::new(
            vec!["arseng".into(), "cell".into(), "fill".into()],
            vec![CommandArgument::new(
                "amount".into(),
                CommandArgumentValue::Long(5_000),
            )],
            dim,
            [0.0; 3],
        );
        assert_eq!(decode_invocation(&inv_fill), Ok(ArsengCommand::CellFill(5_000)));
    }

    #[test]
    fn commands_status_convert_p2p_and_config_work_on_fake_host() {
        let state = Arc::new(State::default());
        let entries = vec![ModEntry::new(
            "arseng",
            Box::new(Arseng::with_state(state.clone())),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let player = 1_u128;
            host.join(player, 1);

            {
                let mut w = lock(&state.world);
                w.place_jar("minecraft:overworld", [0, 64, 0], rules::Facing::North);
                w.place_jar("minecraft:overworld", [1, 64, 0], rules::Facing::East);
                assert_eq!(w.insert_network_source(7_500), 7_500);
            }

            let status = run_command_text(&state, &mut host, Some(player), "/arseng status");
            assert!(status.contains("2 jars"), "got: {status}");
            assert!(status.contains("7,500/20,000 Source"), "got: {status}");

            let conv = run_command_text(&state, &mut host, Some(player), "/arseng convert 100");
            assert!(conv.contains("1600.0 AE"), "got: {conv}");

            let p2p_spell =
                run_command_text(&state, &mut host, Some(player), "/arseng p2p spell 2 0");
            assert!(p2p_spell.contains("speed=0.70"), "got: {p2p_spell}");

            let set_ae =
                run_command_text(&state, &mut host, Some(player), "/arseng config ae_per_source 20");
            assert!(set_ae.contains("20.00"), "got: {set_ae}");
            let conv2 = run_command_text(&state, &mut host, Some(player), "/arseng convert 10");
            assert!(conv2.contains("200.0 AE"), "got: {conv2}");

            let bad = run_command_text(
                &state,
                &mut host,
                Some(player),
                "/arseng config ae_per_source -5",
            );
            assert!(bad.contains("must be a finite number >= 0"), "got: {bad}");

            let buf = run_command_text(
                &state,
                &mut host,
                Some(player),
                "/arseng config output_p2p_buffer 2500",
            );
            assert!(buf.contains("2500"), "got: {buf}");
            let p2p_src = run_command_text(&state, &mut host, Some(player), "/arseng p2p source 3");
            assert!(p2p_src.contains("0/2,500 Source"), "got: {p2p_src}");
        });
    }

    #[test]
    fn cell_component_roundtrip_and_facing_helper() {
        let state = Arc::new(State::default());
        let entries = vec![ModEntry::new("arseng", Box::new(Arseng::with_state(state)))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let id4k = Identifier::parse("arseng:source_storage_cell_4k").unwrap();
            let id1k = Identifier::parse("arseng:portable_source_cell_1k").unwrap();
            host.registries
                .resolve_items([id4k.clone(), id1k.clone()])
                .unwrap();

            let key = mod_api::prelude::ItemsHost::item_key(&host, &id4k).unwrap();
            let mut s = ItemStack::new(key, 1).unwrap();
            let mut cell = game::read_cell_with_id("arseng:source_storage_cell_4k", &s)
                .expect("valid cell");
            assert_eq!(cell.capacity(), 400_000);
            assert_eq!(cell.total_bytes(), 400);
            assert_eq!(cell.insert(12_345, false), 12_345);
            cell.has_void_card = true;
            write_cell(&mut s, &cell);

            let reloaded = game::read_cell_with_id("arseng:source_storage_cell_4k", &s)
                .expect("reloaded cell");
            assert_eq!(reloaded.amount, 12_345);
            assert!(reloaded.has_void_card);
            assert_eq!(reloaded.used_bytes(), 13);

            let pkey = mod_api::prelude::ItemsHost::item_key(&host, &id1k).unwrap();
            let mut ps = ItemStack::new(pkey, 1).unwrap();
            let mut pcell = game::read_cell_with_id("arseng:portable_source_cell_1k", &ps)
                .expect("valid portable cell");
            assert_eq!(pcell.capacity(), 50_000);
            pcell.energy_cards = 3;
            write_cell(&mut ps, &pcell);
            let preloaded = game::read_cell_with_id("arseng:portable_source_cell_1k", &ps)
                .expect("reloaded portable cell");
            // Bytecode caps Energy Cards on portable source cells at 2 (240.0 AE/t max).
            assert_eq!(preloaded.energy_cards, 2);
            assert_eq!(preloaded.charge_rate(), Some(240.0));

            assert_eq!(facing_from_yaw(0.0), rules::Facing::North);
            assert_eq!(facing_from_yaw(90.0), rules::Facing::East);
            assert_eq!(facing_from_yaw(180.0), rules::Facing::South);
            assert_eq!(facing_from_yaw(-90.0), rules::Facing::West);
        });
    }

    #[test]
    fn optional_data_pack_files_gate_on_ae2() {
        assert!(collect_optional_data_pack_files(false).is_empty());

        let gated = collect_optional_data_pack_files(true);
        assert_eq!(optional_data::AE2_RECIPES.len(), 10);
        assert_eq!(optional_data::AE2_ADVANCEMENTS.len(), 10);
        assert_eq!(gated.len(), 20);

        for (key, bytes) in &gated {
            let body = std::str::from_utf8(bytes).expect("utf8 json");
            assert!(
                key.starts_with("recipe/arseng:") || key.starts_with("advancement/arseng:"),
                "unexpected pack key: {key}"
            );
            assert!(body.starts_with('{') && body.ends_with('}'), "bad json: {key}");
            if key.starts_with("recipe/") {
                assert!(body.contains("\"type\":\"minecraft:crafting_shapeless\""));
                assert!(
                    !body.contains("{\"item\":"),
                    "recipe {key} must use 26.4.1 flat string ingredients"
                );
            } else {
                assert!(
                    body.contains("\"recipes\":\"arseng:"),
                    "advancement {key} must use 26.4.1 plural `recipes` condition"
                );
            }
        }
    }

    #[test]
    fn data_pack_hook_and_jar_comparator_work_on_fake_host() {
        let state = Arc::new(State::default());
        let mod_impl = Arseng::with_state(state.clone());
        let entries = vec![ModEntry::new(
            "arseng",
            Box::new(Arseng::with_state(state.clone())),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut files = Vec::new();
            let mut event = DataPackFilesEvent { files: &mut files };
            mod_impl.data_pack_files(&mut host, &mut event);
            assert!(
                files.is_empty(),
                "standalone FakeHost without ae2 must emit 0 AE2-dependent data files"
            );

            let player = 7_u128;
            host.join(player, 1);
            let mut w = lock(&state.world);
            w.place_jar("minecraft:overworld", [0, 100, 0], rules::Facing::North);
            assert_eq!(w.insert_network_source(5_000), 5_000);
            assert_eq!(jar_comparator_output(w.network_source), 7);
            drop(w);

            let status = run_command_text(&state, &mut host, Some(player), "/arseng status");
            assert!(status.contains("5,000/10,000 Source"), "got: {status}");
            let cfg_buf =
                run_command_text(&state, &mut host, Some(player), "/arseng config output_p2p_buffer");
            assert!(cfg_buf.contains("1000"), "got: {cfg_buf}");
        });
    }
}
