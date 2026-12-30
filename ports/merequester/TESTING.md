# Testing — ME Requester (`merequester`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS** (12 passed, 0 failed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **PASS** (6 passed, 0 failed, 0 warnings) |
| 3 | Clean-room content & `[[jar]]` layering (`tools/build_content.py`) | Content (`ARR_USE_JAR`) | **PASS** (`texture_audit`: `tex=100% ok=True blk=1/1 itm=3/3 arr=0`, MC 26.4.1 loot table schema fixed) |
| 4 | `cargo-horizon-mod build` + `check` | Package | **PASS** (`dist/merequester.hmod`, 37,805 bytes, SHA-256 `9c41b7f34884ace5a92bd489d54760f534d9e8d4c0ad1b9d1781f8ddeba65389`, portable, jar verified) |
| 5 | Headless `horizon-client --headless --control` + visual check | Live | Submitted to `@verifier` (expanded `tests/headless_spec.json` covering all 3 items, chained multi-batch `0 -> 16 -> 32`, rename/list/clear, and `loot give @p mine 0 100 0`) |

## Deep Audit Fixes Applied

1. **Critical multi-batch stall bug (`rules.rs`):** `on_storage_changed` and `handle_requests` previously updated `known_amount` without clearing `pending_amount`, so after crafting 1 batch (e.g. 16 of 32), `16 + 16 >= 32` stalled permanently at half target. Now matches `StorageManager.onStackChange`.
2. **Chained state transitions (`rules.rs` + `game.rs`):** Added `handle_requests_chained` (matching `RequesterBlockEntity.handleRequest(int)` recursive loop) and wired `tick()` / `step_all()` to it, with discriminant guard to prevent infinite looping on `BlockingState.simulated_plan`.
3. **MC 26.4.1 loot table schema bug (`tools/build_content.py`):** Fixed `data/merequester/loot_table/blocks/requester.json` from legacy 1.21.1 (`conditions: [{condition}]`, float `rolls: 1.0`, `bonus_rolls: 0.0`) to 26.4.1 (`condition: {type}`, integer `rolls: 1`, `random_sequence`).
4. **Drop buffered items on break (`rules.rs` + `lib.rs`):** `break_block` now drops `buffer_amount` via `level.pop_resource` (excluding `pending_amount` to avoid upstream duplication).
5. **Cross-mod recipes & advancements gated (`lib.rs`):** Added `Hooks::data_pack_files` gated on `host.mods().get("ae2")` (and `"ae2wtlib"` for wireless) emitting MC 26.4.1-schema flat-string recipes/advancements (0 emitted when `ae2` is absent).
6. **Creative inventory (`lib.rs`):** Added `build_creative_mode_tab_contents` populating `minecraft:functional_blocks` with all 3 items.
7. **Un-shadowed real `[[jar]]` textures (`tools/build_content.py`):** Removed procedural `block/requester.png`, `block/requester_active.png` (which conflicted with jar's 2-frame `requester_active.png.mcmeta`!), and `item/wireless_requester_terminal.png` so the verified local jar supplies the real textures. Switched block models to `minecraft:block/orientable` with real jar front face + vanilla `minecraft:block/iron_block` housing (zero `ae2:*` refs). Kept crisp procedural `item/requester_terminal.png` because upstream `part/requester_terminal.png` is a 44px overlay requiring `ae2:item/display_base` and outside vanilla atlases.

## Verification Details

- **Command:** `bash ports/merequester/check.sh && python3 scaffold/texture_audit.py merequester` → exit code `0`.
- **Logic tests (`tests/logic/src/lib.rs`, 12/12):**
  - `ids_and_config_validation`
  - `facing_with_vertical_spin_rules`
  - `request_status_translation_locking_and_serialization`
  - `submit_error_cpu_classification`
  - `request_edit_reset_and_component_round_trip`
  - `storage_slot_buffer_mismatch_and_partial_export`
  - `full_state_machine_craft_and_export_cycle`
  - `missing_and_cpu_error_states_plus_channel_gating`
  - `partial_export_stays_in_export_until_empty`
  - `cooldown_ticking_and_terminal_grouping_and_encode_decode`
  - `multi_batch_craft_resets_pending_and_reaches_target`
  - `chained_missing_and_cpu_states_do_not_loop_and_drops_exclude_pending`
- **FakeHost / mod tests (`mod/src/lib.rs`, 6/6):**
  - `registers_cleanly_and_declares_component`
  - `command_workflow_configures_ticks_and_lists_requester` (covers full 4-batch cycle `0 -> 16 -> 32 -> 48 -> 64 -> idle`, `toggle`, `stock`, `help`, `rename`, `list`)
  - `command_ignores_foreign_root_and_rejects_bad_slot`
  - `optional_data_pack_files_gated_on_ae2_and_use_26_4_1_schema`
  - `network_encode_decode_round_trip`
  - `persistence_round_trip_in_temp_dir`
- **Packed `.hmod` audit:** 23 entries; zero `ae2`/`ae2wtlib` namespace files; zero ARR leaks; zero shadowing textures for `block/requester`, `block/requester_active`, or `item/wireless_requester_terminal`.
- **Asset policy:** `ARR_USE_JAR` strictly enforced (`[[jar]]` sha512 `59df36d4af62...` verified, `arr_leaks.count = 0`).
