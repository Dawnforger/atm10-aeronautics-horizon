# Testing: Cable Tiers (`cabletiers`)

- **Target:** Horizon Nightly `nightly-2026-12-25-0342a42` (MC `26.4.1`, API `0.2`, mixins `4b21053b491513f3991272cca1898e39889de06c`)
- **Source Jar:** `/home/dawn/Desktop/atm10A server files/mods/cabletiers-neoforge-1.21.1-0.6.15.jar` (MIT)
- **Asset Policy:** `PERMISSIVE_EXTRACT` (MIT textures/models/blockstates/lang/data extracted, `NOTICE` bundled at `.hmod` root, 57 clean-room procedural compat assets replacing `refinedstorage:block/*` refs, 128 disk interface models converted from custom NeoForge loaders, `assets/minecraft/atlases/blocks.json` with 111 explicit sprite entries)
- **Declared Blocks:** **388** (7 types × 4 tiers, 16 dye colors on 6 colorable types + 4 uncolorable interfaces)

## Fixes Applied in This Audit

1. **Texture Audit (`ok=False` → `ok=True`, `tex=100%`):** Qualified 4 unqualified vanilla parent refs (`block/cube` → `minecraft:block/cube` in `models/block/tiered_autocrafter.json`; `block/block` → `minecraft:block/block` in `models/item/{destructor,exporter,importer}/elite_base.json`). Verified 0 unbound `#texture` vars and 0 missing PNGs across all 568 leaf models.
2. **Texture Atlas:** Added `assets/minecraft/atlases/blocks.json` listing all 111 referenced `cabletiers:*` textures as `minecraft:single` entries (0 missing).
3. **Blockstate Verification:** Verified all 388/388 blockstates (132 variant + 256 multipart) match `horizon/block/*.json` declared `state_properties` and `default_state` with 0 mismatches.
4. **MC 26.4.1 Data Schemas:**
   - Converted all **388** loot tables from 1.21.1 (`functions`, float `rolls: 1.0`, `conditions: [...]`) to canonical 26.4.1 (`rolls: 1` int, `condition: {type}`, entry `modifier: {type: "minecraft:copy_components", ...}`).
   - Converted all **384** advancements (`criteria.has_the_recipe.conditions.recipe` → `conditions.recipes`).
   - Moved all **14** `refinedstorage`-dependent recipes (`elite_*` and `ultra_*`) into `mod/src/optional_data.rs` (inline string constants) gated via `Hooks::data_pack_files` on `ctx.mods().get("refinedstorage").is_some()`, leaving **391** standalone recipes with zero `refinedstorage:` references.
5. **Commands & Runtime:**
   - Fixed `cabletiers filter <pos:block_pos> add|remove <entry:greedy_string>` → `<entry:text>` (Horizon `0342a42`'s greedy rest-of-line kind per `horizon-mod-vocab/src/command/types.rs`; both `greedy_string` and `greedy` were rejected). Updated `commands_use_only_supported_horizon_kinds` allowlist to match `types.rs` exactly.
   - Updated `FilterEntry::parse` to accept `/` in resource paths (e.g. `#c:ingots/iron`, `#minecraft:logs_that_burn`) via `is_valid_resource_id`.
   - Resolved player's actual dimension via `player.dimension(host)` in `run_command` and lazily loaded node state from `level.block_state(host, pos)` for `/cabletiers filter|mode|recolor`.
   - Built a per-tick `HashMap<ItemKey, String>` lookup table in `game.rs` instead of scanning `host.item_ids()` per slot per node per tick.
   - Returned leftover items to source slot on partial destination capacity in `transfer_items` (rolling back only if return fails).
6. **MIT Attribution in `.hmod`:** Placed `NOTICE` at `mod/NOTICE` so `cargo-horizon-mod` bundles `NOTICE` at the `.hmod` root.

## Verification Results

1. **Pure-Rust Logic Tests (`tests/logic/`):** **15 passed, 0 failed** (0 warnings)
   - Original 13 tests plus `filter_entry_parses_slash_tags_and_rejects_malformed` and `disk_interface_and_interface_state_properties_match_registry`.
2. **FakeHost SDK Tests (`mod/`):** **6 passed, 0 failed** (0 warnings)
   - Original 3 tests plus `commands_use_only_supported_horizon_kinds`, `optional_data_gates_all_14_refinedstorage_recipes`, and `run_command_handles_info_stats_filter_mode_and_recolor`.
3. **Texture Audit (`scaffold/texture_audit.py cabletiers`):**
   - `tex=100% ok=True blk=388/388 itm=388/388 furn=0 fb=0 ldr=0(up:128) mtex=0 arr=0`
4. **Pack & Check (`bash ports/cabletiers/check.sh`):**
   - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/cabletiers.hmod` (`1,251,075` bytes, 3,184 entries, `NOTICE` bundled)
   - SHA-256: `470324e9348c3086d000d8889095020569defc17ee3f131d99860630da7a6b98`
   - Native library: `libcabletiers.so` built cleanly against pinned SDK `0342a42bd827`
   - Nightly compatibility: `portable`
   - Built `.hmod` self-audit: `data_ns=['cabletiers', 'minecraft']`, `asset_ns=['cabletiers', 'minecraft']`, `atlas sources=111 missing=[]`, `active recipes=391 rs=0`, `loot=388 bad=0`, `adv=384 bad=0`, `unqualified parents=[]`, `NOTICE` present, `horizon-mod.toml` matches disk.

## Headless Live Spec (`tests/headless_spec.json`)

Updated to open-air `y=100` (with `fill -2 99 -2 14 103 2 minecraft:air` clearance):
- Places representative blocks from **all 7 families** (`mega_exporter`, `creative_autocrafter`, `elite_importer`, `ultra_constructor`, `mega_destructor`, `ultra_disk_interface`, `elite_interface`) and asserts block states.
- Asserts `loot give @s mine` drops for `cabletiers:mega_exporter` and `cabletiers:ultra_disk_interface`.
- Exercises `/cabletiers info`, `/cabletiers stats mega interface`, `/cabletiers filter add/list/mode/remove` (with `#c:ingots/iron`), `/cabletiers mode`, and `/cabletiers recolor` (`cabletiers:red_mega_exporter`).
- Forbids `failed to load mod.*cabletiers`, `panicked at.*cabletiers`, `command was left out: \`cabletiers`, `invalid data file.*cabletiers`, and `recipes: cabletiers:.*skipped:`.
