# Testing — FTB Ranks (`ftbranks`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (12/12 passed, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (6/6 passed, 0 warnings) |
| 3 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/ftbranks.hmod`, 38,033 bytes, SHA-256 `41321f90...`, portable) |
| 4 | Headless `horizon-client --headless --control` smoke | Live | pending wave `native-build` (`tests/headless_spec.json` ready) |

## Test Coverage

### `tests/logic` (12 tests)
- `rank_name_normalization_matches_ftb_ranks`: lowercasing, `+` -> `_plus`, punctuation collapsing.
- `permission_value_parsing_matches_java`: quoted strings, case-insensitive booleans, ints, floats, bare strings.
- `default_ranks_match_ftb_ranks_defaults`: `member` (1, `always_active`), `vip` (50, `default`, `&bVIP {name}`), `admin` (1000, `op`, `&2{name}`).
- `permission_resolution_power_override_and_dot_fallback`: player override > active ranks (power desc) > parent dot prefix recursion.
- `all_15_conditions_evaluate_accurately`: `default`, `always_active`, `op`, `creative_mode`, `fake_player`, `spawn` (boundary radius check), `dimension`, `playtime` (`hours`), `stat` (`>=`), `rank_added`, `rank_applies`, `not`, `and`, `or`, `xor`.
- `rank_applies_cycle_terminates_safely`: mutual recursion guard.
- `condition_json_and_xor_arity_validation`: compound JSON parsing, XOR arity error, missing stat field error.
- `formatted_name_and_chat_style_parsing`: `&`/`§` codes, `&#RRGGBB` hex, `{name}`, reset `&r`, malformed-input errors, `chat_style_for`.
- `command_line_gating_stops_at_arguments`: `/cmd arg @s` strips arguments and leading slash.
- `ranks_and_players_json_roundtrip`: full deterministic JSON round-trip for both ranks and player records.
- `readme_lists_sorted_command_nodes`: deduplicated, sorted `command.<name>` list and built-in nodes.
- `uuid_format_and_parse_roundtrip`: hyphenated RFC-4122 UUID formatting & parsing.

### `mod/` SDK Tests (6 tests)
- `registers_handler_and_commands_on_fake_host`: registers `"ftbranks:ranks"` permission handler and all 14 op-level-2 `/ftbranks` usages.
- `name_format_and_tab_list_hooks_apply_cached_spans`: verifies `player_name_format` and `player_tab_list_name_format` apply cached styled spans via `LoopContext`.
- `permission_provider_filter_and_stat_award_tracking`: ignores queries for other providers; accumulates custom stats in `player_stat_award`.
- `game_helpers_convert_permissions_defaults_and_styles`: verifies `apply_chat_style`, `perm_to_horizon`, and `evaluate_default` (`Level`, `Nobody`).
- `end_to_end_rank_store_lifecycle_and_conditions`: rank create -> condition -> permission -> command check -> delete.
- `registers_cleanly_with_mods_harness`: `testing::with_mods` smoke check.

## Known Gaps
- `ranks.json`/`players.json` (canonical JSON via `world_data_files()`) replace FTB Library SNBT files.
- No cross-mod Architectury `RankEvent` bus or `RegisterConditionsEvent`.
- Single `<player:word>` target resolution instead of multi-target `GameProfileArgument` selectors.
- `spawn` condition reads `spawn-protection` from `instance_dir()/server.properties` (defaults to 16).
- `horizon-mod-api` 0342a42 `FakeHost` starts in `ModPhase::Packages` for external crates, so `WorldOnly` host calls await live headless verification after the wave-level `native-build`.
