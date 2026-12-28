# Testing — Structory: Towers (`structory_towers`)

**Mode:** `content` | **Asset policy:** `ARR_USE_JAR` (Stardust Labs License)  
**Package:** `dist/structory_towers.hmod` (536 bytes, SHA-256 `a7f0a36384d8f04d3ba58a7ecb5cf13f419a525ab5707a570342a064addfc113`, zero upstream files bundled)  
**External jar layer:** `[[jar]]` `structory_towers 1.0.16` (`sha512: d8a5602b82f4...`), `take = ["data/structory_towers", "data/minecraft"]` (158 passive data files; `data/c/worldgen/structure_icons.json` excluded because Horizon does not read it from mods).

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust manifest & ARR compliance tests (`tests/logic`) | Unit | **PASS (5/5)** |
| 2 | `tools/build_content.py` (`use-jar` staging + empty `mod/assets`/`mod/data` guard) | Content | **PASS** |
| 3 | `cargo-horizon-mod build` + `check` | Package | **PASS** (`jar structory_towers 1.0.16 (d8a5602b82f4): verified`) |
| 4 | `scaffold/headless_test_runner.py` (`tests/headless_spec.json`, `--test-terrain`) | Live | **PASS (13/13 steps + wait-ready, 0 forbidden log hits, 5.94s)** |
| 5 | Real-worldgen headless probe (no `--test-terrain`, seed 42) | Live | **PASS** (15/17 overworld structures located; `place structure structory_towers:lighthouse ~ ~ ~` generated at `-32, 71, 0`) |

## Verified Live Checks

### `headless_test_runner.py` (`tests/headless_spec.json`)
- `place template structory_towers:lighthouse 0 70 0` → `Loaded template "structory_towers:lighthouse" at 0, 70, 0`
- `place template structory_towers:farmer_outpost 40 70 0` → `Loaded template "structory_towers:farmer_outpost" at 40, 70, 0`
- `loot give @s loot structory_towers:top/ocean_pillar_top` → `Dropped 4 items`
- `loot give @s loot structory_towers:basic/forager_basic` → `Dropped 4 items`
- `loot give @s loot structory_towers:potions/darkness` → `Dropped 1 [Splash Uncraftable Potion]`
- `function structory_towers:fix_pillager` → `Running function structory_towers:fix_pillager`
- `say headless_probe_structory_towers` → `[Player83355] headless_probe_structory_towers`

### Real-Worldgen Probe (seed 42, normal terrain)
- `place structure structory_towers:lighthouse ~ ~ ~` → `Generated structure "structory_towers:lighthouse" at -32, 71, 0`
- Located 15/17 overworld structures (`ancient_temple`, `engineer_tower`, `farmer_outpost`, `foraging_outpost`, `great_toadstool`, `lighthouse`, `mirage_outpost`, `nomad_outpost`, `ocean_pillar`, `overgrown_mangrove`, `pillager_lookout`, `quarter_outpost`, `sacred_relic_temple`, `taiga_outpost`, `warped_greatsword`).
- Not located from overworld: `wizard_tower` (requires optional Terralith biomes), `small_firetower` (not found nearby on seed 42; `birch_biomes.json` uses unqualified biome ids), `end/end_tower` (End), `nether/{fortress_tower,strange_outpost,warped_outpost}` (Nether).

## Known Gaps (Horizon `0342a42` / Upstream Jar)

1. **37/49 loot tables skipped by Horizon's strict loot codec:** Horizon logs `No key type in minecraft:context_int_provider_type` / `context_float_provider_type` for shorthand `{"min": X, "max": Y}` `rolls`/`bonus_rolls` without `"type": "minecraft:uniform"` (and `toadstool.json` `pools[1].rolls` has malformed upstream `{"max":0,"min":{"max":8,"min":4}}`). Only 12/49 loot tables load cleanly (`basic/{forager,nomad,ocean_pillar,small_firetower}_basic`, `top/ocean_pillar_top`, `horse_equipment`, `potions`, `potions/{bad_omen,darkness,death,eternal_glowing,heroism}`). Under `ARR_USE_JAR` / Stardust Labs License, patched upstream loot tables cannot be bundled inside the `.hmod`.
2. **`[[jar]]` ignores `pack.mcmeta` overlays (6 files):** `1-21-5-overlay` updates 4 potion tables from `minecraft:hide_additional_tooltip` to `minecraft:tooltip_display` (base files still load and drop potions); `1-21-11-overlay` swaps `golden_axe` → `golden_spear` in `ocean_pillar_top.json` and adds `zombie_nautilus` to `ocean_pillar.nbt`.
3. **`#structory_towers:any_tower` tag not visible to `/locate`:** Horizon's `tag_exists()` in `commands/mod.rs` checks only `options.resources` and world datapacks (`fns.store.files`), not `[[jar]]` layers. Direct `/locate structure structory_towers:<id>` works.
4. **Upstream optional/missing refs:** `template_pool/random_pillager_book.json` references missing `structory_towers:book/pillager_{1,2,3}`; structure NBTs reference optional `structory:waystone` / `waystones:*` / `fwaystones:*`.
5. **Excluded file:** `data/c/worldgen/structure_icons.json` excluded from `take` because Horizon does not read it from mods.
