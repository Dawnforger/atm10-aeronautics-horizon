# Testing — Polymorphic Energistics

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (13 passed, 0 failed, 0 warnings) |
| 2 | Horizon SDK `FakeHost` / unit tests (`mod/`) | Integration | PASS (11 passed, 0 failed, 0 warnings) |
| 3 | Content extraction (`tools/build_content.py`) | Assets | PASS (6 LGPLv3.0 GUI sprites extracted under `polyeng`, 0 data, 0 foreign namespaces) |
| 4 | `scaffold/texture_audit.py polyeng` | Audit | PASS (`tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (`polyeng.hmod`, 28,448 bytes, SHA-256 `dd1b6f0a4f91a7232411f1be6720ef629f19c0a8fda9e077fcd78a8caf9d6ba9`, Nightly compatibility: portable) |
| 6 | Headless `horizon-client --headless --control` | Live | pending re-verify by `@verifier` (`tests/headless_spec.json` expanded to 28 steps / 14 feature assertions) |

## Audit Fixes Applied (Wave 3)
1. **Switched overlay rendering from `gui_render_post` to `screen_render_foreground` + `screen_closing`:** Fixes stale mouse coordinates (hover highlights never updated after `screen_init_post_v2`), fixes Z-order (previously drew on top of pause menus/toasts/tooltips), tracks live `screen.rect` on resize/terminal-style toggle, and resets overlay immediately on screen close.
2. **Server authority in `SelectRecipePayload::handle`:** Changed `require_in_conflicts` from `false` to `true` (via `apply_payload_message`), preventing clients from forging arbitrary recipe IDs outside their active conflict snapshot and matching `BaseTerminalWidget.selectRecipe` validation.
3. **Full `ItemStack` icon rendering + hover tooltips:** Stored `Vec<ItemStack>` (`result_stacks`) instead of `Vec<ItemKey>`, rendered via `DrawContext::item_stack` (preserving components/glint/potion tint, falling back to `DrawContext::item`), and added non-overlapping `DrawContext::gui_tooltip` tooltips for both selector and recipe buttons.
4. **Click-outside-to-close popup:** Clicking outside both the selector and popup buttons dismisses `popup_open` while returning `Flow::Continue` so the container click passes through normally.
5. **Per-player `encoding_mode` isolation:** `screen_mouse_button_pressed_pre` and `screen_render_foreground` now prefer `store.terminal(uuid).encoding_mode`; `/polyeng mode` only updates the client fallback for `CONSOLE_PLAYER_ID` so players cannot clobber each other's UI gating.
6. **Deterministic grid signature hashing (`Fnv1aHasher`):** `crafting_recipe_choice` now hashes `width`, grid cell presence, `ItemKey`, stack `count`, and recipe IDs with zero-delimiter separation.
7. **Safe `client_disconnecting`:** Tracks `last_local_uuid` instead of calling `host.local_player()` during disconnect (avoids phase panic caught by `FakeHost` test!).
8. **`is_valid_resource_id` total length check:** Enforces `id.len() <= MAX_RECIPE_ID_LEN` on the full `ns:path` string (not only `path`).

## Verified Pure-Rust Logic (`tests/logic/src/lib.rs`) — 13/13
- `mod_constants_match_upstream_jar` (`polyeng$selectRecipe`, `AE2WTLIB_Y_OFFSET = -19`, 25×25 / 16×16 sprites)
- `id_validation_accepts_namespaced_and_rejects_bad` (including full `ns:path` `MAX_RECIPE_ID_LEN` boundary)
- `classify_terminal_menus_matches_instanceof_checks`
- `ae2wtlib_y_pos_matches_bytecode` (`outputSlotY - (-19) = outputSlotY + 19`)
- `pattern_terminal_widget_gated_on_crafting_mode`
- `menu_mixins_state_transitions`
- `widget_layout_and_hit_testing` (WCT `+19` offset, 9-button cap, single-recipe empty popup, above-selector placement)
- `select_message_wire_round_trip_and_validation` (truncation, trailing bytes, bad UTF-8, `len=0`, `MAX_PAYLOAD_BYTES + 1`)
- `encoding_mode_parse_aliases_and_reject_unknown`
- `fnv1a_hasher_is_deterministic_and_sensitive`
- `menu_close_preserves_preference_and_kind_switch_resets_terminal`
- `selection_store_coexists_with_polymorph_and_queues_refresh`
- `formatters_report_status_and_conflicts`

## Verified Horizon SDK Integration (`mod/src/lib.rs`) — 11/11
- `registers_cleanly_on_fake_host`
- `commands_register_and_execute_status_select_clear`
- `command_mode_updates_pattern_terminal_state`
- `command_mode_rejects_invalid_and_select_clear_idempotent`
- `command_pick_and_list_use_recorded_conflicts`
- `apply_payload_enforces_active_conflicts_and_handles_clear_and_mode`
- `crafting_recipe_choice_records_and_overrides_coexisting`
- `screen_closing_resets_overlay_and_popup`
- `menu_closed_clears_transient_conflicts`
- `menu_closed_preserves_preference_and_clears_stacks`
- `client_disconnecting_resets_overlay`

## Expanded Live Headless Spec (`tests/headless_spec.json`)
- Verifies `/polyeng status` exact initial state (`ae2=false, ae2wtlib=false, polymorph=false, selected=none, conflicts=0, mode=crafting`)
- Verifies `/polyeng select minecraft:oak_planks`, duplicate idempotency (`already selected`), and persistence in `/polyeng status`
- Verifies `/polyeng mode bogus` rejection, `/polyeng mode stonecutting` persistence in `/polyeng status`, and restore to `crafting`
- Verifies `/polyeng list` empty conflict report, `/polyeng pick 0` out-of-bounds rejection, and `/polyeng pick -1` negative rejection
- Verifies `/polyeng clear`, duplicate idempotency (`no active selection to clear`), and final `selected=none` in `/polyeng status`
- Note: Brigadier rejects uppercase `NOT_VALID` for `<recipe:id>` before reaching `run_mod_command`; our handler's own `invalid recipe id` check is unit-tested directly in `command_pick_and_list_use_recorded_conflicts`.
