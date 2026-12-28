# Testing — AllTheOres

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (8/8, 0 warnings) |
| 2 | Horizon SDK `FakeHost` & fixture tests (`mod/`) | Integration | PASS (7/7, 0 warnings) |
| 3 | Clean-room content build (`tools/build_content.py`) | Content | PASS (fluids=23, features=17, placed=17, loot=121, tags=343, recipes=378, creative_tab_items=358, `mod/assets/` empty) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (298,674 bytes, portable native, 0 warnings, `jar alltheores 3.2.0 (91df44b65745): verified`) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending wave-level `native-build` (spec updated in `tests/headless_spec.json`) |

## Verified Test Coverage

### Pure-Rust rules (`tests/logic/src/lib.rs`)
- `mod_id_and_counts_match_alltheores_3_2_0`: exact counts (17 ore specs, 121 solid blocks, 23 molten fluids, 209 material items, 51 biome modifiers) with zero duplicate IDs
- `sound_blocks_are_real_vanilla_block_ids`: confirms no sound-group names (`minecraft:metal`, `minecraft:wood`, `minecraft:wool`, `minecraft:grass`)
- `ore_hammer_durabilities_and_breaking`: exact durabilities (64/96/128/192/256), `+1` damage per craft, breaks cleanly at max damage
- `fluid_colors_match_at_registry_bytecode`: exact ARGB conversions matching `ATORegistry` bytecode
- `molten_fire_and_fluid_interactions`: 100 fire ticks, source/flowing water & lava interactions matching `ATOFluidInteractionRegistry`
- `ore_parsing_and_tooltips`: ore ID parsing and 3-line spawn/tier tooltips
- `upstream_constants_and_tags_are_exact`: XP range, molten light/flow constants, raw-block probabilities, mining tier tags
- `command_responses`: `/alltheores [info|hammers|fluids|ore <material>]`

### Horizon SDK (`mod/src/lib.rs`)
- `registers_cleanly_on_fake_host`
- `declares_all_121_solid_blocks_and_214_non_block_items`
- `registers_all_fluid_models_and_commands`
- `ore_hammer_part_damages_and_breaks_correctly` (`ItemPart::crafting_remainder`)
- `molten_block_part_sets_100_fire_ticks` (`apply_molten_inside` -> `EntityWrite::SetFireTicks(100)`)
- `ore_tooltip_part_appends_three_lines` (`ItemPart::tooltip`)
- `registers_all_parts_and_51_biome_modifiers` (end-to-end `Alltheores::register` via `install_parts_fixture`)

### Package & Policy Audit
- `assets/` files inside `dist/alltheores.hmod`: **0** (strict `ARR_USE_JAR`)
- Forbidden shared compat namespaces in `data/` / `horizon-mod.toml`: **0**
- `neoforge:conditions` hits in `dist/alltheores.hmod`: **0**
- `block_state_property` hits in `dist/alltheores.hmod`: **0**
- `horizon-mod-api` `features = ["testing"]` strictly in `[dev-dependencies]`
- Worldgen features emitted in Horizon 26.4.1 flattened `data/alltheores/worldgen/feature/` format
