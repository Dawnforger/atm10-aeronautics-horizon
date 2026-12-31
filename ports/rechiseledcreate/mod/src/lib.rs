//! Horizon port of Rechiseled: Create (`rechiseledcreate`).
//!
//! Pure rules live in `rules.rs` (+ generated `catalog.rs`, zero Horizon types);
//! Horizon host glue, block entity ticking, interaction, container, and commands live here.

pub mod rules;
mod game;

use mod_api::*;
use rules::{
    ChiselState, ChiselTickEvent, Direction as RulesDir, MECHANICAL_CHISEL_ID, SLOT_COUNT,
    SLOT_INPUT, SLOT_OUTPUT,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const COMMANDS: &[&str] = &[
    "rechiseledcreate info",
    "rechiseledcreate variants <item:id>",
    "rechiseledcreate chisel <item:id> <count:integer>",
    "rechiseledcreate set_speed <x:integer> <y:integer> <z:integer> <rpm:integer>",
    "rechiseledcreate set_filter <x:integer> <y:integer> <z:integer> <item:id>",
    "rechiseledcreate clear_filter <x:integer> <y:integer> <z:integer>",
];

#[derive(Debug, Clone)]
enum PendingOp {
    SetSpeed(f32),
    SetFilter(Option<String>),
}

#[derive(Default)]
struct SharedState {
    /// Queued command updates applied on the next tick of the target Mechanical Chisel.
    pending_ops: Mutex<HashMap<(String, [i32; 3]), Vec<PendingOp>>>,
    /// Last-known comparator signal per Mechanical Chisel position (updated on tick).
    analog_signals: Mutex<HashMap<(String, [i32; 3]), i32>>,
}

impl SharedState {
    fn push_op(&self, dim: &str, pos: [i32; 3], op: PendingOp) {
        let mut map = self.pending_ops.lock().unwrap_or_else(|e| e.into_inner());
        map.entry((dim.to_string(), pos)).or_default().push(op);
    }

    fn drain_ops(&self, dim: &str, pos: [i32; 3]) -> Vec<PendingOp> {
        let mut map = self.pending_ops.lock().unwrap_or_else(|e| e.into_inner());
        map.remove(&(dim.to_string(), pos)).unwrap_or_default()
    }

    fn set_signal(&self, dim: &str, pos: [i32; 3], signal: i32) {
        let mut map = self.analog_signals.lock().unwrap_or_else(|e| e.into_inner());
        if signal == 0 {
            map.remove(&(dim.to_string(), pos));
        } else {
            map.insert((dim.to_string(), pos), signal);
        }
    }

    fn get_signal(&self, dim: &str, pos: [i32; 3]) -> i32 {
        let map = self.analog_signals.lock().unwrap_or_else(|e| e.into_inner());
        map.get(&(dim.to_string(), pos)).copied().unwrap_or(0)
    }
}

/// Rechiseled: Create native Horizon mod entrypoint.
#[derive(Default)]
pub struct Rechiseledcreate {
    state: Arc<SharedState>,
}

/// Part attached to `rechiseledcreate:mechanical_chisel`.
pub struct MechanicalChiselPart(Arc<SharedState>);

/// Part attached to all 146 axis-rotatable window blocks (`axis=x/y/z`).
pub struct WindowPart;

#[mod_api::horizon_part]
impl BlockPart for WindowPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let axis = rules::axis_for_face(game::from_api_dir(event.context.face));
        level
            .state_with_property(event.state, "axis", axis)
            .map(Some)
    }
}

/// Container definition: 2 slots (0 = input, 1 = output).
/// Mirrors `registerCapabilities`: insertion allowed from every side except `DOWN`.
pub fn chisel_container() -> ModContainer {
    // Direction order in Horizon faces: [Down, Up, North, South, East, West].
    let faces = [
        vec![SLOT_OUTPUT], // Down: extract output only
        vec![SLOT_INPUT],  // Up
        vec![SLOT_INPUT],  // North
        vec![SLOT_INPUT],  // South
        vec![SLOT_INPUT],  // East
        vec![SLOT_INPUT],  // West
    ];
    ModContainer {
        slots: SLOT_COUNT,
        faces,
        inputs: vec![SLOT_INPUT],
        outputs: vec![SLOT_OUTPUT],
        menu: None,
        ..Default::default()
    }
}

fn load_chisel_state(
    host: &dyn Host,
    entity: &ModBlockEntityView<'_>,
    state_props: (RulesDir, bool, bool),
) -> ChiselState {
    let mut s = ChiselState {
        facing: state_props.0,
        axis_along_first: state_props.1,
        flipped: state_props.2,
        speed_rpm: game::nbt_f32(&entity.nbt, "SpeedRpm").unwrap_or(rules::DEFAULT_STANDALONE_RPM),
        filter: game::nbt_str(&entity.nbt, "Filter").filter(|f| !f.is_empty()),
        remaining_time: game::nbt_f32(&entity.nbt, "RemainingTime").unwrap_or(rules::IDLE_TIME),
        recipe_duration: game::nbt_f32(&entity.nbt, "RecipeDuration").unwrap_or(0.0),
        applied_recipe: game::nbt_bool(&entity.nbt, "AppliedRecipe").unwrap_or(false),
        recipe_index: game::nbt_i32(&entity.nbt, "RecipeIndex").unwrap_or(0).max(0) as usize,
        rng_state: game::nbt_i32(&entity.nbt, "RngSeed")
            .map(|v| v as u64)
            .unwrap_or(0x51A7_C0DE_BEEF_1234),
        input: None,
        output: None,
    };
    if let Some(Some(stack)) = entity.items.get(SLOT_INPUT) {
        s.input = Some(rules::ChiselStack {
            item: game::item_id(host, stack),
            count: stack.count(),
        });
    }
    if let Some(Some(stack)) = entity.items.get(SLOT_OUTPUT) {
        s.output = Some(rules::ChiselStack {
            item: game::item_id(host, stack),
            count: stack.count(),
        });
    }
    s
}

fn save_chisel_state(host: &dyn Host, entity: &mut ModBlockEntityView<'_>, s: &ChiselState) {
    if entity.items.len() < SLOT_COUNT {
        entity.items.resize(SLOT_COUNT, None);
    }
    entity.items[SLOT_INPUT] = s
        .input
        .as_ref()
        .and_then(|st| game::make_stack(host, &st.item, st.count));
    entity.items[SLOT_OUTPUT] = s
        .output
        .as_ref()
        .and_then(|st| game::make_stack(host, &st.item, st.count));
    entity
        .nbt
        .insert("SpeedRpm".into(), Tag::Float(s.speed_rpm.to_bits()));
    match &s.filter {
        Some(f) if !f.is_empty() => {
            entity
                .nbt
                .insert("Filter".into(), Tag::String(f.as_str().into()));
        }
        _ => {
            entity.nbt.remove(&"Filter".into());
        }
    }
    entity
        .nbt
        .insert("RemainingTime".into(), Tag::Float(s.remaining_time.to_bits()));
    entity
        .nbt
        .insert("RecipeDuration".into(), Tag::Float(s.recipe_duration.to_bits()));
    entity
        .nbt
        .insert("AppliedRecipe".into(), Tag::Byte(i8::from(s.applied_recipe)));
    entity
        .nbt
        .insert("RecipeIndex".into(), Tag::Int(s.recipe_index as i32));
    entity
        .nbt
        .insert("RngSeed".into(), Tag::Int(s.rng_state as i32));
}

fn read_chisel_props(host: &dyn ServerHost, pos: [i32; 3]) -> (RulesDir, bool, bool) {
    let Some(level) = host.level(host.dimension()) else {
        return (RulesDir::Up, false, false);
    };
    let Some(bs) = level.block_state(host, pos) else {
        return (RulesDir::Up, false, false);
    };
    let facing = game::state_prop(host, bs, "facing")
        .and_then(|v| RulesDir::parse(&v))
        .unwrap_or(RulesDir::Up);
    let axis_along_first = game::state_prop(host, bs, "axis_along_first")
        .map(|v| v == "true")
        .unwrap_or(false);
    let flipped = game::state_prop(host, bs, "flipped")
        .map(|v| v == "true")
        .unwrap_or(false);
    (facing, axis_along_first, flipped)
}

#[mod_api::horizon_part]
impl BlockPart for MechanicalChiselPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let horizontal = rules::horizontal_direction_from_yaw(event.context.yaw);
        let axis_along_first = rules::placement_axis_along_first(horizontal);
        let flipped = rules::placement_flipped(horizontal);
        let mut st = level.state_with_property(event.state, "facing", "up")?;
        st = level.state_with_property(st, "flipped", if flipped { "true" } else { "false" })?;
        st = level.state_with_property(
            st,
            "axis_along_first",
            if axis_along_first { "true" } else { "false" },
        )?;
        Some(Some(st))
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let level = host.level(click.dimension.key().id())?;
        let mut extracted = Vec::new();
        for slot in [SLOT_INPUT, SLOT_OUTPUT] {
            if let Some(stack) = game::extract_slot(host, level, click.pos, Direction::Up, slot, 64)
            {
                extracted.push(stack);
            }
        }
        if extracted.is_empty() {
            let sneaking = game::living(host, click.player)
                .and_then(|l| l.entity().is_shift_key_down(host))
                .unwrap_or(false);
            if sneaking {
                let dim = click.dimension.key().id().to_string();
                self.0.push_op(&dim, click.pos, PendingOp::SetFilter(None));
                game::tell(host, click.player, "Mechanical Chisel filter cleared");
                return Some(InteractionResult::Success);
            }
            return Some(InteractionResult::Pass);
        }
        for stack in extracted {
            game::give_or_drop(host, click.player, click.pos, stack);
        }
        Some(InteractionResult::Success)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let living = game::living(host, click.player)?;
        let stack = living.hand_item(host, click.hand)?;
        let held_id = game::item_id(host, &stack);
        let sneaking = living
            .entity()
            .is_shift_key_down(host)
            .unwrap_or(false);

        if sneaking {
            // Honest standalone equivalent of Create's SawFilterSlot / FilteringBehaviour.
            let dim = click.dimension.key().id().to_string();
            self.0
                .push_op(&dim, click.pos, PendingOp::SetFilter(Some(held_id.clone())));
            game::tell(
                host,
                click.player,
                format!("Mechanical Chisel filter set to {held_id}"),
            );
            return Some(InteractionResult::Success);
        }

        // Insert into empty input slot manually (complements hopper/dropper insertion).
        let level = host.level(click.dimension.key().id())?;
        let inserted = game::insert_slot(host, level, click.pos, Direction::Up, SLOT_INPUT, &stack);
        if inserted == 0 {
            return Some(InteractionResult::Pass);
        }
        let next = stack.shrink(inserted);
        let _ = living.set_hand_item(host, click.hand, next);
        Some(InteractionResult::Success)
    }

    fn analog_output(&self, _host: &dyn LevelHost, event: &mut AnalogOutputEvent) {
        let dim = event.dimension.key().id();
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        event.output = self.0.get_signal(dim, pos);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for MechanicalChiselPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let dim = host.dimension().to_string();
        let props = read_chisel_props(host, pos);
        let mut s = load_chisel_state(host, &event.entity, props);
        let mut dirty = false;

        for op in self.0.drain_ops(&dim, pos) {
            match op {
                PendingOp::SetSpeed(rpm) => {
                    s.speed_rpm = rpm;
                    dirty = true;
                }
                PendingOp::SetFilter(filter) => {
                    s.filter = filter;
                    dirty = true;
                }
            }
        }

        let step_event = s.tick();
        match step_event {
            ChiselTickEvent::Idle => {}
            ChiselTickEvent::Started { .. }
            | ChiselTickEvent::NoRecipeWait
            | ChiselTickEvent::Processing { .. } => {
                dirty = true;
            }
            ChiselTickEvent::Applied {
                overflow,
                wood_sound,
                ..
            } => {
                let sound = if wood_sound {
                    "minecraft:block.wood.break"
                } else {
                    "minecraft:block.stonecutter.take_result"
                };
                if let Some(level) = host.level(&dim) {
                    game::play_block_sound(host, level, pos, sound, 0.8);
                }
                if let Some(extra) = overflow
                    && let Some(stack) = game::make_stack(host, &extra.item, extra.count)
                {
                    game::drop_item_entity(host, [pos[0], pos[1] + 1, pos[2]], [0.0, 0.125, 0.0], &stack);
                }
                dirty = true;
            }
            ChiselTickEvent::Ejected { output, direction } => {
                let [dx, dy, dz] = direction.offset();
                let target = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
                if let Some(stack) = game::make_stack(host, &output.item, output.count) {
                    let from_face = game::to_api_dir(direction.opposite());
                    let leftover = match host.level(&dim) {
                        Some(level) => {
                            game::try_insert_adjacent(host, level, target, from_face, stack)
                        }
                        None => Some(stack),
                    };
                    if let Some(left) = leftover {
                        let motion = [f64::from(dx) * 0.0625, 0.125, f64::from(dz) * 0.0625];
                        game::drop_item_entity(host, target, motion, &left);
                    }
                }
                dirty = true;
            }
        }

        let in_count = s.input.as_ref().map_or(0, |st| st.count);
        let out_count = s.output.as_ref().map_or(0, |st| st.count);
        self.0
            .set_signal(&dim, pos, rules::analog_output_signal(in_count, out_count, 64));

        if dirty {
            save_chisel_state(host, &mut event.entity, &s);
            host.block_entity_sync(pos);
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Rechiseledcreate {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let be_key = r
            .block_entity_type("mechanical_chisel")
            .blocks(&[MECHANICAL_CHISEL_ID])
            .build();
        let _ = r.block_entity_part(&be_key, MechanicalChiselPart(self.state.clone()));
        let block_key = r.block_key(MECHANICAL_CHISEL_ID);
        r.block_container(&block_key, chisel_container());
        for window_id in rules::catalog::WINDOW_BLOCKS {
            let key = r.block_key(window_id);
            r.block_part(key, WindowPart);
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
        match run_command(&self.state, host, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }
}

fn run_command(
    state: &SharedState,
    host: &mut dyn ServerHost,
    command: &CommandInvocation,
) -> Option<String> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    run_command_parts(state, host.dimension(), &words, |name| command.argument(name))
}

fn run_command_parts<'a>(
    state: &SharedState,
    dim: &str,
    words: &[&str],
    arg: impl Fn(&str) -> Option<&'a CommandArgumentValue>,
) -> Option<String> {
    if words.first() != Some(&rules::MOD_ID) {
        return None;
    }
    let reply = match words {
        ["rechiseledcreate", "info"] => rules::catalog_summary(),
        ["rechiseledcreate", "variants"] => {
            let Some(CommandArgumentValue::String(item)) = arg("item") else {
                return Some("Usage: /rechiseledcreate variants <item:id>".to_string());
            };
            let vars = rules::all_variants(item);
            if vars.is_empty() {
                format!("No chiseling family found for {item}")
            } else {
                format!("{} variants for {}: {}", vars.len(), item, vars.join(", "))
            }
        }
        ["rechiseledcreate", "chisel"] => {
            let (Some(CommandArgumentValue::String(item)), Some(CommandArgumentValue::Integer(cnt))) =
                (arg("item"), arg("count"))
            else {
                return Some(
                    "Usage: /rechiseledcreate chisel <item:id> <count:integer>".to_string(),
                );
            };
            if *cnt <= 0 {
                return Some("Count must be a positive integer.".to_string());
            }
            match rules::preview_chisel(item, *cnt as u32, None) {
                Some((out, out_cnt)) => format!("{}x {} -> {}x {}", cnt, item, out_cnt, out),
                None => format!("No chiseling conversion found for {item}"),
            }
        }
        ["rechiseledcreate", "set_speed"] => {
            let (
                Some(CommandArgumentValue::Integer(x)),
                Some(CommandArgumentValue::Integer(y)),
                Some(CommandArgumentValue::Integer(z)),
                Some(CommandArgumentValue::Integer(rpm)),
            ) = (arg("x"), arg("y"), arg("z"), arg("rpm"))
            else {
                return Some(
                    "Usage: /rechiseledcreate set_speed <x:integer> <y:integer> <z:integer> <rpm:integer>"
                        .to_string(),
                );
            };
            let clamped = (*rpm).clamp(-256, 256) as f32;
            state.push_op(dim, [*x, *y, *z], PendingOp::SetSpeed(clamped));
            format!("Queued speed {clamped} RPM for Mechanical Chisel at ({x}, {y}, {z})")
        }
        ["rechiseledcreate", "set_filter"] => {
            let (
                Some(CommandArgumentValue::Integer(x)),
                Some(CommandArgumentValue::Integer(y)),
                Some(CommandArgumentValue::Integer(z)),
                Some(CommandArgumentValue::String(item)),
            ) = (arg("x"), arg("y"), arg("z"), arg("item"))
            else {
                return Some(
                    "Usage: /rechiseledcreate set_filter <x:integer> <y:integer> <z:integer> <item:id>"
                        .to_string(),
                );
            };
            state.push_op(dim, [*x, *y, *z], PendingOp::SetFilter(Some(item.clone())));
            format!("Queued filter {item} for Mechanical Chisel at ({x}, {y}, {z})")
        }
        ["rechiseledcreate", "clear_filter"] => {
            let (
                Some(CommandArgumentValue::Integer(x)),
                Some(CommandArgumentValue::Integer(y)),
                Some(CommandArgumentValue::Integer(z)),
            ) = (arg("x"), arg("y"), arg("z"))
            else {
                return Some(
                    "Usage: /rechiseledcreate clear_filter <x:integer> <y:integer> <z:integer>"
                        .to_string(),
                );
            };
            state.push_op(dim, [*x, *y, *z], PendingOp::SetFilter(None));
            format!("Queued filter clear for Mechanical Chisel at ({x}, {y}, {z})")
        }
        _ => return None,
    };
    Some(reply)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(
            "rechiseledcreate",
            Box::new(Rechiseledcreate::default()),
        )];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id("rechiseledcreate"));
            assert_eq!(rules::catalog::ALL_BLOCKS.len(), 242);
            assert_eq!(rules::catalog::CHISELING_FAMILIES.len(), 25);
        });
    }

    #[test]
    fn container_matches_capability_rules() {
        let c = chisel_container();
        assert_eq!(c.slots, 2);
        assert_eq!(c.faces[0], vec![SLOT_OUTPUT]); // DOWN: output only
        for face in 1..6 {
            assert_eq!(c.faces[face], vec![SLOT_INPUT]);
        }
        assert_eq!(c.inputs, vec![SLOT_INPUT]);
        assert_eq!(c.outputs, vec![SLOT_OUTPUT]);
    }

    #[test]
    fn command_definitions_use_valid_typed_args() {
        for usage in COMMANDS {
            let cmd = Command::new(*usage);
            assert_eq!(cmd.usage, *usage);
            assert!(!usage.contains(":int>"));
            assert!(!usage.contains(":word>"));
        }
    }

    #[test]
    fn pending_ops_and_analog_signals_roundtrip() {
        let shared = SharedState::default();
        shared.push_op("minecraft:overworld", [1, 2, 3], PendingOp::SetSpeed(64.0));
        shared.push_op(
            "minecraft:overworld",
            [1, 2, 3],
            PendingOp::SetFilter(Some("rechiseledcreate:rose_quartz_bricks".to_string())),
        );
        let drained = shared.drain_ops("minecraft:overworld", [1, 2, 3]);
        assert_eq!(drained.len(), 2);
        assert!(matches!(drained[0], PendingOp::SetSpeed(s) if (s - 64.0).abs() < f32::EPSILON));
        assert!(
            matches!(&drained[1], PendingOp::SetFilter(Some(id)) if id == "rechiseledcreate:rose_quartz_bricks")
        );
        assert!(shared.drain_ops("minecraft:overworld", [1, 2, 3]).is_empty());

        assert_eq!(shared.get_signal("minecraft:overworld", [1, 2, 3]), 0);
        shared.set_signal("minecraft:overworld", [1, 2, 3], 9);
        assert_eq!(shared.get_signal("minecraft:overworld", [1, 2, 3]), 9);
        shared.set_signal("minecraft:overworld", [1, 2, 3], 0);
        assert_eq!(shared.get_signal("minecraft:overworld", [1, 2, 3]), 0);
    }

    #[test]
    fn info_variants_and_chisel_commands_work() {
        let state = SharedState::default();
        let msg = run_command_parts(
            &state,
            "minecraft:overworld",
            &["rechiseledcreate", "info"],
            |_| None,
        )
        .expect("info reply");
        assert!(msg.contains("242 blocks"));
        assert!(msg.contains("146 windows"));
        assert!(msg.contains("25 chiseling families"));
        assert!(msg.contains("3 SU/RPM"));

        let item = CommandArgumentValue::String("rechiseledcreate:rose_quartz_bricks".into());
        let count = CommandArgumentValue::Integer(4);
        let msg_vars = run_command_parts(
            &state,
            "minecraft:overworld",
            &["rechiseledcreate", "variants"],
            |k| (k == "item").then_some(&item),
        )
        .expect("variants reply");
        assert!(msg_vars.contains("rose_quartz_chiseled"));

        let msg_chisel = run_command_parts(
            &state,
            "minecraft:overworld",
            &["rechiseledcreate", "chisel"],
            |k| match k {
                "item" => Some(&item),
                "count" => Some(&count),
                _ => None,
            },
        )
        .expect("chisel reply");
        assert!(msg_chisel.starts_with("4x rechiseledcreate:rose_quartz_bricks -> 4x "));
    }

    #[test]
    fn set_speed_and_filter_commands_queue_ops() {
        let state = SharedState::default();
        let x = CommandArgumentValue::Integer(1);
        let y = CommandArgumentValue::Integer(100);
        let z = CommandArgumentValue::Integer(0);
        let rpm = CommandArgumentValue::Integer(64);
        let item = CommandArgumentValue::String("rechiseledcreate:rose_quartz_squares".into());

        let r1 = run_command_parts(
            &state,
            "minecraft:overworld",
            &["rechiseledcreate", "set_speed"],
            |k| match k {
                "x" => Some(&x),
                "y" => Some(&y),
                "z" => Some(&z),
                "rpm" => Some(&rpm),
                _ => None,
            },
        )
        .expect("set_speed reply");
        assert!(r1.contains("Queued speed 64 RPM"));

        let r2 = run_command_parts(
            &state,
            "minecraft:overworld",
            &["rechiseledcreate", "set_filter"],
            |k| match k {
                "x" => Some(&x),
                "y" => Some(&y),
                "z" => Some(&z),
                "item" => Some(&item),
                _ => None,
            },
        )
        .expect("set_filter reply");
        assert!(r2.contains("rose_quartz_squares"));

        let ops = state.drain_ops("minecraft:overworld", [1, 100, 0]);
        assert_eq!(ops.len(), 2);
    }

    #[test]
    fn clear_filter_clamp_speed_and_edge_commands() {
        let state = SharedState::default();
        let x = CommandArgumentValue::Integer(2);
        let y = CommandArgumentValue::Integer(100);
        let z = CommandArgumentValue::Integer(-3);
        let big_rpm = CommandArgumentValue::Integer(999);
        let neg_rpm = CommandArgumentValue::Integer(-999);
        let zero = CommandArgumentValue::Integer(0);
        let unknown = CommandArgumentValue::String("minecraft:bedrock".into());

        let r_clear = run_command_parts(
            &state,
            "minecraft:overworld",
            &["rechiseledcreate", "clear_filter"],
            |k| match k {
                "x" => Some(&x),
                "y" => Some(&y),
                "z" => Some(&z),
                _ => None,
            },
        )
        .expect("clear_filter reply");
        assert!(r_clear.contains("Queued filter clear"));

        let r_hi = run_command_parts(
            &state,
            "minecraft:overworld",
            &["rechiseledcreate", "set_speed"],
            |k| match k {
                "x" => Some(&x),
                "y" => Some(&y),
                "z" => Some(&z),
                "rpm" => Some(&big_rpm),
                _ => None,
            },
        )
        .expect("set_speed hi");
        assert!(r_hi.contains("256 RPM"));

        let r_lo = run_command_parts(
            &state,
            "minecraft:overworld",
            &["rechiseledcreate", "set_speed"],
            |k| match k {
                "x" => Some(&x),
                "y" => Some(&y),
                "z" => Some(&z),
                "rpm" => Some(&neg_rpm),
                _ => None,
            },
        )
        .expect("set_speed lo");
        assert!(r_lo.contains("-256 RPM"));

        let ops = state.drain_ops("minecraft:overworld", [2, 100, -3]);
        assert_eq!(ops.len(), 3);
        assert!(matches!(ops[0], PendingOp::SetFilter(None)));
        assert!(matches!(ops[1], PendingOp::SetSpeed(s) if (s - 256.0).abs() < f32::EPSILON));
        assert!(matches!(ops[2], PendingOp::SetSpeed(s) if (s + 256.0).abs() < f32::EPSILON));

        let r_bad_cnt = run_command_parts(
            &state,
            "minecraft:overworld",
            &["rechiseledcreate", "chisel"],
            |k| match k {
                "item" => Some(&unknown),
                "count" => Some(&zero),
                _ => None,
            },
        )
        .expect("bad count reply");
        assert!(r_bad_cnt.contains("positive integer"));

        let r_no_fam = run_command_parts(
            &state,
            "minecraft:overworld",
            &["rechiseledcreate", "variants"],
            |k| (k == "item").then_some(&unknown),
        )
        .expect("unknown variants reply");
        assert!(r_no_fam.contains("No chiseling family"));

        assert!(
            run_command_parts(
                &state,
                "minecraft:overworld",
                &["other", "info"],
                |_| None,
            )
            .is_none()
        );
    }

    #[test]
    fn generated_block_models_have_zero_fusion_loaders() {
        let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let models_dir = manifest.join("assets/rechiseledcreate/models/block");
        assert!(models_dir.is_dir(), "expected clean-room models/block directory");
        let mut count = 0usize;
        for entry in std::fs::read_dir(&models_dir).expect("read models/block") {
            let path = entry.expect("dir entry").path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let text = std::fs::read_to_string(&path).expect("read model json");
            assert!(
                !text.contains("fusion:model"),
                "unexpected fusion:model loader in {}",
                path.display()
            );
            assert!(
                !text.contains("\"create:"),
                "unexpected create: ref in {}",
                path.display()
            );
            assert!(
                !text.contains("\"rechiseled:"),
                "unexpected rechiseled: ref in {}",
                path.display()
            );
            count += 1;
        }
        assert!(count >= 240, "expected >= 240 shared clean-room block models, got {count}");

        let bs_dir = manifest.join("assets/rechiseledcreate/blockstates");
        let bs_count = std::fs::read_dir(&bs_dir)
            .expect("read blockstates")
            .filter_map(Result::ok)
            .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("json"))
            .count();
        assert_eq!(bs_count, 242, "expected all 242 clean-room blockstates");

        let item_chisel = manifest.join("assets/rechiseledcreate/items/mechanical_chisel.json");
        let item_text = std::fs::read_to_string(&item_chisel).expect("read item mechanical_chisel");
        assert!(item_text.contains("rechiseledcreate:block/mechanical_chisel"));
        assert!(!item_text.contains("\"create:"));

        let atlas = manifest.join("assets/minecraft/atlases/blocks.json");
        let atlas_text = std::fs::read_to_string(&atlas).expect("read blocks atlas");
        assert!(atlas_text.contains("rechiseledcreate:block/calcite_cut_polished"));
        assert!(atlas_text.contains("rechiseledcreate:block/rose_quartz_tiles"));
    }
}
