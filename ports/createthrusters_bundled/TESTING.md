# Testing — Create Gadgets & Gizmos Bundled

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (17/17 passed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (4/4 passed) |
| 3 | Content build (`tools/build_content.py`, ARR clean-room) | Content | PASS (51 blocks, 37 items, 51 loot tables, 35 recipes; 0 `assets/` entries) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/createthrusters_bundled.hmod`, 92,935 bytes, portable, SHA-256 `36fd4fc9243de3f9070e434b4d996536678796abe9762fc48d17be51ff7ad686`) |
| 5 | ARR & namespace audit (`.hmod` zip inspection) | Compliance | PASS (183 entries, 0 `assets/`, namespaces strictly `['createthrusters_bundled', 'minecraft']`) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending wave-level `horizon-launcher native-build` (spec ready in `tests/headless_spec.json`) |

## Verified Upstream Parity Notes
Constants and fuel tables were cross-checked directly against nested `META-INF/jarjar/createthrusters-2.0-pre-release-4.jar` via `javap` and `createthrusters/default-fuels.json`:
- `ThrusterBlockEntity.FUEL_CAPACITY = 16000` mB and `DEFAULT_BEAM_COLOR = 0xFF3A3A` (`16726586`).
- `ThrusterBlockEntity` exhaust damage/fire constants (`2.0` standard, `4.0` smelting / `10s`, `2.0` smoking / `2s`, `2.0` haunting / `4s`).
- `CTConfigs$Common` / `CTConfigs$Server` defaults verified (`900.0` base thrust, `80.0` airflow, `5.6` mB/t, `1.35` exponent, `1.5x` beam/oxidized, `30` FE/t, `100,000` FE buffer, `215.0` pN RCS, `5,883` FE/t @ 256 RPM, `96,800` SU, `0.85` alternator efficiency, `600t` scorching fuel cooling).
- `SmartBatteryBlockEntity`: `10,000,000` FE (1 block) → `5,000,000,000` FE (81 blocks).
- `SmartTankBlockEntity`: `16,000` mB/block (2x Create tank).
- `default-fuels.json`: all 29 unique fluid fuel entries (excl. `flowing_*`) and 11 solid fuel entries (`oxidized_solid_fuel = 3200t`, `oxidized_creative_blaze_cake = infinite`).
