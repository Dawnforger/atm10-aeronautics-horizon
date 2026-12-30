# Testing — moogs_soaring_structures

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **8/8 passed** (`0.00s`) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | N/A (content-only mod, 0 classes) |
| 3 | `cargo-horizon-mod build` + `check` | Package | **passed** (`75631` bytes, SHA-256 `ebb890e357b1ede1e21e12371abff1d059cba8c4c20cd9f1a23d29c2fc86e6b3`, `jar mss 2.2.0 (1460cbb932e8): verified`) |
| 4 | Static texture & ARR leak audit (`texture_audit.py`) | Static | **100% `ok=True`** (`blk=0/0`, `itm=0/0`, `arr=0`, `mod_asset_file_count=0`) |
| 5 | Real-overworld probe (seed `42`, without `--test-terrain`) | Live | **passed** (`place jigsaw` + 4 `place structure` + 4 `locate structure`, `0` warnings/errors) |
| 6 | Headless `wave_verify.py` (`tests/headless_spec.json`) | Live | **pending `@verifier`** (40 steps: 7 templates, 12 loot tables incl. all 8 overrides + deterministic `Dropped 1 [Trial Key]`) |

## Audit Fixes Applied This Pass
1. **Fixed `mod/horizon-mod.toml` ARR/test regression:** removed stale `"assets/mss"` from `[[jar]].take` (which had caused `tests/logic::manifest_uses_arr_jar_layer_without_assets` to fail and pulled ModMenu-only lang keys into `texture_audit.json`).
2. **Fixed unspawnable `mss:muddy_water_hole`:** upstream `data/mss/tags/worldgen/biome/has_structure/swampy_biomes.json` only listed optional `byg:*` biomes and `#c:is_swamp`. Stock Horizon 26.4.1 has zero `c:*` tags, so `#mss:has_structure/swampy_biomes` resolved to **0 vanilla biomes**. `tools/build_content.py` now writes a minimal override preserving all upstream entries and adding `minecraft:swamp` and `minecraft:mangrove_swamp`. (All 14 other MSS biome tags already resolve to 1–57 vanilla biomes.)
3. **Verified full upstream NBT/registry parity (131 `.nbt` files):**
   - 0 unknown entities, 0 missing jigsaw target pools, 0 missing `mss:` loot tables referenced by NBTs.
   - All 128 loot items, 15 spawner/trial_spawner entity types, and 7 potion IDs exist in Horizon 26.4.1.
   - 14 NBTs containing deprecated `minecraft:chain` are strictly unused legacy `1_21_0/`/`1_21_4/`/`1_21_5/` files; all 8 pools with `1_21_9/` overrides resolve to `mss:1_21_9/*` (using `minecraft:iron_chain`).
   - Verified `mss:arena` jigsaw pool graph has **max depth 4**, so clamping `size: 30 -> 20` for Horizon's `Codec.intRange(0, 20)` truncates zero rooms.
   - Verified `jungle.json` (`salt: 99858741885`) and `mushroom.json` (`salt: 99854632187`) work cleanly in live Horizon `locate structure` and `place structure`.
4. **Updated `README.md` and `NOTICE`** with real upstream metadata (`FinnDog`, `Phantax`, `LGPL-3.0`, CurseForge URL).
5. **Expanded `tests/logic/src/lib.rs` (5 → 8 tests)** and **`tests/headless_spec.json` (40 steps)**:
   - On `--test-terrain`, **even vanilla** `place jigsaw minecraft:village/plains/town_centers minecraft:bottom 1 ~ ~20 ~` returns `"An unexpected error occurred while trying to execute that command"` (same as `place structure`). Removed `place jigsaw` from `--test-terrain` `headless_spec.json` and replaced it with `place template mss:1_21_0/arena/arena_13` (7 templates total, each with `assert_message`), plus `assert_message` `"Dropped"` after every single one of the 12 `loot give` commands (and deterministic `"Dropped 1 [Trial Key]"` for `mss:arena/trial_spawner/key`).
   - Forbidden log pattern added for `minecraft:chain[^a-z_]`.

## Live Real-Overworld Probe (Seed `42`, Without `--test-terrain`, 0 Warnings/Errors)
- `place jigsaw mss:arena/13_side_pool minecraft:empty 1 ~ ~100 ~` → `Generated jigsaw at -32, 171, 0` (exercises all 3 converted `mss:spawners/arena` processors: `horizon:spawner_mobs`, trial spawner `horizon:edit`, vault `horizon:edit`)
- `place structure mss:muddy_water_hole ~ ~ ~` → `Generated structure "mss:muddy_water_hole" at -32, 71, 0`
- `place structure mss:jungle ~ ~ ~` → `Generated structure "mss:jungle" at -32, 71, 0`
- `place structure mss:mushroom ~ ~ ~` → `Generated structure "mss:mushroom" at -32, 71, 0`
- `locate structure mss:muddy_water_hole` → `The nearest mss:muddy_water_hole is at [-20192, ~, 11520] (23219 blocks away)`
- `locate structure mss:jungle` → `The nearest mss:jungle is at [-960, ~, 2816] (2964 blocks away)`
- `locate structure mss:mushroom` → `The nearest mss:mushroom is at [8400, ~, -6448] (10614 blocks away)`
- `locate structure mss:arena` → `The nearest mss:arena is at [-2576, ~, 1040] (2748 blocks away)`

## Conversions Performed (`tools/build_content.py`)
Strict **`ARR_USE_JAR`** compliance: `mod/assets/` is empty and `[[jar]].take` excludes `assets/mss`. Layers `data/mss/structure` (131 `.nbt`), 20 unmodified `data/mss/loot_table`, 14 unmodified `data/mss/tags/worldgen`, and `data/mss/trial_spawner` (2 configs) from the player's local jar.
- **`worldgen/structure/` (35 files):** `moogs_structures_generic_jigsaw_structure` → `minecraft:jigsaw` + `horizon:enhanced_terrain_adaptation`; stripped `cannot_spawn_in_liquid`; clamped `arena.json` `size: 30 -> 20`.
- **`worldgen/structure_set/` (28 files):** `advanced_random_spread` → `minecraft:random_spread` (`MOOGS_SPACING = 1.65`) + `horizon:min_distance_from_world_origin`.
- **`worldgen/template_pool/` (94 files):** `versioned_single_pool_element` → `minecraft:single_pool_element`; stripped `locations` map after verifying all target NBTs exist.
- **`worldgen/processor_list/` (22 files):** `spawner_randomizing_processor` → `horizon:spawner_mobs`; `trial_spawner_randomizing_processor` → 12 `horizon:edit` rules; `vault_randomizing_processor` → 32 `horizon:edit` rules.
- **`loot_table/` (8 overrides):** explicit `"type": "minecraft:uniform"` on shorthand `{"min": ..., "max": ...}` providers.
- **`tags/worldgen/biome/has_structure/swampy_biomes.json` (1 override):** adds `minecraft:swamp` and `minecraft:mangrove_swamp` alongside upstream optional entries.

## Known Gaps
- `mss:arena` `size` clamped `30 -> 20` due to Horizon `0342a42`'s `Codec.intRange(0, 20)` check (zero structural loss; max arena jigsaw depth is 4).
- Upstream jar declares `LGPL-3.0`, while port stays strictly `ARR_USE_JAR` (excludes `assets/mss/` and `data/mss/moogs_structures/replace_vanilla.json`).
- `tests/headless_spec.json` runs on `--test-terrain` where Horizon rejects both vanilla and modded `place jigsaw` / `place structure`; real-overworld verification above proves they work cleanly without `--test-terrain`.
