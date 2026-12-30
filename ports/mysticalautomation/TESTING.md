# Testing Report: Mystical Automation (`mysticalautomation`)

- **Source Jar:** `/home/dawn/Desktop/atm10A server files/mods/MysticalAutomation-1.21.1-1.0.8.jar` (MIT, BlakeBr0)
- **Upgrade Tier Source:** `/home/dawn/Desktop/atm10A server files/mods/MysticalAgriculture-1.21.1-8.0.29.jar` (`MachineUpgradeTier.class`)
- **Horizon Target:** Nightly `nightly-2026-12-25-0342a42` (MC 26.4.1, SDK `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`)
- **Asset Policy:** `PERMISSIVE_EXTRACT` (`mysticalautomation` namespace only; clean-room `machine_side.png` matching front bevel palette; `LICENSE` and `NOTICE` bundled inside `.hmod`)
- **Declared Blocks / Menus:** **7 blocks**, **7 menus**, **1 creative tab**
- **Built Artifact:** `dist/mysticalautomation.hmod` (`99,245` B, `109` entries, portable, SHA-256 `4ac7cd40af41ea889ff869c9f2298db4d90802c824f87e3a3742488eae4b39e4`)
- **Texture Audit:** `tex=100% ok=True blk=7/7 itm=7/7 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`
- **Estimated Parity:** **78%** (up from `72%` after deep 83-class bytecode audit & parity fixes)

## Deep Audit Fixes Applied (vs. upstream `javap -c -p`)

1. **Infuser chain-infusion output routing (`InfuserTileEntity.tick`):** Fixed output slot routing via `rules::infuser_output_slot(prog_idx, selected)` so intermediate tiers chain into `INPUT_SLOTS[prog_idx + 1]` (`2..=6`) and only the target tier (`prog_idx + 1 == selected`) outputs to slot `8`. Added `idx < selected_index` guard in `infuser_next_index` so lowering `SelectedIndex` resets progress properly.
2. **Infuser & Farmer slot rules (`MenuPart::menu_slot_rules`):** Fixed stale `known_item` lookup to query `host` directly via `game::item_name(host, ...)`. Enforced per-slot essence tier matching on Infuser slots `1..=6` and stack limit `1` on Farmer input slots `0..=2` (matching `FarmerTileEntity.lambda$createInventoryHandler$15`).
3. **Interactive GUI buttons (`screen_click` + `menu_button_valid` + `menu_button`):** Wired clickable tier selector buttons (`0..=5`) in the Infuser screen and `-`/`+` level buttons (`0..=5`, with `0` = Off) in the Enchanternator screen, replacing `InfuserSelectIndexPayload` and `EnchanternatorSelectLevelPayload`.
4. **Fertilizer parity (`FertilizerTileEntity.tick`):**
   - Added real redstone disable via `level.has_neighbor_signal(host, pos)` (`MachineStatus::RedstonePaused`).
   - Fixed scan timing: increments `progress` silently to `op_time` (200t base) before scanning one tile, instead of scanning every tick.
   - Enforced `energy >= fuel_usage` (40 FE) before running.
   - Defaulted `LastScanIndex` to `-1` (matches upstream constructor so index `0` is visited first).
   - Wired real `host.block_states().is_bonemealable(state)` + `level.bone_meal(host, target)` for all bonemealable blocks (keeping `vanilla_crop_max_age` fallback).
5. **Crafter container-item preservation:** Used `matched.remainders` via `game::shrink_slot_with_remainder` so crafting with buckets/containers returns remainders cleanly.
6. **Farmer `OutputFull` data slot:** Fixed slot 5 to report `op_time.saturating_mul(recipe.stages.max(1))` instead of hardcoded `UpgradeTier::None`.
7. **Upstream `"Energy"` NBT key:** Reads `"Energy"` (with legacy `"energy"` fallback) and writes `"Energy"` across all 7 machines.
8. **Common config (`ModConfigs.java`):** Implemented `MachineConfig` (`mysticalautomation-common.toml`) wired to `Hooks::{register_configs, config_loading, config_reloading}` (`[Machines.*] enabled`, `dynamicMysticalAgricultureRecipes`). Machines respect their enable flag in `tick_machine` (`MachineStatus::Disabled`).
9. **Cross-mod recipe gating (`Hooks::data_pack_files` + `src/optional_data.rs`):** Moved the 14 recipes referencing `mysticalagriculture` / `mysticalagradditions` (7 `crafting_shaped` machine recipes + 7 `inferium_seeds_tier_0..6` farmer recipes) out of unconditional `mod/data/` into generated `mod/src/optional_data.rs` (bundled inside `.hmod`, zero `include_bytes!`/`include_str!`). Only the 10 vanilla `farmer/minecraft/*.json` recipes load standalone.
10. **Atlas & attribution packaging:** Added `assets/minecraft/atlases/blocks.json` (`minecraft:single` for all 15 block textures) and bundled `mod/NOTICE` alongside `mod/LICENSE` inside `.hmod`.
11. **Commands (`COMMANDS`):** Expanded to 5 commands with typed `<name:kind>` placeholders (`status`, `recipes`, `machines`, `config`, `info <machine:word>`); updated `run_mod_command` to append `CommandArgumentValue::String` args from `event.command.arguments`.

## Automated Verification (`bash ports/mysticalautomation/check.sh`)

1. **Pure-Rust logic tests (`tests/logic`):** **14 passed, 0 failed** (0 warnings)
   - `machine_constants_match_upstream_jar`
   - `upgrade_tiers_match_mystical_agriculture`
   - `energy_buffer_charges_from_solid_fuel_and_respects_capacity`
   - `solid_fuel_burn_times_cover_common_fuels`
   - `infuser_tier_selection_matches_java`
   - `infuser_output_slot_chains_intermediate_tiers`
   - `button_hit_regions_cover_all_controls_without_overlap`
   - `fertilizer_scanner_covers_full_area_in_front_for_all_facings`
   - `farmer_recipe_matching_and_deterministic_rolls`
   - `farmer_progress_tracks_stages_and_completes`
   - `machine_config_roundtrips_toml_and_defaults_enabled`
   - `optional_recipe_gating_matches_dependencies`
   - `status_codes_roundtrip_including_redstone_and_disabled`
   - `helper_validations`
2. **Horizon `FakeHost` SDK tests (`mod/`):** **8 passed, 0 failed** (0 warnings)
   - `registers_all_seven_machines_on_fake_host`
   - `containers_and_energy_buffers_match_machine_specs`
   - `farmer_recipe_parser_handles_single_and_array_soil`
   - `optional_recipes_gate_on_dependencies_and_parse_as_json`
   - `config_hooks_register_and_apply_machine_flags`
   - `energy_nbt_helpers_read_legacy_and_write_upstream_key`
   - `data_pack_files_respects_optional_deps`
   - `commands_use_valid_typed_placeholders`
3. **Content build (`tools/build_content.py`):**
   - `assets_copied`: 55, `models_rewritten`: 14, `item_defs`: 7, `atlas_entries`: 15
   - `loot_tables`: 7 (MC 26.4.1 `condition: {type: "minecraft:survives_explosion"}`, `rolls: 1`, `random_sequence`)
   - `farmer_recipes_vanilla`: 10 (unconditional)
   - `crafting_recipes_optional`: 7, `farmer_recipes_optional_ma`: 6, `farmer_recipes_optional_madd`: 1 (gated in `src/optional_data.rs`)
   - `tags`: 2, `horizon_blocks`: 7, `horizon_menus`: 7, `creative_tab`: `mysticalautomation`
4. **Package & Check (`cargo-horizon-mod build` & `check`):** PASS (portable, `NOTICE` + `LICENSE` + `src/optional_data.rs` + `assets/minecraft/atlases/blocks.json` verified inside `.hmod`).

## Headless Live Test Spec (`tests/headless_spec.json`)

Pending `@verifier` execution (`wave_verify.py` + `visual_block_check.py`):
- Verifies `status` (`7 machines registered`, `10 farmer recipes loaded (10 vanilla-ready)`), `recipes`, `machines`, `config`, and `info farmer` (`op_time=800t`).
- Clears open-air region at `y=100` (`fill -1 99 -1 14 102 2 air`).
- Places and `assert_block`s all **7** machine blocks (`facing=north,running=false`) at `y=100` (`x = 0, 2, 4, 6, 8, 10, 12`).
- Runs `loot give @s mine <x> 100 0 minecraft:iron_pickaxe` and `assert_inventory min=1` for all **7** blocks.
- Strict `forbidden_log_patterns`: `failed to load mod`, `panicked at`, `invalid data file`, `skipped: recipe`, `native mod's command was left out`.

## Documented Gaps

- Soft dependencies `mysticalagriculture` and `mysticalagradditions` are not yet ported (14 cross-mod recipes gated cleanly in `src/optional_data.rs`; Infuser essences/crystals, upgrades, and Altar/Enchanter recipes await those ports).
- `assets/mysticalagriculture/patchouli_books/` excluded (foreign namespace + no Patchouli).
- Ghost recipe filter grids (`SetFakeRecipeSlotPayload`, `ReloadIngredientCachePayload`) and JEI/CraftTweaker integrations are not ported.
- `ModEnergyBuffer.capacity` is static (`80,000` FE) per block type in Horizon 0342a42; internal `EnergyBuffer` tracks tier-scaled capacity in NBT (`Energy`).
- Infuser input slot limit uses vanilla `64` instead of upstream `512`; Infuser/Enchanternator default `SelectedIndex=5` / `SelectedLevel=1` on absent NBT for standalone usability (both remain adjustable via GUI buttons including `0`).
- Farmer progresses `op_time * stages` total ticks cleanly rather than reproducing upstream's `stageProgress` + extra `progress` quirk.
- `InfusionAltarnator`, `AwakeningAltarnator`, and `Enchanternator` do not yet execute `mysticalagriculture`'s custom recipe JSON schemas.
