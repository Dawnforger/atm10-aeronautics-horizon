//! Thin Horizon host helpers bridging pure `rules` and `ServerHost` capabilities.

use crate::rules::{
    ChannelType, FilterCandidate, FilterMode, FilterRule, Side, TransferJob, filters_match,
};
use mod_api::*;

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Convert `rules::Side` to Horizon `Direction`.
pub fn side_to_dir(side: Side) -> Direction {
    match side {
        Side::Down => Direction::Down,
        Side::Up => Direction::Up,
        Side::North => Direction::North,
        Side::South => Direction::South,
        Side::West => Direction::West,
        Side::East => Direction::East,
    }
}

/// Convert Horizon face normal `[dx, dy, dz]` to `rules::Side`.
pub fn face_to_side(face: [i32; 3]) -> Side {
    match face {
        [0, -1, 0] => Side::Down,
        [0, 1, 0] => Side::Up,
        [0, 0, -1] => Side::North,
        [0, 0, 1] => Side::South,
        [-1, 0, 0] => Side::West,
        [1, 0, 0] => Side::East,
        _ => Side::Up,
    }
}

/// Resolve an item stack's canonical namespaced ID via the host.
pub fn item_id(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host)
}

/// Resolve a `FluidIdentity` to its canonical namespaced ID (e.g. `minecraft:water`).
pub fn fluid_identity_id(host: &dyn Host, identity: &FluidIdentity) -> String {
    match *identity {
        FluidIdentity::Resolved(key) => key.id(host),
        FluidIdentity::Unresolved(handle) => handle.id(host),
        _ => String::new(),
    }
}

/// Compute horizontal facing matching vanilla `BlockPlaceContext.getHorizontalDirection()`.
pub fn horizontal_facing_from_yaw(yaw: f32) -> Side {
    let wrapped = yaw.rem_euclid(360.0);
    if !(45.0..315.0).contains(&wrapped) {
        Side::South
    } else if wrapped < 135.0 {
        Side::West
    } else if wrapped < 225.0 {
        Side::North
    } else {
        Side::East
    }
}

/// Resolve a block's canonical namespaced ID via the host.
pub fn block_id(host: &dyn Host, block: Option<BlockKey>) -> String {
    block.map(|b| b.id(host)).unwrap_or_default()
}

/// Read the best incoming redstone signal strength at `pos` in `level`.
pub fn redstone_signal(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> i32 {
    level.best_neighbor_signal(host, pos).unwrap_or(0)
}

/// Execute one planned `TransferJob` against real Horizon block capabilities
/// (`ITEMS`, `FLUIDS`, `ENERGY`) inside a transaction. Returns the total moved units.
pub fn execute_transfer_job(host: &mut dyn ServerHost, job: &TransferJob) -> u64 {
    let Some(src_level) = host.level(&job.src_key.dimension) else {
        return 0;
    };
    let max_move = job.batch.max(0) as u32;
    if max_move == 0 {
        return 0;
    }
    let mut moved_total: u64 = 0;

    match job.kind {
        ChannelType::Item => {
            let Some(from) =
                src_level.capability(host, &ITEMS, job.src_key.pos, Some(side_to_dir(job.src_side)))
            else {
                return 0;
            };
            let filters: &[FilterRule] = &job.filters;
            let fmode: FilterMode = job.filter_mode;
            for target in &job.targets {
                let remaining = max_move.saturating_sub(moved_total as u32);
                if remaining == 0 {
                    break;
                }
                let Some(dst_level) = host.level(&target.dimension) else {
                    continue;
                };
                let Some(to) =
                    dst_level.capability(host, &ITEMS, target.pos, Some(side_to_dir(target.io_side)))
                else {
                    continue;
                };
                let moved = host
                    .transaction(|host, tx| {
                        move_resources_with_host(
                            host,
                            &from,
                            &to,
                            |h, res: &ItemResource| {
                                if filters.is_empty() {
                                    return true;
                                }
                                let id = res.item().id(h);
                                let candidate = FilterCandidate::simple(&id);
                                filters_match(fmode, filters, &candidate)
                            },
                            remaining,
                            tx,
                        )
                    })
                    .unwrap_or(0);
                moved_total = moved_total.saturating_add(u64::from(moved));
            }
        }
        ChannelType::Fluid => {
            let Some(from) = src_level.capability(
                host,
                &FLUIDS,
                job.src_key.pos,
                Some(side_to_dir(job.src_side)),
            ) else {
                return 0;
            };
            let filters: &[FilterRule] = &job.filters;
            let fmode: FilterMode = job.filter_mode;
            for target in &job.targets {
                let remaining = max_move.saturating_sub(moved_total as u32);
                if remaining == 0 {
                    break;
                }
                let Some(dst_level) = host.level(&target.dimension) else {
                    continue;
                };
                let Some(to) = dst_level.capability(
                    host,
                    &FLUIDS,
                    target.pos,
                    Some(side_to_dir(target.io_side)),
                ) else {
                    continue;
                };
                let moved = host
                    .transaction(|host, tx| {
                        move_resources_with_host(
                            host,
                            &from,
                            &to,
                            |_h, res: &FluidResource| {
                                if filters.is_empty() {
                                    return true;
                                }
                                let id = fluid_identity_id(_h, res.fluid());
                                let candidate = FilterCandidate::simple(&id);
                                filters_match(fmode, filters, &candidate)
                            },
                            remaining,
                            tx,
                        )
                    })
                    .unwrap_or(0);
                moved_total = moved_total.saturating_add(u64::from(moved));
            }
        }
        ChannelType::Energy => {
            let Some(from) = src_level.capability(
                host,
                &ENERGY,
                job.src_key.pos,
                Some(side_to_dir(job.src_side)),
            ) else {
                return 0;
            };
            for target in &job.targets {
                let remaining = max_move.saturating_sub(moved_total as u32);
                if remaining == 0 {
                    break;
                }
                let Some(dst_level) = host.level(&target.dimension) else {
                    continue;
                };
                let Some(to) = dst_level.capability(
                    host,
                    &ENERGY,
                    target.pos,
                    Some(side_to_dir(target.io_side)),
                ) else {
                    continue;
                };
                let moved = host
                    .transaction(|host, tx| {
                        move_energy(host, &from, &to, remaining, tx)
                    })
                    .unwrap_or(0);
                moved_total = moved_total.saturating_add(u64::from(moved));
            }
        }
        ChannelType::Chemical | ChannelType::Source => {
            // Mekanism Chemical and Ars Nouveau Source capability keys are not present
            // in vanilla Horizon 0342a42; documented as API gaps in STATUS.json.
        }
    }

    moved_total
}
