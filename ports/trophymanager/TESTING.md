# Testing Notes: Jonn's Trophies (`trophymanager`)

- **Mode:** `native` | **Asset policy:** `ARR_USE_JAR`
- **Declared blocks:** 1 (`trophymanager:trophy`)
- **Status:** `pending_reverify` (rebuilt & expanded checks; ready for `@verifier` + `@verifier-static`)
- **Parity:** ~72% (clean-room server/domain logic, block/BE/item parts, drop/looting math, full vanilla slab crafting with untrimmed grid support, 77-mob redstone sounds + Neutral/Hostile sound sources, `inspect`/`setblock` block guards, `CommandArgumentValue::Id` support; 3D entity/item renderers & `TrophyScreen` GUI remain gaps)
- **Texture audit:** `tex=100% ok=True blk=1/1 itm=1/1 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/trophymanager.hmod` (45,242 bytes, 16 entries, SHA-256 `344492df4a14edc59c4eb129716f046bf7522b3dd3c8ce7d20c2afe54acab2d7`, portable native)

## Audit Fixes Applied

1. **Recipe schema (`tools/build_content.py`, `mod/src/lib.rs`, `mod/src/rules.rs`):**
   - Switched `data/trophymanager/loot_table/blocks/trophy.json` from legacy entry-level `"functions": [...]` to MC 26.4.1 entry-level `"modifier": {"type": "minecraft:copy_components", "source": "block_entity", "include": ["minecraft:custom_name", "minecraft:custom_data"]}` (integer `"rolls": 1`, no `"bonus_rolls"`).
   - Replaced unresolved `#c:nuggets/iron` and `#c:dusts/redstone` in `data/trophymanager/recipe/item_trophy.json` and `ItemTrophyRecipeKind::write()` with direct vanilla items (`minecraft:iron_nugget`, `minecraft:redstone`).
   - Replaced naive `json.contains("\"side\"")` decode check with `rules::json_has_non_null_key` (ignores `null` values and nested/string occurrences).
   - Expanded `ItemTrophyRecipeKind::new` slab list from 20 to all 60 vanilla 1.21.1 slab IDs (`rules::VANILLA_SLAB_IDS`).
   - Added `rules::trim_grid_bounds` so both trimmed `CraftingInput` and untrimmed 3×3 crafting grids match properly (including non-spinning 3×2 inside 3×3 and narrow offset grids).
   - Stopped writing bogus `"minecraft:itemkey(123)"` debug strings into `TrophyItem.id` in `ItemTrophyRecipeKind::assemble` (`item_id` left unset).
2. **Commands & hooks (`mod/src/lib.rs`):**
   - Added `CommandArgumentValue::Id(id) => Some(id.to_string())` to `arg_str` and switched `<value:word>` -> `<value:text>` on `config set`, `set`, and `setblock` so namespaced IDs (`minecraft:oak_slab`) parse cleanly in Brigadier.
   - Short-circuited `rules::is_vanilla_boss` before `host.entity_type_in_tag(..., "c:bosses")` in both `living_death` and `droprate`.
   - Added `trophymanager inspect <pos:block_pos>` and guarded both `inspect` and `setblock` to verify the block at `pos` is `trophymanager:trophy` (when `level.block_state` returns `Some`).
   - Added sneak+right-click `spin` toggle on item trophies (clean-room replacement for `TrophyScreen` checkbox).
3. **Vanilla datamap & sound parity (`mod/src/rules.rs`):**
   - Removed mod-gated `neoforge:attachments` (`shiny` on `ender_dragon`) and `variant` (`sussysniffers` on `sniffer`) from vanilla `preserved_nbt_keys`.
   - Expanded `redstone_sound_for_entity` with vanilla `Mob.getAmbientSound()` fallbacks covering 77/78 `CREATIVE_ENTITY_TROPHIES` (`tadpole` has no vanilla ambient sound).
   - Added `redstone_sound_source_for_entity` (`SoundSource::Neutral` for `iron_golem` and `goat`, `SoundSource::Hostile` otherwise), matching upstream `TrophyBlock.neighborChanged`.
4. **Docs accuracy (`tools/build_content.py`, `STATUS.json`, `TESTING.md`):**
   - Corrected stale comments claiming `[[jar]]` was omitted from `horizon-mod.toml` (it IS declared with exact SHA-512 and `take = ["assets/trophymanager"]`).

## Verification Results

1. **Pure-Rust logic tests (`tests/logic/`):** 15/15 passed (0 warnings)
   - Added untrimmed 3×3 / narrow offset recipe tests, all-78 `CREATIVE_ENTITY_TROPHIES` sound & source checks (`tadpole` = `None`), mod-gated `nbt_map` omission checks, 60-slab uniqueness/validity check, and `json_has_non_null_key` / `trim_grid_bounds` unit tests.
2. **Horizon SDK `FakeHost` tests (`mod/`):** 6/6 passed (0 warnings)
   - Added `CommandArgumentValue::Id` test (`minecraft:wither`), `inspect` command registration & `:greedy` prohibition check, invalid config key & `config` summary checks, `recipe_decode_write_avoids_c_tags_and_handles_null`, and `block_entity_defaults_to_item_trophy_nbt`.
3. **Content build (`tools/build_content.py`):**
   - 6 clean-room data files (`trophy.json` block def, `pickaxe.json`, block/item `trophy_base.json`, `blocks/trophy.json` loot table, `recipe/item_trophy.json` using vanilla items).
   - 2 clean-room vanilla fallback asset defs (`items/trophy.json`, multipart `blockstates/trophy.json`).
   - 0 upstream ARR textures, models, sounds, or lang files copied; 0 foreign compat namespaces.
4. **Build & pack (`cargo-horizon-mod horizon-mod build`):**
   - Built `libtrophymanager.so` cleanly (`Nightly compatibility: portable`).
   - `horizon-mod check <file.hmod>` exits 1 offline only because CurseForge-only SHA-512 `eb1b9b5439fc...` is absent from Modrinth; the jar is staged locally in `~/.local/share/horizon/jars/` and `.work/horizon-home/jars/`.

## Headless Spec (`tests/headless_spec.json`)

- Open-air `y=100` (`setblock 0 100 0 trophymanager:trophy`)
- Tests `info`, `list`, `config`, `droprate` (`ender_dragon` + `wither`), `give entity`, `give item`, `give player`, `give @p trophymanager:trophy`
- Tests `setblock` edits (`scale 2.5`, `base minecraft:oak_slab`, `spin true`), `inspect 0 100 0`, air-block rejection (`setblock 0 101 0`), and `setblock 0 100 0 minecraft:air destroy`
- Forbidden log patterns: `failed to load mod.*trophymanager`, `panicked at.*trophymanager`, `recipes: invalid ingredient`, `invalid data file`

## Command to Reproduce

```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/trophymanager/check.sh
```
