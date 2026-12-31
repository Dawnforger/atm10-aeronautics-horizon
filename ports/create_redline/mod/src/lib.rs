//! Horizon port of Create: Redline (`create_redline`).
//!
//! - Clean standalone `.hmod` using Horizon's `KINETIC` (`horizon:kinetic`) capability.
//! - Allthemodium / Vibranium / Unobtainium shafts, cogwheels, large cogwheels, and gearboxes
//!   rated for 1,024 / 4,096 / 16,384 RPM with state-driven glow light levels.
//! - 3x3 Steam Redliner multiblock turbine reading `create:fluid_tank` and
//!   `create:blaze_burner[blaze=seething]` directly from the world.
//! - Client-side `BlockEntityPart::block_entity_submit` rotating models clamped to `max_visual_rpm`.

mod game;
pub mod rules;

use game::{
    block_id_at, block_id_from_state, break_block_with_drops, dim_id, lock, prop_from_level,
    prop_from_server, set_block, tell,
};
use mod_api::*;
use rules::{
    Axis, BoilerProbe, BoilerStatus, Face, KineticTier, PartKind, RedlineConfig, RedlineNode,
    ResolvedNode,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

pub const MOD_ID: &str = "create_redline";
pub const COMMANDS: &[&str] = &[
    "redline status",
    "redline inspect <pos:block_pos>",
    "redline give_turbine <tier:word>",
    "redline config <key:word> <val:number>",
    "redline set_rpm <pos:block_pos> <rpm:number>",
];

#[derive(Clone, Debug)]
struct PlacedNode {
    node: RedlineNode,
    resolved: ResolvedNode,
    injected_rpm: Option<f32>,
    boiler_status: BoilerStatus,
    rotor_tier: KineticTier,
}

#[derive(Default)]
struct State {
    config: Mutex<RedlineConfig>,
    nodes: Mutex<BTreeMap<(String, [i32; 3]), PlacedNode>>,
    /// Maps each 3x3 structural filler block position to its turbine core position.
    structures: Mutex<BTreeMap<(String, [i32; 3]), [i32; 3]>>,
    /// Cached speeds for client-side `block_entity_submit` rendering.
    client_speeds: Mutex<BTreeMap<[i32; 3], (f32, Axis, PartKind, KineticTier, Face)>>,
    /// Cached client-side `ModelRef`s for the 4 Steam Redliner rotor models.
    rotor_models: Mutex<BTreeMap<KineticTier, ModelRef>>,
    /// Pending 3x3 turbine housing expansions.
    pending_expand: Mutex<Vec<(String, [i32; 3], Face)>>,
    /// Pending 3x3 teardowns when a core or structural block breaks.
    pending_teardown: Mutex<Vec<(String, [i32; 3])>>,
    tick_counter: Mutex<u64>,
}

fn block_spec(id: &str) -> Option<(PartKind, KineticTier)> {
    let path = id.strip_prefix("create_redline:")?;
    if path == "steam_redliner" {
        return Some((PartKind::SteamRedliner, KineticTier::Base));
    }
    for tier in [
        KineticTier::Allthemodium,
        KineticTier::Vibranium,
        KineticTier::Unobtainium,
    ] {
        let p = tier.as_str();
        if let Some(rest) = path.strip_prefix(p).and_then(|s| s.strip_prefix('_')) {
            let kind = match rest {
                "shaft" => PartKind::Shaft,
                "cogwheel" => PartKind::Cogwheel,
                "large_cogwheel" => PartKind::LargeCogwheel,
                "gearbox" => PartKind::Gearbox,
                _ => continue,
            };
            return Some((kind, tier));
        }
    }
    None
}

fn axis_to_direction(axis: Axis) -> Direction {
    match axis {
        Axis::X => Direction::East,
        Axis::Y => Direction::Up,
        Axis::Z => Direction::South,
    }
}

fn to_kinetic_node(n: &RedlineNode) -> KineticNode {
    let dir = axis_to_direction(n.axis);
    let mut kn = match n.kind {
        PartKind::Cogwheel => KineticNode::cog(dir),
        PartKind::LargeCogwheel => KineticNode::cog(dir).with_speed_factor(0.5),
        _ => KineticNode::shaft(dir),
    };
    if n.generated_rpm != 0.0 {
        kn = kn.generating(n.generated_rpm, n.stress_capacity);
    }
    if n.stress_impact > 0.0 {
        kn = kn.consuming(n.stress_impact);
    }
    kn
}

fn evaluate_boiler_in_world(
    host: &dyn ServerHost,
    level: LevelRef,
    core: [i32; 3],
    facing: Face,
) -> BoilerStatus {
    let Some(min_corner) = rules::expected_tank_min_corner(core, facing) else {
        return BoilerStatus::Misaligned;
    };
    let back = facing.opposite().normal();
    let behind = [core[0] + back[0], core[1] + back[1], core[2] + back[2]];
    if block_id_at(host, level, behind).as_deref() != Some("create:fluid_tank") {
        return BoilerStatus::NoTank;
    }

    let tank_cells = rules::boiler_tank_cells(min_corner);
    let mut tank_count = 0;
    for pos in &tank_cells {
        if block_id_at(host, level, *pos).as_deref() == Some("create:fluid_tank") {
            tank_count += 1;
        }
    }
    let mut oversized = false;
    if tank_count == 27 {
        for dx in -1..=3 {
            for dy in -1..=3 {
                for dz in -1..=3 {
                    if (0..3).contains(&dx) && (0..3).contains(&dy) && (0..3).contains(&dz) {
                        continue;
                    }
                    let on_face = usize::from(!(0..3).contains(&dx))
                        + usize::from(!(0..3).contains(&dy))
                        + usize::from(!(0..3).contains(&dz))
                        == 1;
                    if on_face {
                        let p = [min_corner[0] + dx, min_corner[1] + dy, min_corner[2] + dz];
                        if block_id_at(host, level, p).as_deref() == Some("create:fluid_tank") {
                            oversized = true;
                        }
                    }
                }
            }
        }
    }
    let tank_size = if tank_count == 27 && !oversized {
        [3, 3, 3]
    } else {
        [0, 0, 0]
    };

    let mut seething = 0usize;
    for bp in rules::boiler_burner_cells(min_corner) {
        if let Some(st) = level.block_state(host, bp)
            && block_id_at(host, level, bp).as_deref() == Some("create:blaze_burner")
            && prop_from_server(host, st, "blaze")
                .is_some_and(|v| v.eq_ignore_ascii_case("seething"))
        {
            seething += 1;
        }
    }

    let mut other_turbines = 0usize;
    let mut engines = 0usize;
    let centre = [min_corner[0] + 1, min_corner[1] + 1, min_corner[2] + 1];
    for f in Face::TURBINE_ALLOWED {
        let n = f.normal();
        let slot = [centre[0] + n[0] * 2, centre[1] + n[1] * 2, centre[2] + n[2] * 2];
        if slot != core && block_id_at(host, level, slot).as_deref() == Some("create_redline:steam_redliner") {
            other_turbines += 1;
        }
    }
    for pos in &tank_cells {
        for f in Face::ALL {
            let n = f.normal();
            let adj = [pos[0] + n[0], pos[1] + n[1], pos[2] + n[2]];
            if block_id_at(host, level, adj).as_deref() == Some("create:steam_engine") {
                engines += 1;
            }
        }
    }

    rules::validate_boiler(&BoilerProbe {
        tank_behind: true,
        tank_size,
        centered_on_face: true,
        other_turbines,
        seething_burners: seething,
        steam_engines_attached: engines,
        has_water: true,
    })
}

fn format_node_status(pos: [i32; 3], p: &PlacedNode, cfg: &RedlineConfig) -> String {
    let cap = p.node.tier.max_rpm(cfg.base_max_rpm, cfg.tier_multiplier);
    if p.node.kind == PartKind::SteamRedliner {
        format!(
            "[Redline] Steam Redliner ({}) @ ({},{},{}) — {} | {:.0} RPM | {:.0} SU",
            p.rotor_tier.display_name(),
            pos[0],
            pos[1],
            pos[2],
            p.boiler_status.as_str(),
            p.resolved.signed_rpm.abs(),
            p.resolved.capacity_su
        )
    } else {
        format!(
            "[Redline] {} {} @ ({},{},{}) — {:.0}/{} RPM | glow={} | SU {:.0}/{:.0}{}",
            p.node.tier.display_name(),
            p.node.kind.label(),
            pos[0],
            pos[1],
            pos[2],
            p.resolved.signed_rpm,
            cap,
            p.resolved.glow,
            p.resolved.impact_su,
            p.resolved.capacity_su,
            if p.resolved.overstressed {
                " [OVERSTRESSED]"
            } else if p.resolved.conflicted {
                " [CONFLICT]"
            } else {
                ""
            }
        )
    }
}

fn part_slug(kind: PartKind) -> &'static str {
    match kind {
        PartKind::Shaft => "shaft",
        PartKind::Cogwheel => "cogwheel",
        PartKind::LargeCogwheel => "large_cogwheel",
        PartKind::Gearbox => "gearbox",
        PartKind::SteamRedliner => "steam_redliner",
        PartKind::ExternalMachine => "machine",
    }
}

fn all_kinetic_block_ids() -> Vec<(String, PartKind, KineticTier)> {
    let mut out = Vec::new();
    for tier in [
        KineticTier::Allthemodium,
        KineticTier::Vibranium,
        KineticTier::Unobtainium,
    ] {
        for (slug, kind) in [
            ("shaft", PartKind::Shaft),
            ("cogwheel", PartKind::Cogwheel),
            ("large_cogwheel", PartKind::LargeCogwheel),
            ("gearbox", PartKind::Gearbox),
        ] {
            out.push((format!("create_redline:{}_{slug}", tier.as_str()), kind, tier));
        }
    }
    out.push((
        "create_redline:steam_redliner".to_owned(),
        PartKind::SteamRedliner,
        KineticTier::Base,
    ));
    out
}

fn empty_resolved() -> ResolvedNode {
    ResolvedNode {
        signed_rpm: 0.0,
        capacity_su: 0.0,
        impact_su: 0.0,
        overstressed: false,
        conflicted: false,
        overspeed: false,
        glow: 0,
    }
}

struct RedlineBlockPart {
    s: Arc<State>,
    kind: PartKind,
    tier: KineticTier,
}

#[mod_api::horizon_part]
impl BlockPart for RedlineBlockPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let pos = click.pos;
        let dim = dim_id(click.dimension);
        let cfg = lock(&self.s.config).clone();

        let axis = prop_from_server(host, event.state, "axis")
            .and_then(|v| Axis::parse(&v))
            .unwrap_or(Axis::Y);
        let facing = prop_from_server(host, event.state, "facing")
            .and_then(|v| Face::parse(&v))
            .unwrap_or(Face::North);
        let rotor = prop_from_server(host, event.state, "rotor")
            .and_then(|v| KineticTier::parse(&v))
            .unwrap_or(KineticTier::Base);

        let boiler_status = if self.kind == PartKind::SteamRedliner {
            host.level(&dim)
                .map_or(BoilerStatus::NoTank, |lvl| evaluate_boiler_in_world(host, lvl, pos, facing))
        } else {
            BoilerStatus::NoTank
        };

        let msg = {
            let mut nodes = lock(&self.s.nodes);
            let entry = nodes.entry((dim, pos)).or_insert_with(|| PlacedNode {
                node: RedlineNode {
                    kind: self.kind,
                    tier: if self.kind == PartKind::SteamRedliner {
                        rotor
                    } else {
                        self.tier
                    },
                    axis,
                    facing,
                    generated_rpm: 0.0,
                    stress_capacity: 0.0,
                    stress_impact: 0.0,
                },
                resolved: empty_resolved(),
                injected_rpm: None,
                boiler_status,
                rotor_tier: rotor,
            });
            if self.kind == PartKind::SteamRedliner {
                entry.boiler_status = boiler_status;
            }
            format_node_status(pos, entry, &cfg)
        };
        tell(host, click.player, msg);
        Some(InteractionResult::Success)
    }
}

struct RedlineStructurePart {
    s: Arc<State>,
}

#[mod_api::horizon_part]
impl BlockPart for RedlineStructurePart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let dim = dim_id(event.click.dimension);
        let core = lock(&self.s.structures)
            .get(&(dim.clone(), event.click.pos))
            .copied();
        if let Some(core_pos) = core
            && let Some(p) = lock(&self.s.nodes).get(&(dim, core_pos))
        {
            let cfg = lock(&self.s.config).clone();
            let msg = format_node_status(core_pos, p, &cfg);
            tell(host, event.click.player, msg);
            return Some(InteractionResult::Success);
        }
        None
    }
}

struct TurbineBePart {
    s: Arc<State>,
}

#[mod_api::horizon_part]
impl BlockPart for TurbineBePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for TurbineBePart {
    fn block_entity_submit(&self, _host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let pos = event.pos;
        let Some(&(rpm, _axis, kind, tier, facing)) = lock(&self.s.client_speeds).get(&pos) else {
            return;
        };
        if rpm == 0.0 || kind != PartKind::SteamRedliner {
            return;
        }
        let max_vis = lock(&self.s.config).max_visual_rpm;
        let vis_rpm = rules::visual_speed_clamp(rpm, max_vis);
        let draw: &mut dyn BlockEntityDrawContext = event.draw;
        let angle = advance_angle(0.0, vis_rpm, draw.animation_time() as f32 * 20.0);

        if let Some(model_ref) = lock(&self.s.rotor_models).get(&tier).copied() {
            draw.push();
            draw.rotate_about(facing.axis().unit(), angle, [0.5, 0.5, 0.5]);
            let _ = draw.terrain_model(model_ref, TerrainModelOptions::default());
            draw.pop();
        }
    }
}

fn dim_key_str(host: &dyn Host, key: DimensionKey) -> String {
    if key == DimensionKey::OVERWORLD {
        return "minecraft:overworld".to_owned();
    }
    if key == DimensionKey::NETHER {
        return "minecraft:the_nether".to_owned();
    }
    if key == DimensionKey::END {
        return "minecraft:the_end".to_owned();
    }
    key.id(host).unwrap_or_else(|| "minecraft:overworld".to_owned())
}

fn run_command(state: &State, host: &mut dyn ServerHost, inv: &CommandInvocation) -> Option<String> {
    if inv.literals.first().map(String::as_str) != Some("redline") {
        return None;
    }
    let cfg = lock(&state.config).clone();
    let sub = inv.literals.get(1).map(String::as_str).unwrap_or("status");
    let dim = dim_key_str(host, inv.dimension);

    let msg = match sub {
        "status" => {
            let count = lock(&state.nodes).len();
            format!(
                "[Redline] blocks=14 items=16 nodes={count} caps={}/{}/{} strict={} turbine={:.0}SU",
                KineticTier::Allthemodium.max_rpm(cfg.base_max_rpm, cfg.tier_multiplier),
                KineticTier::Vibranium.max_rpm(cfg.base_max_rpm, cfg.tier_multiplier),
                KineticTier::Unobtainium.max_rpm(cfg.base_max_rpm, cfg.tier_multiplier),
                cfg.strict_attachment,
                cfg.turbine_capacity_su()
            )
        }
        "inspect" => {
            let pos = inv.arguments.iter().find_map(|a| match &a.value {
                CommandArgumentValue::BlockPos(p) => Some([p[0], p[1], p[2]]),
                _ => None,
            });
            if let Some(pos) = pos {
                if let Some(p) = lock(&state.nodes).get(&(dim.clone(), pos)) {
                    format_node_status(pos, p, &cfg)
                } else if let Some(lvl) = host.level(&dim) {
                    let bid = block_id_at(host, lvl, pos).unwrap_or_else(|| "unknown".into());
                    format!("[Redline] Block @ ({},{},{}) = {bid}", pos[0], pos[1], pos[2])
                } else {
                    format!("[Redline] No active level for ({},{},{})", pos[0], pos[1], pos[2])
                }
            } else {
                "[Redline] Usage: /redline inspect <x> <y> <z>".to_owned()
            }
        }
        "give_turbine" => {
            let tier_str = inv
                .arguments
                .iter()
                .find_map(|a| match &a.value {
                    CommandArgumentValue::String(s) => Some(s.as_str()),
                    _ => None,
                })
                .unwrap_or("allthemodium");
            let tier = KineticTier::parse(tier_str).unwrap_or(KineticTier::Allthemodium);
            let rpm = tier.turbine_rpm(
                cfg.turbine_output_rpm,
                cfg.base_max_rpm,
                cfg.tier_multiplier,
            );
            format!(
                "[Redline] Steam Redliner ({}) rated {} RPM / {:.0} SU",
                tier.display_name(),
                rpm,
                cfg.turbine_capacity_su()
            )
        }
        "set_rpm" => {
            let pos = inv.arguments.iter().find_map(|a| match &a.value {
                CommandArgumentValue::BlockPos(p) => Some([p[0], p[1], p[2]]),
                _ => None,
            });
            let rpm = inv.arguments.iter().find_map(|a| match &a.value {
                CommandArgumentValue::Number(v) => Some(*v as f32),
                _ => None,
            });
            if let (Some(pos), Some(rpm)) = (pos, rpm) {
                if let Some(p) = lock(&state.nodes).get_mut(&(dim, pos)) {
                    p.injected_rpm = Some(rpm);
                    format!("[Redline] Set ({},{},{}) source RPM = {rpm:.0}", pos[0], pos[1], pos[2])
                } else {
                    format!("[Redline] No Redline node at ({},{},{})", pos[0], pos[1], pos[2])
                }
            } else {
                "[Redline] Usage: /redline set_rpm <x> <y> <z> <rpm>".to_owned()
            }
        }
        "config" => {
            let key = inv.arguments.iter().find_map(|a| match &a.value {
                CommandArgumentValue::String(s) => Some(s.as_str()),
                _ => None,
            });
            let val = inv.arguments.iter().find_map(|a| match &a.value {
                CommandArgumentValue::Number(v) => Some(*v),
                _ => None,
            });
            match (key, val) {
                (Some("strict"), Some(v)) => {
                    lock(&state.config).strict_attachment = v != 0.0;
                    format!("[Redline] strict_attachment = {}", v != 0.0)
                }
                (Some("multiplier"), Some(v)) => {
                    let clamped = v.clamp(0.1, 64.0);
                    lock(&state.config).turbine_multiplier = clamped;
                    format!("[Redline] turbine_multiplier = {clamped}")
                }
                (Some("max_visual_rpm"), Some(v)) => {
                    let clamped = v.clamp(0.0, 65536.0) as f32;
                    lock(&state.config).max_visual_rpm = clamped;
                    format!("[Redline] max_visual_rpm = {clamped}")
                }
                _ => "[Redline] Config keys: strict | multiplier | max_visual_rpm".to_owned(),
            }
        }
        _ => "[Redline] Subcommands: status | inspect <pos> | give_turbine <tier> | set_rpm <pos> <rpm> | config <k> <v>".to_owned(),
    };
    Some(msg)
}

#[derive(Default)]
pub struct CreateRedline {
    s: Arc<State>,
}

#[mod_api::horizon_mod]
impl Hooks for CreateRedline {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        let blocks = all_kinetic_block_ids();
        for (id, kind, tier) in blocks {
            let key = r.block_key(&id);
            r.block_part(
                key,
                RedlineBlockPart {
                    s: self.s.clone(),
                    kind,
                    tier,
                },
            );

            let s_cap = self.s.clone();
            r.block_capability(&KINETIC, &key, move |host, at, state, _entity| {
                let axis = prop_from_server(host, state, "axis")
                    .and_then(|v| Axis::parse(&v))
                    .unwrap_or_else(|| {
                        prop_from_server(host, state, "facing")
                            .and_then(|v| Face::parse(&v))
                            .map_or(Axis::Y, Face::axis)
                    });
                let facing = prop_from_server(host, state, "facing")
                    .and_then(|v| Face::parse(&v))
                    .unwrap_or(Face::North);
                let dim = dim_key_str(host, at.level.dimension());
                let cached = lock(&s_cap.nodes).get(&(dim, at.pos)).map(|p| p.node);
                let rn = cached.unwrap_or(RedlineNode {
                    kind,
                    tier,
                    axis,
                    facing,
                    generated_rpm: 0.0,
                    stress_capacity: 0.0,
                    stress_impact: 0.0,
                });
                Some(Box::new(FixedKineticHandler::new(to_kinetic_node(&rn))))
            });
        }

        let struct_key = r.block_key("create_redline:steam_redliner_structure");
        r.block_part(
            struct_key,
            RedlineStructurePart {
                s: self.s.clone(),
            },
        );

        let be_kind = r
            .block_entity_type("create_redline:steam_redliner")
            .blocks(&["create_redline:steam_redliner"])
            .build();
        let _ = r.block_entity_part(
            &be_kind,
            TurbineBePart {
                s: self.s.clone(),
            },
        );
    }

    fn standalone_models(&self, _cx: &RegistrationContext, event: &mut StandaloneModelsEvent<'_>) {
        event
            .models
            .push("create_redline:block/steam_redliner/rotor_base".to_owned());
        event
            .models
            .push("create_redline:block/steam_redliner/rotor_allthemodium".to_owned());
        event
            .models
            .push("create_redline:block/steam_redliner/rotor_vibranium".to_owned());
        event
            .models
            .push("create_redline:block/steam_redliner/rotor_unobtainium".to_owned());
    }

    fn world_lifecycle(&self, _host: &mut dyn ServerHost, _event: &mut WorldLifecycleEvent<'_>) {
        lock(&self.s.nodes).clear();
        lock(&self.s.structures).clear();
        lock(&self.s.pending_expand).clear();
        lock(&self.s.pending_teardown).clear();
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        for &usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        match run_command(&self.s, host, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }

    fn block_changed(&self, level: &dyn LevelHost, event: &mut BlockChangedEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let dim = dim_id(event.dimension);
        let old_id = block_id_from_state(level, event.old);
        let new_id = block_id_from_state(level, event.new);

        if old_id == "create_redline:steam_redliner" && new_id != old_id {
            lock(&self.s.nodes).remove(&(dim.clone(), pos));
            let old_face = prop_from_level(level, event.old, "facing")
                .and_then(|v| Face::parse(&v))
                .unwrap_or(Face::North);
            for (hp, _) in rules::housing_positions(pos, old_face.axis()) {
                lock(&self.s.structures).remove(&(dim.clone(), hp));
                lock(&self.s.pending_teardown).push((dim.clone(), hp));
            }
        } else if old_id == "create_redline:steam_redliner_structure" && new_id != old_id {
            if let Some(core) = lock(&self.s.structures).remove(&(dim.clone(), pos)) {
                lock(&self.s.pending_teardown).push((dim.clone(), core));
            }
        } else if block_spec(&old_id).is_some() && new_id != old_id {
            lock(&self.s.nodes).remove(&(dim.clone(), pos));
        }

        if let Some((kind, tier)) = block_spec(&new_id) {
            let axis = prop_from_level(level, event.new, "axis")
                .and_then(|v| Axis::parse(&v))
                .unwrap_or_else(|| {
                    prop_from_level(level, event.new, "facing")
                        .and_then(|v| Face::parse(&v))
                        .map_or(Axis::Y, Face::axis)
                });
            let facing = prop_from_level(level, event.new, "facing")
                .and_then(|v| Face::parse(&v))
                .unwrap_or(Face::North);
            let rotor = prop_from_level(level, event.new, "rotor")
                .and_then(|v| KineticTier::parse(&v))
                .unwrap_or(KineticTier::Base);

            let node = RedlineNode {
                kind,
                tier: if kind == PartKind::SteamRedliner {
                    rotor
                } else {
                    tier
                },
                axis,
                facing,
                generated_rpm: 0.0,
                stress_capacity: 0.0,
                stress_impact: 0.0,
            };
            let mut nodes = lock(&self.s.nodes);
            if !nodes.contains_key(&(dim.clone(), pos)) {
                nodes.insert(
                    (dim.clone(), pos),
                    PlacedNode {
                        node,
                        resolved: empty_resolved(),
                        injected_rpm: None,
                        boiler_status: BoilerStatus::NoTank,
                        rotor_tier: rotor,
                    },
                );
            }
            if kind == PartKind::SteamRedliner {
                lock(&self.s.pending_expand).push((dim, pos, facing));
            }
        }
    }

    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        let HostSide::Server(host) = host else {
            return;
        };
        if !event.level.in_place(host) {
            return;
        }
        let dim = dim_key_str(host, event.level.dimension());

        // 1. Expand newly placed Steam Redliner cores into their 3x3 face housing.
        let expands: Vec<_> = lock(&self.s.pending_expand).drain(..).collect();
        for (edim, core, facing) in expands {
            if edim != dim {
                continue;
            }
            for (hp, to_core) in rules::housing_positions(core, facing.axis()) {
                let cur = block_id_at(host, event.level, hp);
                if matches!(cur.as_deref(), Some("minecraft:air") | None) {
                    let st_name = format!(
                        "create_redline:steam_redliner_structure[facing={}]",
                        to_core.as_str()
                    );
                    if set_block(host, event.level, hp, &st_name) {
                        lock(&self.s.structures).insert((dim.clone(), hp), core);
                    }
                }
            }
        }

        // 2. Process teardowns when any turbine block breaks.
        let teardowns: Vec<_> = lock(&self.s.pending_teardown).drain(..).collect();
        for (tdim, pos) in teardowns {
            if tdim != dim {
                continue;
            }
            let cur = block_id_at(host, event.level, pos);
            if cur.as_deref() == Some("create_redline:steam_redliner_structure") {
                let _ = set_block(host, event.level, pos, "minecraft:air");
            } else if cur.as_deref() == Some("create_redline:steam_redliner") {
                break_block_with_drops(host, event.level, pos);
            }
        }

        // 3. Periodically validate boilers and solve kinetic networks (every 10 ticks).
        let tick = {
            let mut c = lock(&self.s.tick_counter);
            *c += 1;
            *c
        };
        if tick % 10 != 0 {
            return;
        }

        let cfg = lock(&self.s.config).clone();
        let mut solver_input: BTreeMap<[i32; 3], RedlineNode> = BTreeMap::new();
        let mut active_keys: Vec<[i32; 3]> = Vec::new();
        let mut boiler_updates: Vec<([i32; 3], BoilerStatus)> = Vec::new();

        {
            let nodes = lock(&self.s.nodes);
            for ((nd, pos), placed) in nodes.iter() {
                if nd != &dim {
                    continue;
                }
                active_keys.push(*pos);
                let mut n = placed.node;
                if n.kind == PartKind::SteamRedliner {
                    let status = evaluate_boiler_in_world(host, event.level, *pos, n.facing);
                    boiler_updates.push((*pos, status));
                    if status == BoilerStatus::Running {
                        n.generated_rpm = placed.rotor_tier.turbine_rpm(
                            cfg.turbine_output_rpm,
                            cfg.base_max_rpm,
                            cfg.tier_multiplier,
                        ) as f32;
                        n.stress_capacity = cfg.turbine_capacity_su() as f32;
                    } else if let Some(inj) = placed.injected_rpm {
                        n.generated_rpm = inj;
                        n.stress_capacity = cfg.turbine_capacity_su() as f32;
                    }
                } else if let Some(inj) = placed.injected_rpm {
                    n.generated_rpm = inj;
                    n.stress_capacity = cfg.turbine_capacity_su() as f32;
                }
                solver_input.insert(*pos, n);
            }
        }

        if solver_input.is_empty() {
            return;
        }

        // Probe adjacent external horizon:kinetic nodes for interop.
        let mut visited_ext = BTreeSet::new();
        for &pos in &active_keys {
            for f in Face::ALL {
                let st = f.normal();
                let adj = [pos[0] + st[0], pos[1] + st[1], pos[2] + st[2]];
                if solver_input.contains_key(&adj) || !visited_ext.insert(adj) {
                    continue;
                }
                if let Some(handler) = event.level.capability(host, &KINETIC, adj, None)
                    && let Some(kn) = handler.kinetic(host)
                {
                    let ext_axis = match kn.axis {
                        Direction::East | Direction::West => Axis::X,
                        Direction::Up | Direction::Down => Axis::Y,
                        Direction::North | Direction::South => Axis::Z,
                    };
                    solver_input.insert(
                        adj,
                        RedlineNode {
                            kind: PartKind::ExternalMachine,
                            tier: KineticTier::Unobtainium,
                            axis: ext_axis,
                            facing: Face::Up,
                            generated_rpm: kn.generated_speed_rpm,
                            stress_capacity: kn.stress_capacity,
                            stress_impact: kn.stress_impact,
                        },
                    );
                }
            }
        }

        let (resolved_map, overspeed_breaks) = rules::solve_networks(&solver_input, &cfg);
        let mut glow_updates: Vec<([i32; 3], String, Axis, u8)> = Vec::new();
        let mut client_snapshot = BTreeMap::new();

        {
            let mut nodes = lock(&self.s.nodes);
            for (pos, status) in boiler_updates {
                if let Some(p) = nodes.get_mut(&(dim.clone(), pos)) {
                    p.boiler_status = status;
                }
            }
            for pos in &active_keys {
                if let (Some(p), Some(res)) =
                    (nodes.get_mut(&(dim.clone(), *pos)), resolved_map.get(pos))
                {
                    let prev_glow = p.resolved.glow;
                    p.resolved = *res;
                    if p.node.kind.is_transmission() && prev_glow != res.glow {
                        glow_updates.push((
                            *pos,
                            format!(
                                "create_redline:{}_{}",
                                p.node.tier.as_str(),
                                part_slug(p.node.kind)
                            ),
                            p.node.axis,
                            res.glow,
                        ));
                    }
                    client_snapshot.insert(
                        *pos,
                        (
                            res.signed_rpm,
                            p.node.axis,
                            p.node.kind,
                            p.rotor_tier,
                            p.node.facing,
                        ),
                    );
                }
            }
        }

        *lock(&self.s.client_speeds) = client_snapshot;

        for (pos, bid, axis, glow) in glow_updates {
            let st_name = format!("{bid}[axis={},glow={glow}]", axis.as_str());
            let _ = set_block(host, event.level, pos, &st_name);
        }

        for pos in overspeed_breaks {
            if solver_input
                .get(&pos)
                .is_some_and(|n| n.kind.is_transmission())
            {
                break_block_with_drops(host, event.level, pos);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn block_spec_parses_all_13_kinetic_blocks() {
        let blocks = all_kinetic_block_ids();
        assert_eq!(blocks.len(), 13);
        for (id, kind, tier) in blocks {
            assert_eq!(block_spec(&id), Some((kind, tier)));
        }
    }

    #[test]
    fn registers_and_handles_status_command() {
        let entries = vec![ModEntry::new(
            MOD_ID,
            Box::new(CreateRedline::default()),
        )];
        testing::with_mods(entries.into(), || {
            let _phase = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
            let state = State::default();
            let mut host = FakeHost::new();
            let inv = CommandInvocation::new(
                vec!["redline".into(), "status".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let out = run_command(&state, &mut host, &inv).unwrap();
            assert!(out.contains("blocks=14 items=16"), "got: {out}");
            assert!(out.contains("393216SU"), "got: {out}");
        });
    }
}
