# Testing: Macaw's Stairs and Balconies (`mcwstairs`)

## Status
- **Mode:** `native`
- **Asset Policy:** `ARR_USE_JAR` (zero upstream textures/models/sounds/lang files in `mod/` or `.hmod`; 0 byte-identical leaks vs upstream jar)
- **Declared Blocks:** `224` (80 wood w/ `minecraft:cooking_fuel` 300t, 144 stone w/ `requires_tool=true`; 8 families x 28 materials, declared in Rust `mod/src/lib.rs`)
- **Build Target:** Horizon Nightly `nightly-2026-12-25-0342a42` (MC 26.4.1)
- **Check Pipeline:** PASS (`bash ports/mcwstairs/check.sh`, 0 compiler warnings, exit 0)
- **Headless Live Probe:** `pending_reverify` (expanded `y=100` `tests/headless_spec.json` ready for `@verifier`)

## Deep Audit Fixes Applied (vs `mcw-mcwstairs-1.0.2-mc1.21.1neoforge.jar`)
1. **Fixed ALL 224 recipes broken under Horizon `0342a42` (MC 26.4.1):**
   - Upstream jar recipes (80 `crafting_shaped` + 144 `stonecutting`, 274 ingredient objects) use MC 1.21.1 `{"item": "..."}` objects rejected by Horizon `0342a42` (`invalid ingredient object`).
   - Removed `"data/mcwstairs/recipe"` from `[[jar]] take` and emitted 224 clean-room flat-string MC 26.4.1 recipes in `mod/data/mcwstairs/recipe/<id>.json`, verified 1:1 against the upstream jar (type, pattern, flattened key/ingredient, result ID and count).
2. **Fixed upstream `deepslate.json` advancement typo & 1.21.1 `items` array format:**
   - Removed `"data/mcwstairs/advancement"` from `[[jar]] take` and emitted 23 clean-room MC 26.4.1 advancements in `mod/data/mcwstairs/advancement/recipes/*.json` using flat string `criteria.*.conditions.items[*].items`.
   - Fixed upstream's `mcwstairs:cobbled_deepslate_brick_*` typo to `mcwstairs:cobbled_deepslate_*` (now unlocks 224/224 recipes with 0 duplicates, 0 missing, 0 extra).
3. **Expanded unit & `FakeHost` SDK tests:**
   - `tests/logic`: 14/14 passed (added `Facing::from_yaw` boundary/wrapping, `railing_placement` exact `0.5` boundaries, exact `BalconyRailing`/`StairPlatform` bytecode box constants, and `lookup_block`/`is_valid_id` negative cases).
   - `mod/src/lib.rs`: 9/9 passed (added `commands_report_info_wood_stone_unknown_and_pass_unrelated` exercising `Hooks::run_mod_command` for `info`, `Id` arg, `String` arg, unknown block, and `Flow::Continue`).
4. **Hardened `tests/headless_spec.json` (open-air `y=100`):**
   - Moved all `setblock`/`assert_block` steps to open-air `y=100`.
   - Places and asserts all 8 families (`oak_terrace_stairs`, `spruce_skyline_stairs`, `birch_compact_stairs`, `crimson_bulk_stairs`, `dark_oak_loft_stairs`, `oak_balcony`, `stone_brick_railing`, `quartz_platform`) plus `cobbled_deepslate_terrace_stairs`.
   - Exercises `mcwstairs info`, `mcwstairs block` (wood, stone, unknown), `give` + `assert_inventory`, and immediate `loot give @s mine` + `assert_inventory` on `oak_terrace_stairs` and `quartz_platform` (with `minecraft:iron_pickaxe`).
   - Added forbidden log patterns for `invalid data file.*mcwstairs`, `recipe data/mcwstairs/`, `recipes: invalid ingredient`, and `using the missing texture for mcwstairs:`.

## Verification Summary
1. **Logic unit tests (`tests/logic`):** 14/14 passed
2. **FakeHost SDK tests (`mod/src/lib.rs`):** 9/9 passed (`features = ["testing"]` in `[dev-dependencies]` only)
3. **Content & `ARR_USE_JAR` build (`tools/build_content.py`):** PASS
   - `[[jar]]` wired with SHA-512 `51533899b5e6...` and 4 `take` prefixes (`assets/mcwstairs`, `data/mcwstairs/loot_table`, `data/mcwstairs/tags`, `data/minecraft/tags`)
   - 224 clean-room `assets/mcwstairs/items/<id>.json`, 1 creative tab (`224` items), 224 flat-string MC 26.4.1 recipes, 23 advancements (`224/224` unlocked)
   - Static jar asset audit: 420/420 blockstate-referenced models + 224/224 item models resolved (`broken=0`), 49/49 referenced `minecraft:block/*` textures present in Horizon `0342a42`, 0 custom loaders, 0 missing lang keys, 196/196 simple self-drop loot tables, 10/10 valid tags (80 axe, 144 pickaxe)
   - `.hmod` byte-identical leak check vs upstream jar: **0** leaks
4. **Package & check (`cargo-horizon-mod build` + `check`):** PASS
   - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/mcwstairs.hmod` (163,636 bytes, 479 entries, SHA-256 `7aa796156ea0c497cce3a928d360a3bd4e22cd46490dd563aad805b36a0caa8d`)
   - `jar mcwstairs 1.0.2 (51533899b5e6): verified`
   - `Nightly compatibility: portable`
5. **`texture_audit.py mcwstairs`:**
   - `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` (blocks are declared in Rust `mod/src/lib.rs`, so `texture_audit.py` reports `0/0`; actual declared count is **224**)
