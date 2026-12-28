# Testing: Macaw's Roofs (`mcwroofs`)

- **Mode:** `native` (`ARR_USE_JAR`)
- **Pinned Horizon:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC 26.4.1)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/mcwroofs.hmod` (192,050 bytes, SHA-256 `4960c4384019aaddaa254eee96d56405a4921115845f0040ea309b3effffe9c1`)
- **External jar layer:** `[[jar]]` referencing `mcwroofs` 2.3.2 (`take = ["assets/mcwroofs", "data/mcwroofs/recipe", "data/mcwroofs/loot_table", "data/mcwroofs/advancement", "data/minecraft/tags/block/mineable"]`)

## Results

Command run: `bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/mcwroofs/check.sh`

1. **Pure logic tests (`tests/logic`):** **10 passed, 0 failed, 0 warnings**
   - `mod_id_and_prefix_helpers`
   - `facing_rotations_mirrors_and_yaw`
   - `stairs_shape_cycle_matches_upstream_roof_block`
   - `compute_roof_shape_corners_and_half_checks`
   - `roof_part_all_16_truth_table_and_cycle` (all 16 `(N, E, S, W)` entries verified against `RoofTopNew.getRoofPart` bytecode)
   - `roof_kind_connection_isolation`
   - `placement_half_matches_stairs`
   - `awning_and_roof_glass_interactions`
   - `rain_gutter_and_tall_gutter_interactions`
   - `rain_gutter_weather_rules_and_constants` (all 16 dyes verified)
2. **FakeHost / SDK tests (`mod/`):** **5 passed, 0 failed, 0 warnings**
   - `registers_all_blocks_and_items_cleanly_on_fake_host` (605 blocks, 2 standalone items, 148 fuel flags, zero bad sound-group names, zero foreign namespaces)
   - `declarations_match_expected_property_archetypes`
   - `commands_use_valid_id_syntax_and_format_info`
   - `state_string_parser_extracts_properties`
   - `part_registration_count_matches_catalog_without_duplicates` (595 interactive BlockParts + 5 FullBlock + 5 Slab)
3. **Content build (`tools/build_content.py`):**
   - Generated `mod/src/catalog.rs` (605 blocks, 148 fuel items) from `BlockInit`/`ItemInit` metadata
   - Generated 607 clean-room MC 26.4.1 `assets/mcwroofs/items/*.json` model pointers
   - Zero upstream textures, models, sounds, lang files, or blockstates copied into `mod/assets/` or `.hmod`
4. **Pack & check (`cargo-horizon-mod build` + `check`):** **PASSED**
   - Native library built: `libmcwroofs.so`
   - Nightly compatibility: **portable**
   - External jar `mcwroofs 2.3.2` verified
5. **Headless live test spec (`tests/headless_spec.json`):**
   - Ready for orchestrator wave-level `native-build` (`mcwroofs`, `mcwroofs info mcwroofs:oak_roof`, `give @p mcwroofs:roofing_hammer 1`, `setblock` & `assert_block` for roof, attic roof, top roof, base gutter, tall gutter, awning).
