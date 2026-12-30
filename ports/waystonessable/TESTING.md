# Testing — WaystonesSable

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (13/13 passed, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (5/5 passed, 0 warnings) |
| 3 | Content build (`tools/build_content.py`) | Assets | PASS (2 lang files + 1 relocated 16x16 RGBA group sprite + bundled `NOTICE`; 5 NeoForge GameTest structures omitted) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`29,772` bytes, 11 entries incl. `NOTICE`, SHA-256 `ab1c2e575547b0f2a3537bc9310d85906b0414e908bec3deeaeeec8080f2b518`, `Nightly compatibility: portable`) |
| 5 | `scaffold/texture_audit.py waystonessable` | Audit | PASS (`tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending verifier re-run (idempotent expanded spec in `tests/headless_spec.json`, 28 steps) |

## Deep Parity Audit Fixes (2026-12-29)
- **Bundled `NOTICE` inside `.hmod`**: Updated `NOTICE` with exact upstream attribution (MIT declared in `META-INF/neoforge.mods.toml`, no standalone `LICENSE` inside `waystonessable-1.0.7.jar`, all 3 extracted/relocated assets listed) and synced `NOTICE` -> `mod/NOTICE` in `tools/build_content.py`. Verified `NOTICE` present in `dist/waystonessable.hmod` and zero foreign/ARR leakage.
- **`PlotGrid::get_plot_coordinate` & `get_plot_coordinate_at` (`mod/src/rules.rs`)**: Added exact port of `SableWaystoneCompat.getPlotCoordinate(ServerLevel, BlockPos)` (bounds, negative local plot, active-or-occupied check, `INVALID_PLOT_COORDINATE` fallback) and wired `player_teleported` / `player_teleport_cause` via `game::plot_coord_for_pos`.
- **`resolve_visible_teleport_pos` (`mod/src/rules.rs`)**: Added exact port of `SableWaystoneCompat.resolveVisibleTeleportPos` (containing pose / stored pose with `-0.5` Y feet offset, dangling internal plot rejection, normal passthrough).
- **`resolve_visible_menu_fallback_pos` & menu safety (`mod/src/rules.rs`)**: Added exact port of `SableWaystoneCompat.resolveVisibleMenuFallbackPos` (non-internal placeholder -> non-internal `last_saved_chunk` center at `sea_level`) and ensured `filter_and_project_menu_entries` rejects non-finite or internal-plot resolved positions.
- **Snapshot unload simplification & guard pruning (`mod/src/rules.rs`, `mod/src/game.rs`)**: Simplified `on_sub_level_removed` finite guard and pruned expired entries from `server_guards` inside `arm_player_guard`.
- **Idempotent `tests/headless_spec.json`**: Starts and ends with `snapshot clear` + `status` (`snapshots=0`), exercises named + canonical hyphenated UUID keys, `snapshot list/get/remove/clear`, `project`, `guard 5`, and `activateall @p`.

## Verified Behaviors
- **Domain rules (`mod/src/rules.rs`)**:
  - `ClientTeleportGuard` 5,000 ms stop-tracking protection window with expiry auto-clear.
  - `WaystonePositionSnapshotStore` finite-only filtering, unload-only `Pose3d` transform & fallback tracking-point update, deterministic line codec.
  - `PlotGrid` bounds/occupancy math, `get_plot_coordinate`/`get_plot_coordinate_at`, internal plot check, and `ChunkPos` 64-bit coordinate pack/unpack.
  - `SableWaystoneCompat` feet offset (`-0.5` Y), `resolve_visible_teleport_pos`, `resolve_visible_menu_fallback_pos`, `DoubleBlockHalf` assembly expansion and attachment checks, Twinbound Feather target resolution, menu filtering/projection.
  - `SableTeleportPayload` (`Optional<UUID>` + 3x BE `f64`) and `SubLevelGuardPayload` (strict 64-bit `VarLong` rejecting 10th-byte overflow and trailing bytes).
  - Mixin fallback decision matrix, start/stop tracking packet decisions, and `CreateAttachedCheckCompat` (`Success`/`Pass`) adapter.
- **Horizon host integration (`mod/src/lib.rs`, `mod/src/game.rs`)**:
  - Registers both `play_to_client` payload channels (`waystonessable:sable_teleport`, `waystonessable:sublevel_guard`) with real handlers.
  - Registers 9 `/waystonessable` command usages (`status`, `guard`, `snapshot list/get/set/remove/clear`, `activateall`, `project`).
  - Flushes world-scoped snapshots on `snapshot set/remove/clear`, `world_saved`, and `server_stopping`; loads on `server_started`.
  - Arms teleport guard (pruning expired entries) and sends `SubLevelGuardPayload` with plot coordinate resolved from `plot_grid` on `player_teleported`, `player_teleport_cause` (including portals/gateways), and `player_changed_dimension`; arms `client_guard` on `teleport_command`.

## Notes
- `features = ["testing"]` is present only in `[dev-dependencies]` of `mod/Cargo.toml` (line 15).
- `horizon-mod.toml` omits `namespaces = ["waystonessable"]` because Horizon implicitly owns the mod's own package id (avoids `namespace waystonessable is listed twice`).
- No foreign namespaces (`waystones`, `sable`, `create`) are declared or emitted.
- Cleaned up broken `https://github.com/` placeholder in `README.md` and `NOTICE`.
