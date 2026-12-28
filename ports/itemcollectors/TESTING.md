# Testing: Item Collectors (`itemcollectors`)

## Summary

- **Mode:** `native` (`native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/4b21053b491513f3991272cca1898e39889de06c`, game `26.4.1`)
- **Asset policy:** `ARR_USE_JAR` — **zero** upstream textures, models, sounds, atlases, or lang files copied. All visual assets and lang entries are procedurally generated clean-room by `tools/build_content.py`.
- **Nightly compatibility:** `portable` (reported by `cargo-horizon-mod build` and `check`)
- **Output artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/itemcollectors.hmod` (`39993` bytes, SHA-256 `00f27ad95c7baa2bebe96019d8a9696bd69bd125ecded361cd7baf25844ec0d3`)
- **Estimated parity:** `85%`

## Automated Verification (`bash ports/itemcollectors/check.sh`)

1. **Pure-Rust logic tests (`tests/logic`):** **14 passed, 0 failed**
   - Default config matches `ItemCollectorsConfig` (`basic=5/no-filter`, `advanced=7/filter`)
   - Initial range is `ceil(max_range / 2.0)` (`3` for basic, `4` for advanced)
   - Config range clamping (`[1, 10]`) and per-axis range clamping/change detection
   - Facing placement (`clicked_face.opposite()`), round-trip parsing, and output position offsets
   - Basic collector accepts all non-empty items regardless of filter flags
   - Advanced collector blacklist/whitelist semantics, slot bounds, clear filter
   - Durability/component signature matching toggle
   - `affected_area` matching `AABB.encapsulatingFullBlocks(pos - r, pos + r)` + `0.05` inflate + 12 edges / 6 faces
   - `PreventRemoteMovement` / `AllowMachineRemoteMovement` rule helper
   - Deterministic bright area color seeded from block position
   - UI menu button ID encoding/decoding round-trip
   - Synced `ContainerData` slot flag packing and summary formatting
   - Boolean and identifier parsers

2. **Horizon SDK / `FakeHost` tests (`mod`):** **7 passed, 0 failed**
   - `registers_block_entities_and_containers_cleanly`
   - `nbt_state_round_trip_preserves_all_fields`
   - `ui_click_mapping_matches_server_actions`
   - `command_parses_and_handles_missing_collector_honestly`
   - `facing_conversions_and_screen_layouts_are_consistent`
   - `preview_cache_updates_and_clears`
   - `commands_list_uses_valid_horizon_typed_args`

3. **Content build (`python3 tools/build_content.py`):** **OK**
   - Clean-room assets: 2 procedural 16×16 PNG textures, 2 blockstates (6-way `facing`), 2 stepped block models, 2 item models, 2 Horizon 26.4.1 `items/` definitions, 1 clean-room `en_us.json`
   - Data (26.4.1 format, zero `neoforge:conditions`): 2 `horizon/block/` definitions (`template: "minecraft:stone"`, `sounds: "minecraft:stone"`, `state_properties.facing`, `hardness: 5.0`, `explosion_resistance: 1200.0`, `requires_tool: true`, `occludes: false`), 2 shaped recipes, 2 self-drop loot tables (`survives_explosion`), 2 recipe advancements, 1 `minecraft:mineable/pickaxe` tag

4. **Pack & check (`cargo-horizon-mod build` + `check`):** **OK**
   - Zero compiler errors, zero compiler warnings.
   - Native library built: `target/horizon-mod/native/0342a42bd827/libitemcollectors.so`.
   - `features = ["testing"]` verified present only in `[dev-dependencies]`.

## Headless Live Spec (`tests/headless_spec.json`)

Ready for wave-level `horizon-launcher native-build` + `scaffold/headless_test_runner.py` (not executed by this worker per swarm rules):
- Gives `itemcollectors:basic_collector` and `itemcollectors:advanced_collector`
- Places chest at `(0, 64, 0)` and basic collector at `(0, 65, 0)` facing `down`
- Exercises `/itemcollectors info`, `range`, `showarea`, `whitelist`, and `filter`
- Asserts feedback strings and forbids load/panic/unknown-block log patterns

## Known Gaps vs. Upstream NeoForge `1.1.10`

- **ARR assets:** Clean-room procedural assets are used instead of upstream ARR textures/models/lang files.
- **`PreventRemoteMovement` NBT check:** `ItemEntityRef` lacks generic persistent-data NBT access in Horizon `0342a42`, so the pure rule helper is unit-tested but not applied to live entities.
- **Filter slot semantics:** Real single-item container slots (`max_stack = 1`) are used in the advanced collector UI instead of virtual ghost `DummySlot`s; `/itemcollectors filter` also writes NBT-only entries.
- **Config reload:** `ItemCollectorsConfig` defaults are compiled in; no TOML file reload yet.
- **Block shape:** Full-block `minecraft:stone` template collision/outline with `occludes: false` rather than the 13-box rotated pedestal `VoxelShape`.
