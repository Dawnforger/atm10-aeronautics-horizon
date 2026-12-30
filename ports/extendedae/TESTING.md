# Testing — ExtendedAE

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (12/12 passed, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (6/6 passed, 0 warnings) |
| 3 | Content extraction & normalization (`tools/build_content.py`) | Content | PASS (401 assets incl. `assets/minecraft/atlases/blocks.json`, 80 item defs, 35 blocks, 45 standalone items, 26 active recipes in 26.4.1 flat format, 19 active advancements, 35 loot tables in 26.4.1 schema with int `rolls`/`count`, 24 active tags, 114 inline gated entries in `mod/src/optional_data.rs` [80 recipes, 33 advancements, 1 tag], 0 foreign/unresolved AE2 `#c:` leaks) |
| 4 | Texture audit (`scaffold/texture_audit.py extendedae`) | Assets | PASS (`tex=100% ok=True blk=35/35 itm=80/80 furn=0 fb=0 ldr=0(up:6) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (`extendedae.hmod` 343,474 bytes, 676 entries, SHA-256 `3e09fe2a6568f861ff8033247b5e5e526c5d8b934ec069d71ba4fce4b1e0d147`, portable `native-1`, `NOTICE` + `src/notice.rs` + `src/optional_data.rs` + `assets/minecraft/atlases/blocks.json` bundled, 0 `ae2` files, `active_adv_bad=0`, `optional_adv_bad=0`, `bad_ae2_tags=0`) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | Pending `@verifier` re-verify after #299 fix (`tests/headless_spec.json` updated with `recipes: invalid ingredient` forbidden pattern; prior run passed 51/51, 0 `log_errors`) |

## Test Coverage

### Pure-Rust Logic (`tests/logic/src/lib.rs`)
- `mod_id_and_block_ids_valid`: validates mod ID and all 35 registered block IDs.
- `config_defaults_and_clamping`: validates exact `EAEConfig` defaults and NeoForge min/max bounds.
- `speed_card_map_matches_fcutil_exact`: validates `FCUtil.speedCardMap` (0→2, 1→3, 2→5, 3→10, 4→50) and machine tick counts.
- `entro_budding_growth_and_decay_chains`: validates `BlockBuddingEntro` growth and decay chains and random-tick outcomes.
- `entro_budding_cave_and_void_air_and_matrix_errors`: validates `cave_air`/`void_air` budding growth and matrix error paths (unloaded block, invalid face, invalid interior).
- `crystal_fixer_state_machine_and_recipes`: validates all 6 fixer recipes (including exact chances out of 10,000), fuel consumption, and success/failure transitions.
- `crystal_fixer_all_recipes_and_idle_on_zero_fuel`: validates zero-fuel idle state across all 6 fixer recipes and progress reset on unknown targets.
- `wireless_power_and_hub_ports`: validates exact `d * ln(d) * (1 - disc)` wireless power formula, range/dimension checks, and 8-port hub allocation/deallocation.
- `wireless_greater_cards_and_hub_power`: validates greater energy card discount (20%/card), multi-port hub draw, and out-of-bounds `kill_port`.
- `assembler_matrix_multiblock_validation`: validates cuboid bounds (3×3×3 to 7×7×7), edge/face/interior role rules, and thread/pattern/speed totals.
- `machine_progress_and_comparator`: validates Crystal Assembler progression with 4 speed cards and comparator output (0..=15).
- `void_cell_pattern_modifier_cutter_and_tape`: validates `VoidMode` energy thresholds (Trash 0, Matter Balls 256, Singularity 256,000), Pattern Modifier scaling, all 7 Circuit Slicer recipes (incl. `ae2:quartz_block` calculation processor), and ME Packing Tape whitelist.

### Horizon SDK (`mod/src/lib.rs`)
- `registers_cleanly_on_fake_host`: loads `Extendedae` via `testing::with_mods` and checks `/extendedae info`.
- `command_wireless_and_speed_calculations`: verifies `/extendedae wireless_calc` (0 and 4 energy cards), `/extendedae speed 4`, and non-mod command passthrough.
- `matrix_and_fixer_commands_read_world_blocks`: validates `/extendedae matrix` on a 3×3×3 cuboid and `/extendedae fixer_check` on `extendedae:entro_budding_half`.
- `wireless_link_state_and_command_listing`: verifies `/extendedae wireless` link listing and distance/power reporting.
- `optional_data_gates_cross_mod_entries_and_notice_is_bundled`: verifies `NOTICE` attribution, zero entries with no compat mods loaded, strict `ae2` gating without `appliede` leakage, and additional entries with `appliede` loaded.
- `command_error_paths_and_usage_placeholders`: verifies `<name:kind>` command placeholder syntax and error paths for unknown subcommands, unloaded/non-fixable blocks, empty wireless links, and invalid matrix bounds.

## Known Gaps
- See `STATUS.json["gaps"]` for exact Horizon 0342a42 API and cross-mod dependency gaps.
