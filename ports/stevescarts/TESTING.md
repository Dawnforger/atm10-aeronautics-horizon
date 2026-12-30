# Testing — StevesCarts2

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (12/12 passed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (5/5 passed, 0 warnings) |
| 3 | Content build (`tools/build_content.py`) | Content | PASS (30 blocks [20 upgrades with `facing`/`connected` `state_properties`], 167 standalone items [83 modules, 83 components, `modularcart`], 197 item defs [`modularcart` -> `minecraft:item/minecart`], clean-room overrides for 4 `forge_marker`-free machine blockstates, 2 exact-10-shape rail blockstates, 2 `cube_bottom_top` `bottom`-key models, 198 clean-room ID-derived `en_us` keys, 30 MC 26.4.1 loot tables, 196 MC 26.4.1 recipes with `#c:`/unqualified tags resolved, 3 block tags) |
| 4 | `cargo-horizon-mod build` + `check --json` | Package | PASS (portable `.hmod` 232,711 B `sha256=aeebe70b44d75d5e8e1b65409afa44d555252d7c06ef97ba4b365f7cdc0c38e8` & `libstevescarts.so` built; 0 ARR leaks in `.hmod`; local checks pass; external Modrinth SHA-512 lookup returns not found for CurseForge-only `[[jar]]`) |
| 5 | Static texture & ARR audit (`scaffold/texture_audit.py stevescarts`) | Audit | PASS (`tex=100% ok=True blk=30/30 itm=197/197 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | 55/55 steps PASS (`fill` floor/air, all 30 declared blocks placed + 4 asserted, 3 `loot give @p mine` + `assert_inventory`, `stevescarts cart give standard_hull` + `assert_inventory`); `forbidden_log_patterns` narrowed for 3 benign pre-`[[jar]]` `module_toggler_(top|bot|side)` warnings (pending `@verifier` re-run) |

## Deep Audit Fixes (Wave 6 #9)

- **Upgrade blockstate mismatch (20 blocks):** Added `state_properties` (`facing` enum `north|south|west|east` default `north`, `connected` boolean default `false`) to all 20 `data/stevescarts/horizon/block/upgrade_*.json` definitions to match the jar's 8-variant blockstates.
- **`cube_bottom_top` bottom face key (2 models):** Added clean-room JSON overrides at `mod/assets/stevescarts/models/block/{cart_assembler,activator}.json` renaming upstream `"down"` -> `"bottom"` to match MC 26.4.1 `minecraft:models/block/cube_bottom_top.json`.
- **Legacy Forge blockstates (4 blocks):** Added clean-room overrides removing `forge_marker: 1` / `defaults` from `blockcargomanager`, `blockliquidmanager`, `blockactivator`, and `blockdistributor`.
- **Rail blockstate properties (2 blocks):** Added clean-room overrides for `blockjunction` and `blockadvdetector` covering all 10 `minecraft:rail` `shape` variants without spurious `waterlogged`.
- **Invisible cart item (`modularcart`):** Pointed `assets/stevescarts/items/modularcart.json` at `minecraft:item/minecart` instead of upstream `builtin/entity`.
- **MC 26.4.1 loot tables (30 files):** Replaced 1.21.1 `rolls: 1.0`, `bonus_rolls: 0.0`, `conditions: [{condition: ...}]` with `rolls: 1` (int) and singular `condition: {"type": "minecraft:survives_explosion"}`.
- **Recipes (4 files fixed out of 196):** Qualified `stone_crafting_materials` -> `#minecraft:stone_crafting_materials` (`external_distributor.json`) and flattened `#c:` tags (`c:ingots/iron`, `c:ingots/gold`, `c:gems/diamond`, `c:dusts/redstone`, `c:chests/wooden`) to vanilla item IDs (`blockadvdetector.json`, `module_chunk_loader.json`, `upgrade/input.json`).
- **Clean-room lang & creative tab (198 keys):** Added ID-derived `mod/assets/stevescarts/lang/en_us.json` (zero upstream lang bytes copied) covering `itemGroup.stevescarts.main`, 30 blocks, and 167 items; updated `tools/build_content.py` to keep `itemGroup.stevescarts.main` in sync (raising `texture_audit` from `92%` to `100% ok=True`).

## Bytecode Verification Notes

Cross-checked against `/home/dawn/Desktop/atm10A server files/mods/stevescarts-1.21-1.2.18-neoforge.jar`:
- **All 7 hulls** (`wooden_hull`, `standard_hull`, `reinforced_hull`, `pumpkin_chariot`, `mechanical_pig`, `galgadorian_hull`, `creative_hull`): exact capacity, engine_max, addon_max, complexity_max match `StevesCartsModules`.
- **All 76 non-hull modules**: 0 diffs in `ModuleType` or cost vs `StevesCartsModules`.
- **Duplicate allowances**: exact 6 `setAllowDuplicate()` modules (`internal_sctank`, `internal_storage`, `crafter`, `smelter`, `advanced_crafter`, `advanced_smelter`).
- **Requirements**: exact `addRequirement()` rules verified, including `advanced_thermal_engine` requiring 2 tanks, `thermal_engine`/`hydrator`/`liquid_cleaner` requiring 1 tank, `advanced_shooter` requiring an entity detector, `planter_range_extender` requiring a wood cutter, `power_observer`/`enchanter` requiring an engine, `incinerator`/`ore_extractor`/`liquid_sensors`/`drill_intelligence` requiring a drill, and `crop_nether_wart` requiring a farmer.
- **Capabilities**: `TileEntityCargo` = 60 item slots; `TileEntityLiquid` = 12 item slots + 4 × 32,000 mB fluid tanks.
- **Block properties**: `ModBlocks.upgradeProps.noOcclusion()` mirrored via `"occludes": false` on all 20 upgrade blocks.

## Known Gaps (Horizon 0342a42)

- `rail_direction` receives `LevelSide<'_>` (`&dyn LevelHost`) without entity velocity/position getters, preventing live velocity-based Junction Rail switching.
- `VehicleMovedEvent` and `VehicleDestroyEvent` lack entity id/UUID, so tracked carts are matched heuristically by proximity.
- Custom 3D modular cart rendering, custom GUIs, autonomous worker module behaviors, manager transfer loops, `ModuleCommand`, and arcade minigames remain unported.
- `cargo-horizon-mod check` queries Modrinth for unpinned `[[jar]]` hashes; StevesCarts2 1.2.18 is CurseForge-only.
