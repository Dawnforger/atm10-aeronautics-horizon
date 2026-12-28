# Testing Report: Cobblegen Galore (`cobblegengalore`)

## Summary
- **Mode:** `native` (clean-room Rust port)
- **Asset policy:** `ARR_USE_JAR` — **0 bytes** copied from upstream `assets/`. All 21 textures (`16x16` RGBA PNGs), 7 blockstates, 7 block models, 7 item models, 7 Horizon 26.4.1 item definitions, and `en_us.json` are procedurally generated from scratch by [`tools/build_content.py`](tools/build_content.py).
- **Status:** `check_passed` (portable native `.hmod` built & verified)
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/cobblegengalore.hmod` (59,626 bytes, SHA-256 `8ea018ca8de6f3232ec7ab049f1f072b0ef7665bfd00f175258b6e961ea2dfe0`)
- **Parity:** ~90%

## Automated Checks Run (`bash ports/cobblegengalore/check.sh`)
1. **Pure-Rust logic tests (`tests/logic`):** `10 passed; 0 failed` (0 warnings)
   - `ids_and_tiers_match_original_mod` (all 7 tiers: 1, 2, 4, 8, 16, 32, 64)
   - `builtin_recipes_count_and_contents` (all 23 recipes: 14 vanilla + 9 cross-mod)
   - `bidirectional_matching_and_flowing_fluids`
   - `modifier_specificity_beats_wildcard_recipe`
   - `neighbor_axis_priority_and_orientation` (N/S -> E/W priority + swapped orientation)
   - `output_count_scales_and_clamps_to_max_stack`
   - `consume_available_respects_consumed_sides`
   - `buffer_push_and_hand_extraction_match_original`
   - `tick_decision_schedule` (default 20, idle recheck 113, `tickRate=0` pause)
   - `parse_and_merge_datapack_recipe_json`
2. **Horizon SDK `FakeHost` tests (`mod/src/lib.rs`):** `5 passed; 0 failed` (0 warnings)
   - `registers_cleanly_on_fake_host`
   - `command_tickrate_and_fallback_work_on_fake_host`
   - `push_up_moves_generated_stack_into_container_above` (real `ITEMS` capability transaction)
   - `fluid_tank_availability_and_drain_work` (real `FLUIDS` capability tank read & drain transaction)
   - `state_dirty_flag_and_tick_rate_bounds`
3. **Content generation (`tools/build_content.py`):**
   - 7 tiers (`data/cobblegengalore/horizon/block/*.json`)
   - 21 clean-room procedural 16x16 PNGs
   - 7 Horizon 26.4.1 shaped crafting recipes (flat string keys)
   - 14 vanilla `cobblegengalore:blockgen` recipe JSONs (9 cross-mod recipes active in Rust when target mods load)
   - 7 Horizon 26.4.1 loot tables (`condition`/`modifier` format)
   - Item tag (`cobblegengalore:block_generators`), block tag (`minecraft:mineable/pickaxe`), creative tab
4. **Build & check (`cargo-horizon-mod build` + `check`):**
   - `Nightly compatibility: portable.`
   - Native library built: `libcobblegengalore.so`

## Headless Live Verification (`tests/headless_spec.json`)
Pending orchestrator wave-level `horizon-launcher native-build` (workers do not run `native-build` directly).
The spec tests:
- `/give @p cobblegengalore:block_gen_stone 1` + inventory assertion
- `/cobblegen info` (`7 tiers`)
- `/cobblegen tickrate 5` (`5 ticks`)
- `/setblock 0 100 0 cobblegengalore:block_gen_stone` + block assertion
- Placing `minecraft:andesite` below, `minecraft:water` north, `minecraft:lava` south
- Waiting 2s and running `/cobblegen inspect 0 100 0` asserting `andesite` production
- Forbidden log pattern checks (`failed to load mod`, `panicked at`, `unknown block`, `unknown item`)

## Known Gaps
- `BlockGenBlockEntityRenderer` (live miniature generated block inside glass) not ported; uses clean-room procedural textures.
- JEI recipe category compat (`compat/jei/*`) has no Horizon API equivalent.
- `Config.tickRate` TOML config file persistence not wired (live configurable via `/cobblegen tickrate <ticks>`).
- Crafting recipes use vanilla `minecraft:*` ingredients rather than `#c:ingots/*` / `#c:gems/*` tags so they work without an external tag mod.
