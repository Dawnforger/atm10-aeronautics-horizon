# Testing — ME Requester (`merequester`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS** (10 passed, 0 failed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **PASS** (5 passed, 0 failed, 0 warnings) |
| 3 | Clean-room content & procedural assets (`tools/build_content.py`) | Content (`ARR_USE_JAR`) | **PASS** (no upstream assets copied; no foreign namespaces) |
| 4 | `cargo-horizon-mod build` + `check` | Package | **PASS** (`dist/merequester.hmod`, 34,614 bytes, SHA-256 `ae51b507a6eb7219747e1ddea226ad2d40a9d2879884607c684cbc2cbe8f4abb`, portable) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | Pending wave-level `native-build` (`tests/headless_spec.json` updated with real mod assertions) |

## Verification Details

- **Command:** `bash ports/merequester/check.sh` → exit code `0`.
- **Logic tests (`tests/logic/src/lib.rs`):**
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
- **FakeHost / mod tests (`mod/src/lib.rs`):**
  - `registers_cleanly_and_declares_component`
  - `command_workflow_configures_ticks_and_lists_requester`
  - `command_ignores_foreign_root_and_rejects_bad_slot`
  - `network_encode_decode_round_trip`
  - `persistence_round_trip_in_temp_dir`
- **Packed `.hmod` audit:** Verified only `merequester` and `minecraft` tag entries exist; no `ae2`/`ae2wtlib` namespace files and no upstream ARR assets included.
- **Asset policy:** `ARR_USE_JAR` strictly enforced. `mod/assets/merequester/` contains only clean-room procedurally generated 16x16 textures, models, blockstates, 26.4.1 item definitions, and clean-room `en_us.json`.
