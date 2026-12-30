# Testing: Mama's MerryMaking (`merrymaking`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR`
- **Horizon target:** `nightly-2026-12-25-0342a42` (`26.4.1`)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/merrymaking.hmod` (`804,290` bytes, `2,156` entries, SHA-256 `e4ef7abf90a9d325bc6b8dccb3e175ebbaf08db50bcf2a8114d3ff2356625c63`)

## Deep Audit Fixes (Wave 5 #33)

1. **Texture audit `mtex=75 -> 0` (`tex=95% ok=False -> 100% ok=True`):**
   - All 75 missing texture references were absent optional-mod `happyhallows:` refs across 40 mantel models (20 pine wood variants + 20 Halloween deco garlands).
   - Added 9 clean-room procedural 16×16 RGBA PNGs under `mod/assets/merrymaking/textures/block/compat/` (`stripped_pine_log`, `stripped_exposed_pine_log`, `stripped_weathered_pine_log`, `stripped_aged_pine_log`, `cobweb_string`, `cobweb_half`, `bat`, `pumpkin_head`, `skele_head`).
   - Added 20 clean-room pine mantel model overrides (`mod/assets/merrymaking/models/block/mantels/{pine,exposed_pine,weathered_pine,aged_pine}/`) inheriting `merrymaking:block/mantels/template/mantel_*` and mapping `wood` to the clean-room compat textures.
   - Added 20 clean-room Halloween mantel deco model overrides (`mod/assets/merrymaking/models/block/mantels/deco/{corner,horiz,vert}/`) using simple front-mounted string + charm geometry referencing the clean-room compat textures.
   - Added `mod/assets/minecraft/atlases/blocks.json` registering all 9 `merrymaking:block/compat/*` sprites.
   - Verified `active_happyhallows_tex_refs=0` and `arr_leaks=0`.
2. **PresentBlock bytecode parity fix (`mod/src/rules.rs`):**
   - Verified against `PresentBlock.playerDestroy` bytecode: slot 8 is `minecraft:diamond` (was `diamond_block`), slot 10 is `minecraft:emerald` (was `emerald_block`), and `inclusiveBoundedRandom(1, 5)` yields `1..=4` (fixed `roll_present_drop`).
3. **MC 26.4.1 data schema normalization (`tools/build_content.py`):**
   - Converted float `rolls: 1.0` -> int `1` across all 428 loot pools.
   - Converted float `set_count` values (`count: 2.0` -> `2`, uniform `min`/`max` `1.0`/`2.0` -> `1`/`2`) and stripped `"add": false`.
   - Emitted 395 recipe-unlock advancements converted to 26.4.1 `"recipes"` plural (rewrote moved smithing recipe IDs to `merrymaking:`; skipped 11 absent-mod/Patchouli/orphaned entries).
   - Fixed creative tab title from unresolved `itemGroup.merrymaking.merrymaking` to `"Mama's MerryMaking"` (matches jar's `creativeTabs.winter`).

## Verification Run (`check.sh` + `texture_audit.py` + Static Pre-screen)

Commands:
```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/merrymaking/check.sh
python3 /home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold/texture_audit.py merrymaking
```

Results (exit code `0`):
1. **Pure-Rust logic tests (`tests/logic`):** **13 passed, 0 failed** (covers all 20 `present_drop` slots, `kinara` lighting/extinguishing, RNG determinism, all 14 roof pairs, all 7 holiday armor mobs, all 30 loot modifiers, tree/mantel/fireplace/dreidel/edible/tray rules).
2. **Horizon SDK `FakeHost` tests (`mod`):** **8 passed, 0 failed** (added `commands_have_no_literal_shadowing`, `entity_join_level_gates_christmas_creeper`, `all_20_present_slots_match_bytecode_fix`, `registers_commands_on_fake_host`).
3. **Content build (`tools/build_content.py`):** `369` blocks, `87` standalone items, `456` item defs, `395` recipes (`11` skipped), `395` advancements (`11` skipped), `370` loot tables (`1` skipped), `2` jukebox songs, `19` tags, `4` worldgen files, `9` clean-room compat textures, `40` clean-room mantel model overrides.
4. **Pack & check (`cargo-horizon-mod build` + `check`):** portable `native-1`, `[[jar]]` SHA-512 verified (`07812b79df0a...`).
5. **Texture audit:** `tex=100% ok=True blk=369/369 itm=456/456 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` (creative tab resolved, `7` block + `2` item lang keys absent in upstream jar).
6. **Static pre-screen:** `loot=370 lt_bad=0`, `recipes=395 rec_bad=0`, `adv=395 adv_bad=0`, `arr_byte_identical=0`, `active_happyhallows_tex_refs=0`, `data_ns=['merrymaking', 'minecraft']`, `asset_ns=['merrymaking', 'minecraft']`, `features = ["testing"]` in `[dev-dependencies]` only, `toml_match=True`.

## Headless Live Test Spec

`tests/headless_spec.json` (`49` steps, open-air `y=100`):
- Commands: `say`, `merrymaking status`, `merrymaking spin`, `merrymaking config christmas_creeper_spawn false/true`, `merrymaking christmas` toggle on/off.
- Items (`give` + `assert_inventory`): `present`, `candy_cane`, `hot_cocoa`, `red_santa_hat_leather`.
- Open-air `y=100` block placements (`setblock` + `assert_block`): `christmas_tree_spruce`, `christmas_tree_snowy`, `present`, `menorah`, `kinara`, `aged_pine_mantel`, `oak_mantel[facing=north,section=2,type=garland_bat]`, `roof_spruce_stairs`, `holly_sapling`, `fruitcake`.
- Loot table checks (`loot give @p mine` + immediate `assert_inventory`): `roof_spruce_stairs`, `holly_sapling`, `aged_pine_mantel`.
- Forbidden log patterns: load failure, panic, `recipes: invalid ingredient`, `invalid data file.*merrymaking`, `using the missing texture for merrymaking:`, `happyhallows:`.
