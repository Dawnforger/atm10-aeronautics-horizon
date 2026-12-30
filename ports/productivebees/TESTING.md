# Testing Report: Productive Bees (`productivebees`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR` (zero upstream textures, models, sounds, or lang files copied; `[[jar]]` layers `assets/productivebees` from SHA-512 `5fe34453...` staged locally)
- **Target:** Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC `26.4.1`, Mixins `4b21053b491513f3991272cca1898e39889de06c`)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/productivebees.hmod` (248,768 bytes, SHA-256 `2b6e581e735a45513472918dcae19c29834b8c9115296dbbd6f4fc8dcd094c37`, portable)
- **Declared content:** **108 blocks** (22 vanilla-wood hives/expansion boxes, 22 canvas hives/expansion boxes, 16 dyed petrified honey, 48 core hives/machines/decorative/solitary nests) + **73 items**

## Bugs Found & Fixed in Audit

1. **Blockstate-variant mismatch → silent template fallback:** Nearly all declared blocks had upstream blockstate property sets that did not match their MC 26.4.1 vanilla templates (`advanced_*_beehive`, `expansion_box_*`, `centrifuge`/`powered_centrifuge`/`heated_centrifuge`, `bottler`, `honey_generator`, `feeder`, `amber`, `*_wood_nest`, 13 facing nests, `sugar_cane_nest`, `bumble_bee_nest`, `dragon_egg_hive`, `bamboo_hive`). Fixed by changing `dragon_egg_hive` template to `minecraft:stone`, `bamboo_hive` template to `minecraft:bamboo_block`, and generating **74 clean-room blockstate overrides** under `mod/assets/productivebees/blockstates/`.
2. **Non-existent blocks removed:** Removed `feeder_double` (only a GUI texture name upstream) and `purple_hopper` (absent from upstream jar). Added **38 real upstream-backed blocks** (11 canvas hives, 11 canvas expansion boxes, 16 dyed petrified honey).
3. **Recipe & species parity bugs:** Fixed `recipes.rs` `honeycomb_diamond` (`minecraft:diamond_block` → `minecraft:diamond`), `honeycomb_emerald` (`minecraft:emerald_block` → `minecraft:emerald`), and `honeycomb_glowing` (`1..=2 @ 40%` → `1..=1 @ 100%`). Fixed `bees.rs` hex colors for `redstone`, `lapis`, `crystalline`, `glowing`, `blazing`, and `water` (`create_comb = false`).
4. **Empty `mod/data/`:** Populated clean-room MC 26.4.1 **108 block loot tables** (replacing upstream `productivelib:optional_loot_item` and 1.21.1 `conditions`/`bonus_rolls`), **109 crafting recipes** (flat string keys, verified against vanilla 26.4.1 + declared IDs), and **8 `productivebees` block/item tags**.
5. **Missing item defs:** Generated clean-room `items/*.json` for all 108 block-items and 73 standalone items, including two-layer constant-tinted `honeycomb_*` (using `productivebees:item/configurable_honeycomb` + exact `BeeSpec` RGB tints) and distinct vanilla-model `upgrade_*` items (since `productivelib` textures live in the nested jar).
6. **WorldState & test bugs:** Fixed `on_place` expansion-box-first detection using `expansion_boxes: BTreeSet<WorldPos>`, added interactive right-click handling for `breeding_chamber`, `incubator`, `honey_generator`, `bottler`, `feeder`, `catcher`, `gene_indexer`, and `cryo_stasis`, registered BE types for the additional utility machines, set `light = 15` on `glowstone_nest` and `occludes = false` on `amber`/`jar_oak`/`feeder`, and fixed the broken sound-group assertion in `mod/src/lib.rs`.

## Automated Checks (`bash ports/productivebees/check.sh`)

1. **Pure-Rust Logic Tests (`tests/logic/`)**: **13 passed, 0 failed** (0 warnings)
2. **Horizon SDK / FakeHost Tests (`mod/`)**: **8 passed, 0 failed** (0 warnings)
3. **Content Build & VFS Audit (`tools/build_content.py`)**: `[ARR_USE_JAR OK] blocks=108 items=73 blockstate_overrides=74 item_defs_written=181 loot_tables=108 recipes=109 tags=8 arr_leaks=0`
4. **Independent `.hmod` + Jar VFS Audit**: `bs_errs=0 lt_errs=0 it_errs=0 png=0 arr_leaks=0`
5. **Static `texture_audit.py productivebees`**: `tex=100% ok=True blk=0/0 itm=0/0 arr=0` (note: native Rust declarations are invisible to `texture_audit.py`'s `data/*/horizon/block/*.json` scanner; verified all 108 blocks + 73 items via `tools/build_content.py` and the `.hmod` VFS audit above)
6. **Package Build & Check**: `productivebees.hmod` built cleanly (portable); `cargo-horizon-mod check` reports only the expected Modrinth unindexed SHA-512 lookup for `productivebees-1.21.1-13.14.0.jar` (`5fe344537e3c`), which is staged locally in `~/.local/share/horizon/jars/`.

## Headless Live Verification

- Updated [`tests/headless_spec.json`](tests/headless_spec.json) to place blocks at open-air `y=100` (with `fill ... minecraft:air` clearance), verify `loot give @p mine` drops for `advanced_oak_beehive`, `advanced_oak_canvas_beehive`, `centrifuge`, `black_petrified_honey`, `oak_wood_nest`, and `dragon_egg_hive`, give core/tinted/upgrade items, and run all `/productivebees` commands.
- Wave-level `horizon-launcher native-build`, headless run, and visual verification are **pending** (`@verifier`).
