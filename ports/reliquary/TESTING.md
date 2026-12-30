# Testing: Reliquary Reincarnations (`reliquary`)

- **Mode:** `native` | **Asset policy:** `ARR_USE_JAR`
- **Target:** Horizon Nightly `nightly-2026-12-25-0342a42` (MC 26.4.1)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/reliquary.hmod` (116,671 bytes, 327 entries, portable, SHA-256 `ee6166ca030db1b105dbf706df8778d5f9e72c4e2d84ad61070c553f81738763`)

## Fixes Applied in This Audit

1. **Fixed `blk=7/39 fb=32` -> `blk=39/39 fb=0` (`tex=58% ok=False` -> `tex=94% ok=True`):**
   - Upstream jar stores all 32 pedestals under `assets/reliquary/blockstates/pedestals/` and `pedestals/passive/`, and uses `active=`/`level=`/`facing=` properties on `alkahestry_altar`/`apothecary_cauldron`/`apothecary_mortar` that do not exist on their property-less vanilla templates (`obsidian`, `cauldron`, `stone`).
   - Emitted 35 clean-room `mod/assets/reliquary/blockstates/<id>.json` files using `""` variant pointing directly at the jar models (0 ARR copies, 0 `cube_top.json`). The remaining 4 blocks (`fertile_lily_pad`, `interdiction_torch`, `wall_interdiction_torch`, `wraith_node`) already match their jar blockstates and template properties.
2. **Fixed all 54 missing item model pointers (`itm=122/122`, `missing_models=0`):**
   - Redirected `assets/reliquary/items/*.json` for 16 `<color>_pedestal` (`reliquary:item/pedestals/...`), 16 `<color>_passive_pedestal` (`reliquary:item/pedestals/passive/...`), 11 `<kind>_bullet` (`reliquary:item/bullets/...`), and 11 `<kind>_magazine` (`reliquary:item/magazines/...`).
   - Removed 16 stale undeclared files previously left in `mod/assets/reliquary/items/` (parent/override models and `xp_bucket`).
   - Verified 0 missing parents/textures and 0 custom loaders across all resolved block/item models.
3. **Fixed accidental `diamond_block`/`emerald_block` regression in `rules.rs`, `lib.rs`, and `build_content.py`:**
   - Baseline `tests/logic` was actually failing 2/11 tests because Alkahestry recipes and Infernal Tear values had `minecraft:diamond_block`/`minecraft:emerald_block` instead of `minecraft:diamond`/`minecraft:emerald`, and `hero_medallion` used `minecraft:emerald_block` instead of `minecraft:emerald`.
   - Verified all 19 vanilla Alkahestry crafting recipes, 4 charging items, and all 32 Infernal Tear XP entries against Reliquary 2.0.81's jar JSONs.
4. **Added 39 clean-room Horizon 26.4.1 block loot tables:**
   - Emitted `data/reliquary/loot_table/blocks/<block>.json` using pool-level singular `condition: {"type": "minecraft:survives_explosion"}`, integer `rolls: 1`, no `bonus_rolls`. `wall_interdiction_torch` drops `reliquary:interdiction_torch`; all other 38 drop themselves.
5. **Added 54 clean-room lang keys (`mod/assets/reliquary/lang/en_us.json`):**
   - Covers the 32 `<color>_pedestal` / `<color>_passive_pedestal` block keys and 22 `<kind>_bullet` / `<kind>_magazine` item keys missing from the jar's flat `en_us.json` (jar has generic `block.reliquary.pedestal` and nested `item.reliquary.bullets.*` / `magazines.*`).
   - Merged `jar(551) + mod(54) = 605` keys have **0 missing block keys and 0 missing item keys**. Note: `scaffold/texture_audit.py` `AssetVFS.all_lang_keys` calls `read_json()` which prefers `mod/` over the jar layer instead of reading the jar zip directly, so it reports `missing_block_keys=6, missing_item_keys=62` (`94%` instead of `100%`).

## Automated Checks Performed

1. **Pure-Rust domain logic (`tests/logic`, 13/13 passed):**
   - `mod_id_and_normalization`
   - `damage_and_entity_classifiers`
   - `alkahestry_tome_charge_craft_drain`
   - `infernal_tear_exact_values`
   - `alkahestry_altar_activation_and_countdown`
   - `lilypad_growth_potency_ranges`
   - `interdiction_torch_and_fortune_coin_vectors`
   - `handgun_magazines_firing_and_skill_scaling`
   - `melee_relics_and_protection_math`
   - `mob_charms_and_drop_rolls`
   - `player_relic_state_transitions`
   - `all_alkahestry_recipes_and_charge_items_consistent`
   - `all_ten_bullet_types_and_infernal_tear_table_complete`

2. **FakeHost SDK & Hook tests (`mod`, 9/9 passed):**
   - `registers_cleanly_on_fake_host`
   - `command_placeholders_follow_horizon_rules`
   - `reliquary_commands_execute_state_transitions`
   - `passive_cache_protects_against_wither_fire_drown_fall`
   - `hero_medallion_absorbs_xp_pickup`
   - `altar_state_machine_completes_on_server_tick`
   - `additional_commands_and_id_arguments_work`
   - `phoenix_down_and_stale_passive_cache_reset`
   - `handgun_cooldown_ticks_down_and_fires_again`

3. **Texture audit (`scaffold/texture_audit.py reliquary`):**
   - `tex=94% ok=True blk=39/39 itm=122/122 furn=0 fb=0 ldr=0(up:1) mtex=0 arr=0`
   - `upstream_custom_loaders`: 1 (`xp_bucket.json`, not a declared item in this port).

4. **Horizon build & API audit:**
   - `cargo-horizon-mod horizon-mod build`: **PASS** (`libreliquary.so`, `Nightly compatibility: portable.`)
   - `cargo-horizon-mod horizon-mod check --uses`: **PASS** (401 API items)
   - `cargo-horizon-mod horizon-mod check reliquary.hmod`: exits 1 with `jar reliquary 2.0.81 (da8683e2ce9f): not found by SHA-512` (expected for CurseForge-only jars not indexed on Modrinth; jar is staged locally).

5. **Headless live test spec (`tests/headless_spec.json`):**
   - Moved all `setblock`/`assert_block` to open-air `y=100` across 7 diverse blocks (`alkahestry_altar`, `white_pedestal`, `red_passive_pedestal`, `apothecary_mortar`, `apothecary_cauldron`, `wraith_node`, `interdiction_torch`).
   - Added `loot give @s mine 2 100 0` + `assert_inventory reliquary:white_pedestal min 1`.
   - Added command checks for `info`, `status`, `tome charge 100`, `tome craft minecraft:diamond`, `tear value minecraft:nether_star`, `tear value minecraft:diamond`, `handgun load reliquary:exorcism_magazine`, `charm list`, `coin toggle`, `medallion add 50`, `altar status`.
   - Added forbidden log patterns for `failed to load mod.*reliquary`, `panicked at.*reliquary`, `mod reliquary: invalid data file`, `recipes: invalid ingredient.*reliquary`, `using the missing texture for reliquary:`.
   - Ready for `@verifier` live run.
