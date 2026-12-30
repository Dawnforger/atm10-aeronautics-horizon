# Testing — Sable

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules & physics tests (`tests/logic`) | Unit | PASS (13/13) |
| 2 | Horizon SDK `FakeHost` & `WorldOps` tests (`mod/`) | Integration | PASS (8/8) |
| 3 | `tools/build_content.py` (`ARR_USE_JAR` leak guard) | Policy | PASS (0 files staged) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/sable.hmod`, 43,826 bytes, portable) |
| 5 | `scaffold/texture_audit.py sable` | Assets | PASS (`tex=100% ok=True blk=0/0 itm=0/0 arr=0`) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending verification (updated idempotent `tests/headless_spec.json`) |

## Deep Parity & Audit Fixes Made
- Fixed **`sable paused [paused:boolean]`**: merged duplicate `["sable", "paused"]` / `["sable", "paused", ..]` match arms because Horizon `command.literals` only holds literal tokens (`["sable", "paused"]`), so `sable paused true` previously toggled instead of setting `true`.
- Fixed **`vec3` → `vec3_uncentered`**: updated all `COMMANDS` entries (`teleport`, `physics impulse *`, `physics translation *`, `physics rotation *`, `debug joint add *`) so whole coordinates are no longer shifted by `+0.5` on X/Z (previously `impulse ... 0 10 0` applied `(0.50, 10.00, 0.50)`).
- Fixed **`sable storage find <name:word>` → `<name:text>`** to support names containing spaces.
- Fixed **forceload ticket lifecycle**: added `State::forced_chunks` tracking with `release_forceload_ticket` (called on `remove`, `shatter sub_level`, `prune_holding_chunks`, and `shutdown`) and `sync_forceload_ticket` (called on `server_tick`, `teleport`, and `physics translation set/add`), plus dimension filtering in `sable forceload query`.
- Fixed **assembly world alignment**: `assemble_area_cmd`, `assemble_sphere_cmd`, and `assemble_connected_cmd` now place `position` at `origin_block_corner + mass_data.center_of_mass` so asymmetric or mixed-density voxel structures keep every block at its exact original world coordinates.
- Fixed **snapshot persistence (`SABLE_STATE_V1`)**: persisted trailing `contact_spring_damping_ratio` in `META` and `static_body` in `SL` (backwards-compatible with older v1 snapshots) so `spawn joint_test` anchor bodies stay static across save/reload.
- Fixed **two-body `Fixed` joint solver**: never overwrites orientation/angular velocity of a `static_body` when linked to a dynamic body.
- Fixed **air-block spawn guard**: `sable spawn block/platform/grid/sphere` reject air/void blocks instead of creating invisible sub-levels.
- Fixed **clean-room block property parity (`mod/src/rules.rs`)** against upstream Sable 2.0.6 tags: removed `minecraft:copper_block` from `is_super_heavy` (explicitly excluded upstream), prevented `path.contains("stone")` from misclassifying `end_stone*`, `*_stairs`, `*_wall`, `*_pressure_plate`, `glowstone`, `grindstone`, `stonecutter`, `lodestone`, and redstone blocks as `heavy`, added `bamboo_block`/`stripped_bamboo_block` to `is_light`, and removed `*_wall` from `is_quarter_volume`.
- Rebuilt **`tests/headless_spec.json`** to be 100% idempotent on persistent worlds (no hardcoded `#1` IDs), explicitly checking `paused true` twice (set vs toggle), `(0.00, 10.00, 0.00)` uncentered impulse, `(0.00, 72.00, 0.00)` uncentered translation, `name get`, `storage find`, `forceload add/query/remove`, `spawn joint_test`, `debug joint list`, `shatter sub_level`, `remove all`, `prune_holding_chunks`, `list`, and stricter forbidden log patterns.
- Fixed a deadlock in `mod/src/lib.rs` test `assemble_and_shatter_commands_move_world_blocks` by scoping the `state.world.lock()` guard.

## Build Artifact
- Path: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/sable.hmod`
- SHA-256: `2ef1dfe66b63740db07ff968cce646734a2e8db119d069838b83049c8cf9bdf0`
- Size: `43,826` bytes
- License: PolyForm Shield License 1.0.0 (`ARR_USE_JAR`, no split-license; `0` upstream files inside `.hmod`, `arr=0`)
- Nightly compatibility: `portable`
