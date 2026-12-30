# Testing — Rechiseled: Create

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **19/19 passed** (0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **8/8 passed** (0 warnings) |
| 3 | Clean-room content generation (`tools/build_content.py`) | Content | **OK** — 242 blocks (146 windows, 39 full, 28 slabs, 28 stairs, 1 mechanical chisel), 25 chiseling families, 242 loot tables, 242 MC 26.4.1 item defs, 512 clean-room UV-cropped block models, 242 clean-room blockstates, 180-entry `assets/minecraft/atlases/blocks.json`, `models/item/mechanical_chisel.json`, 0 upstream media/mcmeta/lang copies |
| 4 | `scaffold/texture_audit.py rechiseledcreate` | Textures | **100% `ok=True`** — `blk=242/242`, `itm=242/242`, `furn=0`, `fb=0`, `ldr=0(up:432)`, `mtex=0`, `arr=0` |
| 5 | `cargo-horizon-mod build` + `check` | Package | **OK** — `dist/rechiseledcreate.hmod` (763,258 bytes, SHA-256 `0197181c9a03c052ba717d9c55a3caeb2ca284a09139d7e08534bfcf80f00c01`, portable, `[[jar]]` verified with `take = ["assets/rechiseledcreate/textures"]`) |
| 6 | ARR & namespace audit of `.hmod` | Policy | **OK** — 0 `.png`/`.ogg`/`.wav`/`.mcmeta`, 0 `fusion:model` loaders, 0 `create:`/`rechiseled:` refs, 0 foreign `data/<ns>/` namespaces |
| 7 | Headless `horizon-client --headless --control` smoke | Live | pending verifier re-run (expanded spec in `tests/headless_spec.json` with `assert_block`, `loot give mine`, `calcite_cut_polished_connecting`, `rose_quartz_tiles_connecting`, and strict forbidden log patterns) |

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
- `horizontal_direction_from_yaw_and_placement_flipped_match_bytecode`
- `overflow_output_splits_cleanly_at_stack_limit`
- `negative_rpm_reverses_ejection_direction_and_all_decorative_blocks_are_in_families`

## Horizon SDK Tests (`mod/`)
- `registers_cleanly_on_fake_host`
- `container_matches_capability_rules`
- `command_definitions_use_valid_typed_args`
- `pending_ops_and_analog_signals_roundtrip`
- `info_variants_and_chisel_commands_work`
- `set_speed_and_filter_commands_queue_ops`
- `clear_filter_clamp_speed_and_edge_commands`
- `generated_block_models_have_zero_fusion_loaders`

## Key Fixes Since Prior Build
1. **Eliminated all 539 `fusion:model` custom loaders + 57 missing item models + 5 missing foreign parents (`create:*`, `rechiseled:*`)**: `build_content.py` now generates 512 clean-room `elements` block models referencing the passive `[[jar]]` textures (zero PNG copies), with automatic **tile-(0,0) UV cropping** for Fusion spritesheets (`16x16` -> `[0,0,16,16]`, `64x64` simple 4×4 -> `[0,0,4,4]`, `128x128` full 8×8 -> `[0,0,2,2]`), plus explicit top/bottom/inner/outer stair models and stair blockstates **without `uvlock`** so UVs stay anchored on tile `(0,0)` across all rotations.
2. **Clean-room `mechanical_chisel` block/item model & normalized blockstate**: Multi-element vertical and horizontal housing using vanilla `polished_andesite`, `stonecutter_side`, `stonecutter_top`, `stonecutter_bottom`, `iron_block` textures; normalized upstream `y: 450` -> `y: 90`.
3. **Accurate MC 26.4.1 `items/*.json` refs**: Slabs and stairs now reference `rechiseledcreate:block/<id>_bottom` instead of nonexistent `rechiseledcreate:block/<id>`.
4. **Bytecode-exact `MechanicalChiselBlock.getStateForPlacement`**: Uses `event.context.yaw` via `horizontal_direction_from_yaw` to compute both `axis_along_first` and `flipped` (previously derived from clicked `face` with `flipped` hardcoded `false`).
5. **Stack-limit overflow safety & filter-clear UX**: Outputs exceeding 64 items (e.g., 40 blocks -> 80 slabs) keep 64 in the output slot and drop the 16-item overflow as an item entity instead of risking stack-max rejection or item loss; sneak + empty-hand right-click on an empty chisel clears its filter.
