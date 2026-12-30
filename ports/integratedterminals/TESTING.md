# Testing — IntegratedTerminals

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (15 passed, 0 failed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (8 passed, 0 failed) |
| 3 | `tools/build_content.py` content normalization | Content | PASS (data: 4 copied, 13 skipped missing deps, 2 skipped foreign ns; assets: 32 extracted & normalized incl. `assets/minecraft/atlases/blocks.json`, `terminal.json` particle sprite, all 4 locales' `block.integratedterminals.part_terminal_*` keys, fixed `root.json` advancement, bundled `mod/NOTICE`; 4 blocks, 1 standalone item, 1 creative tab, 4 loot tables, 2 `c` tags) |
| 4 | `scaffold/texture_audit.py integratedterminals` | Static | PASS (`tex=100% ok=True blk=4/4 itm=5/5 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`, up from `97%`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (`libintegratedterminals.so` built, portable native-1, 96,719 bytes, 62 entries, SHA-256 `f3c6eb4091747600caa8dcbd554fe2873bf29823c589c6140eb92be277e95442`) |
| 6 | Headless `horizon-client --headless --control` + visual check | Live | Pending `@verifier` (`tests/headless_spec.json` updated to `y=100` open-air placement, `loot give @p mine` + `clear` drop assertions for all 4 blocks, sort/filter/fluid/job/extract/ender command checks, and strict `forbidden_log_patterns`) |

## Verified Unit Tests (`tests/logic` — 15 passed)
1. `mod_id_and_constants_match_upstream_config`
2. `namespace_and_display_name_helpers`
3. `wildcard_matching`
4. `query_parser_supports_mod_tag_tooltip_and_or_not`
5. `sorters_and_crafting_filters`
6. `auto_refill_and_gui_scale_cycles`
7. `balance_and_clear_crafting_grid`
8. `crafting_job_statuses_match_bytecode_colors_and_priorities`
9. `crafting_plan_cycle_detection_and_flattening`
10. `network_state_accounting_and_job_lifecycle`
11. `registry_allocates_sequential_ids_and_ticks_all`
12. `crafting_job_dependency_state_machine_and_pct` — verifies `Unstarted -> Queueing -> PendingDependencies -> Crafting -> Finished` and `completion_pct()`.
13. `flatten_plan_rejects_cycles_and_oversized_trees` — verifies `recursive_recipe` and `plan_too_large` errors against `TERMINAL_STORAGE_MAX_TREE_PLAN_SIZE`.
14. `extract_preserves_craftable_and_cancel_job` — verifies zero-quantity removal vs craftable retention and job cancellation.
15. `parse_cycles_and_query_edge_cases` — verifies `SortMode`/`SortOrder`/`CraftingFilter` parsers/cycles and negated/bare/wildcard queries.

## Verified `FakeHost` Integration Tests (`mod/` — 8 passed)
1. `registers_commands_on_fake_host` — verifies all 16 commands register via `RegisterCommandsEvent`.
2. `command_network_lifecycle_and_query` — verifies network creation, deposit, summary formatting, and `@mod` query filtering.
3. `job_queue_and_server_tick_completion` — verifies crafting job tick progression into network inventory plus terminal energy rate accounting.
4. `ender_upgrade_component_round_trip` — verifies `integratedterminals:group_id` and `integratedterminals:ender_upgraded` data component round-trips on `ItemStack`.
5. `command_uses_valid_horizon_argument_types` — verifies all command usages avoid bare args and `:int`.
6. `command_accepts_both_id_and_string_for_item_and_fluid_args` — verifies `arg_id_or_string` accepts both `CommandArgumentValue::Id` and `String` across `deposit`, `extract`, `network fluid deposit`, `network fluids`, and `job start`.
7. `remove_terminal_decrements_network_counts_including_ender` — verifies `on_destroyed_by_player` cleanup helper decrements `storage_terminals`, `crafting_terminals`, and `ender_upgraded_terminals` back to 0 FE/t.
8. `ender_upgrade_recipe_matches_and_preserves_group_id` — verifies `EnderUpgradeKind` `matches` + `assemble` preserves `group_id`, sets `ender_upgraded`, and rejects already-upgraded stacks or extra items.

## Deep Audit Fixes Applied
1. Extracted `assets/minecraft/atlases/blocks.json` verbatim from upstream jar so `part/terminal_back`, `part/terminal_storage`, and `part/terminal_crafting_job` (plus block/item sprites) are stitched into the block atlas.
2. Added `block.integratedterminals.part_terminal_storage` and `block.integratedterminals.part_terminal_crafting_job` to all 4 locales (`en_us`, `ko_kr`, `pt_br`, `ru_ru`) from upstream `parttype.*` keys (`texture_audit.py`: `97% -> 100% ok=True`, `missing_block_keys: 2 -> 0`).
3. Added `"particle": "#front"` to `assets/integratedterminals/models/block/terminal.json`.
4. Fixed `data/integratedterminals/advancement/root.json`: removed dangling `integrateddynamics:basic_network_components/value_displaying` parent and dangling recipe rewards, and added MC 26.4.1 `"background": "minecraft:gui/advancements/backgrounds/stone"`.
5. Bundled `NOTICE` inside `mod/NOTICE` so it is packaged inside `dist/integratedterminals.hmod`.
6. Fixed `<item:id>` / `<fluid:id>` command parsing to accept both `CommandArgumentValue::Id` and `String`.
7. Added `CraftingJobTerminalPart::use_item_on`, `on_destroyed_by_player` cleanup on both terminal parts, auto-registration on `PortableTerminalPart::use_on` when clicking an unregistered `part_terminal_storage`, and `network fluids` / `network fluid deposit` commands.
8. Converted all 4 block loot tables from MC 1.21.1 (`conditions:[{condition:...}]`, `bonus_rolls`) to MC 26.4.1 schema (`condition:{"type":"minecraft:survives_explosion"}`, int `rolls: 1`).

## Known Gaps
See `STATUS.json["gaps"]` for the full honest list.
