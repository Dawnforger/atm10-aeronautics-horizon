# Testing — Domum Ornamentum

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (13/13, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (6/6, 0 warnings) |
| 3 | Content conversion (`tools/build_content.py`) | Content | PASS (100 blocks, 57 textures, 100 blockstates, 548 models / 8 flattened, 100 item defs, 100 loot tables, 56 vanilla recipes, 82 cutter recipes, 29 DO tags, 15 MC tags, 56 advancements) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (portable `.hmod`, 676,524 bytes, SHA-256 `49bf0a86acd624d39509e73f985467ed2edd019420978b3f675e67eff9f9ee26`) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending (awaiting orchestrator wave-level `native-build`) |

## Verified Details
- `data/domum_ornamentum/horizon/block/*.json`: exact upstream `hardness`/`explosion_resistance` verified via `javap` (`3.5/3.5` cutter, `0.1/0.1` floating carpets, `2.0/3.0` vanilla compat fence/gate/slab/stairs/wall, `3.0/3.0` post/panel/doors/trapdoors, `3.0/1.0` barrels/bricks/all-bricks/extras/framed lights/timberframes/shingles/shingle slab/pillars/paper walls).
- Blockstate audit: 0 undeclared state properties across all 100 blockstates.
- Model/item audit: 0 empty texture keys, 0 missing PNGs, 0 unresolved `#texture` refs, 0 missing item models, 0 remaining `neoforge:composite` loaders.
- Data audit: 0 `neoforge:` or `#c:` references in recipes, loot tables, tags, or advancements; 0 `block_state_property` left in loot tables.
- Commands use `<name:id>` and `<name:integer>`, and bare names defaulted to `minecraft:` by Horizon's `ResourceLocationArgument` are handled cleanly by `CutterGroup::parse`, `find_block`, and `find_recipe`.
