# Testing: Mob Grinding Utils (`mob_grinding_utils`)

## Asset Policy (`ARR_USE_JAR`)
- Zero upstream textures, models, sounds, or lang files are copied into `mod/assets/` or `.hmod`.
- `mod/horizon-mod.toml` declares a verified `[[jar]]` layer (`take = ["assets/mob_grinding_utils"]`) pinned to `mob_grinding_utils-1.1.10+mc1.21.1.jar` (`sha512: c26927f18957...`) via `https://mediafilez.forgecdn.net/files/6804/869/mob_grinding_utils-1.1.10%2Bmc1.21.1.jar`.
- Verified `.hmod` audit: 46 `assets/` entries, all minimal 26.4.1 `assets/mob_grinding_utils/items/<id>.json` bindings (0 non-binding upstream files); 122 `data/` entries under `['c', 'minecraft', 'mob_grinding_utils']`.

## Verification Run (`bash ports/mob_grinding_utils/check.sh`)
- **Result:** PASS (exit code 0)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/mob_grinding_utils.hmod` (82,882 bytes, SHA-256 `4ecb1d6470810a96786bc312077885ea948872885d82c47fb82fd7ecfd7ee71e`)
- **Native compatibility:** `portable` (Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)
- **Jar verification:** `jar mob_grinding_utils 1.1.10+mc1.21.1 (c26927f18957): verified`

### 1. Pure-Rust Logic Tests (`tests/logic/`)
- **8 passed, 0 failed:**
  - `registry_counts_match_source_jar` (20 blocks, 26 items, valid IDs, `is_mgu_block`)
  - `xp_math_matches_vanilla_sink_tank_curves` (level curves, 20 mB/XP, Jelly Baby 50 XP & shift-eat stack math, Solid XP Block 450 XP)
  - `fluid_tank_fill_drain_and_bottle_logic` (32k / 1024k / 16k capacities, 200 mB Experience Bottle fill, overflow XP leftover)
  - `fan_push_aabb_and_upgrade_caps` (5-block base range, speed/width/height caps at 10, AABB bounds, push vector)
  - `saw_upgrade_formulas_and_beheading_table` (Sharpness/Smite/Arthropod/Fire/Looting/Beheading caps at 10, 5 vanilla beheading recipes)
  - `hopper_tap_solidifier_and_spawner_state_machines` (radius 3.5+, side mode cycling, 20 mB/tick tap pour, 100-tick solidifier speed scaling, spawner radius & tick cycle)
  - `dirt_spawners_swabbing_eggs_inhibitor_and_mufflers` (light thresholds, density cap 5, 5×5 egg patch, `no_swab` wither/dragon block, 8m inhibitor, 16m mufflers)
  - `facing_helpers_are_consistent`

### 2. Horizon `FakeHost` SDK Tests (`mod/src/lib.rs`)
- **3 passed, 0 failed (0 warnings):**
  - `registers_commands_and_handles_mgu_queries_on_fake_host` (`/mgu info`, `stats`, `xp 500`, `fill_tank`, `tank`, `behead`)
  - `ender_inhibitor_and_muffler_state_integration`
  - `commands_use_typed_horizon_placeholders`

### 3. Content Generation (`tools/build_content.py`)
- Generated clean-room Horizon 26.4.1 declarations: 20 blocks (with real block-ID `sounds`, `occludes`, `random_ticks` on dirt blocks), 25 standalone items, 1 fluid (`fluid_xp` with `world.bucket = true`), 1 creative tab, 20 block loot tables, 32 shaped + 9 shapeless recipes, 1 damage type (`spikes`), tags (`minecraft`, `c`, `mob_grinding_utils`), and 46 item-model bindings.

### 4. Headless Live Test Spec (`tests/headless_spec.json`)
- Pending wave-level `horizon-launcher native-build` (per orchestrator rule, workers do not invoke `native-build` directly).
- Spec verifies `/mgu info`, `/mgu xp 500`, `/mgu behead minecraft:wither_skeleton`, `/mgu fill_tank 10 64 10 2000`, and `/mgu tank 10 64 10`.

## Known Gaps
- See `STATUS.json["gaps"]` for the full honest list of Horizon 0342a42 API gaps and unported client/compat features.
