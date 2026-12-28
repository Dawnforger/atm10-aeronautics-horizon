# Testing — Oritech Things (`oritechthings`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS** (9/9) |
| 2 | Horizon SDK `FakeHost` & command tests (`mod/`) | Integration | **PASS** (5/5) |
| 3 | Clean-room content build (`tools/build_content.py`, `ARR_USE_JAR`) | Content | **PASS** (52 blocks, 3 items, 1 entity, 53 loot tables, 17 tags, 1 recipe, 0 copied assets, client-only `[[jar]]` verified) |
| 4 | `cargo-horizon-mod build` + `check` | Package | **PASS** (`dist/oritechthings.hmod`, 68,590 bytes, SHA-256 `7c29a0d8506a1424ed6efbe98620a69ad354bf72321998b978d3cffb28391248`) |
| 5 | `.hmod` ARR & namespace audit | Audit | **PASS** (`assets/` count = 0, namespaces = `['minecraft', 'oritechthings']`, all `sounds` are valid block IDs) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending (native mod — orchestrator runs wave `native-build`) |

## Verified Commands & Spec
`tests/headless_spec.json` checks:
- `/give @p oritechthings:addon_block_speed_tier_5`
- `/setblock 0 64 0 oritechthings:accelerator_magnetic_field`
- `/oritechthings info` -> contains `blocks=52`
- `/oritechthings addon speed 5` -> contains `speed tier 5`
- `/oritechthings magcost 100 5` -> contains `10225 RF`
- `/oritechthings frame 5 4` -> contains `14 frame blocks`
