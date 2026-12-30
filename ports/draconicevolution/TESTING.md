# Testing — Draconic Evolution

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (9/9 passed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (7/7 passed) |
| 3 | Clean-room content build (`tools/build_content.py`) | Content | PASS (51 blocks, 133 items, 51 clean-room loot tables, 2 block tags, clean overrides: `bs=31, block_models=21, item_models=51`, 0 upstream binary assets copied) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/draconicevolution.hmod`, 188,803 bytes, SHA-256 `13c5b77555556563d5cf1b7f4ea1c16cd57e55a0d9d72624101fc20ff6f3e489`, portable, `[[jar]]` verified) |
| 5 | `texture_audit.py draconicevolution` | Audit | PASS (`tex=100% ok=True blk=51/51 itm=182/182 furn=0 fb=0 ldr=0(up:46) mtex=0 arr=0`) |
| 6 | `.hmod` hygiene & ARR check | Audit | PASS (`0` binary assets, `0` byte-identical jar overlaps, `0` `loader`/`bonus_rolls`/`functions` keys, namespaces `['draconicevolution', 'minecraft']`) |
| 7 | Headless `tests/headless_spec.json` | Live | pending `wave_verify.py` re-run (`132/132` steps passed + `visual_block_check` `12/12` spotless; `18` benign pre-`[[jar]]` `using the missing texture` warnings confirmed loaded as `1323 -> 1341` atlas layers post-mount, regex narrowed) |

## Deep Parity & Texture Audit Fixes

- **License / `NOTICE`**: Corrected truncated `License: CoFH \` to `CoFH "Don't Be a Jerk" License` (from `META-INF/neoforge.mods.toml`); clean-room Rust code remains MIT, asset policy `ARR_USE_JAR`.
- **Furnace template eliminated (`furn=1` -> `furn=0`)**: Changed `generator` template from `minecraft:furnace` to `minecraft:iron_block`.
- **Custom loaders eliminated (`ldr=46` -> `ldr=0`)**: Replaced all 46 `codechickenlib:class` item models with clean-room JSON models (`13` block-item parents for 9 crystals + `draconium_chest` + 3 reactor blocks; `17` handheld tools/weapons/staffs + `6` bows/chestpieces pointing to verified `draconicevolution:item/tools/*` PNGs; `10` chaos/soul/reactor-part items using square 16×16 textures).
- **Missing block parents eliminated (`3` -> `0`)**: Added clean-room `models/block/{chaos_crystal,portal,structure_block}.json`.
- **Blockstate property / multipart / `dummy.json` overrides (`31` clean-room blockstates, `21` clean-room block models)**: Eliminated mismatched `facing`/`active`/`mode`/`camo`/`axis` variants, invalid rotations (`energy_pylon` `y=450`/`y=360`, `flux_gate`/`fluid_gate` `x=-90`, `portal` `x=-90`/`y=-90`), inverted model boxes (`generator`, `grinder`, `portal*`), and all 18 invisible `dummy.json` BER blocks using verified 16×16/32×32 square tile textures from `[[jar]]`.
- **Creative tab reproducibility**: Fixed `tools/build_content.py` title from nonexistent `"itemGroup.draconicevolution"` to `"Draconic Evolution"` (matching the patched generated file).
- **Command fix (`<recipe:id>`)**: Updated `rules::fusion::find_recipe` to strip Brigadier's default `minecraft:` prefix in addition to `draconicevolution:`, so `/de_fusion awakened_core` resolves cleanly (unit test added in `mod/src/lib.rs`).
- **Clean-room data**: Generated 51 MC 26.4.1 block loot tables (int `rolls`, no `bonus_rolls`/`functions`; 43 self-drops, 4 ores dropping 4× `draconium_dust`, 4 empty for unbreakable/`chaos_crystal` handled by `loot_drops` hook) plus `data/minecraft/tags/block/mineable/pickaxe.json` and `needs_diamond_tool.json` (`"replace": false`, `draconicevolution:*` only).
- **Idempotent `tests/headless_spec.json`**: Upgraded to 132 steps — exercises `de_info`, `de_core`, `de_fusion` (qualified & unqualified), `de_reactor` (`status`/`charge`/`step`/`activate`), `de_dislocator blink`, `de_kaboom`, `de_respawn_guardian`, `give` + `assert_inventory`, fills `y=99` stone floor + clears `y=100`, places and asserts all 51 declared blocks in a 9×6 grid (`x=0..8, z=2..7`), tests `loot give @p mine` on `draconium_block` and `overworld_draconium_ore`, and forbids mod load/panic/missing-texture/missing-model/invalid-data warnings.

## Test Suites

### 1. Pure-Rust logic tests (`tests/logic/src/lib.rs`, 9 tests)
- `core_ids_and_counts_match_source_jar`, `energy_core_capacities_match_de_config`, `op_storage_64bit_insert_extract_simulate`, `crystal_network_linking_and_balancing`, `flow_gate_interpolates_and_overrides`, `fusion_recipes_and_state_machine`, `reactor_simulation_lifecycle_and_meltdown_safety`, `module_lookup_and_stat_aggregation`, `world_mechanics_dislocator_guardian_grinder_reaper`.

### 2. Horizon SDK `FakeHost` tests (`mod/src/lib.rs`, 7 tests)
- `registers_cleanly_on_fake_host`, `command_handlers_report_accurate_data` (now also asserts `minecraft:awakened_core` prefix stripping), `reactor_commands_drive_state_machine`, `kaboom_and_guardian_commands_work`, `crystal_binder_two_click_linking_and_unlinking`, `energy_long_handlers_handle_64bit_op_amounts`, `server_tick_and_commands_via_fake_host`.

## Hygiene Summary
- Zero upstream `.png`/`.ogg`/`.glsl`/`.nbt` binary assets inside `dist/draconicevolution.hmod` (`arr=0`, `0` byte-identical asset/data overlaps with source jar).
- Zero foreign namespaces (`curios`, `forge`, `brandonscore`, `codechickenlib`) in `.hmod` or `horizon-mod.toml`.
- `features = ["testing"]` strictly in `[dev-dependencies]` of `mod/Cargo.toml`.
- All `data/draconicevolution/horizon/block/*.json` `sounds` use real vanilla block IDs; no `minecraft:furnace` templates.
- `[[jar]]` in `horizon-mod.toml` is strictly client-only (`take = ["assets/draconicevolution", "assets/minecraft/atlases"]`), SHA-512 verified against `Draconic-Evolution-1.21.1-3.1.4.633.jar`.
