# Testing: Better Advancements (`betteradvancements`)

Port target: Horizon Nightly `nightly-2026-12-25-0342a42` (MC 26.4.1)
Upstream jar audited: `BetterAdvancements-NeoForge-1.21.1-0.4.3.21.jar` (all 36 classes accounted for)
Asset policy: `ARR_USE_JAR` — zero upstream textures, models, sounds, or lang files copied. `[[jar]]` verified with exact SHA-512.
Declared blocks: **0** (visual block screenshot check n/a).

## Deep Audit Fixes (vs. Upstream Bytecode)

1. **OR-requirement advancement completion bug (`lib.rs`, `game.rs`):** `player_advancement_progress` and `/ba info` previously checked `!criteria.is_empty() && unobtained.is_empty()`, misclassifying OR-requirement advancements (e.g. `minecraft:story/mine_stone`) as incomplete. Now uses `event.progress.done` / `prog.done` directly.
2. **Centered window & `SIDE = 30` margin bug (`rules.rs`):** `ScreenLayout::compute` previously used `PADDING * 2` (18) instead of `SIDE * 2` (60), pinning scaled windows to the top-left instead of centering with `(screen - internal) / 2` and using `window_y = offset_y + 35` instead of `offset_y + TOP (40)`. Fixed to match `BetterAdvancementsScreen.render` bytecode exactly so side tabs stay on-screen.
3. **Tab pagination (`rules.rs`, `game.rs`, `lib.rs`):** Added `TabPagination` / `compute_tab_pages`, `<` / `>` widgets (`MOD_PAGE_PREV`, `MOD_PAGE_NEXT`), `page_up` / `page_down` keys, `"%d / %d"` page indicator, and page-sliced tab hit-testing.
4. **Per-tab scroll history & clamping (`game.rs`, `lib.rs`):** Added `scroll_history: BTreeMap<String, (f64, f64)>` matching `BetterAdvancementTab.storeScroll` / `loadScroll` (saved on tab switch, Escape, Close button, and `CloseModScreen`), plus `clamp_scroll` clamping against computed node bounds and hovered tab tooltips.
5. **Connection line outline & `screenScale` thickness (`rules.rs`, `game.rs`):** Added `direct_line_thickness(screen_scale, is_border)` matching the exact `tableswitch` in `BetterAdvancementWidget.drawConnection` (`1: 1.5/0.5, 2: 2.25/0.75, 3: 2.0/0.6666667, 4: 2.125/0.625, default: 3.0/1.0`) and added the black border pass behind colored lines.
6. **Inventory `"BA"` button geometry (`game.rs`):** Matched upstream `BetterAdvancementsScreenButton` placement `[x + w, y, 28.0, 32.0]`.
7. **JSON snapshot merge & hidden recipe reporting (`rules.rs`, `game.rs`):** Added `ProgressSnapshot::merge_json_snapshot` (merges `done` and new obtained criteria without clobbering live `unobtained_criteria`), added `recipe_count()`, reported `recipes_hidden=N` in `/ba progress` when only recipe unlocks exist, enabled `/ba progress recipes` inspection, and added `/ba reset` subcommand to restore all 16 defaults.

## Automated Checks (`bash ports/betteradvancements/check.sh`)

- **Stage 1/4 — Pure logic unit tests (`tests/logic`):** `16 passed; 0 failed; 0 warnings`
  - `mod_id_and_keys_are_valid`
  - `color_helper_matches_java_semantics`
  - `criteria_detail_variants_and_flags`
  - `config_defaults_match_upstream_config_values`
  - `config_set_and_get_by_snake_and_camel_keys`
  - `config_round_trip_all_16_keys`
  - `better_display_info_defaults_and_json_overrides`
  - `tab_type_layout_matches_better_advancements`
  - `tab_pagination_and_direct_line_thickness`
  - `criterion_grid_packing_and_modes`
  - `screen_layout_zoom_and_scroll_clamping`
  - `connection_segments_respect_line_modes`
  - `alphabetical_tab_sorting`
  - `parse_advancements_json_and_format_report`
  - `parse_done_array_json_format`
  - `merge_json_snapshot_and_hidden_recipe_reporting`
- **Stage 2/4 — Horizon SDK / `FakeHost` tests (`mod/`):** `11 passed; 0 failed; 0 warnings`
  - `registers_all_16_valid_settings_and_loads_with_mods`
  - `builds_command_tree_with_alias`
  - `tracks_advancement_done_and_progress_events`
  - `or_requirement_advancement_uses_progress_done_flag`
  - `server_commands_status_config_set_cycle_progress`
  - `command_reset_and_recipe_progress_reporting`
  - `screen_widgets_inventory_button_respects_config`
  - `screen_widgets_and_clicks_on_advancements_screen`
  - `mod_screen_tab_scroll_history_and_pagination_widgets`
  - `screen_input_scroll_drag_keys_tab_click_and_shift`
  - `widget_click_ignores_other_owners`
- **Stage 3/4 — Content build (`tools/build_content.py`):** ARR-safe skip (0 upstream assets extracted).
- **Stage 4/4 — Pack & check `.hmod` (`cargo-horizon-mod build` + `check`):**
  - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/betteradvancements.hmod`
  - Size: `42,202 bytes` (SHA-256: `0dd4d5fbdd7a80ad90deac29e05e388eea0ca9553f3031fb49f8304290f15eed`)
  - Compatibility: `portable` (`native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/4b21053b491513f3991272cca1898e39889de06c`)
  - Archive contents verified clean: `Cargo.lock`, `Cargo.toml`, `horizon-mod.toml`, `src/game.rs`, `src/lib.rs`, `src/rules.rs`, `uses.json` (zero upstream assets).
- **Texture Audit (`scaffold/texture_audit.py betteradvancements`):** `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`

## Headless Verification (`tests/headless_spec.json`)

Expanded to 29 steps covering:
- `betteradvancements status`
- `betteradvancements config` (asserts `#DBA213` and `#0489C1`)
- `betteradvancements set ui_scaling 75`
- `betteradvancements set criteria_detail All`
- `betteradvancements set default_completed_icon_color 112233` (asserts `#112233`)
- `betteradvancements set invalid_key foo` (asserts error handling)
- `betteradvancements cycle lines` (`Direct` → `Hidden`)
- `betteradvancements cycle criteria` (`All` → `Off`)
- `betteradvancements cycle debug` (`true`)
- `betteradvancements progress` & `betteradvancements progress recipes`
- `ba reset` (asserts all 16 options reset)
- `ba status` (asserts alias + default summary restored)

Status: `pending` (awaiting `@verifier` live `wave_verify.py` run on the updated `.hmod`).

## Known Horizon 0342a42 API Gaps

1. No `AdvancementsClientHost::tree()` / `AdvancementsServerHost::list_advancements()` to enumerate all advancement definitions + `DisplayInfo`. Vanilla `"advancements"` screen is preserved intact with live toolbar/overlay/debug-coords instead of blanking out the tree; the clean-room `Screen::Mod` viewer displays tracked progress & criteria.
2. No `ClientHost::open_screen(ScreenTarget::Advancements)` outside `screen_opening`, so the optional inventory `"BA"` button opens the clean-room `Screen::Mod` viewer.
3. `data_pack_files` is write-only, so external datapack `better_display` JSON sections cannot be read at reload time (parser exists in `rules.rs`).
4. Remote dedicated-server client sync payload is not yet wired (in singleplayer/integrated server `ModState` is shared in-process).
5. Upstream NeoForge mod-interop events (`AdvancementDrawConnectionsEvent`, `AdvancementMovedEvent`, `IBetterDisplayInfo` mixin, `publicguiannouncement` compat) have no direct Horizon native equivalent.
