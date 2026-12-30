# Testing Report: Pylons (`pylons`)

- **Port ID:** `pylons`
- **Source Jar:** `pylons-1.21.1-5.4.2.jar` (All Rights Reserved -> `ARR_USE_JAR`)
- **Horizon Target:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC 26.4.1)
- **Declared Blocks:** `5` (`expulsion_pylon`, `harvester_pylon`, `infusion_pylon`, `interdiction_pylon`, `protection_pylon`)
- **Status:** `pending_reverify` (static + logic + FakeHost + archive audit passed; live wave re-verification pending `@verifier` once `run-leases` is refreshed)
- **Parity Estimate:** `93%`

## Bytecode Audit Fixes Applied (vs `pylons-1.21.1-5.4.2.jar`)

1. **All 5 Block Loot Tables -> Horizon 26.4.1 Schema** (`tools/build_content.py`):
   - Fixed `"rolls": 1.0` -> `"rolls": 1` (int), removed `"bonus_rolls": 0.0`, changed `"conditions": [{"condition": "minecraft:survives_explosion"}]` -> singular `"condition": {"type": "minecraft:survives_explosion"}` (matching `26.4.1/data/minecraft/loot_table/blocks/diamond_block.json`).
2. **Command ID Argument Parsing** (`mod/src/lib.rs`):
   - Extracted `cmd_id_arg` accepting BOTH `CommandArgumentValue::Id` and `CommandArgumentValue::String` (previous `str_arg` rejected `Id`, breaking `/pylons bind_block`, `bind_mob`, and `bind_potion` in-game).
3. **Recipe Ingredient Parity** (`tools/build_content.py`):
   - Fixed `player_filter` center ingredient from `minecraft:diamond_block` -> `minecraft:diamond` (matches upstream `c:gems/diamond`).
   - Fixed `potion_filter` center ingredient from `minecraft:emerald_block` -> `minecraft:emerald` (matches upstream `c:gems/emerald`).
4. **13 Recipe-Unlock Advancements** (`tools/build_content.py`):
   - Added all 13 clean-room `data/pylons/advancement/recipes/misc/*.json` matching Horizon 26.4.1 schema (verified across all vanilla `26.4.1` advancements: `criteria.has_the_recipe.conditions.recipes` is a plural key string value). Fixed `protection_pylon` trigger item to `minecraft:honeycomb_block`.
5. **Harvester Pylon Parity** (`mod/src/lib.rs`, `mod/src/rules.rs`):
   - Requires inventory directly above **before** harvesting; returns `MissingInventory` without breaking crops.
   - Inserts strictly into inventory above; returns `InventoryFull` instead of dropping items onto the ground.
   - Scans **all 9 container slots** (`0..PYLON_SLOTS`) for a valid hoe and writes durability back to that exact slot.
   - `effective_requires_tool`: power mode disables tool requirement (matches upstream `HarvesterPylonTile.requiresTool()`).
   - `harvester_scan_positions_for_state`: scans `y + 1` (including center) when `waterlogged=true`, else `y` (skipping center).
   - `pylon_container`: matches upstream `canAccessInventory()` (`harvester_can_be_automated` gates hopper/pipe faces, inputs, outputs; non-Harvester pylons expose no automation slots).
6. **Expulsion Pylon World Spawn Protection** (`mod/src/lib.rs`, `mod/src/rules.rs`):
   - Wired `level.respawn_data(host)` + `expulsion_area_intersects_spawn` (matching upstream `ExpulsionPylonTile.isAllowedLocation()` AABB inflate/intersect check).
7. **Lazy Block-Entity Hydration & Drop Stored Filters** (`mod/src/lib.rs`, `mod/src/game.rs`):
   - Added `State::ensure_loaded_pylon` so right-clicks and `/pylons` commands work on chunk-reloaded and `/setblock`-placed pylons.
   - Dropping stored filter cards as item entities on `break_block` (matching upstream `dropItems()`).

## Verification Run (`bash ports/pylons/check.sh` + `texture_audit.py pylons`)

1. **Pure-Rust Logic Tests (`tests/logic/`):** `14/14 passed` (new tests for waterlogged harvester & power-disables-tool, expulsion world spawn intersection, filter slot limits/duplicates/clear, hyphenated UUID whitelist, invalid potion decode).
2. **FakeHost SDK Tests (`mod/src/lib.rs`):** `8/8 passed`, `0` warnings (new tests for `cmd_id_arg` accepting `Id` & `String`, `pylon_container` automation gating + `explosion_detonate` protection, `run_harvester` missing-inventory check).
3. **Content Build (`tools/build_content.py`):** passed — `5` blocks, `5` items, `1` creative tab, `13` crafting recipes, `2` harvesting recipes, `13` advancements, `5` loot tables, `1` `minecraft:mineable/pickaxe` tag, `10` item model pointers.
4. **Pack & Check (`cargo-horizon-mod build` + `check`):** passed
   - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/pylons.hmod` (`60,438` bytes, `62` entries, SHA-256 `e571fc8ed4d8532090cbe9f3f4812be43dbf1f59752a74963e1d7b463233c430`)
   - Native library: `libpylons.so`
   - `jar pylons 5.4.2 (d3d2fa3e54cb): verified`
   - Nightly compatibility: `portable`
   - Archive audit: `ARR_LEAKS: []`, `LT_BAD: []`, `ADV_BAD: []`, `REC_BAD: []`, `testing` only in `[dev-dependencies]`.
5. **Texture Audit (`scaffold/texture_audit.py pylons`):**
   - `tex=100% ok=True blk=5/5 itm=10/10 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`
   - All block model textures are vanilla `minecraft:block/*` covered by `assets/minecraft/atlases/blocks.json`.

## Headless Test Spec

Expanded [tests/headless_spec.json](file:///home/dawn/Documents/Claude/atm10a-horizon-ports/ports/pylons/tests/headless_spec.json) at open-air `y=100` to:
- Verify `/pylons info` (`Pylons 5.4.2`)
- Give & assert all `5` pylon blocks and all `5` filter items
- `setblock` & `assert_block` all `5` pylon blocks (`0..8, 100, 0`)
- Assert `loot give @p mine` drops every pylon block (`min_count: 2`)
- Exercise `/pylons status`, `bind_block`, `bind_mob`, `bind_potion`, `bind_lifeless`, `toggle`, `range`, `clear`, `list`
- Forbid `failed to load mod.*pylons`, `panicked at.*pylons`, `recipes: invalid ingredient`, `invalid data file`, `using the missing texture for pylons:`.

## Remaining Gaps

- Custom block-entity GUI screens replaced by right-click/sneak-right-click interactions and `/pylons` commands.
- External mod compat omitted: FTB Teams/Argonauts team auto-whitelisting, Create `brittle` tag (foreign namespace), 16 optional harvesting recipes (`ars_nouveau`/`cobblemon`/`vinery`).
- Harvester RF energy capability pipe integration not wired (internal buffer supported).
- Dynamic dye tint rendering (`BlockTintSource` for `tintindex: 0` quartz rings) not wired.
- Non-cube voxel shape and waterloggable blockstate use `minecraft:glass` propertyless template.
