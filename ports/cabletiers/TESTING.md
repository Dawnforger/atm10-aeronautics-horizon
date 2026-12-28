# Testing: Cable Tiers (`cabletiers`)

- **Target:** Horizon Nightly `nightly-2026-12-25-0342a42` (MC `26.4.1`, API `0.2`, mixins `4b21053b491513f3991272cca1898e39889de06c`)
- **Source Jar:** `/home/dawn/Desktop/atm10A server files/mods/cabletiers-neoforge-1.21.1-0.6.15.jar` (MIT)
- **Asset Policy:** `PERMISSIVE_EXTRACT` (MIT textures/models/blockstates/lang/data extracted + 57 clean-room procedural compat assets replacing `refinedstorage:block/*` refs + 128 disk interface models converted from custom NeoForge loaders)

## Verification Results (`bash ports/cabletiers/check.sh`)

1. **Pure-Rust Logic Tests (`tests/logic/`):** **13 passed, 0 failed** (0 warnings)
   - `smoke_mod_id_valid`
   - `enumerates_and_roundtrips_all_388_blocks` (all 388 unique IDs, rejects invalid defaults/non-colorable interfaces/foreign namespaces)
   - `exact_default_config_energy_and_speed` (`DefaultConfig.USAGE_MAP` & `SPEED_MAP`)
   - `exact_slot_counts_and_stack_upgrades` (`CableTiers.filterSlotsCount`, `interfaceSlotsCount`, `playerInventoryY`, `STACK_UPGRADE_MAP`)
   - `interface_transfer_quota_matches_upstream` (`50x`, `100x`, `200x`, `i64::MAX`)
   - `autocrafter_tick_rate_matches_upstream` (exact `base / speed(tier)` table across upgrades 0–5)
   - `effective_transfer_rates_scale_with_tier_and_upgrades`
   - `recoloring_handles_default_and_non_colorable_blocks`
   - `import_mode_evaluates_all_five_modes`
   - `advanced_filter_supports_tags_fuzzy_capacity_and_modes` (items, `#tag`, dedup, allowlist/blocklist, tier cap, default/round-robin/deterministic random scheduling)
   - `sided_input_config_overrides_and_defaults`
   - `node_state_tick_and_mode_cycling`
   - `direction_offsets_and_opposites`
2. **FakeHost SDK Tests (`mod/`):** **3 passed, 0 failed** (0 warnings)
   - `registers_all_388_blocks_cleanly_on_fake_host`
   - `state_preserves_filter_and_upgrades_across_recolor`
   - `tier_stats_formatter_reports_exact_upstream_values`
3. **Content Build (`tools/build_content.py`):**
   - `blocks=388` (`data/cabletiers/horizon/block/*.json` + `assets/cabletiers/items/*.json` + creative tab)
   - `data={'copied': 1233, 'skipped_cond': 0, 'skipped_recipe_type': 0, 'invalid_json': 0}`
   - `recipes_26=405` (21 shaped + 384 shapeless converted to 26.4.1 compact strings, `c:dyes/*` → `minecraft:*_dye`)
   - `assets=1120`, `disk_models_fixed=128`, `compat_assets=57`
   - Verified zero remaining `refinedstorage:`, `"loader"`, or `c:dyes` references in `mod/assets/`.
4. **Pack & Check (`cargo-horizon-mod build` + `check`):**
   - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/cabletiers.hmod` (`1,253,659` bytes)
   - Native library: `libcabletiers.so` built cleanly against pinned SDK `0342a42bd827`
   - SHA-256: `ce3c57b7a23feb3d473cc224c65400b761a087207beafe939078ebb09d5acc1a`
   - Nightly compatibility: `portable`

## Headless Live Spec (`tests/headless_spec.json`)

Prepared (awaiting wave-level `horizon-launcher native-build`):
- Gives and asserts `cabletiers:mega_exporter` and `cabletiers:elite_interface` in inventory.
- Places `cabletiers:mega_exporter[direction=east]` and `cabletiers:creative_autocrafter[active=true,direction=up]` and asserts block states.
- Runs `/cabletiers info` (asserts `blocks=388`).
- Runs `/cabletiers stats mega interface` (asserts `quota=200x`).
- Runs `/cabletiers recolor 0 70 0 red` and asserts block transitions to `cabletiers:red_mega_exporter`.
- Forbids `failed to load mod.*cabletiers` and `panicked at.*cabletiers`.
