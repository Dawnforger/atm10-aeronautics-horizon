# Testing — Allthemodium

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **10/10 passed** (0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **3/3 passed** (0 warnings) |
| 3 | Content generator (`tools/build_content.py` + `tools/build_assets.py`) | Data / ARR | **OK** — 99 blocks, 4 fluids, 94 items, 176 recipes, 176 advancements, 100 loot tables, 37 tags, 195 creative tab entries, 195 `items/*.json`, 5 clean-room models, 198-texture `blocks.json` atlas (0 upstream bytes bundled) |
| 4 | Texture audit (`scaffold/texture_audit.py allthemodium`) | Asset | **PASS** — `tex=100% ok=True blk=99/99 itm=191/191 furn=0 fb=0 ldr=0(up:9) mtex=0 arr=0` |
| 5 | `cargo-horizon-mod build` + `check` | Package | **OK** — `dist/allthemodium.hmod` (329,553 B, 896 entries, SHA-256 `9427a722b0311b47ac5667b70c0da3072168182761feab78917622a75f300a10`, portable native, `jar allthemodium 3.2.1 (836967c2e535): verified`) |
| 6 | Headless `horizon-client --headless --control` | Live | **pending** — expanded `tests/headless_spec.json` ready for `@verifier` (`wave_verify.py` + `visual_block_check.py`) |

## Fixes Applied in Wave 4 Deep Audit
- **Creative-tab missing textures (`itm=188/191 -> 191/191`, `ok=False -> True`)**:
  - Added clean-room `tools/build_assets.py` generating all **195** MC 26.x `assets/allthemodium/items/*.json` definitions (fixing the 3 missing `crushed_allthemodium`, `crushed_vibranium`, `crushed_unobtainium` items by reusing `raw_*` jar sprites via clean-room models).
  - Replaced `overrides` pointers on `allthemodium_bow` and `unobtainium_crossbow` with MC 26.x `condition`/`range_dispatch`/`select` definitions.
  - Added clean-room 2D GUI models (`alloy_trident_gui`, `vibranium_shield_gui`) + `display_context` dispatch (upstream `entity/trident` and `item/handshield` parents are absent in 26.x).
  - Mapped all 7 `neoforge:fluid_container` buckets to vanilla bucket models (`lava_bucket` / `powder_snow_bucket`).
  - Added clean-room `assets/minecraft/atlases/blocks.json` listing all **198** reachable `allthemodium:*` jar textures as explicit `single` sources.
  - Removed `assets/minecraft/atlases` from `[[jar]]` `take` (upstream `armor_trims.json` targets pre-26.x trim layout).
- **Bookshelf blockstate mismatch**: Added `state_properties.axis` (`x`, `y`, `z`, default `y`) to `ancient_bookshelf`, `demonic_bookshelf`, and `soul_bookshelf` so they match upstream jar blockstates with zero silent fallback cubes.
- **Double-scaled magic damage bug (`mod/src/lib.rs`)**: Extracted `apply_damage_pre()` and stopped re-multiplying `new_damage` in `living_damage_pre` (it was squaring `chestplate_magic_multiplier()` after `living_incoming_damage`'s `scale_original`). Verified with FakeHost test (`100 -> 10.0`, not `1.0`).
- **Fluids**: Added `"light_level": 15` to `soul_lava`, `molten_allthemodium`, `molten_vibranium`, and `molten_unobtainium`.
- **Loot tables**: Upgraded all 5 ores to MC 26.4.1 Silk Touch (`minecraft:tool/can_silk_touch`) + Fortune (`minecraft:apply_bonus` `ore_drops`) + `explosion_decay`; added `ancient_cavevines` (`ancient_soulberries`) and `ancient_cavevines_plant` (empty pool).
- **Recipes (81 -> 176)**: Fixed `allthemodium_apple` and `allthemodium_carrot` from 4-nugget cross to upstream 8-nugget ring; imported all valid standalone upstream `minecraft:*` recipes (gears, plates, rods, brushes, ore smelting/blasting, smithing maces, smithing template duplication, piglich heart uncrafting, full ancient/demonic/soul crafting + stonecutting), flattened to MC 26.4.1 string format with zero unresolved `#c:` or foreign item tags.
- **Advancements (0 -> 176)**: Added MC 26.4.1 recipe-unlock advancements (`"recipes"` plural, flat `"items"`).
- **Tags (13 -> 37)**: Expanded `data/minecraft/tags/block/` (`climbable`, `dirt`, `leaves`, `logs`, `planks`, `fences`, `fence_gates`, `doors`, `trapdoors`, `slabs`, `stairs`, `walls`, `saplings`) and `data/minecraft/tags/item/` (`head_armor`, `chest_armor`, `leg_armor`, `foot_armor`, `trimmable_armor`, `piglin_safe_armor`, `swords`, `pickaxes`, `axes`, `shovels`, `hoes`), all with `"replace": false` and concrete `allthemodium:*` IDs only.

## ARR Compliance Audit
- Upstream textures/models/sounds/blockstates/lang copied into `mod/assets/` or `.hmod`: **0 files** (`arr_leaks.count = 0`).
- Clean-room JSON files in `mod/assets/`: 195 `items/*.json` + 5 tiny `models/item/*.json` + 1 `minecraft/atlases/blocks.json`.
- External `[[jar]]` layer: `allthemodium 3.2.1` SHA-512 `836967c2e535...`, `take = ["assets/allthemodium"]` (verified by `cargo-horizon-mod check`).
- `data/` namespaces inside `dist/allthemodium.hmod`: `allthemodium`, `minecraft` only.
