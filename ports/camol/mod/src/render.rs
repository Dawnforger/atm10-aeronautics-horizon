//! Client-side chunk section geometry renderer for camouflaged blocks.
//!
//! Mirrors Camol's `ClientEventHandler.geometryEvent`: renders each camouflaged block at
//! 1.005× scale centered on its voxel, switching to semi-transparent blending when the local
//! player holds `camol:camo_item` or `camol:solid_camo_item`.

use crate::game::lock;
use crate::rules::{self, CamoStore, ChunkSyncPayload};
use mod_api::*;
use std::sync::{Arc, Mutex};

/// Client-side state synchronized from server packets and updated on client ticks.
#[derive(Default)]
pub struct ClientCamoState {
    pub store: Mutex<CamoStore>,
    pub active_dimension: Mutex<String>,
    pub transparent: Mutex<bool>,
}

impl ClientCamoState {
    /// Apply a chunk sync payload received from the server.
    pub fn apply_sync(&self, payload: ChunkSyncPayload) {
        *lock(&self.active_dimension) = payload.dimension.clone();
        lock(&self.store).replace_chunk(&payload.dimension, payload.chunk, payload.entries);
    }

    /// Clear all cached client camouflage entries (e.g. on dimension change).
    pub fn clear(&self) {
        lock(&self.store).clear_all();
        lock(&self.active_dimension).clear();
    }

    /// Update whether camouflaged overlays render semi-transparently (holding camo item).
    pub fn set_transparent(&self, transparent: bool) {
        *lock(&self.transparent) = transparent;
    }

    /// Snapshot current transparency flag.
    pub fn is_transparent(&self) -> bool {
        *lock(&self.transparent)
    }
}

/// `SectionGeometry` renderer attached via `Hooks::add_section_geometry`.
pub struct CamoSectionRenderer {
    pub state: Arc<ClientCamoState>,
}

/// Emit the 6 faces of a cube slightly expanded (1.005×) around `[rx, ry, rz]`, clamped to `[0, 16]`
/// so quads stay strictly inside their chunk section bounds as required by `SectionQuad`.
fn emit_camo_cube(
    ctx: &mut dyn SectionGeometryContext,
    sprite: &str,
    rel: [f32; 3],
    light: [u8; 2],
    translucent: bool,
) -> bool {
    const PAD: f32 = 0.0025; // 1.005x total width centered on the block
    let x0 = (rel[0] - PAD).max(0.0);
    let y0 = (rel[1] - PAD).max(0.0);
    let z0 = (rel[2] - PAD).max(0.0);
    let x1 = (rel[0] + 1.0 + PAD).min(16.0);
    let y1 = (rel[1] + 1.0 + PAD).min(16.0);
    let z1 = (rel[2] + 1.0 + PAD).min(16.0);

    let color = if translucent { 0x77FF_FFFF } else { 0xFFFF_FFFF };
    let uvs = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];

    let faces: [[[f32; 3]; 4]; 6] = [
        // +Y (top)
        [[x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]],
        // -Y (bottom)
        [[x0, y0, z1], [x0, y0, z0], [x1, y0, z0], [x1, y0, z1]],
        // +Z (south)
        [[x0, y1, z1], [x0, y0, z1], [x1, y0, z1], [x1, y1, z1]],
        // -Z (north)
        [[x1, y1, z0], [x1, y0, z0], [x0, y0, z0], [x0, y1, z0]],
        // +X (east)
        [[x1, y1, z1], [x1, y0, z1], [x1, y0, z0], [x1, y1, z0]],
        // -X (west)
        [[x0, y1, z0], [x0, y0, z0], [x0, y0, z1], [x0, y1, z1]],
    ];

    for positions in faces {
        if !ctx.add(
            sprite,
            SectionQuad {
                positions,
                uvs,
                color,
                light,
                translucent,
            },
        ) {
            return false;
        }
    }
    true
}

impl SectionGeometry for CamoSectionRenderer {
    fn add(&self, origin: [i32; 3], context: &mut dyn SectionGeometryContext) {
        let entries = {
            let dim = lock(&self.state.active_dimension).clone();
            if dim.is_empty() {
                return;
            }
            let store = lock(&self.state.store);
            if store.total_count() == 0 {
                return;
            }
            store.entries_in_section(&dim, origin)
        };
        if entries.is_empty() {
            return;
        }
        let translucent = self.state.is_transparent();
        let drawable: Vec<(&'static str, [f32; 3], [u8; 2])> = {
            let level = context.level();
            entries
                .iter()
                .filter_map(|(pos, entry)| {
                    let sprite = rules::camo_block_sprite(&entry.block_id)?;
                    let rel = [
                        (pos[0] - origin[0]) as f32,
                        (pos[1] - origin[1]) as f32,
                        (pos[2] - origin[2]) as f32,
                    ];
                    let sky = level.brightness(LightLayer::Sky, *pos).clamp(0, 15) as u8;
                    let blk = level.brightness(LightLayer::Block, *pos).clamp(0, 15) as u8;
                    Some((sprite, rel, [sky, blk]))
                })
                .collect()
        };
        for (sprite, rel, light) in drawable {
            if context.remaining() < 6 {
                break;
            }
            if !emit_camo_cube(context, sprite, rel, light, translucent) {
                break;
            }
        }
    }
}
