# Testing — XyCraft Machines

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS** (16/16) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **PASS** (4/4) |
| 3 | Clean-room content build (`tools/build_content.py`) | Content | **PASS** (37 blocks, 67 items, 19 fluids, 36 loot tables, 27 recipes, 0 `assets/` files, `[[jar]]` wired) |
| 4 | `cargo-horizon-mod check` (project) | API/Manifest | **PASS** (portable, 343 API items, 0 errors) |
| 5 | `cargo-horizon-mod build` + ARR/namespace audit | Package | **PASS** (`dist/xycraft_machines.hmod`, 194 entries, 0 `assets/`, 0 foreign `data/`) |
| 6 | `cargo-horizon-mod check <file.hmod>` | Remote Jar Lookup | **EXPECTED WARN** — CurseForge-only `xycraft_machines-0.7.53.jar` is not on Modrinth (staged locally in `~/.local/share/horizon/jars/`) |
| 7 | Headless `horizon-client --headless --control` smoke | Live | **pending** (awaits wave-level `horizon-launcher native-build` by orchestrator) |

## Live Verification Spec (`tests/headless_spec.json`)
- Gives `xycraft_machines:aluminum_wrench` and `xycraft_machines:flare_rod`
- Places `xycraft_machines:light_field` at `(0, 64, 0)`
- Runs `/xycraft_machines status`, asserts `[xycraft_machines] light_fields=`
- Runs `/xycraft_machines extractor list`, asserts `27 extractor recipes`
- Runs `/xycraft_machines tank form 0 64 0 4 4 4`, asserts `capacity=64000 mB`
- Runs `/xycraft_machines cell -5`, asserts `stored=495/500`
