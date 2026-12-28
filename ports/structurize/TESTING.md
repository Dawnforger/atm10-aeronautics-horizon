# Testing: Structurize (`structurize`)

## Automated Verification (`check.sh`)

Command:
```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/structurize/check.sh
```

Results (2026-12-27):
1. **Logic tests (`tests/logic`):** **11 passed, 0 failed** (0 warnings)
   - `id_and_name_validation`
   - `rotation_mirror_tables_match_bytecode`
   - `caliper_0d_1d_2d_3d_exact_formatting`
   - `cube_solid_and_hollow_counts`
   - `all_eleven_shapes_generate_non_empty`
   - `placeholder_resolution_matches_structurize`
   - `blueprint_sbp_roundtrip_and_edits`
   - `scan_tool_selection_and_slots`
   - `tag_anchor_operations`
   - `operation_queue_batching_undo_redo`
   - `blueprint_store_evicts_oldest`
2. **FakeHost SDK tests (`mod`):** **5 passed, 0 failed** (0 warnings)
   - `registers_all_parts_and_commands_on_fake_host`
   - `shape_command_enqueues_and_undo_reverses`
   - `bundled_big_well_sbp_loads_cleanly` (9×13×9, 644 non-air blocks, `groundlevel` tag)
   - `tag_anchor_encode_decode_roundtrip`
   - `command_grammar_uses_typed_args_only`
3. **Content build (`tools/build_content.py`):**
   - `data={'copied': 13, 'skipped_cond': 0, 'skipped_recipe_type': 0, 'invalid_json': 0}`
   - `assets=335`, `recipes_converted=6`, `blueprints=1`
   - Normalized `tags/blocks/` → `tags/block/`, marked `domum_ornamentum:materially_retexturable` optional (`required: false`)
   - Converted all 6 shaped recipes to Horizon 26.4.1 flat string ingredients
   - Generated Horizon declarations for 4 blocks (`sounds: "minecraft:oak_planks"`), 5 standalone items, and creative tab (`itemGroup.structurize`)
   - Decoded bundled `big_well.blueprint` into `assets/structurize/schematics/big_well.sbp` and `data/structurize/schematics/big_well.sbp`
   - Stripped `"loader": "structurize:overlaid"` from `blocktagsubstitution.json` and pruned 9 unreferenced legacy 1.16 asset files
4. **Package & check `.hmod` (`cargo-horizon-mod`):**
   - `structurize 0.1.0-alpha.1` (`native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/4b21053b491513f3991272cca1898e39889de06c`, `26.4.1`)
   - **474,637 bytes**, SHA-256 `214eff76a19e6e6b947d1dd68d91d50c2f70b57310efc1cde8af129e2818dcaa`
   - Nightly compatibility: **portable**
   - Copied to `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/structurize.hmod`

## Headless Live Spec (`tests/headless_spec.json`)

Status: **`pending_wave_native_build`** (wave-level `horizon-launcher native-build` is run by the orchestrator after workers finish).

Checks prepared:
- `/structurize list` → confirms bundled `big_well` blueprint loaded
- `/structurize caliper 0 64 0 3 64 4` → asserts `4 by 5 blocks square`
- `/give @p structurize:sceptergold 1`
- `/setblock 0 70 0 structurize:blocktagsubstitution`
- `/structurize tag add 0 70 0 0 71 0 groundlevel` & `tag list`
- `/structurize shape cube 5 70 5 3 3 3 minecraft:stone` → wait 5 ticks → assert block at `[5, 70, 5]` is `minecraft:stone`
- `/structurize undo` → confirms undo queued
- Forbidden log patterns: load failure, panic, `Part is attached twice`

## Known Gaps
- See `STATUS.json["gaps"]` for full list (BlockUI XML windows, client preview renderer/shader, disk StructurePacks & network sync packets, 29 specialized placement handlers, `FakeHost` missing `dimension_key_id`/`dimension`).
- Note: upstream jar (`structurize-1.0.832-1.21.1.jar`) does not contain standalone `LICENSE`/`NOTICE` files at root or `META-INF/`; existing `NOTICE` file in port directory attributes GPL 3.0 / LDT Team.
