# Testing — IntegratedTerminals

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (11 passed, 0 failed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (5 passed, 0 failed) |
| 3 | `tools/build_content.py` content normalization | Content | PASS (data: 4 copied, 13 skipped missing deps, 2 skipped foreign ns; assets: 31 extracted & normalized; 4 blocks, 1 item, 1 creative tab, 4 loot tables, 2 `c` tags) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`libintegratedterminals.so` built, portable, 94,411 bytes, SHA-256 `1ead609a6c92f64754edb926836c55c9f908f234e10c7962e18775c5392182e5`) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending wave-level `horizon-launcher native-build` (spec ready in `tests/headless_spec.json`) |

## Verified Unit Tests (`tests/logic`)
1. `mod_id_and_constants_match_upstream_config` — verifies all IDs and exact `GeneralConfig` bytecode defaults.
2. `namespace_and_display_name_helpers` — verifies `namespace_of` and `display_name_of`.
3. `wildcard_matching` — verifies `*` and `?` wildcard substring matching.
4. `query_parser_supports_mod_tag_tooltip_and_or_not` — verifies `@mod`, `#tag`, `$tooltip`, AND, OR (`|`), and `-` negation.
5. `sorters_and_crafting_filters` — verifies ID/name/quantity sorting, asc/desc order, and crafting filter rank/match rules.
6. `auto_refill_and_gui_scale_cycles` — verifies `AutoRefillType` source order and `GuiScale` presets clamped to `20x32`.
7. `balance_and_clear_crafting_grid` — verifies equal item distribution across occupied slots and full grid clearing.
8. `crafting_job_statuses_match_bytecode_colors_and_priorities` — verifies exact RGBA, validity, and priority values from `TerminalCraftingJobStatus.class`.
9. `crafting_plan_cycle_detection_and_flattening` — verifies DAG flattening and recursive cycle detection.
10. `network_state_accounting_and_job_lifecycle` — verifies energy consumption (2 FE/t storage, 1 FE/t crafting), item/fluid accounting, and job completion.
11. `registry_allocates_sequential_ids_and_ticks_all` — verifies multi-network allocation and total energy rate aggregation.

## Verified `FakeHost` Integration Tests (`mod/`)
1. `registers_commands_on_fake_host` — verifies all 14 commands register via `RegisterCommandsEvent`.
2. `command_network_lifecycle_and_query` — verifies network creation, deposit, summary formatting, and `@mod` query filtering.
3. `job_queue_and_server_tick_completion` — verifies crafting job tick progression into network inventory plus terminal energy rate accounting.
4. `ender_upgrade_component_round_trip` — verifies `integratedterminals:group_id` and `integratedterminals:ender_upgraded` data component round-trips on `ItemStack`.
5. `command_uses_valid_horizon_argument_types` — verifies all command usages avoid bare args and `:int`.

## Known Gaps
See `STATUS.json["gaps"]` for the full honest list (missing `integrateddynamics` / `integratedcrafting` / `cyclopscore` dependencies, graphical container screens, disk persistence, Curios tag omission, and pending wave-level native build).
