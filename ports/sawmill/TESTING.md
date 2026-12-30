# Testing: Universal Sawmill (`sawmill`)

## Automated Verification (`check.sh`)

Run:
```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/sawmill/check.sh
```

Results (2026-12-29 deep audit pass):
- **Exact declared blocks:** `1` (`sawmill:sawmill`, Rust-declared via `Hooks::blocks` -> `sawmill_block_decl()`, which is why `texture_audit.py` reports `blk=0/0 itm=0/0` — it only scans `data/*/horizon/block/*.json`).
- **1/4 Pure-Rust logic tests (`tests/logic`):** `11 passed; 0 failed` (0 warnings)
  - `mod_ids_valid`
  - `default_config_matches_upstream_common_configs`
  - `search_bar_modes_work`
  - `input_output_cost_matches_java_formula`
  - `catalog_contains_all_wood_families_and_log_conversions`
  - `catalog_filters_respect_config`
  - `recipe_matching_crafting_and_sorting`
  - `placement_and_voxel_shapes_match_sawmill_block`
  - `carpenter_trades_and_village_weights` (verifies `minecraft:emerald`, NOT `emerald_block`, L4 `fine_wood`, exact `swamp`/`savanna` biome wood fallbacks, `CARPENTER_TRADE_SETS`)
  - `max_stack_and_config_normalization` (verifies boat=1, sign=16, planks=64, config clamping, zero/negative cost guards)
  - `menu_state_paging_and_slot_lookup` (verifies `effective_config` isolation and slot bounds)
- **2/4 Horizon SDK `FakeHost` tests (`mod`):** `6 passed; 0 failed` (0 warnings)
  - `block_declaration_matches_sawmill_spec` (exact `SawmillBlock` bytecode: `hardness=2.5`, `explosion_resistance=2.5`, `map_color=13`, `instrument=NoteInstrument::Bass`, `occludes=false`, 8 shapes)
  - `profession_declaration_uses_sawmill_poi_and_trade_sets` (all 5 trade-set bindings `sawmill:carpenter/level_1..5`)
  - `commands_use_valid_typed_arguments_and_no_shadowing`
  - `registers_and_runs_commands_on_fake_host` (stats, config, recipes, empty recipes, cut preview, string arg cut, bad recipe, console open, help, trades using `minecraft:emerald`)
  - `menu_lifecycle_ignores_bad_clicks_and_clears_open_windows`
  - `hooks_register_commands_and_block_decl_count_is_one`
- **3/4 Content build (`tools/build_content.py`):**
  - `data/sawmill/recipe/sawmill.json` (flat string MC 26.4.1 shaped recipe)
  - `data/sawmill/loot_table/blocks/sawmill.json` (fixed to MC 26.4.1 schema: int `rolls: 1`, singular `condition: {"type": "minecraft:survives_explosion"}`, no `bonus_rolls`)
  - `data/sawmill/advancement/recipes/sawmill.json` (added in MC 26.4.1 schema: plural `"recipes"`, flat string `"items"`, no `sends_telemetry_event`)
  - `data/minecraft/tags/block/mineable/axe.json` (`"replace": false`)
  - `data/sawmill/trade_set/carpenter/level_{1..5}.json` (5 trade sets)
  - `data/sawmill/tags/villager_trade/carpenter/level_{1..5}.json` (5 tags)
  - `data/sawmill/villager_trade/carpenter/{1..5}/*.json` (53 MC 26.4.1 trade entries covering all 12 vanilla upstream Carpenter trades, biome-variant `merchant_predicate` on `minecraft:villager/variant`, and L3 `additional_wants` log stripping)
  - `assets/sawmill/items/sawmill.json` (clean-room 26.4.1 wrapper pointing to passive jar model)
  - Client-only `[[jar]]` passive layer (`--take assets/sawmill`, verified SHA-512 `8531d70d8d79...`) with zero ARR leaks.
- **4/4 Pack & check `.hmod`:**
  - `dist/sawmill.hmod`: `57,716` bytes, **75 entries**, SHA-256 `9fad43fe0ebfe6a3ffd995d0e7e53c7ea6d87ca4ef564f5581aec9c1838fdbe4`, `Nightly compatibility: portable`.
  - Native library built: `libsawmill.so`.
  - Verified `use-jar`: `jar sawmill 1.21-1.8.1 (8531d70d8d79): verified`.
  - `texture_audit.py sawmill`: `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` (Rust-declared block `sawmill:sawmill`).

## Deep Audit Fixes vs `sawmill-1.21-1.8.1-neoforge.jar` (`javap`-verified)
1. **Currency & level bugs in `CARPENTER_TRADES` (`rules.rs`):** all 14 trades used `minecraft:emerald_block` instead of `minecraft:emerald`; `fine_wood` was L3 instead of L4; `biome_woods("minecraft:swamp")` included non-upstream `dark_oak` and `savanna` used `acacia` instead of upstream fallback `oak`.
2. **Real MC 26.4.1 Carpenter trades (`build_content.py` + `carpenter_profession_decl()`):** bound `sawmill:carpenter/level_{1..5}` trade sets (previously `trades: Vec::new()`).
3. **MC 26.4.1 loot table schema bug (`build_content.py`):** replaced legacy 1.21 `rolls: 1.0`, `bonus_rolls: 0.0`, `conditions: [{condition: ...}]` with `rolls: 1` and singular `condition: {"type": "minecraft:survives_explosion"}`.
4. **Missing recipe unlock advancement:** added `data/sawmill/advancement/recipes/sawmill.json` in MC 26.4.1 schema.
5. **Block property parity (`sawmill_block_decl()`):** aligned with `SawmillBlock` bytecode (`hardness: 2.5`, `explosion_resistance: 2.5`, `map_color: 13`, `instrument: NoteInstrument::Bass`).
6. **Atomic craft transaction (dupe fix in `game.rs` + `lib.rs`):** replaced separate extract+insert in `execute_craft` (which refunded all input logs on partial inventory overflow!) with single transactional `game::swap_player_item`; capped `craft_max` batches to `recipe.max_stack` (boats=1, signs=16).
7. **Effective-config menu input selection (`lib.rs`):** inventory click handler now checks `menu.effective_config`.

## Headless Live Probe (`tests/headless_spec.json`)

Ready for `@verifier` re-verification:
- Runs `/sawmill stats`, `/sawmill config`, `/sawmill recipes minecraft:oak_log`, `/sawmill trades` (asserting `1x minecraft:emerald -> 24x minecraft:torch`), `/sawmill cut minecraft:oak_log minecraft:oak_planks 2`, negative `/sawmill cut minecraft:oak_log minecraft:stone`
- Places and asserts `sawmill:sawmill` at open-air `0 100 0`
- Runs `loot give @p mine 0 100 0` and asserts player receives `sawmill:sawmill`
- Sets and asserts `sawmill:sawmill[facing=east,bottom=false]` at `0 100 0`
- Forbids `failed to load mod.*sawmill`, `panicked at.*sawmill`, `native blocks and items of sawmill:`, `recipes: invalid ingredient`, `invalid data file`, `using the missing texture for sawmill:`, `UnknownTradeSet`, `UnknownPoi`, `UnknownSound`.

## Audited `.hmod` Contents
- 75 entries total; 0 byte-identical ARR asset leaks; 0 `#c:` tag references; all JSONs parse cleanly.
- `assets/sawmill/items/sawmill.json` (1), `data/sawmill/recipe/sawmill.json` (1), `data/sawmill/loot_table/blocks/sawmill.json` (1), `data/sawmill/advancement/recipes/sawmill.json` (1), `data/minecraft/tags/block/mineable/axe.json` (1), `data/sawmill/trade_set/carpenter/level_{1..5}.json` (5), `data/sawmill/tags/villager_trade/carpenter/level_{1..5}.json` (5), `data/sawmill/villager_trade/carpenter/{1..5}/*.json` (53).
- Confirmed `features = ["testing"]` is only in `[dev-dependencies]` of `mod/Cargo.toml`.
