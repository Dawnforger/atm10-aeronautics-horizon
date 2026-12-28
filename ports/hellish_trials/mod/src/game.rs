//! Thin helpers bridging rules and Horizon host traits.

use crate::rules;
use mod_api::*;
use std::collections::BTreeSet;
use std::sync::Mutex;

/// Commands exposed by the Hellish Trials native mod.
pub const COMMANDS: [&str; 8] = [
    "hellish_trials info",
    "hellish_trials status",
    "hellish_trials pools",
    "hellish_trials spawners",
    "hellish_trials vaults",
    "hellish_trials loot",
    "hellish_trials region <chunk_x:integer> <chunk_z:integer>",
    "hellish_trials compat",
];

/// Runtime telemetry tracked across server hooks.
#[derive(Default)]
pub struct RuntimeState {
    inner: Mutex<RuntimeInner>,
}

#[derive(Default)]
struct RuntimeInner {
    loaded_dimensions: BTreeSet<String>,
    loot_tables_seen: usize,
    loot_tables_upgraded: usize,
    container_fills_seen: u64,
}

impl RuntimeState {
    /// Record that a server level opened.
    pub fn on_level_load(&self, dimension: &str) {
        if let Ok(mut g) = self.inner.lock() {
            g.loaded_dimensions.insert(dimension.to_owned());
        }
    }

    /// Record that a server level closed.
    pub fn on_level_unload(&self, dimension: &str) {
        if let Ok(mut g) = self.inner.lock() {
            g.loaded_dimensions.remove(dimension);
        }
    }

    /// Record a `hellish_trials:*` loot table seen during data load.
    pub fn on_loot_table_load(&self, changed: bool) {
        if let Ok(mut g) = self.inner.lock() {
            g.loot_tables_seen += 1;
            if changed {
                g.loot_tables_upgraded += 1;
            }
        }
    }

    /// Record a container loot fill from a `hellish_trials:*` table.
    pub fn on_container_fill(&self) {
        if let Ok(mut g) = self.inner.lock() {
            g.container_fills_seen = g.container_fills_seen.saturating_add(1);
        }
    }

    /// Snapshot current counts and whether the Nether is loaded.
    pub fn snapshot(&self) -> StatusSnapshot {
        match self.inner.lock() {
            Ok(g) => StatusSnapshot {
                nether_loaded: g.loaded_dimensions.iter().any(|d| rules::is_nether_dimension(d)),
                loaded_dimension_count: g.loaded_dimensions.len(),
                loot_tables_seen: g.loot_tables_seen,
                loot_tables_upgraded: g.loot_tables_upgraded,
                container_fills_seen: g.container_fills_seen,
            },
            Err(_) => StatusSnapshot::default(),
        }
    }
}

/// Read-only snapshot returned by [`RuntimeState::snapshot`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StatusSnapshot {
    pub nether_loaded: bool,
    pub loaded_dimension_count: usize,
    pub loot_tables_seen: usize,
    pub loot_tables_upgraded: usize,
    pub container_fills_seen: u64,
}

/// Send a plain chat message to a player.
#[allow(dead_code)]
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Set a block state by id at `pos`.
#[allow(dead_code)]
pub fn set_block(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], name: &str) -> bool {
    let Some(state) = host.block_state_id(name) else { return false };
    level
        .set_block(host, pos, state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS)
        .unwrap_or(false)
}

/// Format a response for one of [`COMMANDS`], or `None` if `command` is not ours.
pub fn handle_command(state: &RuntimeState, command: &CommandInvocation) -> Option<String> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&rules::MOD_ID) {
        return None;
    }
    let reply = match words.as_slice() {
        ["hellish_trials", "info"] => {
            let s = rules::NETHER_TRIAL_STRUCTURE;
            let p = rules::NETHER_TRIAL_PLACEMENT;
            format!(
                "hellish_trials v{} | structure={} dim={} templates={} spacing={} separation={} salt={} size={} start_y={} max_dist={} exclusion={}({})",
                rules::SOURCE_VERSION,
                s.id,
                rules::TARGET_DIMENSION,
                rules::TOTAL_STRUCTURE_TEMPLATES,
                p.spacing,
                p.separation,
                p.salt,
                s.size,
                s.start_height_absolute,
                s.max_distance_from_center,
                p.exclusion_other_set,
                p.exclusion_chunk_count,
            )
        }
        ["hellish_trials", "status"] => {
            let snap = state.snapshot();
            format!(
                "hellish_trials status | nether_loaded={} dims={} loot_seen={} loot_upgraded={} fills={}",
                snap.nether_loaded,
                snap.loaded_dimension_count,
                snap.loot_tables_seen,
                snap.loot_tables_upgraded,
                snap.container_fills_seen,
            )
        }
        ["hellish_trials", "pools"] => {
            let parts: Vec<String> = rules::TEMPLATE_POOLS
                .iter()
                .map(|pool| {
                    let short = pool.id.rsplit('/').next().unwrap_or(pool.id);
                    format!("{}({}e/{}w)", short, pool.entries.len(), pool.total_weight())
                })
                .collect();
            format!("hellish_trials pools [{}]: {}", rules::TEMPLATE_POOLS.len(), parts.join(", "))
        }
        ["hellish_trials", "spawners"] => {
            let parts: Vec<String> = rules::SPAWNER_PROFILES
                .iter()
                .map(|sp| {
                    let mob = sp.normal.mob_id.strip_prefix("minecraft:").unwrap_or(sp.normal.mob_id);
                    format!(
                        "#{} {} (n:{:.0}/{:.0} o:{:.0}/{:.0})",
                        sp.index,
                        mob,
                        sp.normal.effective_total_mobs(),
                        sp.normal.effective_simultaneous_mobs(),
                        sp.ominous.effective_total_mobs(),
                        sp.ominous.effective_simultaneous_mobs(),
                    )
                })
                .collect();
            format!("hellish_trials spawners [{}]: {}", rules::SPAWNER_PROFILES.len(), parts.join(", "))
        }
        ["hellish_trials", "vaults"] => {
            let parts: Vec<String> = rules::VAULT_PROFILES
                .iter()
                .map(|v| {
                    let kind = if v.ominous { "ominous" } else { "normal" };
                    format!("{}({}: \"{}\")", kind, v.key_item, v.key_name)
                })
                .collect();
            format!("hellish_trials vaults [{}]: {}", rules::VAULT_PROFILES.len(), parts.join(", "))
        }
        ["hellish_trials", "loot"] => {
            let parts: Vec<&str> = rules::LOOT_TABLES
                .iter()
                .map(|id| id.strip_prefix("hellish_trials:").unwrap_or(id))
                .collect();
            format!("hellish_trials loot [{}]: {}", rules::LOOT_TABLES.len(), parts.join(", "))
        }
        ["hellish_trials", "region"] => {
            let Some(CommandArgumentValue::Integer(cx)) = command.argument("chunk_x") else {
                return Some("hellish_trials region requires integer <chunk_x> <chunk_z>".to_owned());
            };
            let Some(CommandArgumentValue::Integer(cz)) = command.argument("chunk_z") else {
                return Some("hellish_trials region requires integer <chunk_x> <chunk_z>".to_owned());
            };
            let p = &rules::NETHER_TRIAL_PLACEMENT;
            let rx = rules::region_coord(*cx, p.spacing);
            let rz = rules::region_coord(*cz, p.spacing);
            let sample_seed0 = rules::random_spread_chunk(p, 0, rx, rz);
            format!(
                "hellish_trials region chunk=({},{}) -> region=({},{}) spacing={} sep={} salt={} seed0_chunk=({},{}) block=({},10,{})",
                cx,
                cz,
                rx,
                rz,
                p.spacing,
                p.separation,
                p.salt,
                sample_seed0.chunk_x,
                sample_seed0.chunk_z,
                sample_seed0.block_x,
                sample_seed0.block_z,
            )
        }
        ["hellish_trials", "compat"] => {
            let bridged = rules::SCHEMA_GAPS.iter().filter(|g| g.runtime_bridged).count();
            let total = rules::SCHEMA_GAPS.len();
            let ids: Vec<String> = rules::SCHEMA_GAPS
                .iter()
                .map(|g| format!("{}={}", g.id, if g.runtime_bridged { "bridged" } else { "arr_nbt_gap" }))
                .collect();
            format!(
                "hellish_trials compat dv={}->26.4.1 bridged={}/{}: {}",
                rules::SOURCE_DATA_VERSION,
                bridged,
                total,
                ids.join(", "),
            )
        }
        _ => return None,
    };
    Some(reply)
}
