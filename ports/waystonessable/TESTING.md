# Testing — WaystonesSable

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (11/11 passed, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (5/5 passed, 0 warnings) |
| 3 | Content build (`tools/build_content.py`) | Assets | PASS (2 lang files + 1 relocated group sprite; 5 NeoForge GameTest structures omitted) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`28,316` bytes, SHA-256 `3890a409947236b6d3ff7a765ae8dafa08ee48cedca2dbbffeb84c13b2ddf66e`, `Nightly compatibility: portable`) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending wave-level `horizon-launcher native-build` (spec ready in `tests/headless_spec.json`) |

## Verified Behaviors
- **Domain rules (`mod/src/rules.rs`)**:
  - `ClientTeleportGuard` 5,000 ms stop-tracking protection window with expiry auto-clear.
  - `WaystonePositionSnapshotStore` finite-only filtering, unload-only `Pose3d` transform & fallback tracking-point update, deterministic line codec.
  - `PlotGrid` bounds/occupancy math, internal plot check, and `ChunkPos` 64-bit coordinate pack/unpack.
  - `SableWaystoneCompat` feet offset (`-0.5` Y), `DoubleBlockHalf` assembly expansion and attachment checks, Twinbound Feather target resolution, menu filtering/projection.
  - `SableTeleportPayload` (`Optional<UUID>` + 3x BE `f64`) and `SubLevelGuardPayload` (strict 64-bit `VarLong` rejecting 10th-byte overflow and trailing bytes).
  - Mixin fallback decision matrix, start/stop tracking packet decisions, and `CreateAttachedCheckCompat` (`Success`/`Pass`) adapter.
- **Horizon host integration (`mod/src/lib.rs`, `mod/src/game.rs`)**:
  - Registers both `play_to_client` payload channels (`waystonessable:sable_teleport`, `waystonessable:sublevel_guard`) with real handlers.
  - Registers 9 `/waystonessable` command usages (`status`, `guard`, `snapshot list/get/set/remove/clear`, `activateall`, `project`).
  - Flushes world-scoped snapshots on `snapshot set/remove/clear`, `world_saved`, and `server_stopping`; loads on `server_started`.
  - Arms teleport guard and sends `SubLevelGuardPayload` on `teleport_command`, `player_teleported`, `player_teleport_cause` (including portals/gateways), and `player_changed_dimension`.

## Notes
- `features = ["testing"]` is present only in `[dev-dependencies]` of `mod/Cargo.toml`.
- `horizon-mod.toml` omits `namespaces = ["waystonessable"]` because Horizon implicitly owns the mod's own package id (avoids `namespace waystonessable is listed twice`).
- No foreign namespaces (`waystones`, `sable`, `create`) are declared or emitted.
