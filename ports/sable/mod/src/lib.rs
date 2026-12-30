//! Horizon port of Sable (`sable`).
//!
//! Pure-Rust domain rules live in `rules.rs` and the deterministic rigid-body physics engine
//! lives in `physics.rs` (zero Horizon types). Host glue lives in `game.rs` and here.

pub mod physics;
pub mod rules;

mod game;

use std::sync::Arc;

use mod_api::*;

/// Sable native Horizon mod entry point.
#[derive(Default)]
pub struct Sable {
    state: Arc<game::State>,
}

#[mod_api::horizon_mod]
impl Hooks for Sable {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let controller = r.register_ticket_controller("sable:sub_level", false);
        let _ = self.state.ticket_controller.set(controller);
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in game::COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match game::run_command(&self.state, host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }

    fn server_started(&self, host: &mut dyn ServerHost, _event: &mut ServerStartedEvent) {
        let mut ops = game::HorizonOps::new(host);
        game::load_world_state(&self.state, &mut ops);
    }

    fn world_save_start(&self, host: &mut dyn ServerHost, _event: &mut WorldSaveStartEvent) {
        let mut ops = game::HorizonOps::new(host);
        game::save_world_state(&self.state, &mut ops);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        let ServerTickPhase::ServerTickEnd { world_running } = event.phase else {
            return;
        };
        if !world_running {
            return;
        }
        let snapshot: Vec<physics::SubLevel> = {
            let mut w = self.state.world.lock().unwrap();
            if w.sub_levels.is_empty() {
                return;
            }
            w.step(rules::TICK_DT_SECONDS);
            w.sub_levels.values().cloned().collect()
        };
        let mut ops = game::HorizonOps::new(host);
        for sl in &snapshot {
            game::sync_forceload_ticket(&self.state, &mut ops, sl);
            let has_displays = self.state.displays.lock().unwrap().contains_key(&sl.id);
            if !has_displays && !sl.blocks.is_empty() {
                game::ensure_displays(&self.state, &mut ops, sl.id);
            } else {
                game::sync_displays_if_changed(&self.state, &mut ops, sl);
            }
        }
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _event: &mut ServerStoppingEvent) {
        let mut ops = game::HorizonOps::new(host);
        game::shutdown(&self.state, &mut ops);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::*;
    use mod_api::testing::{self, FakeHost};

    /// Full in-memory test double for `game::WorldOps` verifying block assembly, display poses,
    /// chunk force-load tickets, and per-world snapshot persistence.
    #[derive(Default)]
    struct MockWorldOps {
        blocks: BTreeMap<(String, [i32; 3]), String>,
        displays: BTreeMap<u32, (String, [f64; 3], String, Transformation)>,
        sync_calls: usize,
        forced: BTreeSet<(String, [i32; 2], u64)>,
        snapshot: Option<Vec<u8>>,
        next_eid: u32,
        fail_summon_on: BTreeSet<u32>,
        summon_attempts: u32,
    }

    impl game::WorldOps for MockWorldOps {
        fn dimension_id(&self, key: DimensionKey) -> String {
            match key {
                DimensionKey::OVERWORLD => "minecraft:overworld".to_owned(),
                DimensionKey::NETHER => "minecraft:the_nether".to_owned(),
                DimensionKey::END => "minecraft:the_end".to_owned(),
                _ => "minecraft:overworld".to_owned(),
            }
        }

        fn has_level(&self, _dim: &str) -> bool {
            true
        }

        fn read_block(&self, dim: &str, pos: [i32; 3]) -> Option<physics::SubLevelBlock> {
            let id = self.blocks.get(&(dim.to_owned(), pos))?;
            if rules::is_air_block(id) {
                None
            } else {
                Some(physics::SubLevelBlock::new(id.clone()))
            }
        }

        fn set_block(&mut self, dim: &str, pos: [i32; 3], name: &str) -> bool {
            if rules::is_air_block(name) {
                self.blocks.remove(&(dim.to_owned(), pos));
            } else {
                self.blocks.insert((dim.to_owned(), pos), name.to_owned());
            }
            true
        }

        fn spawn_display(
            &mut self,
            dim: &str,
            world_pos: [f64; 3],
            block_id: &str,
            tx: Transformation,
        ) -> Option<u32> {
            self.summon_attempts += 1;
            if self.fail_summon_on.contains(&self.summon_attempts) {
                return None;
            }
            self.next_eid += 1;
            let eid = self.next_eid;
            self.displays
                .insert(eid, (dim.to_owned(), world_pos, block_id.to_owned(), tx));
            Some(eid)
        }

        fn sync_display(&mut self, eid: u32, world_pos: [f64; 3], tx: Transformation) {
            self.sync_calls += 1;
            if let Some(entry) = self.displays.get_mut(&eid) {
                entry.1 = world_pos;
                entry.3 = tx;
            }
        }

        fn despawn_display(&mut self, eid: u32) {
            self.displays.remove(&eid);
        }

        fn set_forceload(
            &mut self,
            _controller: Option<TicketController>,
            dim: &str,
            chunk_pos: [i32; 2],
            owner_id: u64,
            forced: bool,
        ) -> bool {
            let key = (dim.to_owned(), chunk_pos, owner_id);
            if forced {
                self.forced.insert(key);
            } else {
                self.forced.remove(&key);
            }
            true
        }

        fn write_snapshot(&mut self, bytes: &[u8]) {
            self.snapshot = Some(bytes.to_vec());
        }

        fn read_snapshot(&mut self) -> Option<Vec<u8>> {
            self.snapshot.clone()
        }
    }

    fn console_src() -> CommandSource {
        CommandSource::Console {
            permission: PermissionLevel::Owners,
        }
    }

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("sable", Box::new(Sable::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id("sable"));
            assert!(!game::COMMANDS.is_empty());
        });
    }

    #[test]
    fn non_sable_command_returns_none_on_fake_host() {
        let sable = Sable::default();
        let state = sable.state.clone();
        let entries = vec![ModEntry::new("sable", Box::new(sable))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let cmd = CommandInvocation::new(
                vec!["say".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0, 0.0, 0.0],
            );
            assert!(game::run_command(&state, &mut host, &console_src(), &cmd).is_none());
        });
    }

    #[test]
    fn commands_spawn_inspect_impulse_pause_and_remove() {
        let state = game::State::default();
        let mut ops = MockWorldOps::default();
        let src = console_src();

        // Spawn platform (3x3 oak planks = 9 blocks, mass 4.50)
        let spawn_cmd = CommandInvocation::new(
            vec!["sable".into(), "spawn".into(), "platform".into()],
            vec![
                CommandArgument::new("size".into(), CommandArgumentValue::Integer(3)),
                CommandArgument::new(
                    "block".into(),
                    CommandArgumentValue::Id(
                        Identifier::from_parts("minecraft", "oak_planks").unwrap(),
                    ),
                ),
            ],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let out = game::run_command_with_ops(&state, &mut ops, &src, &spawn_cmd).unwrap();
        assert!(out.contains("Spawned platform sub-level #1"), "got: {out}");
        assert!(out.contains("9 blocks"), "got: {out}");
        assert_eq!(ops.displays.len(), 9);

        // Name it
        let name_cmd = CommandInvocation::new(
            vec!["sable".into(), "name".into(), "set".into()],
            vec![
                CommandArgument::new("sub_level".into(), CommandArgumentValue::String("1".into())),
                CommandArgument::new("name".into(), CommandArgumentValue::String("skiff".into())),
            ],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let out = game::run_command_with_ops(&state, &mut ops, &src, &name_cmd).unwrap();
        assert!(out.contains("skiff"), "got: {out}");

        // Info by name
        let info_cmd = CommandInvocation::new(
            vec!["sable".into(), "info".into()],
            vec![CommandArgument::new(
                "sub_level".into(),
                CommandArgumentValue::String("skiff".into()),
            )],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let out = game::run_command_with_ops(&state, &mut ops, &src, &info_cmd).unwrap();
        assert!(out.contains("Sub-level #1 (skiff)"), "got: {out}");
        assert!(out.contains("Mass: 4.50"), "9 oak planks @ 0.5 mass = 4.50, got: {out}");

        // Apply upward impulse (45 / 4.5 = 10.0 vy)
        let imp_cmd = CommandInvocation::new(
            vec![
                "sable".into(),
                "physics".into(),
                "impulse".into(),
                "linear".into(),
                "global".into(),
            ],
            vec![
                CommandArgument::new("sub_level".into(), CommandArgumentValue::String("skiff".into())),
                CommandArgument::new("impulse".into(), CommandArgumentValue::Vec3([0.0, 45.0, 0.0])),
            ],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let out = game::run_command_with_ops(&state, &mut ops, &src, &imp_cmd).unwrap();
        assert!(out.contains("linear impulse"), "got: {out}");
        let vy = state.world.lock().unwrap().sub_levels[&1].linear_velocity.y;
        assert!((vy - 10.0).abs() < 1e-6, "expected vy=10.0, got {vy}");

        // Pause sets explicitly (does not toggle when called twice!)
        let pause_cmd = CommandInvocation::new(
            vec!["sable".into(), "paused".into()],
            vec![CommandArgument::new("paused".into(), CommandArgumentValue::Boolean(true))],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let out = game::run_command_with_ops(&state, &mut ops, &src, &pause_cmd).unwrap();
        assert!(out.contains("Set physics paused to be true"), "got: {out}");
        let out2 = game::run_command_with_ops(&state, &mut ops, &src, &pause_cmd).unwrap();
        assert!(out2.contains("Set physics paused to be true"), "got: {out2}");
        assert!(state.world.lock().unwrap().paused);
        let y_before = state.world.lock().unwrap().sub_levels[&1].position.y;
        state.world.lock().unwrap().step(rules::TICK_DT_SECONDS);
        let sl = state.world.lock().unwrap().sub_levels[&1].clone();
        assert_eq!(y_before, sl.position.y);
        game::sync_displays_if_changed(&state, &mut ops, &sl);
        assert_eq!(ops.sync_calls, 0);

        // No-arg paused toggles back to false
        let toggle_cmd = CommandInvocation::new(
            vec!["sable".into(), "paused".into()],
            vec![],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let out = game::run_command_with_ops(&state, &mut ops, &src, &toggle_cmd).unwrap();
        assert!(out.contains("Toggled physics paused to be false"), "got: {out}");
        assert!(!state.world.lock().unwrap().paused);
        state.world.lock().unwrap().step(rules::TICK_DT_SECONDS);
        let sl_moved = state.world.lock().unwrap().sub_levels[&1].clone();
        assert!(sl_moved.position.y > y_before);
        game::sync_displays_if_changed(&state, &mut ops, &sl_moved);
        assert_eq!(ops.sync_calls, 9);

        // Forceload add, verify ticket, move across chunk boundary, and query
        let fl_add = CommandInvocation::new(
            vec!["sable".into(), "forceload".into(), "add".into()],
            vec![CommandArgument::new("sub_level".into(), CommandArgumentValue::String("skiff".into()))],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let out = game::run_command_with_ops(&state, &mut ops, &src, &fl_add).unwrap();
        assert!(out.contains("Added force-loading tickets for 1"), "got: {out}");
        assert_eq!(ops.forced.len(), 1);
        assert!(ops.forced.contains(&("minecraft:overworld".into(), [0, 0], 1)));

        let tp_cmd = CommandInvocation::new(
            vec!["sable".into(), "teleport".into()],
            vec![
                CommandArgument::new("targets".into(), CommandArgumentValue::String("skiff".into())),
                CommandArgument::new("destination".into(), CommandArgumentValue::Vec3([32.0, 64.0, 0.0])),
            ],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let _ = game::run_command_with_ops(&state, &mut ops, &src, &tp_cmd).unwrap();
        assert_eq!(ops.forced.len(), 1);
        assert!(ops.forced.contains(&("minecraft:overworld".into(), [2, 0], 1)));

        let fl_q = CommandInvocation::new(
            vec!["sable".into(), "forceload".into(), "query".into()],
            vec![],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let out = game::run_command_with_ops(&state, &mut ops, &src, &fl_q).unwrap();
        assert!(out.contains("1 force-loading ticket"), "got: {out}");

        // Debug config substeps clamped to 10
        let cfg_cmd = CommandInvocation::new(
            vec!["sable".into(), "debug".into(), "config".into(), "substeps".into()],
            vec![CommandArgument::new("substeps".into(), CommandArgumentValue::Integer(99))],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let out = game::run_command_with_ops(&state, &mut ops, &src, &cfg_cmd).unwrap();
        assert!(out.contains("= 10"), "got: {out}");

        // Remove despawns all display proxies and releases force-load tickets
        let rm_cmd = CommandInvocation::new(
            vec!["sable".into(), "remove".into()],
            vec![CommandArgument::new("targets".into(), CommandArgumentValue::String("all".into()))],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let out = game::run_command_with_ops(&state, &mut ops, &src, &rm_cmd).unwrap();
        assert!(out.contains("Removed 1 sub-level"), "got: {out}");
        assert!(state.world.lock().unwrap().sub_levels.is_empty());
        assert!(ops.displays.is_empty());
        assert!(ops.forced.is_empty());
    }

    #[test]
    fn assemble_and_shatter_commands_move_world_blocks() {
        let state = game::State::default();
        let mut ops = MockWorldOps::default();
        let src = console_src();

        // Build a 3-block connected stone bar at (0..=2, 64, 0) plus a disconnected block at (10, 64, 0)
        for x in [0, 1, 2, 10] {
            ops.blocks
                .insert(("minecraft:overworld".into(), [x, 64, 0]), "minecraft:stone".into());
        }

        let asm_conn = CommandInvocation::new(
            vec!["sable".into(), "assemble".into(), "connected".into()],
            vec![CommandArgument::new("from".into(), CommandArgumentValue::BlockPos([0, 64, 0]))],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let out = game::run_command_with_ops(&state, &mut ops, &src, &asm_conn).unwrap();
        assert!(out.contains("Assembled 3 connected blocks"), "got: {out}");
        assert_eq!(ops.blocks.len(), 1); // Only disconnected block at x=10 remains
        assert_eq!(ops.displays.len(), 3);
        {
            let w = state.world.lock().unwrap();
            let sl1 = &w.sub_levels[&1];
            // Blocks at x=0,1,2 have COM at (1.5, 0.5, 0.5); local (0,0,0) maps back to world (0,64,0)
            assert!((sl1.local_to_world(physics::Vec3::ZERO).x - 0.0).abs() < 1e-9);
            assert!((sl1.local_to_world(physics::Vec3::new(2.0, 0.0, 0.0)).x - 2.0).abs() < 1e-9);
        }

        // Place a 2x1x1 oak plank pair and shatter connected into 2 bodies
        ops.blocks
            .insert(("minecraft:overworld".into(), [5, 64, 0]), "minecraft:oak_planks".into());
        ops.blocks
            .insert(("minecraft:overworld".into(), [6, 64, 0]), "minecraft:oak_planks".into());
        let sh_conn = CommandInvocation::new(
            vec!["sable".into(), "shatter".into(), "connected".into()],
            vec![CommandArgument::new("from".into(), CommandArgumentValue::BlockPos([5, 64, 0]))],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let out = game::run_command_with_ops(&state, &mut ops, &src, &sh_conn).unwrap();
        assert!(out.contains("Shattered 2 connected blocks into 2"), "got: {out}");
        assert_eq!(state.world.lock().unwrap().sub_levels.len(), 3);
    }

    #[test]
    fn partial_display_summon_keeps_exact_voxel_coords() {
        let state = game::State::default();
        let mut ops = MockWorldOps::default();
        ops.fail_summon_on.insert(2); // Skip the middle block (x=1,0,0)

        let mut blocks = BTreeMap::new();
        blocks.insert([0, 0, 0], physics::SubLevelBlock::new("minecraft:stone"));
        blocks.insert([1, 0, 0], physics::SubLevelBlock::new("minecraft:stone"));
        blocks.insert([2, 0, 0], physics::SubLevelBlock::new("minecraft:stone"));
        let id = state
            .world
            .lock()
            .unwrap()
            .insert_sub_level("minecraft:overworld", physics::Vec3::new(0.0, 64.0, 0.0), blocks);
        let sl = state.world.lock().unwrap().sub_levels[&id].clone();
        game::spawn_displays(&state, &mut ops, &sl);

        let pairs = state.displays.lock().unwrap()[&id].clone();
        assert_eq!(pairs.len(), 2);
        assert_eq!(pairs[0].0, [0, 0, 0]);
        assert_eq!(pairs[1].0, [2, 0, 0]);
    }

    #[test]
    fn spawn_block_joint_test_and_save_reload_round_trip() {
        let state = game::State::default();
        let mut ops = MockWorldOps::default();
        let src = console_src();

        let blk_cmd = CommandInvocation::new(
            vec!["sable".into(), "spawn".into(), "block".into()],
            vec![CommandArgument::new(
                "block".into(),
                CommandArgumentValue::Id(Identifier::from_parts("minecraft", "end_stone").unwrap()),
            )],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let out = game::run_command_with_ops(&state, &mut ops, &src, &blk_cmd).unwrap();
        assert!(out.contains("Spawned block sub-level #1"), "got: {out}");

        let jt_cmd = CommandInvocation::new(
            vec!["sable".into(), "spawn".into(), "joint_test".into()],
            vec![],
            DimensionKey::OVERWORLD,
            [10.0, 64.0, 0.0],
        );
        let out = game::run_command_with_ops(&state, &mut ops, &src, &jt_cmd).unwrap();
        assert!(out.contains("rotary joint #1"), "got: {out}");

        // Shutdown saves snapshot, despawns displays, and clears in-memory state
        game::shutdown(&state, &mut ops);
        assert!(state.world.lock().unwrap().sub_levels.is_empty());
        assert!(ops.displays.is_empty());
        assert!(ops.snapshot.is_some());

        // Reload restores all 3 sub-levels, static anchor flag, and 1 joint; ensure_displays re-spawns proxies once
        game::load_world_state(&state, &mut ops);
        assert_eq!(state.world.lock().unwrap().sub_levels.len(), 3);
        assert!(state.world.lock().unwrap().sub_levels[&2].static_body);
        assert!(!state.world.lock().unwrap().sub_levels[&3].static_body);
        assert_eq!(state.world.lock().unwrap().joints.len(), 1);
        game::ensure_displays(&state, &mut ops, 1);
        assert_eq!(ops.displays.len(), 1);
        game::ensure_displays(&state, &mut ops, 1);
        assert_eq!(ops.displays.len(), 1);
    }

    #[test]
    fn spawn_rejects_air_blocks() {
        let state = game::State::default();
        let mut ops = MockWorldOps::default();
        let src = console_src();
        let cmd = CommandInvocation::new(
            vec!["sable".into(), "spawn".into(), "block".into()],
            vec![CommandArgument::new(
                "block".into(),
                CommandArgumentValue::Id(Identifier::from_parts("minecraft", "air").unwrap()),
            )],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let out = game::run_command_with_ops(&state, &mut ops, &src, &cmd).unwrap();
        assert!(out.contains("Cannot spawn air"), "got: {out}");
        assert!(state.world.lock().unwrap().sub_levels.is_empty());
    }

    #[test]
    fn command_syntax_rules_hold() {
        for usage in game::COMMANDS {
            assert!(usage.starts_with("sable "), "missing root: {usage}");
            assert!(!usage.contains(":int>"), "use :integer, not :int: {usage}");
            assert!(!usage.contains(":int]"), "use :integer, not :int: {usage}");
            assert!(!usage.contains(":string>"), "use :word/:text, not :string: {usage}");
            assert!(!usage.contains(":vec3>"), "use :vec3_uncentered, not :vec3: {usage}");
            assert!(!usage.contains(":vec3]"), "use :vec3_uncentered, not :vec3: {usage}");
        }
    }
}
