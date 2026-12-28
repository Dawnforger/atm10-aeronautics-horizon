# Testing — BotanyTrees

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (9/9 passed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (4/4 passed) |
| 3 | `tools/build_content.py` content extraction & 26.4.1 conversion | Content | PASS (368 recipes, 368 loot tables, 47 namespaces, 10 custom soils, 2 render opts, 2 upstream typos fixed) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/botanytrees.hmod`, 333,973 bytes, portable native library) |
| 5 | Headless `horizon-client --headless --control` live spec | Live | pending wave-level `horizon-launcher native-build` ([headless_spec.json](tests/headless_spec.json) updated with 5 real `/botanytrees` command checks) |

## Test Coverage

### Pure-Rust rules tests (`tests/logic/src/lib.rs`, 9 tests)
- `mod_constants_and_id_validation` — validates `MOD_ID`, `MOD_NAME`, `id()`, and identifier rules.
- `catalog_matches_full_upstream_jar_invariants` — verifies all 368 recipes, 47 namespaces, unique IDs/blocks, `grow_time == 2400`, non-empty loot pools, 10 custom soil tags (`nether`×4, `sand`×4, `sculk`×1, `water`×1), and 2 `render_options` entries.
- `render_options_and_upstream_maple_typo_fixes_preserved` — verifies `eternal_starlight/cradlewood` (`X_180`), `eternal_starlight/jinglestem` (`[0.0, -0.3, 0.0]`, water soil), and normalized shears requirement on `biomesoplenty/orange_maple` and `biomesoplenty/yellow_maple` (upstream jar had `porangeicate` / `pyellowicate` typos).
- `flexible_lookup_and_active_filtering` — verifies lookup by recipe id, prefixed id, block id, canonicalized `minecraft:minecraft/oak` `<tree:id>` input, short name, namespace filter, and `active_recipes` / `catalog_stats`.
- `soil_compatibility_mapping` — verifies vanilla soil lists for all 5 BotanyPots soil tags (`dirt`, `nether`, `sand`, `sculk`, `water`).
- `growth_math_handles_multipliers_and_edges` — verifies `effective_grow_ticks`, `growth_progress`, `is_ready`, and `0.0` / `NaN` edge cases.
- `loot_roller_is_deterministic_and_respects_tools` — verifies SplitMix64 determinism, `minecraft/oak` log counts (1–4), shears-gated leaves (1–3), and `aether/golden_oak` silk-touch `alternatives` pool.
- `loot_roller_drop_rates_and_weighted_mangrove_pool` — verifies 10,000-trial convergence to 5% sapling/apple rates on `minecraft/oak` and both outcomes of `minecraft/mangrove` weighted roots pool.
- `tool_parsing_and_formatting_helpers` — verifies `ToolContext::parse` and all command formatting helpers.

### Horizon SDK `FakeHost` tests (`mod/src/lib.rs`, 4 tests)
- `registers_all_commands_on_fake_host` — verifies all 7 `/botanytrees` command usages register cleanly.
- `status_command_reports_exact_catalog_counts` — verifies `loot_tables_all_loaded` tracking and `/botanytrees status` output.
- `list_info_soils_and_roll_commands_work` — verifies `/botanytrees list`, `list minecraft`, `info`, `soils`, `roll ... shears`, error handling for invalid tools/unknown trees, and `None` for foreign commands.
- `run_mod_command_routes_feedback_failure_and_continue` — verifies `Hooks::run_mod_command` returns `Flow::Cancel` with `commands.feedback` / `commands.failure` for mod commands and `Flow::Continue` for foreign commands.

## Known Gaps
- Live in-pot growing requires the `botanypots` Horizon port to register `botanypots:block_derived_crop` and load `data/botanytrees/recipe/**` + `data/botanytrees/loot_table/tree_drops/**`.
- 360/368 recipes belong to external ATM10A mods not yet ported; they remain inactive until their sapling blocks exist (`host.block_state_id`).
- `FakeHost` runs in `ModPhase::Packages`, where Horizon refuses `block_state_id` without a public phase helper, so unit tests pass an explicit `block_exists` predicate via `Botanytrees::handle_command_with`; live `run_mod_command` calls `host.block_state_id(block).is_some()`.
- Live headless execution awaits the orchestrator's wave-level `horizon-launcher native-build`.
