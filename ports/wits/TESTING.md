# Testing — Wits

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (13 passed, 0 failed) |
| 2 | Horizon SDK `FakeHost` / `TestHost` tests (`mod/`) | Integration | PASS (16 passed, 0 failed) |
| 3 | Content build (`tools/build_content.py`) | Content | PASS (`assets=1` `wits_logo.png`, `data=0`, `LICENSE_wits.txt` extracted) |
| 4 | Texture audit (`scaffold/texture_audit.py wits`) | Assets | PASS (`tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/wits.hmod`, 19,581 B, SHA-256 `7bc595431d8ab0f681ba51e1b14a6245cede3aa902e4e2deaaf547f5dc7a9e4d`, portable, `native-1/0342a42`) |
| 6 | Headless `horizon-client --headless --control` | Live | pending re-verify by `@verifier` (previous 4-step run passed; expanded `tests/headless_spec.json` adds direct `raw` checks for `witsop ~ ~ ~` and `execute in minecraft:overworld run wits`) |

## Upstream Bytecode Audit (3 classes, 0 data, 1 asset)
- Verified `wits-neoforge-1.3.1.jar` SHA-512 `8bf6da87a6fc62d74b77c78a2e261d078109fb9faf1da55efd89ab0e559d5b8d6fe12670e2622ba73e510c7d90f711005f5d48f88a8af21b211fd0e314117ba1`.
- Disassembled all 3 classes via `javap`:
  - `com.telepathicgrunt.wits.WITS` (`MODID = "wits"`, empty `init()`)
  - `com.telepathicgrunt.wits.neoforge.WITSForge` (registers `WITSCommand.createCommand` on `RegisterCommandsEvent`)
  - `com.telepathicgrunt.wits.commands.WITSCommand` (`/wits` level 0, `/witsop <dimension> <location>` level 2, `startsForStructure` filtered by `getBoundingBox().isInside(pos)`, exact vanilla messages, `chat.coordinates` header, `§r\n - §6` + `ComponentUtils.copyOnClickText(id)`, broadcast `!source.isPlayer()`)
- **Fixes applied during audit:**
  1. **Executor vs origin parity (`execute as`):** `mod/src/game.rs` now uses `command.player()` (the executor after `execute as`, matching vanilla `CommandSourceStack.isPlayer()` / `getPlayer()`) instead of `CommandSource::Player` for both the broadcast flag and `/wits` position lookup (defaulting non-player executors to `[0, 0, 0]`).
  2. **Defense-in-depth permission check:** `mod/src/game.rs` + `mod/src/rules.rs` (`has_witsop_permission`) enforce `source.permission().level() >= 2` inside `/witsop` in addition to `Command::op(..., 2)`.

## Verified Behaviors
- **Logic tests (`tests/logic/src/lib.rs`, 13/13):**
  - `smoke_mod_id_valid`
  - `classify_command_matches_exact_roots`
  - `block_pos_from_vec3_floors_negatives_and_rejects_non_finite`
  - `block_pos_from_vec3_handles_i32_bounds_and_neg_zero`
  - `chunk_pos_from_block_pos_handles_negative_blocks`
  - `chunk_pos_from_block_pos_handles_i32_extremes`
  - `filter_structures_keeps_only_in_box_in_order`
  - `filter_structures_preserves_duplicates_and_order`
  - `build_report_and_plain_formatting_match_vanilla_strings`
  - `broadcast_matches_vanilla_non_player_rule`
  - `has_witsop_permission_enforces_level_two`
  - `resolve_wits_pos_matches_vanilla_executor_rule`
  - `vanilla_constants_and_unavailable_messages_exact`
- **SDK integration tests (`mod/src/lib.rs`, 16/16):**
  - `registers_both_commands_with_expected_permissions` (`wits` level 0, `witsop <dimension:dimension> <location:vec3>` level 2)
  - `ignores_unrelated_commands` (`Flow::Continue`)
  - `wits_player_reports_no_structures_without_broadcast`
  - `wits_player_lists_gold_copyable_structures_in_box_only` (verifies full rich `Text` tree: unstyled header & separators, BOTH gold entries with `CopyToClipboard`, `insertion`, and `chat.copy.click` hover tooltip with vanilla fallback)
  - `wits_console_queries_origin_and_broadcasts`
  - `wits_command_block_queries_origin_and_broadcasts`
  - `wits_execute_as_non_player_queries_origin_and_broadcasts`
  - `wits_console_execute_as_player_uses_player_pos_without_broadcast`
  - `wits_execute_in_other_dimension_queries_execution_dimension`
  - `wits_only_in_piece_reports_no_structures`
  - `wits_unloaded_chunk_fails_honestly`
  - `wits_unloaded_dimension_fails_honestly`
  - `witsop_queries_target_dimension_and_floored_coords` (verifies cross-dimension lookup, negative coordinate flooring, `chat.coordinates` `Translatable` with fallback, and gold `CopyToClipboard` entry)
  - `witsop_console_empty_broadcasts_exact_message`
  - `witsop_denies_insufficient_permission_level`
  - `witsop_rejects_bad_args_and_reports_unloaded_chunk`
- **Live headless spec (`tests/headless_spec.json`):**
  - Runs `wits` and asserts `"There's no structures at your location."`
  - Direct `raw` check for `witsop minecraft:overworld 0 64 0` containing `"There's no structures at the location."`
  - Direct `raw` check for `witsop minecraft:overworld ~ ~ ~` containing `"There's no structures at the location."`
  - Direct `raw` check for `execute in minecraft:overworld run wits` containing `"There's no structures at your location."`
  - Checks forbidden log patterns (`failed to load mod.*wits`, `panicked at.*wits`).

## Horizon 0342a42 Notes / Gaps
- `LevelRef::structures_at` intentionally reads only resident chunks and cached generator starts without loading chunks or building starts. When a chunk is unloaded or its structure references cannot be resolved, it returns `None`. Rather than reporting a false empty result, Wits fails honestly via `mod_command_fail`.
- Jar-root `wits_logo_wide.png` (referenced only by `neoforge.mods.toml` `logoFile`) is not extracted under `mod/assets/wits/`.
- `features = ["testing"]` is present only in `[dev-dependencies]` of `mod/Cargo.toml`.
- `LICENSE_wits.txt`, `UPSTREAM-LICENSE_wits.txt`, and `NOTICE` preserve TelepathicGrunt's MIT license verbatim (`PERMISSIVE_EXTRACT`).
