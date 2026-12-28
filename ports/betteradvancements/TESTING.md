# Testing: Better Advancements (`betteradvancements`)

Port target: Horizon Nightly `nightly-2026-12-25-0342a42` (MC 26.4.1)
Upstream jar inspected: `BetterAdvancements-NeoForge-1.21.1-0.4.3.21.jar`
Asset policy: `ARR_USE_JAR` — zero upstream textures, models, sounds, or lang files copied.

## Automated Checks (`bash ports/betteradvancements/check.sh`)

- **Stage 1/4 — Pure logic unit tests (`tests/logic`):** `13 passed; 0 failed; 0 warnings`
  - `mod_id_and_keys_are_valid`
  - `color_helper_matches_java_semantics`
  - `criteria_detail_variants_and_flags`
  - `config_defaults_match_upstream_config_values`
  - `config_set_and_get_by_snake_and_camel_keys`
  - `better_display_info_defaults_and_json_overrides`
  - `tab_type_layout_matches_better_advancements`
  - `criterion_grid_packing_and_modes`
  - `screen_layout_zoom_and_scroll_clamping`
  - `connection_segments_respect_line_modes`
  - `alphabetical_tab_sorting`
  - `parse_advancements_json_and_format_report`
  - `parse_done_array_json_format`
- **Stage 2/4 — Horizon SDK / `FakeHost` tests (`mod/`):** `7 passed; 0 failed; 0 warnings`
  - `registers_all_16_valid_settings_and_loads_with_mods`
  - `builds_command_tree_with_alias`
  - `tracks_advancement_done_and_progress_events`
  - `server_commands_status_config_set_cycle_progress`
  - `screen_widgets_inventory_button_respects_config`
  - `screen_widgets_and_clicks_on_advancements_screen`
  - `widget_click_ignores_other_owners`
- **Stage 3/4 — Content build (`tools/build_content.py`):** ARR-safe skip (0 upstream assets extracted).
- **Stage 4/4 — Pack & check `.hmod` (`cargo-horizon-mod build` + `check`):**
  - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/betteradvancements.hmod`
  - Size: `37,967 bytes` (SHA-256: `cadfe8c8498188252e026715aa164771b10324ffdc13de1de47ce7523aa83681`)
  - Compatibility: `portable` (`native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/4b21053b491513f3991272cca1898e39889de06c`)
  - Archive contents verified clean: `Cargo.lock`, `Cargo.toml`, `horizon-mod.toml`, `src/game.rs`, `src/lib.rs`, `src/rules.rs`, `uses.json` (no upstream assets).

## Headless Verification

`tests/headless_spec.json` is prepared with live server command checks:
- `betteradvancements status` → asserts `[Better Advancements] v0.4.3-alpha.1`
- `betteradvancements config` → asserts `default_completed_icon_color = #DBA213`
- `betteradvancements set ui_scaling 75` → asserts `Set ui_scaling = 75`
- `betteradvancements cycle lines` → asserts `lines = Direct`
- `betteradvancements progress` → asserts `[Better Advancements]`

Status: `pending_wave_native_build` (per orchestrator rules, `horizon-launcher native-build` is run at the wave level, not by individual workers).

## Known Horizon 0342a42 API Gaps

1. No `AdvancementsClientHost::tree()` / `AdvancementsServerHost::list_advancements()` to enumerate all advancement definitions + `DisplayInfo`. Vanilla `"advancements"` screen is preserved intact with live toolbar/overlay/debug-coords instead of blanking out the tree; the clean-room `Screen::Mod` viewer displays tracked progress & criteria.
2. No `ClientHost::open_screen(ScreenTarget::Advancements)` outside `screen_opening`, so the optional inventory `"BA"` button opens the clean-room `Screen::Mod` viewer.
3. `data_pack_files` is write-only, so external datapack `better_display` JSON sections cannot be read at reload time (parser exists in `rules.rs`).
4. Remote dedicated-server client sync payload is not yet wired (in singleplayer/integrated server `ModState` is shared in-process).
5. Upstream NeoForge mod-interop events (`AdvancementDrawConnectionsEvent`, `AdvancementMovedEvent`, `IBetterDisplayInfo` mixin) have no direct Horizon native equivalent.
