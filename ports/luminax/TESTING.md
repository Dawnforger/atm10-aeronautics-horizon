# Testing — Luminax (`luminax`)

- **Mode:** `native` | **Asset policy:** `PERMISSIVE_EXTRACT` (LGPLv3, upstream author: Satherov)
- **Target Horizon build:** `nightly-2026-12-25-0342a42` (MC `26.4.1`, API `0.2`, compatibility: `portable`)
- **Packaged artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/luminax.hmod` (635,237 bytes, SHA-256 `e80ad6d8a96218b2064f055412e10fe3b1c10cd5dc13c92674727363c3810890`)

## Fixes Applied in Deep Audit

1. **Texture audit `99% (ok=false)` -> `100% (ok=true)`:** Upstream `luminax-1.3.1` datagen emitted 7 unqualified vanilla model parents (`block/cube`, `block/block`, `block/thin_block`) in `assets/luminax/models/block/no_shade_*.json`. Added `qualify_vanilla_model_parents()` in `tools/build_content.py` to prefix unqualified parents with `minecraft:` while leaving `shade: false`, `ambientocclusion: false`, and `neoforge_data: { block_light: 15, sky_light: 15 }` untouched.
2. **Fixed live `/luminax block <id>` parse failure masked by chat history:** Previously `COMMANDS` registered `"luminax block <id:word>"`, which Brigadier rejected whenever a player passed a namespaced ID (`Expected whitespace to end one argument, but found trailing data`). Earlier `assert_message` checks for `light=15`/`light=0` had falsely passed against `/luminax info`'s `bright_light=15, dim_light=0` chat line! Changed to `"luminax block <id:text>"` and tightened `tests/headless_spec.json` needles so they uniquely match `/luminax block` output.
3. **Matched upstream creative tab ID (`luminax:creative_tab`):** `LuminaxRegistry.java` registers `"creative_tab"`, not `"luminax"`. Renamed `data/luminax/horizon/creative_tab/luminax.json` -> `creative_tab.json` in `tools/build_content.py`.
4. **Fixed 100% silent 0-drop loot tables (192 files) & recipe unlock advancements (224 files) for Horizon 26.4.1 schema:** Live `loot give @p mine` (#74) caught ALL 192 loot tables dropping 0 items (even with `minecraft:iron_pickaxe` and on buttons!). Compared against Horizon `0342a42` `26.4.1/data/minecraft/loot_table/blocks/{stone_stairs,stone_button,amethyst_block}.json` and `advancement/recipes/building_blocks/stone_slab.json`:
   - Added `normalize_loot_tables_26_4_1()`: converts MC 1.21.1 `"conditions": [{"condition": "minecraft:survives_explosion"}]` + `"rolls": 1.0` + `"bonus_rolls": 0.0` to Horizon 26.4.1 `"condition": {"type": "minecraft:survives_explosion"}` + integer `"rolls": 1`.
   - Added `normalize_advancements_26_4_1()`: converts `minecraft:recipe_unlocked` condition key `"recipe"` -> `"recipes"` across all 224 advancements.

## Parity Breakdown (vs `luminax-1.3.1_neoforge_1.21.1.jar`)

| Upstream feature | Port status |
| --- | --- |
| 16 color families in exact `LuminaxRegistry` order | Done (`white`..`pink`) |
| 192 blocks & block items (6 bright + 6 dim shapes per color) | Done (`data/luminax/horizon/block/*.json`, exact vanilla templates) |
| Bright light level 15 / dim light level 0 | Done (`properties.light = 15` on bright, omitted/`0` on dim) |
| Unshaded fullbright `no_shade_*` models (`neoforge_data`) | Done (15 models, `minecraft:`-qualified parents, `shade: false`, `block_light`/`sky_light: 15`) |
| MC 26.4.1 item model definitions | Done (192 `assets/luminax/items/*.json`) |
| Creative tab (`luminax:creative_tab`, icon `white_luminax_block`) | Done (192 items in exact `BlockSet` order) |
| Loot tables (192, upstream `dropSelf` / `survives_explosion`) | Done (`data/luminax/loot_table/blocks/*.json`) |
| Recipes (192 + 32 tint recipes relocated from `minecraft:` to `luminax:`) | Done (bare-string 26.4.1 ingredients, 0 `neoforge:conditions`) |
| Recipe unlock advancements (192 + 32 tint rewritten to `luminax:tint_*`) | Done |
| Mod tags (24), merged vanilla tags (9 incl. `mineable/pickaxe` excl. buttons), `#c:` dye/dust tags (17) | Done |
| `en_us.json` localization (193 keys) | Done |
| Native inspection commands (`/luminax info`, `list [color]`, `block <id:text>`) | Done (port-added helper commands) |

## Automated Results

1. **Pure-Rust logic tests** (`tests/logic`): **11 passed, 0 failed**
   - Original 8 rule tests (identifier validation, 192-block ordering, light levels/templates/button ticks, pickaxe mineability & tags, `parse_block_id` roundtrip, tint recipes, color listing & command parsing, format helpers)
   - `generated_block_decls_items_and_creative_tab_match_catalog`: validates all 192 block decls, 192 item defs, 192 blockstates, 192 loot tables, and exact 192-item order in `creative_tab.json` (and ensures stale `luminax.json` is absent)
   - `no_shade_models_use_qualified_parents_and_keep_fullbright`: validates 0 unqualified parents across block models and all 15 `no_shade_*.json` models keep `shade: false` + `neoforge_data` fullbright light
   - `recipes_tags_advancements_and_lang_are_normalized`: validates 224 bare-string recipes, 224 rewritten advancements, no `minecraft:recipe`/`minecraft:advancement` pollution, buttons excluded from `mineable/pickaxe`, and all 193 `en_us.json` keys
2. **Horizon SDK `FakeHost` tests** (`mod`): **6 passed, 0 failed**
   - Clean registration via `testing::with_mods` + `PhaseOwner::scope(ModPhase::World)`
   - `register_commands` registers 4 usages and verifies `<id:text>` (not `<id:word>`)
   - `run_mod_command` dispatches `list`, `list cyan`, `list ultraviolet` with `Flow::Cancel` and returns `Flow::Continue` for foreign commands, unknown subcommands, and missing `block` args
   - `command_block_handles_all_six_kinds_and_invalid_ids` verifies all 6 shapes (`block`, `slab`, `stairs`, `wall`, `pressure_plate`, `button`) plus invalid ID handling
3. **Content build** (`tools/build_content.py`):
   - `assets=896`, `qualified_parents=7`, `items=192`, `loot_26_4_1=192`, `adv_26_4_1=224`, `data={'copied': 408, 'skipped_cond': 0, 'skipped_recipe_type': 0, 'invalid_json': 0}`
   - `recipes={'luminax_recipes': 192, 'tint_recipes': 32, 'tint_advancements': 32, 'minecraft_tags': 9}`, `common_tags=17`, `upstream_licenses=[]`
4. **Texture audit** (`python3 scaffold/texture_audit.py luminax`):
   - `tex=100% ok=True blk=192/192 itm=192/192 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`
   - `lang`: 1 creative tab, 0 raw titles, 0 missing block/item keys; `arr_leaks`: 0
5. **`.hmod` pack & check**:
   - `bash ports/luminax/check.sh` exited `0` (`dist/luminax.hmod` 635,237 bytes, SHA-256 `e80ad6d8a96218b2064f055412e10fe3b1c10cd5dc13c92674727363c3810890`, `Nightly compatibility: portable`)
   - `license = "LGPL-3.0-only"` added to `mod/horizon-mod.toml` matching `NOTICE` and upstream
   - `features = ["testing"]` strictly in `[dev-dependencies]` only

## Headless Live Verification (`tests/headless_spec.json`)

- **Pending `@verifier` re-run** (`wave_verify.py` + `visual_block_check.py`):
  - `/luminax info` -> `loaded=192/192`
  - `/luminax list` -> `Luminax colors (16):`
  - `/luminax list cyan` -> `Luminax cyan (12):`
  - `/luminax list ultraviolet` -> `Unknown Luminax color 'ultraviolet'`
  - `/luminax block luminax:white_luminax_block` -> exact unique match `template=minecraft:stone light=15`
  - `/luminax block luminax:dim_cyan_luminax_slab` -> exact unique match `template=minecraft:stone_slab light=0`
  - `/luminax block dim_blue_luminax_button` -> exact unique match `pickaxe=no`
  - `/luminax block minecraft:stone` -> `Not a Luminax block id: 'minecraft:stone'`
  - `give @p luminax:magenta_luminax_block 4` -> inventory >= 4
  - Open-air `y=100` `setblock` + `assert_block` across all 6 shapes (bright & dim, incl. explicit air clearance at `(11,100,10)` and `(31,100,30)`)
  - `horizon-ctl light`: adjacent to bright block `(11,100,10)` asserts `"block":"e"` (14); adjacent to isolated dim block `(31,100,30)` asserts `"block":"0"` (0)
- **First re-run (#64):** `visual_block_check.py` **PASS** (12/12 black & blue shapes crisp, 0 missing/fallback textures). `wave_verify.py` passed steps 0–36 incl. all `/luminax` commands, all 6 `y=100` block shapes, and live light checks (`"block":"e"` bright, `"block":"0"` dim).
- **Updated loot checks (pending re-run after 26.4.1 schema fix):**
  - `loot give @p mine 10 100 10 minecraft:iron_pickaxe` -> asserts `luminax:white_luminax_block >= 1`
  - `loot give @p mine 30 100 30 minecraft:iron_pickaxe` -> asserts `luminax:dim_cyan_luminax_block >= 1`
  - `loot give @p mine 12 100 10 minecraft:iron_pickaxe` -> asserts `luminax:orange_luminax_slab >= 1`
  - `loot give @p mine 20 100 10` (button) -> asserts `luminax:yellow_luminax_button >= 1`

## Known Gaps

- Horizon 0342a42 SDK `FakeHost` leaves `Host::block_state_id` unimplemented; unit tests inject a predicate closure while live runtime uses `host.block_state_id`.
- Source jar contains no `LICENSE` or `NOTICE` file; LGPLv3 attribution to Satherov is recorded in `NOTICE` and `horizon-mod.toml`.
- Upstream Luminax 1.3.1 `LuminaxLootTableProvider` calls `dropSelf` for all 192 blocks (slabs drop 1 even when double); preserved verbatim for upstream parity.
