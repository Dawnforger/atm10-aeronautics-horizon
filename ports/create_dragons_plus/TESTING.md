# Testing: Create: Dragons Plus (`create_dragons_plus`)

- **Source Jar:** `/home/dawn/Desktop/atm10A server files/mods/CreateDragonsPlus-1.11.9.jar` (LGPL-3.0-or-later, `PERMISSIVE_EXTRACT`)
- **Target Horizon:** `nightly-2026-12-25-0342a42` (`0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC 26.4.1)
- **Packaged Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/create_dragons_plus.hmod` (216,002 bytes, 333 entries, SHA-256 `221d56cf0572aee0760c6b3d2f74b8852be715f0378761421203f1a34758b16c`)
- **Native Compatibility:** `portable` (`libcreate_dragons_plus.so` built cleanly)
- **Licenses in `.hmod`:** `LICENSE` (LGPL-3.0-or-later upstream text) and `NOTICE`

## Verification Results

Run `bash ports/create_dragons_plus/check.sh`:

1. **Logic unit tests (`tests/logic/`):** **8 passed, 0 failed, 0 warnings**
   - `mod_and_registry_ids_are_valid` — validates mod id, 4 core blocks, 3 core items, Dragon's Breath fluid/flowing/bucket, and all 16 vanilla dye variants
   - `exact_upstream_constants` — verifies `BUCKET_MB=1000`, `DRAGON_BREATH_BOTTLE_MB=250`, cauldron levels 1..=4, fragile tank capacity 1000 / amplified unit 250 / explosion min=1.0 max=4.0 fire=true, fan priorities (600/500/350), contact coloring cooldown 10, Dragon's Breath damage interval 5, mob jar 50 mB/s, freezing ticks 3, lift strength 5.0
   - `dragon_breath_cauldron_state_machine` — fill/drain with bottles & buckets + exact `(4.0 + level * 2.75) / 16.0` content height formula
   - `fluid_hatch_sneak_priority_and_targeting` — normal vs sneak transfer ordering, cardinal behind-block offsets, and placement facing rules
   - `fragile_fluid_tank_fill_drain_and_break_effects` — capacity clamping, fluid mismatch rejection, water/lava/dragon_breath/explosive fluid break classification (`lerp(fullness, 1.0, 4.0)`), comparator signal (0..=15), `hatch_placement_facing` (refuses vertical faces), and MC 26.4.1 signed ARGB dye bucket tints
   - `fan_processing_recipes_and_priorities` — all 4 `freezing` and 7 `ending` recipes + catalysts & priority order
   - `dye_palette_mixing_concrete_and_bulk_coloring` — 16 dye hex colors, lava concrete lookup, bulk coloring family conversion, 250 mB mixing ratios, cooldown & damage interval checks
   - `command_parser_and_formatter` — `/cdp info|config|dyes|recipes|process|color`

2. **FakeHost SDK tests (`mod/`):** **7 passed, 0 failed, 0 warnings**
   - `declares_expected_blocks_and_items` — verifies all 4 blocks (`fluid_hatch`, `dragon_breath_cauldron`, `fragile_fluid_tank`, `levitite_fragile_fluid_tank`), blockstate properties (`facing`, `waterlogged`, `level=1..4`), `item=false`/`pick_item=cauldron`, all 3 standalone items, `ModFluidTanks` (1000 mB), and `WorldFluid::check()`
   - `registers_fluid_models_for_all_17_world_fluids` — verifies sprite registrations for `dragon_breath` + 16 vanilla dye fluids
   - `registers_commands_on_fake_host_and_parses_rules` — verifies `register_commands` on `FakeHost` under `testing::with_mods` and live rule formatting
   - `command_arg_accepts_both_id_and_string` — verifies `arg_as_string` accepts both `CommandArgumentValue::Id` and `String`
   - `data_pack_files_gates_create_and_aeronautics` — verifies inline `optional_data.rs` gating (`0` standalone, `38` with `create`, `2` with `aeronautics`) and phase-safe `Hooks::data_pack_files`
   - `optional_data_entries_are_valid_json_keys` — verifies all 40 gated recipe/advancement keys and JSON payloads
   - `hatch_and_tank_rules_wire_cleanly` — verifies comparator signal, hatch placement facing, and explosive fluid lerp power wiring

3. **Content extraction (`tools/build_content.py`):**
   - Data: 191 standalone files extracted & normalized (0 invalid JSON, **4/4 block loot tables** converted to MC 26.4.1 `condition:{type}` + int `rolls: 1`, **crafting recipes** flattened to string ingredients, **advancements** renamed `recipe` -> `recipes`, 38 Create + 2 Aeronautics files gated inline in `mod/src/optional_data.rs`, 70 absent optional compat dye recipes skipped, 4 `create`/`sable` namespace tag files omitted)
   - Assets: 108 files extracted, 5 models patched from `create:` to vanilla fallbacks, 23 clean Horizon 26.4.1 `items/*.json` definitions generated (**16/16 dye buckets tinted** with `minecraft:constant` signed ARGB; 36 stale compat dye bucket item defs removed), 2 missing `en_us.json` keys added (`rare_blaze_package`, `rare_marble_gate_package`), 1 vanilla `atlases/blocks.json` preserved (4 fluid sprites), 105 unused compat dye blockstates/models skipped
   - Upstream licenses preserved: `UPSTREAM-LICENSE.txt` (also packed as `LICENSE` inside `.hmod`), `UPSTREAM-LICENSE-CREATE.txt`, `UPSTREAM-LICENSE-PONDER.txt`, and `NOTICE`

4. **Texture & `.hmod` static audit (`scaffold/texture_audit.py create_dragons_plus` + zip inspection):**
   - `tex=100% ok=True` (0 missing models, 0 missing textures, 0 custom loaders, 0 ARR leaks, 0 missing lang keys across 4 blocks / 3 items / 17 buckets, 0 `../` includes; `texture_audit.py` reports `blk=0/0 itm=0/0` because declarations are in Rust rather than `data/*/horizon/{block,item}/*.json`).
   - All 4 blockstates match declared `state_properties`.

5. **Package check (`cargo-horizon-mod build` + `check`):**
   - Passed cleanly; `native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/4b21053b491513f3991272cca1898e39889de06c`, `portable`.

## Headless Live Spec

`tests/headless_spec.json` is prepared for the orchestrator's wave-level `native-build` + headless runner:
- Runs `/cdp info`, `/cdp config`, `/cdp recipes freezing`, `/cdp process freezing minecraft:blaze_rod`, `/cdp process ending minecraft:apple`, `/cdp color red minecraft:white_wool`, `/cdp dyes` and asserts expected responses
- Clears open-air `y=100` region, places all 4 declared blocks (`fluid_hatch`, `dragon_breath_cauldron[level=2]`, `fragile_fluid_tank`, `levitite_fragile_fluid_tank`), asserts `loot give @s mine` drops for all 4 (`Fluid Hatch`, `Cauldron`, `Fragile Fluid Tank`, `Levitite Fragile Fluid Tank`)
- Gives `blaze_upgrade_smithing_template`, `rare_blaze_package`, `rare_marble_gate_package`, `dragon_breath_bucket`, and `red_dye_bucket`
- Forbids `failed to load mod.*create_dragons_plus`, `panicked at.*create_dragons_plus`, `invalid data file.*create_dragons_plus`, and `create_dragons_plus:.*skipped: recipe serializer create:`

## Known Gaps

See `STATUS.json["gaps"]` for the exact list (Create/Sable runtime mixins, cross-namespace tags, Dragon's Breath fluid entity damage & fragile tank AoE burst, dye contact ticks, optional compat dye mods, JEI/Ponder GUIs, and standalone vanilla model fallbacks).
