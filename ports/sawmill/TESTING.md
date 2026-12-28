# Testing: Universal Sawmill (`sawmill`)

## Automated Verification (`check.sh`)

Run:
```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/sawmill/check.sh
```

Results (2026-12-27):
- **1/4 Pure-Rust logic tests (`tests/logic`):** `10 passed; 0 failed` (0 warnings)
  - `mod_ids_valid`
  - `default_config_matches_upstream_common_configs`
  - `search_bar_modes_work`
  - `input_output_cost_matches_java_formula`
  - `catalog_contains_all_wood_families_and_log_conversions`
  - `catalog_filters_respect_config`
  - `recipe_matching_crafting_and_sorting`
  - `placement_and_voxel_shapes_match_sawmill_block`
  - `carpenter_trades_and_village_weights`
  - `menu_state_paging_and_slot_lookup`
- **2/4 Horizon SDK `FakeHost` tests (`mod`):** `5 passed; 0 failed` (0 warnings)
  - `block_declaration_matches_sawmill_spec`
  - `profession_declaration_uses_sawmill_poi`
  - `commands_use_valid_typed_arguments`
  - `registers_and_runs_commands_on_fake_host`
  - `menu_lifecycle_tracks_and_clears_open_windows`
- **3/4 Content build (`tools/build_content.py`):**
  - Generated clean-room functional JSON only: `data/sawmill/recipe/sawmill.json`, `data/sawmill/loot_table/blocks/sawmill.json`, `data/minecraft/tags/block/mineable/axe.json`, `assets/sawmill/items/sawmill.json`.
  - Wired client-only `[[jar]]` passive layer (`--take assets/sawmill`, verified SHA-512 `8531d70d8d79...`) with zero upstream textures/models/sounds/lang files copied into `mod/` or `.hmod`.
- **4/4 Pack & check `.hmod`:**
  - `dist/sawmill.hmod`: 33,228 bytes, SHA-256 `ce4a4e9859b6d56a2120aa241d64bf669784be61b481feaf5e19528f712220a2`, `Nightly compatibility: portable`.
  - Native library built: `libsawmill.so`.
  - Verified `use-jar`: `jar sawmill 1.21-1.8.1 (8531d70d8d79): verified`.

## Headless Live Probe (`tests/headless_spec.json`)

Ready for the orchestrator's wave-level `horizon-launcher native-build`:
- Runs `/sawmill stats`, `/sawmill config`, `/sawmill recipes minecraft:oak_log`, `/sawmill trades`, `/sawmill cut minecraft:oak_log minecraft:oak_planks 2`
- Places and asserts `sawmill:sawmill` block at `0 100 0`
- Forbids `failed to load mod.*sawmill`, `panicked at.*sawmill`, and `native blocks and items of sawmill:`

## Audited `.hmod` Contents
- `Cargo.lock`, `Cargo.toml`, `horizon-mod.toml`, `uses.json`
- `src/game.rs`, `src/lib.rs`, `src/rules.rs`
- `assets/sawmill/items/sawmill.json`
- `data/minecraft/tags/block/mineable/axe.json`
- `data/sawmill/loot_table/blocks/sawmill.json`
- `data/sawmill/recipe/sawmill.json`
- Confirmed zero ARR textures/models/sounds/lang files inside `.hmod`.
- Confirmed `features = ["testing"]` is only in `[dev-dependencies]` of `mod/Cargo.toml`.
