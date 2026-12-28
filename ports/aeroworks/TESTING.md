# Testing — Create: Aeroworks

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS** — 14 passed, 0 failed, 0 warnings |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **PASS** — 4 passed, 0 failed, 0 warnings |
| 3 | Content build (`tools/build_content.py`) | Content | **PASS** — 8 blocks (with `state_properties`/`default_state`), 34 items, 8 canonical 26.4.1 loot tables, 51 normalized 26.4.1 recipes (`joystick.json` skipped: `create:mechanical_crafting`), `minecraft:mineable/axe` + `pickaxe` tags, `0` files in `mod/assets/` (`ARR_USE_JAR`) |
| 4 | `cargo-horizon-mod build` + `fits` | Package | **PASS** — built portable `aeroworks.hmod` + `libaeroworks.so`, `fits --build 0342a42` -> `made for`, copied to `dist/aeroworks.hmod` |
| 5 | `cargo-horizon-mod check --json` | Package | **PARTIAL (external jar)** — bundle/manifest/data/`uses.json`/license passed; `verify_jars()` reports `jar aeroworks 1.5.0 (5f42a42ffe2a): not found by SHA-512` (CurseForge jar not indexed on Modrinth CDN) |
| 6 | Automated compliance audit | Static | **PASS** — only `aeroworks`/`minecraft` namespaces, real block IDs for `sounds`, flat string recipe ingredients, 26.4.1 loot tables, `testing` feature only in `[dev-dependencies]`, 0 ARR leaks |
| 7 | Headless `horizon-client --headless --control` smoke (`tests/headless_spec.json`) | Live | **pending_native_build** — deferred to orchestrator wave-level `horizon-launcher native-build` |

## Run Command

```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/aeroworks/check.sh
```
