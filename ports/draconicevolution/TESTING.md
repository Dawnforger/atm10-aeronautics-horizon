# Testing — Draconic Evolution

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (9/9 passed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (7/7 passed) |
| 3 | Clean-room content build (`tools/build_content.py`) | Content | PASS (51 blocks, 133 items, 0 upstream assets copied) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/draconicevolution.hmod`, 140,863 bytes, portable, `[[jar]]` verified) |
| 5 | Source jar parity audit (blockstates, items, 39 fusion recipes) | Audit | PASS (51/51 blocks, 133/133 items, 39/39 fusion recipes, 0 mismatches) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending orchestrator wave `native-build` |

## Test Suites

### 1. Pure-Rust logic tests (`tests/logic/src/lib.rs`, 9 tests)
- `core_ids_and_counts_match_source_jar` — validates mod id, block/item/module/recipe counts (51/133/71/39).
- `energy_core_capacities_match_de_config` — exact tier 1–8 capacities and stabilizer rules.
- `op_storage_64bit_insert_extract_simulate` — 64-bit OP storage insert/extract/simulate and fill ratio.
- `crystal_network_linking_and_balancing` — self-link/range rejection, toggle link/unlink, deterministic balancing.
- `flow_gate_interpolates_and_overrides` — redstone 0–15 interpolation and override mode.
- `fusion_recipes_and_state_machine` — recipe lookup, injector tier gating, charge/craft/complete phases, offset validation.
- `reactor_simulation_lifecycle_and_meltdown_safety` — cold -> warming_up -> running -> stopping + meltdown `BeyondHope` path.
- `module_lookup_and_stat_aggregation` — tier gating, creative flight, `ARMOR_SPEED_LIMIT` clamping, grid sizes.
- `world_mechanics_dislocator_guardian_grinder_reaper` — dislocator fuel/cooldown/blink, guardian shield/bypass/respawn, grinder cost, Reaper soul drop math, portal area, celestial actions, kaboom estimate.

### 2. Horizon SDK `FakeHost` tests (`mod/src/lib.rs`, 7 tests)
- `registers_cleanly_on_fake_host` — loads `Draconicevolution` via `testing::with_mods`.
- `command_handlers_report_accurate_data` — tests `de_info`, `de_core`, invalid tier, `de_fusion` valid & unknown.
- `reactor_commands_drive_state_machine` — `de_reactor charge` -> `step 250` -> `activate` -> `shutdown`.
- `kaboom_and_guardian_commands_work` — `de_kaboom` clamping and `de_respawn_guardian` reset.
- `crystal_binder_two_click_linking_and_unlinking` — two-click select, link, unlink, out-of-range failure.
- `energy_long_handlers_handle_64bit_op_amounts` — `CoreEnergyHandler` > `u32::MAX` insert/extract inside `host.transaction` + `ReactorEnergyHandler` field injection.
- `server_tick_and_commands_via_fake_host` — command placeholder syntax validation + `tick_state` fusion completion, crystal balancing, and dislocator cooldown decrement.

### 3. `.hmod` Hygiene Verification
- Zero upstream textures, models, sounds, or lang files in `dist/draconicevolution.hmod` (only 26.4.1 `assets/draconicevolution/items/*.json` model pointers).
- Zero foreign namespaces (`curios`, `forge`, `brandonscore`, etc.) in `.hmod` or `horizon-mod.toml`.
- `features = ["testing"]` strictly in `[dev-dependencies]` of `mod/Cargo.toml`.
- All `data/draconicevolution/horizon/block/*.json` `sounds` fields use real block IDs (`minecraft:stone`, `minecraft:iron_block`, `minecraft:netherite_block`, `minecraft:glass`, `minecraft:amethyst_block`, `minecraft:obsidian`, `minecraft:deepslate`, `minecraft:netherrack`, `minecraft:end_stone`).
- `[[jar]]` in `horizon-mod.toml` is strictly client-only (`take = ["assets/draconicevolution", "assets/minecraft/atlases"]`), SHA-512 verified against `Draconic-Evolution-1.21.1-3.1.4.633.jar`.
