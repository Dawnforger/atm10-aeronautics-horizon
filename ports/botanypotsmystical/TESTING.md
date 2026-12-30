# Testing — BotanyPots-Mystical (`botanypotsmystical`)

## Summary

- **Mode:** `native` (Horizon Nightly `nightly-2026-12-25-0342a42`, MC 26.4.1)
- **Asset policy:** `PERMISSIVE_EXTRACT` (LGPL v2.1; upstream license/notice bundled at `LICENSE`, `NOTICE`, `data/botanypotsmystical/license/{license,notice}.txt`, plus upstream 246-byte `icon.png`)
- **Status:** `check_passed` (awaiting `@verifier` `wave_verify.py` run on rebuilt `.hmod` & expanded spec)
- **Proposed parity:** 78%
- **Nightly compatibility:** `portable` (`libbotanypotsmystical.so` built cleanly)
- **Package:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/botanypotsmystical.hmod` (97,251 bytes, 174 entries, SHA-256 `ed13e57bbcf8ec115226648ae3973d4d7e6100f17eee0cb347df5ceee6281b30`)
- **Upstream jar:** `botanypotsmystical-neoforge-1.21.1-21.1.12.jar` (SHA-512 `e328c7abc75ca2856c3078be082c1bb4651498cf299a2873ae0358b86ee588b561dd9b24aa14bfd68e532c86d8c4982415e28d81f493ba67f99d4039c3157d3a`)

## Deep Audit Fixes Applied

1. **Bundled LGPL-2.1 attribution & logo inside `.hmod` + fixed `Cargo.toml` license:**
   - Updated `mod/Cargo.toml` `license = "MIT"` → `license = "LGPL-2.1-only"` to match `horizon-mod.toml` and upstream LGPL v2.1.
   - Updated `tools/build_content.py` to bundle `mod/LICENSE`, `mod/NOTICE`, `mod/data/botanypotsmystical/license/{license,notice}.txt`, and upstream `logo_botanypotsmystical.png` → `mod/icon.png` inside the packaged `.hmod`.
2. **Eliminated 4× `Couldn't load tag botanypots:soil/dirt` log errors on Horizon `0342a42`:**
   - Prior live run logged 4× missing-reference errors because `tags/botanypots:item/soil/dirt` emitted the 5 `mysticalagriculture:*_farmland` entries with `required: true` even when `mysticalagriculture` was absent.
   - Added `game::build_data_pack_overlays_for(include_soil_recipes, mystical_agriculture_loaded)` so farmland entries are marked `"required": false` when `mysticalagriculture` is absent and preserve exact upstream `required` flags once `mysticalagriculture` is loaded.
3. **Auto-attached crux soil blocks and default tier 6 in `/botanypotsmystical resolve`:**
   - Verified 1:1 mapping between all 6 `mysticalagradditions` crops in `JAR_CROPS` and the 6 crux soil blocks in `JAR_SOILS`; added `rules::crux_block_for_crop` and wired it into `resolve` (defaulting omitted tier to 6 for crux crops).
4. **Full bytecode audit of all 9 upstream Java classes (`javap`) & 174 data files:**
   - Confirmed exact match for `BotanyPotsMysticalMod`, `MysticalBotanyPotsContent`, `MysticalBotanyPotsPlugin`, `MysticalCropGenerator`, `Config` (documented exact Prickle paths `botanypots-mysticalagriculture/general` and `botanypots-mysticalagriculture/tiers/<ns>/<path>`), `General`, `TierConfig`, `MysticalCrop`, and `NeoForgeMod`.
   - Verified all 154 `mystical_crop` recipes have `block_id = mysticalagriculture:{name}_crop` and `seed_id = mysticalagriculture:{name}_seeds` (136 `mysticalagriculture`, 12 `mysticalcustomization`, 6 `mysticalagradditions`) plus 12 `block_derived_soil` recipes and 8 tag files (7 owned + 1 overlay).

## Verification Run (`bash ports/botanypotsmystical/check.sh`)

1. **Pure-Rust logic tests (`tests/logic/`):** `16 passed; 0 failed`
   - Identifier and resource location validation
   - Exact `TierConfig` tick-rate formula for tiers `-3..=6`
   - Hierarchical expansion of all 7 `botanypotsmystical:soil/*` tags (with/without Insanium)
   - `SOIL_TIERS` map lookup respecting `mysticalagradditions` presence
   - Mystical Agriculture `Crop.getSecondaryChance(INFERIUM_FARMLAND)` math, overrides, clamping, tier disable
   - `resolve_mystical_crop` default soil + 5-entry drop table
   - Crux `CompoundIngredient` union soil + config toggles
   - Tier 6 fallback to `insanium_farmland` item when `mysticalagradditions` is absent
   - `secondary_seed_drops` suppressing only bonus seed drop
   - TOML config round-trip, clamping, and error handling
   - Upstream & Horizon-normalized recipe JSON generation, `parse_mystical_crop_recipe`, soil recipe JSON, dirt tag JSON
   - All 6 `crux_block_for_crop` mappings (and `None` for non-crux crops)
   - `fertilized_essence_drop_chance = 0.0` omitting the fertilized essence drop
   - `GeneralConfig::set_key` covering all 5 keys
   - `TierConfigStore::merge_toml` rejecting invalid resource locations and non-positive tick rates
   - `parse_mystical_crop_recipe` whitespace/nested-object safety and all-optional dirt tag JSON
2. **FakeHost SDK tests (`mod/`):** `9 passed; 0 failed`
   - `register_configs` (2 TOML files) and `register_commands` (6 usages + `bpm` alias + op level 2 on `set`)
   - `data_pack_files` emitting all-optional `tags/botanypots:item/soil/dirt` without `mysticalagriculture` (and preserving exact upstream required flags when loaded)
   - `build_data_pack_overlays(true)` emitting 1 dirt tag + all 12 `botanypots:block_derived_soil` recipes
   - Generated `data_catalog.rs` counts (`154` crops, `12` soils, `6` dirt tag entries)
   - `apply_config_text` updates, foreign mod isolation, and tier overrides
   - Full `run_mod_command` execution for `status`, `soils`, `tiers`, `generate`, `resolve`, `set`, and `Flow::Continue` for unrelated commands
   - `resolve` auto-attaching `mysticalagradditions:nether_star_crux` and defaulting omitted tier to 6 (2700t)
   - `bpm status` alias, `generate` for `mysticalcustomization:allthemodium` & synthetic crop IDs, and invalid `set` preserving prior state with failure output
   - Parsing all 154 packaged `mod/data/botanypotsmystical/recipe/**/*.json` files (asserting zero `bookshelf:load_conditions` and 100% catalog match) + `server_about_to_start`/`server_stopping` clearing
3. **Content build (`python3 tools/build_content.py`):**
   - `[PERMISSIVE] crops=154 soils=12 dirt_tag_entries=6 licenses=['UPSTREAM-license_botanypotsmystical.txt']`
4. **Package & check (`cargo-horizon-mod build` + `check`):**
   - Passed (`portable`, 97,251 bytes, 174 entries, `LICENSE`/`NOTICE`/`icon.png` bundled, `data/` owns only `botanypotsmystical`, `features = ["testing"]` only in `[dev-dependencies]`).
5. **Texture audit (`python3 scaffold/texture_audit.py botanypotsmystical`):**
   - `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` (`visual: n/a`, 0 declared blocks).

## Headless Spec (`tests/headless_spec.json` — 47 steps)

Tests live server commands after `@verifier` runs `wave_verify.py`:
- `botanypotsmystical status` (`catalog_crops=154 loaded_recipes=154 soils=12`) and `bpm status` alias
- `soils` (farmlands `+15%`, `+40%` and cruxes `+50%`)
- `tiers` (tiers 1/3/5/6: `1200t`, `1800t`, `2400t`, `2700t`)
- `generate` across all 3 namespaces (`mysticalagriculture:inferium`, `mysticalagradditions:nether_star`, `mysticalcustomization:allthemodium`)
- `resolve` for tier 1 (`20.0%` secondary chance), tier 5 (`#botanypotsmystical:soil/supremium`), and tier 6 crux (`mysticalagradditions:nether_star_crux`, `2700t`)
- `set` toggles for `require_soil_tier`, `fertilized_essence_drop_chance` (`50.0%`), `allow_seed_drops`, `secondary_seed_drops`, `allow_fertilized_essence_drops` verified via `resolve`/`status` and restored to defaults
- Forbidden log patterns include load failure, panic, `both use the namespace`, and `Couldn't load tag botanypots:soil/dirt`.

## Known Gaps

See `STATUS.json["gaps"]` for exact Horizon `0342a42` API and cross-mod interop gaps (`content::clash`, `bookshelf:load_conditions`, `botanypots` v0.2.43 not yet loading dynamic crops/soils, unported `mysticalagriculture`/`mysticalagradditions`, and cross-mod Java SPI).
