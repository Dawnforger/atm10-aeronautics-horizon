# Testing — Create Propulsion: Simulated

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS — 15/15 passed (0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS — 4/4 passed (0 warnings) |
| 3 | Content build (`tools/build_content.py`) | Content | PASS — 30 blocks, 14 items, 416 assets extracted & normalized (1 BOM stripped, 13 `create:*` texture fallbacks, 1 uppercase backup removed, 6 obsolete item models removed, 1 clean-room `cable_spool.png` added), 17 recipes, 30 loot tables (2 generated), 38 fuel defs |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS — `dist/createpropulsion.hmod` (736,485 bytes, SHA-256 `2158b0d3a4e154373dccffecf62c10a1fd281e8a7e971f35c0e40f7ff2366d8d`, portable native library built; 1 non-fatal warning on 1.21.1 `worldgen/configured_feature/`) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending wave `native-build` (spec updated in `tests/headless_spec.json` with 10 commands/assertions) |

## Verification Details

- **Upstream parity verified via `javap`** against `createpropulsion-1.1.5.jar`:
  - All 30 blocks in `PropulsionBlocks` match `tools/build_content.py` and `rules.rs`.
  - `CoralGeneratorBlockEntity`: 1,000,000 FE capacity, 8,000 mB fluid tank, 10 mB/t, 16 FE/mB.
  - `SolidBurnerBlockEntity`: `MAX_HEAT = 400.0`.
  - `LiquidBurnerBlockEntity`: `MAX_HEAT = 600.0`, `FUEL_CONSUMPTION_MB = 2`, `BASE_BURN_DURATION = 20`.
  - `RedstoneTransmissionBlockEntity`: `MAX_VALUE = 256`, `FLICKER_THRESHOLD = 100`.
- **Commands tested**: `propulsion status`, `propulsion coral`, `propulsion fuel`, `propulsion solidfuel`, `propulsion thrust`, `propulsion atmosphere`, `propulsion scan`, `propulsion var`.
- **Runtime hooks**: `register` (fluid/energy caps + BlockParts/ItemParts), `server_started`, `server_stopping`, `server_tick` (`tick_world`), `register_commands`, `run_mod_command`, `BlockPart::neighbor_changed` (thrusters, redstone transmissions, tilt adapters).
