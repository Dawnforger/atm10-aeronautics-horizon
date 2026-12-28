# Testing — XyCraft World (`xycraft_world`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (9/9 passed, 0 failed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (4/4 passed, 0 failed) |
| 3 | Clean-room content build (`tools/build_content.py`) | Content | PASS (313 loot tables, 14 worldgen files, 39 tags, 105 recipes; 0 upstream assets copied) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (0 warnings, `dist/xycraft_world.hmod` 201,524 bytes, `jar xycraft_world 0.7.53 (1cc6d20e2e75): verified`, portable native build) |
| 5 | `ARR_USE_JAR` & namespace audit | Policy | PASS (`assets/` entries = 0; `data/` namespaces = `c`, `minecraft`, `xycraft_world`; `features = ["testing"]` only in `[dev-dependencies]`) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending_wave_native_build (spec ready in `tests/headless_spec.json`) |

## Pure-Rust Logic Tests (`tests/logic`)
- `exact_block_and_item_counts_match_source_jar` (332 blocks, 12 standalone items)
- `all_block_and_item_ids_are_unique_and_owned` (including `wall_block` & `pick_item` target validity)
- `sounds_use_real_block_ids_not_sound_groups`
- `rgb_lamp_power_and_tint_math`
- `hsb_to_rgb_matches_primary_colors`
- `dye_and_lamp_and_glass_round_trips`
- `immortal_geyser_and_ore_predicates_and_xp_range`
- `atmosphere_volume_cache_add_find_replace_remove_and_isolate_dims`
- `ore_features_and_catalog_summaries_are_complete`

## Horizon SDK Tests (`mod/`)
- `registers_all_blocks_items_and_biome_modifiers_on_fake_host`
- `blocks_and_items_convert_with_expected_counts_and_properties`
- `command_registration_uses_typed_placeholders`
- `parts_compute_expected_lamp_and_xp_behavior`

## Command Probes (`tests/headless_spec.json`)
- `/xycraft_world info` → asserts `"332 blocks"`
- `/xycraft_world catalog lamps` → asserts `"xycraft_world/lamps: 113 blocks"`
- `/xycraft_world lamp_power 12` → asserts `"normal=12"` and `"inverted=3"`
- `give @p xycraft_world:aluminum_ingot 4`
- `setblock ~ ~ ~2 xycraft_world:lamp_rgb_glowing_red`
- `setblock ~1 ~ ~2 xycraft_world:glass_viewer_immortal`
