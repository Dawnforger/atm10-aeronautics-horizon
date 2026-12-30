//! Thin Horizon host glue bridging pure-Rust Sable physics and Horizon 26.4.1 traits.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, OnceLock};

use mod_api::*;

use crate::physics::{self, JointKind, SubLevel, SubLevelBlock, SubLevelWorld, Vec3};
use crate::rules;

/// Persistent mod state shared between global hooks and commands.
#[derive(Default)]
pub struct State {
    pub world: Mutex<SubLevelWorld>,
    pub ticket_controller: OnceLock<TicketController>,
    /// Exact `(local_pos, entity_id)` display proxies per sub-level id.
    pub displays: Mutex<BTreeMap<u64, Vec<([i32; 3], u32)>>>,
    /// Last synced `(position, orientation)` per sub-level id to skip unchanged pose packets.
    pub last_synced_poses: Mutex<BTreeMap<u64, ([f64; 3], [f64; 4])>>,
    /// Sub-level ids for which display spawning has already been attempted.
    pub displays_attempted: Mutex<BTreeSet<u64>>,
    /// Currently registered Horizon chunk force-load tickets per sub-level id.
    pub forced_chunks: Mutex<BTreeMap<u64, (String, [i32; 2])>>,
}

/// Narrow host seam implemented by [`HorizonOps`] in production and a mock in unit tests.
pub(crate) trait WorldOps {
    fn dimension_id(&self, key: DimensionKey) -> String;
    fn has_level(&self, dim: &str) -> bool;
    fn read_block(&self, dim: &str, pos: [i32; 3]) -> Option<SubLevelBlock>;
    fn set_block(&mut self, dim: &str, pos: [i32; 3], name: &str) -> bool;
    fn spawn_display(
        &mut self,
        dim: &str,
        world_pos: [f64; 3],
        block_id: &str,
        tx: Transformation,
    ) -> Option<u32>;
    fn sync_display(&mut self, eid: u32, world_pos: [f64; 3], tx: Transformation);
    fn despawn_display(&mut self, eid: u32);
    fn set_forceload(
        &mut self,
        controller: Option<TicketController>,
        dim: &str,
        chunk_pos: [i32; 2],
        owner_id: u64,
        forced: bool,
    ) -> bool;
    fn write_snapshot(&mut self, bytes: &[u8]);
    fn read_snapshot(&mut self) -> Option<Vec<u8>>;
}

/// Production [`WorldOps`] adapter forwarding directly to Horizon's [`ServerHost`].
pub(crate) struct HorizonOps<'a> {
    host: &'a mut dyn ServerHost,
}

impl<'a> HorizonOps<'a> {
    pub(crate) fn new(host: &'a mut dyn ServerHost) -> Self {
        Self { host }
    }
}

impl WorldOps for HorizonOps<'_> {
    fn dimension_id(&self, key: DimensionKey) -> String {
        match key {
            DimensionKey::OVERWORLD => "minecraft:overworld".to_owned(),
            DimensionKey::NETHER => "minecraft:the_nether".to_owned(),
            DimensionKey::END => "minecraft:the_end".to_owned(),
            other => other
                .id(self.host)
                .unwrap_or_else(|| "minecraft:overworld".to_owned()),
        }
    }

    fn has_level(&self, dim: &str) -> bool {
        self.host.level(dim).is_some()
    }

    fn read_block(&self, dim: &str, pos: [i32; 3]) -> Option<SubLevelBlock> {
        let level = self.host.level(dim)?;
        let key = level.block(self.host, pos)?;
        let id = key.id(self.host);
        if rules::is_air_block(&id) {
            return None;
        }
        Some(SubLevelBlock::new(id))
    }

    fn set_block(&mut self, dim: &str, pos: [i32; 3], name: &str) -> bool {
        let Some(level) = self.host.level(dim) else {
            return false;
        };
        let Some(state) = self.host.block_state_id(name) else {
            return false;
        };
        level
            .set_block(
                self.host,
                pos,
                state,
                BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
            )
            .unwrap_or(false)
    }

    fn spawn_display(
        &mut self,
        dim: &str,
        world_pos: [f64; 3],
        block_id: &str,
        tx: Transformation,
    ) -> Option<u32> {
        let eid = self
            .host
            .summon(dim, "minecraft:block_display", world_pos, Compound::new())?;
        if let Some(ent) = self.host.entity(eid)
            && let Some(disp) = self.host.display(ent)
        {
            if let Some(state) = self.host.block_state_id(block_id) {
                let _ = disp.set_block_state(self.host, state);
            }
            let _ = disp.set_teleport_duration(self.host, 1);
            let _ = disp.set_transformation(self.host, tx);
            Some(eid)
        } else {
            if let Some(ent) = self.host.entity(eid) {
                let _ = ent.discard(self.host);
            }
            None
        }
    }

    fn sync_display(&mut self, eid: u32, world_pos: [f64; 3], tx: Transformation) {
        let Some(ent) = self.host.entity(eid) else {
            return;
        };
        let _ = ent.teleport_to(self.host, world_pos, None);
        if let Some(disp) = self.host.display(ent) {
            let _ = disp.set_transformation(self.host, tx);
        }
    }

    fn despawn_display(&mut self, eid: u32) {
        if let Some(ent) = self.host.entity(eid) {
            let _ = ent.discard(self.host);
        }
    }

    fn set_forceload(
        &mut self,
        controller: Option<TicketController>,
        dim: &str,
        chunk_pos: [i32; 2],
        owner_id: u64,
        forced: bool,
    ) -> bool {
        let Some(controller) = controller else {
            return false;
        };
        let Some(level) = self.host.level(dim) else {
            return false;
        };
        let Some(chunk) = level.chunk_ref(self.host, chunk_pos) else {
            return false;
        };
        chunk.set_mod_forced(
            self.host,
            controller,
            TicketOwner::Entity(owner_id as u128),
            forced,
            false,
        )
    }

    fn write_snapshot(&mut self, bytes: &[u8]) {
        if let Ok(path) = ConfigPath::new(rules::SNAPSHOT_FILE) {
            let _ = self.host.world_data_files().write(&path, bytes);
        }
    }

    fn read_snapshot(&mut self) -> Option<Vec<u8>> {
        let path = ConfigPath::new(rules::SNAPSHOT_FILE).ok()?;
        self.host.world_data_files().read(&path).ok()
    }
}

/// All registered `/sable` command usages (Horizon 26.4.1 `Command::new` syntax).
pub const COMMANDS: &[&str] = &[
    "sable paused [paused:boolean]",
    "sable info <sub_level:word>",
    "sable list",
    "sable name set <sub_level:word> <name:text>",
    "sable name get <sub_level:word>",
    "sable name clear <sub_level:word>",
    "sable remove <targets:word>",
    "sable teleport <targets:word> <destination:vec3_uncentered>",
    "sable assemble area <from:block_pos> <to:block_pos>",
    "sable assemble connected <from:block_pos> [capacity:integer]",
    "sable assemble sphere <radius:integer> <origin:block_pos>",
    "sable assemble cube <range:integer> <origin:block_pos>",
    "sable shatter area <from:block_pos> <to:block_pos>",
    "sable shatter connected <from:block_pos> [capacity:integer]",
    "sable shatter sphere <radius:integer> <origin:block_pos>",
    "sable shatter cube <range:integer> <origin:block_pos>",
    "sable shatter sub_level <sub_level:word>",
    "sable physics impulse linear global <sub_level:word> <impulse:vec3_uncentered>",
    "sable physics impulse linear local <sub_level:word> <impulse:vec3_uncentered>",
    "sable physics impulse angular global <sub_level:word> <impulse:vec3_uncentered>",
    "sable physics impulse angular local <sub_level:word> <impulse:vec3_uncentered>",
    "sable physics translation set <sub_level:word> <pos:vec3_uncentered>",
    "sable physics translation add global <sub_level:word> <delta:vec3_uncentered>",
    "sable physics translation add local <sub_level:word> <delta:vec3_uncentered>",
    "sable physics rotation set <sub_level:word> <rot:vec3_uncentered>",
    "sable physics rotation add <sub_level:word> <rot:vec3_uncentered>",
    "sable spawn block <block:id>",
    "sable spawn platform <size:integer> <block:id>",
    "sable spawn grid <side:integer> <block:id>",
    "sable spawn sphere <radius:integer> <block:id>",
    "sable spawn jenga <height:integer>",
    "sable spawn joint_test",
    "sable spawn clone <sub_level:word>",
    "sable forceload add <sub_level:word>",
    "sable forceload remove <sub_level:word>",
    "sable forceload query",
    "sable storage find_all_sub_levels",
    "sable storage find <name:text>",
    "sable storage prune_holding_chunks",
    "sable debug config substeps <substeps:integer>",
    "sable debug config min_island_size <size:integer>",
    "sable debug config solver_iterations <iterations:integer>",
    "sable debug config stabilization_iterations <iterations:integer>",
    "sable debug config pgs_iterations <iterations:integer>",
    "sable debug config contact_spring_natural_frequency <natural_frequency:number>",
    "sable debug config contact_spring_damping_ratio <damping_ratio:number>",
    "sable debug joint add <sub_level1:word> <sub_level2:word> fixed <pos1:vec3_uncentered> <pos2:vec3_uncentered>",
    "sable debug joint add <sub_level1:word> <sub_level2:word> rotary <pos1:vec3_uncentered> <pos2:vec3_uncentered> <axis1:vec3_uncentered> <axis2:vec3_uncentered>",
    "sable debug joint list",
];

fn display_transform_for_block(sl: &SubLevel, lpos: [i32; 3]) -> Transformation {
    let local_corner = Vec3::new(lpos[0] as f64, lpos[1] as f64, lpos[2] as f64);
    let rel = local_corner.sub(sl.mass_data.center_of_mass);
    let rotated = sl.orientation.rotate_vec(rel);
    Transformation {
        translation: rotated.to_f32_array(),
        left_rotation: sl.orientation.to_f32_array(),
        scale: [1.0, 1.0, 1.0],
        right_rotation: [0.0, 0.0, 0.0, 1.0],
    }
}

/// Spawns `minecraft:block_display` proxies for a sub-level (up to cap), recording exact voxel pairs.
pub(crate) fn spawn_displays(state: &State, ops: &mut dyn WorldOps, sl: &SubLevel) {
    despawn_displays(state, ops, sl.id);
    let mut entries = Vec::new();
    for (&lpos, blk) in sl
        .blocks
        .iter()
        .take(rules::MAX_DISPLAY_ENTITIES_PER_SUB_LEVEL)
    {
        let tx = display_transform_for_block(sl, lpos);
        if let Some(eid) = ops.spawn_display(&sl.dimension, sl.position.to_array(), &blk.block_id, tx)
        {
            entries.push((lpos, eid));
        }
    }
    if !entries.is_empty() {
        state.displays.lock().unwrap().insert(sl.id, entries);
    }
    state
        .last_synced_poses
        .lock()
        .unwrap()
        .insert(sl.id, (sl.position.to_array(), sl.orientation.to_array()));
    state.displays_attempted.lock().unwrap().insert(sl.id);
}

/// Updates existing `block_display` entities to match `sl`'s current physics pose.
pub(crate) fn sync_displays(state: &State, ops: &mut dyn WorldOps, sl: &SubLevel) {
    let entries: Vec<([i32; 3], u32)> = {
        let map = state.displays.lock().unwrap();
        let Some(list) = map.get(&sl.id) else {
            return;
        };
        list.clone()
    };
    let pos = sl.position.to_array();
    for (lpos, eid) in entries {
        let tx = display_transform_for_block(sl, lpos);
        ops.sync_display(eid, pos, tx);
    }
    state
        .last_synced_poses
        .lock()
        .unwrap()
        .insert(sl.id, (pos, sl.orientation.to_array()));
}

/// Updates displays only if the sub-level's pose changed since its last sync.
pub(crate) fn sync_displays_if_changed(state: &State, ops: &mut dyn WorldOps, sl: &SubLevel) {
    if !state.displays.lock().unwrap().contains_key(&sl.id) {
        return;
    }
    let cur_pos = sl.position.to_array();
    let cur_rot = sl.orientation.to_array();
    let changed = {
        let poses = state.last_synced_poses.lock().unwrap();
        match poses.get(&sl.id) {
            Some(&(lp, lr))
                if lp
                    .iter()
                    .zip(cur_pos.iter())
                    .all(|(a, b)| (a - b).abs() < 1e-6)
                    && lr
                        .iter()
                        .zip(cur_rot.iter())
                        .all(|(a, b)| (a - b).abs() < 1e-6) =>
            {
                false
            }
            _ => true,
        }
    };
    if changed {
        sync_displays(state, ops, sl);
    }
}

/// Lazily spawns visual displays once for sub-levels restored from disk.
pub(crate) fn ensure_displays(state: &State, ops: &mut dyn WorldOps, id: u64) {
    if state.displays.lock().unwrap().contains_key(&id) {
        return;
    }
    if state.displays_attempted.lock().unwrap().contains(&id) {
        return;
    }
    let sl_opt = state
        .world
        .lock()
        .unwrap()
        .sub_levels
        .get(&id)
        .filter(|sl| !sl.blocks.is_empty())
        .cloned();
    if let Some(sl) = sl_opt {
        spawn_displays(state, ops, &sl);
    }
}

/// Discards all `block_display` entities tracked for sub-level `id`.
pub(crate) fn despawn_displays(state: &State, ops: &mut dyn WorldOps, id: u64) {
    let entries = state.displays.lock().unwrap().remove(&id);
    if let Some(list) = entries {
        for (_, eid) in list {
            ops.despawn_display(eid);
        }
    }
    state.last_synced_poses.lock().unwrap().remove(&id);
    state.displays_attempted.lock().unwrap().remove(&id);
}

/// Clears all tracked display proxies, force-load tickets, and in-memory sub-levels.
pub(crate) fn shutdown(state: &State, ops: &mut dyn WorldOps) {
    save_world_state(state, ops);
    let ids: Vec<u64> = {
        let mut w = state.world.lock().unwrap();
        let ids: Vec<u64> = w.sub_levels.keys().copied().collect();
        for id in &ids {
            w.remove_sub_level(*id);
        }
        ids
    };
    for id in ids {
        release_forceload_ticket(state, ops, id);
        despawn_displays(state, ops, id);
    }
    state.displays.lock().unwrap().clear();
    state.last_synced_poses.lock().unwrap().clear();
    state.displays_attempted.lock().unwrap().clear();
    state.forced_chunks.lock().unwrap().clear();
}

/// Saves the current `SubLevelWorld` snapshot into the active world's `horizon-mod-data/sable/`.
pub(crate) fn save_world_state(state: &State, ops: &mut dyn WorldOps) {
    let encoded = state.world.lock().unwrap().encode_snapshot();
    ops.write_snapshot(encoded.as_bytes());
}

/// Loads the `SubLevelWorld` snapshot from the active world's `horizon-mod-data/sable/`, if any.
pub(crate) fn load_world_state(state: &State, ops: &mut dyn WorldOps) {
    let Some(bytes) = ops.read_snapshot() else {
        return;
    };
    let Ok(text) = std::str::from_utf8(&bytes) else {
        return;
    };
    if let Ok(decoded) = SubLevelWorld::decode_snapshot(text) {
        *state.world.lock().unwrap() = decoded;
        state.displays.lock().unwrap().clear();
        state.last_synced_poses.lock().unwrap().clear();
        state.displays_attempted.lock().unwrap().clear();
        state.forced_chunks.lock().unwrap().clear();
    }
}

/// Applies or removes a Horizon chunk force-load ticket for a sub-level's holding chunk.
fn set_forceload_ticket(
    state: &State,
    ops: &mut dyn WorldOps,
    sl: &mut SubLevel,
    forced: bool,
) -> bool {
    sl.forceloaded = forced;
    let controller = state.ticket_controller.get().copied();
    let target_chunk = sl.holding_chunk();
    if forced {
        let prev = state.forced_chunks.lock().unwrap().insert(
            sl.id,
            (sl.dimension.clone(), target_chunk),
        );
        if let Some((old_dim, old_chunk)) = prev
            && (old_dim != sl.dimension || old_chunk != target_chunk)
        {
            let _ = ops.set_forceload(controller, &old_dim, old_chunk, sl.id, false);
        }
        ops.set_forceload(controller, &sl.dimension, target_chunk, sl.id, true)
    } else {
        let prev = state.forced_chunks.lock().unwrap().remove(&sl.id);
        let (rel_dim, rel_chunk) = prev.unwrap_or_else(|| (sl.dimension.clone(), target_chunk));
        ops.set_forceload(controller, &rel_dim, rel_chunk, sl.id, false)
    }
}

/// Releases any active chunk force-load ticket tracked for sub-level `id`.
pub(crate) fn release_forceload_ticket(state: &State, ops: &mut dyn WorldOps, id: u64) {
    let prev = state.forced_chunks.lock().unwrap().remove(&id);
    if let Some((dim, chunk)) = prev {
        let controller = state.ticket_controller.get().copied();
        let _ = ops.set_forceload(controller, &dim, chunk, id, false);
    }
}

/// Keeps a forceloaded sub-level's Horizon chunk ticket aligned with its current holding chunk.
pub(crate) fn sync_forceload_ticket(state: &State, ops: &mut dyn WorldOps, sl: &SubLevel) {
    if !sl.forceloaded {
        return;
    }
    let cur = sl.holding_chunk();
    let prev = {
        let mut map = state.forced_chunks.lock().unwrap();
        match map.get(&sl.id) {
            Some((d, c)) if d == &sl.dimension && *c == cur => return,
            _ => map.insert(sl.id, (sl.dimension.clone(), cur)),
        }
    };
    let controller = state.ticket_controller.get().copied();
    if let Some((old_dim, old_chunk)) = prev {
        let _ = ops.set_forceload(controller, &old_dim, old_chunk, sl.id, false);
    }
    let _ = ops.set_forceload(controller, &sl.dimension, cur, sl.id, true);
}

/// Runs a parsed `/sable` command. Returns `None` if the root literal is not `sable`.
pub(crate) fn run_command_with_ops(
    state: &State,
    ops: &mut dyn WorldOps,
    _source: &CommandSource,
    cmd: &CommandInvocation,
) -> Option<String> {
    let words: Vec<&str> = cmd.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&rules::MOD_ID) {
        return None;
    }
    let dim = ops.dimension_id(cmd.dimension);
    let dim = dim.as_str();
    let origin = Vec3::from_array(cmd.position);

    let msg = match words.as_slice() {
        ["sable", "paused"] => {
            let mut w = state.world.lock().unwrap();
            if let Some(CommandArgumentValue::Boolean(b)) = cmd.argument("paused") {
                w.paused = *b;
                format!("Set physics paused to be {}", w.paused)
            } else {
                w.paused = !w.paused;
                format!("Toggled physics paused to be {}", w.paused)
            }
        }
        ["sable", "list"] | ["sable", "storage", "find_all_sub_levels"] => {
            let w = state.world.lock().unwrap();
            if w.sub_levels.is_empty() {
                "No sub-levels found".to_owned()
            } else {
                let mut lines = vec![format!("Found {} sub-levels:", w.sub_levels.len())];
                for sl in w.sub_levels.values() {
                    let label = sl.name.as_deref().unwrap_or("<unnamed>");
                    lines.push(format!(
                        "  #{} ({}) {} blocks @ {:.1}, {:.1}, {:.1} (mass {:.1})",
                        sl.id,
                        label,
                        sl.blocks.len(),
                        sl.position.x,
                        sl.position.y,
                        sl.position.z,
                        sl.mass_data.mass
                    ));
                }
                lines.join("\n")
            }
        }
        ["sable", "storage", "find"] => {
            let Some(CommandArgumentValue::String(name)) = cmd.argument("name") else {
                return Some("Missing name argument".to_owned());
            };
            let w = state.world.lock().unwrap();
            let matches: Vec<&SubLevel> = w
                .sub_levels
                .values()
                .filter(|s| s.name.as_deref().is_some_and(|n| n.contains(name.as_str())))
                .collect();
            if matches.is_empty() {
                format!("No sub-levels matching '{name}'")
            } else {
                let mut lines = vec![format!(
                    "Found {} sub-levels matching '{name}':",
                    matches.len()
                )];
                for sl in matches {
                    lines.push(format!(
                        "  #{} ({}) @ {:.1}, {:.1}, {:.1}",
                        sl.id,
                        sl.name.as_deref().unwrap_or("<unnamed>"),
                        sl.position.x,
                        sl.position.y,
                        sl.position.z
                    ));
                }
                lines.join("\n")
            }
        }
        ["sable", "storage", "prune_holding_chunks"] => {
            let empty_ids: Vec<u64> = {
                let w = state.world.lock().unwrap();
                w.sub_levels
                    .values()
                    .filter(|s| s.blocks.is_empty())
                    .map(|s| s.id)
                    .collect()
            };
            let pruned = state.world.lock().unwrap().prune_empty();
            for id in empty_ids {
                release_forceload_ticket(state, ops, id);
                despawn_displays(state, ops, id);
            }
            format!("Pruned {pruned} empty sub-level holding entries")
        }
        ["sable", "info"] => {
            let Some(target) = arg_str(cmd, "sub_level") else {
                return Some("Missing sub_level argument".to_owned());
            };
            let w = state.world.lock().unwrap();
            let ids = w.resolve_selector(&target, origin);
            if ids.is_empty() {
                "No sub-levels found".to_owned()
            } else {
                ids.iter()
                    .filter_map(|id| w.sub_levels.get(id).map(SubLevel::format_info))
                    .collect::<Vec<_>>()
                    .join("\n")
            }
        }
        ["sable", "name", "set"] => {
            let Some(target) = arg_str(cmd, "sub_level") else {
                return Some("Missing sub_level argument".to_owned());
            };
            let Some(name) = arg_str(cmd, "name") else {
                return Some("Missing name argument".to_owned());
            };
            let mut w = state.world.lock().unwrap();
            let ids = w.resolve_selector(&target, origin);
            if ids.is_empty() {
                return Some("No sub-levels found".to_owned());
            }
            for id in &ids {
                if let Some(sl) = w.sub_levels.get_mut(id) {
                    sl.name = Some(name.clone());
                }
            }
            if ids.len() == 1 {
                format!("Set name of sub-level to {name}")
            } else {
                format!("Set name of {} sub-levels to {name}", ids.len())
            }
        }
        ["sable", "name", "get"] => {
            let Some(target) = arg_str(cmd, "sub_level") else {
                return Some("Missing sub_level argument".to_owned());
            };
            let w = state.world.lock().unwrap();
            let ids = w.resolve_selector(&target, origin);
            let Some(&id) = ids.first() else {
                return Some("Cannot find sub-level".to_owned());
            };
            match w.sub_levels.get(&id).and_then(|s| s.name.as_deref()) {
                Some(name) => format!("Name of sub-level is {name}"),
                None => "Sub-level has no name".to_owned(),
            }
        }
        ["sable", "name", "clear"] => {
            let Some(target) = arg_str(cmd, "sub_level") else {
                return Some("Missing sub_level argument".to_owned());
            };
            let mut w = state.world.lock().unwrap();
            let ids = w.resolve_selector(&target, origin);
            if ids.is_empty() {
                return Some("No sub-levels found".to_owned());
            }
            for id in &ids {
                if let Some(sl) = w.sub_levels.get_mut(id) {
                    sl.name = None;
                }
            }
            if ids.len() == 1 {
                "Cleared name of sub-level".to_owned()
            } else {
                format!("Cleared name of {} sub-levels", ids.len())
            }
        }
        ["sable", "remove"] => {
            let Some(target) = arg_str(cmd, "targets") else {
                return Some("Missing targets argument".to_owned());
            };
            let removed_ids: Vec<u64> = {
                let mut w = state.world.lock().unwrap();
                let ids = w.resolve_selector(&target, origin);
                ids.into_iter()
                    .filter_map(|id| w.remove_sub_level(id).map(|_| id))
                    .collect()
            };
            if removed_ids.is_empty() {
                return Some("No sub-levels found".to_owned());
            }
            for &id in &removed_ids {
                release_forceload_ticket(state, ops, id);
                despawn_displays(state, ops, id);
            }
            if removed_ids.len() == 1 {
                "Removed 1 sub-level".to_owned()
            } else {
                format!("Removed {} sub-levels", removed_ids.len())
            }
        }
        ["sable", "teleport"] => {
            let Some(target) = arg_str(cmd, "targets") else {
                return Some("Missing targets argument".to_owned());
            };
            let Some(CommandArgumentValue::Vec3(dest)) = cmd.argument("destination") else {
                return Some("Missing destination argument".to_owned());
            };
            let dest_v = Vec3::from_array(*dest);
            let updated: Vec<SubLevel> = {
                let mut w = state.world.lock().unwrap();
                let ids = w.resolve_selector(&target, origin);
                if ids.is_empty() {
                    return Some("No sub-levels found".to_owned());
                }
                ids.into_iter()
                    .filter_map(|id| {
                        let sl = w.sub_levels.get_mut(&id)?;
                        sl.position = dest_v;
                        Some(sl.clone())
                    })
                    .collect()
            };
            for sl in &updated {
                sync_forceload_ticket(state, ops, sl);
                sync_displays(state, ops, sl);
            }
            format!(
                "Teleported {} sub-level(s) to {:.2}, {:.2}, {:.2}",
                updated.len(),
                dest[0],
                dest[1],
                dest[2]
            )
        }
        ["sable", "spawn", "block"] => {
            let block = arg_id(cmd, "block").unwrap_or_else(|| "minecraft:stone".to_owned());
            if rules::is_air_block(&block) {
                return Some("Cannot spawn air block sub-level".to_owned());
            }
            let sl = {
                let mut w = state.world.lock().unwrap();
                let mut blocks = BTreeMap::new();
                blocks.insert([0, 0, 0], SubLevelBlock::new(block.clone()));
                let id = w.insert_sub_level(dim, origin.add(Vec3::new(0.0, 2.0, 0.0)), blocks);
                if let Some(s) = w.sub_levels.get_mut(&id) {
                    s.floor_y = Some(origin.y);
                }
                w.sub_levels.get(&id).unwrap().clone()
            };
            spawn_displays(state, ops, &sl);
            format!("Spawned block sub-level #{} ({block})", sl.id)
        }
        ["sable", "spawn", "joint_test"] => {
            let (sl1, sl2, jid) = {
                let mut w = state.world.lock().unwrap();
                let id1 = w.spawn_platform(
                    dim,
                    origin.add(Vec3::new(0.0, 4.0, 0.0)),
                    2,
                    "minecraft:stone",
                );
                let id2 = w.spawn_platform(
                    dim,
                    origin.add(Vec3::new(2.0, 4.0, 0.0)),
                    2,
                    "minecraft:oak_planks",
                );
                if let Some(s) = w.sub_levels.get_mut(&id1) {
                    s.floor_y = Some(origin.y);
                    s.static_body = true;
                }
                if let Some(s) = w.sub_levels.get_mut(&id2) {
                    s.floor_y = Some(origin.y);
                }
                let jid = w
                    .add_joint(
                        id1,
                        Some(id2),
                        Vec3::new(2.0, 0.5, 1.0),
                        Vec3::new(0.0, 0.5, 1.0),
                        JointKind::Rotary {
                            axis1: Vec3::new(0.0, 0.0, 1.0),
                            axis2: Vec3::new(0.0, 0.0, 1.0),
                        },
                    )
                    .unwrap_or(0);
                (
                    w.sub_levels.get(&id1).unwrap().clone(),
                    w.sub_levels.get(&id2).unwrap().clone(),
                    jid,
                )
            };
            spawn_displays(state, ops, &sl1);
            spawn_displays(state, ops, &sl2);
            format!(
                "Spawned joint test sub-levels #{} and #{} with rotary joint #{jid}",
                sl1.id, sl2.id
            )
        }
        ["sable", "spawn", "platform"] => {
            let Some(CommandArgumentValue::Integer(size)) = cmd.argument("size") else {
                return Some("Missing size argument".to_owned());
            };
            let block = arg_id(cmd, "block").unwrap_or_else(|| "minecraft:oak_planks".to_owned());
            if rules::is_air_block(&block) {
                return Some("Cannot spawn air block sub-level".to_owned());
            }
            let sl = {
                let mut w = state.world.lock().unwrap();
                let id = w.spawn_platform(dim, origin.add(Vec3::new(0.0, 2.0, 0.0)), *size, &block);
                if let Some(s) = w.sub_levels.get_mut(&id) {
                    s.floor_y = Some(origin.y);
                }
                w.sub_levels.get(&id).unwrap().clone()
            };
            spawn_displays(state, ops, &sl);
            format!(
                "Spawned platform sub-level #{} ({} blocks of {block})",
                sl.id,
                sl.blocks.len()
            )
        }
        ["sable", "spawn", "grid"] => {
            let Some(CommandArgumentValue::Integer(side)) = cmd.argument("side") else {
                return Some("Missing side argument".to_owned());
            };
            let block = arg_id(cmd, "block").unwrap_or_else(|| "minecraft:stone".to_owned());
            if rules::is_air_block(&block) {
                return Some("Cannot spawn air block sub-level".to_owned());
            }
            let sl = {
                let mut w = state.world.lock().unwrap();
                let id = w.spawn_cube(dim, origin.add(Vec3::new(0.0, 2.0, 0.0)), *side, &block);
                if let Some(s) = w.sub_levels.get_mut(&id) {
                    s.floor_y = Some(origin.y);
                }
                w.sub_levels.get(&id).unwrap().clone()
            };
            spawn_displays(state, ops, &sl);
            format!(
                "Spawned grid sub-level #{} ({} blocks of {block})",
                sl.id,
                sl.blocks.len()
            )
        }
        ["sable", "spawn", "sphere"] => {
            let Some(CommandArgumentValue::Integer(radius)) = cmd.argument("radius") else {
                return Some("Missing radius argument".to_owned());
            };
            let block = arg_id(cmd, "block").unwrap_or_else(|| "minecraft:slime_block".to_owned());
            if rules::is_air_block(&block) {
                return Some("Cannot spawn air block sub-level".to_owned());
            }
            let sl = {
                let mut w = state.world.lock().unwrap();
                let id = w.spawn_sphere(
                    dim,
                    origin.add(Vec3::new(0.0, *radius as f64 + 2.0, 0.0)),
                    *radius,
                    &block,
                );
                if let Some(s) = w.sub_levels.get_mut(&id) {
                    s.floor_y = Some(origin.y);
                }
                w.sub_levels.get(&id).unwrap().clone()
            };
            spawn_displays(state, ops, &sl);
            format!(
                "Spawned sphere sub-level #{} ({} blocks of {block})",
                sl.id,
                sl.blocks.len()
            )
        }
        ["sable", "spawn", "jenga"] => {
            let Some(CommandArgumentValue::Integer(height)) = cmd.argument("height") else {
                return Some("Missing height argument".to_owned());
            };
            let spawned: Vec<SubLevel> = {
                let mut w = state.world.lock().unwrap();
                let ids = w.spawn_jenga(dim, origin, *height);
                ids.into_iter()
                    .filter_map(|id| w.sub_levels.get(&id).cloned())
                    .collect()
            };
            for sl in &spawned {
                spawn_displays(state, ops, sl);
            }
            format!("Spawned jenga tower ({} sub-levels)", spawned.len())
        }
        ["sable", "spawn", "clone"] => {
            let Some(target) = arg_str(cmd, "sub_level") else {
                return Some("Missing sub_level argument".to_owned());
            };
            let cloned = {
                let mut w = state.world.lock().unwrap();
                let ids = w.resolve_selector(&target, origin);
                let Some(&src_id) = ids.first() else {
                    return Some("Cannot find sub-level".to_owned());
                };
                w.clone_sub_level(src_id, Vec3::new(0.0, 2.0, 0.0))
                    .and_then(|id| w.sub_levels.get(&id).cloned())
            };
            match cloned {
                Some(sl) => {
                    spawn_displays(state, ops, &sl);
                    format!("Cloned sub-level as #{}", sl.id)
                }
                None => "Cannot find sub-level".to_owned(),
            }
        }
        ["sable", "assemble", "area"] | ["sable", "shatter", "area"] => {
            let shatter = words[1] == "shatter";
            let Some(CommandArgumentValue::BlockPos(from)) = cmd.argument("from") else {
                return Some("Missing from argument".to_owned());
            };
            let Some(CommandArgumentValue::BlockPos(to)) = cmd.argument("to") else {
                return Some("Missing to argument".to_owned());
            };
            assemble_area_cmd(state, ops, dim, *from, *to, shatter)
        }
        ["sable", "assemble", "cube"] | ["sable", "shatter", "cube"] => {
            let shatter = words[1] == "shatter";
            let Some(CommandArgumentValue::Integer(range)) = cmd.argument("range") else {
                return Some("Missing range argument".to_owned());
            };
            let Some(CommandArgumentValue::BlockPos(o)) = cmd.argument("origin") else {
                return Some("Missing origin argument".to_owned());
            };
            let r = (*range).clamp(0, rules::MAX_COMMAND_RADIUS);
            assemble_area_cmd(
                state,
                ops,
                dim,
                [o[0] - r, o[1] - r, o[2] - r],
                [o[0] + r, o[1] + r, o[2] + r],
                shatter,
            )
        }
        ["sable", "assemble", "sphere"] | ["sable", "shatter", "sphere"] => {
            let shatter = words[1] == "shatter";
            let Some(CommandArgumentValue::Integer(radius)) = cmd.argument("radius") else {
                return Some("Missing radius argument".to_owned());
            };
            let Some(CommandArgumentValue::BlockPos(o)) = cmd.argument("origin") else {
                return Some("Missing origin argument".to_owned());
            };
            assemble_sphere_cmd(state, ops, dim, *o, (*radius).clamp(1, 32), shatter)
        }
        ["sable", "assemble", "connected"] | ["sable", "shatter", "connected"] => {
            let shatter = words[1] == "shatter";
            let Some(CommandArgumentValue::BlockPos(from)) = cmd.argument("from") else {
                return Some("Missing from argument".to_owned());
            };
            let cap = match cmd.argument("capacity") {
                Some(CommandArgumentValue::Integer(c)) => (*c).max(1) as usize,
                _ => rules::COMMAND_MAX_ASSEMBLY_BLOCKS,
            }
            .min(rules::COMMAND_MAX_ASSEMBLY_BLOCKS);
            assemble_connected_cmd(state, ops, dim, *from, cap, shatter)
        }
        ["sable", "shatter", "sub_level"] => {
            let Some(target) = arg_str(cmd, "sub_level") else {
                return Some("Missing sub_level argument".to_owned());
            };
            let (old_id, res) = {
                let mut w = state.world.lock().unwrap();
                let ids = w.resolve_selector(&target, origin);
                let Some(&id) = ids.first() else {
                    return Some("Cannot find sub-level".to_owned());
                };
                let res = w.shatter_sub_level(id).map(|new_ids| {
                    new_ids
                        .into_iter()
                        .filter_map(|nid| w.sub_levels.get(&nid).cloned())
                        .collect::<Vec<_>>()
                });
                (id, res)
            };
            match res {
                Ok(new_sls) => {
                    release_forceload_ticket(state, ops, old_id);
                    despawn_displays(state, ops, old_id);
                    for sl in &new_sls {
                        spawn_displays(state, ops, sl);
                    }
                    format!("Shattered sub-level into {} new sub-levels", new_sls.len())
                }
                Err(e) => e,
            }
        }
        ["sable", "physics", "impulse", mode @ ("linear" | "angular"), frame @ ("global" | "local")] =>
        {
            let Some(target) = arg_str(cmd, "sub_level") else {
                return Some("Missing sub_level argument".to_owned());
            };
            let Some(CommandArgumentValue::Vec3(imp)) = cmd.argument("impulse") else {
                return Some("Missing impulse argument".to_owned());
            };
            let imp_v = Vec3::from_array(*imp);
            let local = *frame == "local";
            let mut w = state.world.lock().unwrap();
            let ids = w.resolve_selector(&target, origin);
            if ids.is_empty() {
                return Some("No sub-levels found".to_owned());
            }
            for id in &ids {
                if let Some(sl) = w.sub_levels.get_mut(id) {
                    if *mode == "linear" {
                        sl.apply_linear_impulse(imp_v, local);
                    } else {
                        sl.apply_angular_impulse(imp_v, local);
                    }
                }
            }
            format!(
                "Applied ({:.2}, {:.2}, {:.2}) {mode} impulse to {frame} of {} sub-level(s)",
                imp[0],
                imp[1],
                imp[2],
                ids.len()
            )
        }
        ["sable", "physics", "translation", "set"] => {
            let Some(target) = arg_str(cmd, "sub_level") else {
                return Some("Missing sub_level argument".to_owned());
            };
            let Some(CommandArgumentValue::Vec3(pos)) = cmd.argument("pos") else {
                return Some("Missing pos argument".to_owned());
            };
            let updated: Vec<SubLevel> = {
                let mut w = state.world.lock().unwrap();
                let ids = w.resolve_selector(&target, origin);
                if ids.is_empty() {
                    return Some("No sub-levels found".to_owned());
                }
                ids.into_iter()
                    .filter_map(|id| {
                        let sl = w.sub_levels.get_mut(&id)?;
                        sl.position = Vec3::from_array(*pos);
                        Some(sl.clone())
                    })
                    .collect()
            };
            for sl in &updated {
                sync_forceload_ticket(state, ops, sl);
                sync_displays(state, ops, sl);
            }
            format!(
                "Set translation of {} sub-level(s) to ({:.2}, {:.2}, {:.2})",
                updated.len(),
                pos[0],
                pos[1],
                pos[2]
            )
        }
        ["sable", "physics", "translation", "add", frame @ ("global" | "local")] => {
            let Some(target) = arg_str(cmd, "sub_level") else {
                return Some("Missing sub_level argument".to_owned());
            };
            let Some(CommandArgumentValue::Vec3(delta)) = cmd.argument("delta") else {
                return Some("Missing delta argument".to_owned());
            };
            let d = Vec3::from_array(*delta);
            let updated: Vec<SubLevel> = {
                let mut w = state.world.lock().unwrap();
                let ids = w.resolve_selector(&target, origin);
                if ids.is_empty() {
                    return Some("No sub-levels found".to_owned());
                }
                ids.into_iter()
                    .filter_map(|id| {
                        let sl = w.sub_levels.get_mut(&id)?;
                        let world_d = if *frame == "local" {
                            sl.orientation.rotate_vec(d)
                        } else {
                            d
                        };
                        sl.position = sl.position.add(world_d);
                        Some(sl.clone())
                    })
                    .collect()
            };
            for sl in &updated {
                sync_forceload_ticket(state, ops, sl);
                sync_displays(state, ops, sl);
            }
            format!(
                "Added ({:.2}, {:.2}, {:.2}) translation to {frame} of {} sub-level(s)",
                delta[0],
                delta[1],
                delta[2],
                updated.len()
            )
        }
        ["sable", "physics", "rotation", op @ ("set" | "add")] => {
            let Some(target) = arg_str(cmd, "sub_level") else {
                return Some("Missing sub_level argument".to_owned());
            };
            let Some(CommandArgumentValue::Vec3(rot)) = cmd.argument("rot") else {
                return Some("Missing rot argument".to_owned());
            };
            let q = physics::Quat::from_euler_deg(Vec3::from_array(*rot));
            let updated: Vec<SubLevel> = {
                let mut w = state.world.lock().unwrap();
                let ids = w.resolve_selector(&target, origin);
                if ids.is_empty() {
                    return Some("No sub-levels found".to_owned());
                }
                ids.into_iter()
                    .filter_map(|id| {
                        let sl = w.sub_levels.get_mut(&id)?;
                        sl.orientation = if *op == "set" {
                            q
                        } else {
                            sl.orientation.mul(q).normalized()
                        };
                        Some(sl.clone())
                    })
                    .collect()
            };
            for sl in &updated {
                sync_displays(state, ops, sl);
            }
            format!("Updated rotation ({op}) of {} sub-level(s)", updated.len())
        }
        ["sable", "forceload", op @ ("add" | "remove")] => {
            let Some(target) = arg_str(cmd, "sub_level") else {
                return Some("Missing sub_level argument".to_owned());
            };
            let forced = *op == "add";
            let mut w = state.world.lock().unwrap();
            let ids = w.resolve_selector(&target, origin);
            if ids.is_empty() {
                return Some("No sub-levels found".to_owned());
            }
            for id in &ids {
                if let Some(sl) = w.sub_levels.get_mut(id) {
                    let _ = set_forceload_ticket(state, ops, sl, forced);
                }
            }
            if forced {
                format!("Added force-loading tickets for {} sub-level(s)", ids.len())
            } else {
                format!(
                    "Removed force-loading tickets for {} sub-level(s)",
                    ids.len()
                )
            }
        }
        ["sable", "forceload", "query"] => {
            let w = state.world.lock().unwrap();
            let forced: Vec<&SubLevel> = w
                .sub_levels
                .values()
                .filter(|s| s.forceloaded && s.dimension == dim)
                .collect();
            if forced.is_empty() {
                format!("No force-loading tickets were found in {dim}")
            } else {
                let mut lines = vec![format!(
                    "{} force-loading ticket(s) were found for {} sub-level(s) in {dim}:",
                    forced.len(),
                    forced.len()
                )];
                for sl in forced {
                    let c = sl.holding_chunk();
                    lines.push(format!(
                        "  #{} ({}) -> chunk [{}, {}]",
                        sl.id,
                        sl.name.as_deref().unwrap_or("<unnamed>"),
                        c[0],
                        c[1]
                    ));
                }
                lines.join("\n")
            }
        }
        ["sable", "debug", "config", key] => apply_config_cmd(state, key, cmd),
        ["sable", "debug", "joint", "list"] => {
            let w = state.world.lock().unwrap();
            if w.joints.is_empty() {
                "No active joints".to_owned()
            } else {
                let mut lines = vec![format!("{} joint(s):", w.joints.len())];
                for j in w.joints.values() {
                    let b2 = j.body2.map_or("world".to_owned(), |id| format!("#{id}"));
                    lines.push(format!("  J#{} #{} <-> {b2} ({:?})", j.id, j.body1, j.kind));
                }
                lines.join("\n")
            }
        }
        ["sable", "debug", "joint", "add", kind_str @ ("fixed" | "rotary")] => {
            let (Some(t1), Some(t2)) = (arg_str(cmd, "sub_level1"), arg_str(cmd, "sub_level2"))
            else {
                return Some("Missing sub-level arguments".to_owned());
            };
            let (Some(CommandArgumentValue::Vec3(p1)), Some(CommandArgumentValue::Vec3(p2))) =
                (cmd.argument("pos1"), cmd.argument("pos2"))
            else {
                return Some("Missing joint position arguments".to_owned());
            };
            let kind = if *kind_str == "rotary" {
                let a1 = match cmd.argument("axis1") {
                    Some(CommandArgumentValue::Vec3(v)) => Vec3::from_array(*v),
                    _ => Vec3::UNIT_Y,
                };
                let a2 = match cmd.argument("axis2") {
                    Some(CommandArgumentValue::Vec3(v)) => Vec3::from_array(*v),
                    _ => Vec3::UNIT_Y,
                };
                JointKind::Rotary {
                    axis1: a1,
                    axis2: a2,
                }
            } else {
                JointKind::Fixed
            };
            let mut w = state.world.lock().unwrap();
            let Some(&id1) = w.resolve_selector(&t1, origin).first() else {
                return Some("Failed to find sub-level for joint".to_owned());
            };
            let body2 = if t2 == "world" {
                None
            } else {
                let Some(&id2) = w.resolve_selector(&t2, origin).first() else {
                    return Some("Failed to find sub-level for joint".to_owned());
                };
                Some(id2)
            };
            match w.add_joint(id1, body2, Vec3::from_array(*p1), Vec3::from_array(*p2), kind) {
                Ok(jid) => format!("Successfully created {kind_str} joint #{jid}"),
                Err(e) => e,
            }
        }
        _ => return None,
    };

    Some(msg)
}

/// Runs a parsed `/sable` command directly against a Horizon [`ServerHost`].
pub fn run_command(
    state: &State,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    cmd: &CommandInvocation,
) -> Option<String> {
    let mut ops = HorizonOps::new(host);
    run_command_with_ops(state, &mut ops, source, cmd)
}

fn apply_config_cmd(state: &State, key: &str, cmd: &CommandInvocation) -> String {
    let mut w = state.world.lock().unwrap();
    match key {
        "substeps" => {
            if let Some(CommandArgumentValue::Integer(v)) = cmd.argument("substeps") {
                let got = w.config.set_substeps(*v);
                format!("Set substeps_per_tick = {got}")
            } else {
                "Missing substeps integer".to_owned()
            }
        }
        "min_island_size" => {
            if let Some(CommandArgumentValue::Integer(v)) = cmd.argument("size") {
                let got = w.config.set_min_island_size(*v);
                format!("Set min_island_size = {got}")
            } else {
                "Missing size integer".to_owned()
            }
        }
        "solver_iterations" => {
            if let Some(CommandArgumentValue::Integer(v)) = cmd.argument("iterations") {
                let got = w.config.set_solver_iterations(*v);
                format!("Set solver_iterations = {got}")
            } else {
                "Missing iterations integer".to_owned()
            }
        }
        "stabilization_iterations" => {
            if let Some(CommandArgumentValue::Integer(v)) = cmd.argument("iterations") {
                let got = w.config.set_stabilization_iterations(*v);
                format!("Set stabilization_iterations = {got}")
            } else {
                "Missing iterations integer".to_owned()
            }
        }
        "pgs_iterations" => {
            if let Some(CommandArgumentValue::Integer(v)) = cmd.argument("iterations") {
                let got = w.config.set_pgs_iterations(*v);
                format!("Set pgs_iterations = {got}")
            } else {
                "Missing iterations integer".to_owned()
            }
        }
        "contact_spring_natural_frequency" => {
            if let Some(CommandArgumentValue::Number(v)) = cmd.argument("natural_frequency") {
                match w.config.set_contact_spring_natural_frequency(*v) {
                    Some(got) => format!("Set contact_spring_natural_frequency = {got:.2}"),
                    None => "Invalid natural_frequency value".to_owned(),
                }
            } else {
                "Missing natural_frequency number".to_owned()
            }
        }
        "contact_spring_damping_ratio" => {
            if let Some(CommandArgumentValue::Number(v)) = cmd.argument("damping_ratio") {
                match w.config.set_contact_spring_damping_ratio(*v) {
                    Some(got) => format!("Set contact_spring_damping_ratio = {got:.2}"),
                    None => "Invalid damping_ratio value".to_owned(),
                }
            } else {
                "Missing damping_ratio number".to_owned()
            }
        }
        _ => format!("Unknown config key: {key}"),
    }
}

fn assemble_area_cmd(
    state: &State,
    ops: &mut dyn WorldOps,
    dim: &str,
    from: [i32; 3],
    to: [i32; 3],
    shatter: bool,
) -> String {
    let max_blocks = state.world.lock().unwrap().config.max_assembly_blocks;
    if let Err(e) = rules::validate_region_volume(from, to, max_blocks) {
        return e;
    }
    if !ops.has_level(dim) {
        return "Couldn't find sub-level container for this level!".to_owned();
    }
    let min = [from[0].min(to[0]), from[1].min(to[1]), from[2].min(to[2])];
    let max = [from[0].max(to[0]), from[1].max(to[1]), from[2].max(to[2])];

    let mut blocks = BTreeMap::new();
    let mut world_positions = Vec::new();
    for x in min[0]..=max[0] {
        for y in min[1]..=max[1] {
            for z in min[2]..=max[2] {
                let wp = [x, y, z];
                if let Some(blk) = ops.read_block(dim, wp) {
                    blocks.insert([x - min[0], y - min[1], z - min[2]], blk);
                    world_positions.push(wp);
                }
            }
        }
    }
    if blocks.is_empty() {
        return if shatter {
            "Couldn't shatter into sub-levels, no valid blocks found".to_owned()
        } else {
            "Couldn't assemble sub-level, no valid blocks found".to_owned()
        };
    }

    for wp in &world_positions {
        let _ = ops.set_block(dim, *wp, "minecraft:air");
    }

    let count = blocks.len();
    let com = physics::compute_mass_data(&blocks).center_of_mass;
    let center = Vec3::new(
        min[0] as f64 + com.x,
        min[1] as f64 + com.y,
        min[2] as f64 + com.z,
    );

    if shatter {
        let created: Vec<SubLevel> = {
            let mut w = state.world.lock().unwrap();
            blocks
                .into_iter()
                .map(|(lpos, blk)| {
                    let mut single = BTreeMap::new();
                    single.insert([0, 0, 0], blk);
                    let wp = Vec3::new(
                        (min[0] + lpos[0]) as f64 + 0.5,
                        (min[1] + lpos[1]) as f64 + 0.5,
                        (min[2] + lpos[2]) as f64 + 0.5,
                    );
                    let id = w.insert_sub_level(dim, wp, single);
                    if let Some(sl) = w.sub_levels.get_mut(&id) {
                        sl.floor_y = Some(min[1] as f64);
                    }
                    w.sub_levels.get(&id).unwrap().clone()
                })
                .collect()
        };
        for sl in &created {
            spawn_displays(state, ops, sl);
        }
        format!(
            "Shattered a region {count} blocks into {} new sub-levels",
            created.len()
        )
    } else {
        let sl = {
            let mut w = state.world.lock().unwrap();
            let id = w.insert_sub_level(dim, center, blocks);
            if let Some(s) = w.sub_levels.get_mut(&id) {
                s.floor_y = Some(min[1] as f64);
            }
            w.sub_levels.get(&id).unwrap().clone()
        };
        spawn_displays(state, ops, &sl);
        format!("Assembled a region {count} blocks to sub-level #{}", sl.id)
    }
}

fn assemble_sphere_cmd(
    state: &State,
    ops: &mut dyn WorldOps,
    dim: &str,
    origin: [i32; 3],
    radius: i32,
    shatter: bool,
) -> String {
    if !ops.has_level(dim) {
        return "Couldn't find sub-level container for this level!".to_owned();
    }
    let r2 = radius * radius;
    let mut blocks = BTreeMap::new();
    let mut world_positions = Vec::new();
    for dx in -radius..=radius {
        for dy in -radius..=radius {
            for dz in -radius..=radius {
                if dx * dx + dy * dy + dz * dz <= r2 {
                    let wp = [origin[0] + dx, origin[1] + dy, origin[2] + dz];
                    if let Some(blk) = ops.read_block(dim, wp) {
                        blocks.insert([dx, dy, dz], blk);
                        world_positions.push(wp);
                    }
                }
            }
        }
    }
    if blocks.is_empty() {
        return if shatter {
            "Couldn't shatter into sub-levels, no valid blocks found".to_owned()
        } else {
            "Couldn't assemble sub-level, no valid blocks found".to_owned()
        };
    }
    for wp in &world_positions {
        let _ = ops.set_block(dim, *wp, "minecraft:air");
    }
    let count = blocks.len();
    if shatter {
        let created: Vec<SubLevel> = {
            let mut w = state.world.lock().unwrap();
            blocks
                .into_iter()
                .map(|(lpos, blk)| {
                    let mut single = BTreeMap::new();
                    single.insert([0, 0, 0], blk);
                    let wp = Vec3::new(
                        (origin[0] + lpos[0]) as f64 + 0.5,
                        (origin[1] + lpos[1]) as f64 + 0.5,
                        (origin[2] + lpos[2]) as f64 + 0.5,
                    );
                    let id = w.insert_sub_level(dim, wp, single);
                    if let Some(sl) = w.sub_levels.get_mut(&id) {
                        sl.floor_y = Some((origin[1] - radius) as f64);
                    }
                    w.sub_levels.get(&id).unwrap().clone()
                })
                .collect()
        };
        for sl in &created {
            spawn_displays(state, ops, sl);
        }
        format!(
            "Shattered a radius with {count} blocks into {} new sub-levels",
            created.len()
        )
    } else {
        let sl = {
            let mut w = state.world.lock().unwrap();
            let com = physics::compute_mass_data(&blocks).center_of_mass;
            let center = Vec3::new(
                origin[0] as f64 + com.x,
                origin[1] as f64 + com.y,
                origin[2] as f64 + com.z,
            );
            let id = w.insert_sub_level(dim, center, blocks);
            if let Some(s) = w.sub_levels.get_mut(&id) {
                s.floor_y = Some((origin[1] - radius) as f64);
            }
            w.sub_levels.get(&id).unwrap().clone()
        };
        spawn_displays(state, ops, &sl);
        format!(
            "Assembled a radius with {count} blocks to sub-level #{}",
            sl.id
        )
    }
}

fn assemble_connected_cmd(
    state: &State,
    ops: &mut dyn WorldOps,
    dim: &str,
    from: [i32; 3],
    capacity: usize,
    shatter: bool,
) -> String {
    if !ops.has_level(dim) {
        return "Couldn't find sub-level container for this level!".to_owned();
    }
    let blocks = physics::flood_fill_connected(from, capacity, |pos| ops.read_block(dim, pos));
    if blocks.is_empty() {
        return if shatter {
            "Couldn't shatter into sub-levels, no valid blocks found".to_owned()
        } else {
            "Couldn't assemble sub-level, no valid blocks found".to_owned()
        };
    }
    for &lpos in blocks.keys() {
        let wp = [from[0] + lpos[0], from[1] + lpos[1], from[2] + lpos[2]];
        let _ = ops.set_block(dim, wp, "minecraft:air");
    }
    let count = blocks.len();
    if shatter {
        let created: Vec<SubLevel> = {
            let mut w = state.world.lock().unwrap();
            blocks
                .into_iter()
                .map(|(lpos, blk)| {
                    let mut single = BTreeMap::new();
                    single.insert([0, 0, 0], blk);
                    let wp = Vec3::new(
                        (from[0] + lpos[0]) as f64 + 0.5,
                        (from[1] + lpos[1]) as f64 + 0.5,
                        (from[2] + lpos[2]) as f64 + 0.5,
                    );
                    let id = w.insert_sub_level(dim, wp, single);
                    w.sub_levels.get(&id).unwrap().clone()
                })
                .collect()
        };
        for sl in &created {
            spawn_displays(state, ops, sl);
        }
        format!(
            "Shattered {count} connected blocks into {} new sub-levels",
            created.len()
        )
    } else {
        let sl = {
            let mut w = state.world.lock().unwrap();
            let com = physics::compute_mass_data(&blocks).center_of_mass;
            let center = Vec3::new(
                from[0] as f64 + com.x,
                from[1] as f64 + com.y,
                from[2] as f64 + com.z,
            );
            let id = w.insert_sub_level(dim, center, blocks);
            w.sub_levels.get(&id).unwrap().clone()
        };
        spawn_displays(state, ops, &sl);
        format!("Assembled {count} connected blocks to sub-level #{}", sl.id)
    }
}

fn arg_str(cmd: &CommandInvocation, name: &str) -> Option<String> {
    match cmd.argument(name)? {
        CommandArgumentValue::String(s) => Some(s.clone()),
        CommandArgumentValue::Id(id) => Some(id.to_string()),
        _ => None,
    }
}

fn arg_id(cmd: &CommandInvocation, name: &str) -> Option<String> {
    match cmd.argument(name)? {
        CommandArgumentValue::Id(id) => Some(id.to_string()),
        CommandArgumentValue::String(s) => Some(rules::normalize_block_id(s)),
        _ => None,
    }
}
