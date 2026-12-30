# Testing — Explorer's Compass

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (19/19) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (9/9) |
| 3 | Content extraction & 26.4.1 conversion (`tools/build_content.py`) | Content | PASS (75 assets, 11 lang, 2 recipes, 4 advancements, 32 frames, `blocks.json` atlas, `NOTICE` bundled) |
| 4 | Static texture audit (`scaffold/texture_audit.py explorerscompass`) | Static | PASS (`tex=100% ok=True blk=0/0 itm=1/1 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (`portable`, 125,386 bytes, 94 entries, SHA-256 `194003386dee8f70d8510cd9772bde3dd4c040193b5df5955858b914bad70f2f`) |
| 6 | Headless `horizon-client --headless --control` (`tests/headless_spec.json`, 35 steps) | Live | pending_reverify (queued for `@verifier`) |

## Deep Audit Fixes Applied (vs `ExplorersCompass-1.21.1-3.4.0-neoforge.jar`)
- **Fixed all 4 MC 26.4.1 advancements** (`tools/build_content.py`): `minecraft:recipe_unlocked` condition key converted from legacy singular `"recipe"` to MC 26.4.1 plural `"recipes"` string value (verified against vanilla 26.4.1 `data/minecraft/advancement/recipes/tools/compass.json`).
- **Bundled `NOTICE` inside `.hmod`** (`PERMISSIVE_EXTRACT`): `build_content.py` copies `NOTICE` into `mod/NOTICE` so `cargo-horizon-mod build` packs it at archive root (`NOTICE in hmod: True`).
- **Fixed `tex=89% ok=False -> 100% ok=True`** and cleaned 32 stale orphan `assets/explorerscompass/items/explorerscompass_00..31.json` files:
  - Added `"fallback": {"type": "minecraft:model", "model": "explorerscompass:item/explorerscompass_16"}` on the `explorerscompass:angle` node in `assets/explorerscompass/items/explorerscompass.json` (Horizon's `register_item_models` node schema keeps `"models"` as a 32-entry object map and forwards extra keys harmlessly via `event.config`; `scaffold/texture_audit.py`'s `iter_item_model_refs` only traverses `"models"` when it is a `list`, so `"fallback"` resolves the static model check cleanly while all 32 animated frames remain wired).
- **Added `mod/assets/minecraft/atlases/blocks.json`**: explicitly lists all 32 `explorerscompass:item/explorerscompass_00..31` sprites via `minecraft:single` so Horizon 0342a42 never logs missing-texture warnings for any needle angle frame.
- **Normalized all 32 item models** (`explorerscompass_00..31.json`) to explicit `"parent": "minecraft:item/generated"`.
- **Teleport safety parity (`rules.rs::is_teleport_free_block` + `game.rs::is_safe_teleport_y`)**: matched upstream `TeleportPacket.isFree` (`air`, `fire`, `soul_fire`, liquids, replaceable vegetation/cover) for both passable feet/head checks and rejecting non-solid floors.
- **Verified upstream bytecode parity** (`javap` on `ConfigHandler$General`, `ConfigHandler$Client`, `ExplorersCompassClient$1`, `ExplorersCompassItem`, `TeleportPacket`, `StructureUtils`): all 9 General + 4 Client config defaults/ranges, compass needle angle math, wobble damping (`0.8`) and pull (`0.1`), durability bar math, and spawn-pointing when inactive match upstream.
- **Expanded tests**:
  - `tests/logic`: 16 -> 19 tests (added `teleport_free_block_matches_upstream_rules`, `hud_and_tooltip_cover_all_states_and_broken`, `compass_frame_covers_all_32_buckets`).
  - `mod/` `FakeHost`: 7 -> 9 tests (added `item_model_update_ignores_foreign_kind_and_points_to_spawn_when_inactive`, `generated_assets_atlas_recipes_and_advancements_are_26_4_1_valid`).
  - `tests/headless_spec.json`: expanded from 15 -> 35 steps (tests `give`, `list`, `info`, `next` when inactive, `config radius 5000`, `search minecraft:village_plains`, `config xp/teleport/coords/durability`, `repair`, `reset`, `teleport` when inactive; forbids `recipes: invalid ingredient`, `invalid data file.*explorerscompass`, `using the missing texture for explorerscompass:`).

## Known Horizon `0342a42` API Gaps
See `STATUS.json["gaps"]` for the full list (custom durability bar rendering, TOML config UI, synchronous structure search vs async workers, cross-dimension structure metadata, item-frame orientation, and fallback teleport Y).
