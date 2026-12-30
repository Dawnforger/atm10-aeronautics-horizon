# Testing — XyCraft World (`xycraft_world`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (10/10 passed, 0 failed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (5/5 passed, 0 failed) |
| 3 | Clean-room content & model build (`tools/build_content.py`) | Content | PASS (313 loot tables, 14 worldgen files, 39 tags, 191 recipes, 1 creative tab, 346 models, 235 blockstate overrides, 326 `items/*.json`, 54 procedural PNGs, 157 `blocks.json` entries; 0 upstream bytes copied) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (0 warnings, `dist/xycraft_world.hmod` 664,114 bytes, SHA-256 `60182ef483252d1d3adcae97575d37cf8b5ec313a41e652f573f6c433cf810ec`, `jar xycraft_world 0.7.53 (1cc6d20e2e75): verified`, portable native build) |
| 5 | `scaffold/texture_audit.py xycraft_world` | Policy | PASS (`ok=True`, `tex=100%`, `arr=0`, `mod_asset_file_count=1184`, namespaces `c`, `xycraft_world`) |
| 6 | Full 332-blockstate / 326-item VFS audit (`mod/assets` + `[[jar]]`) | Assets | PASS (332/332 blockstates, 326/326 `items/*.json`, 157/157 atlas PNGs, 0 missing models, 0 missing textures, 0 custom loaders, 0 `cloudfx` refs, 0 foreign namespaces, 0 ARR leaks, 0 invalid recipe/worldgen refs) |
| 7 | Headless `horizon-client --headless --control` + visual check | Live | pending_wave_verify (53-step open-air `y=100` spec ready in `tests/headless_spec.json`) |

## Bytecode Audit Fixes Applied
- **`AureyBlock`** (64 blocks): fixed `.instabreak()` (`hardness: 0.0`, `explosion_resistance: 0.0`), added `pick_item` (`aurey_block_matte_pink` / `aurey_block_matte_glowing_pink`), and added `AureyBlockPart` (`use_item_on` dye recolor + glowstone upgrade).
- **`SidedLightSourceBlock`** (`lamp_cube_*`, `lamp_flush_*`, `lamp_lantern_*`, `lamp_pillar_*`): fixed `.destroyTime(2.0f)` (`hardness: 2.0`, `explosion_resistance: 2.0`) and added white `pick_item` matching upstream drops.
- **`RGBGlassBlock`** (32 blocks): added `allow_spawns` boolean state property (`CoreStateProperties.Spawnable`), added white `pick_item`, and added glowstone dust upgrade in `RgbGlassPart::use_item_on`.
- **Command dimension handling**: `/xycraft_world atmosphere` now queries `command.dimension.id(&*host)` instead of hardcoding `minecraft:overworld`.
- **Loot tables**: fixed all 186 dyeable block loot tables (Aurey -> matte pink, RGB glass -> white, Cube/Flush/Lantern/Pillar/RGB lamps -> white) to match `xycraft_world-0.7.53.jar` 1:1 (exact 313/313 block loot tables).
- **Recipes & creative tab**: expanded clean-room MC 26.4.1 recipes from 105 to 191 (all flat string ingredients, zero `neoforge:difference`/`intersection`) and added `data/xycraft_world/horizon/creative_tab/xycraft_world_tab.json` (326 items).
- **Clean-room assets**: replaced all 41 upstream custom loaders (`xycraft_core:connected_textures` x22, `neoforge:composite` x10, `neoforge:obj` x9) and all 78 `xycraft_core:block/cloudfx` model files (304 affected blockstates) with clean-room vanilla element models + 54 procedural 16x16 RGBA PNGs (`cloud_xy_*`, `cloud_dye_*`, `cloud_dye_glass_*`, `matte_dye_*`, `xychorium_gem_clean`) + inset `#cloud` cubes (`0.02..15.98`, `shade: false`) + 326 `items/*.json` + `assets/minecraft/atlases/blocks.json` (157 entries). Fixed `build_content.py` so it regenerates `items/*.json` instead of wiping them.
- **Determinism**: replaced `HashMap` with `BTreeMap` in `AtmosphereVolumeCache`.
- **SDK test bugfix**: fixed `sounds_use_real_block_ids_not_sound_groups` assertion in `mod/src/lib.rs` (it mistakenly rejected real block IDs instead of sound-group names).

## Headless Spec (`tests/headless_spec.json`, open-air `y=100`)
- `/xycraft_world info` → asserts `"332 blocks"`
- `/xycraft_world catalog lamps` → asserts `"xycraft_world/lamps: 113 blocks"`
- `/xycraft_world catalog ores` → asserts `"xycraft_world/ores: 18 blocks"`
- `/xycraft_world lamp_power 12` → asserts `"normal=12"`
- `/xycraft_world lamp_power 0` → asserts `"inverted=15"`
- `/xycraft_world atmosphere 0 100 0` → asserts `"0 active volume(s)"`
- `setblock` + `assert_block` + `loot give @p mine` at `y=100`:
  - `aluminum_ore_stone` → `"[item.xycraft_world.raw_aluminum]"`
  - `xychorium_ore_stone_blue` → `"[item.xycraft_world.xychorium_gem_blue]"`
  - `lamp_rgb_glowing_red` → `"[block.xycraft_world.lamp_rgb_glowing_white]"`
  - `aurey_block_fx_blue` → `"[block.xycraft_world.aurey_block_matte_pink]"`
  - `glass_viewer_rgb_red` → `"[block.xycraft_world.glass_viewer_rgb_white]"`
  - `lamp_cube_red` → `"[block.xycraft_world.lamp_cube_white]"`
- Additional `setblock` + `assert_block` placements: `aluminum_bricks_cloud_blue`, `glass_viewer_immortal`, `geyser`, `lamp_lantern_cyan`, `lamp_pillar_lime`, `lamp_pole_blue`
- Forbidden log patterns include `failed to load mod.*xycraft_world`, `panicked at.*xycraft_world`, `invalid data file.*xycraft_world`, `unknown block.*xycraft_world`, `unknown item.*xycraft_world`, `native blocks and items of xycraft_world`.
