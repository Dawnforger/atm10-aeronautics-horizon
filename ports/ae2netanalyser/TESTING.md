# Testing Report: AE2NetworkAnalyzer (`ae2netanalyser`)

- **Mode:** `native`
- **Asset policy:** `PERMISSIVE_EXTRACT` (LGPL-3.0, GlodBlock; `NOTICE` bundled inside `.hmod`)
- **Source jar:** `/home/dawn/Desktop/atm10A server files/mods/AE2NetworkAnalyzer-1.21-2.1.5-neoforge.jar`
- **Target:** Horizon Nightly `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC 26.4.1, API `0.2`)
- **Declared blocks:** `0` | **Items:** `2` (`ae2netanalyser:network_analyser`, `ae2netanalyser:tick_analyser`)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/ae2netanalyser.hmod` (1,608,763 bytes, 32 entries, SHA-256 `b3f96dad8fa66321d9ff19baa964f5e75e1991a2e52f9aabedd810b80fc8084d`)

## Automated Verification (`bash ports/ae2netanalyser/check.sh`)

| Stage | Result | Details |
| --- | --- | --- |
| `1/4` Pure-Rust logic tests (`tests/logic`) | PASS | **16 passed; 0 failed** (`analyser_mode_cycle_and_visibility`, `channel_modes_match_ae2_limits`, `flag_bit_packing_matches_java_codec`, `default_colors_match_source_jar`, `node_and_link_classification`, `analyser_config_size_clamp_and_reset`, `tick_config_filter_boundaries`, `profile_color_curve_matches_java`, `profiler_job_and_request_box_lifecycle`, `player_tracker_throttles_same_pos_for_100_ticks`, `fallback_bfs_scans_adjacent_ae2_blocks`, `overlay_plans_respect_mode_channel_mode_and_filters`, `dense_link_width_ratio_and_channels_mode_hides_numbers`, `bfs_respects_max_nodes_and_classify_filters_deco`, `profile_rate_formatting`, `mod_and_item_ids_valid`) |
| `2/4` Horizon SDK `FakeHost` tests (`mod/`) | PASS | **5 passed; 0 failed**, **0 warnings** (`registers_components_and_commands_on_fake_host`, `commands_update_config_and_profile_lifecycle`, `non_op_player_denied_profiler_and_component_roundtrip`, `data_pack_files_gated_on_ae2_presence`, `lifecycle_hooks_clear_tracker_and_commands_validate_errors`) |
| `3/4` Content build (`tools/build_content.py`) | PASS | `data={'copied': 2, 'skipped_cond': 0, 'skipped_recipe_type': 0, 'invalid_json': 0}`, `recipes_converted=1`, `staged_ae2=2` (emitted to `mod/src/optional_data.rs`), `assets=18`, `items=2`, `mod/NOTICE` synced |
| `4/4` Pack & check `.hmod` | PASS | `cargo-horizon-mod build` + `cargo-horizon-mod check` passed (`Nightly compatibility: portable`, 32 entries including `NOTICE` and `src/optional_data.rs`, `features = ["testing"]` only in `[dev-dependencies]`, 0 un-gated `ae2:*` recipes/advancements in `data/`) |

## Texture Audit (`scaffold/texture_audit.py ae2netanalyser`)

- `tex=100% ok=True blk=0/0 itm=2/2 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`
- Vanilla 26.4.1 `minecraft:items` atlas stitches `item/` directory across all namespaces automatically; `ae2netanalyser` declares 0 blocks so no `minecraft:blocks` override is needed.

## Upstream Bytecode Audit Fixes (`javap -c -p`)

1. **`MAX_NODE_SIZE` `1.0` -> `0.9`:** Matches `GuiAnalyser.changeSize` (`GlodUtil.clamp(size, 0.1d, 0.9d)`).
2. **`AnalyserMode::show_channel_numbers`:** Matches `NetworkRender.tick` — channel numbers draw only in `AnalyserMode::Full`, not `Channels`.
3. **Dense link thickness ratio (`4:1`):** `OverlayLine.width` carries `DENSE_LINK_WIDTH` (`6.0`) vs `NORMAL_LINK_WIDTH` (`1.5`), matching `NetworkRender.drawLink` (`0.1` vs `0.025`).
4. **Profile box half-extent `0.51` -> `0.4`:** Matches `ProfileRender.createVBO` (`CUBE_SIZE = 0.8f`, `drawCube` halves it to `0.4`).
5. **Alpha support in color parsing:** `ColorData::parse_hex` accepts both 6-digit `rrggbb` (default alpha `0.8`) and 8-digit `aarrggbb`, matching `GuiAnalyser.ColorWindow` RGBA editing.
6. **Main-hand overlay gating & stack config reads:** `render_level_stage` now checks `host.local_held_stack(Hand::Main)` and reads `COMP_ANALYZER_CONFIG`/`COMP_GLOBAL_POS`/`COMP_TICK_CONFIG` from the held stack, matching `NetworkRender.hook` and `ProfileRender.hook`.
7. **Tracker lifecycle parity:** Wired `player_changed_dimension` and `player_respawned` hooks to clear `PlayerTracker` alongside `player_logged_out`, matching upstream `PlayerTracker`.
8. **Tick Profiler permission parity:** `right_click_item` now checks `is_singleplayer_owner(server) || permission_level(server).unwrap_or(0) >= 1` instead of hardcoding `true`, matching `RequestBox.checkPermission`.
9. **Zero-error standalone data gating:** Moved AE2-dependent `recipe/analyser.json` and `advancement/recipes/misc/analyser.json` out of `mod/data/` into generated `mod/src/optional_data.rs`, pushed via `Hooks::data_pack_files` only when `ctx.mods().get("ae2").is_some()`.
10. **License attribution in `.hmod`:** Synced `NOTICE` into `mod/NOTICE` so it is packaged inside `dist/ae2netanalyser.hmod`.

## Headless Verification

- **Status:** `pending_reverify` (orchestrator `@verifier` runs wave-level `horizon-launcher native-build` + headless runner).
- **Spec:** [`tests/headless_spec.json`](tests/headless_spec.json) exercises `/ae2net status`, `/ae2net mode p2p`, `/ae2net size 0.95` (clamped to `0.90`), `/ae2net channel x2`, `/ae2net color node normal 8000ff88` (8-digit ARGB), `/ae2net reset`, `/ae2net profile filter 1 false`, `/ae2net profile start 10`, `/ae2net profile cancel`, `/ae2net scan`, `/ae2net clear`, `/give @p ae2netanalyser:network_analyser 1`, and `/give @p ae2netanalyser:tick_analyser 1`, with strict `forbidden_log_patterns` (`failed to load mod`, `panicked at`, `invalid data file`, `Couldn't parse data file`, `command was left out`).

## Known Gaps (Horizon 0342a42 / Missing AE2 Dependency)

- **AE2 Grid API / Mixin:** `appeng.*` (`IGrid`, `IGridNode`, `IGridConnection`, `TickManagerService`) and `MixinTickManagerService` bytecode injection are not present in Horizon 0342a42. Network scanning uses a deterministic adjacent `ae2:*` block BFS fallback (`rules::build_network_data_from_scan`), and the profiler engine (`RequestBox::accept_tick`) is ready to accept tick samples once AE2 is ported.
- **AE2 Screen Framework:** `MenuOpener` / `ContainerAnalyser` / `ContainerProfiler` (`assets/ae2/screens/*.json`) are unavailable; configuration is exposed via right-click cycling and `/ae2net` commands.
- **Recipe Dependencies:** Authentic `ae2:logic_processor` + `ae2:sky_dust` recipe & advancement are gated in `src/optional_data.rs` via `Hooks::data_pack_files` and activate automatically when `ae2` is loaded.
- **Multiplayer Payloads:** Custom S2C/C2S packets (`SNetworkDataUpdate`, `SProfileDataUpdate`, etc.) are deferred; overlays render locally via `render_level_stage(AfterLevel)` + `WorldDrawContext`.
- **GuideME:** `ae2guide` markdown and PNGs are extracted verbatim under `assets/ae2netanalyser/ae2guide/`.
- **Minor display polish:** `ProfileData::format_rate` shows 2 decimals below 10µs/t and 1 decimal below 100µs/t rather than upstream's truncating `(int)` cast.
