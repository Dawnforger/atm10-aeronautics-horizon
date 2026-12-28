# Testing: XyCraft Override (`xycraft_override`)

## Mode & Policy
- **Mode:** `native` (`side = "both"`, `api = "0.2"`, Horizon `0342a42`, MC `26.4.1`)
- **Asset policy:** `ARR_USE_JAR` — zero upstream textures, models, sounds, blockstates, or lang files are copied into `mod/assets/` or `dist/xycraft_override.hmod`. Client assets are wired via a client-only `[[jar]]` layer (`take = ["assets/xycraft_override"]`) with verified SHA-512 and CurseForge CDN URL (`https://mediafilez.forgecdn.net/files/6872/531/xycraft_override-0.7.53.jar`).
- **Namespaces:** `xycraft_override` (plus `minecraft` block tags only; no foreign namespaces declared).

## Automated Checks (`bash ports/xycraft_override/check.sh`)
- **1/4 Pure-Rust logic tests (`tests/logic/`):** 9 passed, 0 failed
  - `mod_id_and_all_block_ids_valid` (132 blocks, 28 families, unique IDs, lookup round-trips)
  - `block_kind_counts_match_source_jar` (2 connected, 5 magma, 5 crying obsidian, 10 pillar, 110 colored)
  - `tag_memberships_match_source_jar` (dragon_immune, needs_diamond_tool, infiniburn_overworld, stone_bricks, purpur_blocks)
  - `color_map_ids_match_closest_palette_entries` (MapColor Euclidean quantization matching `ColoredBlock.getClosestMaterialColor`)
  - `magma_damage_bubble_and_extinguish_rules` (`hot_floor` sneak check, 20-tick bubble update, extinguish pitch, downward bubble column scan)
  - `crying_obsidian_tear_rules` (1-in-5 roll, non-UP direction filter, occlusion/sturdiness gate, `0.5 + step * 0.6` offset math)
  - `pillar_axis_placement_and_rotation` (clicked-face axis selection and `rotatePillar` turns)
  - `spawn_proofing_and_connected_tooltips` (`allow_spawns=false` default, `tooltip0` translation keys)
  - `command_helpers_and_block_report` (filter parsing, constants, report formatting)
- **2/4 Horizon SDK `FakeHost` tests (`mod/src/lib.rs`):** 5 passed, 0 failed
  - `registers_cleanly_on_fake_host`
  - `commands_report_real_counts_and_blocks`
  - `parse_state_extracts_allow_spawns`
  - `command_usage_uses_typed_placeholders`
  - `magma_damage_drain_handles_empty_and_missing_entity`
- **3/4 Content generation (`tools/build_content.py`):**
  - 132 Horizon block declarations (`data/xycraft_override/horizon/block/*.json`)
  - 132 clean-room 26.4.1 item model pointers (`assets/xycraft_override/items/*.json`)
  - 132 drop-self loot tables (`data/xycraft_override/loot_table/blocks/*.json`)
  - 139 recipes (135 shaped + 4 bidirectional stonecutting in 26.4.1 format)
  - 5 `minecraft` block tags + 8 `xycraft_override` tags
- **4/4 Pack & check `.hmod`:**
  - `dist/xycraft_override.hmod` (207,590 bytes, SHA-256 `217a316d732e2801ab862185ab372c4946e6fe8d5879e7da602f7b1adc1bcc95`)
  - `cargo-horizon-mod horizon-mod check`: **passed** (`portable`, `jar xycraft_override 0.7.53 (d9c35925cfc6): verified`)
  - `.hmod` audit confirmed 0 upstream ARR asset paths and only `['minecraft', 'xycraft_override']` under `data/`.

## Headless Live Test Spec (`tests/headless_spec.json`)
Status: pending wave-level `horizon-launcher native-build` (not run inside worker per swarm instructions).
Live probes configured:
- `xycraft_override info` → asserts `132 blocks (28 families)`
- `xycraft_override check xycraft_override:magma_blue` → asserts `kind=magma`
- `xycraft_override check xycraft_override:crying_obsidian_red` → asserts `dragon_immune`
- `setblock 0 100 0 xycraft_override:purpur_pillar_green[axis=x]`
- `setblock 1 100 0 xycraft_override:magma_blue`
- `give @p xycraft_override:smooth_smooth_stone 1`

## Known Horizon 0342a42 Gaps
See `STATUS.json["gaps"]` for the full list of honest engine/cross-mod gaps.
