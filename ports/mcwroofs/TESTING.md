# Testing: Macaw's Roofs (`mcwroofs`)

- **Mode:** `native` (`ARR_USE_JAR`)
- **Pinned Horizon:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC 26.4.1)
- **Declared content:** **605 blocks** (595 interactive `BlockPart` + 5 `FullBlock` + 5 `Slab`), **2 standalone items** (`roofing_hammer`, `rain_gutter`), **607 total items**, **148 furnace-fuel blocks** (`minecraft:cooking_fuel`, `burn_time: 300`).
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/mcwroofs.hmod` (406,385 bytes, SHA-256 `5a253fbec0343a3dcccc5293cbdd9182882b8d0ea16f4b5c397e389ff1b84110`)
- **External jar layer:** `[[jar]]` referencing `mcwroofs` 2.3.2 (`take = ["assets/mcwroofs", "data/mcwroofs/loot_table", "data/minecraft/tags/block/mineable"]`).

## Fixes Applied in Audit

1. **MC 26.4.1 recipes (607/607):** Moved `data/mcwroofs/recipe` out of `[[jar]].take` and emitted flat-string recipes (219 `crafting_shaped` + 388 `stonecutting`) in `mod/data/mcwroofs/recipe/` (upstream `{"item": "..."}` objects would be skipped by Horizon).
2. **MC 26.4.1 advancements (42/42):** Moved `data/mcwroofs/advancement` out of `[[jar]].take`, flattened `"items": ["id"]` -> `"items": "id"`, and fixed upstream typos in `recipes/gutters.json` (`mcwroofs:rain_gutter` -> `mcwroofs:gutter`, duplicate `mcwroofs:gutter_base` -> `mcwroofs:gutter_middle`).
3. **Full-key `GutterTall` blockstates (17/17):** Emitted clean-room explicit 32-variant `(above, below, facing, water)` blockstate overrides in `mod/assets/mcwroofs/blockstates/gutter_middle*.json` (upstream omits `water` or `above` on several keys).
4. **Texture atlas:** Added `mod/assets/minecraft/atlases/blocks.json` listing all 30 referenced non-GUI `mcwroofs:*` textures.
5. **Furnace fuel (148/148):** Added `minecraft:cooking_fuel` (`burn_time: 300`) component on all 148 wooden `FuelItemBlock` roof blocks.
6. **Exact voxel shapes:** Added clean-room `BlockShapes` extracted from upstream bytecode for `Lower` (78), `Awning` (15), `RoofGlass` (78 outline + `collision_shapes` empty when `open=true`), `RainGutter` (17, 20 `(facing, shape)` tuples), and `GutterTall` (17, 16 `(above, below, facing)` tuples).
7. **Hammer client sync & tooltips:** Changed `set_block_property_with` flag `4` -> `2` (`UPDATE_CLIENTS`) in `RoofBlockPart::use_item_on` and `RoofTopNewPart::use_item_on`, and fixed tooltip alpha `0x00AA_AAAA` -> `0xFFAA_AAAA`.
8. **Broken test fix:** Fixed `registers_all_blocks_and_items_cleanly_on_fake_host` `bad_sounds` check (was mistakenly rejecting valid vanilla block IDs).

## Verification Results

1. **Pure logic tests (`tests/logic`):** **11 passed, 0 failed, 0 warnings**
   - Includes `rain_gutter_and_tall_gutter_shape_indices_cover_all_states_in_bounds` covering all 12 `RainGutter` buckets (20 tuples), all 12 `GutterTall` buckets (16 tuples), `RoofGlass`, `Awning`, `Lower`, and `RoofTopNew` bounds `[0..=1]`.
2. **FakeHost / SDK tests (`mod/`):** **8 passed, 0 failed, 0 warnings**
   - `registers_all_blocks_and_items_cleanly_on_fake_host` (605 blocks, 2 standalone items, 148 fuel, valid vanilla sound block IDs)
   - `wooden_roof_blocks_declare_300_tick_cooking_fuel_component` (148 fuel @ 300 ticks, 457 non-fuel)
   - `non_full_blocks_declare_exact_outline_and_collision_shapes` (`Lower`, `Awning`, `RoofGlass` outline+collision, `RainGutter`, `GutterTall`)
   - `command_handler_and_tooltip_color_behave_correctly`
   - `declarations_match_expected_property_archetypes`
   - `commands_use_valid_id_syntax_and_format_info`
   - `state_string_parser_extracts_properties`
   - `part_registration_count_matches_catalog_without_duplicates` (595 interactive BlockParts + 5 FullBlock + 5 Slab)
3. **Pack & check (`bash ports/mcwroofs/check.sh`):** **PASSED**
   - `libmcwroofs.so` built cleanly, **portable**, jar `mcwroofs 2.3.2` verified, synced to `dist/mcwroofs.hmod`.
4. **Texture & static cross-check:**
   - `python3 scaffold/texture_audit.py mcwroofs`: `tex=100% ok=True arr=0` (`mod_asset_file_count=625`: 607 item defs + 17 gutter_middle blockstates + 1 `blocks.json`).
   - Static cross-validator: 607 flat recipes (0 non-string ingredients, 0 `#c:`), 42 advancements (0 dangling recipe rewards), 17 × 32 = 544 explicit `gutter_middle*` variants (all models present in jar), 30 atlas sources (all textures present in jar), 607 item defs (all models present in jar), 1,282 `.hmod` entries, 0 ARR leaks.
5. **Headless live test spec (`tests/headless_spec.json`):**
   - Expanded for open-air `y=100` (`mcwroofs`, `mcwroofs info` ×3, `give` hammer & rain_gutter, 12 `setblock` + 10 `assert_block` across all archetypes including `gutter_middle` & `gutter_middle_red`, 4 `loot give @p mine` with immediate `assert_message`, strict `forbidden_log_patterns`). Pending `@verifier` run.
