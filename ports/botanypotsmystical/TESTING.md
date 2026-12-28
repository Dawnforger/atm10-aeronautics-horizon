# Testing — BotanyPots-Mystical (`botanypotsmystical`)

## Summary

- **Mode:** `native` (Horizon Nightly `nightly-2026-12-25-0342a42`, MC 26.4.1)
- **Asset policy:** `PERMISSIVE_EXTRACT` (LGPL v2.1; upstream attribution in `UPSTREAM-license_botanypotsmystical.txt`)
- **Status:** `check_passed` (awaiting orchestrator wave-level `native-build` for live headless run)
- **Estimated parity:** 78%
- **Nightly compatibility:** `portable` (`libbotanypotsmystical.so` built cleanly)
- **Package:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/botanypotsmystical.hmod` (75,726 bytes, SHA-256 `abbaad61963d7527b515be9872f04a4e737d6e571961002b9693dd8adf2b22e7`)

## Verification Run (`bash ports/botanypotsmystical/check.sh`)

1. **Pure-Rust logic tests (`tests/logic/`):** `11 passed; 0 failed`
   - Identifier and resource location validation
   - Exact `TierConfig` tick-rate formula (`1200 + floor(max(0, tier - 1) * 0.25 * 1200)`) for tiers `-3..=6`
   - Hierarchical expansion of all 7 `botanypotsmystical:soil/*` tags (with/without Insanium)
   - `SOIL_TIERS` map lookup respecting `mysticalagradditions` presence
   - Mystical Agriculture `Crop.getSecondaryChance(INFERIUM_FARMLAND)` math (effective farmland bonus, overrides, clamping, tier disable)
   - `resolve_mystical_crop` default soil + 5-entry drop table
   - Crux `CompoundIngredient` union soil + config toggles (`require_soil_tier`, `allow_seed_drops`, `allow_fertilized_essence_drops`)
   - Tier 6 fallback to `insanium_farmland` item when `mysticalagradditions` is absent
   - `secondary_seed_drops` suppressing only bonus seed drop
   - TOML config round-trip, clamping, and error handling for `/botanypotsmystical set`
   - Upstream & Horizon-normalized recipe JSON generation, `parse_mystical_crop_recipe`, soil recipe JSON, and dirt tag JSON
2. **FakeHost SDK tests (`mod/`):** `6 passed; 0 failed`
   - `register_configs` (2 TOML files) and `register_commands` (6 usages + `bpm` alias + op level 2 on `set`)
   - `data_pack_files` emitting `tags/botanypots:item/soil/dirt` overlay without panicking on `Packages` phase (`ctx.mods()` cached during `register`)
   - `build_data_pack_overlays(true)` emitting 1 dirt tag + all 12 `botanypots:block_derived_soil` recipes
   - Generated `data_catalog.rs` counts (`154` crops, `12` soils, `6` dirt tag entries)
   - `apply_config_text` updates, foreign mod isolation, and tier overrides
   - Full `run_mod_command` execution for `status`, `soils`, `tiers`, `generate`, `resolve`, `set`, and `Flow::Continue` for unrelated commands
3. **Content build (`python3 tools/build_content.py`):**
   - `[PERMISSIVE] crops=154 soils=12 dirt_tag_entries=6 licenses=['UPSTREAM-license_botanypotsmystical.txt']`
4. **Package & check (`cargo-horizon-mod build` + `check`):**
   - Passed; `data/` contains only owned namespace `botanypotsmystical` (154 recipes + 7 item tags); `features = ["testing"]` only in `[dev-dependencies]`.

## Headless Spec (`tests/headless_spec.json`)

Tests live server commands after wave `native-build`:
- `botanypotsmystical status` -> contains `catalog_crops=154`
- `botanypotsmystical soils` -> contains `mysticalagradditions:dragon_egg_crux (+50%)`
- `botanypotsmystical tiers` -> contains `mysticalagriculture:5 (val=5): 2400t`
- `botanypotsmystical generate mysticalagriculture:inferium` -> contains `"crop_id":"mysticalagriculture:inferium"`
- `botanypotsmystical resolve mysticalagriculture:diamond 5` -> contains `#botanypotsmystical:soil/supremium`
- `botanypotsmystical set require_soil_tier false` -> contains `require_soil_tier = false`
- `botanypotsmystical resolve mysticalagriculture:diamond 5` -> contains `#botanypots:soil/dirt`
- Forbidden log patterns: load failure, panic, and `both use the namespace` collision fence.

## Known Gaps

See `STATUS.json["gaps"]` for exact Horizon 0342a42 API / cross-mod interop gaps (`content::clash`, `bookshelf:load_conditions`, cross-mod `BotanyPotsPlugin` / `CropRegistry` / `ModConfigs` SPI, and runtime `AgingDisplayState` / `SimpleDropProvider` registration).
