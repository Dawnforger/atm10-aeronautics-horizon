# Testing: Ender Storage: Energy (`enderrf`)

## Verification Status

- **Mode:** `native` (`PERMISSIVE_EXTRACT`, MIT license)
- **Pinned Horizon:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC 26.4.1)
- **Status:** `check_passed`
- **Output bundle:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/enderrf.hmod` (54,689 bytes, SHA-256 `1e64092ea054d5c78b25f73a2e5b963fed62e7879de2aec16272fe58ec41282f`)
- **Native library built by `cargo-horizon-mod build`:** `mod/target/horizon-mod/native/0342a42bd827/libenderrf.so` (portable)

## Automated Checks (`bash ports/enderrf/check.sh`)

1. **Pure-Rust logic tests (`tests/logic`):** **10/10 passed**
   - `constants_match_upstream_jar` (`100_000` FE, `4_000` FE/t eject, `64_000` mB, `400` mB/t eject, 20-tick sync, 4,096 public frequencies)
   - `colors_and_item_ids_round_trip` (16 wool/dye colors, aliases, item id parsing)
   - `frequency_parsing_locking_and_slots` (public & private `@owner`, access checks, slot updates, 0..4095 index)
   - `pressure_state_matches_upstream_valve_rules` (redstone inversion, sticky unpowered mode, toggle flipping both flags, client exponential dial approach)
   - `rotation_sync_comparator_and_slot_hit` (`floor(yRot*4/360+2.5)&3`, modulo-4 rotate, comparator formula, hit-face slot selection)
   - `energy_buffer_simulate_and_bounds` (simulate/execute, capacity clamp, comparator)
   - `chemical_buffer_rejects_mixing_and_bounds` (simulate/execute, mismatch rejection, clear-on-empty, capacity clamp)
   - `network_channels_isolation_and_text_codec` (public vs private isolation, deterministic encode/decode round-trip)
   - `command_parser_handles_all_subcommands` (`/enderrf status`, `battery`, `flask`, `at`)
   - `mode_messages_match_upstream` (`"Ender Battery set to: Output"` / `"Input"`, `"Ender Flask set to: Output"` / `"Input"`)

2. **FakeHost SDK tests (`mod`):** **6/6 passed** (0 warnings)
   - `declares_both_blocks_and_registers_cleanly_on_fake_host` (verifies `enderrf:ender_battery` & `enderrf:ender_flask` declarations with `minecraft:stone` template, `item = true`, `occludes = Some(false)`)
   - `battery_energy_capability_respects_input_and_output_modes` (exercises `BatteryEnergyHandler` / `EnergyHandler` via `ServerHost::transaction`, Input/Output enforcement, shared frequency sync, comparator signal)
   - `battery_ejects_energy_to_adjacent_vanilla_energy_block` (verifies real `LevelRef::capability(server, &ENERGY, ...)` pushes exact `4_000` FE/tick to adjacent `FakeBattery`)
   - `flask_chemical_capability_enforces_mode_and_shares_frequency` (exercises `FlaskChemicalHandler` / `ResourceHandler<Chemical>`, mismatch rejection, mode enforcement, shared frequency sync)
   - `tile_nbt_round_trip_and_invocation_parser` (upstream `rot`, `ir`, `output_mode`, `freq`, `owner` NBT round-trip and `CommandInvocation` argument mapping)
   - `commands_read_write_and_clear_channels` (exercises `exec_command` for `battery set/get/clear`, `flask set`, and `status`)

3. **Content build (`tools/build_content.py`):** passed (0 warnings)
   - Extracted 10 upstream MIT assets (`textures/`, `lang/en_us.json`, `models/endertank.obj`).
   - Generated 4 crisp 16×16 block atlas tiles derived from upstream MIT textures + Horizon 26.4.1 blockstates, tank-proportioned block models, item models, and item definitions.
   - Converted `data/enderrf/recipe/ender_battery.json` to `minecraft:crafting_shaped`.
   - Skipped `data/enderrf/recipe/ender_flask.json` (depends on Mekanism `c:ingots/osmium`).
   - Preserved `data/minecraft/tags/block/mineable/pickaxe.json`.
   - Bundled `mod/NOTICE` with upstream MIT attribution.

4. **Package & registry check (`cargo-horizon-mod build` + `check`):** passed (0 warnings)

## Headless Live Test Spec

`tests/headless_spec.json` is ready for the wave-level `horizon-launcher native-build` + `scaffold/headless_test_runner.py` run. It tests:
- `/enderrf status`
- `/enderrf battery set red:green:blue 50000` & `battery get` (`cmp=8`)
- `/enderrf flask set cyan:cyan:cyan mekanism:steam 16000`
- `give @s enderrf:ender_battery 1` & `give @s enderrf:ender_flask 1`
- `setblock 0 64 0 enderrf:ender_battery`
- `/enderrf at 0 64 0 info`, `mode` (`Output`), and `freq red green blue`

## Known Horizon 0342a42 API Gaps

- **Dynamic custom item/block-entity rendering:** CodeChickenLib `codechickenlib:class` item renderers and live OBJ dial/button/liquid-level animations are approximated with static Horizon 26.4.1 tank models derived from upstream MIT textures.
- **Mekanism chemicals:** Horizon 0342a42 does not include Mekanism's `Capabilities.CHEMICAL`; Ender Flask registers a clean-room `enderrf:chemical` capability (`ResourceHandler<Chemical>`) matching the same semantics, and `ender_flask.json` recipe is skipped until `c:ingots/osmium` exists.
- **World `SavedData`:** Horizon 0342a42 has no `saved_data` hook for persisting global frequency buffers across server restarts. `EnderNetwork::encode_text` / `decode_text` are already implemented in `rules.rs` for immediate hookup when a save-dir hook is exposed; per-block state (`rot`, `ir`, `output_mode`, `freq`, `owner`) persists in block-entity NBT.
- **Custom recipe serializer:** Upstream `enderstorage:create_recipe` is replaced with standard `minecraft:crafting_shaped` for `ender_battery`.
