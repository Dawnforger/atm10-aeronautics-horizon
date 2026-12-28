# Testing — moogs_soaring_structures

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **5/5 passed** (`0.00s`) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | N/A (content-only mod, 0 classes) |
| 3 | `cargo-horizon-mod build` + `check` | Package | **passed** (`75274` bytes, SHA-256 `ce17175d38c93d86dd0b74cc05c283f46051cc04f33ae7510977c0f8528b20ef`, `jar mss 2.2.0 (1460cbb932e8): verified`) |
| 4 | Headless `horizon-client --headless --control` smoke (`headless_test_runner.py`) | Live | **passed** (`11/11` steps, `0` log errors, `7.07s`, `45 pack files`) |
| 5 | Real default-overworld worldgen probe (without `--test-terrain`) | Live | **passed** (`place structure` & `locate structure` succeeded with `0` warnings/errors) |

## Conversions Performed (`tools/build_content.py`)

Strict **`ARR_USE_JAR`** compliance: `mod/assets/` is empty, and `data/mss/structure` (131 `.nbt` files), 20 unmodified `data/mss/loot_table` files, `data/mss/tags/worldgen` (15 biome tags), and `data/mss/trial_spawner` (2 configs) load passively from the player's local jar via `[[jar]]` in `mod/horizon-mod.toml`.

Normalized overrides written to `mod/data/mss/` (matching Horizon's `horizon-port-pack` rules):
- **`worldgen/structure/` (35 files):** `moogs_structures:moogs_structures_generic_jigsaw_structure` → `minecraft:jigsaw` + `horizon:enhanced_terrain_adaptation`; removed `cannot_spawn_in_liquid` (all were `false` or absent); clamped `arena.json` `size` from `30` to `20`.
- **`worldgen/structure_set/` (28 files):** `moogs_structures:advanced_random_spread` → `minecraft:random_spread` with `MOOGS_SPACING = 1.65` (half-away-from-zero rounding matching Rust `f64::round()`) and `min_distance_from_world_origin` → `horizon:min_distance_from_world_origin`.
- **`worldgen/template_pool/` (94 files):** `moogs_structures:versioned_single_pool_element` → `minecraft:single_pool_element`; stripped `locations` map after verifying all 94 `location` targets exist in the jar.
- **`worldgen/processor_list/` (22 files):**
  - `moogs_structures:spawner_randomizing_processor` → `horizon:spawner_mobs`
  - `moogs_structures:trial_spawner_randomizing_processor` → `minecraft:rule` with `horizon:edit` across 12 `(trial_spawner_state, ominous)` states
  - `moogs_structures:vault_randomizing_processor` → `minecraft:rule` with `horizon:edit` across 32 `(facing, vault_state, ominous)` states
- **`loot_table/` (8 overrides):** added explicit `"type": "minecraft:uniform"` to shorthand `{"min": ..., "max": ...}` providers (`arena_amethyst_cove`, `arena_dungeon_chest`, `arena_mossy_hallway_chest`, `general` had been rejected by Horizon on load; `abandoned`, `empty`, `houses_rare`, `houses_uncommon` had shorthand `count` providers).

## Live Verification Details

1. **`headless_test_runner.py` (`tests/headless_result.json`):**
   - `place template mss:1_21_9/castle_tower ~20 ~20 ~` → `Loaded template "mss:1_21_9/castle_tower" at 20, 89, 0`
   - `place template mss:1_21_9/arena/arena_2 ~-20 ~20 ~` → `Loaded template "mss:1_21_9/arena/arena_2" at -20, 89, 0`
   - `loot give @s loot mss:arena_dungeon_chest` → `Dropped 6 items`
   - `loot give @s loot mss:general` → `Dropped 7 items`
   - `loot give @s loot mss:arena_amethyst_cove` → `Dropped 3 items`
   - `loot give @s loot mss:arena_mossy_hallway_chest` → `Dropped 9 items`
   - Zero `invalid data file data/mss/` or `moogs_structures:` lines in log.
2. **Real overworld worldgen probes (isolated temp dir, seed `42`, without `--test-terrain`):**
   - `place structure mss:calcite_house ~ ~ ~` → `Generated structure "mss:calcite_house" at -32, 71, 0`
   - `place structure mss:desert_pyramid ~ ~ ~` → `Generated structure "mss:desert_pyramid" at -32, 71, 0`
   - `place structure mss:castle_tower ~ ~ ~` → `Generated structure "mss:castle_tower" at -32, 71, 0`
   - `place structure mss:large_tower ~ ~ ~` → `Generated structure "mss:large_tower" at -32, 71, 0`
   - `place structure mss:volcano ~ ~ ~` → `Generated structure "mss:volcano" at -32, 71, 0`
   - `place structure mss:arena ~ ~ ~` → `Generated structure "mss:arena" at -32, 71, 0` (after `size: 30 -> 20` clamp!)
   - `place jigsaw mss:arena/13_side_pool minecraft:empty 1 ~ ~100 ~` → `Generated jigsaw at -32, 171, 0` (exercises all 3 converted `mss:spawners/arena` processors)
   - `locate structure mss:calcite_house` → `[-832, ~, 1040] (1312 blocks away)`
   - `locate structure mss:arena` → `[-2576, ~, 1040] (2748 blocks away)`

## Known Gaps
- `mss:arena` jigsaw depth `size` clamped from `30` to `20` due to Horizon `0342a42`'s `jigsaw_in_range(0..=20)` check (`start.rs:344-365`).
- Upstream jar metadata lists `LGPL-3.0`; port stays strictly `ARR_USE_JAR` (no upstream `assets/mss/` icon or ModMenu lang keys copied or layered).
- Foreign biome references (`byg:*`, `biomesoplenty:*`, `#c:*`) in `tags/worldgen/biome/has_structure/*.json` are marked `"required": false` and skipped when absent.
- Unused `moogs_structures` namespace was removed from `mod/horizon-mod.toml` (`namespaces = ["mss"]`) to avoid namespace collisions with other Moog's mods.
