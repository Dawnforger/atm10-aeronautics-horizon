# Testing — Rechiseled: Create

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **16/16 passed** (0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **6/6 passed** (0 warnings) |
| 3 | Clean-room content generation (`tools/build_content.py`) | Content | **OK** — 242 blocks (146 windows, 39 full, 28 slabs, 28 stairs, 1 mechanical chisel), 25 chiseling families, 242 loot tables, 242 item defs, 0 upstream media/model/lang copies |
| 4 | `cargo-horizon-mod build` + `check` | Package | **OK** — `dist/rechiseledcreate.hmod` (315,666 bytes, SHA-256 `22d10d59...`, portable, `[[jar]]` verified) |
| 5 | ARR & namespace audit of `.hmod` | Policy | **OK** — 0 `.png`/`.ogg`/`.wav`, 0 upstream `models/`/`blockstates/`/`textures/`/`sounds/`, 0 foreign `data/<ns>/` namespaces |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending wave-level `native-build` (spec ready in `tests/headless_spec.json`) |

## Pure-Rust Unit Tests (`tests/logic`)
- `mod_id_and_catalog_counts_match_upstream_jar`
- `every_catalog_block_id_is_valid_and_unique`
- `worth_conversion_is_exact_in_half_units`
- `unfiltered_recipe_lookup_preserves_shape_and_connecting_flag`
- `filtered_recipe_lookup_allows_cross_shape_and_worth_conversion`
- `mechanical_chisel_speed_step_and_duration_match_bytecode`
- `movement_vector_placement_and_capability_rules`
- `pick_recipe_index_skips_input_item`
- `state_machine_runs_full_start_process_apply_eject_cycle`
- `state_machine_respects_facing_zero_speed_and_take_all`
- `state_machine_waits_on_unknown_item`
- `window_blocks_use_wood_sound_and_exist_in_families`
- `analog_output_signal_bounds`
- `block_shape_all_covers_three_shapes`
- `direction_helpers_and_slot_constants`
- `family_lookup_preview_and_summary`

## Horizon SDK Tests (`mod/`)
- `registers_cleanly_on_fake_host`
- `container_matches_capability_rules`
- `command_definitions_use_valid_typed_args`
- `pending_ops_and_analog_signals_roundtrip`
- `info_variants_and_chisel_commands_work`
- `set_speed_and_filter_commands_queue_ops`
