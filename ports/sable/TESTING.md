# Testing — Sable

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules & physics tests (`tests/logic`) | Unit | PASS (13/13) |
| 2 | Horizon SDK `FakeHost` & `WorldOps` tests (`mod/`) | Integration | PASS (7/7) |
| 3 | `tools/build_content.py` (`ARR_USE_JAR` leak guard) | Policy | PASS (0 files staged) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/sable.hmod`, 42,514 bytes, portable) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending (awaiting orchestrator wave `native-build`) |

## Notable Fixes Made
- Fixed `horizon-mod.toml` duplicate namespace error (`namespaces = ["sable"]` -> `namespaces = []`, since `id = "sable"` is implicitly owned in Horizon 0342a42).
- Updated `server_tick` to match `ServerTickPhase::ServerTickEnd { world_running }` and respect tick freeze.
- Wired per-world persistence via `server_started`, `world_save_start`, `server_stopping`, and `ServerHost::world_data_files()` (`sub_levels.sable`).
- Fixed partial `block_display` summon index mismatch by tracking exact `(local_pos, entity_id)` pairs in `game::State`.
- Added pose-change deduplication so stationary sub-levels do not resend display transforms every tick.
- Added `sable shatter connected`, `sable shatter sphere`, `sable shatter cube`, `sable spawn block`, and `sable spawn joint_test` commands (49 usages total).
- Refined `rules::lookup_block_props` to match upstream Sable 2.0.6 tag priorities (`super_light` priority 1001 for wooden slabs/stairs, `normal_slabs`, `lily_pad`, `ice` fragility).
- Introduced narrow `game::WorldOps` adapter (`HorizonOps` in production, `MockWorldOps` in unit tests) because Horizon SDK `FakeHost` leaves `dimension_key_id` and `summon` unimplemented.
- Updated `FakeHost` tests for `PermissionLevel::Owners` and `Identifier::from_parts`.

## Build Artifact
- Path: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/sable.hmod`
- SHA-256: `efec3f985e1492fd9609e70611ef0f5eee799a45ce47f02f1a01b7a3140af692`
- Nightly compatibility: `portable`
