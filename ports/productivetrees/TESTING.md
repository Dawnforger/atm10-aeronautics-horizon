# Testing: Productive Trees (`productivetrees`)

- **Mode:** `native` (Horizon Nightly `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)
- **Asset policy:** `ARR_USE_JAR` — zero upstream PNGs, sounds, or lang files in repo or `.hmod`. Client-only `[[jar]]` layer takes `assets/productivetrees` from the player's local `productivetrees-1.21.1-1.1.1.jar` (SHA-512 `6cbc5ca7bcc5...`, staged in `~/.local/share/horizon/jars/`).
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/productivetrees.hmod` (`2,747,959` B, `8,484` entries, SHA-256 `4c6cb6fb8c844bfe1f4673bb4580a62c12863dff736096ac0696e8a86a3d893b`, `0` PNGs, `0` ARR leaks, `0` foreign namespaces).

## Deep Audit Fixes (2026-12-28)

1. **MC 26.4.1 loot tables (all `2,536` files) & `firecracker_fruit` live error fix:**
   - Remapped upstream invalid `minecraft:firework` in `trees.json` (`firecracker`) -> `minecraft:firework_rocket` (clears the only `productivetrees` error in the prior headless log).
   - Converted all `2,536` block loot tables from MC 1.21.1 (`conditions`, `functions`, `block`/`properties`) to native MC 26.4.1 schema (`condition: {type}`, `modifier: [{type}]`, `match_block` `blocks`/`state`, int `rolls`, `random_sequence`).
   - Added proper double-slab loot (`type=double` drops `2`) for all `163` slabs, lower-half door loot (`half=lower`) for all `163` doors, and leaves-only loot for `brown_amber_fruit` (`minecraft:air` fruit placeholder).
2. **Texture audit `ok=false` -> `ok=True` (`tex=100%`) & atlas:**
   - Moved clean-room `items/*.json` generation into `tools/build_content.py` (exact `2,559` declared block-items + standalone items; pruned `908` stale unused compat files like `advanced_*_beehive.json`; added missing `brown_amber_puddle.json` -> `block/brown_amber/puddle2`).
   - Added `16` clean-room JSON model overrides fixing every unqualified vanilla `parent` / `texture` ref flagged by `texture_audit.py` (`brown_amber/puddle{2,4,6,8,10,12,14}`, `entity_spawner`, `cube_column`, `cube_column_horizontal`, `fruit/base_fruit`, `stripper`, `pollen_sifter`, `item/{pollen,sawdust,upgrade_pollen_sieve}`).
   - Generated clean-room `assets/minecraft/atlases/blocks.json` registering all `2,374` referenced `productivetrees:block/*` (`2,105`) and `productivetrees:item/*` (`269`) textures (`0` missing PNGs).
   - Exact keyset blockstate check verified all `2,537` declared blocks match their vanilla 26.4.1 template properties (`variants` & `multipart`) 1-to-1.
3. **Roasting recipes (`+26`, total `688` recipes):**
   - Added all `13` smelting (`120t`, `0.1 xp`) and `13` smoking (`20t`, `0.1 xp`) recipes for the `13` declared `roasted_*` nut/coffee-bean items.
4. **Gameplay fixes (`mod/src/lib.rs`, `mod/src/game.rs`):**
   - Wired `LevelHost::raw_brightness(pos, 0)` + `rules::can_fruit_grow(age, light)` into `FruitBlockPart::random_tick`.
   - Fixed `use_item_on_block` log stripping: now actually swaps unstripped `productivetrees:*_log` / `*_wood` to `*_stripped_log` / `*_stripped_wood` preserving `axis`, drops bark only when stripped, and returns `Flow::Cancel` (prevents repeated-click bark duplication).
   - Fixed `PollenSifterPart::block_entity_tick` silent pollen discard when output already holds a different leaf tag (`pollen_sifter_output_compatible`).
   - Fixed `SawmillPart::block_entity_tick` `max_stack` lookup to query the recipe output item instead of input item.

## Automated Checks Run (2026-12-28)

1. **Pure-Rust logic tests (`tests/logic`):** `12 passed, 0 failed` (0 warnings)
   - Original 8 tests + `all_163_trees_have_valid_fruit_and_strip_metadata`, `all_pollination_and_sawmill_recipes_have_valid_ids` (verified upstream `western_hemlock` uses `chance: 3.0`), `sawmill_full_output_pauses_without_consuming_input`, `stripper_wood_variants_and_output_cap`.
2. **FakeHost SDK tests (`mod`):** `8 passed, 0 failed` (0 warnings)
   - Original 4 tests + `firecracker_fruit_uses_valid_firework_rocket_item`, `commands_handle_unknown_and_console_pollen_cases`, `pollen_sifter_output_compatibility_guard`, `strip_command_covers_wood_and_already_stripped`.
3. **Content build (`tools/build_content.py`):** PASSED
   - `catalog`: `163` trees, `148` pollination recipes, `173` sawmill recipes.
   - `data`: `2,537` blocks, `106` items, `688` recipes, `2,536` MC 26.4.1 loot tables, `33` vanilla tags.
   - `cleanroom_assets`: `2,559` `items/*.json`, `16` model fixes, `2,374` atlas sprites.
4. **Texture audit (`scaffold/texture_audit.py productivetrees`):**
   - `productivetrees  tex=100% ok=True  blk=2537/2537 itm=2559/2559 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`
5. **Pack & static self-check (`cargo-horizon-mod build` + archive check):**
   - Built `productivetrees.hmod` and `libproductivetrees.so` (`Nightly compatibility: portable`, 0 warnings).
   - `horizon-mod.toml` matches disk, `data_ns=['minecraft', 'productivetrees']`, `asset_ns=['minecraft', 'productivetrees']`, `arr_leaks=0`, `pngs=0`, `atlas sources=2374 missing_png=0`, `loot_tables=2536 lt_bad=0`, `recipes=688 rec_bad=0`, `Cargo.toml` `testing` in `[dev-dependencies]` only.
   - Note: `cargo-horizon-mod check <file.hmod>` fails its final online Modrinth SHA-512 check because `productivetrees-1.21.1-1.1.1.jar` is CurseForge-only (jar staged locally in `~/.local/share/horizon/jars/`).

## Headless Live Spec (`tests/headless_spec.json`)

- Ready for `@verifier` `wave_verify.py` + `visual_block_check.py`.
- Open-air `y=100` (`fill -2 99 -2 12 103 2 minecraft:air`), tests `ptree list/info/pollinate/sawmill/strip`, places `sawmill`, `stripper`, `pollen_sifter`, `alder_log[axis=y]`, `alder_planks`, `cinnamon_stripped_log[axis=x]`, `beech_leaves`, `beech_sapling`, `alder_slab[type=double]`, `allspice_fruit[age=7]`, `firecracker_fruit[age=7]`, `brown_amber_puddle[layers=2]`, asserts `loot give @s mine` drops (`sawmill`, `alder_log`, double `alder_slab`, `allspice_fruit[age=7]`, `firecracker_fruit[age=7]`), and forbids `mod productivetrees: invalid data file`.

## Known Gaps

See `STATUS.json["gaps"]` for the complete list.
