//! Pure-Rust command syntax and formatting helpers for Ars Additions.

use crate::rules::{ChunkLoadEntry, WarpBind};

/// All Horizon command usages registered by Ars Additions.
/// Matches upstream `/ars-chunks` and `/set_loot_tables`, plus `/ars_additions` inspection/utility commands.
pub const COMMAND_USAGES: &[&str] = &[
    "ars-chunks",
    "ars-chunks all",
    "ars-chunks remove <id:integer>",
    "ars_additions status",
    "ars_additions source",
    "ars_additions source add <amount:integer>",
    "ars_additions source take <amount:integer>",
    "ars_additions charms",
    "ars_additions warp list",
    "set_loot_tables <from:block_pos> <to:block_pos> <loot:word>",
];

/// Format a chunk-loading entry in upstream `ars-chunks` pipe-separated style.
pub fn format_chunk_entry(entry: &ChunkLoadEntry) -> String {
    format!(
        "#{} | {} ({}, {}) | r={} ({} chunks) | next cost: {}t",
        entry.id,
        entry.dimension,
        entry.chunk_x,
        entry.chunk_z,
        entry.radius,
        entry.chunk_count(),
        entry.ticks_until_cost
    )
}

/// Format a warp nexus entry.
pub fn format_warp_bind(bind: &WarpBind) -> String {
    format!(
        "{} -> ({}, {}, {}) in {}",
        bind.label, bind.pos[0], bind.pos[1], bind.pos[2], bind.dimension
    )
}

/// Compute total number of blocks inside an inclusive axis-aligned box.
pub fn box_volume(from: [i32; 3], to: [i32; 3]) -> u64 {
    let dx = (from[0].max(to[0]) - from[0].min(to[0])) as u64 + 1;
    let dy = (from[1].max(to[1]) - from[1].min(to[1])) as u64 + 1;
    let dz = (from[2].max(to[2]) - from[2].min(to[2])) as u64 + 1;
    dx.saturating_mul(dy).saturating_mul(dz)
}
