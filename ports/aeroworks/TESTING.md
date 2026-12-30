# Testing — Create: Aeroworks

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS** — 14 passed, 0 failed, 0 warnings |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **PASS** — 4 passed, 0 failed, 0 warnings |
| 3 | Content build (`tools/build_content.py`) | Content | **PASS** — 8 blocks (exact `state_properties`/`default_state` match), 34 standalone items, 42 clean-room `items/*.json` defs, 27 clean-room model overrides, 8 canonical 26.4.1 loot tables (singular `"modifier"` matching vanilla 26.4.1), 29 standalone 26.4.1 recipes (`joystick.json` skipped: `create:mechanical_crafting`; 22 foreign-ref `create:`/`simulated:`/`#c:`/`#create:` recipes omitted), `minecraft:mineable/axe` + `pickaxe` tags, `NOTICE` synced to `mod/NOTICE` |
| 4 | `cargo-horizon-mod build` + `fits` | Package | **PASS** — built portable `aeroworks.hmod` (`95,609` B, `162` entries incl. `NOTICE` `193` B, SHA-256 `62277656dd0bfa5d3d65a9bc626155926199f272f7f1d80e1b5620fe098d2439`) + `libaeroworks.so`, `fits --build 0342a42` -> `made for`, copied to `dist/aeroworks.hmod` |
| 5 | `cargo-horizon-mod check --json` | Package | **PARTIAL (external jar)** — bundle/manifest/data/`uses.json`/license passed; `verify_jars()` reports `jar aeroworks 1.5.0 (5f42a42ffe2a): not found by SHA-512` (CurseForge jar not indexed on Modrinth CDN) |
| 6 | `texture_audit.py aeroworks` | Static | **PASS** — `tex=100% ok=True blk=8/8 itm=42/42 furn=0 fb=0 ldr=0(up:20) mtex=0 arr=0`, `0` missing models, `0` `create:`/`neoforge:` refs in `mod/assets/`, `0` ARR leaks, `0` legacy loot `"functions"`, `0` foreign recipe refs, `NOTICE` bundled at `.hmod` root |
| 7 | Headless `horizon-client --headless --control` smoke (`tests/headless_spec.json`) | Live | **pending_verification** — idempotent open-air `y=100` over `y=99` stone floor placing/asserting all 8 declared blocks, 4 `loot give @p mine` + `assert_inventory` checks, `mount`/`console_channel`/`unmount`/`gyro`/`inspect`/`servo`/`servo_signal`/`servo_rpm`/`transform`, forbids `invalid data file data/aeroworks/recipe/`, loot/tag schema, missing-texture/model, load, and panic warnings |

## Run Command

```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/aeroworks/check.sh
python3 /home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold/texture_audit.py aeroworks
```
