# Testing: Mob Grinding Utils (`mob_grinding_utils`)

## Asset Policy (`ARR_USE_JAR`)
- Zero upstream textures, models, sounds, or lang files are copied into `mod/assets/` or `.hmod`.
- `mod/horizon-mod.toml` declares a verified `[[jar]]` layer (`take = ["assets/mob_grinding_utils"]`) pinned to `mob_grinding_utils-1.1.10+mc1.21.1.jar` (`sha512: c26927f18957...`).
- Clean-room assets added in `mod/assets/`:
  - 4 minimal parent shims (`models/block/{block,cube,cube_all}.json`, `models/item/generated.json`) resolving unqualified vanilla parent refs used inside upstream jar models.
  - 15 clean-room procedural 16×16 RGBA PNGs (`textures/block/mgu_*.png`) registered in `assets/minecraft/atlases/blocks.json`.
  - Clean-room static 3D models/blockstates/item models for the 5 blocks whose upstream blockstate pointed to invisible `block/blank` (`saw`, `tank`, `jumbo_tank`, `tank_sink`, `xpsolidifier`), plus `dreadful_dirt`, `delightful_dirt`, and `spikes`.
  - Clean-room blockstates matching declared Horizon block template properties (`fan` maps `facing=*,triggered=*`; 9 static/no-property blocks use `""` variant).
  - 46 minimal 26.4.1 `assets/mob_grinding_utils/items/<id>.json` item-model bindings.
- **Texture audit (`scaffold/texture_audit.py mob_grinding_utils`):**
  - `tex=100% ok=True blk=20/20 itm=45/45 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` (up from `77% ok=False`, 24 missing textures).

## Verification Run (`bash ports/mob_grinding_utils/check.sh`)
- **Result:** PASS (exit code 0)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/mob_grinding_utils.hmod` (108,876 bytes, SHA-256 `96168a9a01e3d6d916b132af9883230eabf0debd30eb21c36a1a2563dc36e99b`)
- **Native compatibility:** `portable` (Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)
- **Jar verification:** `jar mob_grinding_utils 1.1.10+mc1.21.1 (c26927f18957): verified`

### 1. Pure-Rust Logic Tests (`tests/logic/`)
- **9 passed, 0 failed** (added `beheading_roll_spawn_eggs_conveyor_and_block_lifecycle`).

### 2. Horizon `FakeHost` SDK Tests (`mod/src/lib.rs`)
- **5 passed, 0 failed (0 warnings):**
  - `registers_commands_and_handles_mgu_queries_on_fake_host` (includes `jumbo_tank` capacity & `dirt=0` stats)
  - `ender_inhibitor_and_muffler_state_integration`
  - `living_death_post_counts_only_saw_kills`
  - `machine_registration_and_removal_lifecycle`
  - `commands_use_typed_horizon_placeholders`

### 3. Upstream Parity & MC 26.4.1 Schema Fixes
- **Recipes (matched 1:1 to upstream jar):** fixed `recipe_mould_blank`, `recipe_mould_baby_upgrade`, `recipe_nutritious_feed`, `recipe_saw` (`#c:gems/diamond`), `recipe_saw_upgrade_beheading` (swapped helmets), `recipe_saw_upgrade_looting` (`#c:dyes/blue`), `recipe_saw_upgrade_smite`.
- **Loot tables (MC 26.4.1 schema):** all 20 block loot tables converted to `"condition": {"type": "minecraft:survives_explosion"}`, int `"rolls": 1`, `"random_sequence"`. Fixed `ender_inhibitor_off` to drop `ender_inhibitor_on`, and `dreadful_dirt`/`delightful_dirt` to use `"minecraft:tool/can_silk_touch"` alternatives dropping `minecraft:dirt` without Silk Touch.
- **Rust gameplay (`mod/src/`):**
  - `MachinePart` (`on_place`/`remove_block`) auto-registers and cleans up all 13 machine/utility blocks; `DirtPart` tracks `dreadful_dirt`/`delightful_dirt` coords for `server_tick` light/density-checked spawning (`LevelRef::brightness` + `entities_in`).
  - `tick_fan` reads real `facing` block property from `minecraft:dispenser` template.
  - `tick_saw` tracks `recent_saw_hits`; `living_death_post` increments `saw_kills` only on actual deaths; `living_drops` rolls `rules::roll_beheading` using the attacking saw's actual upgrade level.
  - `tick_hopper` absorbs nearby `minecraft:experience_orb` entities (`XP_ORB_DEFAULT_MB`) and pushes buffered Fluid XP into adjacent tracked MGU tanks.
  - `entity_interact` supports `mob_swab` (consumes swab, gives labeled `mob_swab_used`), `gm_chicken_feed` (drops swabbed mob's spawn egg via `spawn_egg_for`), and consumes chicken feeds in survival.
  - `handle_block_click` consumes items / returns empty `minecraft:bucket` in survival, registers egg-converted dirt coords; `execute_command` detects placed `jumbo_tank`/`tank_sink`/`tank` capacity for `/mgu fill_tank`.
  - `living_entity_use_item_finish` matches the player by `event.entity` entity ID.

### 4. Headless Live Test Spec (`tests/headless_spec.json`)
- Pending `@verifier` run of `wave_verify.py` + `visual_block_check.py`.
- Tests `/mgu info`, `xp 500`, `behead minecraft:wither_skeleton`, `fill_tank`, `tank`, `stats`, open-air `y=100` placement of 9 blocks, `loot give @p mine` drops (`saw`, `tank`, `ender_inhibitor_off -> on`, `dreadful_dirt -> minecraft:dirt`), and `jumbo_tank` 1,024,000 mB fill capacity.

## Known Gaps
- See `STATUS.json["gaps"]` for the full honest list.
