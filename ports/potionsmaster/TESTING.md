# Testing: PotionsMaster (`potionsmaster`)

- **Mode:** `native` | **Asset policy:** `ARR_USE_JAR` (100% clean-room Rust + procedural assets; zero byte-identical files copied from upstream jar)
- **Status:** `checked` | **Parity:** ~95%
- **Pinned Horizon:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC 26.4.1)
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/potionsmaster.hmod` (122,505 bytes, 318 entries, SHA-256 `b1512cc2f053b40e9fc350967e43e082c875b73990127d28d6bea6c3b07cc00f`, `portable`)
- **Upstream Jar:** `potionsmaster-21.1.113-1.0.1.jar` (SHA-512 verified: `2e48b0f803da444f23f6b152637f0c62fd6cd1ce4fbe37d6cace7ae59830119bd8bd8967ee4b4b77bf16af3a63822ad9a46082448f2453ed1e9cb6450559ed10`)

## What Was Audited & Fixed
- **CRITICAL FIX — All 66 Brewing Recipes (`mod/src/optional_data.rs` + `Hooks::data_pack_files` + `Hooks::recipe_property_sets`):**
  - Previously, the 22 `*_sight_potion_brewing.json` files lived in static `mod/data/potionsmaster/recipe/`, where Horizon's `Brewing::load` ignored them (`!id.starts_with("minecraft:brewing/")`) and the generic mod recipe validator skipped every single one with `reagent: invalid ingredient null`!
  - Moved all brewing recipes into `mod/src/optional_data.rs` emitted via `Hooks::data_pack_files` under `recipe/minecraft:brewing/potionsmaster_<ore>_sight_{base,splash,lingering}` matching Horizon 26.4.1's `Brewing::load` schema.
  - Added **splash** (`minecraft:gunpowder`) and **lingering** (`minecraft:dragon_breath`) follow-up brewing recipes for all 22 OreSight potions (**66 brewing recipes total**).
  - Registered all 22 calcinated powders in `minecraft:brewing_reagent` via `Hooks::recipe_property_sets`.
- **CRITICAL FIX — 12 Cross-Mod ATM10A Ore Recipes (`mod/src/optional_data.rs`):**
  - Previously, 12 static recipes referenced unresolved `#c:ores/*` tags (`allthemodium`, `aluminum`, `lead`, `nickel`, `osmium`, `platinum`, `silver`, `tin`, `unobtainium`, `uranium`, `vibranium`, `zinc`), spamming `recipes: invalid ingredient (unresolved tag or malformed input)`.
  - Moved them inline into `mod/src/optional_data.rs`, emitted conditionally via `Hooks::data_pack_files` only when `host.loaded_mod_ids()` contains the owning mod (`allthemodium` for 3 ores, `alltheores` for 9 ores), using the exact `spec.recipe_item` from ATM10A `config/potionsmaster/*.json`.
- **Parity Fix — Diamond, Emerald, and Pestle Recipes:**
  - Updated `diamond` (`minecraft:diamond`), `emerald` (`minecraft:emerald`), and `pestle` (`o: minecraft:diamond`) from `*_block` to match ATM10A `config/potionsmaster/{diamond,emerald}.json` and upstream `data/potionsmaster/recipe/pestle.json`.
- **Texture Atlas & Lang Parity:**
  - Emitted clean-room `assets/minecraft/atlases/blocks.json` listing all 3 block textures + 49 item textures (52 `minecraft:single` entries).
  - Updated `item.potionsmaster.gallbladder` to `"Polar Bear Gall Bladder"` and added upstream tooltip lang keys (`bezoar.effect`, `bladder.effect`, `charcoal.effect`, `quick.snack`).
- **Expanded `tests/headless_spec.json`:**
  - Open-air `y=100` (`tp @s 0 101 0`, `setblock 0 100 0 potionsmaster:tile_mortar`, `setblock 2 100 0 minecraft:diamond_ore`), asserts `Found 1 Diamond ore block`, tests `netherite` alias and unknown-ore error, gives all core items + potion, breaks mortar with `destroy`, and forbids `recipes: invalid ingredient` and `invalid data file`.

## What Was Ported
- **Declared Blocks (1):** `potionsmaster:tile_mortar` (hardness 2.0, resistance 2.0, `minecraft:stone` sounds, shape `[3,0,3] -> [13,5,13]`, max stack 1, loot table with pool-level singular `condition` and int `rolls`, pickaxe tag).
- **Items (49 + 1 block item = 50 item defs):** `pestle` (reusable crafting remainder, max stack 1), `ender_powder` (max stack 16), cure foods (`bezoar` -> Poison, `gallbladder` -> Mining Fatigue, `activated_charcoal` -> Wither; nutrition 1, saturation 1.0, always edible, 0.8s fast consume, native `minecraft:remove_effects` + `living_entity_use_item_finish` hook), 22 base ore powders, and 22 calcinated ore powders.
- **22 ATM10A OreSight Mob Effects & Potions:** exact RGB colors, 2500t (125s) amp 0, 18x18 eye icons, through-walls wireframe X-ray rendering in `render_level_stage(AfterLevel)` honoring `WorldDrawContext::usage()` line budget.
- **Commands:** `/potionsmaster list`, `/potionsmaster info <ore:id>`, `/potionsmaster scan <ore:id>` (accepting both `CommandArgumentValue::Id` and `String`).
- **Static Data:** 1 block, 49 items, 22 mob effects, 22 potions, 35 recipes (3 core + 10 vanilla ore powders + 22 blasting), 1 loot table, 1 pickaxe block tag, 1 creative tab. Zero unresolved `#c:` tags, zero static `minecraft:brewing` files.
- **Dynamic Data (`data_pack_files`):** 66 `minecraft:brewing` recipes (base/splash/lingering × 22) + 12 mod-gated cross-mod ore powder recipes.

## Verification Results
- `tests/logic`: **9/9 passed, 0 warnings**
  - `mod_id_and_all_ore_ids_are_valid_and_unique`
  - `lookup_helpers_match_aliases_and_effect_ids`
  - `brewing_and_curing_rules_match_upstream`
  - `scan_bounds_clamp_to_world_height`
  - `rescan_hysteresis_and_effect_changes`
  - `sort_cap_and_line_budget`
  - `vanilla_ore_fallback_and_info_formatting`
  - `recipe_items_match_atm10a_and_partition_cleanly`
  - `brewing_tiers_and_json_schema_match_horizon`
- `mod` (`FakeHost` + `testing::with_mods`): **9/9 passed, 0 warnings**
  - `registers_cleanly_on_fake_host`
  - `registers_expected_commands_and_parts`
  - `client_disconnect_clears_ore_sight_cache`
  - `handle_command_list_and_info`
  - `wireframe_lines_are_through_walls_and_exact_count`
  - `client_scan_state_marks_dirty_and_clears`
  - `data_pack_files_emits_brewing_and_gates_cross_mod_recipes`
  - `brewing_reagent_property_set_includes_all_calcinated_powders`
  - `handle_command_aliases_errors_and_scan`
- `texture_audit.py potionsmaster`: **`tex=100% ok=True blk=1/1 itm=50/50 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`**
- Static JSON audit: **236/236 JSON files valid, 0 issues** (0 `#c:` tags, 0 static brewing recipes)
- `cargo-horizon-mod build` + `check` (on `mod/`): **PASS (`Nightly compatibility: portable`)**; synced to `dist/potionsmaster.hmod` (122,505 B, 318 entries).
- Note on `cargo-horizon-mod check <file.hmod>`: reports `jar potionsmaster 1.0.1 (2e48b0f803da): not found by SHA-512` only because the ATM10A jar isn't staged in `cargo-horizon-mod`'s default lookup path; SHA-512 of `/home/dawn/Desktop/atm10A server files/mods/potionsmaster-21.1.113-1.0.1.jar` matches `horizon-mod.toml` identically.
- Live headless run (`wave_verify.py` / `visual_block_check.py`): pending `@verifier` once Horizon `run-leases` is refreshed (`#383`).

## Known Gaps
- Arbitrary user-added `config/potionsmaster/*.json` files are not dynamically loaded at runtime; all 22 ATM10A ores are compiled in.
- Through-walls OreSight outlines respect Horizon's per-view `WorldDrawContext` line capacity (nearest-first prioritization).
- Live headless re-verification pending `@verifier` after `run-leases` refresh.
