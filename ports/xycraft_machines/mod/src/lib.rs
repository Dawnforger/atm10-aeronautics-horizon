//! Horizon port of XyCraft Machines (`xycraft_machines`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, unit-tested in `tests/logic`).
//! Horizon `Hooks`, `BlockPart`, commands, and world state live here.

mod game;
pub mod rules;

use game::lock;
use mod_api::*;
use rules::{
    BlockUsage, CellState, ExtractorState, IoMode, NodeRole, Pos3, TankBounds, TankState,
    VoidStats, XynergyNetwork, XynergyNode, config,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

/// Light-emitting XyCraft Machines blocks using a `BlockPart`.
const LIGHT_BLOCKS: &[&str] = &[
    "xycraft_machines:flare",
    "xycraft_machines:illumination_field",
    "xycraft_machines:light_field",
    "xycraft_machines:power_core",
    "xycraft_machines:coagulated_lava",
    "xycraft_machines:ignition_plate",
];

/// Commands owned by `xycraft_machines`.
const COMMANDS: &[&str] = &[
    "xycraft_machines status",
    "xycraft_machines inspect <pos:block_pos>",
    "xycraft_machines tank form <pos:block_pos> <sx:integer> <sy:integer> <sz:integer>",
    "xycraft_machines tank build <pos:block_pos> <size:integer>",
    "xycraft_machines cell <amount:integer>",
    "xycraft_machines extractor list",
    "xycraft_machines lightfield <pos:block_pos>",
];

/// World-scoped position key: `(dimension_id, [x, y, z])`.
type DimPos = (String, Pos3);

/// Runtime state of all tracked XyCraft Machines blocks and volumes.
#[derive(Default)]
pub struct MachinesState {
    pub light_fields: BTreeSet<DimPos>,
    pub hover_pylons: BTreeSet<DimPos>,
    pub balloon_stakes: BTreeSet<DimPos>,
    pub collectors: BTreeSet<DimPos>,
    pub hydro_pumps: BTreeMap<DimPos, u64>,
    pub planters: BTreeSet<DimPos>,
    pub ignition_plates: BTreeMap<DimPos, bool>,
    pub item_io_modes: BTreeMap<DimPos, IoMode>,
    pub extractors: BTreeMap<DimPos, ExtractorState>,
    pub tanks: BTreeMap<DimPos, TankState>,
    pub void_containers: BTreeMap<DimPos, VoidStats>,
    pub xynergy: BTreeMap<String, XynergyNetwork>,
    pub collector_buffered_items: u64,
    /// Players currently granted survival flight by a Hover Pylon or Balloon Stake.
    pub granted_flight: BTreeSet<u128>,
    /// Shared fallback cell counter for Flare Rod / Gauntlet when no cell component exists yet.
    pub session_cell: Option<CellState>,
    pub tick_counter: u64,
}

impl MachinesState {
    fn cell_mut(&mut self) -> &mut CellState {
        self.session_cell.get_or_insert_with(CellState::durable_full)
    }

    pub fn track_block_change(
        &mut self,
        dim: &str,
        pos: Pos3,
        old_id: Option<&str>,
        new_id: Option<&str>,
    ) {
        if let Some(old) = old_id
            && old != new_id.unwrap_or("")
        {
            self.remove_block(dim, pos, old);
        }
        if let Some(new) = new_id {
            self.add_block(dim, pos, new);
        }
    }

    fn add_block(&mut self, dim: &str, pos: Pos3, id: &str) {
        let key = (dim.to_string(), pos);
        match id {
            "xycraft_machines:light_field" => {
                self.light_fields.insert(key);
            }
            "xycraft_machines:hover_pylon" => {
                self.hover_pylons.insert(key);
                self.xynergy.entry(dim.to_string()).or_default().add_node(XynergyNode {
                    pos,
                    role: NodeRole::Consumer,
                    stored: 0,
                    capacity: 0,
                    rate: 4,
                    powered: false,
                });
            }
            "xycraft_machines:stake" => {
                self.balloon_stakes.insert(key);
            }
            "xycraft_machines:collector" => {
                self.collectors.insert(key);
            }
            "xycraft_machines:hydro_pump" => {
                self.hydro_pumps.entry(key).or_insert(0);
            }
            "xycraft_machines:planter" => {
                self.planters.insert(key);
            }
            "xycraft_machines:ignition_plate" => {
                self.ignition_plates.entry(key).or_insert(false);
            }
            "xycraft_machines:item_io" => {
                self.item_io_modes.entry(key).or_insert(IoMode::Fill);
            }
            "xycraft_machines:extractor" => {
                self.extractors.entry(key).or_default();
            }
            "xycraft_machines:void_container" => {
                self.void_containers.entry(key).or_default();
            }
            "xycraft_machines:power_core" => {
                self.xynergy.entry(dim.to_string()).or_default().add_node(XynergyNode {
                    pos,
                    role: NodeRole::Producer,
                    stored: 0,
                    capacity: 1000,
                    rate: 20,
                    powered: true,
                });
            }
            "xycraft_machines:buffer" | "xycraft_machines:charger" => {
                self.xynergy.entry(dim.to_string()).or_default().add_node(XynergyNode {
                    pos,
                    role: NodeRole::Buffer,
                    stored: 0,
                    capacity: config::DURABLE_CELL_CAPACITY,
                    rate: 0,
                    powered: false,
                });
            }
            _ => {}
        }
    }

    fn remove_block(&mut self, dim: &str, pos: Pos3, id: &str) {
        let key = (dim.to_string(), pos);
        match id {
            "xycraft_machines:light_field" => {
                self.light_fields.remove(&key);
            }
            "xycraft_machines:hover_pylon" => {
                self.hover_pylons.remove(&key);
                if let Some(net) = self.xynergy.get_mut(dim) {
                    net.remove_node(pos);
                }
            }
            "xycraft_machines:stake" => {
                self.balloon_stakes.remove(&key);
            }
            "xycraft_machines:collector" => {
                self.collectors.remove(&key);
            }
            "xycraft_machines:hydro_pump" => {
                self.hydro_pumps.remove(&key);
            }
            "xycraft_machines:planter" => {
                self.planters.remove(&key);
            }
            "xycraft_machines:ignition_plate" => {
                self.ignition_plates.remove(&key);
            }
            "xycraft_machines:item_io" => {
                self.item_io_modes.remove(&key);
            }
            "xycraft_machines:extractor" => {
                self.extractors.remove(&key);
            }
            "xycraft_machines:void_container" => {
                self.void_containers.remove(&key);
            }
            "xycraft_machines:power_core"
            | "xycraft_machines:buffer"
            | "xycraft_machines:charger" => {
                if let Some(net) = self.xynergy.get_mut(dim) {
                    net.remove_node(pos);
                }
            }
            _ => {}
        }
        // Invalidate any multiblock tank whose outer shell contains the removed block.
        self.tanks
            .retain(|(tdim, _), tank| tdim != dim || !tank.bounds.is_shell(pos));
    }

    pub fn is_in_light_field(&self, dim: &str, pos: [f64; 3]) -> bool {
        self.light_fields.iter().any(|(d, fp)| {
            d == dim && rules::light_field_covers(*fp, pos, config::LIGHT_FIELD_RANGE)
        })
    }

    pub fn is_in_any_light_field(&self, pos: [f64; 3]) -> bool {
        self.light_fields
            .iter()
            .any(|(_, fp)| rules::light_field_covers(*fp, pos, config::LIGHT_FIELD_RANGE))
    }

    pub fn is_in_flight_zone(&self, dim: &str, pos: [f64; 3]) -> bool {
        self.hover_pylons.iter().any(|(d, pp)| {
            d == dim && rules::hover_pylon_covers(*pp, pos, config::HOVER_PYLON_RANGE)
        }) || self.balloon_stakes.iter().any(|(d, sp)| {
            d == dim && rules::balloon_stake_covers(*sp, pos, config::BALLOON_STAKE_RANGE)
        })
    }

    pub fn nearest_collector(&self, dim: &str, drop_pos: [f64; 3]) -> Option<Pos3> {
        self.collectors
            .iter()
            .find(|(d, cp)| d == dim && rules::collector_covers(*cp, drop_pos, config::COLLECTOR_RANGE))
            .map(|(_, cp)| *cp)
    }

    pub fn status_line(&self) -> String {
        format!(
            "[xycraft_machines] light_fields={} hover_pylons={} stakes={} collectors={} extractors={} hydro_pumps={} planters={} tanks={} voids={} collected={}",
            self.light_fields.len(),
            self.hover_pylons.len(),
            self.balloon_stakes.len(),
            self.collectors.len(),
            self.extractors.len(),
            self.hydro_pumps.len(),
            self.planters.len(),
            self.tanks.len(),
            self.void_containers.len(),
            self.collector_buffered_items,
        )
    }
}

/// Shared mod state handle.
#[derive(Default)]
pub struct XycraftMachines {
    pub state: Arc<Mutex<MachinesState>>,
}

/// BlockPart supplying light emission for XyCraft Machines light-emitting blocks.
struct LightBlockPart(Arc<Mutex<MachinesState>>);

#[mod_api::horizon_part]
impl BlockPart for LightBlockPart {
    fn light_emission(&self, host: &dyn Host, event: &mut LightEmissionEvent) -> Option<u8> {
        let block_id = game::state_block_id(host, event.state)?;
        let active = if block_id == "xycraft_machines:ignition_plate" {
            let st = lock(&self.0);
            let pos = [event.pos.x, event.pos.y, event.pos.z];
            st.ignition_plates
                .get(&(event.dimension.key().to_string(), pos))
                .copied()
                .unwrap_or(false)
        } else {
            true
        };
        rules::block_light_emission(&block_id, active)
    }
}

fn find_block_pos(args: &[CommandArgument], name: &str) -> Option<Pos3> {
    args.iter().find(|a| a.name == name).and_then(|a| match a.value {
        CommandArgumentValue::BlockPos(p) => Some(p),
        _ => None,
    })
}

fn find_int(args: &[CommandArgument], name: &str) -> Option<i32> {
    args.iter().find(|a| a.name == name).and_then(|a| match a.value {
        CommandArgumentValue::Integer(v) => Some(v),
        _ => None,
    })
}

impl XycraftMachines {
    fn handle_command(
        &self,
        host: &mut dyn ServerHost,
        cmd: &CommandInvocation,
    ) -> Option<String> {
        if cmd.literals.first().map(String::as_str) != Some("xycraft_machines") {
            return None;
        }
        let dim = match cmd.dimension {
            DimensionKey::OVERWORLD => "minecraft:overworld".to_string(),
            DimensionKey::NETHER => "minecraft:the_nether".to_string(),
            DimensionKey::END => "minecraft:the_end".to_string(),
            other => other
                .id(host)
                .unwrap_or_else(|| "minecraft:overworld".into()),
        };
        match cmd.literals.get(1).map(String::as_str) {
            Some("status") => Some(lock(&self.state).status_line()),
            Some("lightfield") => {
                let pos = find_block_pos(&cmd.arguments, "pos")?;
                let mut st = lock(&self.state);
                st.light_fields.insert((dim.clone(), pos));
                Some(format!(
                    "[xycraft_machines] Light Field active at ({}, {}, {}) radius={}",
                    pos[0],
                    pos[1],
                    pos[2],
                    config::LIGHT_FIELD_RANGE
                ))
            }
            Some("inspect") => {
                let pos = find_block_pos(&cmd.arguments, "pos")?;
                let st = lock(&self.state);
                let key = (dim.clone(), pos);
                if let Some(tank) = st.tanks.get(&key) {
                    return Some(format!(
                        "[xycraft_machines] Tank {:?}: {}/{} mB ({})",
                        tank.bounds.size(),
                        tank.amount_mb,
                        tank.capacity_mb,
                        tank.fluid_id.as_deref().unwrap_or("empty")
                    ));
                }
                if let Some(ext) = st.extractors.get(&key) {
                    return Some(format!(
                        "[xycraft_machines] Extractor progress={}t cycles={} buffer={} mB last={}",
                        ext.progress_ticks,
                        ext.total_cycles,
                        ext.fluid_buffer_mb,
                        ext.last_output.unwrap_or("none")
                    ));
                }
                if let Some(mode) = st.item_io_modes.get(&key) {
                    return Some(format!("[xycraft_machines] ItemIO mode={}", mode.as_str()));
                }
                if let Some(pump) = st.hydro_pumps.get(&key) {
                    return Some(format!("[xycraft_machines] HydroPump pumped={} mB", pump));
                }
                if let Some(v) = st.void_containers.get(&key) {
                    return Some(format!(
                        "[xycraft_machines] VoidContainer items={} fluid={} mB energy={}",
                        v.items_voided, v.fluid_voided_mb, v.energy_voided
                    ));
                }
                if st.light_fields.contains(&key) {
                    return Some(format!(
                        "[xycraft_machines] LightField range={}",
                        config::LIGHT_FIELD_RANGE
                    ));
                }
                if st.hover_pylons.contains(&key) {
                    return Some(format!(
                        "[xycraft_machines] HoverPylon range={}",
                        config::HOVER_PYLON_RANGE
                    ));
                }
                if st.balloon_stakes.contains(&key) {
                    return Some(format!(
                        "[xycraft_machines] BalloonStake cube_range={}",
                        config::BALLOON_STAKE_RANGE
                    ));
                }
                Some(format!(
                    "[xycraft_machines] No tracked machine at ({}, {}, {})",
                    pos[0], pos[1], pos[2]
                ))
            }
            Some("tank") => match cmd.literals.get(2).map(String::as_str) {
                Some("form") => {
                    let pos = find_block_pos(&cmd.arguments, "pos")?;
                    let sx = find_int(&cmd.arguments, "sx")?;
                    let sy = find_int(&cmd.arguments, "sy")?;
                    let sz = find_int(&cmd.arguments, "sz")?;
                    let bounds = TankBounds::from_origin_size(pos, [sx, sy, sz]);
                    match TankState::new(bounds, pos) {
                        Ok(tank) => {
                            let cap = tank.capacity_mb;
                            lock(&self.state).tanks.insert((dim, pos), tank);
                            Some(format!(
                                "[xycraft_machines] Tank formed ({}x{}x{}), capacity={} mB",
                                sx, sy, sz, cap
                            ))
                        }
                        Err(err) => Some(format!("[xycraft_machines] Tank invalid: {err}")),
                    }
                }
                Some("build") => {
                    let pos = find_block_pos(&cmd.arguments, "pos")?;
                    let size = find_int(&cmd.arguments, "size")?;
                    let bounds = TankBounds::from_origin_size(pos, [size, size, size]);
                    if let Err(err) = bounds.validate(config::TANK_BUILD_MAX_SIZE) {
                        return Some(format!("[xycraft_machines] {err}"));
                    }
                    let shell = match bounds.shell_positions() {
                        Ok(s) => s,
                        Err(err) => return Some(format!("[xycraft_machines] {err}")),
                    };
                    let Some(level) = host.level(&dim) else {
                        return Some("[xycraft_machines] Level not loaded".into());
                    };
                    let mut placed = 0usize;
                    for (p, usage) in shell {
                        let block = match usage {
                            BlockUsage::Edge => "xycraft_machines:machine_base",
                            BlockUsage::Wall => {
                                if p == [pos[0] + size / 2, pos[1] + 1, pos[2]] {
                                    "xycraft_machines:valve"
                                } else {
                                    "minecraft:glass"
                                }
                            }
                            BlockUsage::Inner => "minecraft:air",
                        };
                        if game::set_block(host, level, p, block) {
                            placed += 1;
                        }
                    }
                    let cap = bounds.capacity_mb(config::TANK_STORAGE_PER_BLOCK);
                    Some(format!(
                        "[xycraft_machines] Built {}x{}x{} tank ({} blocks), capacity={} mB",
                        size, size, size, placed, cap
                    ))
                }
                _ => None,
            },
            Some("cell") => {
                let amount = find_int(&cmd.arguments, "amount")?;
                let mut st = lock(&self.state);
                let cell = st.cell_mut();
                if amount < 0 {
                    let ok = cell.consume((-amount) as u64);
                    Some(format!(
                        "[xycraft_machines] Cell consume {}: ok={} stored={}/{}",
                        -amount, ok, cell.stored, cell.capacity
                    ))
                } else {
                    let added = cell.charge(amount as u64);
                    Some(format!(
                        "[xycraft_machines] Cell charge {}: added={} stored={}/{}",
                        amount, added, cell.stored, cell.capacity
                    ))
                }
            }
            Some("extractor") if cmd.literals.get(2).map(String::as_str) == Some("list") => {
                let mut sample = String::new();
                for r in rules::EXTRACTOR_RECIPES.iter().take(6) {
                    if !sample.is_empty() {
                        sample.push_str(", ");
                    }
                    sample.push_str(&format!("{}({}t)", r.output_id, r.ticks));
                }
                Some(format!(
                    "[xycraft_machines] {} extractor recipes: {}...",
                    rules::EXTRACTOR_RECIPES.len(),
                    sample
                ))
            }
            _ => None,
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for XycraftMachines {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        for block_id in LIGHT_BLOCKS {
            let key = r.block_key(block_id);
            r.block_part(key, LightBlockPart(self.state.clone()));
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(*usage));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        match self.handle_command(host, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }

    fn block_changed(&self, level: &dyn LevelHost, event: &mut BlockChangedEvent) {
        let old_id = level.state_block(event.old);
        let new_id = level.state_block(event.new);
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        lock(&self.state).track_block_change(&event.dimension.key().to_string(), pos, old_id, new_id);
    }

    fn finalize_spawn(&self, _host: &dyn Host, event: &mut FinalizeSpawnEvent<'_>) -> Flow {
        if rules::is_blocked_by_light_field(event.kind)
            && lock(&self.state).is_in_light_field(event.dimension, event.pos)
        {
            event.spawn_cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn ender_entity_teleport(
        &self,
        _context: &dyn LoopContext,
        event: &mut EnderEntityTeleportEvent<'_>,
    ) -> Flow {
        // NOTE: LoopContext does not expose dimension id in Horizon 0342a42,
        // so we check tracked light fields conservatively across active worlds.
        if config::LIGHT_FIELD_PREVENTS_ENDER_WARP
            && lock(&self.state).is_in_any_light_field(*event.target)
        {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn block_drops(&self, _level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        // Collector intercepts drops inside radius 3 before they become world entities
        let drop_pos = [
            f64::from(event.pos.x) + 0.5,
            f64::from(event.pos.y) + 0.5,
            f64::from(event.pos.z) + 0.5,
        ];
        let mut st = lock(&self.state);
        if st
            .nearest_collector(&event.dimension.key().to_string(), drop_pos)
            .is_some()
            && !event.drops.is_empty()
        {
            let count: u64 = event.drops.iter().map(|d| u64::from(d.stack.count())).sum();
            st.collector_buffered_items += count;
            event.drops.clear();
        }
        Flow::Continue
    }

    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        let HostSide::Server(server) = host else {
            return Flow::Continue;
        };
        let dim = event.click.dimension.key().to_string();
        let Some(level) = server.level(&dim) else {
            return Flow::Continue;
        };
        let Some(state) = level.block_state(server, event.click.pos) else {
            return Flow::Continue;
        };
        let block_id = game::state_block_id(server, state).unwrap_or_default();
        let held_id = event
            .click
            .stack
            .map(|s| game::stack_item_id(server, s))
            .unwrap_or("");
        let pos = event.click.pos;
        let player = event.click.player;

        // 1. Water Block fills buckets
        if block_id == "xycraft_machines:water_block"
            && config::WATER_BLOCK_FILLS_CONTAINER
            && held_id == "minecraft:bucket"
            && let Some(wb_key) = game::lookup_item(server, "minecraft:water_bucket")
            && let Some(wb) = ItemStack::new(wb_key, 1)
            && let Some(p) = server.player(player)
        {
            let _ = p.give_stack(server, wb);
            *event.cancellation_result = InteractionResult::SuccessServer;
            return Flow::Cancel;
        }

        // 2. Fluid Void empties fluid buckets
        if block_id == "xycraft_machines:fluid_void"
            && config::FLUID_VOID_EMPTIES_CONTAINER
            && matches!(held_id, "minecraft:water_bucket" | "minecraft:lava_bucket")
            && let Some(b_key) = game::lookup_item(server, "minecraft:bucket")
            && let Some(b) = ItemStack::new(b_key, 1)
            && let Some(p) = server.player(player)
        {
            let _ = p.give_stack(server, b);
            *event.cancellation_result = InteractionResult::SuccessServer;
            return Flow::Cancel;
        }

        // 3. ItemIO wrench toggle (Fill <-> Drain)
        if block_id == "xycraft_machines:item_io" && held_id == "xycraft_machines:aluminum_wrench" {
            let next_mode = {
                let mut st = lock(&self.state);
                let entry = st.item_io_modes.entry((dim, pos)).or_insert(IoMode::Fill);
                *entry = entry.toggle();
                *entry
            };
            game::tell(
                server,
                player,
                format!("[xycraft_machines] Item IO mode set to {}", next_mode.as_str()),
            );
            *event.cancellation_result = InteractionResult::SuccessServer;
            return Flow::Cancel;
        }

        // 4. Ignition Plate toggles fire above
        if block_id == "xycraft_machines:ignition_plate" {
            let above = [pos[0], pos[1] + 1, pos[2]];
            let lit = {
                let mut st = lock(&self.state);
                let entry = st.ignition_plates.entry((dim, pos)).or_insert(false);
                *entry = !*entry;
                *entry
            };
            game::set_block(server, level, above, if lit { "minecraft:fire" } else { "minecraft:air" });
            *event.cancellation_result = InteractionResult::SuccessServer;
            return Flow::Cancel;
        }

        // 5. Valve inspects tank status
        if block_id == "xycraft_machines:valve" {
            let msg = {
                let st = lock(&self.state);
                if let Some(tank) = st.tanks.get(&(dim, pos)) {
                    format!(
                        "[xycraft_machines] Tank {:?}: {}/{} mB ({})",
                        tank.bounds.size(),
                        tank.amount_mb,
                        tank.capacity_mb,
                        tank.fluid_id.as_deref().unwrap_or("empty")
                    )
                } else {
                    "[xycraft_machines] No formed tank at this valve. Use /xycraft_machines tank form <pos> <sx> <sy> <sz>.".into()
                }
            };
            game::tell(server, player, msg);
            *event.cancellation_result = InteractionResult::SuccessServer;
            return Flow::Cancel;
        }

        // 6. Flare Rod places a Flare block (costs 5 charge)
        if held_id == "xycraft_machines:flare_rod" {
            let ok = lock(&self.state)
                .cell_mut()
                .consume(config::FLARE_ROD_ENERGY_COST);
            if ok {
                let target = game::offset_face(pos, event.click.hit.face);
                if game::set_block(server, level, target, "xycraft_machines:flare") {
                    *event.cancellation_result = InteractionResult::SuccessServer;
                    return Flow::Cancel;
                }
            } else {
                game::tell(
                    server,
                    player,
                    "[xycraft_machines] Flare Rod requires 5 Xynergy.",
                );
            }
        }

        Flow::Continue
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            return;
        }
        self.run_tick(host);
    }

    fn player_tick_post(&self, host: HostSide, event: &mut PlayerTickPostEvent) {
        let HostSide::Server(server) = host else {
            return;
        };
        let uuid = event.player.uuid();
        let Some(dim) = event.player.dimension(server) else {
            return;
        };
        let Some(pos) = event.player.entity().position(server) else {
            return;
        };
        let Some(mut abilities) = event.player.abilities(server) else {
            return;
        };
        // Never interfere with Creative/Spectator flight
        if abilities.instabuild {
            return;
        }
        let in_zone = lock(&self.state).is_in_flight_zone(&dim.to_string(), pos);
        let mut st = lock(&self.state);
        if in_zone && !abilities.may_fly {
            abilities.may_fly = true;
            let _ = event.player.set_abilities(server, abilities);
            st.granted_flight.insert(uuid);
        } else if !in_zone && st.granted_flight.remove(&uuid) {
            abilities.may_fly = false;
            abilities.flying = false;
            let _ = event.player.set_abilities(server, abilities);
        }
    }
}

impl XycraftMachines {
    fn run_tick(&self, host: &mut dyn ServerHost) {
        let run_cycle = {
            let mut st = lock(&self.state);
            st.tick_counter = st.tick_counter.wrapping_add(1);
            // Run Xynergy power-net distribution every tick
            for net in st.xynergy.values_mut() {
                net.step();
            }
            st.tick_counter % 20 == 0
        };
        if !run_cycle {
            return;
        }

        // Advance tracked Extractors, Hydro Pumps, and Void Containers once per second (20 ticks)
        let ext_keys: Vec<DimPos> = lock(&self.state).extractors.keys().cloned().collect();
        for (dim, pos) in ext_keys {
            let target = [pos[0], pos[1] - 1, pos[2]];
            let target_id = host
                .level(&dim)
                .and_then(|lvl| lvl.block_state(host, target))
                .and_then(|s| game::state_block_id(host, s))
                .unwrap_or_default();
            let mut st = lock(&self.state);
            if let Some(ext) = st.extractors.get_mut(&(dim, pos)) {
                let _ = ext.tick(&target_id, 20);
            }
        }

        let mut st = lock(&self.state);
        for pumped in st.hydro_pumps.values_mut() {
            *pumped = pumped.saturating_add(rules::hydro_pump_output_mb(false));
        }
        for v in st.void_containers.values_mut() {
            let _ = v.void_energy(0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(
            "xycraft_machines",
            Box::new(XycraftMachines::default()),
        )];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id("xycraft_machines"));
        });
    }

    #[test]
    fn state_tracks_volumes_and_invalidates_tanks() {
        let mut st = MachinesState::default();
        st.track_block_change(
            "minecraft:overworld",
            [0, 64, 0],
            None,
            Some("xycraft_machines:light_field"),
        );
        assert!(st.is_in_light_field("minecraft:overworld", [10.0, 70.0, -10.0]));
        assert!(!st.is_in_light_field("minecraft:the_nether", [0.0, 64.0, 0.0]));

        st.track_block_change(
            "minecraft:overworld",
            [50, 64, 50],
            None,
            Some("xycraft_machines:stake"),
        );
        assert!(st.is_in_flight_zone("minecraft:overworld", [59.0, 73.0, 59.0]));
        assert!(!st.is_in_flight_zone("minecraft:overworld", [65.0, 64.0, 50.0]));

        let bounds = TankBounds::from_origin_size([0, 64, 0], [3, 3, 3]);
        st.tanks.insert(
            ("minecraft:overworld".into(), [1, 65, 0]),
            TankState::new(bounds, [1, 65, 0]).unwrap(),
        );
        assert_eq!(st.tanks.len(), 1);
        // Breaking a wall block invalidates the tank
        st.track_block_change(
            "minecraft:overworld",
            [0, 64, 0],
            Some("minecraft:glass"),
            Some("minecraft:air"),
        );
        assert!(st.tanks.is_empty());
    }

    #[test]
    fn commands_register_and_execute_on_fake_host() {
        let m = XycraftMachines::default();
        let mut host = FakeHost::new();
        let mut cmds = Vec::new();
        let mut reg_ev = RegisterCommandsEvent { commands: &mut cmds };
        m.register_commands(&mut host, &mut reg_ev);
        assert_eq!(cmds.len(), COMMANDS.len());

        let dim = DimensionKey::OVERWORLD;
        let status_cmd = CommandInvocation::new(
            vec!["xycraft_machines".into(), "status".into()],
            vec![],
            dim,
            [0.0, 64.0, 0.0],
        );
        let res = m.handle_command(&mut host, &status_cmd).unwrap();
        assert!(res.contains("light_fields=0"));

        let form_cmd = CommandInvocation::new(
            vec!["xycraft_machines".into(), "tank".into(), "form".into()],
            vec![
                CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos([0, 64, 0])),
                CommandArgument::new("sx".into(), CommandArgumentValue::Integer(4)),
                CommandArgument::new("sy".into(), CommandArgumentValue::Integer(4)),
                CommandArgument::new("sz".into(), CommandArgumentValue::Integer(4)),
            ],
            dim,
            [0.0, 64.0, 0.0],
        );
        let res = m.handle_command(&mut host, &form_cmd).unwrap();
        assert!(res.contains("capacity=64000 mB"));

        let list_cmd = CommandInvocation::new(
            vec!["xycraft_machines".into(), "extractor".into(), "list".into()],
            vec![],
            dim,
            [0.0, 64.0, 0.0],
        );
        let res = m.handle_command(&mut host, &list_cmd).unwrap();
        assert!(res.contains("27 extractor recipes"));

        let cell_cmd = CommandInvocation::new(
            vec!["xycraft_machines".into(), "cell".into()],
            vec![CommandArgument::new(
                "amount".into(),
                CommandArgumentValue::Integer(-5),
            )],
            dim,
            [0.0, 64.0, 0.0],
        );
        let res = m.handle_command(&mut host, &cell_cmd).unwrap();
        assert!(res.contains("stored=495/500"));
    }

    #[test]
    fn extractor_and_xynergy_advance_on_server_tick() {
        let m = XycraftMachines::default();
        let mut host = FakeHost::new();
        {
            let mut st = lock(&m.state);
            st.track_block_change(
                "minecraft:overworld",
                [0, 64, 0],
                None,
                Some("xycraft_machines:power_core"),
            );
            st.track_block_change(
                "minecraft:overworld",
                [1, 64, 0],
                None,
                Some("xycraft_machines:hover_pylon"),
            );
            st.track_block_change(
                "minecraft:overworld",
                [2, 64, 0],
                None,
                Some("xycraft_machines:hydro_pump"),
            );
        }
        for _ in 0..20 {
            m.run_tick(&mut host);
        }
        let st = lock(&m.state);
        assert_eq!(
            st.hydro_pumps[&("minecraft:overworld".into(), [2, 64, 0])],
            100
        );
        let net = &st.xynergy["minecraft:overworld"];
        assert!(net.nodes[&[1, 64, 0]].powered);
    }

    #[test]
    fn collector_and_lightfield_and_inspect_commands() {
        let m = XycraftMachines::default();
        let mut host = FakeHost::new();
        let dim = DimensionKey::OVERWORLD;
        {
            let mut st = lock(&m.state);
            st.track_block_change(
                "minecraft:overworld",
                [4, 100, 0],
                None,
                Some("xycraft_machines:extractor"),
            );
            st.track_block_change(
                "minecraft:overworld",
                [6, 100, 0],
                None,
                Some("xycraft_machines:collector"),
            );
            st.track_block_change(
                "minecraft:overworld",
                [16, 100, 0],
                None,
                Some("xycraft_machines:item_io"),
            );
            st.track_block_change(
                "minecraft:overworld",
                [18, 100, 0],
                None,
                Some("xycraft_machines:void_container"),
            );
        }

        // Verify collector volume covers nearby drop and excludes far drop
        {
            let st = lock(&m.state);
            assert!(st.nearest_collector("minecraft:overworld", [7.0, 100.5, 1.0]).is_some());
            assert!(st.nearest_collector("minecraft:overworld", [20.0, 100.5, 0.0]).is_none());
            assert!(st.nearest_collector("minecraft:the_nether", [6.5, 100.5, 0.5]).is_none());
        }

        // Verify lightfield command registers field and inspect reports each machine
        let lf_cmd = CommandInvocation::new(
            vec!["xycraft_machines".into(), "lightfield".into()],
            vec![CommandArgument::new(
                "pos".into(),
                CommandArgumentValue::BlockPos([20, 100, 0]),
            )],
            dim,
            [0.0, 100.0, 0.0],
        );
        assert!(m.handle_command(&mut host, &lf_cmd).unwrap().contains("Light Field active at (20, 100, 0)"));
        assert!(lock(&m.state).is_in_light_field("minecraft:overworld", [25.0, 105.0, -5.0]));

        let inspect_ext = CommandInvocation::new(
            vec!["xycraft_machines".into(), "inspect".into()],
            vec![CommandArgument::new(
                "pos".into(),
                CommandArgumentValue::BlockPos([4, 100, 0]),
            )],
            dim,
            [0.0, 100.0, 0.0],
        );
        assert!(m.handle_command(&mut host, &inspect_ext).unwrap().contains("[xycraft_machines] Extractor"));

        let inspect_io = CommandInvocation::new(
            vec!["xycraft_machines".into(), "inspect".into()],
            vec![CommandArgument::new(
                "pos".into(),
                CommandArgumentValue::BlockPos([16, 100, 0]),
            )],
            dim,
            [0.0, 100.0, 0.0],
        );
        assert!(m.handle_command(&mut host, &inspect_io).unwrap().contains("mode=fill"));

        let inspect_void = CommandInvocation::new(
            vec!["xycraft_machines".into(), "inspect".into()],
            vec![CommandArgument::new(
                "pos".into(),
                CommandArgumentValue::BlockPos([18, 100, 0]),
            )],
            dim,
            [0.0, 100.0, 0.0],
        );
        assert!(m.handle_command(&mut host, &inspect_void).unwrap().contains("VoidContainer"));

        // Cell charge command clamps at capacity
        let charge_cmd = CommandInvocation::new(
            vec!["xycraft_machines".into(), "cell".into()],
            vec![CommandArgument::new(
                "amount".into(),
                CommandArgumentValue::Integer(100),
            )],
            dim,
            [0.0, 100.0, 0.0],
        );
        assert!(m.handle_command(&mut host, &charge_cmd).unwrap().contains("stored=500/500"));

        // Invalid tank size rejected cleanly
        let bad_tank = CommandInvocation::new(
            vec!["xycraft_machines".into(), "tank".into(), "form".into()],
            vec![
                CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos([0, 100, 0])),
                CommandArgument::new("sx".into(), CommandArgumentValue::Integer(2)),
                CommandArgument::new("sy".into(), CommandArgumentValue::Integer(3)),
                CommandArgument::new("sz".into(), CommandArgumentValue::Integer(3)),
            ],
            dim,
            [0.0, 100.0, 0.0],
        );
        assert!(m.handle_command(&mut host, &bad_tank).unwrap().contains("Tank invalid"));

        // Status reflects all tracked machines
        let status_cmd = CommandInvocation::new(
            vec!["xycraft_machines".into(), "status".into()],
            vec![],
            dim,
            [0.0, 100.0, 0.0],
        );
        let status = m.handle_command(&mut host, &status_cmd).unwrap();
        assert!(status.contains("light_fields=1"));
        assert!(status.contains("extractors=1"));
        assert!(status.contains("collectors=1"));
        assert!(status.contains("voids=1"));
    }

    #[test]
    fn dimension_cleanup_and_flight_zone_isolation() {
        let mut st = MachinesState::default();
        st.track_block_change(
            "minecraft:overworld",
            [10, 100, 10],
            None,
            Some("xycraft_machines:hover_pylon"),
        );
        assert!(st.is_in_flight_zone("minecraft:overworld", [20.0, 100.0, 10.0]));
        assert!(!st.is_in_flight_zone("minecraft:the_nether", [10.0, 100.0, 10.0]));
        st.track_block_change(
            "minecraft:overworld",
            [10, 100, 10],
            Some("xycraft_machines:hover_pylon"),
            Some("minecraft:air"),
        );
        assert!(!st.is_in_flight_zone("minecraft:overworld", [10.0, 100.0, 10.0]));
        assert!(st.xynergy["minecraft:overworld"].nodes.is_empty());
    }
}
