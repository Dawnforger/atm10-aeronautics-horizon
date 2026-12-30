# Testing — Structory: Towers (`structory_towers`)

**Mode:** `content` | **Asset policy:** `ARR_USE_JAR` (Stardust Labs License — strict zero-upstream-bytes `[[jar]]` layering; coordinator decision #14)  
**Package:** `dist/structory_towers.hmod` (536 bytes, SHA-256 `a7f0a36384d8f04d3ba58a7ecb5cf13f419a525ab5707a570342a064addfc113`, zero upstream files bundled)  
**External jar layer:** `[[jar]]` `structory_towers 1.0.16` (`sha512: d8a5602b82f4...`), `take = ["data/structory_towers", "data/minecraft"]` (158 passive data files; `data/c/worldgen/structure_icons.json` excluded because Horizon does not read it from mods).  
**Texture Audit:** `applicable: false` (0 declared blocks/items/lang), `texture_score_pct: 100`, `ok: true`, `arr_leaks: 0`.  
**Honest Parity:** **56%** — weighted across structure/worldgen registration & placement (~50% weight × ~91%), loot tables (~45% weight × ~12% due to 37/49 tables / 121/148 containers skipped by Horizon `0342a42`'s strict loot codec AND all 6/6 loading potion tables dropping bare `[Uncraftable Potion]` / `[Splash Uncraftable Potion]`), and functions (~5% weight × 100%).

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust manifest, ARR, hygiene & spec tests (`tests/logic`, 9 tests) + `tools/audit_upstream.py` (1 test) | Unit | **PASS (10/10)** |
| 2 | `tools/build_content.py` (`use-jar` staging + empty `mod/assets` & `mod/data` guard) | Content | **PASS** |
| 3 | `cargo-horizon-mod build` + `check` | Package | **PASS** (`jar structory_towers 1.0.16 (d8a5602b82f4): verified`) |
| 4 | `scaffold/texture_audit.py structory_towers` | Policy/Texture | **PASS** (`tex=100% ok=True blk=0/0 itm=0/0 arr=0`) |
| 5 | `scaffold/headless_test_runner.py` (`tests/headless_spec.json`, 52 steps, `--test-terrain`) | Live | **QUEUED FOR `@verifier`** |
| 6 | Prior real-worldgen headless probe (no `--test-terrain`, seed 42) | Live | **PASS** (15/17 overworld structures located; `place structure structory_towers:lighthouse ~ ~ ~` generated at `-32, 71, 0`) |

## Deep Upstream Audit (`tools/audit_upstream.py`)

Verified directly against `/home/dawn/Desktop/atm10A server files/mods/Structory_Towers_26.1_v1.0.16.jar` (SHA-512 verified):
- **125/125** `data/**/*.json` files parse cleanly.
- **21/21** structures present in `structure_set/*.json` and `#structory_towers:any_tower` (17 overworld, 3 nether, 1 end).
- **31/31** structure `.nbt` files parse cleanly; **148/148** container `LootTable` references exist in the jar; **0** non-vanilla loot item IDs.
- **Loot table split (Horizon `0342a42` codec):**
  - **12/49 working** (`27/148` containers = **18.2%**): `basic/{forager,nomad,ocean_pillar,small_firetower}_basic`, `top/ocean_pillar_top`, `horse_equipment`, `potions`, `potions/{bad_omen,darkness,death,eternal_glowing,heroism}`.
  - **37/49 skipped** (`121/148` containers = **81.8%**): 45 shorthand `{"min": X, "max": Y}` dicts lacking `"type": "minecraft:uniform"` (43× `rolls`, 1× `bonus_rolls` in `basic/pillager_basic.json`, 1× malformed `toadstool.json` `pools[1].rolls = {"min":{"min":4,"max":8},"max":0}`). Only `ocean_pillar.nbt` has 100% working loot; **19/23** loot-bearing structure NBTs have 0% working loot.
- **4 integer `bonus_rolls` anomalies:** `basic/{forager,nomad,small_firetower}_basic` (`rolls=3-4, bonus_rolls=5-6`) and `top/sacred_temple_top` (`rolls=3, bonus_rolls=5`). At luck 0 they roll normally; with luck > 0 they would add 5–6 bonus rolls per luck point.
- **6 ignored `pack.mcmeta` overlays:**
  - `1-21-5-overlay`: 4 potion tables (`darkness`, `death`, `eternal_glowing`, `heroism`) migrate `minecraft:hide_additional_tooltip` → `minecraft:tooltip_display`.
  - `1-21-11-overlay`: `top/ocean_pillar_top.json` (`golden_axe` → `golden_spear`), `structure/ocean_pillar.nbt` (adds `minecraft:zombie_nautilus`).
- **Optional / missing refs:** 3 missing NBTs (`structory_towers:book/pillager_{1,2,3}` in `template_pool/random_pillager_book.json`), 10 optional waystone block entities (6 `waystones:waystone`, 4 `fwaystones:waystone`), 48 `structory:waystone` jigsaw markers (all with vanilla `final_state` fallbacks).
- **Biome tags:** `tags/worldgen/biome/birch_biomes.json` uses unqualified `birch_forest` and `old_growth_birch_forest`; `terralith_forests.json` contains only 6 optional `terralith:*` biomes (0 vanilla).

## Expanded `tests/headless_spec.json` (52 steps)

- **8 structure templates** placed in loaded spawn chunks (`[-24, 35]` X, `[-24, 38]` Z), each checked with both `assert_message` and `assert_block` on an unmistakable solid block:
  - `lighthouse` (`0 70 0` → `3 70 5` `oak_planks`)
  - `farmer_outpost` (`24 70 0` → `26 70 5` `oak_planks`)
  - `small_firetower` (`-24 70 0` → `-20 70 4` `cobblestone`)
  - `ocean_pillar` (`0 70 24` → `0 70 27` `sand`)
  - `fortress_tower` (`0 70 -24` → `0 70 -21` `netherrack`)
  - `end_tower_1` (`24 70 24` → `29 70 29` `end_stone`)
  - `wizard_tower` (`-24 70 -24` → `-20 70 -17` `magenta_terracotta`)
  - `warped_outpost` (`-24 70 24` → `-19 82 29` `polished_blackstone_bricks`)
- **All 12/49 working loot tables** tested via `loot give @s loot structory_towers:<id>` with `assert_message`.
  - Observed live results in Horizon `0342a42` (`headless_result.json` steps 24–47): `basic/forager_basic` (4 items), `basic/nomad_basic` (3 items), `basic/ocean_pillar_basic` (4 items), `basic/small_firetower_basic` (4 items), `top/ocean_pillar_top` (4 items), `horse_equipment` (`1 [Saddle]`), and **all 6/6 potion tables** dropped bare `[Uncraftable Potion]` (`potions`, `potions/bad_omen`, `potions/death`, `potions/heroism`) or `[Splash Uncraftable Potion]` (`potions/darkness`, `potions/eternal_glowing`).
  - **Root cause confirmed:** `potions.json` uses only `minecraft:set_potion` (zero `set_components`/overlay) and `potions/bad_omen.json` uses only `minecraft:set_name` + `minecraft:set_components(minecraft:potion_contents)` (zero `hide_additional_tooltip`/overlay), yet both still dropped bare `[Uncraftable Potion]`. This proves Horizon `0342a42`'s loot evaluator fails to apply `set_potion` / `set_name` / `set_lore` / `set_components(potion_contents)` on potion drops, independent of the ignored `1-21-5-overlay`. `headless_spec.json` pins the exact observed `Uncraftable Potion` / `Splash Uncraftable Potion` strings honestly so future Horizon fixes are caught immediately.
- **`function structory_towers:fix_pillager`** tested with `assert_message`.
- **`forbidden_log_patterns`** extended to reject ANY skipped file in `worldgen/`, `structure/`, `tags/`, `function/`, or the 12 working loot tables while leaving the 37 Horizon-skipped shorthand-`rolls` tables honestly visible in `log_tail`.
