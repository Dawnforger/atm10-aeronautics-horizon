# Testing — Wits

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (7 passed, 0 failed) |
| 2 | Horizon SDK `FakeHost` / `TestHost` tests (`mod/`) | Integration | PASS (8 passed, 0 failed) |
| 3 | Content build (`tools/build_content.py`) | Content | PASS (`assets=1` `wits_logo.png`, `data=0`, `LICENSE_wits.txt` extracted) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/wits.hmod`, 17,580 B, portable, native-1/0342a42) |
| 5 | Headless `horizon-client --headless --control` | Live | pending (spec updated in `tests/headless_spec.json`; awaits wave-level `native-build`) |

## Verified Behaviors
- **Logic tests (`tests/logic/src/lib.rs`):**
  - `smoke_mod_id_valid`
  - `classify_command_matches_exact_roots`
  - `block_pos_from_vec3_floors_negatives_and_rejects_non_finite`
  - `chunk_pos_from_block_pos_handles_negative_blocks`
  - `filter_structures_keeps_only_in_box_in_order`
  - `build_report_and_plain_formatting_match_vanilla_strings`
  - `broadcast_matches_vanilla_non_player_rule`
- **SDK integration tests (`mod/src/lib.rs`):**
  - `registers_both_commands_with_expected_permissions` (`wits` level 0, `witsop <dimension:dimension> <location:vec3>` level 2)
  - `ignores_unrelated_commands` (`Flow::Continue`)
  - `wits_player_reports_no_structures_without_broadcast`
  - `wits_player_lists_gold_copyable_structures_in_box_only` (verifies `in_box` filtering, `gold` color, `CopyToClipboard` click event, `chat.copy.click` hover tooltip, and shift-click `insertion`)
  - `wits_console_queries_origin_and_broadcasts`
  - `wits_unloaded_chunk_fails_honestly` (`mod_command_fail`)
  - `witsop_queries_target_dimension_and_floored_coords` (verifies cross-dimension lookup, negative coordinate flooring, and `chat.coordinates` header)
  - `witsop_console_empty_broadcasts_exact_message`
- **Live headless spec (`tests/headless_spec.json`):**
  - Runs `wits` and asserts `"There's no structures at your location."`
  - Runs `witsop minecraft:overworld 0 64 0` and asserts `"There's no structures at the location."`
  - Checks forbidden log patterns (`failed to load mod.*wits`, `panicked at.*wits`).

## Horizon 0342a42 Notes / Gaps
- `LevelRef::structures_at` intentionally reads only resident chunks and cached generator starts without loading chunks or building starts. When a chunk is unloaded or its structure references cannot be resolved, it returns `None`. Rather than reporting a false empty result, Wits fails honestly via `mod_command_fail`.
- `features = ["testing"]` is present only in `[dev-dependencies]` of `mod/Cargo.toml`.
