# Testing Report: `moogs_voyager_structures`

- **Horizon Pin:** `nightly-2026-12-25-0342a42` (`0342a42`, MC `26.4.1`)
- **Mode:** `content` (`ARR_USE_JAR`, `[[jar]]` wired to `MoogsVoyagerStructures-universal-1.21-5.1.3.jar`)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/moogs_voyager_structures.hmod` (197,715 bytes, SHA-256 `feefacae62d5e80fbda88c44a2128a395cc6093479f0f0d989911908d88e672b`)
- **Parity Estimate:** `96%`

## Audit & Fixes Applied
1. Synced `TAKE_PREFIXES` in `tools/build_content.py` with `mod/horizon-mod.toml` (`["data/mvs/structure", "data/mvs/tags", "assets/mvs"]`) so rebuilding never drops runtime icon/lang jar layering (while keeping `mod/assets/` strictly empty).
2. Replaced stale scaffold boilerplate in `README.md` with accurate upstream metadata (FinnDog / Phantax, `LGPL-3.0-only` upstream declaration, `ARR_USE_JAR` strictly enforced).
3. Deep cross-reference audit against upstream jar & Horizon `26.4.1` resources:
   - `130/130` structures referenced by `116/116` structure sets (0 unused, 0 missing, 0 duplicate salts, all `separation < spacing`, `spacing` in `[20, 185]`).
   - `123` `cannot_spawn_in_liquid: true` structures correctly emit `liquid: "top"` + `no_liquid: true`; `2` explicit `false` (`ocean_tower`, `small_ship`) and `5` absent do not.
   - `170/170` template pools (`226` elements): `0` mismatches against `*-26.3` versioned NBT selections; `0` missing fallbacks, processors, or `.nbt` files; `134` unreferenced `.nbt` files are all legacy versioned templates (`1_21_0`: 92, `1_21_2`: 21, `1_21_4`: 11, `1_21_5`: 9, `1_21_6`: 1).
   - `510/510` distinct blocks across all `221` referenced `.nbt` templates exist in Horizon `26.4.1` (`0` missing, `0` non-vanilla); `16/16` entities vanilla.
   - `31/31` NBT-referenced `mvs:*` loot tables + `5/5` `minecraft:chests/*` loot tables exist (`mvs:floating_islands` is valid/converted but unreferenced upstream).
   - `125/125` distinct items across all `32` loot tables exist in Horizon `26.4.1` (`0` missing, `0` non-vanilla).
   - `13/13` processor lists valid (`8` `horizon:spawner_mobs`, `13` `minecraft:rule` entries, `waterlogging_fix_processor.json` empty upstream too, all rule blocks valid in `26.4.1`).
   - `16/16` clean-room `#mvs:c/*` biome tags reference only valid `26.4.1` biomes / `#minecraft:*` tags; `4/4` jar biome tags (`is_dark_forest`, `primary_wood_type/{cherry,crimson,mangrove}`) layered via `[[jar]]`.
4. Expanded `tests/logic/src/lib.rs` from `5` to `11` pure-std tests covering manifest/SHA-512/ARR/compat-namespace guards, all cross-references across `structure`/`structure_set`/`template_pool`/`processor_list`/`loot_table`/`tags`, and special fields (`ocean_tower`, `cathedral`, `sunzi_gate`, all `3` Nether structures).
5. Upgraded `tests/headless_spec.json` from smoke-style locate/loot checks to `41` steps (`wait-ready` + `40` declarative steps) including `place template` across `1_21_0`/`1_21_5`/`1_21_9` with deterministic `assert_block` checks, `4` `locate` checks, and `10` diverse `loot give` tables.

## Automated Checks

### 1. `check.sh` (Content Build + Logic Tests + Pack & Check)
- Command: `bash ports/moogs_voyager_structures/check.sh`
- Result: **PASS** (exit 0)
- Logic tests (`tests/logic/src/lib.rs`): **11/11 passed** (0.01s)
- `.hmod` check: `jar mvs 5.1.3 (80e9e4a6543e): verified`, `no code: content only, nothing to run`

### 2. Texture Audit (`texture_audit.py`)
- Command: `python3 scaffold/texture_audit.py moogs_voyager_structures`
- Result: `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`
- Visual screenshot check: `n/a` (0 declared blocks).

### 3. Headless Verification (`headless_test_runner.py`)
- Command: `python3 scaffold/headless_test_runner.py --dev-mod dist/moogs_voyager_structures.hmod --spec ports/moogs_voyager_structures/tests/headless_spec.json --out ports/moogs_voyager_structures/tests/headless_result.json`
- Result: **PASS** (`ok: true`, `6.82s`, `41/41` steps, `0` log errors, `0` forbidden log pattern matches)
- Note on `--test-terrain`: `place structure` returns `"An unexpected error occurred while trying to execute that command"` on `--test-terrain` even for vanilla `minecraft:desert_pyramid` and `minecraft:igloo`, so `headless_spec.json` tests `place template` directly from `[[jar]]` inside loaded spawn chunks:
  - `locate structure` registered: `mvs:cathedral`, `mvs:ocean_tower`, `mvs:crimson_enchanting_table`, `mvs:dead_tree_dark_oak`
  - `place template` (`1_21_0`, `1_21_5`, `1_21_9`): `acacia_log_pile` (`assert_block [-20,70,-19]` = `minecraft:coarse_dirt`), `ocean_tower`, `crimson_enchanting_table`, `carts/cart`, `sunzi_gate`, `nether_well` (`assert_block [0,70,-18]` = `minecraft:nether_bricks`, `[1,70,-19]` = `minecraft:red_nether_bricks`), `cathedral/base/bottom`, `jungle_tower/base`, `cartographer_tower/base`
  - `loot give`: `mvs:cart` (6), `mvs:pillager` (8, `set_instrument`), `mvs:cathedral_rare` (7), `mvs:jungle_tower` (4), `mvs:rare` (3, `enchant_with_levels` + `treasure: true`), `mvs:ocean_tower/treasure` (3), `mvs:red_tower/treasure` (3), `mvs:cartographer_tower` (4, `enchant_randomly`), `mvs:swamps` (4), `mvs:empty` (0)

### 4. Prior Exhaustive Live Overworld Checks (Seed 42, No `--test-terrain`)
- `loot tables OK`: **32/32** (0 errors)
- `structures registered OK`: **130/130**
- Live `locate structure`: `mvs:cathedral` `[-5424, ~, -2608]`, `mvs:acacia_log_pile` `[-1216, ~, -1184]`, `mvs:ocean_tower` `[-640, ~, 1264]`, `mvs:well` `[-1216, ~, 720]`
- Live `place structure`: `mvs:acacia_log_pile` and `mvs:cathedral` generated cleanly.

## Known Gaps
- `assets/mvs` (`icon.png`, 7 ModMenu lang keys), 355 `.nbt` templates, and 4 original biome tags are excluded from the `.hmod` under `ARR_USE_JAR` and layered at runtime from the local jar via `[[jar]]`.
- No runtime config for the `1.65x` spacing multiplier or `data/mvs/moogs_structures/replace_vanilla.json`.
- `#mvs:c/*` clean-room biome tags include vanilla Minecraft `26.4.1` biomes only.
- Upstream `structure_set/dead_tree_dark_oak.json` has `salt = 22201927364` (`> i32::MAX`), preserved verbatim (registers cleanly via `locate`).
- 24 `enchant_with_levels` modifiers retain upstream `"treasure": true` alongside `"options": "#minecraft:on_random_loot"` (runs cleanly with 0 errors).
- `mvs:floating_islands` loot table is valid/converted though unreferenced by any upstream `.nbt`.
- Upstream jar metadata declares `LGPL-3.0-only`; `ARR_USE_JAR` policy was strictly obeyed regardless.
