# Testing — Sophisticated Item Actions

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (16/16) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (9/9, 0 warnings) |
| 3 | Content build (`tools/build_content.py`, `ARR_USE_JAR`) | Policy | PASS (0 upstream assets extracted) |
| 4 | Texture audit (`scaffold/texture_audit.py`) | Assets | PASS (`tex=100% ok=True blk=0/0 itm=0/0 mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` | Package | PASS (portable, `41878 B`, SHA-256 `fecb8ef4aaa35a9a76224c4a7674a0a9392180324f7ebe8735d3ed0e30f2e119`) |
| 6 | `cargo-horizon-mod check` | Package | NOTE: returns `jar sophisticateditemactions 0.5.18 (d9b4e07e82b5): not found by SHA-512` (same error on baseline `.hmod`, `aeroworks`, `aether`, `ars_elemental`, `camol`), although `sha512sum` of `~/.local/share/horizon/jars/d9b4e07e...jar` matches verbatim and `cargo-horizon-mod horizon-mod use-jar` confirms it is already staged |
| 7 | Headless `horizon-client --headless --control` | Live | pending `@verifier` `wave_verify.py` (expanded `tests/headless_spec.json`) |

## Deep Audit Fixes vs `sophisticateditemactions-1.21.1-0.5.18.441.jar`
1. **Default keybinds aligned to `ClientEventHandler.<clinit>`**: changed from `h`/`u`/`y` to exact upstream GLFW bindings `key.keyboard.semicolon` (59), `key.keyboard.apostrophe` (39), `key.keyboard.backslash` (92).
2. **Deposit pass ordering fixed (`StandardStorageActionHandler.insertIntoDepositItemHandlers`)**: both `rules::plan_deposit` and `game::perform_deposit` now process `MatchingStack` tier before `MatchingItem` tier, and within each tier run Pass 1 (merge into existing compatible stacks) across **all** containers before Pass 2 (empty slots) across that tier.
3. **2D `HighlightDirectionOverlay` HUD compass bar implemented**: registered `sophisticateditemactions:highlight_directions` above `minecraft:hotbar` via `register_gui_layers` / `gui_layer_draw`, reading `ClientHost::camera()` and drawing a clean-room procedural `182×5` track at `y = H-80` with center tick and grouped green/blue `5×5` dots fading out via `OVERLAY_FADE_STEP = 0.04`.
4. **Added `/sia restock_recipe <item:item> [sets]`**: queries `host.recipes_of_type("minecraft:crafting")` + `Ingredient::item_keys`, respects `ServerConfig.recipe_restock_enabled` (reports `"disabled by the server"` when off), computes shortfalls without double-counting items already in player inventory (`"already available"` when satisfied), scores candidate recipes by available storage stock (handles multi-recipe items like `minecraft:stick` from planks vs bamboo), and pulls ingredients atomically inside `host.transaction(...)`.
5. **Fixed discovery nudge session closing**: `screen_closing` detects server-opened menus and dispatches `ClientAction::CloseContainer` (`4`) in `client_tick_post` so `close_active_session()` runs on container close; `player_logged_out` flushes active sessions and resets `session_nudges_shown`.

## Pure-Rust Logic Tests (`tests/logic/src/lib.rs`, 16/16)
- `mod_id_and_constants_match_atm10a_jar`
- `keybind_defaults_match_atm10a_jar_glfw_codes`
- `color_helpers_and_match_priority`
- `highlight_duration_scales_with_distance`
- `range_group_key_and_chunk_tiling`
- `wireframe_edges_and_flight_curve`
- `direction_dots_hide_close_center_and_group_nearby`
- `overlay_fade_and_layout_helpers`
- `deposit_prefers_matching_stack_then_nearest_container`
- `deposit_runs_matching_slot_pass_across_all_containers_before_empty_slots`
- `deposit_matching_stack_tier_beats_matching_item_tier_even_for_empty_slots`
- `restock_scope_item_alternatives_and_recipe`
- `recipe_shortfalls_reserve_existing_inventory_without_double_counting`
- `nudge_state_machine_respects_thresholds_cooldowns_and_suppression`
- `nudge_session_records_both_deposit_and_restock_when_both_occur`
- `wire_codecs_round_trip_and_reject_malformed`

## Horizon SDK Tests (`mod/src/lib.rs`, 9/9)
- `registers_cleanly_on_fake_host`
- `commands_report_status_config_and_reject_unknown_scope`
- `commands_register_without_shadowing_and_unknown_scope_or_config_rejected`
- `key_to_action_matches_bare_and_namespaced_ids`
- `keybind_defaults_match_upstream_glfw_codes_and_gui_layer_registered`
- `highlight_payload_and_expiry_work_cleanly`
- `highlight_state_tracks_expiry_and_overlay_alpha`
- `nudge_session_closes_and_logout_resets_session_cap`
- `close_container_action_decodes_and_queues_via_dispatch`

## Live Headless Spec (`tests/headless_spec.json`)
Covers `/sia status`, `/sia config recipe_restock false/true`, `/sia config nudges false/true`, `/sia nudges`, `/sia nudges reset`, placing a chest with cobblestone/oak planks, `/sia highlight minecraft:cobblestone`, `/sia deposit hotbar`, `/sia restock_item minecraft:cobblestone 20`, `/sia restock_recipe minecraft:stick` (disabled, pulls 2 planks, already available). Forbidden log patterns include `failed to load mod.*sophisticateditemactions`, `panicked at.*sophisticateditemactions`, `sophisticateditemactions.*invalid data file`, and `recipes: invalid ingredient.*sophisticateditemactions`.

## Hygiene
- Declared blocks: **0** | Declared items: **0**
- `features = ["testing"]` is strictly in `[dev-dependencies]` of `mod/Cargo.toml`.
- Zero upstream ARR assets in `mod/assets/` or the `.hmod`; `[[jar]]` matches exact upstream SHA-512 `d9b4e07e82b5...`.
- Zero foreign compat namespaces declared in `horizon-mod.toml`.
