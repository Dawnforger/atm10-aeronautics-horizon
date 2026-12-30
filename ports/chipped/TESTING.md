# Testing — Chipped

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (16/16 passed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (7/7 passed) |
| 3 | Content build (`tools/build_content.py`) | Content | PASS (6,981 blocks, 277 palettes, 7 workbenches, 6 portable tools, 6,973 item-definition pointers, 110 clean-room multipart pane blockstates / 550 pane models, 6,981 MC 26.4.1 loot tables, 20 recipes; 0 upstream leaks, 0 foreign data namespaces) |
| 4 | Static texture & ARR audit (`scaffold/texture_audit.py chipped`) | Static | PASS (`tex=100%`, `ok=True`, `blk=0/0`, `itm=0/0` Rust-declared, `arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/chipped.hmod`, 4,726,618 bytes, SHA-256 `6fa8b385ddf7c7c5ba6f2d3cca48661be6dad5461d0ef7312d10f4292d7357c4`, 14,642 entries, `[[jar]]` verified, nightly compatibility: portable) |
| 6 | Headless `horizon-client --headless --control` smoke (`tests/headless_spec.json`) | Live | pending (resubmitted to `@verifier` after adding all 6,981 MC 26.4.1 loot tables & tightening `loot give` assertions; prior visual check PASS 12/12) |

## Audit Fixes Applied (Wave 5 Deep Audit)
- **Generated ALL 6,981 MC 26.4.1 block loot tables** (`data/chipped/loot_table/blocks/*.json`, 0 schema errors): integer `rolls: 1`, no `bonus_rolls`, singular `condition: {"type": "minecraft:survives_explosion"}`. Mirrors `BlockBehaviourMixin` bytecode:
  - 7 workbenches + 6,753 variant blocks: self-drop.
  - 207 doors (`*_door`): entry-level `minecraft:match_block` (`state: {"half": "lower"}`) so 2-tall doors drop 1 item.
  - 14 wall torches (`item=false`): drop their corresponding standing torch item.
- **Fixed all 191 property-less block template mismatches** (verified against Horizon 26.4.1 `model-states.json`):
  - 64 `basalt` variants: `minecraft:basalt` (`axis`) -> `minecraft:blackstone` (`sounds="minecraft:basalt"`, `hardness=1.25`, `resistance=4.2`).
  - 59 `deepslate` variants: `minecraft:deepslate` (`axis`) -> `minecraft:cobbled_deepslate` (`sounds="minecraft:deepslate"`, `hardness=3.0`, `resistance=6.0`).
  - 24 `froglight` variants (8 ochre, 8 pearlescent, 8 verdant): `minecraft:*_froglight` (`axis`) -> `minecraft:glowstone` (`sounds="minecraft:<base>"`, `light=15`, `hardness=0.3`, `resistance=0.3`).
  - 44 mushroom variants (22 brown, 15 red, 7 stem): multipart `HugeMushroomBlock` -> `minecraft:melon` (`sounds="minecraft:<base>"`, `hardness=0.2`, `resistance=0.2`).
- **Added 110 clean-room multipart glass-pane blockstates + 550 thin-pane model pointers** (`mod/assets/chipped/blockstates/` and `mod/assets/chipped/models/block/`) overriding the 93 `athena:pane_ctm` and 17 `athena:pane_pillar` jar blockstates so they render as thin connecting panes instead of falling back to `cube_all` full cubes (referencing jar textures only; `arr=0`).
- **Fixed special lantern hardness/resistance**: all 8 `SpecialLanternBlock` variants now declare `hardness=3.5`, `explosion_resistance=3.5` (matching vanilla lanterns) instead of inheriting `minecraft:stone`.
- **Wired `FacingBlockPart` (`state_for_placement`)** to all 104 `PropsKind::Facing` blocks (96 concrete `DirectionBlock` + 8 `SpecialLanternBlock`).
- **Hardened `parse_invocation` (`arg_id`)** to accept both `CommandArgumentValue::Id` and `CommandArgumentValue::String`.
- **Removed 20 stale `items/*.json` files** from the previous package (now exactly 6,973 = 6,967 blocks with items + 6 portable tools).
- **Expanded `tests/headless_spec.json`** to open-air `y=100`, placing 12 diverse benches/variants (including fixed basalt, deepslate, froglight, mushroom, Athena pane, special lantern, torch, DirectionBlock), `assert_block`, `assert_inventory`, 4 `loot give @p mine` checks with immediate `assert_message`, and expanded `forbidden_log_patterns`.

## Verified Behavior
- **Declared counts**: **6,981 blocks** (7 two-wide workbenches with `facing` + `model=main|side`, 6,960 palette variant blocks, 14 wall torches with `item=false` linked from 14 standing torches), **6 portable workbench tools** (`alchemy_book`, `chisel`, `multimeter`, `needles`, `saw`, `watering_can`), **277 conversion palettes** (0 unclaimed tags), **0 real blockstate schema mismatches** across all 6,981 blocks against Horizon 26.4.1 `model-states.json` (only benign vanilla-omitted `waterlogged`/`powered`/`distance`/`persistent` on doors, trapdoors, lanterns, dripstone, ladders, and leaves).
- `SoulSandPart::can_sustain_plant` wired to all `chipped:*` blocks in `chipped:soul_sand` (native equivalent of `NetherWartBlockMixin`).
- `Hooks::loot_drops` self-drop fallback wired for all 6,967 Chipped blocks with items (native equivalent of `BlockBehaviourMixin`).
- `Hooks::player_destroyed_block` removes the partner half of 2-wide workbenches after player destruction.
- `Hooks::register` registers `chipped:workbench` recipe type and raw serializer for the 7 `workbench_*.json` recipes.
- `ARR_USE_JAR` audit confirmed 0 leaked `.png`/`.ogg`/`.wav`/`/lang/` entries and 0 foreign `data/` namespaces inside `dist/chipped.hmod`.
