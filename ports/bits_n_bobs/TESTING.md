# Testing — Create Bits 'n' Bobs (`bits_n_bobs`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS — 10/10 passed (0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS — 4/4 passed (0 warnings) |
| 3 | Content build (`tools/build_content.py`) | Content | PASS — 148 blocks, 1 item (`test_rope`), 149 item defs, 148 loot tables, 73 recipes, 48 tags, 1258 assets (3 OBJ models replaced) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS — `dist/bits_n_bobs.hmod` (1,345,478 bytes, SHA-256 `1ff87e2fe10ffc6fcf0a9d3dbf9813668b8b2b9e3cc0746dc29aa7eebe4f285c`, portable `native-1`) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending wave-level `horizon-launcher native-build` (`tests/headless_spec.json` updated with `/bitsnbobs` + block checks) |

## What Was Tested
- **Pure-Rust domain rules (`mod/src/rules.rs`)**: `BnbConfig` defaults & clamping bounds, `FlywheelState` moment of inertia / energy storage / transfer clamping / max velocity cap / angular mass tiers / driven smoothing, `LightState` power/forced_on/cage, `HeadlampMask` bitmask & CC block range bounds, `ThrottleLeverState` notch/step/shaft direction, `ChairState` arm/corner/inverted-corner/back-flat connections, `PlacingCogwheelChain` cost formula & bounds/node/axis/duplicate validation.
- **Horizon SDK (`mod/src/lib.rs`)**: `BitsNBobs` registration on `FakeHost`, `register_commands` pushing all 5 `/bitsnbobs` subcommands, `execute_command` output for `status`, `config`, `flywheel`, `chain_cost`, `peek`, and stateful maps for lights/levers/headlamps/chairs.
- **Package validation**: `cargo-horizon-mod build` compiled `libbits_n_bobs.so` against pinned Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` and `cargo-horizon-mod check` passed with zero asset/data/manifest errors.
