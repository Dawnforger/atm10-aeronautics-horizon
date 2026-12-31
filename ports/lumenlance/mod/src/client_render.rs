//! Client-side custom 3D rendering for Lumen Lance:
//! - `lumenlance:beam` WGSL `RenderPipeline` (translucent, world depth tested)
//! - Active Emitter beams in all 4 `BeamShape` styles (`Solid`, `Helix`, `Ringed`, `Pulsing`)
//! - Lumen Bolts (glowing core + trail)
//! - Orbital Strike columns (`WorldBeam` + descending additive cylinder quads)
//! - Target Designator lasers + hit dots
//! - Target Waypoints (`WorldBeam` light pillar + `WorldText` distance label)

use crate::rules::{self, BeamShape};
use mod_api::{
    PipelineQuad, RenderPipelineRef, WorldBeam, WorldDepth, WorldDrawContext, WorldText,
};

pub const BEAM_PIPELINE_ID: &str = "lumenlance:beam";

#[derive(Clone, Debug)]
pub struct BeamRenderEntry {
    pub origin: [f64; 3],
    pub end: [f64; 3],
    pub radius: f32,
    pub primary_rgb: u32,
    pub secondary_rgb: u32,
    pub shape: BeamShape,
}

#[derive(Clone, Debug)]
pub struct BoltRenderEntry {
    pub pos: [f64; 3],
    pub radius: f32,
    pub rgb: u32,
}

#[derive(Clone, Debug)]
pub struct StrikeRenderEntry {
    pub target: [f64; 3],
    pub radius: f32,
    pub height: u32,
    pub rgb: u32,
}

#[derive(Clone, Debug)]
pub struct LaserRenderEntry {
    pub origin: [f64; 3],
    pub hit: [f64; 3],
    pub rgb: u32,
}

#[derive(Clone, Debug)]
pub struct WaypointRenderEntry {
    pub target: [f64; 3],
    pub label: String,
    pub rgb: u32,
}

#[derive(Clone, Debug, Default)]
pub struct ClientRenderSnapshot {
    pub beams: Vec<BeamRenderEntry>,
    pub bolts: Vec<BoltRenderEntry>,
    pub strikes: Vec<StrikeRenderEntry>,
    pub lasers: Vec<LaserRenderEntry>,
    pub waypoints: Vec<WaypointRenderEntry>,
}

/// Emits camera-facing ribbons, helices, rings, bolts, orbital columns, lasers, and waypoints.
pub fn submit_world_geometry(
    draw: &mut dyn WorldDrawContext,
    pipeline: Option<RenderPipelineRef>,
    snap: &ClientRenderSnapshot,
    camera: [f64; 3],
    game_time: i64,
    partial_tick: f32,
) {
    let t = game_time as f32 + partial_tick;
    let mut quads: Vec<PipelineQuad> = Vec::new();

    // 1. Active Emitter beams
    for beam in &snap.beams {
        let dir = norm3([
            (beam.end[0] - beam.origin[0]) as f32,
            (beam.end[1] - beam.origin[1]) as f32,
            (beam.end[2] - beam.origin[2]) as f32,
        ]);
        let len = len3([
            (beam.end[0] - beam.origin[0]) as f32,
            (beam.end[1] - beam.origin[1]) as f32,
            (beam.end[2] - beam.origin[2]) as f32,
        ]);
        if len <= 0.05 {
            continue;
        }
        let (u, v) = perp_basis(dir);
        let core_r = match beam.shape {
            BeamShape::Pulsing => beam.radius * (0.8 + 0.25 * (t * 0.45).sin()),
            _ => beam.radius,
        };
        let p_argb = 0xE600_0000 | (beam.primary_rgb & 0x00FF_FFFF);
        let s_argb = 0xCC00_0000 | (beam.secondary_rgb & 0x00FF_FFFF);

        // Two crossed core quads so the beam is volumetric from any viewing angle.
        push_ribbon(&mut quads, beam.origin, beam.end, u, core_r * 0.45, p_argb, 1.4);
        push_ribbon(&mut quads, beam.origin, beam.end, v, core_r * 0.45, p_argb, 1.4);
        // Translucent outer sheath.
        let sheath_argb = 0x5500_0000 | (beam.primary_rgb & 0x00FF_FFFF);
        push_ribbon(&mut quads, beam.origin, beam.end, u, core_r * 0.95, sheath_argb, 0.9);
        push_ribbon(&mut quads, beam.origin, beam.end, v, core_r * 0.95, sheath_argb, 0.9);

        match beam.shape {
            BeamShape::Solid => {}
            BeamShape::Helix => {
                let segs = (len * 1.5).clamp(8.0, 48.0) as usize;
                for strand in [0.0_f32, std::f32::consts::PI] {
                    for i in 0..segs {
                        let f0 = i as f32 / segs as f32;
                        let f1 = (i + 1) as f32 / segs as f32;
                        let a0 = f0 * len * 0.9 - t * 0.35 + strand;
                        let a1 = f1 * len * 0.9 - t * 0.35 + strand;
                        let p0 = helix_pt(beam.origin, dir, u, v, f0 * len, a0, core_r * 0.95);
                        let p1 = helix_pt(beam.origin, dir, u, v, f1 * len, a1, core_r * 0.95);
                        push_ribbon(&mut quads, p0, p1, u, (core_r * 0.14).max(0.06), s_argb, 1.3);
                    }
                }
            }
            BeamShape::Ringed => {
                let spacing = 3.5_f32;
                let offset = (t * 0.4) % spacing;
                let mut d = offset;
                while d < len {
                    let ring_start = [
                        beam.origin[0] + (dir[0] * d) as f64,
                        beam.origin[1] + (dir[1] * d) as f64,
                        beam.origin[2] + (dir[2] * d) as f64,
                    ];
                    let ring_end = [
                        beam.origin[0] + (dir[0] * (d + 0.35).min(len)) as f64,
                        beam.origin[1] + (dir[1] * (d + 0.35).min(len)) as f64,
                        beam.origin[2] + (dir[2] * (d + 0.35).min(len)) as f64,
                    ];
                    push_ribbon(&mut quads, ring_start, ring_end, u, core_r * 1.15, s_argb, 1.6);
                    push_ribbon(&mut quads, ring_start, ring_end, v, core_r * 1.15, s_argb, 1.6);
                    d += spacing;
                }
            }
            BeamShape::Pulsing => {}
        }
    }

    // 2. Lumen Bolts
    for bolt in &snap.bolts {
        let argb = 0xFF00_0000 | (bolt.rgb & 0x00FF_FFFF);
        let r = (bolt.radius * 0.25).max(0.25);
        push_cross_cube(&mut quads, bolt.pos, r, argb, 1.6);
    }

    // 3. Target Designator laser beams + impact dots
    for laser in &snap.lasers {
        let argb = 0xD000_0000 | (laser.rgb & 0x00FF_FFFF);
        let dir = norm3([
            (laser.hit[0] - laser.origin[0]) as f32,
            (laser.hit[1] - laser.origin[1]) as f32,
            (laser.hit[2] - laser.origin[2]) as f32,
        ]);
        let (u, v) = perp_basis(dir);
        push_ribbon(&mut quads, laser.origin, laser.hit, u, 0.04, argb, 1.5);
        push_ribbon(&mut quads, laser.origin, laser.hit, v, 0.04, argb, 1.5);
        push_cross_cube(&mut quads, laser.hit, 0.18, 0xFFFF_3030, 2.0);
    }

    // 4. Orbital Strike columns + Waypoint beacons via WorldBeam / WorldText
    for strike in &snap.strikes {
        let argb = 0xE600_0000 | (strike.rgb & 0x00FF_FFFF);
        let _ = draw.beam(&WorldBeam::new(
            strike.target,
            strike.height.max(64),
            argb,
            WorldDepth::Tested,
        ));
        let top = [strike.target[0], strike.target[1] + strike.height as f64, strike.target[2]];
        push_ribbon(&mut quads, strike.target, top, [1.0, 0.0, 0.0], strike.radius * 0.65, argb, 1.5);
        push_ribbon(&mut quads, strike.target, top, [0.0, 0.0, 1.0], strike.radius * 0.65, argb, 1.5);
    }

    for wp in &snap.waypoints {
        let dist = ((wp.target[0] - camera[0]).powi(2)
            + (wp.target[1] - camera[1]).powi(2)
            + (wp.target[2] - camera[2]).powi(2))
        .sqrt();
        let argb = 0xAA00_0000 | (wp.rgb & 0x00FF_FFFF);
        let _ = draw.beam(&WorldBeam::new(wp.target, 160, argb, WorldDepth::Tested));
        let label = format!("{} · {:.0} m", wp.label, dist);
        let mut wt = WorldText::new(
            [wp.target[0], wp.target[1] + 2.2, wp.target[2]],
            label,
            0xFFFF_FFFF,
            WorldDepth::ThroughWalls,
        );
        wt = wt.scale_with_distance();
        let _ = draw.text(&wt);
    }

    if let Some(handle) = pipeline
        && !quads.is_empty()
    {
        let _ = draw.pipeline_quads(handle, &quads);
    }
}

fn push_ribbon(
    out: &mut Vec<PipelineQuad>,
    a: [f64; 3],
    b: [f64; 3],
    side: [f32; 3],
    half_w: f32,
    argb: u32,
    intensity: f32,
) {
    let sx = (side[0] * half_w) as f64;
    let sy = (side[1] * half_w) as f64;
    let sz = (side[2] * half_w) as f64;
    let corners = [
        [a[0] - sx, a[1] - sy, a[2] - sz],
        [a[0] + sx, a[1] + sy, a[2] + sz],
        [b[0] + sx, b[1] + sy, b[2] + sz],
        [b[0] - sx, b[1] - sy, b[2] - sz],
    ];
    let uv = [
        [0.0, intensity],
        [1.0, intensity],
        [1.0, intensity],
        [0.0, intensity],
    ];
    out.push(PipelineQuad::new(corners, uv, argb));
}

fn push_cross_cube(out: &mut Vec<PipelineQuad>, c: [f64; 3], r: f32, argb: u32, intensity: f32) {
    let a = [c[0] - r as f64, c[1], c[2]];
    let b = [c[0] + r as f64, c[1], c[2]];
    push_ribbon(out, a, b, [0.0, 1.0, 0.0], r, argb, intensity);
    push_ribbon(out, a, b, [0.0, 0.0, 1.0], r, argb, intensity);
}

fn helix_pt(
    origin: [f64; 3],
    dir: [f32; 3],
    u: [f32; 3],
    v: [f32; 3],
    dist: f32,
    angle: f32,
    radius: f32,
) -> [f64; 3] {
    let cu = angle.cos() * radius;
    let cv = angle.sin() * radius;
    [
        origin[0] + (dir[0] * dist + u[0] * cu + v[0] * cv) as f64,
        origin[1] + (dir[1] * dist + u[1] * cu + v[1] * cv) as f64,
        origin[2] + (dir[2] * dist + u[2] * cu + v[2] * cv) as f64,
    ]
}

fn len3(v: [f32; 3]) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

fn norm3(v: [f32; 3]) -> [f32; 3] {
    let l = len3(v);
    if l < 1e-5 {
        [0.0, 1.0, 0.0]
    } else {
        [v[0] / l, v[1] / l, v[2] / l]
    }
}

fn perp_basis(dir: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let up = if dir[1].abs() > 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = norm3([
        dir[1] * up[2] - dir[2] * up[1],
        dir[2] * up[0] - dir[0] * up[2],
        dir[0] * up[1] - dir[1] * up[0],
    ]);
    let v = norm3([
        dir[1] * u[2] - dir[2] * u[1],
        dir[2] * u[0] - dir[0] * u[2],
        dir[0] * u[1] - dir[1] * u[0],
    ]);
    (u, v)
}

#[allow(dead_code)]
fn _unused_rgb_helper(rgb: u32) -> [f32; 3] {
    rules::rgb_to_f32(rgb)
}
