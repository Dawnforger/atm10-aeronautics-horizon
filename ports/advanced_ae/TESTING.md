# Testing: Advanced AE (`advanced_ae`)

## Summary
- **Mode:** `native` | **Asset policy:** `PERMISSIVE_EXTRACT` (LGPL-3.0; `NOTICE` bundled at archive root)
- **Source jar:** `AdvancedAE-1.6.12-1.21.1.jar`
- **Horizon target:** `nightly-2026-12-25-0342a42` (MC 26.4.1)
- **Output artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/advanced_ae.hmod` (`3,813,263` bytes, `615` entries, SHA-256 `d1a84e7c6e0eb389e5e2928cb8687918f12ebaeaa10ff00f2b16e1a475ce387a`, portable native `.so` built)
- **Declared blocks:** `17` (`16` solid/functional + `1` fluid placeholder `quantum_infusion_block`) | **Standalone items:** `51` (`67` total item defs & creative tab items)
- **Texture audit:** `tex=100% ok=True blk=17/17 itm=67/67 furn=0 fb=0 ldr=0(up:1) mtex=0 arr=0` (up from `97% ok=False`)
- **Parity estimate:** `54%`

## Fixes Applied in Audit
1. **Block/item model & texture fixes (`97% -> 100% ok=True`):**
   - Qualified `parent: "block/block"` -> `"minecraft:block/block"` in `quantum_core`, `quantum_core_formed_on`, `reaction_chamber`, and `reaction_chamber_on` (resolves `missing_models: ["advanced_ae:block/block"]`).
   - Replaced missing `ae2addonlib:block/water_still` particle texture on `quantum_infusion_block` with `minecraft:block/water_still`.
   - Fixed all **8 empty `{}` built-in AE2 formed models** (`data_entangler_formed`, `quantum_accelerator_formed`, `quantum_multi_threader_formed`, `quantum_storage_128_formed`, `quantum_storage_256_formed`, `quantum_structure_formed`, `quantum_unit_formed`, `quantum_core_formed`) so placed `quantum_structure` and formed multiblock units render real geometry/textures.
   - Added `assets/minecraft/atlases/blocks.json` stitching all **75** referenced `advanced_ae:*` textures (`missing_png=[]`).
2. **MC 1.21.1 -> 26.4.1 data schema fixes:**
   - Converted all **16** block loot tables to MC 26.4.1 format (int `rolls: 1`, `condition: {"type": "minecraft:survives_explosion"}`, dropped `bonus_rolls`). Added `modifier` double-slab drop (`count: 2` on `type=double` + `explosion_decay`) for `quantum_alloy_slab`.
   - Converted all vanilla crafting/stonecutting recipes to flat-string ingredients (no `{"item": ...}`/`{"tag": ...}` dicts); kept **34** pure recipes active (incl. `quantum_infusion` & `quantum_alloy_plate`).
   - Converted all advancements from `recipe` -> `recipes` for `minecraft:recipe_unlocked`; kept **26** pure advancements active.
   - Moved **45** cross-mod recipes and **41** cross-mod/gated advancements into inline `mod/src/optional_data.rs` (zero `include_bytes!`), gated at runtime by `Hooks::data_pack_files` using loaded mod IDs cached during `register` (avoiding the `Packages`-phase panic caught by FakeHost).
   - Extracted **11** vanilla tag files (`data/minecraft/tags/`) containing only `advanced_ae:*` entries (`mineable/pickaxe`, `needs_iron_tool`, slabs, stairs, walls, armor).
   - Removed foreign `ae2` asset extraction and `data/ae2/` references; kept `NOTICE` bundled at archive root (`mod/NOTICE` -> `NOTICE` in `.hmod`).
3. **Runtime / gameplay fixes:**
   - Tracked caller entity ID (`player.entity().id() as i32`) in `run_mod_command` so `/aae armor charge|install|toggle` hooks work immediately without clicking a block first.
   - Added interactive `reaction_chamber` bucket/dust actions (fill water/quantum infusion, start `quantum_infusion` when >=4000mB water) and `adv_pattern_provider` / `small_adv_pattern_provider` push-direction cycling (`36` / `9` slots) in `use_item_on_block`.
   - Enriched `/aae status` to list installed upgrade names and tracked provider count.

## Verification Run (`bash ports/advanced_ae/check.sh`)
1. **Pure-Rust logic tests (`tests/logic`):** **13 passed, 0 failed** (0 warnings)
   - `catalogs_and_ids_are_valid` — 17 blocks, 51 standalone items, all 24 upgrades & 4 armor slots round-trip
   - `config_defaults_match_jar` — exact `AAEConfig.java` defaults
   - `throughput_cache_computes_rolling_rates` — clamping `[40, 400]` & rolling rates
   - `qc_standalone_core_is_valid_256m`, `qc_3x3x3_full_multiblock_stats`, `qc_rejects_invalid_structures`, `qc_multipliers_compute_exact_totals_and_max_7x7x7`
   - `all_19_reaction_recipes_are_well_formed`, `reaction_chamber_runs_quantum_infusion_and_rejects_mismatches`, `reaction_chamber_stalls_without_energy_and_accelerates`
   - `quantum_armor_upgrades_slots_energy_and_damage` (incl. unpowered & partial energy absorption)
   - `quantum_crafter_runs_stock_capped_crafts_and_respects_disable_and_energy`
   - `push_direction_cycles_round_trips_and_stock_delta_clamps`
2. **Horizon SDK / FakeHost tests (`mod/`):** **6 passed, 0 failed** (0 warnings)
   - `registers_cleanly_on_fake_host` — verifies 9 valid `<name:kind>` `/aae` commands
   - `data_pack_files_gate_cross_mod_recipes_and_advancements` — verifies bare host emits 0 files (no `Packages`-phase panic) and `ae2`-loaded emits all gated overlay keys cleanly
   - `commands_report_info_reactions_qc_and_status` — exercises `info`, `reaction list`, `reaction info` (valid & unknown), `qc check`, `status`, `crafter status`, console-only guard, unknown command pass-through
   - `armor_hooks_handle_lava_immunity_evasion_and_absorption` — lava immunity, player-only guard, deterministic evasion distribution, 30% damage absorption
   - `block_interaction_helpers_fill_chamber_and_cycle_provider` — water fill, reaction start/busy guard, provider push direction cycling (`36`/`9` slots)
   - `tick_machines_advances_registered_chambers_and_crafters` — ticks Reaction Chamber and Quantum Crafter to completion
3. **Content build & `.hmod` static check:**
   - `loot_tables=16 bad=[]`, `advancements=26 bad=[]`, `active_recipes=34 bad=[]`, `atlas_sources=75 missing_png=[]`, `empty_models=[]`, `unqual_parents=[]`, `include_bytes in optional_data.rs: False`
   - `data namespaces: ['advanced_ae', 'c', 'minecraft']`, `asset namespaces: ['advanced_ae', 'minecraft']`, `NOTICE` at archive root.
   - `cargo-horizon-mod build` + `check` OK (`Nightly compatibility: portable`).

## Live Headless Spec (`tests/headless_spec.json`)
Pending orchestrator/verifier re-run:
- `namespaces: ["advanced_ae"]`
- All 9 `/aae` commands (`info`, `status`, `reaction list`, `reaction info quantum_infusion`, `qc check 5 5 5 4 4 1 1`, `armor charge`, `armor install lava_immunity`, `armor toggle lava_immunity`, `crafter status`)
- `give @p advanced_ae:quantum_alloy 4` & `give @p advanced_ae:quantum_helmet 1`
- Open-air `fill 0 100 0 15 102 2 minecraft:air` + `setblock` of all 16 solid blocks (plus `quantum_alloy_slab[type=double]`)
- `loot give @p mine` assertions on `quantum_core` (`Quantum Computer Core`), `reaction_chamber` (`Reaction Chamber`), `quantum_alloy_slab` double (`Quantum Alloy Slab`), `adv_pattern_provider` (`Advanced Extended Pattern Provider`), `quantum_structure` (`Quantum Computer Structural Glass`)
- Strict forbidden log patterns incl. `invalid data file.*advanced_ae` and `recipes: advanced_ae:.*skipped:`
