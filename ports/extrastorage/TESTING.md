# Testing Report: ExtraStorage (`extrastorage`)

- **Source jar:** `ExtraStorage-1.21.1-5.1.0.jar` (GNU AGPLv3, `PERMISSIVE_EXTRACT`)
- **Target:** Horizon Nightly `nightly-2026-12-25-0342a42` (MC 26.4.1, `api = "0.2"`)
- **Mode:** `native` (`native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/4b21053b491513f3991272cca1898e39889de06c`)
- **Status:** `check_passed` (72% honest parity; awaiting `@verifier` `wave_verify.py` + `visual_block_check.py`)

## Automated Checks (`check.sh`)

| Step | Result | Details |
|------|--------|---------|
| 1/4 Pure-Rust logic tests (`tests/logic`) | PASS | **13/13 passed**, 0 warnings (0.00s) |
| 2/4 `FakeHost` SDK tests (`mod/`) | PASS | **8/8 passed**, 0 warnings (1.16s) |
| 3/4 Content conversion (`tools/build_content.py`) | PASS | `data=115`, `assets=114`, `recipes=56` (4 ungated + 52 RS-gated in `gated_data.rs`), `gated_advs=36`, `loot=14` (MC 26.4.1 schema), `declared_blocks=14`, `declared_items=18` |
| 4/4 `cargo-horizon-mod build` + `check` | PASS | `dist/extrastorage.hmod` (204,074 bytes, 216 entries, SHA-256 `ecb997fc4450008b0c02ecb2b8d927ddac369a582c2f00365f7365f165e15025`, portable native-1, `NOTICE` bundled) |
| Texture audit (`scaffold/texture_audit.py`) | PASS | `tex=100% ok=True blk=14/14 itm=32/32 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` |

## Audit Fixes Applied
1. **Texture audit `ok=False -> ok=True`:** fixed `"parent": "block/block"` -> `"minecraft:block/block"` in `assets/extrastorage/models/item/advanced_{importer,exporter}.json`.
2. **Atlas stitching:** emitted `assets/minecraft/atlases/blocks.json` listing all 22/22 block textures under `extrastorage:block/**`.
3. **Crafter Z-fighting fix:** omitted the redundant `down` overlay face in `emissive_sides_cutout.json` and `sides_cutout.json` (upstream binds `cutout_down` to opaque `base/bottom.png`, 256/256 overlapping pixels).
4. **MC 26.4.1 loot tables & advancements:** converted all 14 `data/extrastorage/loot_table/blocks/*.json` from `rolls: 1.0`/`conditions:[{condition}]`/`bonus_rolls: 0.0`/`functions:[...]` to `rolls: 1`/`condition:{type}`/`modifier:{"type":"minecraft:copy_components",...}`, and converted all 40 advancements (4 ungated + 36 RS-gated in `gated_data.rs`) from `conditions.recipe` to `conditions.recipes`.
5. **Cross-mod gating (`Hooks::data_pack_files`):** moved 52 `refinedstorage:` recipes (36 crafting + 16 `extrastorage:upgrade_recipe`) and 36 `refinedstorage:` advancements into `mod/src/gated_data.rs`, injected only when `refinedstorage` is loaded; kept 4 ungated recipes and 4 ungated advancements in `mod/data/extrastorage/`.
6. **Upgrade recipe bytecode parity (`ESStorageContainerUpgradeRecipe`):**
   - `parse_upgrade_recipe_json` now parses `{"tag": "..."}` entries inside `base_disk`, resolving all 24 ExtraStorage self-tags (`parts/*`, `disks/*`, `storage_blocks/*`).
   - `UpgradeRecipeKind::remaining_items` now returns the reclaimed base storage part (`rules::base_storage_part`) instead of `None`.
7. **Command parser fix:** changed `extrastorage upgrade <base:word> <part:word>` to `<base:id> <part:id>` and handled `CommandArgumentValue::Id` / `Long` in `run_mod_command`.
8. **Block-entity persistence & perf:** `CrafterBePart` no longer defaults unknown tiers to `Iron` before initialization, saves dirty-checked NBT even when idle/locked, and all 3 `BlockEntityPart`s set `BlockEntityTickReply::Unchanged` when no NBT write occurs.
9. **AGPLv3 attribution:** copied `NOTICE` into `mod/NOTICE` so `cargo-horizon-mod` bundles it inside `dist/extrastorage.hmod`.

## Pure-Rust Logic Coverage (`mod/src/rules.rs`)
- Exact `CrafterTier` bytecode formulas (`5^ordinal` speed, `3+2*ordinal` rows, `rows*9` slots, `getSteps`, `getTickRate`)
- `CrafterConfig` (`base_energy=15`, `include_pattern_energy=true`, `uniformly_distribute_processing=false`)
- `CrafterState` tick cadence, lock toggle, pattern/upgrade bounds, corrupt decode rejection, string encode/decode round-trip
- `ItemStorageVariant` (`256k`/`1024k`/`4096k`/`16384k`, energy `10/12/14/16`) & `FluidStorageVariant` (`16384b`/`65536b`/`262144b`/`1048576b`, energy `10/12/14/16`)
- `StorageCell` insert/extract/capacity clamping, empty-key cleanup, tier upgrade content preservation, `Occupied space: %s/%s` formatting, corrupt decode rejection, encode/decode round-trip
- `CableBusState` 18-slot unique filter cap, Allow/Block mode, fuzzy matching, deterministic RoundRobin/Random scheduling, cursor wraparound on remove, corrupt decode rejection, encode/decode round-trip
- All 16 `extrastorage:upgrade_recipe` mappings, `base_storage_part` reclamation table, `resolve_self_storage_tag`, and JSON parser (`item` + `tag` entries)
- `Facing` 6-way helpers and command formatters

## Horizon Glue Coverage (`mod/src/lib.rs`, `mod/src/game.rs`, `mod/src/gated_data.rs`)
- Registers `extrastorage:upgrade_recipe` via `CraftingRecipeKind` (wire-serialized wrapper, preserves `storage_cell` component, reclaims base storage part)
- Gates 52 RS-dependent recipes + 36 RS-dependent advancements via `Hooks::data_pack_files`
- Declares 3 block entity types (`advanced_autocrafter`, `advanced_storage_block`, `advanced_cable_bus`) with dirty-checked NBT-synced ticking `BlockEntityPart`s returning `BlockEntityTickReply::Unchanged` when clean
- Attaches `BlockPart`s to all 14 blocks (directional placement, interactive inspection/lock/filter/storage actions)
- Registers `extrastorage:storage_cell` item data component and preserves cell contents in `loot_drops` (replacing custom loot function `extrastorage:storage_block`)
- Registers `/extrastorage` commands (`info`, `crafter`, `storage`, `upgrade <base:id> <part:id>`)

## Self-Contained Asset & Data Verification
- `bad_1_21_ingredients`: `0`
- `extrastorage:storage_block` remaining in loot tables: `0`
- 14/14 MC 26.4.1 loot tables clean (`rolls` int, `condition:{type}`, `modifier`, no `bonus_rolls: 0.0`, no `functions`/`conditions` keys)
- 4/4 ungated advancements + 36/36 RS-gated advancements use `conditions.recipes` (`bad_rc_adv=0`)
- 4/4 ungated recipes and 4/4 ungated advancements have `0` `refinedstorage:` references
- `assets/minecraft/atlases/blocks.json` lists `22/22` block textures
- Dangling `refinedstorage:` references in `assets/extrastorage/**/*.json`: `0`
- `NOTICE` bundled inside `dist/extrastorage.hmod`; `features = ["testing"]` in `[dev-dependencies]` only; `namespaces = []`

## Headless Spec (`tests/headless_spec.json`)
Tests `/extrastorage info`, `/extrastorage crafter netherite 4`, `/extrastorage storage 16384k`, `/extrastorage upgrade extrastorage:disk_256k extrastorage:storagepart_1024k`, open-air clearing at `y=100`, placement of 6 representative blocks (`iron_crafter`, `netherite_crafter`, `block_256k`, `block_1048576b_fluid`, `advanced_importer`, `advanced_exporter`), `loot give @s mine` drop assertions for 5 blocks, item gives, and `forbidden_log_patterns` including `invalid data file.*extrastorage`.
