//! Thin helpers bridging pure PotionsMaster rules and Horizon host traits.

use crate::rules::{self, OreHit, OreSpec};
use mod_api::*;
use std::collections::HashMap;

/// Send feedback for a command invocation via the server host's command feedback channel.
pub fn reply_command(host: &mut dyn ServerHost, _source: &CommandSource, text: impl Into<String>) {
    let _ = host.commands().feedback(Text::literal(text.into()));
}

/// Scans loaded blocks in `level` around `origin` for any of `active_ores`, returning hits
/// sorted nearest-first and capped to `max_boxes`.
///
/// Uses a per-scan `BlockKey -> Option<u32>` cache so `block_in_tag` and string lookups run
/// at most once per distinct block type in the scan volume rather than once per block position.
pub fn scan_level_ores(
    host: &dyn Host,
    level: LevelRef,
    origin: [f64; 3],
    active_ores: &[&'static OreSpec],
    radius: i32,
    max_boxes: usize,
) -> Vec<OreHit> {
    if active_ores.is_empty() || max_boxes == 0 {
        return Vec::new();
    }
    let Some((min_y, max_y)) = level.height(host) else {
        return Vec::new();
    };
    let (min_pos, max_pos) = rules::build_scan_bounds(origin, radius, min_y, max_y);
    if min_pos[1] > max_pos[1] {
        return Vec::new();
    }

    let mut match_cache: HashMap<BlockKey, Option<u32>> = HashMap::new();
    let mut hits: Vec<OreHit> = Vec::new();

    for x in min_pos[0]..=max_pos[0] {
        for z in min_pos[2]..=max_pos[2] {
            if !level.is_loaded(host, [x, min_pos[1], z]) {
                continue;
            }
            for y in min_pos[1]..=max_pos[1] {
                let pos = [x, y, z];
                let Some(block_key) = level.block(host, pos) else {
                    continue;
                };
                let color = *match_cache.entry(block_key).or_insert_with(|| {
                    for spec in active_ores {
                        if host.block_in_tag(block_key, spec.ore_tag).unwrap_or(false) {
                            return Some(spec.color_rgb);
                        }
                    }
                    let block_id = block_key.id(host);
                    for spec in active_ores {
                        if rules::matches_vanilla_ore(spec, &block_id) {
                            return Some(spec.color_rgb);
                        }
                    }
                    None
                });
                if let Some(color_rgb) = color {
                    hits.push(OreHit { pos, color_rgb });
                }
            }
        }
    }

    rules::sort_and_cap_ores(origin, &mut hits, max_boxes);
    hits
}

/// Converts discovered ore hits into through-walls wireframe `WorldLine` primitives.
pub fn box_edges_to_world_lines(hits: &[OreHit], alpha: u8, width: f32) -> Vec<WorldLine> {
    let mut lines = Vec::with_capacity(hits.len() * rules::EDGES_PER_BOX);
    for hit in hits {
        let argb = ((alpha as u32) << 24) | (hit.color_rgb & 0x00FF_FFFF);
        for (from, to) in rules::cube_wireframe_edges(hit.pos) {
            lines.push(WorldLine::new(from, to, argb, width, WorldDepth::ThroughWalls));
        }
    }
    lines
}
