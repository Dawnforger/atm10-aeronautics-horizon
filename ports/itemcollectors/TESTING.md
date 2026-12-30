# Testing: Item Collectors (`itemcollectors`)

## Summary

- **Mode:** `native` (`native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/4b21053b491513f3991272cca1898e39889de06c`, game `26.4.1`)
- **Asset policy:** `ARR_USE_JAR` — **zero** upstream textures, models, sounds, atlases, or lang files copied into `mod/assets/`. Upstream 32×32 RGBA textures, 13-element hollow pedestal models, blockstates, and `assets/minecraft/atlases/blocks.json` are layered passively via `[[jar]]` (SHA-512 verified & staged). `mod/assets/itemcollectors/` contains only 5 clean-room files: `items/basic_collector.json`, `items/advanced_collector.json`, 1-line `models/block/block.json` redirect (`{"parent": "minecraft:block/block"}`), 1-line `models/item/advanced_collector.json` bug fix, and `lang/en_us.json`.
- **Nightly compatibility:** `portable` (reported by `cargo-horizon-mod build` and `check`)
- **Output artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/itemcollectors.hmod` (`44045` bytes, SHA-256 `2cf64091ccf22ec3ad76ca89f5150fce22ed726f3be77cd5abcc0bc5ac4aca6b`)
- **Declared blocks:** `2` (`itemcollectors:basic_collector`, `itemcollectors:advanced_collector`)
- **Estimated honest parity:** `88%`

## Deep Audit Fixes (vs. Upstream NeoForge `1.1.10`)

1. **Ghost filter NBT bug (`mod/src/game.rs`, `mod/src/lib.rs`):** `menu_button` and settings commands previously called `write_state`, which copied real container `items` into `filterId*`/`filterSig*` NBT keys so removed filter items lingered forever. Added `write_settings` so settings updates never shadow real container slots.
2. **Real container slot visibility in commands (`mod/src/lib.rs`, `mod/src/game.rs`):** `/itemcollectors info` now reads `be.item_slot(host, 0..9)` via `game::read_be_items`; `/itemcollectors clearfilter` clears both NBT and the real container slot in a transaction.
3. **Durability & canonical component matching (`mod/src/game.rs`):** Horizon's `ItemStack` stores `damage` separately from `components` (`ItemStack::same_components` checks both). Updated `item_components_sig` to encode `dmg=<n>` when non-zero, treat empty component patches as `""`, and sort compound keys deterministically.
4. **Item tooltips (`mod/src/lib.rs`):** Added `CollectorItemPart` implementing `ItemPart::tooltip` (separate struct from `CollectorPart`) matching `CollectorBlock.appendItemInformation`.
5. **Look-at area highlight (`mod/src/lib.rs`, `mod/src/game.rs`):** Added `Hooks::block_highlight` + one-frame `PreviewCache` highlight entry matching `ItemCollectorsClient.onBlockHighlight` (deduplicated when `show_area` is enabled).
6. **Exact 13-box rotated pedestal `VoxelShape` & `map_color` (`mod/src/rules.rs`, `tools/build_content.py`):** Added all 13 boxes from `CollectorBlock.SHAPE` rotated across all 6 `facing` values plus `map_color: 29` (`MapColor.COLOR_BLACK`) in `horizon/block/*.json`.
7. **Authentic `[[jar]]` layering & upstream item-model bug fix (`tools/build_content.py`):** Removed clean-room procedural PNGs/models/blockstates that shadowed `[[jar]]`; added clean-room `items/*.json` and fixed upstream `models/item/advanced_collector.json` parenting `block/basic_collector`. Completed clean-room `en_us.json` covering all `block.*`, `item.*`, `itemcollectors.block.*`, `*.info`, `gui.*`, and `advancement.*` keys.
8. **MC 26.4.1 data schemas (`tools/build_content.py`):**
   - Loot tables: added `random_sequence`, integer `"rolls": 1`, pool-level `"condition": {"type": "minecraft:survives_explosion"}` (no `"conditions"` array).
   - Advancements: migrated `minecraft:recipe_unlocked` `"recipe"` -> `"recipes"`, used upstream translation keys, and substituted `minecraft:ender_pearl`.
   - Recipes: substituted vanilla `minecraft:ender_pearl` / `minecraft:obsidian` for `#c:ender_pearls` / `#c:obsidians` for standalone craftability.

## Automated Verification

1. **Pure-Rust logic tests (`tests/logic`):** **16 passed, 0 failed** (adds `collector_boxes_all_facings_valid_and_attached_to_face` and `multiple_filter_slots_and_range_action_saturation`).
2. **Horizon SDK / `FakeHost` tests (`mod`):** **11 passed, 0 failed** (adds `write_settings_preserves_nbt_filter_slots_and_avoids_ghosts`, `item_components_sig_encodes_damage_and_empty_patch`, `collector_item_tooltip_matches_upstream_info_lines`, and `command_filter_and_clearfilter_update_be_nbt_and_info`).
3. **Content build (`python3 tools/build_content.py`):** **OK** — 5 clean-room asset overlays + 9 MC 26.4.1 data files.
4. **Pack & check (`cargo-horizon-mod build` + `check`):** **OK** — zero warnings, `portable`, `jar itemcollectors 1.1.10 (b461d38d4ed8): verified`, `features = ["testing"]` in `[dev-dependencies]` only.
5. **Texture audit (`python3 scaffold/texture_audit.py itemcollectors`):** **`tex=100% ok=True blk=2/2 itm=2/2 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`** (0 missing models, 0 missing textures, 0 ARR leaks).

## Headless Live Spec (`tests/headless_spec.json`)

Ready for `@verifier` (`wave_verify.py` + `visual_block_check.py`):
- Clears air and places chest at `(0, 100, 0)`, `basic_collector[facing=down]` at `(0, 101, 0)`, `advanced_collector[facing=down]` at `(2, 101, 0)`.
- Tests `info`, `range` clamping (`9 4 0` -> `(5, 4, 1)`), `showarea`, `whitelist` refusal on basic, `whitelist`/`durability`/`filter`/`clearfilter` on advanced, missing collector, `recipe give` for both recipes, and `loot give @s mine ... minecraft:iron_pickaxe` asserting `"Dropped 1 [Basic Item Collector]"` / `"Dropped 1 [Advanced Item Collector]"`.
- Forbids `failed to load mod`, `panicked at`, `unknown block`, `invalid data file`, and `Couldn't parse data file 'itemcollectors`.

## Known Gaps vs. Upstream NeoForge `1.1.10`

- **`PreventRemoteMovement` NBT check:** `ItemEntityRef` lacks generic persistent-data NBT access in Horizon `0342a42` (pure rule helper unit-tested).
- **Filter slot semantics:** Real single-item container slots (`max_stack = 1`) instead of virtual ghost `DummySlot`s.
- **Config reload:** `ItemCollectorsConfig` defaults are compiled in; no TOML file reload yet.
- **Tag substitution:** Recipes/advancement use vanilla `minecraft:ender_pearl` / `minecraft:obsidian` rather than `#c:ender_pearls` / `#c:obsidians`.
- **Tooltip span coloring:** Single-color ARGB line tint (`0xFF55_FFFF` / `0xFFAA_AAAA`) because `TextStyle` is not re-exported at the `mod_api` root.
