# Testing: Starbunclemania (`starbunclemania`)

- **Declared blocks:** 9
- **Standalone items:** 23 (32 total item defs including 9 block-items)
- **Recipes:** 16 standalone crafting + 3 `starbunclemania:fluid_sourcelink`
- **Asset policy:** `ARR_USE_JAR` (`[[jar]]` `take = ["assets/starbunclemania"]`, 0 byte-identical leaks)

## Automated Checks Run

- `bash ports/starbunclemania/check.sh` — **PASS**
  - `tests/logic`: **14/14 passed** (0 warnings)
  - `mod` FakeHost SDK tests: **6/6 passed** (0 warnings)
  - `tools/build_content.py`: 9 blocks, 23 standalone items, 9 MC 26.4.1 loot tables (`condition: {type}`, int `rolls`, `random_sequence`), 16 crafting + 3 `fluid_sourcelink` recipes, 32 `items/*.json`, 10 blockstate overrides (incl. `fluid_jar`, `source_fluid_block`, `fluid_mix_wixie_cauldron`), 6 clean-room block models, 14 clean-room item models (incl. legacy `fluid_jar_old`, `star_balloon_old`, `source_fluid_bucket`), 40 `assets/minecraft/atlases/blocks.json` entries, 34 clean-room `lang/en_us.json` keys
  - `horizon-mod build`: portable native `.so` + `dist/starbunclemania.hmod` (`64,514` B, `133` entries, `NOTICE` bundled, SHA-256 `9fb42af4790e77553ee25db66e88c25cbf785919624dce8a417db4f9eb947397`)
  - Merged `jar` + `.hmod` VFS scan: `MERGED_VFS_BAD=[]` (0 foreign refs, 0 custom loaders, 0 `builtin/entity`)
  - `horizon-mod check <hmod>`: warns `jar starbunclemania 1.5.9 (271648189405): not found by SHA-512` (CurseForge-only jar, staged locally in `~/.local/share/horizon/jars/`)
- `python3 scaffold/texture_audit.py starbunclemania` — **PASS**
  - `tex=100% ok=True blk=9/9 itm=32/32 furn=0 fb=0 ldr=0(up:1) mtex=0 arr=0`
  - `missing_block_keys=0`, `missing_item_keys=0`

## Fixes Applied

1. **Furnace template & fallback risk eliminated (`furn=1 fb=1 -> furn=0 fb=0`):** switched `smelting_wixie_cauldron` template from `minecraft:furnace` to `minecraft:stone` and added property-free `""` blockstate overrides for all 7 blocks whose upstream blockstates used NeoForge/Ars/FD properties (`fluid_sourcelink`, `source_condenser`, `mixer_wixie_cauldron`, `smelting_wixie_cauldron`, `cooking_pot_wixie_cauldron`, `cutting_wixie_cauldron`, `crucible_wixie_cauldron`). `stonecutting_wixie_cauldron` keeps upstream `facing=north/south/east/west` matching `minecraft:stonecutter`.
2. **Custom loader & 5 missing textures eliminated (`ldr=1 mtex=5 -> ldr=0 mtex=0`):** added clean-room model overrides for `wyrm_degree` (replacing `neoforge:separate_transforms`), `fluid_jar` (removing `ars_nouveau:block/fluid_jar`), `alak_hat` (fixing `particle` to `starbunclemania:item/alakarkinos`), `glyph_pickup_fluid`/`glyph_place_fluid` (replacing `ars_nouveau:item/*`), `fluid_sourcelink`/`source_condenser` (replacing `ars_nouveau:block/empty`), `wixie_cutting_board` (replacing `farmersdelight:block/cutting_board`), `crucible_wixie_cauldron` (replacing `eidolon_repraised:item/crucible`), `star_wand` (replacing `ars_nouveau:item/wand`), `star_balloon`, and `star_sword` (replacing `builtin/entity`).
3. **Atlas, item defs, & lang:** added `assets/minecraft/atlases/blocks.json` (43 `minecraft:single` entries), removed 3 stale unused `items/*.json` (`fluid_jar_old`, `star_balloon_old`, `source_fluid_bucket`), and added a clean-room 34-key `lang/en_us.json` covering all 9 blocks + 23 standalone items + `item.starbunclemania.fluid_jar` + `itemGroup.starbunclemania`.
4. **MC 26.4.1 loot tables & runtime polish:** converted all 9 block loot tables to singular `condition: {"type": "minecraft:survives_explosion"}`, int `rolls: 1`, no `bonus_rolls`, plus `random_sequence`. Updated `tools/build_content.py` so it no longer wipes `mod/assets/`. Updated `starbunclemania tick` to report untracked coordinates instead of silently reporting `no change`.
5. **Expanded tests:** `tests/logic` 10 -> 14 tests; FakeHost SDK tests 4 -> 6 tests (including `CommandArgumentValue::Id`, error paths, `scroll_deny`, all 9 `MachinePart` NBT/tick checks); `tests/headless_spec.json` updated to place all 9 blocks at `y=100`, run `loot give @p mine`, give key items, test commands including `create:chocolate`, `scroll_deny`, `fill`/`inspect` on ticking `fluid_sourcelink`, and forbid `recipes: invalid ingredient`, `invalid data file`, and `using the missing texture for starbunclemania:`.

## Test Coverage

- `tests/logic/src/lib.rs` (14 tests): ID normalization, `Direction` look/index/opposite/invalid edges, `FluidScrollFilter` allow/deny/cap/remove/clear, `FluidTank` simulate/restrict/fraction/potion threshold, `DualFluidTank` mixer water+milk, `FluidSourceRates` incl. optional-mod fluids, `FluidSourcelinkState` exact ratios, `SourceCondenserState` cycle/disabled, `MachineWorld` end-to-end lava->source chain & Manhattan range cap, `StarbyJob`/`WixieStation`/round-robin math, all 9 blocks mapping.
- `mod/src/lib.rs` (6 tests): `FakeHost` registration, `status`/`rate`/`direction`/`scroll_allow`/`scroll_clear`, `fill`/`tick`/`toggle`/`inspect` lava->source pipeline, `CommandArgumentValue::Id` + error paths + `scroll_deny`, non-matching command `Flow::Continue`, `MachinePart` NBT & tick flag across all 9 blocks.

## Known Gaps (Honest Inventory)

1. `horizon-mod check <hmod>` cannot verify the unpinned `[[jar]]` remotely (not on Modrinth by SHA-512; staged locally in `~/.local/share/horizon/jars/`).
2. `ars_nouveau` / `sauce` parent runtime is not yet ported (Dominion Wand links, Starbuncle/Wixie entity AI, spellbook glyph casting, enchanting apparatus/dye recipes).
3. `curios` head cosmetic slots are unavailable in Horizon 0342a42.
4. Optional compat mods (`mekanism`, `farmersdelight`, `eidolon_repraised`, `create`, `pneumaticcraft`) are absent in standalone Horizon.
5. GeckoLib renderers and NeoForge Mixins cannot run directly in Horizon 0342a42.
