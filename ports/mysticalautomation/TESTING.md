# Testing Report: Mystical Automation (`mysticalautomation`)

- **Source Jar:** `/home/dawn/Desktop/atm10A server files/mods/MysticalAutomation-1.21.1-1.0.8.jar` (MIT, BlakeBr0)
- **Upgrade Tier Source:** `/home/dawn/Desktop/atm10A server files/mods/MysticalAgriculture-1.21.1-8.0.29.jar` (`MachineUpgradeTier.class`)
- **Horizon Target:** Nightly `nightly-2026-12-25-0342a42` (MC 26.4.1, SDK `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`)
- **Asset Policy:** `PERMISSIVE_EXTRACT` (`mysticalautomation` namespace only; clean-room `machine_side.png` matching front bevel palette)
- **Estimated Parity:** **72%**

## Automated Verification (`bash ports/mysticalautomation/check.sh`)

1. **Pure-Rust logic tests (`tests/logic`):** **9 passed, 0 failed** (0 warnings)
   - `machine_constants_match_upstream_jar`
   - `upgrade_tiers_match_mystical_agriculture`
   - `energy_buffer_charges_from_solid_fuel_and_respects_capacity`
   - `solid_fuel_burn_times_cover_common_fuels`
   - `infuser_tier_selection_matches_java`
   - `fertilizer_scanner_covers_full_area_in_front_for_all_facings`
   - `farmer_recipe_matching_and_deterministic_rolls`
   - `farmer_progress_tracks_stages_and_completes`
   - `helper_validations`
2. **Horizon `FakeHost` SDK tests (`mod/`):** **3 passed, 0 failed** (0 warnings)
   - `registers_all_seven_machines_on_fake_host` (tests `testing::with_mods`, `register_commands`, and `/mysticalautomation` command routing)
   - `containers_and_energy_buffers_match_machine_specs` (tests all 7 container slot counts, sided faces, upgrade slot isolation, screen layouts, and FE energy buffers)
   - `farmer_recipe_parser_handles_single_and_array_soil`
3. **Content build (`tools/build_content.py`):**
   - `assets_copied`: 55 (clean-room `machine_side.png` generated, `mysticalagriculture` patchouli entries excluded)
   - `models_rewritten`: 14 (parent `minecraft:block/orientable`, self-contained `mysticalautomation:block/machine_side`)
   - `item_defs`: 7 (MC 26.4.1 client item definitions)
   - `loot_tables`: 7 (converted to 26.4.1 `condition: {type: "minecraft:survives_explosion"}` + `random_sequence`)
   - `crafting_recipes`: 7 (`neoforge:conditions` stripped, flattened 26.4.1 ingredient syntax)
   - `farmer_recipes`: 17 (10 vanilla crop recipes + 7 inferium seed recipes; `neoforge:conditions` stripped)
   - `tags`: 2 (`minecraft:tags/block/mineable/pickaxe.json`, `mysticalautomation:tags/item/fertilizers.json` with `minecraft:bone_meal`)
   - `horizon_blocks`: 7 (`facing` + `running` state properties, `hardness = 3.5`, `explosion_resistance = 3.5`, `requires_tool = true`)
   - `horizon_menus`: 7
   - `creative_tab`: `mysticalautomation`
4. **Package & Check (`cargo-horizon-mod build` & `check`):**
   - Built `dist/mysticalautomation.hmod` and native library `libmysticalautomation.so`
   - Nightly compatibility: **portable**

## Headless Live Test Spec (`tests/headless_spec.json`)

Prepared (deferred to orchestrator wave-level `horizon-launcher native-build`):
- Runs `mysticalautomation status` -> asserts `"7 machines registered"`
- Runs `mysticalautomation recipes` -> asserts `"minecraft:wheat_seeds"`
- Gives `mysticalautomation:farmer` item and places `mysticalautomation:farmer[facing=north,running=false]`
- Runs `mysticalautomation machines` -> asserts `"awakening_altarnator"`
- Checks forbidden log patterns (`failed to load mod`, `panicked at`)

## Documented Gaps

- Soft dependencies `mysticalagriculture` and `mysticalagradditions` are not yet ported (crafting recipes, inferium farmer recipes, Infuser essences/crystals, machine upgrade items, and Altar/Enchanter recipes await them).
- `assets/mysticalagriculture/patchouli_books/` excluded (foreign namespace + no Patchouli).
- Custom GUI payloads (`EnchanternatorSelectLevelPayload`, `InfuserSelectIndexPayload`, `SetFakeRecipeSlotPayload`, `ReloadIngredientCachePayload`) and ghost recipe grids are not yet wired.
- `ModEnergyBuffer.capacity` is static (`80_000` FE) per block type in Horizon 0342a42; internal `EnergyBuffer` tracks tier-scaled capacity in NBT.
- `InfusionAltarnator`, `AwakeningAltarnator`, and `Enchanternator` do not yet execute `mysticalagriculture`'s custom recipe JSON schemas.
- JEI and CraftTweaker integrations are out of scope.
- `mod_api` `PhaseOwner` is crate-private for external `FakeHost` tests, so `recipes_of_type` live assertions run in headless mode.
