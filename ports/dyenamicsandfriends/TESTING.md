# Testing Report: Dyenamics and Friends (`dyenamicsandfriends`)

- **Mode:** `native` (`portable` against Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC 26.4.1)
- **Asset policy:** `ARR_USE_JAR` (zero upstream textures/models/sounds/lang copied into `mod/assets/` or `.hmod`)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/dyenamicsandfriends.hmod` (30,126 bytes, SHA-256 `13e6984641797ffcdd6396145315a408011a52b78b585d7f2227bd4f2eeb934a`)

## Verification Executed (`check.sh`)

1. **Pure-Rust Logic Tests (`tests/logic`):** **9/9 passed** (0 warnings)
   - `mod_id_and_all_generated_ids_are_valid_and_unique` (936 blocks + 18 items, real vanilla sound block IDs, valid templates, zero duplicates)
   - `exact_18_colors_ids_and_light_emission` (IDs 16..=33, RGB/text/analogue, fluorescent=15, cherenkov=8)
   - `compat_module_block_and_item_counts_match_all_blocks` (12 active ATM10A compat modules)
   - `luminax_and_color_light_levels_follow_upstream_rules` (bright=15, dim=0, tinted glass occlusion)
   - `elevator_search_up_down_color_matching_and_headroom` (color match, 2-block headroom, range cap 20)
   - `dye_interactions_cover_create_sails_seats_and_cfb_appliances` (non-consuming Create sails/seats, consuming CFB appliances, sail frame exclusion)
   - `backpack_dye_blending_matches_color_helper_algorithm` (`SophisticatedBackpacksCompat$ColorHelper` ARGB mixing + brightness normalization)
   - `green_dye_mix_recipe_is_order_independent` (blue + yellow -> 2x green dye)
   - `command_formatter_produces_useful_output` (`info`, `colors`, `modules`, `color`, `blend`)

2. **FakeHost SDK Tests (`mod`):** **4/4 passed** (0 warnings)
   - `declares_all_936_blocks_and_18_items_with_valid_sound_ids`
   - `registers_commands_cleanly_on_fake_host`
   - `command_formatter_covers_info_color_modules_and_blend`
   - `elevator_and_dye_rules_work_with_fake_host_scope`

3. **Clean-Room Content Build (`tools/build_content.py`):** Passed
   - `data/dyenamicsandfriends/recipe/green_dye.json` (1 recipe, 26.4.1 format)
   - `data/minecraft/tags/{block,item}/*.json` (8 tags: 648 pickaxe, 90 axe, 54 stairs, 54 slabs, 36 walls)
   - Zero files copied from upstream jar; `mod/assets/` has 0 files.

4. **Pack & Check `.hmod` (`cargo-horizon-mod build` + `check`):** Passed
   - `Nightly compatibility: portable`
   - `.hmod` audit confirmed 16 entries, 0 `assets/` entries, 0 foreign compat namespaces.

## Headless Spec (`tests/headless_spec.json`)

Prepared for wave-level orchestrator `native-build` + headless verification:
- Runs `dyenamicsandfriends info` (expects `936 blocks`)
- Runs `dyenamicsandfriends color cherenkov` (expects `light=8`)
- Runs `dyenamicsandfriends blend amber navy` (expects `Blend(amber + navy) = #`)
- Gives `dyenamicsandfriends:luminax_amber_luminax_block`
- Places `dyenamicsandfriends:elevatorid_amber_elevator` at `0 100 0`
- Forbidden log checks: load failures, panics, `Part is attached twice`, `unowned namespace`

**Status:** `pending_native_build` (orchestrator runs wave-level `horizon-launcher native-build`).

## Documented Gaps

- `[[jar]]` omitted from `horizon-mod.toml`: `cargo-horizon-mod check` returns `jar dyenamicsandfriends 1.21.1-2.2.2 (0b215893d669): not found by SHA-512` because this jar is not indexed on Modrinth by SHA-512 (no verified CDN `--url` supplied).
- Parent-mod BE/renderer/CTM/contraption hooks and dynamic backpack dye crafting serializer depend on parent mods' Horizon ports.
- Foreign compat tag namespaces (`botanypots`, `cookingforblockheads`, `luminax`, `productivemetalworks`) intentionally omitted to avoid namespace ownership collisions.
- 6 non-ATM10A compat modules absent from ATM10 Aeronautics are excluded.
