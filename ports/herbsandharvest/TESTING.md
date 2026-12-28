# Testing — Mama's Herbs and Harvest (`herbsandharvest`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules & catalog tests (`tests/logic`) | Unit | PASS (13/13, 0 warnings) |
| 2 | Horizon SDK `FakeHost` & NBT/manifest tests (`mod/`) | Integration | PASS (4/4, 0 warnings) |
| 3 | Clean-room procedural content build (`tools/build_content.py`) | Content | PASS (143 blocks, 344 standalone items, 5 tags, 26 recipes, 15 loot tables) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/herbsandharvest.hmod`, 501,959 bytes, portable native-1) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending wave-level `native-build` |

## What Is Verified

- **Catalog uniqueness & validity**: 143 exact blocks (`MHHBlocks`) and 389 total items (344 standalone + 45 block items, zero overlap/duplicates), real vanilla block sound IDs (no sound-group strings), valid stack limits (1..=99).
- **Cheese Cauldron**: Milk combining table matching `MilkUtils.combine`, milk→recipe mapping matching `MilkUtils.getRecipe`, unheated cook-time reset, exact 200-tick `MILK -> CREAM` threshold, exact 400-tick `CURDLING -> CURDS` threshold, rennet, lemon ricotta shortcut (`MIX_CAMEL_SHEEP`), cream skimming, salt wheel output, empty heated cauldron revert to vanilla, comparator signals.
- **Butter Churn**: Cream input, exact 200-tick churning (`0.005`/tick, float-safe threshold), `herbsandharvest:butter` drop, comparator signals.
- **Salt Basin**: Shovel-on-sand carving check, fill/collect water, rain/drip refill rule, `0 -> 1 -> 2 -> 3 + salt` evaporation lifecycle, queued salt item drop on `server_tick`.
- **Cheese Shelf**: 2 input + 2 output slots, raw-only validation, exact 200-tick aging for `raw_cheddar`/`raw_swiss`/`raw_parmesan`/`raw_gouda`.
- **Cheese Wheel**: 8 varieties, soft vs aged flag, 4-wedge slicing.
- **Milking, Crops, Pantry Storage & Commands**: Sheep/goat/camel bucket milking, double-tall crop detection, crop age capping, crop basket fill level, jar 64-item cap, typed command placeholder (`<name:id>`), `/herbsandharvest status|guide|cheese|starter`.
- **NBT Round-Trips**: `CauldronState`, `ChurnState` (IEEE-754 `f32` bit-packed `Tag::Float`), `CheeseShelfState`.

## Notes & Gaps

- `herbsandharvest-1.21.1-24.jar` is All Rights Reserved and CurseForge-only (not indexed on Modrinth by SHA-512), so `cargo-horizon-mod check` rejects `[[jar]]` without `--url`. Zero upstream textures/models/sounds/lang files were copied; `tools/build_content.py` generates 100% clean-room procedural 16×16 textures, models, blockstates, item definitions, and title-cased `en_us.json` from `mod/src/catalog.rs`.
- Headless spec (`tests/headless_spec.json`) is updated with live assertions for `/herbsandharvest status`, `/herbsandharvest cheese parmesan`, `/herbsandharvest guide`, `/give @p herbsandharvest:salt 4`, and `/setblock 0 65 0 herbsandharvest:butter_churn[churning=false]`.
- Wave-level `horizon-launcher native-build` was intentionally **not** run inside this worker per orchestrator instructions.
