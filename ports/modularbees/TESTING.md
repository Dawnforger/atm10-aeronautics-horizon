# Testing: ModularBees (`modularbees`)

- **Source Jar:** `/home/dawn/Desktop/atm10A server files/mods/ModularBees-1.21.1-3.4-neoforge.jar` (LGPL-3.0, GlodBlock)
- **Target:** Horizon Nightly `nightly-2026-12-25-0342a42` (MC 26.4.1)
- **Asset Policy:** `PERMISSIVE_EXTRACT`
- **Status:** `check_passed` (native mod; awaiting wave-level `horizon-launcher native-build` + headless verification)

## Verification Results

Run `bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/modularbees/check.sh`:

1. **Pure-Rust logic tests (`tests/logic`):** **14/14 passed** (0 warnings)
   - Catalog & identifier validation (22 blocks, 9 standalone items, 10 hive blocks, 9 centrifuge blocks)
   - Exact `MBConfig` and `ProductiveBeesConfig.General` defaults (`overclocker_power_usage=100`, `stacker_multiplier=3`, `honey_produce_base=300`, `dragon_breath_produce_base=400`, `gearbox_wax=40`, `gearbox_boost=1.5`, `bee_extractor_time=100`, `bee_extractor_power_usage=500`, `WAITING_TICKS_FULL=5250`, `WAITING_TICKS_HALF=2850`, `centrifugeProcessingTime=300`, `centrifugePowerUse=10`)
   - Electrode durabilities (`6000 / 18000 / 14400 / 30000`), speed multipliers (`1.2 / 1.5 / 2.8 / 5.0`), FE cost, and exact `TileMBOverclocker.damage(n)` formula
   - All 8 `modularbees:treater_food` entries and bottle/bucket byproducts
   - Exact 3×3×3 multiblock cube geometry for all 4 horizontal facings (27 unique positions)
   - Beehive & centrifuge structure validation (including invalid coordinate reporting and single-heater enforcement)
   - `OverclockerState`, `TreaterState`, `GearboxState`, `HeaterState`, `HiveState`, `CentrifugeState`, `BeeExtractorState`, and `WorldMachines::tick_all`
2. **Horizon SDK / FakeHost tests (`mod`):** **5/5 passed** (0 warnings)
   - `registers_cleanly_on_fake_host` (`testing::with_mods` + `FakeHost`)
   - `commands_report_status_config_electrodes_and_treats`
   - `hive_and_overclocker_advance_under_tick_all`
   - `check_structure_validates_hive_centrifuge_and_errors`
   - `check_command_missing_pos_returns_usage`
3. **Content build (`tools/build_content.py`):**
   - Extracted 137 assets and 72 data files (7 conditional AE2/Patchouli recipes cleanly skipped; 0 invalid JSON)
   - Converted 19 `modularbees:connect_model` NeoForge models to vanilla `cube` / `cube_bottom_top` models
   - Generated 22 block declarations, 9 item declarations, 1 creative tab, 21 blockstates, 30 item/block models, 30 Horizon 26.4.1 `items/*.json` definitions, 21 self-drop loot tables, and 2 mineable tags
   - Zero leftover `ae2`, `patchouli`, `connect_model`, or `neoforge:` references
4. **Package & check (`cargo-horizon-mod`):**
   - `modularbees.hmod`: **163,733 bytes**, SHA-256 `cb33591e5119eb453bebd22fa88c525ece7092e1f49ee190c8fab6c9760db94b`
   - Native library built: `libmodularbees.so` (portable against `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`)
   - API usage: 228 items (2 Part kinds, 1 capability, 8 hooks, 79 methods, 62 types)

## Headless Test Spec

`tests/headless_spec.json` is prepared with live checks for `/modularbees status`, `/modularbees electrodes`, `/modularbees treats`, giving `modularbees:electrode_netherite`, placing `modularbees:modular_beehive_core`, and verifying `/modularbees check 0 64 0` reports unformed. Ready for the orchestrator's wave-level `horizon-launcher native-build`.
