# Testing — BotanyTrees

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules & generated-data tests (`tests/logic`) | Unit | PASS (11/11 passed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (6/6 passed) |
| 3 | `tools/build_content.py` content extraction & 26.4.1 conversion | Content | PASS (368 recipes, 368 loot tables, 47 namespaces, 10 custom soils, 2 render opts, 3 upstream typos fixed, LGPL-2.1 LICENSE/NOTICE bundled) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/botanytrees.hmod`, 350,443 bytes, SHA-256 `4e1b11b9e7ef923f8bc5d446afe7b8ad843acb5d4b63145cdeb74e231cba241f`, portable native library) |
| 5 | `scaffold/texture_audit.py botanytrees` | Texture/Policy | PASS (`tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`, `visual: n/a`, 0 declared blocks) |
| 6 | Headless `horizon-client --headless --control` live spec | Live | Pending `@verifier` re-run via `wave_verify.py` (expanded [headless_spec.json](tests/headless_spec.json) to 31 steps incl. `/loot give` for vanilla oak & spruce; prior run on `native-0342a42` passed 10/10 steps in `headless_result.json`) |

## Fixes Applied in Deep Audit
1. **26.4.1 `minecraft:set_count` cleanup (`tools/build_content.py`)**: stripped redundant `"add": false` inside `set_count` modifiers to match canonical MC 26.4.1 loot tables (0 vanilla 26.4.1 tables include `"add": false`).
2. **Third upstream typo fixed (`tools/build_content.py`)**: normalized `woolytrees/jeb.json` `random_sequence` from `"botanytrees:woolytrees/wooly"` to `"botanytrees:woolytrees/jeb"` (its `bookshelf:load_conditions` also referenced `woolytrees:wooly_sapling` instead of `woolytrees:jeb_sapling`, which is already stripped and derived from the recipe's `block`).
3. **26.4.1 sand soil tag parity (`mod/src/rules.rs`)**: added `minecraft:suspicious_sand` to `vanilla_soils_for_tag("botanypots:soil/sand")` to match MC 26.4.1 `data/minecraft/tags/item/sand.json`, and added `is_soil_compatible(recipe, soil_item)`.
4. **Command argument robustness (`mod/src/lib.rs`)**: updated `string_arg` to accept both `CommandArgumentValue::String` and `CommandArgumentValue::Id` for `<tree:id>` commands.
5. **LGPL-2.1 license/NOTICE inside `.hmod` (`tools/build_content.py`)**: bundled `LICENSE` + `NOTICE` at top level and under `data/botanytrees/license/{license.txt,notice.txt}` inside `dist/botanytrees.hmod` (verified in archive listing).

## Test Coverage

### Pure-Rust rules & data tests (`tests/logic/src/lib.rs`, 11 tests)
- `mod_constants_and_id_validation` — validates `MOD_ID`, `MOD_NAME`, `id()`, and identifier rules.
- `catalog_matches_full_upstream_jar_invariants` — verifies all 368 recipes, 47 namespaces, unique IDs/blocks, `grow_time == 2400`, non-empty loot pools, 10 custom soil tags (`nether`×4, `sand`×4, `sculk`×1, `water`×1), and 2 `render_options` entries.
- `render_options_and_upstream_maple_typo_fixes_preserved` — verifies `eternal_starlight/cradlewood` (`X_180`), `eternal_starlight/jinglestem` (`[0.0, -0.3, 0.0]`, water soil), and normalized shears requirement on `biomesoplenty/orange_maple` and `biomesoplenty/yellow_maple`.
- `flexible_lookup_and_active_filtering` — verifies lookup by recipe id, prefixed id, block id, canonicalized `minecraft:minecraft/oak` `<tree:id>` input, short name, namespace filter, and `active_recipes` / `catalog_stats`.
- `soil_compatibility_mapping` — verifies all 5 BotanyPots soil tags (incl. `minecraft:suspicious_sand`) and positive/negative `is_soil_compatible` checks across `dirt`, `nether`, `sand`, `sculk`, and `water`.
- `generated_data_files_match_26_4_1_schema_and_catalog` — reads all 368 generated recipes and 368 generated loot tables on disk, checks bundled `license/license.txt` & `license/notice.txt`, zero leftover load conditions / `porangeicate` / `pyellowicate` / `conditions` / `functions` / `"add": false` / `"bonus_rolls": 0`, valid `table_id` cross-refs, exact `random_sequence` (incl. fixed `woolytrees/jeb` and upstream `malum/azurre_runewood` filename), and verifies all 8 vanilla loot tables reference only `minecraft:` items.
- `all_eight_vanilla_trees_have_complete_drop_profiles` — verifies every vanilla tree drops logs without shears and shears-gated leaves only with shears on `botanypots:soil/dirt`.
- `growth_math_handles_multipliers_and_edges` — verifies `effective_grow_ticks`, `growth_progress`, `is_ready`, and `0.0` / `NaN` edge cases.
- `loot_roller_is_deterministic_and_respects_tools` — verifies SplitMix64 determinism, `minecraft/oak` log counts (1–4), shears-gated leaves (1–3), and `aether/golden_oak` silk-touch `alternatives` pool.
- `loot_roller_drop_rates_and_weighted_mangrove_pool` — verifies 10,000-trial convergence to 5% sapling/apple rates on `minecraft/oak` and both outcomes of `minecraft/mangrove` weighted roots pool.
- `tool_parsing_and_formatting_helpers` — verifies `ToolContext::parse` and all command formatting helpers.

### Horizon SDK `FakeHost` tests (`mod/src/lib.rs`, 6 tests)
- `registers_all_commands_on_fake_host` — verifies all 7 `botanytrees` command usages register cleanly with zero leading `/`.
- `id_argument_variant_is_accepted_for_tree_commands` — verifies `CommandArgumentValue::Id` works on `info`, `soils`, and `roll`.
- `inactive_render_options_all_soil_tags_and_tool_variants` — verifies `[inactive (block missing)]`, `rotation=X_180`, `offset=[0, -0.3, 0]`, `sand` (`suspicious_sand`), `sculk`, `water`, `aether/golden_oak` (`silk_touch`, `hand`, `both`), and empty namespace listing.
- `status_command_reports_exact_catalog_counts` — verifies `loot_tables_all_loaded` tracking and `botanytrees status` output.
- `list_info_soils_and_roll_commands_work` — verifies `list`, `list minecraft`, `info`, `soils`, `roll ... shears`, error handling for invalid tools/unknown trees, and `None` for foreign commands.
- `run_mod_command_routes_feedback_failure_and_continue` — verifies `Hooks::run_mod_command` returns `Flow::Cancel` with `commands.feedback` / `commands.failure` for mod commands and `Flow::Continue` for foreign commands.

### Live Headless Spec (`tests/headless_spec.json`, 31 steps)
- `botanytrees status` (`368 recipes across 47 namespaces (8 active, 10 custom soils, 2 render opts)`)
- `botanytrees list` (`BotanyTrees namespaces (47):`) and `list minecraft` (`BotanyTrees [minecraft] (8):`)
- `botanytrees info` on active `minecraft:oak_sapling` and render-option trees `eternal_starlight/cradlewood` (`rotation=X_180`) + `eternal_starlight/jinglestem` (`offset=[0, -0.3, 0]`)
- `botanytrees soils` across `nether`, `sand` (`minecraft:suspicious_sand`), `sculk`, and `water`
- `botanytrees roll` on `minecraft:oak_sapling shears` and `aether/golden_oak` (`silk_touch` vs `hand`)
- `clear @s` + `loot give @s loot botanytrees:tree_drops/minecraft/oak` (`assert_inventory minecraft:oak_log >= 1`) + `loot give @s loot botanytrees:tree_drops/minecraft/spruce` (`assert_inventory minecraft:spruce_log >= 1`)

## Known Gaps
- Live in-pot growing is blocked on the `botanypots` Horizon port (`v0.2.43` uses a hardcoded vanilla crop list and does not yet expose dynamic `botanypots:block_derived_crop` loading or crop rendering).
- 360/368 loot tables reference items from external ATM10A mods not yet ported; Horizon's data validator logs and skips them until those mods are ported.
- Upstream `bookshelf:load_conditions` are stripped from JSON because Horizon does not evaluate them; gating is done in Rust via `host.block_state_id`.
- `malum/azurre_runewood.json` retains the upstream recipe filename typo (its block and loot table are `azure_runewood`).
