# Testing — Journeymap

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (12/12 passed, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (5/5 passed, 0 warnings) |
| 3 | `cargo-horizon-mod build` + `check` | Package | PASS (`journeymap.hmod`, 33,257 bytes, SHA-256 `5a417d221745253eb8ed54d4905afcb87d503001cf0032157a6f95072af3ca45`, portable nightly compat) |
| 4 | Headless `horizon-client --headless --control` smoke | Live | pending wave `native-build` (spec written in `tests/headless_spec.json`) |

## Asset Policy Audit (`ARR_USE_JAR`)
- `tools/build_content.py` refuses to pack any files under `mod/assets/` or `mod/data/`.
- Packaged `.hmod` verified via `zipfile`: contains only `horizon-mod.toml`, `Cargo.toml`, `Cargo.lock`, `uses.json`, and clean-room `src/{rules,game,lib}.rs`. Zero upstream textures, models, shaders, sounds, or lang files bundled.
- Removed bogus `quark` namespace from `horizon-mod.toml`, `tools/build_content.py`, and `tests/headless_spec.json` (`namespaces = []` since `id = "journeymap"` owns `journeymap`).
