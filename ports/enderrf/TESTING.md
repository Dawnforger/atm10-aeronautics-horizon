# Testing: Ender Storage: Energy (`enderrf`)

## Verification Status

- **Mode:** `native` (`PERMISSIVE_EXTRACT`, MIT license)
- **Pinned Horizon:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC 26.4.1)
- **Status:** `check_passed` (awaiting `@verifier` wave run + visual block check)
- **Declared blocks:** `2` (`enderrf:ender_battery`, `enderrf:ender_flask`)
- **Output bundle:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/enderrf.hmod` (68,468 bytes, SHA-256 `1373b0961b460f85b7578f33a987685bea5f6e03257431ce20f9d5e25225829a`)
- **Native library built by `cargo-horizon-mod build`:** `mod/target/horizon-mod/native/0342a42bd827/libenderrf.so` (portable)

## Deep Audit Fixes Applied

1. **Redstone `output_mode` persistence bug (`mod/src/lib.rs`, `mod/src/game.rs`):** `block_entity_tick` previously only called `event.entity.set_client_update_fields(patch)` (one-shot unsaved fields in Horizon 0342a42), causing redstone-driven mode changes to revert next tick. Added `game::merge_into_compound(&mut event.entity.nbt, &patch)` so server NBT persists properly.
2. **Comparator analog output routing bug (`mod/src/lib.rs`):** Horizon dispatches `has_analog_output` / `analog_output` on `r.block_part(...)`, NOT `r.block_entity_part(...)`. Split out a dedicated `EnderrfBlockPart` attached via `r.block_part(...)` (and kept `EnderrfPart` distinct with an empty `impl BlockPart`).
3. **Diamond frequency lock item bug (`mod/src/lib.rs`):** Fixed `handle_interact` checking `minecraft:diamond_block` instead of `minecraft:diamond` (matches comment and EnderStorage `personalItem` default).
4. **Placement yaw rotation (`mod/src/lib.rs`):** Added dedicated `EnderrfItemPart` attached via `r.item_part(...)` implementing `ItemPart::on_block_placed_by` using `p.entity().rotation(&*host)` + `TileState::placed(yaw)` (matches upstream `TileEnderBattery.onPlaced` / `TileEnderFlask.onPlaced`).
5. **Same-frequency self-eject sync-spam guard (`mod/src/lib.rs`):** `eject_energy` and `eject_chemical` now skip net-zero transfers into an adjacent device on the exact same `freq.storage_key()`.
6. **Self-drop MC 26.4.1 loot tables (`tools/build_content.py`):** Added `data/enderrf/loot_table/blocks/{ender_battery,ender_flask}.json` (`"rolls": 1`, `"condition": {"type": "minecraft:survives_explosion"}`) so breaking either block drops itself instead of inheriting `minecraft:stone`'s cobblestone drop.
7. **Recipe tag normalization (`tools/build_content.py`):** Switched `ender_battery.json` wool key from inline array to vanilla `#minecraft:wool` tag (verified present in MC 26.4.1 resources) and obsidian to `minecraft:obsidian`.
8. **Authentic upstream MIT texture crops & multi-element tank models (`tools/build_content.py`):** Replaced generic X-pattern boxes with 14 crisp 16×16 tiles cropped from the real upstream `ender_battery.png`, `ender_flask.png`, and `pearl_chemical.png` (matching `endertank.obj` UV regions, auto-trimmed rod edges with opaque backing) and 12-element Horizon 26.4.1 tank models (obsidian base/cap, raised collar, 3 wool frequency pads, 4 corner blaze/chemical rods, glowing pearl core, front valve dial housing).

## Automated Checks (`bash ports/enderrf/check.sh`)

1. **Pure-Rust logic tests (`tests/logic`):** **12/12 passed**
   - `constants_match_upstream_jar`
   - `colors_and_item_ids_round_trip`
   - `frequency_parsing_locking_and_slots`
   - `pressure_state_matches_upstream_valve_rules`
   - `rotation_sync_comparator_and_slot_hit`
   - `energy_buffer_simulate_and_bounds`
   - `chemical_buffer_rejects_mixing_and_bounds`
   - `network_channels_isolation_and_text_codec`
   - `command_parser_handles_all_subcommands`
   - `mode_messages_match_upstream`
   - `frequency_separators_and_decode_text_resilience`
   - `tile_state_placed_rotate_and_summary`

2. **FakeHost SDK tests (`mod`):** **10/10 passed** (0 warnings)
   - `declares_both_blocks_and_registers_cleanly_on_fake_host`
   - `battery_energy_capability_respects_input_and_output_modes`
   - `battery_ejects_energy_to_adjacent_vanilla_energy_block`
   - `battery_skips_same_frequency_neighbor_eject`
   - `flask_chemical_capability_enforces_mode_and_shares_frequency`
   - `tile_nbt_round_trip_and_invocation_parser`
   - `commands_read_write_and_clear_channels`
   - `block_entity_tick_persists_redstone_mode_to_nbt`
   - `block_part_reports_comparator_analog_output`
   - `all_at_commands_work_end_to_end`

3. **Content build (`tools/build_content.py`):** passed (10 upstream MIT assets, 14 cropped block tiles, 12-element tank models, 1 shaped recipe, 2 MC 26.4.1 self-drop loot tables, pickaxe tag, `mod/NOTICE` preserved).

4. **Static texture audit (`scaffold/texture_audit.py enderrf`):** `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:2) mtex=0 arr=0` (note: native Rust mod declares blocks in `Hooks::blocks` rather than `data/*/horizon/block/*.json`, so `texture_audit.py` reports `blk=0/0`; all 2 blockstates, 12-element models, 14 texture PNGs, 2 `items/*.json`, 2 loot tables, and 1 recipe were independently JSON- and PNG-validated).

5. **Package & registry check (`cargo-horizon-mod build` + `check`):** passed (`portable`, 0 warnings).

## Headless Live Test Spec

`tests/headless_spec.json` updated to open-air `y=100` (`fill -3 99 -3 5 103 5 minecraft:air`) with 41 steps covering:
- `enderrf status`
- `battery set` / `add` / `get` (`55000/100000 FE (cmp=8)`) / `clear`
- `flask set` / `get` (`16000/64000 mB (cmp=4)`) / `clear`
- `give @s enderrf:ender_battery 1` and `give @s enderrf:ender_flask 1`
- `setblock 0 100 0 enderrf:ender_battery` and `setblock 2 100 0 enderrf:ender_flask`
- `at ... info`, `mode`, `freq` (both 3-word and colon spec), `rotate`, `lock`, `unlock`, and missing block error at `4 100 4`

## Known Horizon 0342a42 API Gaps

- **Dynamic custom item/block-entity rendering:** CodeChickenLib `codechickenlib:class` item renderers and live OBJ dial/button/liquid-level animations are replaced with static 12-element Horizon 26.4.1 tank models derived from real upstream MIT textures.
- **Mekanism chemicals:** Horizon 0342a42 lacks Mekanism's `Capabilities.CHEMICAL`; Ender Flask exposes clean-room `enderrf:chemical` (`ResourceHandler<Chemical>`) and `ender_flask.json` recipe is skipped until `c:ingots/osmium` exists.
- **World `SavedData`:** Horizon 0342a42 lacks a `saved_data` hook for global frequency buffers across server restarts; `EnderNetwork::encode_text` / `decode_text` are ready for immediate hookup when exposed, while per-block state persists in block-entity NBT.
- **Custom recipe serializer:** Upstream `enderstorage:create_recipe` is replaced with `minecraft:crafting_shaped` using `#minecraft:wool`.
