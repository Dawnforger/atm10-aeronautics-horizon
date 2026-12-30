# Testing Report: Macaw's Bridges (`mcwbridges`)

- **Port Mode:** `native` (`native-mod`, Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)
- **Asset Policy:** `ARR_USE_JAR` (zero upstream textures/models/sounds/lang/blockstates copied into `mod/assets/` or `.hmod`; passive `[[jar]]` layer wired with `take = ["assets/mcwbridges", "data/mcwbridges/loot_table", "data/mcwbridges/tags", "data/minecraft/tags"]`)
- **Declared Blocks:** **145** (`146` expected items incl. `mcwbridges:pliers`, `69` furnace-fuel items)
- **Output Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/mcwbridges.hmod` (299,969 bytes, 701 entries, SHA-256 `8652a3f088bbb60011617e2c7bb0f2b0fd90be4da586f44b5c9028e1a0ad3e8c`)
- **Jar Verification:** `jar mcwbridges 3.1.2 (e98e47632422): verified`

## Deep Audit Fixes Applied

1. **Recipes (254) — fixed skipped 1.21.1 jar recipes:**
   - Previous live log showed all 254 recipes from `[[jar]]` were skipped (`invalid ingredient object {"item":"..."}`).
   - Excluded `data/mcwbridges/recipe` from `[[jar]]` `take` and generated 254 flat-string MC 26.4.1 recipes in `mod/data/mcwbridges/recipe/` (`146 crafting_shaped`, `40 crafting_shapeless`, `68 stonecutting`; `0` dict ingredients, `0` `#c:` tags, `0` `neoforge:` refs).
2. **Advancements (146) — fixed MC 26.4.1 schema + upstream typo:**
   - Excluded `data/mcwbridges/advancement` from `[[jar]]` `take` and generated 146 MC 26.4.1 recipe advancements in `mod/data/mcwbridges/advancement/recipes/` (`conditions.recipe` -> `conditions.recipes` string value matching vanilla 26.4.1).
   - Fixed upstream typo in `iron_bridge.json`: `mcwbridges:iron_bridge` -> `mcwbridges:iron_bridge_middle`.
3. **Behavioral parity (`rules.rs`, `game.rs`, `lib.rs`):**
   - `BridgePart::state_for_placement`: refuses stacking directly on another `Bridge_Block` family block (matching upstream `Bridge_Block.getStateForPlacement`).
   - `BridgePart::update_shape`: only recalculates on horizontal updates from another `Bridge_Block` family block, preserving pliers-customized shapes next to unrelated blocks (matching upstream `Bridge_Block.updateShape`).
   - `BridgePart`/`RopePart`/`StairPart` `use_item_on` auto-extension now computes the extended block's `connection` property from its neighbors at `target` immediately.
   - `LightPart::update_shape`: handles downward updates (`Direction::Down`) — breaks to `minecraft:air` (with drops) when support below becomes air, and updates `lightstate` (`stair` vs `bridge`) otherwise.
4. **Asset & atlas verification:**
   - All 145 blockstate property sets verified against `data/mcwbridges/horizon/block/*.json` (32 piers omit `waterlogged` in blockstates because the model is identical).
   - All MC parent models (`block/block`, `minecraft:item/handheld`) and all 75 referenced `minecraft:` textures verified present in Horizon 26.4.1.
   - All 10 jar textures live directly under `textures/block/` (7, auto-stitched by `blocks.json`) and `textures/item/` (3, auto-stitched by `items.json`); 0 block models reference `mcwbridges:item/*`; 0 nested subdirs.
   - All 145 jar loot tables verified clean single-pool self-drop MC 26.4.1 JSON (`rolls: 1` int, no `bonus_rolls`, no `conditions`).
   - All 19 jar tag files verified valid (`69` axe, `74` pickaxe, `2` lights neither, `0` non-string values).
   - `texture_audit.py mcwbridges`: `tex=100% ok=True blk=145/145 itm=146/146 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`.

## Automated Verification (`check.sh`)

Command: `bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/mcwbridges/check.sh` — **exit 0**

1. **Pure-Rust logic tests (`tests/logic`):** **12 passed, 0 failed** (added `light_update_and_bridge_placement_rules`).
2. **Horizon SDK / `FakeHost` tests (`mod`):** **6 passed, 0 failed** (added `converted_recipes_and_advancements_are_26_4_1_valid` and `declared_block_files_match_catalog_and_items`).
3. **Content build (`tools/build_content.py`):** **OK** (145 blocks, 69 fuel, 1 item, 1 creative tab, 146 item pointers, 254 recipes, 146 advancements, `catalog.rs`).
4. **Pack & check (`cargo-horizon-mod build` + `check`):** **OK**, `Nightly compatibility: portable.`, `0` byte-identical ARR leaks in `.hmod`.

## Headless Live Test Spec

- Updated `tests/headless_spec.json` to open-air `y=100`:
  - Runs `mcwbridges status` (`145 blocks`) and `mcwbridges count` (`69 furnace-fuel`).
  - Gives `mcwbridges:pliers` (asserts `pliers`) and `mcwbridges:oak_log_bridge_middle`.
  - Places all families: `stone_brick_bridge`, `balustrade_andesite_bridge`, `oak_log_bridge_middle`, `iron_bridge`, `rope_oak_bridge`, `bamboo_bridge`, `oak_rail_bridge[powered=true]`, `stone_bridge_pier`, `oak_log_bridge_stair`, `bridge_lantern`, `bridge_torch`.
  - Runs `loot give @p mine` on balustrade, rail, pier, and lantern with immediate assertions (`balustrade`, `rail`, `pier`, `lantern`).
  - Forbids `failed to load mod.*mcwbridges`, `panicked at.*mcwbridges`, `recipes: invalid ingredient`, `mod mcwbridges: invalid data file`, and `using the missing texture for mcwbridges:`.
- Live run & visual check pending `@verifier`.

## Known Gaps

- Custom `rotate`/`mirror` overrides on structure placement fall back to template defaults.
- `Bridge_Torch`/`Bridge_Lantern` `animateTick` flame/smoke particles are not yet implemented in Rust.
- Live headless run & visual block check pending `@verifier`.
