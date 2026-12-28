# Testing: Create: Dragons Plus (`create_dragons_plus`)

- **Source Jar:** `/home/dawn/Desktop/atm10A server files/mods/CreateDragonsPlus-1.11.9.jar` (LGPL-3.0-or-later, `PERMISSIVE_EXTRACT`)
- **Target Horizon:** `nightly-2026-12-25-0342a42` (`0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC 26.4.1)
- **Packaged Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/create_dragons_plus.hmod` (208,673 bytes, SHA-256 `0546acc2b2c2d9d4b4e0afa65105f5ddfa4d32f588cb15871a79dcbf4068cba0`)
- **Native Compatibility:** `portable` (`libcreate_dragons_plus.so` built cleanly)

## Verification Results

Run `bash ports/create_dragons_plus/check.sh`:

1. **Logic unit tests (`tests/logic/`):** **8 passed, 0 failed, 0 warnings**
   - `mod_and_registry_ids_are_valid` — validates mod id, 4 core blocks, 3 core items, Dragon's Breath fluid/flowing/bucket, and all 16 vanilla dye variants
   - `exact_upstream_constants` — verifies `BUCKET_MB=1000`, `DRAGON_BREATH_BOTTLE_MB=250`, cauldron levels 1..=4, fragile tank capacity 1000 / amplified unit 250, fan priorities (600/500/350), contact coloring cooldown 10, Dragon's Breath damage interval 5, mob jar 50 mB/s, freezing ticks 3, lift strength 5.0
   - `dragon_breath_cauldron_state_machine` — fill/drain with bottles & buckets + exact `(4.0 + level * 2.75) / 16.0` content height formula
   - `fluid_hatch_sneak_priority_and_targeting` — normal vs sneak transfer ordering and cardinal behind-block offsets
   - `fragile_fluid_tank_fill_drain_and_break_effects` — capacity clamping, fluid mismatch rejection, water/lava/dragon_breath/explosive fluid break classification
   - `fan_processing_recipes_and_priorities` — all 4 `freezing` and 7 `ending` recipes + catalysts & priority order
   - `dye_palette_mixing_concrete_and_bulk_coloring` — 16 dye hex colors, lava concrete lookup, bulk coloring family conversion, 250 mB mixing ratios, cooldown & damage interval checks
   - `command_parser_and_formatter` — `/cdp info|config|dyes|recipes|process|color`

2. **FakeHost SDK tests (`mod/`):** **3 passed, 0 failed, 0 warnings**
   - `declares_expected_blocks_and_items` — verifies all 4 blocks (`fluid_hatch`, `dragon_breath_cauldron`, `fragile_fluid_tank`, `levitite_fragile_fluid_tank`), blockstate properties (`facing`, `waterlogged`, `level=1..4`), `item=false`/`pick_item=cauldron`, all 3 standalone items, `ModFluidTanks` (1000 mB), and `WorldFluid::check()`
   - `registers_fluid_models_for_all_17_world_fluids` — verifies sprite registrations for `dragon_breath` + 16 vanilla dye fluids
   - `registers_commands_on_fake_host_and_parses_rules` — verifies `register_commands` on `FakeHost` under `testing::with_mods` and live rule formatting

3. **Content extraction (`tools/build_content.py`):**
   - Data: 231 files extracted & normalized (0 invalid JSON, 70 absent optional compat dye recipes skipped, 4 `create`/`sable` namespace tag files omitted)
   - Assets: 108 files extracted, 5 models patched from `create:` to vanilla fallbacks, 23 Horizon 26.4.1 `items/*.json` definitions generated, 1 vanilla `atlases/blocks.json` preserved, 105 unused compat dye blockstates/models skipped
   - Upstream licenses preserved: `UPSTREAM-LICENSE.txt`, `UPSTREAM-LICENSE-CREATE.txt`, `UPSTREAM-LICENSE-PONDER.txt`

4. **Package check (`cargo-horizon-mod build` + `check`):**
   - Passed cleanly; `native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/4b21053b491513f3991272cca1898e39889de06c`, `portable`.

## Headless Live Spec

`tests/headless_spec.json` is prepared for the orchestrator's wave-level `native-build` + headless runner:
- Runs `/cdp info`, `/cdp process freezing minecraft:blaze_rod`, `/cdp process ending minecraft:apple`, `/cdp color red minecraft:white_wool`, `/cdp dyes` and asserts expected responses
- Gives `create_dragons_plus:blaze_upgrade_smithing_template`, `create_dragons_plus:dragon_breath_bucket`, and `create_dragons_plus:fluid_hatch`
- Checks logs for absence of load failures or panics

## Known Gaps

See `STATUS.json["gaps"]` for the exact list (Create/Sable runtime mixins, cross-namespace tags, live fragile tank break execution, per-entity fluid contact ticks, optional compat dye mods, JEI/Ponder GUIs, and standalone vanilla model fallbacks).
