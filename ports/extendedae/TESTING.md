# Testing — ExtendedAE

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (9/9 passed, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (4/4 passed, 0 warnings) |
| 3 | Content extraction & normalization (`tools/build_content.py`) | Content | PASS (430 assets, 80 item defs, 35 blocks, 45 items, 64 recipes, 35 loot tables in 26.4.1 schema, 25 tags; 0 missing model parents, 0 missing textures) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`extendedae.hmod` 370,098 bytes, `libextendedae.so` built, SHA-256 `f07860721485a87500f20b719310c8bed6772e9e0559f1a7166b65176578fa85`, Nightly compatibility: portable) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | Pending orchestrator wave-level `horizon-launcher native-build` (`tests/headless_spec.json` updated with mod-specific assertions) |

## Test Coverage

### Pure-Rust Logic (`tests/logic/src/lib.rs`)
- `mod_id_and_block_ids_valid`: validates mod ID and all 35 registered block IDs.
- `config_defaults_and_clamping`: validates exact `EAEConfig` defaults and NeoForge min/max bounds.
- `speed_card_map_matches_fcutil_exact`: validates `FCUtil.speedCardMap` (0→2, 1→3, 2→5, 3→10, 4→50) and machine tick counts.
- `entro_budding_growth_and_decay_chains`: validates `BlockBuddingEntro` growth and decay chains and random-tick outcomes.
- `crystal_fixer_state_machine_and_recipes`: validates all 6 fixer recipes (including exact chances out of 10,000), fuel consumption, and success/failure transitions.
- `wireless_power_and_hub_ports`: validates exact `d * ln(d) * (1 - disc)` wireless power formula, range/dimension checks, and 8-port hub allocation/deallocation.
- `assembler_matrix_multiblock_validation`: validates cuboid bounds (3×3×3 to 7×7×7), edge/face/interior role rules, and thread/pattern/speed totals.
- `machine_progress_and_comparator`: validates Crystal Assembler progression with 4 speed cards and comparator output (0..=15).
- `void_cell_pattern_modifier_cutter_and_tape`: validates `VoidMode` energy thresholds (Trash 0, Matter Balls 256, Singularity 256,000), Pattern Modifier scaling, standalone Circuit Slicer recipes, and ME Packing Tape whitelist.

### Horizon SDK (`mod/src/lib.rs`)
- `registers_cleanly_on_fake_host`: loads `Extendedae` via `testing::with_mods` and checks `/extendedae info`.
- `command_wireless_and_speed_calculations`: verifies `/extendedae wireless_calc` (0 and 4 energy cards), `/extendedae speed 4`, and non-mod command passthrough.
- `matrix_and_fixer_commands_read_world_blocks`: validates `/extendedae matrix` on a 3×3×3 cuboid and `/extendedae fixer_check` on `extendedae:entro_budding_half`.
- `wireless_link_state_and_command_listing`: verifies `/extendedae wireless` link listing and distance/power reporting.

## Known Gaps
- See `STATUS.json["gaps"]` for exact Horizon 0342a42 API and cross-mod dependency gaps.
