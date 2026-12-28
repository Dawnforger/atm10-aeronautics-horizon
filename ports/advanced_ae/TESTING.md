# Testing: Advanced AE (`advanced_ae`)

## Summary
- **Mode:** `native` | **Asset policy:** `PERMISSIVE_EXTRACT` (LGPL-3.0)
- **Source jar:** `AdvancedAE-1.6.12-1.21.1.jar`
- **Horizon target:** `nightly-2026-12-25-0342a42` (MC 26.4.1)
- **Output artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/advanced_ae.hmod` (3,854,940 bytes, SHA-256 `ea0d454bba6054ea3ef39e7ff954762481647c90c081599c5ce15d0f5b0c94d5`, portable native `.so` built)
- **Parity estimate:** 48%

## Verification Run (`bash ports/advanced_ae/check.sh`)
1. **Pure-Rust logic tests (`tests/logic`):** **12 passed, 0 failed** (0 warnings)
   - `catalogs_and_ids_are_valid` — verifies 17 block IDs and 51 standalone item IDs under `advanced_ae:`
   - `config_defaults_match_jar` — verifies exact `AAEConfig.java` defaults
   - `throughput_cache_computes_rolling_rates` — verifies rolling sample window and per-sec / per-min / per-10-min extrapolation
   - `qc_standalone_core_is_valid_256m` — verifies 1x1x1 standalone Quantum Core fast-path
   - `qc_3x3x3_full_multiblock_stats` — verifies shell/interior validation for 3x3x3 cube
   - `qc_rejects_invalid_structures` — verifies max size (7), core-on-shell, entangler/multi-threader caps
   - `qc_multipliers_compute_exact_totals` — verifies 5x5x5 storage (5 GiB) and threads (128) with entangler & multi-threader multipliers
   - `reaction_chamber_has_all_19_recipes_and_runs_quantum_infusion` — verifies all 19 exact jar recipes and 200-tick processing cycle
   - `reaction_chamber_stalls_without_energy_and_accelerates` — verifies stall on empty buffer and 5x speed with 4 acceleration cards
   - `quantum_armor_upgrades_slots_energy_and_damage` — verifies all 24 upgrades, slot restrictions, 200M/300M/250M/200M AE buffers, 30% damage absorption, lava immunity, evasion roll, toggle
   - `quantum_crafter_runs_stock_capped_crafts` — verifies 9-slot stock-capped autocraft cycles
   - `push_direction_cycles_and_stock_delta_clamps` — verifies directional cycling and stock export delta clamping
2. **Horizon SDK / FakeHost tests (`mod/`):** **4 passed, 0 failed** (0 warnings)
   - `registers_cleanly_on_fake_host` — verifies `Hooks` registration under `testing::with_mods` and 9 registered `/aae` commands
   - `commands_report_info_reactions_and_qc_math` — verifies `/aae info`, `/aae reaction list`, and `/aae qc check 5 5 5 4 4 1 1`
   - `armor_hooks_handle_lava_immunity_evasion_and_absorption` — verifies `check_invulnerability` (lava immunity & player-only guard) and 30% damage absorption
   - `tick_machines_advances_registered_chambers_and_crafters` — verifies ticking registered Reaction Chambers to completion
3. **Content build (`tools/build_content.py`):**
   - Extracted & normalized **191 data files** (`skipped_cond=18`, `removed_unsupported_recipes=10`, `invalid_json=0`)
   - Extracted **401 assets** (`advanced_ae` + `ae2` screens/textures)
   - Normalized `quantum_alloy_block` (removed Athena CTM keys), `quantum_crafter` (removed `ae2:z`), `quantum_core` (fixed missing `quantum_core_formed` variant ref), `quantum_infusion_bucket` (replaced `neoforge:fluid_container` with `minecraft:item/water_bucket`), AE2-parented item models (standalone fallbacks), and `#ae2:glass_cable` empty tag fallback
   - Generated **17 Horizon block definitions**, **51 standalone item definitions** (with Netherite-tier+ Quantum Armor equippable/attribute components), **1 creative tab** (67 items), and **67 Horizon 26.4.1 item model definitions**
4. **Pack & check (`cargo-horizon-mod build` + `check`):**
   - Passed cleanly with `Nightly compatibility: portable` and built `libadvanced_ae.so`.

## Live Headless Spec (`tests/headless_spec.json`)
Ready for orchestrator wave-level `native-build` + headless verification:
- Runs `aae info`, `aae reaction list`, `aae qc check 5 5 5 4 4 1 1` and asserts expected responses
- Runs `give @p advanced_ae:quantum_alloy 4`, `give @p advanced_ae:quantum_helmet 1`, and `setblock ~ ~ ~2 advanced_ae:quantum_core`
- Asserts no `failed to load mod.*advanced_ae` or `panicked at.*advanced_ae` log lines
