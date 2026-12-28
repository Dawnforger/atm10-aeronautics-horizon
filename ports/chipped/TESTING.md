# Testing — Chipped

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (14/14 passed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (5/5 passed, 0 warnings) |
| 3 | Content build (`tools/build_content.py`) | Content | PASS (6,981 blocks, 277 palettes, 7 workbenches, 6 tools, 6,973 item-definition pointers, 7 loot tables, 20 recipes; 0 upstream leaks, 0 foreign data namespaces) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/chipped.hmod`, 1,921,406 bytes, SHA-256 `6054451a79532aa69adcf3121641a2c03f2179f7f8361dab563a3676e3504241`, `[[jar]]` verified, nightly compatibility: portable) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending (awaiting wave-level `horizon-launcher native-build`) |

## Verified Behavior
- All 6,981 blocks declared (7 two-wide workbenches with `facing` + `model=main|side`, 6,960 palette variant blocks, 14 wall torches with `item=false` linked from standing torches, 8 special lanterns with light levels 15/10, `occludes=false`, `facing`, and real block sound IDs).
- All 6 portable workbench tools (`alchemy_book`, `chisel`, `multimeter`, `needles`, `saw`, `watering_can`) declared and wired to `ToolPart`.
- `SoulSandPart::can_sustain_plant` wired to all `chipped:*` blocks in `chipped:soul_sand` (native Horizon equivalent of `NetherWartBlockMixin`).
- `Hooks::loot_drops` self-drop fallback wired for all Chipped variant blocks with items (native Horizon equivalent of `BlockBehaviourMixin`).
- `Hooks::player_destroyed_block` removes the partner half of 2-wide workbenches after player destruction.
- `Hooks::register` registers `chipped:workbench` recipe type and raw serializer for the 7 `workbench_*.json` recipes.
- Typed `/chipped` commands registered with `<name:id>` / `<name:integer>` / `<query:text>` and parsed via `CommandInvocation` (`info`, `bench`, `list`, `filter`, `convert`, `replace`, `next`, `palette`, `lookup`), including fallback handling for Horizon's `minecraft:<path>` canonicalization of bare `<id>` arguments.
- `ARR_USE_JAR` audit confirmed 0 leaked `.png`/`.ogg`/`.wav`/`/lang/`/`/blockstates/`/`/models/` entries and 0 foreign `data/` namespaces inside `dist/chipped.hmod`.
