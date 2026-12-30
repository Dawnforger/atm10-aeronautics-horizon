# Testing: Rechiseled: Chipped (`rechiseled_chipped`)

- **Mode:** `native` (`api = "0.2"`, `capabilities = ["registries"]`, portable nightly build)
- **Asset policy:** `ARR_USE_JAR` (All Rights Reserved — zero upstream files copied into `mod/` or `.hmod`)
- **External jar layer:** `[[jar]]` in [horizon-mod.toml](mod/horizon-mod.toml) pointing to `rechiseled_chipped-2.0-1.21.1.jar` (`v1.3`, SHA-512 `4cd04802d016f1751e5388f878954ad278a3f453e54b09354efc306ded7bbd99002f3db88fcf470d57c5e918e1486426a9014e7c9ed99ff4187276567615d4d0`), `take = ["data/rechiseled_chipped/chiseling_recipes", "assets/rechiseled_chipped"]` (275 `rechiseled:chiseling` JSON files, 273 unique `minecraft:` bases with `torch`/`redstone_torch` duplicated as wall variants, 6,865 unique `chipped:` items — 6,865/6,865 present in `ports/chipped/mod/src/catalog.rs`; `assets/rechiseled_chipped/lang/en_us.json` is empty `{}`).
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/rechiseled_chipped.hmod` (26,776 bytes, 7 clean-room entries, SHA-256 `df67b4ef39324c9c46227ad5b5f4686a261e8f0736d554bdbbdfd6db5e7bc57c`)

## Audit Findings & Fixes Applied

1. **Added `ServerReloadListener` for `chiseling_recipes` (`mod/src/lib.rs`, `mod/src/game.rs`):** Registers `rechiseled_chipped:chiseling_recipes` with `FileToIdConverter::json("chiseling_recipes")` in `add_server_reload_listeners`, parses `data/*/chiseling_recipes/*.json` from enabled packs / `[[jar]]` (skipping malformed entries without aborting reload), and merges reload data with `host.recipes_of_type("rechiseled:chiseling")` so `level_load`/`tags_updated` refreshes never wipe reloaded recipes.
2. **Removed unnecessary `rechiseled_loaded` gate on `host.recipes_of_type` (`mod/src/game.rs`):** Safe per Horizon `RecipesHost::recipes_of_type` contract (returns empty when unused) and supports datapack/peer recipes cleanly.
3. **Switched command ID arguments to `<item:id>` / `<from:id> <to:id>` and added `group <group:id>` (`mod/src/lib.rs`, `mod/src/game.rs`):** Allows inspecting `chipped:*` and `rechiseled_chipped:*` IDs even when peer `chipped` is absent, while retaining `CommandArgumentValue::Item` support.
4. **Fixed `rules.rs` edge cases:**
   - Normalized `base_item` before inserting into `ChiselingIndex::bases` so bare `"stone"` and `"minecraft:stone"` do not double-count `unique_bases`.
   - Added `JsonParser::parse_optional_string` so JSON `null` values in optional `connecting_item`/`connecting_block`/`slab`/`stairs` fields parse cleanly instead of erroring.
   - Added `parse_chiseling_recipe_bytes`, `base_of_group`, `groups_for`, and `shared_groups` for reload parsing and torch/wall_torch group diagnostics.
5. **Synced `tools/build_content.py` `TAKE_PREFIXES`** to match `mod/horizon-mod.toml` (`["data/rechiseled_chipped/chiseling_recipes", "assets/rechiseled_chipped"]`).

## Automated Checks

All checks passed with 0 errors and 0 warnings:

1. **Pure-Rust logic tests (`tests/logic/`):** **12/12 passed**
   - Resource id validation, normalization, `rechiseled_location`, `parse_jar_recipe_id`
   - `ChippedDataRegistry` deduplication + standing/wall torch pair handling (`from_chipped_data`, `group`, `clear`)
   - Legacy `item` and modern `block`/`connecting_block`/`slab`/`stairs` JSON parsing, round-trip serialization, error rejection
   - `parse_chiseling_recipe_bytes` (valid UTF-8 + invalid UTF-8) and `null` optional fields
   - Normalized `base_item` deduplication, `base_of_group`, `groups_for`, `shared_groups`, and `overwrite: true` cleanup
   - `filter_available`, deterministic `paginate_groups`, `ScrollState` thumb metrics on 79-entry `mud` palette, and upstream jar constants
2. **Horizon `FakeHost` SDK tests (`mod/src/lib.rs`):** **5/5 passed**
   - `registers_cleanly_and_pushes_all_commands` (all 5 usages)
   - `registers_chiseling_recipes_server_reload_listener` (`rechiseled_chipped:chiseling_recipes`, `chiseling_recipes` + `.json`)
   - `status_command_reports_reload_and_host_metrics` (before reload, merged reload+host, empty host refresh preserving reload data)
   - `lookup_check_group_and_list_commands_accept_id_and_item_args` (`id` + `Item`, torch/wall_torch shared groups, invalid id rejection, `group` hit/miss, `list` page 1 and empty page 99)
   - `unrelated_command_returns_continue`
3. **Content build (`tools/build_content.py`):** Verified `mod/assets/` and `mod/data/` stay empty (ARR compliance); idempotently wired `[[jar]]`.
4. **Pack & check (`cargo-horizon-mod build` / `check`):** Portable nightly build, `jar rechiseled_chipped 1.3 (4cd04802d016): verified`.
5. **Texture audit (`scaffold/texture_audit.py rechiseled_chipped`):** `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` (`applicable: false`, `visual: n/a`).

## ARR Audit

`dist/rechiseled_chipped.hmod` contains only 7 clean-room entries: `Cargo.lock`, `Cargo.toml`, `horizon-mod.toml`, `src/game.rs`, `src/lib.rs`, `src/rules.rs`, `uses.json`. `mod/assets/` and `mod/data/` are empty. `features = ["testing"]` is present only in `[dev-dependencies]` of `mod/Cargo.toml`.

## Headless Live Verification

- Spec expanded in [tests/headless_spec.json](tests/headless_spec.json) (16 steps) exercising all 5 subcommands: `status` (`jar_layer=...` + `reload_applied=`), `list 1`, `list 999` (`page 999 empty`), `lookup minecraft:acacia_planks`, `check minecraft:mud chipped:mud_bricks`, `check minecraft:torch minecraft:torch` (`NO shared chiseling group`), and `group rechiseled_chipped:redstone_wall_torch`.
- Status: **pending `@verifier`'s live `wave_verify.py` run** on the rebuilt `.hmod`.

## Known Gaps

1. Live `ServerReloadListener` delivery of `[[jar]]` `data/rechiseled_chipped/chiseling_recipes/*.json` has not yet been tested in-engine (pending `wave_verify.py`).
2. Horizon's `rechiseled` port currently uses a static 44-family Rust index instead of registering/loading `rechiseled:chiseling` recipes dynamically, so `rechiseled`'s chisel menu does not yet merge `rechiseled_chipped`'s 6,865 `chipped:` variants (all 6,865 exist in `ports/chipped/mod/src/catalog.rs`).
3. NeoForge mixins (`MixinChipped`, `MixinChippedModBlocks`) have no Horizon equivalent; clean-room Rust mirrors their semantics in `rules::ChippedDataRegistry`.
4. Upstream `neoforge.mods.toml` mentions a scrollbar, though the 1.21.1 jar contains no scrollbar/client mixin class; clean-room `ScrollState` math is implemented in `rules.rs`, and `screen_mouse_scrolled_pre` tracks wheel offset passively without intercepting other screens.
