# Testing: Structurize (`structurize`)

## Deep Audit Fixes (2026-12-29)
1. **Resolved `#c:` tags in all 6/6 upstream recipes (`tools/build_content.py`):** Mapped `#c:rods/wooden` → `minecraft:stick`, `#c:ingots/iron` → `minecraft:iron_ingot`, and `#c:nuggets/iron` → `minecraft:iron_nugget` with a build-time assertion forbidding `#c:` in active recipes (`caliper`, `fluid_substitution`, `light_substitution`, `sceptergold`, `sceptersteel`, `solid_substitution`).
2. **Added MC 26.4.1 self-drop loot tables (`tools/build_content.py`):** Generated `data/structurize/loot_table/blocks/{blocksubstitution,blocksolidsubstitution,blockfluidsubstitution,blocktagsubstitution}.json` (int `rolls: 1`, no `bonus_rolls`, pool-level singular `condition: {"type": "minecraft:survives_explosion"}`, no `functions`/`copy_name`).
3. **Added `assets/minecraft/atlases/blocks.json` (`tools/build_content.py`):** Listed all 9 active non-GUI textures referenced by block/item models via `minecraft:single`.
4. **Matched upstream block properties (`tools/build_content.py`):** Aligned all 4 blocks to `BlockSubstitution.defaultSubstitutionProperties()` (`hardness: 0.0`, `explosion_resistance: 3.0`, `sounds: "minecraft:oak_planks"`, `occludes: false`), switched `blocktagsubstitution` template to `minecraft:glass`.
5. **Fixed creative tab title & pruned stale assets (`tools/build_content.py`):** Set `creative_tab` title to `"Structurize"`, removed legacy `blockstates/{caliper,sceptergold,sceptersteel}.json` and `models/item/buildtoolplusplus.json`, and wiped Dec 28 stale `items/{blockbarreldeco_*,buildtoolplusplus}.json`.
6. **Bundled `NOTICE` inside `.hmod` (`tools/build_content.py`):** Copied `NOTICE` to `mod/NOTICE`; verified `NOTICE` is packed at root of `dist/structurize.hmod`.
7. **Fixed `OperationQueue` undo/redo & blueprint edge cases (`mod/src/rules.rs`, `mod/src/lib.rs`):**
   - Added `undone: bool` and `is_queued()` guard so consecutive `/structurize undo` walks backward across operations instead of re-undoing the same op, `/structurize redo` only targets undone ops, and `/structurize history` reports `pending` / `undone` / `done`.
   - Rejected negative palette indices explicitly in `BlueprintData::from_sbp`.
   - Added `DEFAULT_SCHEMATIC_BLOCK_LIMIT` volume guards to `/structurize replace` and `/structurize remove`.
   - Added `/structurize tag remove <anchor:block_pos> <target:block_pos> <tag:word>` (19 typed commands total).
   - Restored rotated `bp.tags` onto placed `structurize:blocktagsubstitution` block entities on `/structurize paste`.

## Automated Verification (`check.sh` & `texture_audit.py`)

Command:
```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/structurize/check.sh
python3 /home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold/texture_audit.py structurize
```

Results (2026-12-29):
1. **Logic tests (`tests/logic`):** **12 passed, 0 failed** (0 warnings)
   - `id_and_name_validation`
   - `rotation_mirror_tables_match_bytecode`
   - `caliper_0d_1d_2d_3d_exact_formatting`
   - `cube_solid_and_hollow_counts`
   - `all_eleven_shapes_generate_non_empty`
   - `placeholder_resolution_matches_structurize` (expanded: `cave_air`, `water`, `blocktagsubstitution`)
   - `blueprint_sbp_roundtrip_and_edits`
   - `scan_tool_selection_and_slots`
   - `tag_anchor_operations`
   - `operation_queue_batching_undo_redo` (expanded: in-progress guard, undo→redo→history state)
   - `undo_walks_multiple_ops_and_sbp_rejects_negative_index` (new)
   - `blueprint_store_evicts_oldest`
2. **FakeHost SDK tests (`mod`):** **6 passed, 0 failed** (0 warnings)
   - `registers_all_parts_and_commands_on_fake_host` (19 commands)
   - `paste_help_and_guards_on_fake_host` (new: `help`, rotated `big_well` paste + rotated `(-2,-2,0)` anchor tag storage, invalid rotation, invalid tag name, empty undo/redo)
   - `shape_command_enqueues_and_undo_reverses`
   - `bundled_big_well_sbp_loads_cleanly` (expanded: verifies anchor block is `structurize:blocktagsubstitution` and all `structurize:*` blocks are declared)
   - `tag_anchor_encode_decode_roundtrip`
   - `command_grammar_uses_typed_args_only` (expanded: forbids untyped, `:int>`, `:greedy>`)
3. **Content build (`tools/build_content.py`):**
   - `data={'copied': 13, 'skipped_cond': 0, 'skipped_recipe_type': 0, 'invalid_json': 0}`, `assets=335`, `recipes_converted=6`, `loot_tables=4`, `blueprints=1`
   - Zero `#c:` tags remaining in any recipe
4. **Package & check `.hmod` (`cargo-horizon-mod`):**
   - `structurize 0.1.0-alpha.1` (`native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/4b21053b491513f3991272cca1898e39889de06c`, `26.4.1`)
   - **476,320 bytes**, **369 entries**, SHA-256 `51c9f7fec050997974958c96c58f41ba47063f920cac65567923bde40a68a47c`
   - `NOTICE` bundled at archive root; `assets/minecraft/atlases/blocks.json` present; 4 loot tables & 6 recipes present; zero stale legacy item/blockstate JSONs
   - Nightly compatibility: **portable**
   - Synced to `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/structurize.hmod`
5. **Texture audit (`texture_audit.py structurize`):**
   - `tex=100% ok=True blk=4/4 itm=9/9 furn=0 fb=0 ldr=0(up:1) mtex=0 arr=0`

## Headless Live Spec (`tests/headless_spec.json`)
Status: **`pending`** (queued for serialized `@verifier` `wave_verify.py` + `visual_block_check.py` run).

Open-air `y=100` checks prepared:
- `/structurize help`, `/structurize list` (`big_well`), `/structurize caliper 0 100 0 3 100 4` (`4 by 5 blocks square`)
- `clear @p` + `give @p` & `assert_inventory` for all 5 standalone tools (`sceptergold`, `sceptersteel`, `shapetool`, `sceptertag`, `caliper`)
- `setblock` + `assert_block` for all **4** declared blocks (`blocksubstitution`, `blocksolidsubstitution`, `blockfluidsubstitution`, `blocktagsubstitution`) at `0..3 100 0`
- `loot give @p mine` + `assert_inventory` for all **4** declared blocks
- Tag anchor add / list / remove / list workflow on `3 100 0`
- `shape cube` -> `replace` -> `history` -> `undo` -> `redo` (verifying world block changes)
- `paste big_well 25 100 25 R90` -> assert `blocktagsubstitution` at `25 100 25` -> `tag list 25 100 25` asserts rotated `(-2,-2,0): [groundlevel]`
- Forbidden log patterns: load failure, panic, `Part is attached twice`, `recipes: invalid ingredient`, `invalid data file`, `using the missing texture for structurize:`, `missing block model structurize:`

## Known Gaps
- See `STATUS.json["gaps"]` for the full list.
