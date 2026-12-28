# Testing Report: ExtraStorage (`extrastorage`)

- **Source jar:** `ExtraStorage-1.21.1-5.1.0.jar` (GNU AGPLv3, `PERMISSIVE_EXTRACT`)
- **Target:** Horizon Nightly `nightly-2026-12-25-0342a42` (MC 26.4.1, `api = "0.2"`)
- **Mode:** `native` (`native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/4b21053b491513f3991272cca1898e39889de06c`)
- **Status:** `check_passed` (68% honest parity; awaiting orchestrator wave `native-build` for live headless run)

## Automated Checks (`check.sh`)

| Step | Result | Details |
|------|--------|---------|
| 1/4 Pure-Rust logic tests (`tests/logic`) | PASS | **9/9 passed**, 0 warnings (0.00s) |
| 2/4 `FakeHost` SDK tests (`mod/`) | PASS | **4/4 passed**, 0 warnings (0.54s) |
| 3/4 Content conversion (`tools/build_content.py`) | PASS | `data=115`, `assets=114`, `recipes=56` (40 MC 26.4.1 + 16 native `upgrade_recipe`), `loot=14`, `declared_blocks=14`, `declared_items=18` |
| 4/4 `cargo-horizon-mod build` + `check` | PASS | `dist/extrastorage.hmod` (234,590 bytes, SHA-256 `1b84a42ad01b418807beb106db0984cbdfe87cbb2a9461ba1d1df263a47e9d89`, portable native-1) |

## Pure-Rust Logic Coverage (`mod/src/rules.rs`)
- Exact `CrafterTier` bytecode formulas (`5^ordinal` speed, `3+2*ordinal` rows, `rows*9` slots, `getSteps`, `getTickRate`)
- `CrafterConfig` (`base_energy=15`, `include_pattern_energy=true`, `uniformly_distribute_processing=false`)
- `CrafterState` tick cadence, lock toggle, pattern/upgrade bounds, string encode/decode round-trip
- `ItemStorageVariant` (`256k`/`1024k`/`4096k`/`16384k`, energy `10/12/14/16`) & `FluidStorageVariant` (`16384b`/`65536b`/`262144b`/`1048576b`, energy `10/12/14/16`)
- `StorageCell` insert/extract/capacity clamping, tier upgrade content preservation, `Occupied space: %s/%s` formatting, encode/decode round-trip
- `CableBusState` 18-slot unique filter cap, Allow/Block mode, fuzzy matching, deterministic RoundRobin/Random scheduling, encode/decode round-trip
- All 16 `extrastorage:upgrade_recipe` mappings and JSON parser
- `Facing` 6-way helpers

## Horizon Glue Coverage (`mod/src/lib.rs`, `mod/src/game.rs`)
- Registers `extrastorage:upgrade_recipe` via `CraftingRecipeKind` (wire-serialized wrapper keeping `rules.rs` zero-dep)
- Declares 3 block entity types (`advanced_autocrafter`, `advanced_storage_block`, `advanced_cable_bus`) with NBT-synced ticking `BlockEntityPart`s
- Attaches `BlockPart`s to all 14 blocks (directional placement, interactive inspection/lock/filter/storage actions)
- Registers `extrastorage:storage_cell` item data component and preserves cell contents in `loot_drops` (replacing custom loot function `extrastorage:storage_block`)
- Registers `/extrastorage` commands (`info`, `crafter`, `storage`, `upgrade`)

## Self-Contained Asset & Data Verification
- `bad_1_21_ingredients`: `0`
- `extrastorage:storage_block` remaining in loot tables: `0`
- Dangling `refinedstorage:` references in `assets/extrastorage/**/*.json`: `0` (added self-contained `emissive_sides_cutout.json`, `sides_cutout.json`, `cable_core.json`, and 32 MC 26.4.1 `assets/extrastorage/items/*.json` defs)

## Headless Spec (`tests/headless_spec.json`)
Prepared for wave-level `native-build` verification: tests `/extrastorage info`, `/extrastorage crafter netherite 4`, `/extrastorage storage 16384k`, placing `iron_crafter[active=true,direction=north]`, `block_256k`, `advanced_importer[direction=up]`, and giving `iron_crafter`, `disk_16384k`, and `neural_processor`.
