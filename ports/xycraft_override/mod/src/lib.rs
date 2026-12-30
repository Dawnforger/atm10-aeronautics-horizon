//! Horizon 26.4.1 port of XyCraft Override (`xycraft_override`).
//!
//! Pure rules live in `rules.rs` (zero Horizon types, unit-tested in `tests/logic/`).
//! This module attaches Horizon `BlockPart` / `ItemPart` implementations and global
//! hooks for all 132 blocks:
//! - 5 `MagmaOverrideBlock`s: `hot_floor` damage on step-on (respecting sneaking),
//!   downward bubble column scheduling & propagation, water extinguish sound/smoke on
//!   random tick, and closest `MapColor`.
//! - 5 `CryingObsidianOverrideBlock`s: `dripping_obsidian_tear` particles on client
//!   `block_animate_tick` (1-in-5 chance, non-UP faces), closest `MapColor`.
//! - 10 `PillarColoredBlock`s: axis orientation from clicked face on placement,
//!   axis rotation in structure templates, `allow_spawns=false` default, closest `MapColor`.
//! - 110 `ColoredBlock`s: `allow_spawns=false` natural spawn prevention, closest `MapColor`.
//! - 2 `ConnectedOverrideBlock`s: gray tooltip line (`block.xycraft_override.<id>.tooltip.0`).
//! - Commands: `/xycraft_override info`, `/xycraft_override list <category:word>`,
//!   `/xycraft_override check <block:id>`.

pub mod rules;
mod game;

use mod_api::*;
use rules::{BlockKind, XyColor};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

const COMMANDS: &[&str] = &[
    "xycraft_override info",
    "xycraft_override list <category:word>",
    "xycraft_override check <block:id>",
];

/// Shared runtime state across hooks and Parts.
#[derive(Default)]
pub struct State {
    /// Entities that stepped on a colored magma block since the last server tick.
    /// `block_step_on` has no `ServerHost`, so damage is applied in `server_tick`.
    pending_magma_hits: Mutex<Vec<(String, i32)>>,
    /// Registered `BlockKey` per magma block ID (for `schedule_block_tick`).
    magma_keys: Mutex<HashMap<String, BlockKey>>,
    /// Cached default `BlockState` IDs for the 5 colored magma blocks (`block_step_on` filter).
    magma_states: Mutex<Vec<BlockState>>,
    /// Particle key for `minecraft:smoke` (sent by `MagmaPart::random_tick`).
    smoke_particle: OnceLock<ParticleKey>,
    /// Particle key for `minecraft:dripping_obsidian_tear` (sent by `block_animate_tick`).
    tear_particle: OnceLock<ParticleKey>,
    /// Fluid key for `minecraft:water` (used to filter `MagmaPart::random_tick` extinguish checks).
    water_fluid: OnceLock<FluidKey>,
}

impl State {
    fn lock_hits(&self) -> std::sync::MutexGuard<'_, Vec<(String, i32)>> {
        self.pending_magma_hits
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    fn is_water_key(&self, amount: u8, fluid: FluidKey) -> bool {
        amount > 0 && self.water_fluid.get() == Some(&fluid)
    }

    fn is_water_fluid(&self, fluid: &FluidState) -> bool {
        self.is_water_key(fluid.amount, fluid.fluid)
    }

    fn magma_key(&self, id: &str) -> Option<BlockKey> {
        self.magma_keys
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(id)
            .copied()
    }

    fn cache_magma_states(&self, host: &dyn Host) {
        let mut states = self
            .magma_states
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        states.clear();
        for spec in rules::blocks_of_kind(BlockKind::Magma) {
            if let Some(st) = host.block_state_id(&spec.id) {
                states.push(st);
            }
        }
    }

    fn is_magma_state(&self, state: BlockState) -> bool {
        self.magma_states
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .contains(&state)
    }
}

/// Apply `hot_floor` damage to every queued living entity not stepping carefully.
fn process_magma_hits(state: &State, host: &mut dyn ServerHost) {
    let pending: Vec<(String, i32)> = {
        let mut q = state.lock_hits();
        std::mem::take(&mut *q)
    };
    for (_dimension, entity_id) in pending {
        let Ok(id_u32) = u32::try_from(entity_id) else {
            continue;
        };
        let Some(entity) = host.entity(id_u32) else {
            continue;
        };
        let Some(living) = host.living(entity) else {
            continue;
        };
        let sneaking = entity.is_shift_key_down(host).unwrap_or(false)
            || entity.is_crouching(host).unwrap_or(false);
        if rules::should_magma_damage(true, sneaking) {
            let _ = living.entity().hurt(
                host,
                "minecraft:hot_floor",
                rules::MAGMA_HOT_FLOOR_DAMAGE,
                None,
                None,
            );
        }
    }
}

/// Part for `MagmaOverrideBlock` (5 colored magma blocks).
struct MagmaPart {
    state: Arc<State>,
    color: XyColor,
}

#[horizon_part]
impl BlockPart for MagmaPart {
    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        if let Some(id) = level.state_block(event.state)
            && let Some(key) = self.state.magma_key(id)
        {
            level.schedule_block_tick(
                game::pos_array(event.pos),
                key,
                rules::MAGMA_BUBBLE_TICK_DELAY,
            );
        }
        Flow::Continue
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let is_up = event.direction == Direction::Up;
        let neighbour_is_water = level.state_block(event.neighbour) == Some("minecraft:water");
        if rules::should_schedule_bubble_tick(is_up, neighbour_is_water)
            && let Some(id) = level.state_block(event.state)
            && let Some(key) = self.state.magma_key(id)
        {
            level.schedule_block_tick(
                game::pos_array(event.pos),
                key,
                rules::MAGMA_BUBBLE_TICK_DELAY,
            );
        }
        None
    }

    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        let Some(bubble_state) = level.block_state_id("minecraft:bubble_column[drag=true]") else {
            return Flow::Cancel;
        };
        let base = game::pos_array(event.pos);
        let mut scan: Vec<(String, Option<String>)> = Vec::new();
        for dy in 1..=(rules::MAX_BUBBLE_COLUMN_HEIGHT as i32) {
            let p = [base[0], base[1] + dy, base[2]];
            let Some(st) = level.block_state(p) else {
                break;
            };
            let Some(name) = level.state_block(st).map(str::to_owned) else {
                break;
            };
            let drag = level.state_property(st, "drag").map(str::to_owned);
            let is_column_or_water = name == "minecraft:water" || name == "minecraft:bubble_column";
            scan.push((name, drag));
            if !is_column_or_water {
                break;
            }
        }
        let borrowed: Vec<(&str, Option<&str>)> = scan
            .iter()
            .map(|(n, d)| (n.as_str(), d.as_deref()))
            .collect();
        let offsets = rules::bubble_column_offsets_to_set(&borrowed);
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        for dy in offsets {
            let target = [base[0], base[1] + dy, base[2]];
            let _ = level.set_block(target, bubble_state, flags);
        }
        Flow::Cancel
    }

    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        // Matches MagmaOverrideBlock.randomTick: check if fluid at pos can extinguish (water, not lava).
        let pos = game::pos_array(event.pos);
        let has_water = level
            .fluid_state(pos)
            .is_some_and(|f| self.state.is_water_fluid(&f));
        if !has_water {
            return Flow::Cancel;
        }
        let (r1, r2) = if let Some(mut rng) = level.random() {
            let a = rng.next_float();
            let b = rng.next_float();
            level.set_random(rng);
            (a, b)
        } else {
            (0.5, 0.5)
        };
        let pitch = rules::extinguish_sound_pitch(r1, r2);
        let center = [
            f64::from(pos[0]) + 0.5,
            f64::from(pos[1]) + 0.5,
            f64::from(pos[2]) + 0.5,
        ];
        let above = [
            f64::from(pos[0]) + 0.5,
            f64::from(pos[1] + 1) + 0.25,
            f64::from(pos[2]) + 0.5,
        ];
        level.play_sound(
            "minecraft:block.fire.extinguish",
            center,
            SoundSource::Blocks as usize,
            0.5,
            pitch,
        );
        if let Some(smoke) = self.state.smoke_particle.get().copied() {
            level.send_particles(
                &ParticleOptions::simple(smoke),
                None,
                above,
                [0.5, 0.25, 0.5],
                0.0,
                1,
            );
        }
        Flow::Cancel
    }

    fn map_color(&self, _host: &dyn Host, event: &mut MapColorEvent) {
        event.color = self.color.map_color_id();
    }
}

/// Part for `PillarColoredBlock` (10 colored pillar blocks with `axis` + `allow_spawns`).
struct PillarPart {
    color: XyColor,
}

#[horizon_part]
impl BlockPart for PillarPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let axis = rules::axis_from_face_step(game::direction_step(event.context.face));
        let next = level.state_with_property(event.state, "axis", axis)?;
        Some(Some(next))
    }

    fn rotate(&self, context: &dyn WorldgenHost, event: &mut RotateEvent<'_>) {
        let turns = game::rotation_quarter_turns(event.rotation);
        if turns == 0 {
            return;
        }
        if let Some(current) = context.state_property(event.state, "axis") {
            let next_axis = rules::rotate_pillar_axis(&current, turns);
            if let Some(next_state) = context.state_with_property(event.state, "axis", next_axis) {
                *event.rotated = next_state;
            }
        }
    }

    fn map_color(&self, _host: &dyn Host, event: &mut MapColorEvent) {
        event.color = self.color.map_color_id();
    }
}

/// Part for standard `ColoredBlock` and `CryingObsidianOverrideBlock` (closest `MapColor`).
struct ColoredPart {
    color: XyColor,
}

#[horizon_part]
impl BlockPart for ColoredPart {
    fn map_color(&self, _host: &dyn Host, event: &mut MapColorEvent) {
        event.color = self.color.map_color_id();
    }
}

/// Client tooltip part for `ConnectedOverrideBlock` (`smooth_smooth_stone`, `smooth_polished_tuff`).
struct ConnectedTooltipPart {
    key: String,
}

#[horizon_part]
impl ItemPart for ConnectedTooltipPart {
    fn tooltip(&self, _host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        event.lines.push((
            Text::translate(self.key.clone(), Vec::new()),
            rules::TOOLTIP_COLOR_GRAY,
        ));
    }
}

/// Dispatch `/xycraft_override ...` from a raw subcommand + optional argument string.
fn format_command_reply(subcmd: Option<&str>, arg: Option<&str>) -> String {
    match subcmd {
        Some("info") => {
            let magma = rules::blocks_of_kind(BlockKind::Magma).len();
            let obsidian = rules::blocks_of_kind(BlockKind::CryingObsidian).len();
            let pillars = rules::blocks_of_kind(BlockKind::Pillar).len();
            let connected = rules::blocks_of_kind(BlockKind::Connected).len();
            let colored = rules::blocks_of_kind(BlockKind::Colored).len();
            format!(
                "[xycraft_override] {} blocks ({} families): colored={}, pillar={}, magma={}, crying_obsidian={}, connected={}",
                rules::TOTAL_BLOCKS,
                rules::TOTAL_FAMILIES,
                colored,
                pillars,
                magma,
                obsidian,
                connected
            )
        }
        Some("list") => {
            let cat = arg.unwrap_or("all");
            match rules::parse_kind_filter(cat) {
                Some(kind_opt) => {
                    let list: Vec<String> = rules::all_blocks()
                        .into_iter()
                        .filter(|b| kind_opt.is_none_or(|k| b.family.kind == k))
                        .map(|b| b.id)
                        .collect();
                    let preview: Vec<&str> = list.iter().take(12).map(String::as_str).collect();
                    if list.len() > 12 {
                        format!(
                            "[xycraft_override] {} ({}): {} ... (+{} more)",
                            cat,
                            list.len(),
                            preview.join(", "),
                            list.len() - 12
                        )
                    } else {
                        format!(
                            "[xycraft_override] {} ({}): {}",
                            cat,
                            list.len(),
                            preview.join(", ")
                        )
                    }
                }
                None => format!(
                    "[xycraft_override] Unknown category '{cat}'. Use: all, colored, pillar, magma, crying_obsidian, connected"
                ),
            }
        }
        Some("check") => {
            let target = arg.unwrap_or("");
            rules::format_block_report(target)
                .unwrap_or_else(|| format!("[xycraft_override] Unknown block: {target}"))
        }
        _ => "[xycraft_override] Usage: /xycraft_override info | list <category> | check <block:id>"
            .to_string(),
    }
}

/// Run `/xycraft_override ...` from a Horizon `CommandInvocation`.
fn run_invocation(command: &CommandInvocation) -> Option<String> {
    if command.literals.first().map(String::as_str) != Some(rules::MOD_ID) {
        return None;
    }
    let subcmd = command.literals.get(1).map(String::as_str);
    let arg = match subcmd {
        Some("list") => match command.argument("category") {
            Some(CommandArgumentValue::String(s)) => Some(s.clone()),
            _ => None,
        },
        Some("check") => match command.argument("block") {
            Some(CommandArgumentValue::Id(id)) => Some(id.to_string()),
            Some(CommandArgumentValue::String(s)) => Some(s.clone()),
            _ => None,
        },
        _ => None,
    };
    Some(format_command_reply(subcmd, arg.as_deref()))
}

#[cfg(test)]
fn run_command(raw: &str) -> Option<Option<String>> {
    let args = game::parse_command_args(raw);
    if args.first().copied() != Some(rules::MOD_ID) {
        return None;
    }
    Some(Some(format_command_reply(
        args.get(1).copied(),
        args.get(2).copied(),
    )))
}

#[derive(Default)]
pub struct XycraftOverride {
    s: Arc<State>,
}

#[mod_api::horizon_mod]
impl Hooks for XycraftOverride {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let _ = self.s.smoke_particle.set(r.particle_key("minecraft:smoke"));
        let _ = self
            .s
            .tear_particle
            .set(r.particle_key("minecraft:dripping_obsidian_tear"));
        let _ = self.s.water_fluid.set(r.fluid_key("minecraft:water"));

        let mut magma_keys = self.s.magma_keys.lock().unwrap_or_else(|e| e.into_inner());
        for spec in rules::all_blocks() {
            let bkey = r.block_key(&spec.id);
            match (spec.family.kind, spec.color) {
                (BlockKind::Magma, Some(color)) => {
                    magma_keys.insert(spec.id.clone(), bkey);
                    r.block_part(
                        bkey,
                        MagmaPart {
                            state: self.s.clone(),
                            color,
                        },
                    );
                }
                (BlockKind::Pillar, Some(color)) => {
                    r.block_part(bkey, PillarPart { color });
                }
                (BlockKind::Colored | BlockKind::CryingObsidian, Some(color)) => {
                    r.block_part(bkey, ColoredPart { color });
                }
                (BlockKind::Connected, None) => {
                    if let Some(key) = rules::tooltip_key(&spec.id) {
                        let ikey = r.item_key(&spec.id);
                        r.item_part(ikey, ConnectedTooltipPart { key });
                    }
                }
                _ => {}
            }
        }
    }

    fn server_started(&self, host: &mut dyn ServerHost, _event: &mut ServerStartedEvent) {
        self.s.cache_magma_states(host);
    }

    fn block_step_on(&self, event: &mut BlockStepOnEvent<'_>) {
        if self.s.is_magma_state(event.state) {
            self.s
                .lock_hits()
                .push((event.dimension.to_owned(), event.entity));
        }
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            process_magma_hits(&self.s, host);
        }
    }

    fn finalize_spawn(&self, host: &dyn Host, event: &mut FinalizeSpawnEvent<'_>) -> Flow {
        if !matches!(event.reason, SpawnReason::Natural) {
            return Flow::Continue;
        }
        let Some(level) = host.level(event.dimension) else {
            return Flow::Continue;
        };
        let below = [
            event.pos[0].floor() as i32,
            event.pos[1].floor() as i32 - 1,
            event.pos[2].floor() as i32,
        ];
        let Some(state) = level.block_state(host, below) else {
            return Flow::Continue;
        };
        let Some(state_str) = host.block_state_string(state) else {
            return Flow::Continue;
        };
        let (block_id, allow_spawns) = parse_state_block_and_allow_spawns(&state_str);
        if rules::blocks_natural_spawn(block_id, allow_spawns) {
            event.spawn_cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn block_animate_tick(&self, host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
        let Some(state_str) = host.block_state_string(event.state) else {
            return;
        };
        let block_id = state_str.split('[').next().unwrap_or(&state_str);
        if !rules::is_crying_obsidian_block(block_id) {
            return;
        }
        let Ok(roll) = event
            .random
            .next_int_bound(rules::CRYING_OBSIDIAN_TICK_CHANCE as i32)
        else {
            return;
        };
        let Ok(dir_idx) = event.random.next_int_bound(6) else {
            return;
        };
        let step = rules::DIRECTIONS[dir_idx as usize];
        // ClientHost does not expose neighbor face-sturdiness reads directly; use
        // default non-occluded check so particles emit identically on exposed faces.
        if !rules::should_emit_obsidian_tear(roll as u32, step, false, false) {
            return;
        }
        let rx = event.random.next_double();
        let ry = event.random.next_double();
        let rz = event.random.next_double();
        let Some(offset) = rules::obsidian_tear_offset(step, [rx, ry, rz]) else {
            return;
        };
        let Some(tear) = self.s.tear_particle.get().copied() else {
            return;
        };
        let at = [
            f64::from(event.pos[0]) + offset[0],
            f64::from(event.pos[1]) + offset[1],
            f64::from(event.pos[2]) + offset[2],
        ];
        host.add_particle(&ParticleOptions::simple(tear), at, [0.0, 0.0, 0.0]);
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(*usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match run_invocation(event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }
}

/// Extract `(block_id, allow_spawns_value)` from a serialized block state string.
fn parse_state_block_and_allow_spawns(s: &str) -> (&str, Option<&str>) {
    let Some((id, rest)) = s.split_once('[') else {
        return (s, None);
    };
    let props = rest.trim_end_matches(']');
    let allow = props.split(',').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        if k == "allow_spawns" { Some(v) } else { None }
    });
    (id, allow)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(
            "xycraft_override",
            Box::new(XycraftOverride::default()),
        )];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert_eq!(rules::all_blocks().len(), rules::TOTAL_BLOCKS);
            assert!(rules::is_valid_id(rules::MOD_ID));
        });
    }

    #[test]
    fn commands_report_real_counts_and_blocks() {
        let info = run_command("/xycraft_override info")
            .flatten()
            .expect("info reply");
        assert!(info.contains("132 blocks"));
        assert!(info.contains("28 families"));
        assert!(info.contains("magma=5"));
        assert!(info.contains("crying_obsidian=5"));
        assert!(info.contains("pillar=10"));
        assert!(info.contains("connected=2"));

        let list_magma = run_command("xycraft_override list magma")
            .flatten()
            .expect("list reply");
        assert!(list_magma.contains("xycraft_override:magma_blue"));
        assert!(list_magma.contains("xycraft_override:magma_light"));

        let check = run_command("xycraft_override check xycraft_override:crying_obsidian_red")
            .flatten()
            .expect("check reply");
        assert!(check.contains("kind=crying_obsidian"));
        assert!(check.contains("dragon_immune"));
        assert!(check.contains("needs_diamond_tool"));
        assert!(check.contains("spawn_proof=true"));

        let unknown = run_command("xycraft_override check xycraft_override:does_not_exist")
            .flatten()
            .expect("unknown reply");
        assert!(unknown.contains("Unknown block"));

        assert!(run_command("minecraft:say hi").is_none());
    }

    #[test]
    fn parse_state_extracts_allow_spawns() {
        assert_eq!(
            parse_state_block_and_allow_spawns("xycraft_override:stone_bricks_blue"),
            ("xycraft_override:stone_bricks_blue", None)
        );
        assert_eq!(
            parse_state_block_and_allow_spawns(
                "xycraft_override:purpur_pillar_red[allow_spawns=false,axis=y]"
            ),
            ("xycraft_override:purpur_pillar_red", Some("false"))
        );
        assert_eq!(
            parse_state_block_and_allow_spawns(
                "xycraft_override:chiseled_wood_pillar_dark[allow_spawns=true,axis=x]"
            ),
            ("xycraft_override:chiseled_wood_pillar_dark", Some("true"))
        );
    }

    #[test]
    fn command_usage_uses_typed_placeholders() {
        for usage in COMMANDS {
            assert!(!usage.contains("<block>"));
            assert!(!usage.contains("<block:word>"));
        }
        assert!(COMMANDS.iter().any(|u| u.contains("<block:id>")));
    }

    #[test]
    fn magma_damage_drain_handles_empty_and_missing_entity() {
        let entries = vec![ModEntry::new(
            "xycraft_override",
            Box::new(XycraftOverride::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let state = State::default();
            state
                .pending_magma_hits
                .lock()
                .unwrap()
                .push(("minecraft:overworld".into(), 9999));
            process_magma_hits(&state, &mut host);
            assert!(state.pending_magma_hits.lock().unwrap().is_empty());
        });
    }

    #[test]
    fn water_fluid_filter_rejects_empty_and_lava() {
        struct CaptureFluids {
            water: Arc<OnceLock<FluidKey>>,
            lava: Arc<OnceLock<FluidKey>>,
        }
        #[mod_api::__subscriptions]
        impl Hooks for CaptureFluids {
            fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
                let _ = self.water.set(r.fluid_key("minecraft:water"));
                let _ = self.lava.set(r.fluid_key("minecraft:lava"));
            }
        }
        let water_out = Arc::new(OnceLock::new());
        let lava_out = Arc::new(OnceLock::new());
        let entries = vec![ModEntry::new(
            "xycraft_override",
            Box::new(CaptureFluids {
                water: water_out.clone(),
                lava: lava_out.clone(),
            }),
        )];
        testing::with_mods(entries.into(), || {
            let water_key = *water_out.get().expect("water key registered");
            let lava_key = *lava_out.get().expect("lava key registered");
            let state = State::default();
            assert!(!state.is_water_key(0, water_key));
            assert!(!state.is_water_key(8, water_key));
            let _ = state.water_fluid.set(water_key);
            assert!(state.is_water_key(8, water_key));
            assert!(state.is_water_key(3, water_key));
            assert!(!state.is_water_key(8, lava_key));
            assert!(!state.is_water_key(0, water_key));
        });
    }

    #[test]
    fn list_and_check_cover_all_categories() {
        for (cat, expected_count) in [
            ("all", "(132)"),
            ("colored", "(110)"),
            ("pillar", "(10)"),
            ("magma", "(5)"),
            ("crying_obsidian", "(5)"),
            ("connected", "(2)"),
        ] {
            let reply = run_command(&format!("xycraft_override list {cat}"))
                .flatten()
                .expect("list reply");
            assert!(
                reply.contains(expected_count),
                "cat={cat} reply={reply}"
            );
        }
        let bad = run_command("xycraft_override list bogus")
            .flatten()
            .expect("bad category reply");
        assert!(bad.contains("Unknown category"));

        let conn = run_command("xycraft_override check xycraft_override:smooth_smooth_stone")
            .flatten()
            .expect("connected check");
        assert!(conn.contains("kind=connected"));
        assert!(conn.contains("spawn_proof=false"));

        let pillar = run_command("xycraft_override check xycraft_override:purpur_pillar_blue")
            .flatten()
            .expect("pillar check");
        assert!(pillar.contains("kind=pillar"));
        assert!(pillar.contains("xycraft_override:purpur_blocks"));

        let usage = run_command("xycraft_override")
            .flatten()
            .expect("usage reply");
        assert!(usage.contains("Usage:"));
    }

    #[test]
    fn connected_tooltip_key_matches_upstream_lang() {
        for id in [
            "xycraft_override:smooth_smooth_stone",
            "xycraft_override:smooth_polished_tuff",
        ] {
            let key = rules::tooltip_key(id).expect("connected tooltip key");
            assert!(
                key.ends_with(".tooltip.0"),
                "expected .tooltip.0 suffix matching en_us.json, got {key}"
            );
        }
    }
}
