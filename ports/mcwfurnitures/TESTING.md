# Testing: Macaw's Furniture (`mcwfurnitures`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR` (external `[[jar]]` layer wired via `cargo-horizon-mod horizon-mod use-jar`; verified SHA-512 `93103f868a6a...`; zero upstream textures/models/sounds/lang copied into `mod/assets/` or `.hmod`)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/mcwfurnitures.hmod` (209,363 bytes, portable Nightly compatibility)

## Automated Verification (`bash ports/mcwfurnitures/check.sh`)

1. **Pure-Rust Logic Tests (`tests/logic`):** **9 passed, 0 failed**
   - `catalog_counts_match_upstream_jar_exactly` (652 blocks, 654 items, 360 storage, 112 sittable, 20 sinks)
   - `every_block_id_is_valid_and_uses_real_sound_block`
   - `storage_sounds_match_storage_tile_entity_classifier` (all 9 cabinet kinds vs 9 drawer kinds)
   - `seat_heights_match_upstream_classes` (`0.3`, `0.4`, `0.7`)
   - `placement_facing_rules_match_java_classes` (`None`, `Same`, `Opposite`, `Clockwise`, `DeskAxis`)
   - `tall_wide_desk_coffee_table_and_couch_connections`
   - `hinge_side_matches_tall_furniture_hinge`
   - `sink_interaction_matches_sink_counter`
   - `storage_slot_grid_layout` (27-slot 3x9 layout)

2. **FakeHost SDK Tests (`mod/`):** **5 passed, 0 failed**
   - `declares_all_652_blocks_and_2_items` (hardness 2.0, resistance 2.3, `occludes=false`, real sound block IDs, representative schemas)
   - `registers_cleanly_on_fake_host`
   - `storage_screen_has_27_slots`
   - `storage_container_exposes_all_27_slots_on_all_faces`
   - `commands_use_typed_id_arguments` (`mcwfurnitures info`, `mcwfurnitures lookup <id:id>`)

3. **Content Build (`tools/build_content.py`):**
   - Clean-room `data/mcwfurnitures/horizon/menu/storage.json` (27 slots)
   - Clean-room `data/c/tags/item/chests/wooden.json` (`replace: false`)
   - 654 minimal Horizon 26.4.1 item model pointer definitions (`assets/mcwfurnitures/items/*.json`)
   - External `[[jar]]` layer wired with `take = ["assets/mcwfurnitures", "data/mcwfurnitures/recipe", "data/mcwfurnitures/loot_table", "data/mcwfurnitures/tags", "data/mcwfurnitures/advancement", "data/minecraft/tags/block/mineable/axe.json"]`

4. **Package & Registry Check (`cargo-horizon-mod build` + `check`):** **PASSED**
   - Native library `libmcwfurnitures.so` built cleanly with zero warnings against SDK `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`
   - `jar mcwfurnitures 3.4.1 (93103f868a6a): verified`
   - **Nightly compatibility:** `portable`
   - Cross-check vs upstream jar: 652/652 blocks exact match (0 missing, 0 extra), 2/2 recipe-only items (`cabinet_door`, `cabinet_drawer`), 11/11 blockstate schemas exact match, 0 ARR violation entries in `.hmod`, data namespaces `['c', 'mcwfurnitures']`

## Headless Live Test Spec

`tests/headless_spec.json` is prepared for the orchestrator's wave-level `native-build` pass:
- Runs `mcwfurnitures info` and asserts `652 blocks, 654 items (360 storage 27-slot, 112 sittable, 20 sinks)`
- Runs `mcwfurnitures lookup mcwfurnitures:oak_kitchen_sink` and asserts `sink=true`
- Runs `give @s mcwfurnitures:oak_chair 1` and `setblock 0 64 0 mcwfurnitures:oak_wardrobe`
- Guards against `failed to load mod`, `panicked at`, and `Part is attached twice`

## Known Gaps

- Per-state VoxelShapes (`shapes`/`collision_shapes`) are not yet declared; blocks inherit template cube bounds with `occludes=false`.
- Seating uses tagged invisible marker `minecraft:armor_stand` entities instead of custom `mcwfurnitures:chair` / `mcwfurnitures:couch` entity types.
- `SinkCounter` client-side water drip particles are not ported.
- Creative tab (`TabInit`) is not yet declared.
- Live headless run pending orchestrator wave-level `native-build`.
