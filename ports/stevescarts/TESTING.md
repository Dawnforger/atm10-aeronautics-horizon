# Testing — StevesCarts2

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (12/12 passed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (5/5 passed, 0 warnings) |
| 3 | Content build (`tools/build_content.py`) | Content | PASS (30 blocks, 167 standalone items [83 modules, 83 components, modularcart], 197 item defs, 30 loot tables, 196 normalized recipes, 3 tags) |
| 4 | `cargo-horizon-mod build` + `check --json` | Package | PASS (portable `.hmod` & `libstevescarts.so` built; 0 upstream binary/lang files in `.hmod`; local package/manifest/bundle/content checks pass; external Modrinth SHA-512 lookup returns not found for CurseForge-only `[[jar]]`) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | Pending wave-level `horizon-launcher native-build` (`tests/headless_spec.json` updated with live `stevescarts` command & `give` assertions) |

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
