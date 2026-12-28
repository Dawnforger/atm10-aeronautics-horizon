# Testing Report: `moogs_voyager_structures`

- **Horizon Pin:** `nightly-2026-12-25-0342a42` (`0342a42`, MC `26.4.1`)
- **Mode:** `content` (`ARR_USE_JAR`, `[[jar]]` wired to `MoogsVoyagerStructures-universal-1.21-5.1.3.jar`)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/moogs_voyager_structures.hmod` (197,707 bytes, SHA-256 `bc7926402f499e70d963ca280a17e1a1728ecbccb367ff74088086e91271efd4`)
- **Parity Estimate:** `95%`

## Automated Checks

### 1. `check.sh` (Content Build + Logic Tests + Pack & Check)
- Command: `bash ports/moogs_voyager_structures/check.sh`
- Result: **PASS** (exit 0)
- Content converted by `tools/build_content.py`:
  - `worldgen/structure`: 130 (`moogs_structures:moogs_structures_generic_{,nether_}jigsaw_structure` -> `minecraft:jigsaw` + `horizon:start_checks` + `horizon:piece_limited` + `horizon:enhanced_terrain_adaptation`)
  - `worldgen/structure_set`: 116 (`moogs_structures:advanced_random_spread` -> `minecraft:random_spread` with `1.65x` spacing/separation + `horizon:min_distance_from_world_origin`)
  - `worldgen/template_pool`: 170 (`moogs_structures:versioned_single_pool_element` -> `minecraft:single_pool_element`, keeping latest `location`)
  - `worldgen/processor_list`: 13 (`minecraft:rule` `Name`/`Properties` -> `id`/`properties`, 8 `moogs_structures:spawner_randomizing_processor` -> `horizon:spawner_mobs`)
  - `loot_table`: 32 (vanilla items only; 1.21.1 `functions`/`function` -> 26.4.1 `modifier`/`type`, untyped `{min,max}` -> `minecraft:uniform`)
  - `tags/worldgen/biome/c`: 16 clean-room `#mvs:c/*` tags (vanilla 26.4.1 biomes / `#minecraft:*` tags)
- External `[[jar]]` layer (`use-jar`, SHA-512 `80e9e4a6543e...`): `take = ["data/mvs/structure", "data/mvs/tags"]` (355 `.nbt` templates + 4 biome tags; zero `assets/` or `.nbt` files copied into `.hmod`).
- Logic tests (`tests/logic/src/lib.rs`): **5/5 passed**
  - `moogs_spacing_formula_matches_horizon`
  - `arr_use_jar_keeps_assets_and_nbt_out_of_mod`
  - `worldgen_counts_and_horizon_26_4_1_conversion`
  - `clean_room_acacia_log_pile_exact_conversion`
  - `ocean_tower_and_cathedral_special_fields_preserved`

### 2. Official Headless Verification (`headless_test_runner.py`)
- Command: `python3 scaffold/headless_test_runner.py --dev-mod dist/moogs_voyager_structures.hmod --spec ports/moogs_voyager_structures/tests/headless_spec.json --out ports/moogs_voyager_structures/tests/headless_result.json`
- Result: **PASS** (`ok: true`, 6.49s, 0 log errors, 0 forbidden log pattern matches)
- Steps verified live:
  - `locate structure mvs:cathedral` (registered)
  - `locate structure mvs:ocean_tower` (registered)
  - `locate structure mvs:crimson_enchanting_table` (registered)
  - `loot give @s loot mvs:cart` -> `Dropped 10 items`
  - `loot give @s loot mvs:cathedral_rare` -> `Dropped 7 items`
  - `loot give @s loot mvs:jungle_tower` -> `Dropped 4 items` (triggered `[Acquire Hardware]`)

### 3. Exhaustive Live Overworld Checks (Seed 42, No `--test-terrain`)
- `loot tables OK`: **32/32** (0 skipped, 0 errors, zero `invalid data file` warnings in server log)
- `structures registered OK`: **130/130** (`locate structure` recognized every single `mvs:*` structure ID)
- Live Overworld `locate structure`:
  - `mvs:cathedral` -> `[-5424, ~, -2608]` (5989 blocks away)
  - `mvs:acacia_log_pile` -> `[-1216, ~, -1184]` (1674 blocks away)
  - `mvs:ocean_tower` -> `[-640, ~, 1264]` (1402 blocks away)
  - `mvs:well` -> `[-1216, ~, 720]` (1385 blocks away)
- Live Overworld `place structure` (loading `.nbt` templates from `[[jar]]` and running Horizon processors):
  - `mvs:acacia_log_pile` -> `Generated structure "mvs:acacia_log_pile" at -32, 71, 0`
  - `mvs:cathedral` at `-5424, 120, -2608` -> `Generated structure "mvs:cathedral" at -5424, 120, -2608`

## Known Gaps
- `assets/mvs/icon.png` and `assets/mvs/lang/en_us.json` (7 ModMenu/link strings) excluded under `ARR_USE_JAR`.
- No runtime config for the `1.65x` spacing multiplier or `data/mvs/moogs_structures/replace_vanilla.json` metadata.
- `#mvs:c/*` clean-room biome tags include vanilla Minecraft 26.4.1 biomes only.
- Note: upstream jar metadata declares `LGPL-3.0-only`; `ARR_USE_JAR` policy was strictly obeyed regardless.
