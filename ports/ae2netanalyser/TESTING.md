# Testing Report: AE2NetworkAnalyzer (`ae2netanalyser`)

- **Mode:** `native`
- **Asset policy:** `PERMISSIVE_EXTRACT` (LGPL-3.0, GlodBlock)
- **Source jar:** `/home/dawn/Desktop/atm10A server files/mods/AE2NetworkAnalyzer-1.21-2.1.5-neoforge.jar`
- **Target:** Horizon Nightly `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC 26.4.1, API `0.2`)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/ae2netanalyser.hmod` (1,607,483 bytes, SHA-256 `7bcd50d2e6d58b7993a8c097b451af15f3f6e79c5fcd55ba6d175d3d085d2d25`)

## Automated Verification (`bash ports/ae2netanalyser/check.sh`)

| Stage | Result | Details |
| --- | --- | --- |
| `1/4` Pure-Rust logic tests (`tests/logic`) | PASS | **13 passed; 0 failed** (`analyser_mode_cycle_and_visibility`, `channel_modes_match_ae2_limits`, `flag_bit_packing_matches_java_codec`, `default_colors_match_source_jar`, `node_and_link_classification`, `analyser_config_size_clamp_and_reset`, `tick_config_filter_boundaries`, `profile_color_curve_matches_java`, `profiler_job_and_request_box_lifecycle`, `player_tracker_throttles_same_pos_for_100_ticks`, `fallback_bfs_scans_adjacent_ae2_blocks`, `overlay_plans_respect_mode_channel_mode_and_filters`, `mod_and_item_ids_valid`) |
| `2/4` Horizon SDK `FakeHost` tests (`mod/`) | PASS | **3 passed; 0 failed**, **0 warnings** (`registers_components_and_commands_on_fake_host`, `commands_update_config_and_profile_lifecycle`, `non_op_player_denied_profiler_and_component_roundtrip`) |
| `3/4` Content build (`tools/build_content.py`) | PASS | `data={'copied': 2, 'skipped_cond': 0, 'skipped_recipe_type': 0, 'invalid_json': 0}`, `recipes_converted=1`, `assets=22`, `items=2` (+ Horizon item declarations, creative tab, 26.4.1 `assets/ae2netanalyser/items/*.json`) |
| `4/4` Pack & check `.hmod` | PASS | `cargo-horizon-mod build` + `cargo-horizon-mod check` passed (`Nightly compatibility: portable`, 36 entries verified, `features = ["testing"]` only in `[dev-dependencies]`) |

## Headless Verification

- **Status:** `pending_orchestrator_native_build` (native mod; orchestrator runs wave-level `horizon-launcher native-build` + headless runner).
- **Spec:** [`tests/headless_spec.json`](tests/headless_spec.json) exercises `/ae2net status`, `/ae2net mode p2p`, `/ae2net size 0.6`, `/ae2net channel x2`, `/ae2net profile start 10`, `/ae2net profile cancel`, `/give @p ae2netanalyser:network_analyser 1`, `/give @p ae2netanalyser:tick_analyser 1`, and `/ae2net reset`.

## Known Gaps (Horizon 0342a42 / Missing AE2 Dependency)

- **AE2 Grid API / Mixin:** `appeng.*` (`IGrid`, `IGridNode`, `IGridConnection`, `TickManagerService`) and `MixinTickManagerService` bytecode injection are not present in Horizon 0342a42. Network scanning uses a deterministic adjacent `ae2:*` block BFS fallback (`rules::build_network_data_from_scan`), and the profiler engine (`RequestBox::accept_tick`) is ready to accept tick samples once AE2 is ported.
- **AE2 Screen Framework:** `MenuOpener` / `ContainerAnalyser` / `ContainerProfiler` (`assets/ae2/screens/*.json`) are unavailable; configuration is exposed via right-click cycling and `/ae2net` commands.
- **Recipe Dependencies:** `data/ae2netanalyser/recipe/analyser.json` uses Horizon 26.4.1 flat keys and retains authentic `ae2:logic_processor` and `ae2:sky_dust` ingredients.
- **Multiplayer Payloads:** Custom S2C/C2S packets (`SNetworkDataUpdate`, `SProfileDataUpdate`, etc.) are deferred; overlays render locally via `render_level_stage(AfterLevel)` + `WorldDrawContext`.
- **GuideME:** `ae2guide` markdown and PNGs are extracted verbatim under `assets/ae2netanalyser/ae2guide/`.
