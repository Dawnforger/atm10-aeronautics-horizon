# Testing — Domum Ornamentum

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (17/17, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (8/8, 0 warnings) |
| 3 | Content conversion (`tools/build_content.py`) | Content | PASS (100 blocks, 57 textures, 55 atlas entries, 100 blockstates, 548 models / 8 flattened, 100 item defs, 100 loot tables, 56 vanilla recipes, 82 cutter recipes, 29 DO tags, 15 MC tags, 56 advancements, 100/100 block lang keys, `NOTICE` bundled) |
| 4 | Texture audit (`scaffold/texture_audit.py`) | Audit | PASS (`tex=100% ok=True blk=100/100 itm=100/100 furn=0 fb=0 ldr=0(up:209) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (portable `.hmod`, 679,604 bytes, SHA-256 `c0d301b4167afdd161779cbc60a0e3cec2bd9b4c33073a6f3a7daa1b3e7cb512`, `NOTICE` verified inside zip) |
| 6 | Headless `horizon-client --headless --control` | Live | pending re-verify (`tests/headless_spec.json` expanded for `@verifier`) |

## Fixes Applied in Deep Audit
- Added all 71 missing `block.domum_ornamentum.<id>` localization entries (upstream jar relied on dynamic Java `name.format` strings; fixed raw `[block.domum_ornamentum.framed_light]` in chat and raised `texture_audit` from `93%` to `100%`).
- Flattened all 56 vanilla crafting recipes from legacy 1.21.1 `{"item": ...}` / `{"tag": ...}` objects to MC 26.4.1 flat strings (`"minecraft:..."`, `"#minecraft:..."`).
- Converted all whole-number float fields in all 100 loot tables (`rolls: 1.0 -> 1`, `vanilla_slab_compat` `count: 2.0 -> 2`).
- Renamed `criteria.has_the_recipe.conditions.recipe` to plural `recipes` across all 56 advancements (`minecraft:recipe_unlocked` MC 26.4.1 schema).
- Reparented 6 override-only item models (`fancy_door`, `fancy_trapdoors`, `panel`, `post`, `vanilla_doors_compat`, `vanilla_trapdoors_compat`) directly to their default geometry `*_spec` models so none render invisible or as empty `thin_block`.
- Synthesized solid backing elements (`#bottom`/`#side`/`#top`) for the 6 flattened `allbrick` stair models (`dark_brick_stair*`, `light_brick_stair*`) where `minecraft:block/stairs` resolved outside the jar.
- Normalized non-canonical blockstate `x`/`y`/`z` rotations (`-90`, `360`, `450`, `540`) modulo `360` across all 100 blockstates.
- Added `assets/minecraft/atlases/blocks.json` registering all 55 non-GUI mod textures as `minecraft:single` entries.
- Bundled `NOTICE` into `mod/NOTICE` so it is packed at the root of `dist/domum_ornamentum.hmod`.
- Fixed `rules::variants_for_block` to accept `minecraft:`-defaulted bare IDs via `normalize_do_id`, matching `find_block` and `find_recipe`.

## Verified Details
- `data/domum_ornamentum/horizon/block/*.json`: 100 declared blocks, 0 template/blockstate property mismatches, 0 furnace templates, 0 fallback risks.
- `mod/src/catalog.rs`: exact match to all 100 declared blocks and all 82 upstream `domum_ornamentum:architects_cutter` recipes (0 missing, 0 mismatched block/count).
- `dist/domum_ornamentum.hmod`: 1,255 entries, contains `NOTICE` and `assets/minecraft/atlases/blocks.json` (55 sources), 0 non-flat recipes, 0 loot float fields, 0 missing block lang keys, 0 non-canonical blockstate rotations, 100 item definitions (stale `*_spec.json` item defs cleaned).
- `tests/headless_spec.json`: open-air `y=100`, verifies commands (`/do info`, `/do groups`, `/do list`, `/do variants`, `/do recipe`, `/do cutter`, `/do set`, `/do clear`, `/do cut`, plus error paths), 16 diverse block placements, 5 `loot give @p mine` assertions, and forbids `recipes: invalid ingredient`, `invalid data file`, and `using the missing texture for domum_ornamentum:`.
