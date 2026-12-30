# Testing — Supplementaries

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (13/13 passed, 0 failed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (6/6 passed, 0 failed) |
| 3 | Content generator (`tools/build_content.py`) | Content | PASS (60 blocks, 18 items, 74 recipes, 59 loot tables, 78 item stubs, 17 clean-room model overrides, 3 blockstate overrides; ARR_USE_JAR clean-room verified) |
| 4 | `texture_audit.py supplementaries` | Assets/ARR | PASS (`tex=100% ok=True blk=60/60 itm=78/78 furn=0 fb=0 ldr=0(up:32) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/supplementaries.hmod`, 132,165 bytes, SHA-256 `16f83e0e370b6ba3da0484d8883e706f547078e9e384913662eebf7231604321`, `[[jar]]` verified, `libsupplementaries.so` built) |
| 6 | ARR / schema / blockstate audit | Policy | PASS (0 `.png`/`.ogg`/`.wav` in `.hmod`, 0 byte-identical upstream leaks vs jar, 0 recipe/loot/tag schema errors, 0 `state_light`/`default_state` mismatches, 0 non-string multipart `when`, `tab.supplementaries.supplementaries` resolves to `'Supplementaries'`) |
| 7 | Headless `horizon-client --headless --control` smoke | Live | pending verifier (`tests/headless_spec.json` updated: idempotent `y=100` over `y=99` stone floor, 7 commands, 18 placed blocks including former custom-loader/multipart/invisible blocks, `loot give @p mine` + `assert_inventory`, strict missing-texture/schema/load/panic forbidden log patterns) |

## Key Fixes (Wave 6 Texture & Parity Audit)
- **Eliminated ALL 9 custom loaders (`ldr=9 -> 0`)** via clean-room JSON model overrides pointing at existing jar sub-models:
  - Blocks (6): `blackboard`, `flower_box`, `flower_box_ceiling`, `flower_box_floor`, `jar`, `timber_frame_loader`.
  - Items (3): `confetti_popper`, `flute`, `quiver` (`neoforge:separate_transforms`).
- **Eliminated ALL 2 missing textures (`mtex=2 -> 0`)**:
  - `flint_shard` and `speedometer` have no PNG textures in `supplementaries-1.21.1-4.0.2-neoforge.jar`; overridden cleanly to `minecraft:item/flint` and `minecraft:item/clock_00`.
- **Fixed 5 `builtin/entity` invisible item/block renders**:
  - Clean-room overrides for `item/jar`, `item/cage`, `item/blackboard`, `item/altimeter`, `item/bubble_block`, `block/bubble_block`, and `blockstates/bubble_block.json`.
- **Fixed blockstate properties, `state_light`, `occludes`, and multipart `"when"` across all 60 blocks**:
  - Added exact `state_properties` + `default_state` matching upstream blockstates on 35 blocks; swapped conflicting templates (`speaker_block` off `note_block`, `rope` off `ladder`, `crank`/`sconce_lever` off `lever`, `redstone_illuminator` off `redstone_lamp`, `wind_vane`/`cage` off `iron_bars`, `enderman_head` off `carved_pumpkin`, `flax_block`/`fodder` off `hay_block`).
  - Fixed X-ray floor-hole `occludes: false` on `clock_block` (recessed 1px), `fodder` (layered thin block), and `spring_launcher` (`piston`).
  - Overrode `blockstates/rope.json` and `blockstates/crank.json` with clean-room multipart JSON using string `"when"` values (fixing upstream bool/int keys).
  - Fixed creative tab title from nonexistent `itemGroup.supplementaries.supplementaries` to real upstream key `tab.supplementaries.supplementaries` (`"Supplementaries"`).
  - Added 8 clean-room recipes (`ash_bricks`, `fodder`, `globe_sepia`, `iron_gate`, `gold_gate`, `pancake`, `present`, `flax_seeds`; 66 -> 74 total).
- **Fixed real gameplay bugs in `mod/src/`**:
  - `RedstoneIlluminatorPart`: implemented `neighbor_changed_v2` updating `power` property (`state_light` dims `15 - power`).
  - `HourglassPart`: added `"dynamic_light": true` to `hourglass.json` (previously ignored `light_emission`), crouch-click to empty hourglass, and dirty-only NBT writes/cleanup.
  - `CrankPart` & `SconceLeverPart`: persisted `power`/`powered` to blockstate properties and read state properties first in `block_signal`.
  - Added `SconcePart` for toggling `lit` on all 5 sconces (with `state_light`).
  - `BubbleBlowerItem`: fixed off-by-one bug where the final charge (`1 -> 0`) failed with `"Empty!"` instead of placing a bubble.
  - `RopeArrowItem`: accept `minecraft:cave_air` and `minecraft:void_air` in addition to `minecraft:air`.
  - Added `rules::with_state_property` and `rules::is_air_block_id` with unit tests in `tests/logic`.
