# Testing — Akashic Tome

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (11/11 passed, 0 failed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (4/4 passed, 0 failed, 0 warnings) |
| 3 | Content build (`tools/build_content.py`) | Content | PASS (3 clean-room data JSON + 1 item def JSON; `[[jar]]` verified, 0 ARR assets copied) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/akashictome.hmod`, 35177 bytes, SHA-256 `c1749b6071c354e1c7e8c9a782d5b4fb21d30d011f4ff890bde8ff8f817fa740`, portable native-1, `libakashictome.so` built cleanly, `jar akashictome 1.8-30` verified) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending orchestrator wave-level `native-build` (`tests/headless_spec.json` updated with `give @s akashictome:tome 1`, `akashictome info`, `akashictome list`, and forbidden log checks) |

## Verification Notes
- First build required `CARGO_NET_OFFLINE=false` to cache `wasi v0.11.1+wasi-snapshot-preview1` used by `cargo-horizon-mod build`.
- Inspected `dist/akashictome.hmod` archive contents via Python `zipfile`: zero upstream textures, models, sounds, or lang files are bundled.
- `FakeHost` in SDK `0342a42` does not implement `BackendMut::living_set_hand_item`; player-hand command mutations are verified on the real server backend via `tests/headless_spec.json`.
