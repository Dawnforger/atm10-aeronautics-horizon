# Testing — FTB Essentials (`ftbessentials`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS — 12/12 passed (0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS — 6/6 passed (0 warnings) |
| 3 | Content build (`tools/build_content.py`, `ARR_USE_JAR`) | Policy | PASS — no upstream assets/lang copied |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS — `dist/ftbessentials.hmod` (39,974 bytes, SHA-256 `6610200a99094faebf35a8a4f5f5b9cf49fcb63cf33e58149d7cde3c5bb04b7f`, portable) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending wave-level `horizon-launcher native-build` (`tests/headless_spec.json` updated with 10 mod-specific command assertions) |

## Test Coverage Summary

- **Pure rules (`tests/logic/src/lib.rs`)**:
  - `mod_id_validation`, `teleport_pos_math_and_format`, `wildcard_dimension_filter`
  - `duration_parsing_and_formatting`, `cooldown_calculations`, `homes_and_history_rules`
  - `mute_expiry_and_indefinite`, `warmup_queue_complete_and_move_cancel`, `tpa_lifecycle_and_expiration`
  - `kit_claim_rules`, `speed_nick_near_rtp_and_leaderboard_helpers`, `world_data_encode_decode_roundtrip`
- **Horizon SDK (`mod/src/lib.rs`)**:
  - `registers_all_commands_on_fake_host`, `command_names_have_valid_horizon_argument_kinds`
  - `command_usages_have_unique_argument_prefixes`, `status_command_and_mute_state_roundtrip`
  - `mute_blocks_server_chat_and_expires`, `kit_admin_commands_manage_lifecycle`
- **Headless spec (`tests/headless_spec.json`)**:
  - Exercises `/ftbessentials`, `/sethome`, `/listhomes`, `/delhome`, `/setwarp`, `/listwarps`, `/delwarp`, `/heal`, `/god` (enable & disable).
