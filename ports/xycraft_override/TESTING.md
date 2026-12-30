# Testing: XyCraft Override (`xycraft_override`)

## Mode & Policy
- **Mode:** `native` (`side = "both"`, `api = "0.2"`, Horizon `0342a42`, MC `26.4.1`)
- **Asset policy:** `ARR_USE_JAR` — zero upstream textures, models, sounds, blockstates, or lang files are copied into `mod/assets/` or `dist/xycraft_override.hmod`. Client assets are wired via a client-only `[[jar]]` layer (`take = ["assets/xycraft_override"]`) with verified SHA-512 and CurseForge CDN URL (`https://mediafilez.forgecdn.net/files/6872/531/xycraft_override-0.7.53.jar`).
- **Namespaces:** `xycraft_override` (plus `minecraft` block tags only; no foreign namespaces declared).

## Audit Fixes Applied (Wave 3 Deep Audit)
1. **Eliminated all 540 missing textures & 2 broken custom loaders (`tex=64% -> 100%`):**
   - Root cause diagnosis: all 130 colored block models in the jar referenced `xycraft_core:block/cloudfx` (a procedural `xycraft_core:fxsprite` atlas source — not a PNG file in either `xycraft_override` or `xycraft_core`), and both connected blocks (`smooth_smooth_stone`, `smooth_polished_tuff`) used `loader: "xycraft_core:connected_textures"` with no fallback geometry.
   - Generated **5 clean-room procedural 16×16 RGBA PNGs** (`assets/xycraft_override/textures/block/cloud_{blue,green,red,dark,light}.png`) matching upstream Xychorium RGB tints (`0x1164FF`, `0x00FF00`, `0xFF0000`, `0x1E1E1E`, `0xFEFEFE`) using pure stdlib math.
   - Generated **142 clean-room MC 26.4.1 block model overrides** (`mod/assets/xycraft_override/models/block/*.json`): 100 uniform 2-layer models, 20 end+side models (`chiseled_sandstone`, `chiseled_red_sandstone`, `chiseled_tuff`, `chiseled_tuff_bricks`), 20 pillar/horizontal models (`chiseled_wood_pillar`, `purpur_pillar` with `up` rotation `180`), and 2 `minecraft:block/cube_all` models for `smooth_smooth_stone` and `smooth_polished_tuff` referencing the jar's authentic `*_single` textures. Inner `#cloud` cube is inset `0.02..15.98` with `shade: false` to prevent Z-fighting; outer cutout layer pulls authentic transparent overlays from `[[jar]]`.
2. **Fixed connected block tooltip key typo (`rules.rs`):** Changed `.tooltip0` → `.tooltip.0` to match upstream `en_us.json` (`block.xycraft_override.smooth_*.tooltip.0: "Has connected texture"`).
3. **Added missing `OverrideCreativeTab` (`tools/build_content.py`):** Emitted `data/xycraft_override/horizon/creative_tab/xycraft_override_tab.json` with title `itemGroup.xycraft_override_tab` (resolved via `[[jar]]` to `"XyCraft Override"`), icon `xycraft_override:chiseled_stone_bricks_red`, and all 132 blocks.
4. **Upgraded all 132 loot tables to MC 26.4.1 schema (`tools/build_content.py`):** Replaced 1.21.1 `conditions: [{"condition": ...}]`, float `rolls: 1.0`, and `bonus_rolls: 0.0` with exact 26.4.1 `condition: {"type": "minecraft:survives_explosion"}` and integer `rolls: 1`.
5. **Fixed `MagmaPart::random_tick` fluid filter & sound origin (`lib.rs`):** Cached `minecraft:water` `FluidKey` (verified against prepared `26.4.1/registries.json`: only `empty`, `water`, `lava` exist) so lava no longer triggers fire-extinguish smoke/sound; moved sound origin to block center matching `MagmaOverrideBlock.randomTick` bytecode.

## Automated Checks (`bash ports/xycraft_override/check.sh`)
- **1/4 Pure-Rust logic tests (`tests/logic/`):** 13 passed, 0 failed
  - `mod_id_and_all_block_ids_valid` (132 blocks, 28 families, unique IDs, lookup round-trips)
  - `block_kind_counts_match_source_jar` (2 connected, 5 magma, 5 crying obsidian, 10 pillar, 110 colored)
  - `tag_memberships_match_source_jar` (dragon_immune, needs_diamond_tool, infiniburn_overworld, stone_bricks, purpur_blocks)
  - `color_map_ids_match_closest_palette_entries` (MapColor Euclidean quantization)
  - `magma_damage_bubble_and_extinguish_rules` (`hot_floor` sneak check, 20-tick bubble update, extinguish pitch, downward bubble column scan)
  - `crying_obsidian_tear_rules` (1-in-5 roll, non-UP direction filter, occlusion/sturdiness gate, offset math)
  - `pillar_axis_placement_and_rotation` (clicked-face axis selection and `rotatePillar` turns)
  - `spawn_proofing_and_connected_tooltips` (`allow_spawns=false`, `.tooltip.0` keys, `is_extinguishing_fluid_id`)
  - `command_helpers_and_block_report`
  - `generated_loot_tables_use_mc_26_4_1_schema` (all 132 loot tables verified)
  - `generated_creative_tab_and_namespaces_are_clean` (creative tab + only `minecraft` & `xycraft_override` namespaces)
  - `generated_models_and_cloud_textures_are_clean_room` (all 5 16×16 PNGs, all 132 + 10 horizontal models, zero `cloudfx`/`neoforge_data`/`loader`)
  - `generated_recipes_avoid_neoforge_conditions` (135 shaped + 4 stonecutting, zero `neoforge:difference`/`neoforge:conditions`)
- **2/4 Horizon SDK `FakeHost` tests (`mod/src/lib.rs`):** 8 passed, 0 failed
  - `registers_cleanly_on_fake_host`
  - `commands_report_real_counts_and_blocks`
  - `parse_state_extracts_allow_spawns`
  - `command_usage_uses_typed_placeholders`
  - `magma_damage_drain_handles_empty_and_missing_entity`
  - `water_fluid_filter_rejects_empty_and_lava`
  - `list_and_check_cover_all_categories`
  - `connected_tooltip_key_matches_upstream_lang`
- **3/4 Content generation (`tools/build_content.py`):**
  - 132 Horizon block declarations (`data/xycraft_override/horizon/block/*.json`)
  - 142 clean-room block model overrides + 5 procedural `cloud_*.png` textures
  - 132 clean-room 26.4.1 item model pointers (`assets/xycraft_override/items/*.json`)
  - 132 drop-self loot tables (MC 26.4.1 schema)
  - 4 active vanilla stonecutting recipes (135 `xycraft_world`-dependent shaped recipes staged cleanly in `optional_data/xycraft_world/recipe/shaped/` via `--with-xycraft-world-recipes` opt-in so standalone verification logs 0 `invalid data file` errors)
  - 1 creative tab (`xycraft_override_tab`)
  - 5 `minecraft` block tags + 8 `xycraft_override` tags
- **4/4 Pack & check `.hmod`:**
  - `dist/xycraft_override.hmod` (238,140 bytes, 568 entries, SHA-256 `64cbcc2035b1b5505f27622f8271952a8a617b6f0b88d493e1aefc460985385d`)
  - `cargo-horizon-mod horizon-mod check`: **passed** (`portable`, `jar xycraft_override 0.7.53 (d9c35925cfc6): verified`)
  - `.hmod` audit confirmed 0 upstream ARR asset leaks and only `['minecraft', 'xycraft_override']` under `data/`.

## Texture Audit (`scaffold/texture_audit.py xycraft_override`)
`tex=100% ok=True blk=132/132 itm=132/132 furn=0 fb=0 ldr=0(up:2) mtex=0 arr=0`
- `blocks.missing_textures_count`: **0** (down from 280)
- `items.missing_textures_count`: **0** (down from 260)
- `blocks.custom_loaders_count`: **0** (down from 2)
- `items.custom_loaders_count`: **0** (down from 2)
- `arr_leaks.count`: **0**
- `lang.creative_tabs_total`: **1**, `lang.raw_creative_tab_titles`: **[]**

## Headless Live Test Spec (`tests/headless_spec.json`)
Status: pending `@verifier` wave re-run (43 steps / 23 assertions).
- Commands: `info`, `list magma`, `list connected`, `list invalid_cat`, `check` across magma/crying_obsidian/pillar/connected
- Open-air `y=100` placement + `fill ... air` clearance + `execute if block` assertions for `purpur_pillar_green[axis=x]`, `chiseled_wood_pillar_dark[allow_spawns=true,axis=z]`, `magma_blue`, `crying_obsidian_red`, `smooth_smooth_stone`, `bricks_light`
- `give @p` for `smooth_smooth_stone` and `chiseled_stone_bricks_red`
- `loot give @p mine` + `assert_inventory` for `bricks_light`, `purpur_pillar_green`, and `magma_blue`
- `forbidden_log_patterns` includes `invalid data file.*xycraft_override`

## Known Horizon 0342a42 Gaps
See `STATUS.json["gaps"]` for the full list of honest engine/cross-mod gaps.
