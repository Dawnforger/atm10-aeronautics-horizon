//! Horizon port of LogisticsNetworks (`logisticsnetworks`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, tested in `tests/logic/`).
//! Horizon host glue (real `ITEMS`/`FLUIDS`/`ENERGY` capability moves, redstone signals,
//! commands, block interactions, server tick scheduling) lives here and in `game.rs`.

pub mod rules;
mod game;
mod optional_data;

use mod_api::*;
use rules::{
    ChannelMode, ChannelType, LogisticsWorld, NodePos, Side, WrenchMode,
};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Optional cross-mod flags recorded during `Hooks::register`.
#[derive(Default)]
pub struct OptionalMods {
    pub ae2: AtomicBool,
    pub refinedstorage: AtomicBool,
    pub ars_nouveau: AtomicBool,
    pub mekanism: AtomicBool,
}

/// Collect gated cross-mod recipes for whichever optional mods are loaded.
pub fn collect_optional_data_pack_files(
    ae2: bool,
    refinedstorage: bool,
    ars_nouveau: bool,
    mekanism: bool,
) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    let mut push_all = |entries: &[(&str, &str)]| {
        for (key, body) in entries {
            out.push(((*key).to_owned(), body.as_bytes().to_vec()));
        }
    };
    if ae2 {
        push_all(optional_data::AE2_RECIPES);
    }
    if refinedstorage {
        push_all(optional_data::REFINEDSTORAGE_RECIPES);
    }
    if ars_nouveau {
        push_all(optional_data::ARS_NOUVEAU_RECIPES);
    }
    if mekanism {
        push_all(optional_data::MEKANISM_RECIPES);
    }
    out
}

/// Shared runtime state owned by the mod.
#[derive(Default)]
pub struct ModState {
    pub world: Mutex<LogisticsWorld>,
    pub tick: Mutex<u64>,
    pub optional: OptionalMods,
}

impl ModState {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Registered command usages (Horizon syntax: `<name:id>`, `<name:integer>`).
pub const COMMANDS: &[&str] = &[
    "logisticsnetworks status",
    "logisticsnetworks list",
    "logisticsnetworks admin",
    "logisticsnetworks removeNodes",
    "logisticsnetworks create <name:id>",
    "logisticsnetworks info <name:id>",
    "logisticsnetworks cullNetwork <name:id>",
    "logisticsnetworks attach <name:id> <x:integer> <y:integer> <z:integer>",
    "logisticsnetworks channel <x:integer> <y:integer> <z:integer> <slot:integer> <mode:word> <kind:word> <priority:integer> <batch:integer> <delay:integer>",
    "logisticsnetworks upgrade <x:integer> <y:integer> <z:integer> <tier:word>",
    "logisticsnetworks bridge <x:integer> <y:integer> <z:integer> <left:id> <right:id>",
    "logisticsnetworks wrenchMode <mode:word>",
    "ln status",
    "ln list",
    "ln admin",
    "ln removeNodes",
    "ln create <name:id>",
    "ln info <name:id>",
    "ln cullNetwork <name:id>",
    "ln attach <name:id> <x:integer> <y:integer> <z:integer>",
    "ln channel <x:integer> <y:integer> <z:integer> <slot:integer> <mode:word> <kind:word> <priority:integer> <batch:integer> <delay:integer>",
    "ln upgrade <x:integer> <y:integer> <z:integer> <tier:word>",
    "ln bridge <x:integer> <y:integer> <z:integer> <left:id> <right:id>",
    "ln wrenchMode <mode:word>",
];

fn arg_str(cmd: &CommandInvocation, name: &str) -> Option<String> {
    match cmd.argument(name)? {
        CommandArgumentValue::Id(id) => Some(id.to_string()),
        CommandArgumentValue::String(s) => Some(s.clone()),
        _ => None,
    }
}

fn arg_i32(cmd: &CommandInvocation, name: &str) -> Option<i32> {
    match cmd.argument(name)? {
        CommandArgumentValue::Integer(n) => Some(*n),
        _ => None,
    }
}

/// Pure dispatcher for `/logisticsnetworks` and `/ln` commands. Returns `None` if unrelated.
pub fn dispatch_command(
    state: &ModState,
    dimension: &str,
    caller_uuid: Option<u128>,
    cmd: &CommandInvocation,
) -> Option<String> {
    let root = cmd.literals.first().map(String::as_str)?;
    if root != "logisticsnetworks" && root != "ln" {
        return None;
    }
    let sub = cmd.literals.get(1).map(String::as_str).unwrap_or("status");
    let mut world = lock(&state.world);

    let msg = match sub {
        "status" => world.format_status(),
        "list" => world.format_network_list(),
        "admin" => {
            let uuid = caller_uuid.unwrap_or(0);
            let on = world.toggle_admin(uuid);
            format!(
                "[LogisticsNetworks] admin mode {}",
                if on { "enabled" } else { "disabled" }
            )
        }
        "removeNodes" => {
            let removed = world.remove_all_nodes();
            format!("[LogisticsNetworks] removed {removed} nodes")
        }
        "create" => {
            let Some(name) = arg_str(cmd, "name") else {
                return Some("[LogisticsNetworks] missing network name".into());
            };
            match world.create_network(&name, caller_uuid) {
                Ok(id) => format!("[LogisticsNetworks] created network '{name}' (id={id})"),
                Err(e) => format!("[LogisticsNetworks] failed: {e}"),
            }
        }
        "info" => {
            let Some(name) = arg_str(cmd, "name") else {
                return Some("[LogisticsNetworks] missing network name".into());
            };
            world.format_network_info(&name)
        }
        "cullNetwork" => {
            let Some(name) = arg_str(cmd, "name") else {
                return Some("[LogisticsNetworks] missing network name".into());
            };
            match world.cull_network(&name) {
                Some(n) => format!("[LogisticsNetworks] culled network '{name}' ({n} nodes detached)"),
                None => format!("[LogisticsNetworks] unknown network: {name}"),
            }
        }
        "attach" => {
            let (Some(name), Some(x), Some(y), Some(z)) = (
                arg_str(cmd, "name"),
                arg_i32(cmd, "x"),
                arg_i32(cmd, "y"),
                arg_i32(cmd, "z"),
            ) else {
                return Some("[LogisticsNetworks] usage: attach <name:id> <x> <y> <z>".into());
            };
            let key = NodePos::new(dimension, [x, y, z]);
            match world.attach_node(&name, key, Side::Up, caller_uuid) {
                Ok(id) => format!("[LogisticsNetworks] attached node #{id} at ({x}, {y}, {z}) to '{name}'"),
                Err(e) => format!("[LogisticsNetworks] failed: {e}"),
            }
        }
        "channel" => {
            let (Some(x), Some(y), Some(z), Some(slot), Some(mode_s), Some(kind_s), Some(prio), Some(batch), Some(delay)) = (
                arg_i32(cmd, "x"),
                arg_i32(cmd, "y"),
                arg_i32(cmd, "z"),
                arg_i32(cmd, "slot"),
                arg_str(cmd, "mode"),
                arg_str(cmd, "kind"),
                arg_i32(cmd, "priority"),
                arg_i32(cmd, "batch"),
                arg_i32(cmd, "delay"),
            ) else {
                return Some("[LogisticsNetworks] invalid channel arguments".into());
            };
            let Some(mode) = ChannelMode::from_name(&mode_s) else {
                return Some(format!("[LogisticsNetworks] unknown mode: {mode_s}"));
            };
            let Some(kind) = ChannelType::from_name(&kind_s) else {
                return Some(format!("[LogisticsNetworks] unknown channel type: {kind_s}"));
            };
            if !(0..9).contains(&slot) {
                return Some("[LogisticsNetworks] channel slot must be 0..=8".into());
            }
            let key = NodePos::new(dimension, [x, y, z]);
            match world.configure_channel(&key, slot as usize, mode, kind, prio, batch, delay) {
                Ok(()) => format!(
                    "[LogisticsNetworks] node ({x}, {y}, {z}) ch[{slot}] = {} {} prio={prio} batch={batch} delay={delay}",
                    mode.as_str(),
                    kind.as_str()
                ),
                Err(e) => format!("[LogisticsNetworks] failed: {e}"),
            }
        }
        "upgrade" => {
            let (Some(x), Some(y), Some(z), Some(tier_s)) = (
                arg_i32(cmd, "x"),
                arg_i32(cmd, "y"),
                arg_i32(cmd, "z"),
                arg_str(cmd, "tier"),
            ) else {
                return Some("[LogisticsNetworks] invalid upgrade arguments".into());
            };
            let key = NodePos::new(dimension, [x, y, z]);
            match world.install_upgrade(&key, &tier_s) {
                Ok(tier) => format!(
                    "[LogisticsNetworks] installed '{tier_s}' on ({x}, {y}, {z}) -> tier={} (minTicks={})",
                    tier.as_str(),
                    tier.min_ticks()
                ),
                Err(e) => format!("[LogisticsNetworks] failed: {e}"),
            }
        }
        "bridge" => {
            let (Some(x), Some(y), Some(z), Some(left), Some(right)) = (
                arg_i32(cmd, "x"),
                arg_i32(cmd, "y"),
                arg_i32(cmd, "z"),
                arg_str(cmd, "left"),
                arg_str(cmd, "right"),
            ) else {
                return Some("[LogisticsNetworks] invalid bridge arguments".into());
            };
            let key = NodePos::new(dimension, [x, y, z]);
            match world.set_rack_bridge(key, &left, &right) {
                Ok(()) => format!("[LogisticsNetworks] rack ({x}, {y}, {z}) bridging '{left}' <-> '{right}'"),
                Err(e) => format!("[LogisticsNetworks] failed: {e}"),
            }
        }
        "wrenchMode" => {
            let Some(mode_s) = arg_str(cmd, "mode") else {
                return Some("[LogisticsNetworks] missing mode".into());
            };
            let Some(mode) = WrenchMode::from_name(&mode_s) else {
                return Some(format!("[LogisticsNetworks] unknown wrench mode: {mode_s}"));
            };
            world.set_wrench_mode(caller_uuid.unwrap_or(0), mode);
            format!("[LogisticsNetworks] wrench mode = {}", mode.as_str())
        }
        other => format!("[LogisticsNetworks] unknown subcommand: {other}"),
    };
    Some(msg)
}

/// LogisticsNetworks Horizon mod entrypoint.
pub struct Logisticsnetworks {
    state: Arc<ModState>,
}

impl Default for Logisticsnetworks {
    fn default() -> Self {
        Self {
            state: Arc::new(ModState::new()),
        }
    }
}

impl Logisticsnetworks {
    /// Execute one network scheduling pass for `tick` on `host`.
    pub fn tick_transfers(&self, host: &mut dyn ServerHost, tick: u64) {
        let signals = {
            let world = lock(&self.state.world);
            if world.nodes.is_empty() {
                return;
            }
            let mut map = BTreeMap::new();
            for (key, node) in &world.nodes {
                let needs_redstone = node
                    .channels
                    .iter()
                    .any(|c| c.enabled && c.redstone != rules::RedstoneMode::Ignored);
                if !needs_redstone {
                    continue;
                }
                if let Some(level) = host.level(&key.dimension) {
                    let sig = game::redstone_signal(host, level, key.pos);
                    if sig > 0 {
                        map.insert(key.clone(), sig);
                    }
                }
            }
            map
        };
        let jobs = {
            let world = lock(&self.state.world);
            world.plan_transfers(tick, &signals)
        };
        for job in jobs {
            let moved = game::execute_transfer_job(host, &job);
            let mut world = lock(&self.state.world);
            world.record_transfer_result(
                tick,
                job.network_id,
                &job.src_key,
                job.src_channel,
                job.kind,
                moved,
            );
        }
    }
}

/// Distinct `BlockPart` for `logisticsnetworks:computer` (horizontal two-cell block).
struct ComputerPart;

/// Distinct `BlockPart` for `logisticsnetworks:server_rack` (vertical two-cell block).
struct ServerRackPart;

fn is_replaceable_air(level: &dyn LevelHost, pos: [i32; 3]) -> bool {
    match level.block_state(pos) {
        None => true,
        Some(state) => matches!(
            level.state_block(state),
            Some("minecraft:air" | "minecraft:cave_air" | "minecraft:void_air")
        ),
    }
}

fn two_cell_state_for_placement(
    level: &dyn LevelHost,
    event: &mut StateForPlacementEvent<'_>,
    vertical: bool,
) -> Option<Option<BlockState>> {
    let facing = game::horizontal_facing_from_yaw(event.context.yaw);
    let pos = [event.context.pos.x, event.context.pos.y, event.context.pos.z];
    let partner = rules::two_cell_partner_pos(pos, facing, true, vertical);
    if !is_replaceable_air(level, partner) {
        return Some(None);
    }
    let st = level.state_with_property(event.state, "facing", facing.as_str())?;
    let st = level.state_with_property(st, "main", "true")?;
    Some(Some(st))
}

fn two_cell_on_place(
    level: &mut dyn LevelWriteHost,
    event: &mut OnPlaceEvent,
    vertical: bool,
) -> Flow {
    if event.moved {
        return Flow::Continue;
    }
    if level.state_property(event.state, "main") != Some("true") {
        return Flow::Continue;
    }
    let facing = level
        .state_property(event.state, "facing")
        .and_then(Side::from_name)
        .unwrap_or(Side::North);
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    let partner = rules::two_cell_partner_pos(pos, facing, true, vertical);
    if !is_replaceable_air(level, partner) {
        return Flow::Continue;
    }
    if let Some(ext_state) = level.state_with_property(event.state, "main", "false") {
        level.set_block(
            partner,
            ext_state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        );
    }
    Flow::Continue
}

#[mod_api::horizon_part]
impl BlockPart for ComputerPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        two_cell_state_for_placement(level, event, false)
    }

    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        two_cell_on_place(level, event, false)
    }
}

#[mod_api::horizon_part]
impl BlockPart for ServerRackPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        two_cell_state_for_placement(level, event, true)
    }

    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        two_cell_on_place(level, event, true)
    }
}

fn state_prop_value<'a>(state_str: &'a str, key: &str) -> Option<&'a str> {
    let props = state_str.split_once('[')?.1.strip_suffix(']')?;
    for pair in props.split(',') {
        let (k, v) = pair.split_once('=')?;
        if k == key {
            return Some(v);
        }
    }
    None
}

#[mod_api::horizon_mod]
impl Hooks for Logisticsnetworks {
    fn data_pack_files(&self, _host: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        let files = collect_optional_data_pack_files(
            self.state.optional.ae2.load(Ordering::Relaxed),
            self.state.optional.refinedstorage.load(Ordering::Relaxed),
            self.state.optional.ars_nouveau.load(Ordering::Relaxed),
            self.state.optional.mekanism.load(Ordering::Relaxed),
        );
        event.files.extend(files);
    }

    fn register(&self, r: &mut dyn Registrar, ctx: &RegistrationContext) {
        self.state
            .optional
            .ae2
            .store(ctx.mods().get("ae2").is_some(), Ordering::Relaxed);
        self.state
            .optional
            .refinedstorage
            .store(ctx.mods().get("refinedstorage").is_some(), Ordering::Relaxed);
        self.state
            .optional
            .ars_nouveau
            .store(ctx.mods().get("ars_nouveau").is_some(), Ordering::Relaxed);
        self.state
            .optional
            .mekanism
            .store(ctx.mods().get("mekanism").is_some(), Ordering::Relaxed);
        for &bid in rules::BLOCK_IDS {
            let key = r.block_key(bid);
            match bid {
                "logisticsnetworks:computer" => r.block_part(key, ComputerPart),
                "logisticsnetworks:server_rack" => r.block_part(key, ServerRackPart),
                _ => {}
            }
        }
        for &iid in rules::ITEM_IDS {
            let _ = r.item_key(iid);
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        let (dimension, caller) = match event.source {
            CommandSource::Player { player, .. } => {
                let d = player
                    .dimension(host)
                    .map(|id| id.to_string())
                    .unwrap_or_else(|| host.dimension().to_string());
                (d, Some(player.uuid()))
            }
            _ => (host.dimension().to_string(), None),
        };
        match dispatch_command(&self.state, &dimension, caller, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent) {
        if let ServerTickPhase::ServerTickEnd { world_running: true } = event.phase {
            let tick = {
                let mut t = lock(&self.state.tick);
                *t = t.saturating_add(1);
                *t
            };
            self.tick_transfers(host, tick);
        }
    }

    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        let HostSide::Server(host) = host else {
            return Flow::Continue;
        };
        let click = event.click;
        let dim = click.dimension.key().id().to_string();
        let key = NodePos::new(dim.clone(), click.pos);
        let sneaking = host
            .player(click.player)
            .and_then(|p| p.entity().is_shift_key_down(&*host))
            == Some(true);
        let held = click.stack.map(|s| game::item_id(&*host, s)).unwrap_or_default();
        let clicked_block = host
            .level(&dim)
            .map(|l| game::block_id(&*host, l.block(&*host, click.pos)))
            .unwrap_or_default();

        if held == "logisticsnetworks:logistics_node" {
            let side = game::face_to_side(click.hit.face);
            let msg = {
                let mut world = lock(&self.state.world);
                match world.attach_node("default", key, side, Some(click.player)) {
                    Ok(id) => format!(
                        "[LogisticsNetworks] mounted node #{id} on ({}, {}, {}) face={} (network='default')",
                        click.pos[0], click.pos[1], click.pos[2], side.as_str()
                    ),
                    Err(e) => format!("[LogisticsNetworks] {e}"),
                }
            };
            game::tell(host, click.player, msg);
            return Flow::Cancel;
        }

        if held == "logisticsnetworks:wrench" {
            let msg = {
                let mut world = lock(&self.state.world);
                if sneaking {
                    let mode = world.cycle_wrench_mode(click.player);
                    format!("[LogisticsNetworks] wrench mode -> {}", mode.as_str())
                } else {
                    match world.wrench_mode(click.player) {
                        WrenchMode::Wrench => {
                            if world.remove_node(&key).is_some() {
                                format!(
                                    "[LogisticsNetworks] removed node at ({}, {}, {})",
                                    click.pos[0], click.pos[1], click.pos[2]
                                )
                            } else {
                                world.format_status()
                            }
                        }
                        WrenchMode::CopyPaste => {
                            if world.clipboards.contains_key(&click.player) {
                                match world.paste_node_config(click.player, &key) {
                                    Ok(()) => format!(
                                        "[LogisticsNetworks] pasted node config onto ({}, {}, {})",
                                        click.pos[0], click.pos[1], click.pos[2]
                                    ),
                                    Err(e) => format!("[LogisticsNetworks] {e}"),
                                }
                            } else {
                                match world.copy_node_config(click.player, &key) {
                                    Ok(()) => format!(
                                        "[LogisticsNetworks] copied node config from ({}, {}, {})",
                                        click.pos[0], click.pos[1], click.pos[2]
                                    ),
                                    Err(e) => format!("[LogisticsNetworks] {e}"),
                                }
                            }
                        }
                        WrenchMode::MassPlacement => {
                            "[LogisticsNetworks] mass placement mode (use /ln attach for batch placement)".into()
                        }
                    }
                }
            };
            game::tell(host, click.player, msg);
            return Flow::Cancel;
        }

        if rules::UPGRADE_IDS.contains(&held.as_str()) {
            let msg = {
                let mut world = lock(&self.state.world);
                match world.install_upgrade(&key, &held) {
                    Ok(tier) => format!(
                        "[LogisticsNetworks] installed {} -> tier={} (minTicks={})",
                        rules::short_id(&held),
                        tier.as_str(),
                        tier.min_ticks()
                    ),
                    Err(e) => format!("[LogisticsNetworks] {e}"),
                }
            };
            game::tell(host, click.player, msg);
            return Flow::Cancel;
        }

        if rules::FILTER_IDS.contains(&held.as_str()) {
            game::tell(
                host,
                click.player,
                format!(
                    "[LogisticsNetworks] {} (capacity={} slots; filter rules configured via mod API)",
                    rules::short_id(&held),
                    rules::BASE_FILTER_SLOT_COUNT
                ),
            );
            return Flow::Cancel;
        }

        if clicked_block == "logisticsnetworks:computer" {
            let msg = {
                let world = lock(&self.state.world);
                format!("{} | {}", world.format_status(), world.format_network_list())
            };
            game::tell(host, click.player, msg);
            return Flow::Cancel;
        }

        if clicked_block == "logisticsnetworks:server_rack" {
            let rack_key = host
                .level(&dim)
                .and_then(|l| l.block_state(&*host, click.pos))
                .and_then(|st| host.block_state_string(st))
                .and_then(|s| {
                    if state_prop_value(&s, "main") == Some("false") {
                        let facing = state_prop_value(&s, "facing")
                            .and_then(Side::from_name)
                            .unwrap_or(Side::North);
                        let main_pos = rules::two_cell_partner_pos(click.pos, facing, false, true);
                        Some(NodePos::new(dim.clone(), main_pos))
                    } else {
                        None
                    }
                })
                .unwrap_or(key);
            let msg = {
                let world = lock(&self.state.world);
                if let Some(rack) = world.racks.get(&rack_key) {
                    format!(
                        "[LogisticsNetworks] rack bridges={} left={:?} right={:?}",
                        rack.bridges(),
                        rack.left_network,
                        rack.right_network
                    )
                } else {
                    "[LogisticsNetworks] unlinked server rack (use /logisticsnetworks bridge <x> <y> <z> <left> <right>)".into()
                }
            };
            game::tell(host, click.player, msg);
            return Flow::Cancel;
        }

        Flow::Continue
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::prelude::ItemsHost;
    use mod_api::testing::{self, FakeContainer, FakeHost};

    #[test]
    fn registers_cleanly_and_declares_commands_on_fake_host() {
        let entries = vec![ModEntry::new(
            "logisticsnetworks",
            Box::new(Logisticsnetworks::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut cmds = Vec::new();
            let mut event = RegisterCommandsEvent { commands: &mut cmds };
            let m = Logisticsnetworks::default();
            m.register_commands(&mut host, &mut event);
            assert!(cmds.len() >= 18);
            assert!(cmds.iter().any(|c| c.usage == "logisticsnetworks status"));
            assert!(cmds.iter().any(|c| c.usage == "ln status"));
        });
    }

    #[test]
    fn command_lifecycle_create_attach_configure_upgrade_cull() {
        let state = ModState::new();
        let dim = "minecraft:overworld";

        let run = |lits: Vec<&str>, args: Vec<CommandArgument>| {
            let cmd = CommandInvocation::new(
                lits.into_iter().map(str::to_owned).collect(),
                args,
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            dispatch_command(&state, dim, Some(42), &cmd).expect("handled")
        };

        let r = run(
            vec!["logisticsnetworks", "create"],
            vec![CommandArgument::new(
                "name".into(),
                CommandArgumentValue::Id(Identifier::from_parts("logisticsnetworks", "base").unwrap()),
            )],
        );
        assert!(r.contains("created network"), "got {r}");

        let r = run(
            vec!["logisticsnetworks", "attach"],
            vec![
                CommandArgument::new("name".into(), CommandArgumentValue::Id(Identifier::from_parts("logisticsnetworks", "base").unwrap())),
                CommandArgument::new("x".into(), CommandArgumentValue::Integer(1)),
                CommandArgument::new("y".into(), CommandArgumentValue::Integer(64)),
                CommandArgument::new("z".into(), CommandArgumentValue::Integer(1)),
            ],
        );
        assert!(r.contains("attached node"), "got {r}");

        let r = run(
            vec!["logisticsnetworks", "channel"],
            vec![
                CommandArgument::new("x".into(), CommandArgumentValue::Integer(1)),
                CommandArgument::new("y".into(), CommandArgumentValue::Integer(64)),
                CommandArgument::new("z".into(), CommandArgumentValue::Integer(1)),
                CommandArgument::new("slot".into(), CommandArgumentValue::Integer(0)),
                CommandArgument::new("mode".into(), CommandArgumentValue::String("export".into())),
                CommandArgument::new("kind".into(), CommandArgumentValue::String("item".into())),
                CommandArgument::new("priority".into(), CommandArgumentValue::Integer(5)),
                CommandArgument::new("batch".into(), CommandArgumentValue::Integer(16)),
                CommandArgument::new("delay".into(), CommandArgumentValue::Integer(10)),
            ],
        );
        assert!(r.contains("export item"), "got {r}");

        let r = run(
            vec!["logisticsnetworks", "upgrade"],
            vec![
                CommandArgument::new("x".into(), CommandArgumentValue::Integer(1)),
                CommandArgument::new("y".into(), CommandArgumentValue::Integer(64)),
                CommandArgument::new("z".into(), CommandArgumentValue::Integer(1)),
                CommandArgument::new("tier".into(), CommandArgumentValue::String("diamond_upgrade".into())),
            ],
        );
        assert!(r.contains("tier=diamond"), "got {r}");

        let r = run(vec!["ln", "admin"], vec![]);
        assert!(r.contains("enabled"), "got {r}");

        let r = run(
            vec!["ln", "cullNetwork"],
            vec![CommandArgument::new("name".into(), CommandArgumentValue::Id(Identifier::from_parts("logisticsnetworks", "base").unwrap()))],
        );
        assert!(r.contains("culled network"), "got {r}");
    }

    fn make_item_host(items: &[&str]) -> FakeHost {
        let mut host = FakeHost::new();
        let ids: Vec<_> = items
            .iter()
            .map(|id| Identifier::parse(id).unwrap())
            .collect();
        host.registries.resolve_items(ids).unwrap();
        for id in items {
            host.registries
                .item_component(id, "minecraft:max_stack_size", Tag::Int(64));
        }
        host
    }

    #[test]
    fn tick_transfers_moves_real_items_between_chests() {
        let entries = vec![ModEntry::new(
            "logisticsnetworks",
            Box::new(Logisticsnetworks::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = make_item_host(&["minecraft:stone", "minecraft:dirt"]);
            let stone_id = Identifier::from_parts("minecraft", "stone").unwrap();
            let dirt_id = Identifier::from_parts("minecraft", "dirt").unwrap();
            let stone = host.item_key(&stone_id).unwrap();
            let dirt = host.item_key(&dirt_id).unwrap();

            let src_pos = [0, 64, 0];
            let dst_pos = [4, 64, 0];
            let mut src_box = FakeContainer::new(0);
            src_box.slots = vec![
                Some(ItemStack::new(dirt, 10).unwrap()),
                Some(ItemStack::new(stone, 12).unwrap()),
            ];
            src_box.limit = 64;
            host.level.block_entity(src_pos).items = Some(src_box);
            host.level.block_entity(dst_pos).with_items(3);

            let mod_inst = Logisticsnetworks::default();
            {
                let mut w = lock(&mod_inst.state.world);
                let dim = "minecraft:overworld".to_string();
                let s = NodePos::new(dim.clone(), src_pos);
                let d = NodePos::new(dim.clone(), dst_pos);
                w.create_network("alpha", None).unwrap();
                w.create_network("beta", None).unwrap();
                w.attach_node("alpha", s.clone(), Side::Up, None).unwrap();
                w.attach_node("beta", d.clone(), Side::Up, None).unwrap();
                w.set_rack_bridge(NodePos::new(dim, [2, 64, 0]), "alpha", "beta")
                    .unwrap();
                w.configure_channel(&s, 0, ChannelMode::Export, ChannelType::Item, 0, 8, 1)
                    .unwrap();
                // Only allow minecraft:stone through the export filter!
                w.nodes.get_mut(&s).unwrap().channels[0].filters.push(
                    rules::FilterRule::ItemList {
                        blacklist: false,
                        items: vec!["minecraft:stone".into()],
                    },
                );
                w.configure_channel(&d, 0, ChannelMode::Import, ChannelType::Item, 0, 8, 1)
                    .unwrap();
                w.install_upgrade(&s, "diamond_upgrade").unwrap();
            }

            mod_inst.tick_transfers(&mut host, 25);

            let (src_dirt, src_stone) = {
                let s = &host.level.block_entity(src_pos).items.as_ref().unwrap().slots;
                (
                    s[0].as_ref().map(|st| st.count()).unwrap_or(0),
                    s[1].as_ref().map(|st| st.count()).unwrap_or(0),
                )
            };
            let dst_stone = host.level.block_entity(dst_pos).items.as_ref().unwrap().slots[0]
                .as_ref()
                .map(|st| st.count())
                .unwrap_or(0);
            assert_eq!(src_dirt, 10, "dirt must stay filtered out");
            assert_eq!(src_stone, 4, "4 stone left in src");
            assert_eq!(dst_stone, 8, "8 stone moved to dst across bridged rack");

            let status = lock(&mod_inst.state.world).format_status();
            assert!(status.contains("items=8"), "unexpected status: {status}");
        });
    }

    #[test]
    fn optional_data_gates_all_four_cross_mod_recipes() {
        assert!(collect_optional_data_pack_files(false, false, false, false).is_empty());
        assert_eq!(collect_optional_data_pack_files(true, false, false, false).len(), 1);
        assert_eq!(collect_optional_data_pack_files(false, true, false, false).len(), 1);
        assert_eq!(collect_optional_data_pack_files(false, false, true, false).len(), 1);
        assert_eq!(collect_optional_data_pack_files(false, false, false, true).len(), 1);
        let all = collect_optional_data_pack_files(true, true, true, true);
        assert_eq!(all.len(), 4);
        for (key, body) in &all {
            assert!(key.starts_with("recipe/logisticsnetworks:"));
            let text = std::str::from_utf8(body).expect("utf-8 recipe json");
            assert!(text.contains("\"minecraft:crafting_shaped\""));
        }
    }

    #[test]
    fn ln_aliases_and_error_paths_work() {
        let state = ModState::new();
        let dim = "minecraft:overworld";
        let run = |lits: Vec<&str>, args: Vec<CommandArgument>| {
            let cmd = CommandInvocation::new(
                lits.into_iter().map(str::to_owned).collect(),
                args,
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            dispatch_command(&state, dim, Some(99), &cmd).expect("handled")
        };

        assert!(run(vec!["ln", "status"], vec![]).contains("networks=0"));
        assert!(
            run(
                vec!["ln", "create"],
                vec![CommandArgument::new(
                    "name".into(),
                    CommandArgumentValue::Id(
                        Identifier::from_parts("logisticsnetworks", "alpha").unwrap()
                    ),
                )],
            )
            .contains("created network")
        );
        assert!(
            run(
                vec!["ln", "attach"],
                vec![
                    CommandArgument::new(
                        "name".into(),
                        CommandArgumentValue::Id(
                            Identifier::from_parts("logisticsnetworks", "alpha").unwrap()
                        ),
                    ),
                    CommandArgument::new("x".into(), CommandArgumentValue::Integer(0)),
                    CommandArgument::new("y".into(), CommandArgumentValue::Integer(100)),
                    CommandArgument::new("z".into(), CommandArgumentValue::Integer(0)),
                ],
            )
            .contains("attached node")
        );
        assert!(
            run(
                vec!["ln", "channel"],
                vec![
                    CommandArgument::new("x".into(), CommandArgumentValue::Integer(0)),
                    CommandArgument::new("y".into(), CommandArgumentValue::Integer(100)),
                    CommandArgument::new("z".into(), CommandArgumentValue::Integer(0)),
                    CommandArgument::new("slot".into(), CommandArgumentValue::Integer(9)),
                    CommandArgument::new("mode".into(), CommandArgumentValue::String("export".into())),
                    CommandArgument::new("kind".into(), CommandArgumentValue::String("item".into())),
                    CommandArgument::new("priority".into(), CommandArgumentValue::Integer(0)),
                    CommandArgument::new("batch".into(), CommandArgumentValue::Integer(8)),
                    CommandArgument::new("delay".into(), CommandArgumentValue::Integer(20)),
                ],
            )
            .contains("0..=8")
        );
        assert!(
            run(
                vec!["ln", "wrenchMode"],
                vec![CommandArgument::new(
                    "mode".into(),
                    CommandArgumentValue::String("copy_paste".into()),
                )],
            )
            .contains("wrench mode = copy_paste")
        );
        assert!(
            run(
                vec!["ln", "wrenchMode"],
                vec![CommandArgument::new(
                    "mode".into(),
                    CommandArgumentValue::String("bogus".into()),
                )],
            )
            .contains("unknown wrench mode")
        );
        assert!(
            run(
                vec!["ln", "bridge"],
                vec![
                    CommandArgument::new("x".into(), CommandArgumentValue::Integer(4)),
                    CommandArgument::new("y".into(), CommandArgumentValue::Integer(100)),
                    CommandArgument::new("z".into(), CommandArgumentValue::Integer(0)),
                    CommandArgument::new("left".into(), CommandArgumentValue::String("alpha".into())),
                    CommandArgument::new("right".into(), CommandArgumentValue::String("missing".into())),
                ],
            )
            .contains("failed:")
        );

        assert_eq!(game::horizontal_facing_from_yaw(0.0), Side::South);
        assert_eq!(game::horizontal_facing_from_yaw(90.0), Side::West);
        assert_eq!(game::horizontal_facing_from_yaw(180.0), Side::North);
        assert_eq!(game::horizontal_facing_from_yaw(270.0), Side::East);
        assert_eq!(
            state_prop_value("logisticsnetworks:server_rack[facing=north,main=false]", "main"),
            Some("false")
        );
        assert_eq!(
            state_prop_value("logisticsnetworks:server_rack[facing=north,main=false]", "facing"),
            Some("north")
        );
    }

    #[test]
    fn tick_transfers_moves_real_energy_between_blocks() {
        let entries = vec![ModEntry::new(
            "logisticsnetworks",
            Box::new(Logisticsnetworks::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let src_pos = [0, 100, 0];
            let dst_pos = [2, 100, 0];
            host.level.block_entity(src_pos).energy = Some(testing::FakeBattery::new(5_000, 10_000));
            host.level.block_entity(dst_pos).energy = Some(testing::FakeBattery::new(0, 10_000));

            let mod_inst = Logisticsnetworks::default();
            {
                let mut w = lock(&mod_inst.state.world);
                let dim = "minecraft:overworld".to_string();
                let s = NodePos::new(dim.clone(), src_pos);
                let d = NodePos::new(dim, dst_pos);
                w.create_network("power", None).unwrap();
                w.attach_node("power", s.clone(), Side::Up, None).unwrap();
                w.attach_node("power", d.clone(), Side::Up, None).unwrap();
                w.configure_channel(&s, 0, ChannelMode::Export, ChannelType::Energy, 0, 2_000, 1)
                    .unwrap();
                w.configure_channel(&d, 0, ChannelMode::Import, ChannelType::Energy, 0, 2_000, 1)
                    .unwrap();
            }

            mod_inst.tick_transfers(&mut host, 25);

            assert_eq!(host.level.block_entity(src_pos).energy.as_ref().unwrap().amount, 3_000);
            assert_eq!(host.level.block_entity(dst_pos).energy.as_ref().unwrap().amount, 2_000);
            let status = lock(&mod_inst.state.world).format_status();
            assert!(status.contains("energy=2000FE"), "unexpected status: {status}");
        });
    }
}
