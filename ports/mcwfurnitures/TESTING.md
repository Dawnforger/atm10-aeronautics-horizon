# Testing: Macaw's Furniture (`mcwfurnitures`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR` (external `[[jar]]` layer wired with exact SHA-512 `93103f868a6a...`; `take = ["assets/mcwfurnitures", "data/mcwfurnitures/tags", "data/minecraft/tags/block/mineable/axe.json"]`; zero upstream textures/models/sounds/lang copied into `mod/assets/` or `.hmod`)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/mcwfurnitures.hmod` (668,273 bytes, 1,981 entries, SHA-256 `39bc2a721055f53f9230286f91a6944cdda2182538520e0023d694e4bbc4ad3d`, portable Nightly compatibility)
- **Exact declared counts:** **652 blocks**, **654 items** (652 block items + `cabinet_door`, `cabinet_drawer`)

## Deep Audit Fixes vs `mcw-furniture-3.4.1-mc1.21.1neoforge.jar`

1. **Converted ALL 654 recipes to MC 26.4.1 flat-string JSON** (`mod/data/mcwfurnitures/recipe/*.json`) and removed `data/mcwfurnitures/recipe` from `[[jar]].take`. Previously ALL 654 recipes were silently skipped by Horizon `0342a42` due to MC 1.21.1 `{"item": "..."}` / `{"tag": "..."}` ingredient objects (confirmed in baseline `headless_result.json` log tail!). Converted 1,488 `{"item": ...}` and 2 `{"tag": ...}` objects to flat strings / `#c:chests/wooden` (0 non-string ingredients remaining).
2. **Converted ALL 11 advancements to MC 26.4.1 flat-string JSON** (`mod/data/mcwfurnitures/advancement/recipes/*.json`) and removed `data/mcwfurnitures/advancement` from `[[jar]].take`. Flattened singleton `"items": ["..."]` lists to `"items": "..."` and verified 100% of reward recipe IDs resolve cleanly.
3. **Emitted ALL 652 clean MC 26.4.1 block loot tables** (`mod/data/mcwfurnitures/loot_table/blocks/*.json`) and removed `data/mcwfurnitures/loot_table` from `[[jar]].take`, **fixing 2 upstream 3.4.1 copy-paste bugs**:
   - `light_gray_chaise.json` previously dropped `mcwfurnitures:light_blue_chaise` → fixed to `mcwfurnitures:light_gray_chaise`.
   - `light_gray_couch.json` previously dropped `mcwfurnitures:light_blue_couch` → fixed to `mcwfurnitures:light_gray_couch`.
4. **Added `assets/minecraft/atlases/blocks.json`** with all **18** referenced non-GUI `mcwfurnitures:*` textures (`acacia_handle`..`warped_handle`, `cabinet`, `water_still`, `cabinet_door`, `cabinet_drawer`; excludes `gui/generic_27.png` and unreferenced `pale_oak_handle.png`).
5. **Wired `SinkCounter` faucet drip particles** (`minecraft:falling_dripstone_water`, 20 particles, exact cardinal spout offsets `±0.1` matching `SinkCounter.useItemOn` bytecode) via `Registrar::particle_key` + `LevelWriteHost::send_particles`.
6. **Verified zero reachable missing models/parents/textures** across all 652 blockstates and 654 item models (the 40 missing-parent models in the jar are unreferenced legacy `*_desk.json` and `*_drawer_base.json` files). Verified all 31 mod tags + `mineable/axe.json` (652/652 exact, 0 bad refs, 0 duplicates). Verified all 40 referenced vanilla textures exist in MC 26.4.1.

## Automated Verification (`bash ports/mcwfurnitures/check.sh` — EXIT 0, 0 warnings)

1. **Pure-Rust Logic Tests (`tests/logic`):** **15 passed, 0 failed**
   - `catalog_counts_match_upstream_jar_exactly` (652 blocks, 654 items, 360 storage, 112 sittable, 20 sinks)
   - `blocks_partition_into_disjoint_behavior_buckets` (180 cabinet + 180 drawer + 20 sink + 112 seat + 160 connect = 652)
   - `all_woods_stripped_and_colors_present` (10 woods x 2 x 31 + 16 colors x 2 = 652)
   - `every_block_id_is_valid_and_uses_real_sound_block`
   - `storage_sounds_match_storage_tile_entity_classifier`
   - `seat_heights_match_upstream_classes` (`0.3`, `0.4`, `0.7`)
   - `placement_facing_rules_match_java_classes` (`None`, `Same`, `Opposite`, `Clockwise`, `DeskAxis`)
   - `dir_yaw_wraps_and_handles_boundaries`
   - `tall_wide_desk_coffee_table_and_couch_connections`
   - `couch_shapes_all_four_facings_and_corners`
   - `hinge_side_matches_tall_furniture_hinge`
   - `sink_interaction_matches_sink_counter` (incl. `emit_particles` flag)
   - `sink_spout_pos_matches_cardinal_offsets`
   - `storage_slot_grid_layout` (27-slot 3x9 layout)
   - `valid_id_rejects_bad_chars_and_empty`

2. **FakeHost SDK Tests (`mod/`):** **8 passed, 0 failed**
   - `declares_all_652_blocks_and_2_items`
   - `all_schemas_match_expected_property_counts` (all 11 schemas exact vs upstream jar blockstates)
   - `sink_and_seat_declarations_are_consistent` (20 sinks, 16 couches, 16 chaises, 2 crafting items)
   - `registers_cleanly_on_fake_host`
   - `storage_screen_has_27_slots`
   - `storage_container_exposes_all_27_slots_on_all_faces`
   - `commands_use_typed_id_arguments`
   - `commands_dispatch_handles_info_lookup_and_ignores_other_mods`

3. **Content Build (`tools/build_content.py`):**
   - `menu=storage.json c_tag=chests/wooden item_defs=654 atlas=18 recipes=654 advancements=11 loot_tables=652 (fixed=2) jar_staged=already_present`

4. **Package & Registry Check (`cargo-horizon-mod build` + `check`):** **PASSED**
   - `build.log`: 0 warnings
   - `jar mcwfurnitures 3.4.1 (93103f868a6a): verified`
   - Nightly compatibility: `portable`
   - `horizon-mod.toml` matches packed `.hmod` byte-for-byte
   - 0 forbidden asset entries, 0 byte-identical upstream jar asset leaks, `data_ns=['c', 'mcwfurnitures']`, `asset_ns=['mcwfurnitures', 'minecraft']` (`blocks.json` atlas only)
   - `texture_audit.py mcwfurnitures`: `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` (Rust-declared blocks)

## Headless Live Test Spec (`tests/headless_spec.json`)

Updated for `@verifier` `wave_verify.py` + `visual_block_check.py`:
- Open-air `y=100`
- Tests `mcwfurnitures info`, `mcwfurnitures lookup` (sink, wardrobe, drawer, couch, unknown)
- Gives `oak_chair`, `cabinet_door`, `cabinet_drawer`
- Places 15 diverse furniture blocks at `y=100` (wardrobe, bookshelf, drawer, desk, table, coffee_table, glass_table, chair, stool_chair, couch, chaise, `light_gray_chaise`, `light_gray_couch`, `kitchen_sink`, `cupboard_counter`, `kitchen_cabinet`)
- Runs `loot give @p mine` on `oak_wardrobe`, `light_gray_chaise`, `light_gray_couch`, and `oak_kitchen_sink` with immediate assertions verifying the fixed `light_gray_*` drops
- Forbids `failed to load mod.*mcwfurnitures`, `panicked at.*mcwfurnitures`, `Part is attached twice`, `recipes: invalid ingredient`, `invalid ingredient object`, `invalid data file.*mcwfurnitures`, `using the missing texture for mcwfurnitures:`

## Known Gaps

- Per-state multi-box `VoxelShapes` (`shapes`/`collision_shapes`) across 33 block classes are not yet emitted; blocks use template cube bounds with `occludes=false`.
- Seating uses tagged invisible marker `minecraft:armor_stand` entities instead of custom `mcwfurnitures:chair` / `mcwfurnitures:couch` entity types (exact seat Y offsets preserved and cleaned up on dismount).
- Custom creative tab (`TabInit` / `itemGroup.mcwfurnitures`) is not registered.
- `CraftingItem` hover tooltip (`mcwfurnitures.furnitureitem.desc`) on `cabinet_door` and `cabinet_drawer` is not yet attached.
