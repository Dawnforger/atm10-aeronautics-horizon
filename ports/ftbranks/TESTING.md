# Testing — FTB Ranks (`ftbranks`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (20/20 passed, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (11/11 passed, 0 warnings) |
| 3 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/ftbranks.hmod`, 40,067 bytes, 7 entries, SHA-256 `595f2ea1d5ef044ee0fd1e4f7ffe1bf80d1b8e45b4f392f25f030d6b07dcbf94`, portable) |
| 4 | Texture/ARR audit (`scaffold/texture_audit.py ftbranks`) | Audit | PASS (`tex=100% ok=True blk=0/0 itm=0/0 arr=0`) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending `@verifier` run (`tests/headless_spec.json` expanded to 32 steps covering all 14 subcommands) |

## Deep Audit Fixes vs `ftb-ranks-neoforge-2101.1.4.jar` (`javap`-verified)
1. **Reserved rank field rejection (`RankImpl.setPermission` / `SPECIAL_FIELDS`):** `set_rank_permission` now rejects `"condition"` (`"use '/ftbranks condition' to set conditions"`), `"name"`, `"power"`, and empty-after-strip nodes instead of corrupting `ranks.json` on roundtrip.
2. **Legacy `.*` wildcard suffix migration (`RankImpl.fromSNBT` / `PlayerRankData.fromSNBT`):** `strip_wildcard_suffix` strips trailing `.*` on load (preserving `ranks_dirty` / `players_dirty` for migration) and canonicalizes `.*` in `set_rank_permission`, `remove_rank_permission`, `set_player_permission`, and `remove_player_permission`.
3. **Formatting parser parity (`TextComponentParser.parse`):** added backslash escapes (`\&`, `\§`, `\{`, `\}`, `\\`) and preserved active text decorations (bold/italic/etc.) across `&#RRGGBB` hex colors (matching `Style.withColor`).
4. **Command node wildcard normalization (`FTBRanksCommandManager`):** replaced `*` with `all` in `check_command_line`, `is_root_command_allowed`, and `generate_readme`.
5. **Transactional `/ftbranks reload` (`game::reload_store`):** parses `ranks.json` and `players.json` into a candidate `RankStore` before swapping so invalid JSON/UTF-8 fails cleanly without clobbering live ranks with defaults. Also logs invalid UTF-8 on startup `load_store`.
6. **Edge-case polish:** `is_rank_active` normalizes `rank_id`; `snapshot_online_player` keeps `.max(playtime_ticks)` so stale cached `0` never hides live playtime; `player_command` denial strips leading `/` (prevents `//cmd`); `/ftbranks add`/`remove` replies print the normalized rank ID.

## Test Coverage

### `tests/logic` (20 tests)
- `rank_name_normalization_matches_ftb_ranks`
- `permission_value_parsing_matches_java`
- `default_ranks_match_ftb_ranks_defaults`
- `permission_resolution_power_override_and_dot_fallback`
- `all_15_conditions_evaluate_accurately`
- `rank_applies_cycle_terminates_safely`
- `condition_json_and_xor_arity_validation`
- `formatted_name_and_chat_style_parsing`
- `command_line_gating_stops_at_arguments`
- `ranks_and_players_json_roundtrip`
- `readme_lists_sorted_command_nodes`
- `uuid_format_and_parse_roundtrip`
- `reserved_rank_fields_rejected_on_set_permission`
- `wildcard_star_suffix_stripped_on_load_and_marks_dirty`
- `formatted_name_backslash_escapes_and_hex_preserves_style`
- `command_star_replaced_with_all_and_is_rank_active_normalizes`
- `playtime_and_stat_defaults_and_all_operators`
- `create_duplicate_and_delete_cleans_player_ranks`
- `load_invalid_json_returns_err_without_clobbering_store`
- `chat_style_supports_hex_color_and_all_decorations`

### `mod/` SDK Tests (11 tests)
- `registers_handler_and_commands_on_fake_host`
- `name_format_and_tab_list_hooks_apply_cached_spans`
- `permission_provider_filter_and_stat_award_tracking`
- `game_helpers_convert_permissions_defaults_and_styles`
- `end_to_end_rank_store_lifecycle_and_conditions`
- `registers_cleanly_with_mods_harness`
- `run_mod_command_ignores_other_namespaces`
- `spans_to_text_preserves_hex_color_with_bold_and_escapes`
- `perm_to_horizon_supports_text_and_rejects_mismatched_types`
- `name_cache_clears_when_format_node_is_removed`
- `reserved_fields_and_wildcard_migration_work_through_store`

## Known Gaps
- `ranks.json`/`players.json` (canonical JSON via `world_data_files()`) replace FTB Library SNBT files.
- No cross-mod Architectury `RankEvent` bus or `RegisterConditionsEvent`.
- Single `<player:word>` target resolution instead of multi-target `GameProfileArgument` selectors.
- `spawn` condition reads `spawn-protection` from `instance_dir()/server.properties` (defaults to 16).
- Unknown `&<char>` formatting codes are preserved literally rather than throwing `BrokenFormatting`; `{name}` substitutes plain text.
- `horizon-mod-api` 0342a42 `FakeHost` starts in `ModPhase::Packages`, so `WorldOnly` host calls require live headless verification.
