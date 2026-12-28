# Testing: Sophisticated Backpacks (`sophisticatedbackpacks`)

## Mode & Policy
- **Mode:** `native` (Rust + Horizon 26.4.1 `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`)
- **Asset policy:** `ARR_USE_JAR` — **zero** upstream textures, models, sounds, or lang files copied from the jar. All 6 backpack blocks, 65 upgrade/base items, procedural 16×16 RGBA textures, blockstates, block/item models, 26.4.1 `assets/sophisticatedbackpacks/items/*.json`, clean-room `en_us.json`, loot tables, tags, creative tab, and 59 recipes are generated clean-room by [tools/build_content.py](tools/build_content.py).

## Automated Checks Run (`bash check.sh`)
1. **Pure-Rust Logic Tests (`tests/logic/`):** **11 passed, 0 failed** (0 warnings)
   - `backpack_tier_exact_defaults_match_jar`: exact slots (`27/45/54/81/108/120`), upgrade slots (`1/1/2/3/5/7`), hardness (`0.8`), explosion resistance (`0.8`, Netherite `1200.0`), page counts (`1/1/1/2/2/3`).
   - `page_bounds_cover_all_slots_without_gaps`: contiguous non-overlapping 54-slot menu pages.
   - `upgrade_catalog_and_stack_multipliers_exact`: exact `ModItems` multipliers (`1.5x, 2x, 4x, 8x, 16x, 2147483647x, 0.125x, 0.0625x, 0.03125x`) and magnet ranges (`3`, `5`).
   - `install_toggle_remove_and_slot_limit`: slot cap enforcement, toggle, removal.
   - `stack_multiplier_and_tank_battery_formulas`: multiplicative stacking, Tank (`4000 mB/row * max(1, mult*5)`), Battery (`10000 FE/row * max(1, mult*5)`), Omega clamp to `i32::MAX`.
   - `stack_downgrade_scales_below_64_min_1`.
   - `nesting_blocked_without_inception_upgrade`.
   - `filters_void_safety_and_feeding_selection`: empty void allow-list never voids items; best-fit food selection.
   - `meta_round_trip_encode_decode`: deterministic `v1;...` serialization and malformed fallback.
   - `dye_mixing_comparator_and_xp_mending_math`: RGB mixing, comparator `0..=15`, XP Pump `5 XP max / 1 XP = 2 durability`.
   - `compact_rules_and_command_parser`: 3×3 / 2×2 rules, `/sbp` parser, `should_magnet` / `should_compact` / `should_refill`.
2. **FakeHost SDK Tests (`mod/src/lib.rs`):** **5 passed, 0 failed** (0 warnings)
   - `registers_all_backpacks_and_upgrades_cleanly_on_fake_host`
   - `sbp_list_command_returns_all_tiers`
   - `meta_nbt_round_trips_through_item_stack`
   - `format_info_and_unknown_command_handling`
   - `register_installs_all_parts_and_commands_cleanly`
3. **Content Build (`tools/build_content.py`):** **OK**
   - 6 backpack blocks, 65 upgrade/base items (verified exact 1:1 parity with Rust `UPGRADE_SPECS`), 294 valid JSON files, 0 invalid JSON files, 59 validated recipes, all block `sounds` set to `"minecraft:white_wool"`.
4. **Package & Check `.hmod` (`cargo-horizon-mod build` + `check`):** **OK**
   - `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/sophisticatedbackpacks.hmod`
   - Size: `163,459` bytes | Entries: `384` | Namespaces: `["sophisticatedbackpacks"]` only
   - Native library built: `libsophisticatedbackpacks.so` (portable)
   - SHA-256: `6af3f1aeebb0372ea92bae6a76303115172e024188abe06811a6d90553ee02eb`

## Live Headless Status
- `tests/headless_spec.json` updated with real `/sbp list`, `/sbp give sophisticatedbackpacks:iron_backpack`, `/sbp install sophisticatedbackpacks:magnet_upgrade`, and `/sbp info` checks.
- Native build (`horizon-launcher native-build`) is intentionally deferred to the orchestrator wave-level build.

## Known Gaps (Horizon 0342a42)
See `STATUS.json["gaps"]` for the complete honest list (no Curios slot/3D back render, chest-menu pagination instead of custom side-tab GUI, container slot cap <=99 vs virtual stack multipliers, magnet dropped-item entity extraction, special NBT-copying recipe serializers, block-tick & secondary upgrade UIs/capabilities).
