//! Horizon port of Tempad (`tempad`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, unit-tested in `tests/logic/`).
//! Horizon host glue, Parts, commands, and ticking live here.

pub mod rules;
mod game;

use game::{arg_int, arg_string, is_sneaking, lock, play_sound_at, player_pose, spawn_particles, spawn_portal_ring, tell, teleport_player};
use mod_api::*;
use rules::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

/// Per-player persistent state managed by the Tempad runtime.
#[derive(Clone, Debug)]
pub struct PlayerData {
    pub chronons: ChrononStore,
    pub twister_chronons: ChrononStore,
    pub locations: LocationBook,
    pub history: TravelHistory,
    pub wallet: WalletState,
    pub upgrades: BTreeSet<UpgradeId>,
    pub offset: [i32; 3],
    pub screening: ScreeningMode,
    pub whitelist: BTreeSet<u128>,
    pub broadcasting: bool,
    pub chrono_gen: GeneratorSchedule,
    pub gen_schedule: GeneratorSchedule,
    pub last_portal_tick: u64,
    pub name: String,
    pub has_infinite_source: bool,
    pub active_card: Option<LocationEntry>,
}

impl Default for PlayerData {
    fn default() -> Self {
        Self {
            chronons: ChrononStore::with_amount(TEMPAD_CAPACITY, TEMPAD_CAPACITY / 2),
            twister_chronons: ChrononStore::with_amount(TIME_TWISTER_CAPACITY, TIME_TWISTER_CAPACITY / 2),
            locations: LocationBook::default(),
            history: TravelHistory::default(),
            wallet: WalletState::default(),
            upgrades: BTreeSet::new(),
            offset: [0, 0, 0],
            screening: ScreeningMode::Off,
            whitelist: BTreeSet::new(),
            broadcasting: false,
            chrono_gen: GeneratorSchedule::chronometer(),
            gen_schedule: GeneratorSchedule::chronon_generator(),
            last_portal_tick: 0,
            name: String::new(),
            has_infinite_source: false,
            active_card: None,
        }
    }
}

/// Complete mutable server state for Tempad.
#[derive(Default)]
pub struct WorldState {
    pub tick: u64,
    pub next_door_id: u64,
    pub policy: TravelPolicy,
    pub players: BTreeMap<u128, PlayerData>,
    pub markers: BTreeMap<(String, [i32; 3]), AnchorMarker>,
    pub projectors: BTreeMap<(String, [i32; 3]), ProjectorState>,
    pub workstations: BTreeMap<(String, [i32; 3]), WorkstationState>,
    pub workstation_children: BTreeMap<(String, [i32; 3]), [i32; 3]>,
    pub metronomes: BTreeMap<(String, [i32; 3]), MetronomeState>,
    pub doors: Vec<ActiveTimedoor>,
    pub portal_particle: Option<ParticleKey>,
    pub pending_block_props: Vec<(String, [i32; 3], &'static str, &'static str)>,
}

impl WorldState {
    pub fn player_mut(&mut self, uuid: u128) -> &mut PlayerData {
        self.players.entry(uuid).or_default()
    }

    /// Resolves a `workstation_child` position back to its parent `workstation` position, if linked.
    pub fn resolve_workstation_pos(&self, dim: &str, pos: [i32; 3]) -> [i32; 3] {
        self.workstation_children
            .get(&(dim.to_string(), pos))
            .copied()
            .unwrap_or(pos)
    }

    pub fn active_metronome_count(&self, owner: u128) -> usize {
        self.metronomes
            .values()
            .filter(|m| m.owner == owner && m.is_active())
            .count()
    }

    pub fn total_metronome_chronons(&self, owner: u128) -> i32 {
        self.metronomes
            .values()
            .filter(|m| m.owner == owner && m.is_active())
            .map(|m| m.chronons.current)
            .fold(0i32, |a, b| a.saturating_add(b))
    }

    /// Draws up to `amount` chronons from the player's active Metronomes.
    pub fn drain_metronomes(&mut self, owner: u128, mut amount: i32) -> i32 {
        let mut drawn = 0;
        for m in self.metronomes.values_mut() {
            if amount <= 0 {
                break;
            }
            if m.owner == owner && m.is_active() {
                let take = m.chronons.extract(amount, false);
                drawn += take;
                amount -= take;
            }
        }
        drawn
    }

    /// Computes effective chronon view for travel validation (includes infinite source).
    pub fn effective_store(&self, uuid: u128) -> ChrononStore {
        let Some(pd) = self.players.get(&uuid) else {
            return ChrononStore::new(TEMPAD_CAPACITY);
        };
        if pd.has_infinite_source {
            ChrononStore::infinite()
        } else {
            pd.chronons
        }
    }

    /// Resolves a destination by name from player's saved locations, wallet cards, or accessible markers.
    pub fn resolve_location(&self, uuid: u128, query: &str) -> Option<LocationEntry> {
        let key = short_id(query).to_ascii_lowercase();
        if let Some(pd) = self.players.get(&uuid) {
            if let Some(loc) = pd.locations.get(&key) {
                return Some(loc.clone());
            }
            if let Some(card) = pd.wallet.find(&key) {
                return Some(card.clone());
            }
        }
        for marker in self.markers.values() {
            if marker.can_access(uuid) && marker.name.to_ascii_lowercase() == key {
                return Some(marker.landing_entry());
            }
        }
        None
    }

    /// Opens a Timedoor for `owner` from `src_dim`/`src_pos`/`src_yaw` to `target`.
    pub fn open_door(
        &mut self,
        owner: u128,
        src_dim: &str,
        src_pos: [f64; 3],
        src_yaw: f32,
        target: &LocationEntry,
        ignore_cost: bool,
    ) -> Result<ActiveTimedoor, TravelError> {
        let pd = self.players.entry(owner).or_default();
        let cost = if ignore_cost || pd.has_infinite_source {
            0
        } else {
            TIMEDOOR_COST_PER_DOOR
        };
        let store = if ignore_cost || pd.has_infinite_source {
            ChrononStore::infinite()
        } else {
            pd.chronons
        };
        validate_travel(&self.policy, src_dim, Some(target), &store, cost)?;

        if cost > 0 && !pd.chronons.consume(cost) {
            return Err(TravelError::NotEnoughChronons);
        }
        let door_pos = compute_door_placement(src_pos, src_yaw, TIMEDOOR_PLACEMENT_DISTANCE, pd.offset);
        self.next_door_id += 1;
        let door = ActiveTimedoor::new(
            self.next_door_id,
            owner,
            src_dim,
            door_pos,
            src_yaw,
            target,
            false,
        );
        self.doors.push(door.clone());
        Ok(door)
    }

    /// Advances metronomes, multiversal transfer, workstation downloads, and timedoor lifetimes.
    pub fn tick_all(&mut self) -> (u64, Vec<(String, [i32; 3], Option<u128>, UpgradeId)>, Vec<ActiveTimedoor>) {
        self.tick = self.tick.saturating_add(1);
        let tick = self.tick;

        // 1. Tick Metronomes (boot countdown + scaled chronon generation)
        let mut counts: BTreeMap<u128, usize> = BTreeMap::new();
        for m in self.metronomes.values() {
            if m.is_active() {
                *counts.entry(m.owner).or_insert(0) += 1;
            }
        }
        for m in self.metronomes.values_mut() {
            let c = counts.get(&m.owner).copied().unwrap_or(1);
            m.tick(c, METRONOME_SCALE_GENERATION);
        }

        // 2. Pull multiversal metronome power into each owner's Tempad (transferRate = 20/t)
        let owners: Vec<u128> = self.players.keys().copied().collect();
        for owner in owners {
            let space = {
                let pd = &self.players[&owner];
                if pd.has_infinite_source {
                    0
                } else {
                    pd.chronons
                        .capacity
                        .saturating_sub(pd.chronons.current)
                        .min(METRONOME_TRANSFER_RATE)
                }
            };
            if space > 0 {
                let drawn = self.drain_metronomes(owner, space);
                if drawn > 0 {
                    self.player_mut(owner).chronons.insert(drawn);
                }
            }
        }

        // 3. Tick Workstations (80-tick upgrade install countdown)
        let mut finished_ws = Vec::new();
        for ((dim, pos), ws) in &mut self.workstations {
            if let Some(upgrade) = ws.tick() {
                finished_ws.push((dim.clone(), *pos, ws.owner, upgrade));
            }
        }
        for (_, _, owner_opt, upgrade) in &finished_ws {
            if let Some(owner) = owner_opt {
                self.player_mut(*owner).upgrades.insert(*upgrade);
            }
        }

        // 4. Tick active Timedoors, prune expired ones, and clear projector triggered state
        let mut expired_ids = BTreeSet::new();
        self.doors.retain_mut(|d| {
            let alive = d.tick();
            if !alive {
                expired_ids.insert(d.id);
            }
            alive
        });
        if !expired_ids.is_empty() {
            let mut cleared = Vec::new();
            for ((dim, pos), proj) in &mut self.projectors {
                if let Some(did) = proj.active_door_id
                    && expired_ids.contains(&did)
                {
                    proj.active_door_id = None;
                    cleared.push((dim.clone(), *pos));
                }
            }
            for (dim, pos) in cleared {
                self.pending_block_props.push((dim, pos, "triggered", "false"));
            }
        }
        let doors = self.doors.clone();
        (tick, finished_ws, doors)
    }

    /// Closes all timedoors owned by `owner` and returns how many closed.
    pub fn close_player_doors(&mut self, owner: u128) -> usize {
        let mut closed_ids = BTreeSet::new();
        self.doors.retain(|d| {
            if d.owner == owner {
                closed_ids.insert(d.id);
                false
            } else {
                true
            }
        });
        if !closed_ids.is_empty() {
            let mut cleared = Vec::new();
            for ((dim, pos), proj) in &mut self.projectors {
                if let Some(did) = proj.active_door_id
                    && closed_ids.contains(&did)
                {
                    proj.active_door_id = None;
                    cleared.push((dim.clone(), *pos));
                }
            }
            for (dim, pos) in cleared {
                self.pending_block_props.push((dim, pos, "triggered", "false"));
            }
        }
        closed_ids.len()
    }
}

/// Shared state handle across hooks and parts.
#[derive(Default)]
pub struct State {
    pub world: Mutex<WorldState>,
}

/// Main Tempad mod entry point.
#[derive(Default)]
pub struct Tempad {
    s: Arc<State>,
}

/// Command usages registered with Horizon (using typed `<name:id>` / `<name:integer>` syntax).
const COMMANDS: &[&str] = &[
    "tempad",
    "tempad help",
    "tempad status",
    "tempad list",
    "tempad save <name:id>",
    "tempad delete <name:id>",
    "tempad pin <name:id>",
    "tempad favorite <name:id>",
    "tempad open <name:id>",
    "tempad open_pos <x:integer> <y:integer> <z:integer>",
    "tempad open_dim <dim:id> <x:integer> <y:integer> <z:integer>",
    "tempad backtrack",
    "tempad close",
    "tempad marker <name:id>",
    "tempad offset <dx:integer> <dy:integer> <dz:integer>",
    "tempad screening <mode:id>",
    "tempad broadcast",
    "tempad tp_player <target:id>",
    "tempad charge <amount:integer>",
];

// --- Block Parts ---

struct MarkerPart {
    s: Arc<State>,
    is_chronomark: bool,
}

#[mod_api::horizon_part]
impl BlockPart for MarkerPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let up = match event.context.source {
            PlacementSource::Player { pitch, .. } => up_from_pitch(pitch),
            PlacementSource::Directional { direction } => direction != Direction::Up,
            _ => true,
        };
        level
            .state_with_property(event.state, "up", if up { "true" } else { "false" })
            .map(Some)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let player = event.click.player;
        let dim = host.dimension().to_string();
        let sneaking = is_sneaking(host, player);
        let msg = {
            let mut w = lock(&self.s.world);
            let entry = w
                .markers
                .entry((dim.clone(), pos))
                .or_insert_with(|| AnchorMarker::new(dim, pos, player, self.is_chronomark));
            if !entry.can_access(player) {
                "Tempad: This marker is locked by its owner.".to_string()
            } else {
                if sneaking && entry.owner == player {
                    entry.locked = !entry.locked;
                }
                format!(
                    "Tempad {}: '{}' @ {},{},{} [{}]",
                    if self.is_chronomark { "Chronomark" } else { "Marker" },
                    entry.name,
                    pos[0],
                    pos[1],
                    pos[2],
                    if entry.locked { "locked" } else { "public" }
                )
            }
        };
        tell(host, player, msg);
        Some(InteractionResult::Success)
    }
}

struct ProjectorPart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for ProjectorPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = match event.context.source {
            PlacementSource::Player { yaw, .. } => facing_from_yaw(yaw),
            PlacementSource::Directional { direction } => match direction {
                Direction::North => "south",
                Direction::South => "north",
                Direction::East => "west",
                Direction::West => "east",
                _ => "north",
            },
            _ => "north",
        };
        level
            .state_with_property(event.state, "facing", facing)
            .map(Some)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let player = event.click.player;
        let dim = host.dimension().to_string();
        let sneaking = is_sneaking(host, player);
        let (msg, spawn_door, has_card) = {
            let mut w = lock(&self.0.world);
            let proj = w
                .projectors
                .entry((dim.clone(), pos))
                .or_insert_with(|| ProjectorState::new(dim.clone(), pos, player));
            if sneaking {
                if let Some(removed) = proj.eject_card() {
                    (format!("Projector: ejected card '{}'.", removed.name), None, false)
                } else {
                    ("Projector: no card loaded.".to_string(), None, false)
                }
            } else if let Some(card) = proj.card.clone() {
                let can_afford = proj.chronons.can_afford(TIMEDOOR_COST_PER_DOOR);
                if can_afford {
                    let _ = proj.chronons.consume(TIMEDOOR_COST_PER_DOOR);
                    let src = [f64::from(pos[0]) + 0.5, f64::from(pos[1]) + 1.0, f64::from(pos[2]) + 0.5];
                    w.next_door_id += 1;
                    let door = ActiveTimedoor::new(w.next_door_id, player, dim.clone(), src, 0.0, &card, false);
                    let id = door.id;
                    w.doors.push(door);
                    if let Some(p) = w.projectors.get_mut(&(dim.clone(), pos)) {
                        p.active_door_id = Some(id);
                    }
                    (format!("Projector: opened Timedoor to '{}'.", card.name), Some(src), true)
                } else {
                    (
                        format!(
                            "Projector: not enough chronons ({}).",
                            format_chronons(&proj.chronons)
                        ),
                        None,
                        true,
                    )
                }
            } else {
                (
                    format!(
                        "Projector [{}]: right-click with a written Location Card to load.",
                        format_chronons(&proj.chronons)
                    ),
                    None,
                    false,
                )
            }
        };
        if let Some(at) = spawn_door {
            play_sound_at(host, &dim, at, "minecraft:entity.enderman.teleport", 0.8, 1.0);
            let _ = game::set_block_prop(host, &dim, pos, "triggered", "true");
        }
        let _ = game::set_block_prop(host, &dim, pos, "has_card", if has_card { "true" } else { "false" });
        tell(host, player, msg);
        Some(InteractionResult::Success)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = host
            .player(event.click.player)
            .and_then(|p| host.living(p.entity()))
            .and_then(|l| l.hand_item(host, event.click.hand))?;
        let id = game::item_name(host, held.item());
        let pos = event.click.pos;
        let player = event.click.player;
        let dim = host.dimension().to_string();

        // Allow charging the projector using Chronon Cell, Battery, Creative Chronometer, or player Tempad.
        if matches!(
            id.as_str(),
            ITEM_CHRONON_CELL | ITEM_CHRONON_BATTERY | ITEM_CREATIVE_CHRONOMETER | ITEM_TEMPAD
        ) {
            let msg = {
                let mut w = lock(&self.0.world);
                let amount = match id.as_str() {
                    ITEM_CHRONON_CELL => CHRONON_CELL_CAPACITY,
                    ITEM_CHRONON_BATTERY => CHRONON_BATTERY_CAPACITY,
                    ITEM_CREATIVE_CHRONOMETER => RUDIMENTARY_TEMPAD_CAPACITY,
                    _ => {
                        let space = w
                            .projectors
                            .entry((dim.clone(), pos))
                            .or_insert_with(|| ProjectorState::new(dim.clone(), pos, player))
                            .chronons
                            .capacity
                            .saturating_sub(w.projectors[&(dim.clone(), pos)].chronons.current);
                        let pd = w.player_mut(player);
                        if pd.has_infinite_source {
                            space
                        } else {
                            pd.chronons.extract(space, false)
                        }
                    }
                };
                let proj = w
                    .projectors
                    .entry((dim.clone(), pos))
                    .or_insert_with(|| ProjectorState::new(dim.clone(), pos, player));
                let added = proj.chronons.insert(amount);
                format!(
                    "Projector: charged +{added} Ch ({}).",
                    format_chronons(&proj.chronons)
                )
            };
            tell(host, player, msg);
            return Some(InteractionResult::Success);
        }

        if id != ITEM_LOCATION_CARD {
            return None;
        }
        let (msg, loaded) = {
            let mut w = lock(&self.0.world);
            let card = w
                .players
                .get(&player)
                .and_then(|pd| pd.active_card.clone());
            let Some(card) = card else {
                tell(host, player, "Location Card is blank. Right-click in the air first to record a location.");
                return Some(InteractionResult::Success);
            };
            let proj = w
                .projectors
                .entry((dim.clone(), pos))
                .or_insert_with(|| ProjectorState::new(dim.clone(), pos, player));
            match proj.load_card(card.clone()) {
                Ok(()) => (format!("Projector: loaded card '{}'.", card.name), true),
                Err(e) => (e.message().to_string(), false),
            }
        };
        if loaded {
            let _ = game::set_block_prop(host, &dim, pos, "has_card", "true");
        }
        tell(host, player, msg);
        Some(InteractionResult::Success)
    }

    fn neighbor_changed(&self, level: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let dim = event.dimension.key().to_string();
        let mut w = lock(&self.0.world);
        let powered = Direction::ALL.iter().any(|&dir| level.signal(pos, dir) > 0);
        let Some(proj) = w.projectors.get_mut(&(dim.clone(), pos)) else {
            return;
        };
        let was_powered = proj.powered;
        proj.powered = powered;
        if powered && !was_powered {
            if let Some(card) = proj.card.clone()
                && proj.chronons.consume(TIMEDOOR_COST_PER_DOOR)
            {
                let owner = proj.owner;
                let src = [f64::from(pos[0]) + 0.5, f64::from(pos[1]) + 1.0, f64::from(pos[2]) + 0.5];
                w.next_door_id += 1;
                let mut door = ActiveTimedoor::new(w.next_door_id, owner, dim.clone(), src, 0.0, &card, false);
                door.held_by_redstone = true;
                let id = door.id;
                w.doors.push(door);
                if let Some(p) = w.projectors.get_mut(&(dim.clone(), pos)) {
                    p.active_door_id = Some(id);
                }
                w.pending_block_props
                    .push((dim, pos, "triggered", "true"));
            }
        } else if !powered && was_powered {
            if let Some(door_id) = proj.active_door_id.take() {
                for d in &mut w.doors {
                    if d.id == door_id {
                        d.held_by_redstone = false;
                    }
                }
            }
            w.pending_block_props
                .push((dim, pos, "triggered", "false"));
        }
    }
}

struct WorkstationPart {
    s: Arc<State>,
    is_child: bool,
}

#[mod_api::horizon_part]
impl BlockPart for WorkstationPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        if self.is_child {
            return None;
        }
        let facing = match event.context.source {
            PlacementSource::Player { yaw, .. } => facing_from_yaw(yaw),
            PlacementSource::Directional { direction } => match direction {
                Direction::North => "south",
                Direction::South => "north",
                Direction::East => "west",
                Direction::West => "east",
                _ => "north",
            },
            _ => "north",
        };
        level
            .state_with_property(event.state, "facing", facing)
            .map(Some)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = event.click.player;
        let dim = host.dimension().to_string();
        let sneaking = is_sneaking(host, player);
        let msg = {
            let mut w = lock(&self.s.world);
            let pos = if self.is_child {
                w.resolve_workstation_pos(&dim, event.click.pos)
            } else {
                event.click.pos
            };
            let ws = w.workstations.entry((dim.clone(), pos)).or_default();
            if let Some(up) = ws.installing {
                format!(
                    "Workstation: installing {} ({}% — {}t left).",
                    up.label(),
                    ws.progress_pct(),
                    ws.download_ticks_left
                )
            } else if ws.docked_tempad {
                if sneaking {
                    if let Some(upgrades) = ws.undock() {
                        w.player_mut(player).upgrades.extend(upgrades);
                        "Workstation: undocked Tempad.".to_string()
                    } else {
                        "Workstation: cannot undock while installing.".to_string()
                    }
                } else {
                    format!(
                        "Workstation: Tempad docked ({} upgrades). Right-click with an Upgrade Tape to install, or sneak-click to undock.",
                        ws.installed.len()
                    )
                }
            } else {
                let existing = w.player_mut(player).upgrades.clone();
                let ws = w.workstations.entry((dim, pos)).or_default();
                ws.dock(player, existing);
                "Workstation: docked your Tempad! Use an Upgrade Tape to begin an 80-tick install.".to_string()
            }
        };
        tell(host, player, msg);
        Some(InteractionResult::Success)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = host
            .player(event.click.player)
            .and_then(|p| host.living(p.entity()))
            .and_then(|l| l.hand_item(host, event.click.hand))?;
        let id = game::item_name(host, held.item());
        let upgrade = UpgradeId::from_tape_item(&id)?;
        let pos = event.click.pos;
        let player = event.click.player;
        let dim = host.dimension().to_string();
        let (msg, started, ws_pos) = {
            let mut w = lock(&self.s.world);
            let ws_pos = if self.is_child {
                w.resolve_workstation_pos(&dim, pos)
            } else {
                pos
            };
            let existing = w.player_mut(player).upgrades.clone();
            let ws = w.workstations.entry((dim.clone(), ws_pos)).or_default();
            if !ws.docked_tempad {
                ws.dock(player, existing);
            }
            match ws.start_install(upgrade) {
                Ok(()) => (
                    format!(
                        "Workstation: installing {} ({} ticks)...",
                        upgrade.label(),
                        upgrade.download_ticks()
                    ),
                    true,
                    ws_pos,
                ),
                Err(e) => (format!("Workstation: {e}"), false, ws_pos),
            }
        };
        if started {
            let _ = game::set_block_prop(host, &dim, ws_pos, "has_tape", "true");
            play_sound_at(
                host,
                &dim,
                [f64::from(ws_pos[0]) + 0.5, f64::from(ws_pos[1]) + 0.5, f64::from(ws_pos[2]) + 0.5],
                "minecraft:block.note_block.bit",
                0.7,
                1.0,
            );
        }
        tell(host, player, msg);
        Some(InteractionResult::Success)
    }
}

struct MetronomePart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for MetronomePart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let player = event.click.player;
        let dim = host.dimension().to_string();
        let sneaking = is_sneaking(host, player);
        let msg = {
            let mut w = lock(&self.0.world);
            if !w.metronomes.contains_key(&(dim.clone(), pos)) {
                w.metronomes
                    .insert((dim.clone(), pos), MetronomeState::new(dim.clone(), pos, player));
            }
            let active_count = w.active_metronome_count(player);
            if sneaking {
                let mut src = w.player_mut(player).chronons;
                let jumped = w
                    .metronomes
                    .get_mut(&(dim.clone(), pos))
                    .map(|m| m.jump_start(&mut src))
                    .unwrap_or(false);
                if jumped {
                    w.player_mut(player).chronons = src;
                    "Metronome: jump-started with 2000 Ch!".to_string()
                } else {
                    let m = &w.metronomes[&(dim, pos)];
                    if m.is_active() {
                        format!(
                            "Metronome: already active ({}, {} active).",
                            format_chronons(&m.chronons),
                            active_count
                        )
                    } else {
                        format!(
                            "Metronome: booting ({}t left). Need {} Ch to jump-start.",
                            m.boot_ticks_left, METRONOME_JUMP_START_AMOUNT
                        )
                    }
                }
            } else {
                let m = &w.metronomes[&(dim, pos)];
                if m.is_active() {
                    format!(
                        "Metronome: ACTIVE | {} | rate: {} Ch/{}t (scaled x{}).",
                        format_chronons(&m.chronons),
                        METRONOME_GEN_AMOUNT,
                        METRONOME_GEN_RATE,
                        active_count.max(1)
                    )
                } else {
                    format!(
                        "Metronome: BOOTING ({}t left) | sneak-click to jump-start ({} Ch).",
                        m.boot_ticks_left, METRONOME_JUMP_START_AMOUNT
                    )
                }
            }
        };
        tell(host, player, msg);
        Some(InteractionResult::Success)
    }
}

// --- Item Parts ---

struct TempadItemPart(Arc<State>);

#[mod_api::horizon_part]
impl ItemPart for TempadItemPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(sh) = host else {
            return Some(InteractionResult::Pass);
        };
        let Some((dim, pos, yaw, pitch)) = player_pose(sh, event.player) else {
            return None;
        };
        let sneaking = is_sneaking(sh, event.player);
        let (msg, door_at) = {
            let mut w = lock(&self.0.world);
            if sneaking {
                let pd = w.player_mut(event.player);
                let name = format!("quick_{}", pd.locations.entries.len() + 1);
                let entry = LocationEntry::new(name.clone(), dim.clone(), pos, yaw, pitch, LocationSource::Saved);
                let _ = pd.locations.save(entry);
                let _ = pd.locations.pin(&name);
                (format!("Tempad: saved & pinned '{}' here.", name), None)
            } else {
                let pinned = w
                    .players
                    .get(&event.player)
                    .and_then(|pd| pd.locations.pinned_entry().cloned());
                match pinned {
                    Some(dst) => match w.open_door(event.player, &dim, pos, yaw, &dst, false) {
                        Ok(door) => (
                            format!(
                                "Tempad: opened Timedoor to '{}' ({}s).",
                                dst.name,
                                TIMEDOOR_TIME_IN_WORLD / 20
                            ),
                            Some(door.src_pos),
                        ),
                        Err(e) => (e.message().to_string(), None),
                    },
                    None => {
                        let store = w.effective_store(event.player);
                        (
                            format!(
                                "Tempad [{}] — no pinned location. Sneak-right-click or run /tempad save <name:id>.",
                                format_chronons(&store)
                            ),
                            None,
                        )
                    }
                }
            }
        };
        if let Some(at) = door_at {
            play_sound_at(sh, &dim, at, "minecraft:entity.enderman.teleport", 0.9, 1.0);
        }
        tell(sh, event.player, msg);
        Some(InteractionResult::Success)
    }
}

struct LocationCardPart(Arc<State>);

#[mod_api::horizon_part]
impl ItemPart for LocationCardPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(sh) = host else {
            return Some(InteractionResult::Pass);
        };
        let Some((dim, pos, yaw, pitch)) = player_pose(sh, event.player) else {
            return None;
        };
        let sneaking = is_sneaking(sh, event.player);
        let msg = {
            let mut w = lock(&self.0.world);
            let pd = w.player_mut(event.player);
            if sneaking {
                if let Some(card) = pd.active_card.clone() {
                    match pd.wallet.insert(card.clone()) {
                        Ok(()) => format!(
                            "Card Wallet: inserted '{}' ({}/{}).",
                            card.name,
                            pd.wallet.cards.len(),
                            WALLET_SLOTS
                        ),
                        Err(e) => e.message().to_string(),
                    }
                } else {
                    "Location Card: blank. Right-click first to write your location.".to_string()
                }
            } else {
                let name = format!("card_{}", pd.wallet.cards.len() + 1);
                let card = LocationEntry::new(name.clone(), dim, pos, yaw, pitch, LocationSource::Card);
                let short = card.format_short();
                pd.active_card = Some(card);
                format!("Location Card: recorded {}. Sneak-click to store in Wallet or use on a Projector.", short)
            }
        };
        tell(sh, event.player, msg);
        Some(InteractionResult::Success)
    }
}

struct CardWalletPart(Arc<State>);

#[mod_api::horizon_part]
impl ItemPart for CardWalletPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(sh) = host else {
            return Some(InteractionResult::Pass);
        };
        let msg = {
            let mut w = lock(&self.0.world);
            let pd = w.player_mut(event.player);
            if pd.wallet.cards.is_empty() {
                format!("Card Wallet (0/{}): empty. Right-click a Location Card, then sneak-click it to store.", WALLET_SLOTS)
            } else {
                let names: Vec<String> = pd.wallet.cards.iter().map(|c| c.name.clone()).collect();
                format!(
                    "Card Wallet ({}/{}): {}",
                    pd.wallet.cards.len(),
                    WALLET_SLOTS,
                    names.join(", ")
                )
            }
        };
        tell(sh, event.player, msg);
        Some(InteractionResult::Success)
    }
}

struct TimeTwisterPart(Arc<State>);

#[mod_api::horizon_part]
impl ItemPart for TimeTwisterPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(sh) = host else {
            return Some(InteractionResult::Pass);
        };
        let (msg, tp) = perform_backtrack(&self.0, event.player);
        if let Some((dim, pos, yaw, pitch)) = tp {
            if teleport_player(sh, event.player, &dim, pos, yaw, pitch) {
                play_sound_at(sh, &dim, pos, "minecraft:entity.enderman.teleport", 0.9, 1.2);
            }
        }
        tell(sh, event.player, msg);
        Some(InteractionResult::Success)
    }
}

struct ScreeningDevicePart(Arc<State>);

#[mod_api::horizon_part]
impl ItemPart for ScreeningDevicePart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(sh) = host else {
            return Some(InteractionResult::Pass);
        };
        let mode = {
            let mut w = lock(&self.0.world);
            let pd = w.player_mut(event.player);
            pd.screening = pd.screening.next();
            pd.screening
        };
        tell(sh, event.player, format!("Screening Device: {}", mode.label()));
        Some(InteractionResult::Success)
    }
}

struct BroadcasterPart(Arc<State>);

#[mod_api::horizon_part]
impl ItemPart for BroadcasterPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(sh) = host else {
            return Some(InteractionResult::Pass);
        };
        let on = {
            let mut w = lock(&self.0.world);
            let pd = w.player_mut(event.player);
            pd.broadcasting = !pd.broadcasting;
            pd.broadcasting
        };
        tell(
            sh,
            event.player,
            format!("Location Broadcaster: {}", if on { "ON" } else { "OFF" }),
        );
        Some(InteractionResult::Success)
    }
}

struct ChrononSourcePart {
    s: Arc<State>,
    item_id: &'static str,
}

#[mod_api::horizon_part]
impl ItemPart for ChrononSourcePart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(sh) = host else {
            return Some(InteractionResult::Pass);
        };
        let msg = {
            let mut w = lock(&self.s.world);
            let pd = w.player_mut(event.player);
            match self.item_id {
                ITEM_CREATIVE_CHRONOMETER => {
                    pd.has_infinite_source = !pd.has_infinite_source;
                    if pd.has_infinite_source {
                        pd.chronons.current = pd.chronons.capacity;
                        "Creative Chronometer: Infinite chronons ENABLED.".to_string()
                    } else {
                        "Creative Chronometer: Infinite chronons disabled.".to_string()
                    }
                }
                ITEM_CHRONON_CELL => {
                    let added = pd.chronons.insert(CHRONON_CELL_CAPACITY);
                    format!("Chronon Cell: transferred +{added} Ch ({}).", format_chronons(&pd.chronons))
                }
                ITEM_CHRONON_BATTERY => {
                    let added = pd.chronons.insert(CHRONON_BATTERY_CAPACITY);
                    format!("Chronon Battery: transferred +{added} Ch ({}).", format_chronons(&pd.chronons))
                }
                ITEM_CHRONOMETER => format!(
                    "Chronometer: generates {} Ch / {} ticks (active in inventory).",
                    CHRONOMETER_GEN_AMOUNT, CHRONOMETER_GEN_RATE
                ),
                _ => format!(
                    "Chronon Generator: generates {} Ch / {} ticks (active in inventory).",
                    CHRONON_GENERATOR_GEN_AMOUNT, CHRONON_GENERATOR_GEN_RATE
                ),
            }
        };
        tell(sh, event.player, msg);
        Some(InteractionResult::Success)
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let Some(player) = host.acting_player().map(|p| p.uuid()) else {
            return;
        };
        let mut w = lock(&self.s.world);
        let pd = w.player_mut(player);
        match self.item_id {
            ITEM_CREATIVE_CHRONOMETER => {
                pd.chronons.current = pd.chronons.capacity;
                pd.twister_chronons.current = pd.twister_chronons.capacity;
            }
            ITEM_CHRONOMETER => {
                let generated = pd.chrono_gen.advance(1, 1);
                if generated > 0 {
                    let rem = generated - pd.chronons.insert(generated);
                    if rem > 0 {
                        pd.twister_chronons.insert(rem);
                    }
                }
            }
            ITEM_CHRONON_GENERATOR => {
                let generated = pd.gen_schedule.advance(1, 1);
                if generated > 0 {
                    let rem = generated - pd.chronons.insert(generated);
                    if rem > 0 {
                        pd.twister_chronons.insert(rem);
                    }
                }
            }
            _ => {}
        }
        let _ = event;
    }
}

struct HandbookPart;

#[mod_api::horizon_part]
impl ItemPart for HandbookPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(sh) = host else {
            return Some(InteractionResult::Pass);
        };
        tell(
            sh,
            event.player,
            "Tempad Guide: /tempad save <name:id>, /tempad open <name:id>, /tempad backtrack, /tempad status, /tempad help.",
        );
        Some(InteractionResult::Success)
    }
}

/// Executes a Time Twister backtrack for `player`, returning feedback and optional target pose.
fn perform_backtrack(
    s: &Arc<State>,
    player: u128,
) -> (String, Option<(String, [f64; 3], f32, f32)>) {
    let mut w = lock(&s.world);
    let pd = w.player_mut(player);
    let Some(prev) = pd.history.peek_latest().cloned() else {
        return ("Time Twister: travel history is empty.".to_string(), None);
    };
    let can_pay = pd.has_infinite_source
        || pd.twister_chronons.can_afford(TIME_TWISTER_BACKTRACK_COST)
        || pd.chronons.can_afford(TIME_TWISTER_BACKTRACK_COST);
    if !can_pay {
        return (
            format!(
                "Time Twister: need {} Ch to backtrack ({} / {}).",
                TIME_TWISTER_BACKTRACK_COST,
                format_chronons(&pd.twister_chronons),
                format_chronons(&pd.chronons)
            ),
            None,
        );
    }
    if !pd.has_infinite_source && !pd.twister_chronons.consume(TIME_TWISTER_BACKTRACK_COST) {
        let _ = pd.chronons.consume(TIME_TWISTER_BACKTRACK_COST);
    }
    let dst = pd.history.pop_latest().unwrap_or(prev);
    (
        format!("Time Twister: rewound to {}.", dst.format_short()),
        Some((dst.dimension, dst.pos, dst.yaw, dst.pitch)),
    )
}

/// Dispatches `/tempad ...` commands. Returns `Some(feedback)` if handled.
fn run_command(
    s: &Arc<State>,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    cmd: &CommandInvocation,
) -> Option<String> {
    if cmd.literals.first().map(String::as_str) != Some("tempad") {
        return None;
    }
    let sub = cmd.literals.get(1).map(String::as_str).unwrap_or("help");
    let player_opt = match source {
        CommandSource::Player { player: p, .. } => Some(p.uuid()),
        _ => cmd.player().map(|p| p.uuid()),
    };

    if let Some(uuid) = player_opt {
        if let Some(p) = host.player(uuid) {
            if let Some(pname) = p.name(host) {
                lock(&s.world).player_mut(uuid).name = pname;
            }
        }
    }

    match sub {
        "help" => Some(
            "Tempad commands: status | list | save <name:id> | delete <name:id> | pin <name:id> | favorite <name:id> | open <name:id> | open_pos <x:integer> <y:integer> <z:integer> | open_dim <dim:id> <x:integer> <y:integer> <z:integer> | backtrack | close | marker <name:id> | offset <dx:integer> <dy:integer> <dz:integer> | screening <mode:id> | broadcast | tp_player <target:id> | charge <amount:integer>".to_string(),
        ),
        "status" => {
            let Some(uuid) = player_opt else {
                let w = lock(&s.world);
                return Some(format!(
                    "Tempad server status: {} doors, {} markers, {} metronomes, {} workstations.",
                    w.doors.len(),
                    w.markers.len(),
                    w.metronomes.len(),
                    w.workstations.len()
                ));
            };
            let w = lock(&s.world);
            let store = w.effective_store(uuid);
            let pd = w.players.get(&uuid);
            let locs = pd.map(|p| p.locations.entries.len()).unwrap_or(0);
            let hist = pd.map(|p| p.history.len()).unwrap_or(0);
            let pinned = pd
                .and_then(|p| p.locations.pinned_entry())
                .map(|e| e.name.as_str())
                .unwrap_or("none");
            let screening = pd.map(|p| p.screening.label()).unwrap_or("Off");
            let bcast = pd.map(|p| p.broadcasting).unwrap_or(false);
            let metro_n = w.active_metronome_count(uuid);
            let metro_ch = w.total_metronome_chronons(uuid);
            let my_doors = w.doors.iter().filter(|d| d.owner == uuid).count();
            Some(format!(
                "Tempad: {} | pinned={} | saved={} | history={} | doors={} | metronomes={} ({} Ch) | screening={} | broadcast={}",
                format_chronons(&store),
                pinned,
                locs,
                hist,
                my_doors,
                metro_n,
                metro_ch,
                screening,
                if bcast { "ON" } else { "OFF" }
            ))
        }
        "list" => {
            let uuid = player_opt.unwrap_or(0);
            let w = lock(&s.world);
            let mut lines = Vec::new();
            if let Some(pd) = w.players.get(&uuid) {
                for entry in pd.locations.sorted() {
                    lines.push(format!(
                        "{}{}",
                        if entry.favorite { "* " } else { "" },
                        entry.format_short()
                    ));
                }
                for card in &pd.wallet.cards {
                    lines.push(format!("[wallet] {}", card.format_short()));
                }
            }
            for m in w.markers.values() {
                if m.can_access(uuid) {
                    lines.push(format!("[marker] {}", m.landing_entry().format_short()));
                }
            }
            if lines.is_empty() {
                Some("Tempad: no saved locations, wallet cards, or markers.".to_string())
            } else {
                Some(format!("Tempad locations: {}", lines.join(" | ")))
            }
        }
        "save" => {
            let Some(uuid) = player_opt else {
                return Some("Tempad: save requires a player.".to_string());
            };
            let Some(raw_name) = arg_string(cmd, "name") else {
                return Some("Tempad: missing <name:id>.".to_string());
            };
            let name = short_id(&raw_name).to_string();
            let (dim, pos, yaw, pitch) = player_pose(host, uuid)
                .unwrap_or_else(|| (host.dimension().to_string(), cmd.position, cmd.rotation[0], cmd.rotation[1]));
            let entry = LocationEntry::new(name.clone(), dim, pos, yaw, pitch, LocationSource::Saved);
            let short = entry.format_short();
            let mut w = lock(&s.world);
            match w.player_mut(uuid).locations.save(entry) {
                Ok(()) => {
                    let _ = w.player_mut(uuid).locations.pin(&name);
                    Some(format!("Tempad: saved & pinned {short}."))
                }
                Err(e) => Some(format!("Tempad: {e}")),
            }
        }
        "delete" => {
            let Some(uuid) = player_opt else {
                return Some("Tempad: delete requires a player.".to_string());
            };
            let Some(raw_name) = arg_string(cmd, "name") else {
                return Some("Tempad: missing <name:id>.".to_string());
            };
            let name = short_id(&raw_name);
            let mut w = lock(&s.world);
            match w.player_mut(uuid).locations.remove(name) {
                Some(e) => Some(format!("Tempad: deleted '{}'.", e.name)),
                None => Some(format!("Tempad: no saved location named '{}'.", name)),
            }
        }
        "pin" => {
            let Some(uuid) = player_opt else {
                return Some("Tempad: pin requires a player.".to_string());
            };
            let Some(raw_name) = arg_string(cmd, "name") else {
                return Some("Tempad: missing <name:id>.".to_string());
            };
            let name = short_id(&raw_name);
            let mut w = lock(&s.world);
            if w.player_mut(uuid).locations.pin(name) {
                Some(format!("Tempad: pinned '{}'.", name))
            } else {
                Some(format!("Tempad: no saved location named '{}'.", name))
            }
        }
        "favorite" => {
            let Some(uuid) = player_opt else {
                return Some("Tempad: favorite requires a player.".to_string());
            };
            let Some(raw_name) = arg_string(cmd, "name") else {
                return Some("Tempad: missing <name:id>.".to_string());
            };
            let name = short_id(&raw_name);
            let mut w = lock(&s.world);
            match w.player_mut(uuid).locations.toggle_favorite(name) {
                Some(true) => Some(format!("Tempad: favorited '{}'.", name)),
                Some(false) => Some(format!("Tempad: unfavorited '{}'.", name)),
                None => Some(format!("Tempad: no saved location named '{}'.", name)),
            }
        }
        "open" => {
            let Some(uuid) = player_opt else {
                return Some("Tempad: open requires a player.".to_string());
            };
            let Some(raw_name) = arg_string(cmd, "name") else {
                return Some("Tempad: missing <name:id>.".to_string());
            };
            let (dim, pos, yaw, _) = player_pose(host, uuid)
                .unwrap_or_else(|| (host.dimension().to_string(), cmd.position, cmd.rotation[0], cmd.rotation[1]));
            let res = {
                let mut w = lock(&s.world);
                let Some(dst) = w.resolve_location(uuid, &raw_name) else {
                    return Some(format!("Tempad: unknown location '{}'.", short_id(&raw_name)));
                };
                w.open_door(uuid, &dim, pos, yaw, &dst, false)
            };
            match res {
                Ok(door) => {
                    play_sound_at(host, &dim, door.src_pos, "minecraft:entity.enderman.teleport", 0.9, 1.0);
                    Some(format!(
                        "Tempad: opened Timedoor #{} to '{}' ({:.1}, {:.1}, {:.1}) for {}s.",
                        door.id,
                        door.label,
                        door.src_pos[0],
                        door.src_pos[1],
                        door.src_pos[2],
                        TIMEDOOR_TIME_IN_WORLD / 20
                    ))
                }
                Err(e) => Some(e.message().to_string()),
            }
        }
        "open_pos" => {
            let Some(uuid) = player_opt else {
                return Some("Tempad: open_pos requires a player.".to_string());
            };
            let (Some(x), Some(y), Some(z)) = (arg_int(cmd, "x"), arg_int(cmd, "y"), arg_int(cmd, "z")) else {
                return Some("Tempad: invalid coordinates.".to_string());
            };
            let (dim, pos, yaw, _) = player_pose(host, uuid)
                .unwrap_or_else(|| (host.dimension().to_string(), cmd.position, cmd.rotation[0], cmd.rotation[1]));
            let dst = LocationEntry::new(
                format!("{x},{y},{z}"),
                dim.clone(),
                [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5],
                yaw,
                0.0,
                LocationSource::Saved,
            );
            let res = lock(&s.world).open_door(uuid, &dim, pos, yaw, &dst, false);
            match res {
                Ok(door) => {
                    play_sound_at(host, &dim, door.src_pos, "minecraft:entity.enderman.teleport", 0.9, 1.0);
                    Some(format!("Tempad: opened Timedoor #{} to {}.", door.id, dst.format_short()))
                }
                Err(e) => Some(e.message().to_string()),
            }
        }
        "open_dim" => {
            let Some(uuid) = player_opt else {
                return Some("Tempad: open_dim requires a player.".to_string());
            };
            let (Some(raw_dim), Some(x), Some(y), Some(z)) = (
                arg_string(cmd, "dim"),
                arg_int(cmd, "x"),
                arg_int(cmd, "y"),
                arg_int(cmd, "z"),
            ) else {
                return Some("Tempad: invalid dimension or coordinates.".to_string());
            };
            let target_dim = normalize_dim(&raw_dim);
            let (dim, pos, yaw, _) = player_pose(host, uuid)
                .unwrap_or_else(|| (host.dimension().to_string(), cmd.position, cmd.rotation[0], cmd.rotation[1]));
            let dst = LocationEntry::new(
                format!("{target_dim} {x},{y},{z}"),
                target_dim,
                [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5],
                yaw,
                0.0,
                LocationSource::Saved,
            );
            let res = lock(&s.world).open_door(uuid, &dim, pos, yaw, &dst, false);
            match res {
                Ok(door) => {
                    play_sound_at(host, &dim, door.src_pos, "minecraft:entity.enderman.teleport", 0.9, 1.0);
                    Some(format!("Tempad: opened cross-dim Timedoor #{} to {}.", door.id, dst.format_short()))
                }
                Err(e) => Some(e.message().to_string()),
            }
        }
        "backtrack" => {
            let Some(uuid) = player_opt else {
                return Some("Tempad: backtrack requires a player.".to_string());
            };
            let (msg, tp) = perform_backtrack(s, uuid);
            if let Some((dim, pos, yaw, pitch)) = tp {
                if teleport_player(host, uuid, &dim, pos, yaw, pitch) {
                    play_sound_at(host, &dim, pos, "minecraft:entity.enderman.teleport", 0.9, 1.2);
                }
            }
            Some(msg)
        }
        "close" => {
            let Some(uuid) = player_opt else {
                return Some("Tempad: close requires a player.".to_string());
            };
            let (n, pending) = {
                let mut w = lock(&s.world);
                let n = w.close_player_doors(uuid);
                let pending = std::mem::take(&mut w.pending_block_props);
                (n, pending)
            };
            for (dim, pos, key, val) in pending {
                let _ = game::set_block_prop(host, &dim, pos, key, val);
            }
            Some(format!("Tempad: closed {n} Timedoor(s)."))
        }
        "marker" => {
            let Some(uuid) = player_opt else {
                return Some("Tempad: marker requires a player.".to_string());
            };
            let Some(raw_name) = arg_string(cmd, "name") else {
                return Some("Tempad: missing <name:id>.".to_string());
            };
            let new_name = short_id(&raw_name).to_string();
            let (dim, pos, _, _) = player_pose(host, uuid)
                .unwrap_or_else(|| (host.dimension().to_string(), cmd.position, 0.0, 0.0));
            let mut w = lock(&s.world);
            let nearest = w
                .markers
                .iter_mut()
                .filter(|((d, _), m)| d == &dim && m.can_access(uuid))
                .min_by(|((_, a), _), ((_, b), _)| {
                    let da = (f64::from(a[0]) - pos[0]).powi(2)
                        + (f64::from(a[1]) - pos[1]).powi(2)
                        + (f64::from(a[2]) - pos[2]).powi(2);
                    let db = (f64::from(b[0]) - pos[0]).powi(2)
                        + (f64::from(b[1]) - pos[1]).powi(2)
                        + (f64::from(b[2]) - pos[2]).powi(2);
                    da.total_cmp(&db)
                });
            match nearest {
                Some((_, m)) => {
                    m.name = new_name.clone();
                    Some(format!("Tempad: renamed marker at {},{},{} to '{}'.", m.pos[0], m.pos[1], m.pos[2], new_name))
                }
                None => Some("Tempad: no accessible marker found in this dimension.".to_string()),
            }
        }
        "offset" => {
            let Some(uuid) = player_opt else {
                return Some("Tempad: offset requires a player.".to_string());
            };
            let (Some(dx), Some(dy), Some(dz)) = (arg_int(cmd, "dx"), arg_int(cmd, "dy"), arg_int(cmd, "dz")) else {
                return Some("Tempad: invalid offset values.".to_string());
            };
            let clamped = clamp_offset([dx, dy, dz], MAX_OFFSET_TEMPAD);
            lock(&s.world).player_mut(uuid).offset = clamped;
            Some(format!(
                "Tempad: placement offset set to [{}, {}, {}] (clamped ±{}).",
                clamped[0], clamped[1], clamped[2], MAX_OFFSET_TEMPAD
            ))
        }
        "screening" => {
            let Some(uuid) = player_opt else {
                return Some("Tempad: screening requires a player.".to_string());
            };
            let Some(raw) = arg_string(cmd, "mode") else {
                return Some("Tempad: missing <mode:id> (off|whitelist|everyone).".to_string());
            };
            let Some(mode) = ScreeningMode::parse(short_id(&raw)) else {
                return Some("Tempad: mode must be off, whitelist, or everyone.".to_string());
            };
            lock(&s.world).player_mut(uuid).screening = mode;
            Some(format!("Tempad: screening mode set to {}.", mode.label()))
        }
        "broadcast" => {
            let Some(uuid) = player_opt else {
                return Some("Tempad: broadcast requires a player.".to_string());
            };
            let on = {
                let mut w = lock(&s.world);
                let pd = w.player_mut(uuid);
                pd.broadcasting = !pd.broadcasting;
                pd.broadcasting
            };
            Some(format!("Tempad: Location Broadcaster is now {}.", if on { "ON" } else { "OFF" }))
        }
        "tp_player" => {
            let Some(uuid) = player_opt else {
                return Some("Tempad: tp_player requires a player.".to_string());
            };
            let Some(raw_target) = arg_string(cmd, "target") else {
                return Some("Tempad: missing <target:id>.".to_string());
            };
            let needle = short_id(&raw_target).to_ascii_lowercase();
            let (dim, pos, yaw, _) = player_pose(host, uuid)
                .unwrap_or_else(|| (host.dimension().to_string(), cmd.position, cmd.rotation[0], cmd.rotation[1]));
            let found = {
                let w = lock(&s.world);
                let Some(pd) = w.players.get(&uuid) else {
                    return Some("Tempad: Player Teleport Upgrade required.".to_string());
                };
                if !pd.upgrades.contains(&UpgradeId::PlayerTeleport) {
                    return Some("Tempad: install Player Teleport Upgrade on a Workstation first.".to_string());
                }
                w.players
                    .iter()
                    .find(|&(&id, p)| id != uuid && p.broadcasting && p.name.to_ascii_lowercase() == needle)
                    .map(|(&id, p)| (id, p.name.clone()))
            };
            let Some((target_uuid, target_name)) = found else {
                return Some(format!("Tempad: no broadcasting player named '{}'.", needle));
            };
            let Some((tdim, tpos, tyaw, tpitch)) = player_pose(host, target_uuid) else {
                return Some(format!("Tempad: '{}' is not currently online.", target_name));
            };
            let dst = LocationEntry::new(target_name.clone(), tdim, tpos, tyaw, tpitch, LocationSource::Player);
            match lock(&s.world).open_door(uuid, &dim, pos, yaw, &dst, false) {
                Ok(door) => {
                    play_sound_at(host, &dim, door.src_pos, "minecraft:entity.enderman.teleport", 0.9, 1.0);
                    Some(format!("Tempad: opened Timedoor #{} to player '{}'.", door.id, target_name))
                }
                Err(e) => Some(e.message().to_string()),
            }
        }
        "charge" => {
            let Some(uuid) = player_opt else {
                return Some("Tempad: charge requires a player.".to_string());
            };
            let amount = arg_int(cmd, "amount").unwrap_or(0).max(0);
            let mut w = lock(&s.world);
            let added = w.player_mut(uuid).chronons.insert(amount);
            let store = w.effective_store(uuid);
            Some(format!("Tempad: added +{added} Ch ({}).", format_chronons(&store)))
        }
        _ => None,
    }
}

#[mod_api::horizon_mod]
impl Hooks for Tempad {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let s = &self.s;

        // Request portal particle key cleanly at registration time.
        let particle_key = r.particle_key("minecraft:portal");
        lock(&s.world).portal_particle = Some(particle_key);

        // Register Block Parts
        let k = r.block_key(BLOCK_CHRONOMARK);
        r.block_part(
            k,
            MarkerPart {
                s: s.clone(),
                is_chronomark: true,
            },
        );
        let k = r.block_key(BLOCK_TIMEDOOR_MARKER);
        r.block_part(
            k,
            MarkerPart {
                s: s.clone(),
                is_chronomark: false,
            },
        );
        let k = r.block_key(BLOCK_TIMEDOOR_PROJECTOR);
        r.block_part(k, ProjectorPart(s.clone()));
        let k = r.block_key(BLOCK_WORKSTATION);
        r.block_part(
            k,
            WorkstationPart {
                s: s.clone(),
                is_child: false,
            },
        );
        let k = r.block_key(BLOCK_WORKSTATION_CHILD);
        r.block_part(
            k,
            WorkstationPart {
                s: s.clone(),
                is_child: true,
            },
        );
        let k = r.block_key(BLOCK_METRONOME);
        r.block_part(k, MetronomePart(s.clone()));

        // Register Item Parts
        let k = r.item_key(ITEM_TEMPAD);
        r.item_part(k, TempadItemPart(s.clone()));
        let k = r.item_key(ITEM_LOCATION_CARD);
        r.item_part(k, LocationCardPart(s.clone()));
        let k = r.item_key(ITEM_CARD_WALLET);
        r.item_part(k, CardWalletPart(s.clone()));
        let k = r.item_key(ITEM_TIME_TWISTER);
        r.item_part(k, TimeTwisterPart(s.clone()));
        let k = r.item_key(ITEM_SCREENING_DEVICE);
        r.item_part(k, ScreeningDevicePart(s.clone()));
        let k = r.item_key(ITEM_LOCATION_BROADCASTER);
        r.item_part(k, BroadcasterPart(s.clone()));
        let k = r.item_key(ITEM_KNOWLEDGE_PROJECTOR);
        r.item_part(k, HandbookPart);

        for src in [
            ITEM_CHRONOMETER,
            ITEM_CHRONON_GENERATOR,
            ITEM_CREATIVE_CHRONOMETER,
            ITEM_CHRONON_CELL,
            ITEM_CHRONON_BATTERY,
        ] {
            let k = r.item_key(src);
            r.item_part(
                k,
                ChrononSourcePart {
                    s: s.clone(),
                    item_id: src,
                },
            );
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
        match run_command(&self.s, host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }

    fn entity_place(&self, host: &mut dyn ServerHost, event: &mut EntityPlaceEvent) -> Flow {
        let block_id = game::block_name(host, event.state.block());
        let owner = event.placer.and_then(|e| e.uuid(host)).unwrap_or(0);
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let dim = host.dimension().to_string();
        let mut w = lock(&self.s.world);
        match block_id.as_str() {
            BLOCK_CHRONOMARK => {
                w.markers.insert((dim.clone(), pos), AnchorMarker::new(dim, pos, owner, true));
            }
            BLOCK_TIMEDOOR_MARKER => {
                w.markers.insert((dim.clone(), pos), AnchorMarker::new(dim, pos, owner, false));
            }
            BLOCK_TIMEDOOR_PROJECTOR => {
                w.projectors.insert((dim.clone(), pos), ProjectorState::new(dim, pos, owner));
            }
            BLOCK_WORKSTATION => {
                let facing = host
                    .level(&dim)
                    .and_then(|l| l.block_property(host, pos, "facing"))
                    .unwrap_or_else(|| "north".to_string());
                let off = workstation_child_offset(&facing);
                let child_pos = [pos[0] + off[0], pos[1] + off[1], pos[2] + off[2]];
                w.workstations.insert((dim.clone(), pos), WorkstationState::default());
                w.workstation_children.insert((dim, child_pos), pos);
            }
            BLOCK_METRONOME => {
                w.metronomes.insert((dim.clone(), pos), MetronomeState::new(dim, pos, owner));
            }
            _ => {}
        }
        Flow::Continue
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        let block_id = game::block_name(host, event.state.block());
        let dim = host.dimension().to_string();
        let key = (dim, event.pos);
        let mut w = lock(&self.s.world);
        match block_id.as_str() {
            BLOCK_CHRONOMARK | BLOCK_TIMEDOOR_MARKER => {
                w.markers.remove(&key);
            }
            BLOCK_TIMEDOOR_PROJECTOR => {
                w.projectors.remove(&key);
            }
            BLOCK_WORKSTATION => {
                w.workstations.remove(&key);
                w.workstation_children
                    .retain(|(d, _), parent| !(d == &key.0 && *parent == key.1));
            }
            BLOCK_WORKSTATION_CHILD => {
                if let Some(parent) = w.workstation_children.remove(&key) {
                    w.workstations.remove(&(key.0, parent));
                }
            }
            BLOCK_METRONOME => {
                w.metronomes.remove(&key);
            }
            _ => {}
        }
        Flow::Continue
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            return;
        }
        self.tick_world(host);
    }
}

impl Tempad {
    fn tick_world(&self, host: &mut dyn ServerHost) {

        let (tick, particle_key, finished_ws, active_doors, player_ids, pending_props) = {
            let mut w = lock(&self.s.world);
            let (tick, finished_ws, doors) = w.tick_all();
            let pids: Vec<u128> = w.players.keys().copied().collect();
            let pending = std::mem::take(&mut w.pending_block_props);
            (tick, w.portal_particle, finished_ws, doors, pids, pending)
        };

        for (dim, pos, key, val) in pending_props {
            let _ = game::set_block_prop(host, &dim, pos, key, val);
        }

        // Notify completed workstation upgrades
        for (dim, pos, owner_opt, upgrade) in finished_ws {
            let at = [f64::from(pos[0]) + 0.5, f64::from(pos[1]) + 0.8, f64::from(pos[2]) + 0.5];
            let _ = game::set_block_prop(host, &dim, pos, "has_tape", "false");
            play_sound_at(host, &dim, at, "minecraft:entity.player.levelup", 0.7, 1.3);
            spawn_particles(host, &dim, particle_key, at, [0.25, 0.25, 0.25], 0.05, 12);
            if let Some(owner) = owner_opt {
                tell(host, owner, format!("Workstation: {} upgrade installed!", upgrade.label()));
            }
        }

        if active_doors.is_empty() {
            return;
        }

        // Spawn portal vortex rings every 4 ticks
        if tick % 4 == 0 {
            for d in &active_doors {
                spawn_portal_ring(host, &d.src_dim, particle_key, d.src_pos, d.ticks_left);
                spawn_portal_ring(host, &d.dst_dim, particle_key, d.dst_pos, d.ticks_left);
            }
        }

        // Check online players for portal entry (with re-entry cooldown + screening check)
        for pid in player_ids {
            let Some((pdim, ppos, pyaw, ppitch)) = player_pose(host, pid) else {
                continue;
            };
            let tp = {
                let mut w = lock(&self.s.world);
                let last_tp = w.players.get(&pid).map(|p| p.last_portal_tick).unwrap_or(0);
                if tick.saturating_sub(last_tp) < TIMEDOOR_REENTRY_COOLDOWN_TICKS {
                    None
                } else {
                    let mut hit: Option<(String, [f64; 3], f32)> = None;
                    for d in &active_doors {
                        if let Some((to_dim, to_pos, to_yaw)) = d.check_entry(&pdim, ppos) {
                            let allowed = w
                                .players
                                .get(&d.owner)
                                .map(|owner| owner.screening.allows(d.owner, pid, &owner.whitelist))
                                .unwrap_or(d.owner == pid);
                            if allowed {
                                hit = Some((to_dim.to_string(), to_pos, to_yaw));
                                break;
                            }
                        }
                    }
                    if let Some((to_dim, to_pos, to_yaw)) = hit {
                        let pd = w.player_mut(pid);
                        pd.history.push(LocationEntry::new(
                            format!("from {pdim}"),
                            pdim.clone(),
                            ppos,
                            pyaw,
                            ppitch,
                            LocationSource::Saved,
                        ));
                        pd.last_portal_tick = tick;
                        Some((to_dim, to_pos, to_yaw))
                    } else {
                        None
                    }
                }
            };
            if let Some((to_dim, to_pos, to_yaw)) = tp {
                if teleport_player(host, pid, &to_dim, to_pos, to_yaw, ppitch) {
                    play_sound_at(host, &to_dim, to_pos, "minecraft:entity.enderman.teleport", 0.9, 1.0);
                    spawn_particles(host, &to_dim, particle_key, to_pos, [0.4, 0.8, 0.4], 0.08, 16);
                }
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
        let entries = vec![ModEntry::new("tempad", Box::new(Tempad::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut cmds = Vec::new();
            let mut event = RegisterCommandsEvent { commands: &mut cmds };
            Tempad::default().register_commands(&mut host, &mut event);
            assert!(event.commands.len() >= 15);
            assert!(event.commands.iter().any(|c| c.usage == "tempad save <name:id>"));
            assert!(event.commands.iter().any(|c| c.usage == "tempad open_pos <x:integer> <y:integer> <z:integer>"));
            assert!(rules::is_valid_id("tempad"));
        });
    }

    #[test]
    fn command_syntax_uses_typed_args() {
        for usage in COMMANDS {
            for token in usage.split_whitespace() {
                if token.starts_with('<') && token.ends_with('>') {
                    let inner = &token[1..token.len() - 1];
                    assert!(
                        inner.ends_with(":id") || inner.ends_with(":integer"),
                        "unexpected command arg syntax: {usage}"
                    );
                }
            }
        }
    }

    #[test]
    fn world_state_save_open_and_close_door() {
        let mut w = WorldState::default();
        let owner = 42u128;
        let pd = w.player_mut(owner);
        assert_eq!(pd.chronons.current, TEMPAD_CAPACITY / 2);
        let home = LocationEntry::new(
            "home",
            "minecraft:overworld",
            [10.0, 64.0, 20.0],
            0.0,
            0.0,
            LocationSource::Saved,
        );
        pd.locations.save(home).unwrap();
        let target = w.resolve_location(owner, "tempad:home").unwrap();
        let door = w
            .open_door(owner, "minecraft:overworld", [0.0, 64.0, 0.0], 0.0, &target, false)
            .unwrap();
        assert_eq!(door.ticks_left, TIMEDOOR_TIME_IN_WORLD);
        assert_eq!(w.players[&owner].chronons.current, TEMPAD_CAPACITY / 2 - TIMEDOOR_COST_PER_DOOR);
        assert_eq!(w.close_player_doors(owner), 1);
        assert!(w.doors.is_empty());
    }

    #[test]
    fn fake_host_command_status_and_save() {
        let tempad = Tempad::default();
        let entries = vec![ModEntry::new("tempad", Box::new(Tempad::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let src = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };
            let inv_status = CommandInvocation::new(
                vec!["tempad".into(), "status".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let out = run_command(&tempad.s, &mut host, &src, &inv_status);
            assert!(out.unwrap().contains("Tempad server status"));

            let inv_help = CommandInvocation::new(
                vec!["tempad".into(), "help".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            assert!(run_command(&tempad.s, &mut host, &src, &inv_help)
                .unwrap()
                .contains("save <name:id>"));
        });
    }

    #[test]
    fn workstation_and_metronome_tick_through_world_state() {
        let mut w = WorldState::default();
        let owner = 7u128;
        w.player_mut(owner).chronons = ChrononStore::new(TEMPAD_CAPACITY);
        let mut m = MetronomeState::new("minecraft:overworld", [0, 64, 0], owner);
        m.boot_ticks_left = 0;
        m.chronons.insert(15);
        w.metronomes.insert(("minecraft:overworld".into(), [0, 64, 0]), m);

        let mut ws = WorkstationState::default();
        ws.dock(owner, BTreeSet::new());
        ws.start_install(UpgradeId::PlayerTeleport).unwrap();
        ws.download_ticks_left = 1;
        w.workstations.insert(("minecraft:overworld".into(), [1, 64, 0]), ws);

        let (tick, finished, _doors) = w.tick_all();
        assert_eq!(tick, 1);
        assert_eq!(finished.len(), 1);
        assert_eq!(finished[0].3, UpgradeId::PlayerTeleport);
        assert!(w.players[&7].upgrades.contains(&UpgradeId::PlayerTeleport));
        assert_eq!(w.players[&7].chronons.current, 15);
        assert!(w.workstations[&("minecraft:overworld".into(), [1, 64, 0])].installing.is_none());
    }

    #[test]
    fn world_state_door_expiry_and_close_clear_projector() {
        let mut w = WorldState::default();
        let owner = 11u128;
        let dim = "minecraft:overworld".to_string();
        let ppos = [2, 100, 3];
        let mut proj = ProjectorState::new(dim.clone(), ppos, owner);
        let card = LocationEntry::new("camp", dim.clone(), [10.0, 100.0, 10.0], 0.0, 0.0, LocationSource::Card);
        proj.load_card(card.clone()).unwrap();
        let mut door = ActiveTimedoor::new(1, owner, dim.clone(), [2.5, 101.0, 3.5], 0.0, &card, false);
        door.ticks_left = 1;
        proj.active_door_id = Some(1);
        w.projectors.insert((dim.clone(), ppos), proj);
        w.doors.push(door);

        let (_tick, _ws, doors) = w.tick_all();
        assert!(doors.is_empty());
        assert_eq!(w.projectors[&(dim.clone(), ppos)].active_door_id, None);
        assert!(w.pending_block_props.iter().any(|(d, p, k, v)| d == &dim && *p == ppos && *k == "triggered" && *v == "false"));

        // Verify close_player_doors also clears active_door_id and queues triggered=false
        w.pending_block_props.clear();
        let door2 = ActiveTimedoor::new(2, owner, dim.clone(), [2.5, 101.0, 3.5], 0.0, &card, false);
        w.doors.push(door2);
        w.projectors.get_mut(&(dim.clone(), ppos)).unwrap().active_door_id = Some(2);
        assert_eq!(w.close_player_doors(owner), 1);
        assert_eq!(w.projectors[&(dim.clone(), ppos)].active_door_id, None);
        assert_eq!(w.pending_block_props.len(), 1);
    }

    #[test]
    fn world_state_infinite_source_skips_metronome_drain() {
        let mut w = WorldState::default();
        let owner = 19u128;
        let pd = w.player_mut(owner);
        pd.has_infinite_source = true;
        pd.chronons = ChrononStore::new(TEMPAD_CAPACITY);
        let mut m = MetronomeState::new("minecraft:overworld", [0, 100, 0], owner);
        m.boot_ticks_left = 0;
        m.chronons.insert(500);
        w.metronomes.insert(("minecraft:overworld".into(), [0, 100, 0]), m);

        w.tick_all();
        assert_eq!(w.metronomes[&("minecraft:overworld".into(), [0, 100, 0])].chronons.current, 500);
    }

    #[test]
    fn world_state_workstation_child_resolves_parent() {
        let mut w = WorldState::default();
        let dim = "minecraft:overworld";
        let parent = [3, 100, 0];
        let child = [2, 100, 0];
        w.workstation_children.insert((dim.into(), child), parent);
        assert_eq!(w.resolve_workstation_pos(dim, child), parent);
        assert_eq!(w.resolve_workstation_pos(dim, [9, 100, 9]), [9, 100, 9]);
    }

    #[test]
    fn fake_host_command_favorite_offset_screening_broadcast_charge() {
        let tempad = Tempad::default();
        let entries = vec![ModEntry::new("tempad", Box::new(Tempad::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let src = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };
            let inv_missing = CommandInvocation::new(
                vec!["tempad".into(), "favorite".into()],
                vec![CommandArgument::new(
                    "name".into(),
                    CommandArgumentValue::String("home".into()),
                )],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(&tempad.s, &mut host, &src, &inv_missing)
                .unwrap()
                .contains("requires a player"));

            // Also verify direct WorldState favorite/pin/offset/screening flow
            {
                let mut w = lock(&tempad.s.world);
                let pd = w.player_mut(101);
                pd.locations
                    .save(LocationEntry::new("base", "minecraft:overworld", [1.0, 100.0, 2.0], 0.0, 0.0, LocationSource::Saved))
                    .unwrap();
                assert_eq!(pd.locations.toggle_favorite("base"), Some(true));
                assert!(pd.locations.pin("base"));
                pd.offset = clamp_offset([10, -2, 3], MAX_OFFSET_TEMPAD);
                assert_eq!(pd.offset, [5, -2, 3]);
                pd.screening = ScreeningMode::parse("whitelist").unwrap();
                assert_eq!(pd.screening, ScreeningMode::Whitelist);
            }
        });
    }
}
