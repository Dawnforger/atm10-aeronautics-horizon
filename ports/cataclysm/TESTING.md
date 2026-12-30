# Testing — L_Ender's Cataclysm 1.21.1 (`cataclysm`)

Asset policy: `ARR_USE_JAR` — zero upstream `.png`/`.ogg`/asset bytes are bundled in `mod/assets/` or `dist/cataclysm.hmod` (`arr=0`, verified by SHA-256 against the entire upstream jar). Client assets are layered from the player's local `L_Ender's Cataclysm 1.21.1-3.33.jar` via `[[jar]]` (SHA-512 verified), with clean-room JSON overrides, `assets/minecraft/atlases/blocks.json`, and 26 clean-room procedural 16×16 RGBA icons for items whose upstream models were `minecraft:builtin/entity` or lacked a texture.

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS — 9/9 passed, 0 warnings |
| 2 | Horizon 0342a42 SDK `FakeHost` tests (`mod/`) | Integration | PASS — 4/4 passed, 0 warnings |
| 3 | Content & clean-room asset generator (`tools/build_content.py`) | Content | PASS — 138 blocks, 117 standalone items, 251 `items/*.json`, 12 `mob_effect`, 12 `entity_type`, 251 creative tab items, 201 MC 26.4.1 recipes, 120 MC 26.4.1 block loot tables, 15 `damage_type`, 6 block model overrides, 26 procedural icons, 318 atlas sources |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS — `cataclysm.hmod` (318,644 B, 933 entries, SHA-256 `ccda4f62c53124b772dccba34dbcf7cbb5a2dc6c904b687c6995b7747feb6fef`), `jar cataclysm 3.33 (289f6e8364a6): verified`, portable |
| 5 | `scaffold/texture_audit.py cataclysm` | Audit | PASS — `tex=100% ok=True blk=138/138 itm=251/251 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` |
| 6 | Deep static `.hmod` check | Audit | PASS — `arr_hits=0`, `missing_atlas_sprites=0`, `bad_recipes=0`, `bad_loot=0`, `furnace=0`, `builtin_or_missing_items=0`, `blockstate_property_mismatches=0` |
| 7 | Headless `horizon-client --headless --control` | Live | PENDING — awaiting `@verifier` run (idempotent spec ready in `tests/headless_spec.json`) |

## Key Fixes Applied (Deep Parity & Creative-Tab Audit)
1. **Creative-tab checkerboard & raw title fixed permanently in `tools/build_content.py`:**
   - **Missing `assets/minecraft/atlases/blocks.json`:** Upstream jar's `blocks.json` only contained armor-trim `paletted_permutations` (no `block/` or `item/` sprites). Added clean-room `mod/assets/minecraft/atlases/blocks.json` preserving vanilla 26.4.1's 4 base sources + all 313 `cataclysm:block/*` & `cataclysm:item/*` sprites + the 4 armor trim palettes (`318` total sources, `0` missing).
   - **Raw tab title:** `build_content.py` previously emitted `"itemGroup.cataclysm.cataclysm"` (absent from jar `en_us.json`, which uses `itemGroup.cataclysm.item` / `.block`). Fixed to `"L_Ender's Cataclysm"` and populated all `251` declared items (92 featured first, then the remaining 159).
   - **37 `minecraft:builtin/entity` items + `ravenous_fang` (`mtex=1 -> 0`):** All 12 block items (`altar_of_*`, `mechanical_fusion_anvil`, `emp`, `boss_respawner`, `abyssal_egg`, `goddess_statue`, `door_of_seal`, 3 heads/skulls) now point straight at their block models (with clean-room `cube_all` overrides for the 4 geometry-less models). All 25 weapon/shield/ranged items (including tab icon `the_incinerator`) + missing-texture `ravenous_fang` now use clean-room procedural 16×16 RGBA icons (`icon_*.png`, SHA-256 verified distinct from every file in the upstream jar).
   - **All 251 `assets/cataclysm/items/*.json` generated (`itm=248/251 -> 251/251`):** Added missing defs for `melting_netherrack`, `sandstone_spear_trap`, and `spear_block`, plus clean-room block model overrides for `sandstone_spear_trap` and `spear_block`.
2. **Block template, property-match & `occludes: false` fixes across all 138 blocks (`furn=1 -> 0`, `mismatches=36 -> 0`):**
   - `sandstone_poison_dart_trap`: replaced `minecraft:furnace` with `minecraft:stone` + `state_properties` (`facing`, `lit`).
   - `melting_netherrack`: added `state_properties.age` (`0..3`).
   - `chiseled_azure_seastone_pillar`: replaced mismatched `minecraft:quartz_pillar` (`axis`) with `minecraft:stone` + `state_properties` (`facing` 6-dir, `top`).
   - All 33 `azure_seastone_mural_*` & `curved_azure_seastone_*` half-blocks: added `state_properties` (`face`, `facing`) and `occludes: false`.
   - Enforced `occludes: false` on all non-full-cube/cutout/model-override blocks (slabs, stairs, walls, fences, trapdoors, murals, altars, statues, anvil, EMP, respawner, egg, tombstone, door_of_seal*, heads/skulls, icicle, void_crystal, spear traps).
3. **MC 26.4.1 data schema conversion (`recipes=201`, `block_loot=120`, `damage_type=15`):**
   - Converted 201 vanilla-type recipes (flattened `{"item": ...}`, stripped `"category": "misc"`, explicit integer `result.count`; 0 foreign refs).
   - Converted 120 block loot tables (singular `condition`, int `rolls`, no `bonus_rolls`, `modifier` instead of `functions`, `match_block` instead of `block_state_property`).
   - Bundled 15 `damage_type` JSONs.
4. **Rust trap parity (`mod/src/rules.rs`, `mod/src/lib.rs`, `tests/logic/src/lib.rs`):**
   - Added `sandstone_spear_trap` and `spear_block` to `TRAP_SPECS` (6 → 8 dungeon traps).
   - Added per-trap authentic `damage_type` (`minecraft:explosion`, `minecraft:on_fire`, `minecraft:falling_block`, `minecraft:cactus`, `minecraft:magic`) instead of hardcoding `minecraft:magic`.
5. **Idempotent `tests/headless_spec.json`:**
   - Rebuilt for open-air `y=100` over `fill 0 99 0 11 99 2 minecraft:stone`, 6 `/cataclysm` commands, 4 `give` + `assert_inventory` (incl. `the_incinerator`, `ravenous_fang`, `void_forge`, `abyss_eye`), 12 placed blocks (incl. `sandstone_poison_dart_trap`, `sandstone_spear_trap`, `spear_block`, `melting_netherrack`, `chiseled_azure_seastone_pillar`, `azure_seastone_mural_cindaria`, double slab, `pointed_icicle`), 3 `loot give @p mine` + `assert_inventory`, and strict missing-texture/schema/load/panic forbidden log patterns.
