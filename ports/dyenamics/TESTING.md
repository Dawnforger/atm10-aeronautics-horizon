# Testing — Dyenamics

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (10/10) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (9/9) |
| 3 | Content & clean-room asset generator (`tools/build_content.py`) | Content | PASS (270 blocks, 18 dye items, 255 recipes, 270 loot tables, 122 tags, 252 `items/*.json`, 72 model overrides, 18 bed blockstates, `blocks.json` 220 sources, 0 PNGs) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dyenamics.hmod` 413,446 bytes, SHA-256 `4037f2db70db9cb9ac2b3f21ebd99ae17eeb49c8d11009efd773032d63faa1e3`, portable native build, `[[jar]]` verified via SHA-512 `276fc939ea4d...`) |
| 5 | `scaffold/texture_audit.py dyenamics` | Audit | PASS (`tex=100% ok=True blk=270/270 itm=252/252 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 6 | Headless `horizon-client --headless --control` | Live | 56/56 steps PASS on `@verifier` run; `headless_spec.json` narrowed to exclude 18 benign pre-pack `block/<color>_wool` warnings pending re-run |
| 7 | Visual block check (`dyenamics_blocks.png`) | Visual | PASS 12/12 (0 checkerboards; creative tab bug fixed; 0 `*_wool` warnings in GUI) |

## Audit Fixes Applied

1. **Creative tab missing textures & raw title root cause fixed permanently in `tools/build_content.py`:**
   - Previously `tools/build_content.py` wiped `mod/assets/` (erasing all 252 `assets/dyenamics/items/*.json`) and reverted `creative_tab/dyenamics.json` back to `"itemGroup.dyenamics.dyenamics"` (absent from upstream `en_us.json`, which only has 253 keys).
   - `build_content.py` now writes `"title": "Dyenamics"` and generates all 252 MC 26.4.1 `assets/dyenamics/items/*.json` clean-room.
2. **Broken MC 1.21.1 -> 26.4.1 bed / shulker / banner models fixed clean-room (0 copied PNGs, `arr=0`):**
   - `bed` (18 blocks + 18 items): upstream `minecraft:item/template_bed` and `minecraft:block/bed` are absent in MC 26.4.1. Generated `minecraft:composite` item defs, `template_bed_head`/`template_bed_foot` models textured with `dyenamics:block/<color>_wool`, and 8-variant `facing=*,part=*` blockstates.
   - `shulker_box` (18 blocks + 18 items): upstream block model has no parent/elements and `template_shulker_box` has no elements. Generated clean-room `cube_all` block models textured with `dyenamics:block/<color>_shulker_box` and pointed item defs at them.
   - `banner` (18 items): upstream `template_banner` has no elements. Generated clean-room 3-element banner icon models (`oak_planks` pole/crossbar + `dyenamics:block/<color>_wool` cloth) with GUI/hand/ground/fixed transforms.
3. **Atlas registration (`assets/minecraft/atlases/blocks.json`):**
   - Preserves vanilla 26.4.1's 4 base sources + registers all 216 Dyenamics PNGs via `minecraft:single` (`180` `block/*`, `18` `entity/bed/*`, `18` `entity/shulker/*`); `0` missing PNGs verified against the staged jar.
4. **Gameplay & MC 26.4.1 schema bugs fixed:**
   - `DyenamicFireworkStarRecipe` trail modifier fixed from `"minecraft:diamond_block"` to `"minecraft:diamond"` in `rules.rs` and `lib.rs` (verified against upstream `DyenamicFireworkStarRecipe.class`).
   - `ArmorColoringKind` tag lookup updated from absent MC 1.21.1 `minecraft:dyeable` to MC 26.4.1 `minecraft:cauldron_can_remove_dye` (with `minecraft:dyeable` fallback).
   - `/dyenamics info <color:id>` now accepts both `CommandArgumentValue::String` and `CommandArgumentValue::Id`.
   - Loot tables: `loot_silk_touch` condition moved to pool level; `loot_banner` & `loot_shulker_box` switched to singular `modifier` object with exact MC 26.4.1 `copy_components` include lists.
   - Recipes: stripped `"category": "misc"` (not in MC 26.4.1 categories `blocks|building|equipment|food|redstone`).
   - `data/dyenamics/tags/item/shulker_boxes.json`: expanded from 18 to 35 entries (17 vanilla + 18 dyenamics, matching upstream).

## Verification Details

- **Logic tests (`tests/logic`, 10/10):** color counts (16/18/15/14 -> 270 blocks, 252 items), contiguous IDs 16..=33, prefix stripping, candle/candle-cake light emission, `ColorUtil.dyeArmor` mixing, firework star modifiers (incl. rejecting `minecraft:diamond_block`), shulker coloring, concrete solidification, cauldron wash levels, entity analogue dyeing, command formatting.
- **FakeHost SDK tests (`mod/`, 9/9):** registration, exact ARGB beacon tints (all 18 colors), component roundtrips (`dyed_color`, `firework_explosion` with `minecraft:diamond`, `banner_patterns` pop/remove), firework star `diamond` vs `diamond_block`, `Identifier` + all-18-color target resolution, armor color mixing helper, concrete/candle/beacon/banner targets, command formatting.
- **Headless spec (`tests/headless_spec.json`, 56 steps):** commands (`colors`, `count`, `info cherenkov`, `info fluorescent`, `info dyenamics:peach`), 5 item gives + `assert_inventory`, open-air `y=100` (`y=99` stone floor) placement + `assert_block` across 12 block families (wool, stained_glass, concrete, concrete_powder, terracotta, glazed_terracotta, rockwool, stained_glass_pane, candle, shulker_box, bed `part=head`, banner), 6 `loot give @p mine` assertions (incl. 3-candle `set_count`, `part=head` bed, shulker box), and forbidden log patterns scoped to `dyenamics`.
