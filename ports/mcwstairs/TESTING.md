# Testing: Macaw's Stairs and Balconies (`mcwstairs`)

## Status
- **Mode:** `native`
- **Asset Policy:** `ARR_USE_JAR` (zero upstream textures/models/sounds/lang files in `mod/` or `.hmod`)
- **Build Target:** Horizon Nightly `nightly-2026-12-25-0342a42` (MC 26.4.1)
- **Check Pipeline:** PASS (`bash ports/mcwstairs/check.sh`, 0 compiler warnings)
- **Headless Live Probe:** `pending_native_build` (awaiting orchestrator wave-level `horizon-launcher native-build`)

## Verification Summary
1. **Logic unit tests (`tests/logic`):** 10/10 passed
   - Full 224-block inventory (28 materials × 8 families, 80 wood / 144 stone, unique valid IDs, `lookup_block` round-trip)
   - Wood vs stone properties (`hardness=2.0`, `explosion_resistance=2.3`, `burn_time=300` for wood, `requires_tool` for stone, real sound block IDs `minecraft:oak_planks` / `minecraft:stone`)
   - `Facing::from_yaw` and `opposite` / `parse` round-trips
   - `RailingStyle` cycling (`classic -> harp -> smooth -> classic`)
   - `BalconySides` placement refusal on balcony, side addition, duplicate rejection, and drop counts (`1..=4`)
   - `BalconyRailing` outline & collision boxes valid across all 16 side bitmasks
   - `StairRailing` placement snapping for all 4 neighbor facings + non-facing fallback
   - `StairRailing` outline & collision shape slot mapping matching bytecode `StairRailing$1`
   - All 5 stair families (`terrace`, `skyline`, `compact`, `bulk`, `loft`) + `StairPlatform` box validity
   - Tooltip keys (`mcwstairs.balcony.desc`, `mcwstairs.railing.desc`, `mcwstairs.platform.desc`) and ID matchers
2. **FakeHost SDK tests (`mod/src/lib.rs`):** 8/8 passed
   - Clean registration via `testing::with_mods` + `FakeHost`
   - Declaration verification for all 224 blocks (80 wood w/ `minecraft:cooking_fuel`, 144 stone w/ `requires_tool`, shapes, collisions, real sound block IDs)
   - `minecraft:cooking_fuel` compound tag (`burn_time = 300`) check
   - State property & shape table counts for balcony (5 props, 16 shape entries), railing (3 props, 8 entries), stairs (1 prop, 4 entries), platform (0 props, default slab box)
   - `Hooks::register_commands` declares 2 commands (`mcwstairs info`, `mcwstairs block <block:id>`)
   - Material/family invariant round-trip across all 224 specs
   - Tooltip key/color checks
3. **Content & `ARR_USE_JAR` build (`tools/build_content.py`):** PASS
   - `[[jar]]` wired with SHA-512 `51533899b5e6...` and 6 `--take` prefixes (`assets/mcwstairs`, `data/mcwstairs/recipe`, `data/mcwstairs/loot_table`, `data/mcwstairs/tags`, `data/mcwstairs/advancement`, `data/minecraft/tags`)
   - Generated 224 clean-room MC 26.4.1 `assets/mcwstairs/items/<id>.json` item model definitions
   - Generated clean-room `data/mcwstairs/horizon/creative_tab/mcwstairs.json` (224 items in exact `TabInit` order)
   - `.hmod` audit confirmed **0** upstream textures/models/blockstates/lang/sounds entries
4. **Package & check (`cargo-horizon-mod build` + `check`):** PASS
   - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/mcwstairs.hmod` (84,511 bytes, SHA-256 `9027d0e5a7631a3be71d8fb30e3d8eb39502f3e6a8bf7d59260d1ba3f6186a80`)
   - `jar mcwstairs 1.0.2 (51533899b5e6): verified`
   - `Nightly compatibility: portable`

## Prepared Headless Spec
[tests/headless_spec.json](tests/headless_spec.json) exercises:
- `mcwstairs info` -> asserts `"224 blocks"`
- `mcwstairs block mcwstairs:oak_terrace_stairs` -> asserts `"burn_time=Some(300)"`
- `give @s mcwstairs:oak_balcony 4`
- `setblock` + `assert_block` for `mcwstairs:oak_terrace_stairs[facing=east]`, `mcwstairs:stone_brick_railing[facing=north,toggle=true,style=harp]`, and `mcwstairs:quartz_platform`
- Forbidden log patterns checking clean load with zero panics or declaration refusals
