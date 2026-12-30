# Testing Report: Dyenamics and Friends (`dyenamicsandfriends`)

- **Mode:** `native` (`portable` against Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC 26.4.1)
- **Declared content:** **936 blocks**, **18 standalone items** (954 total items)
- **Asset policy:** `ARR_USE_JAR` (zero byte-identical upstream files in `mod/assets/` or `.hmod`; `[[jar]]` SHA-512 `0b215893...` verified against staged jar)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/dyenamicsandfriends.hmod` (1,985,592 bytes, 5,194 entries, SHA-256 `a78c5cd6e960874a1c8bb70aa82ae642ca97c804dba95781500b5f3479d1026a`)

## Key Fixes Applied (vs Baseline 72% Audit)

1. **Connected Glass registry IDs (`rules.rs`, `tools/build_content.py`):**
   - Fixed backwards IDs from `connectedglass_<color>_<variant>` to exact upstream `ConnectedGlassCompat` format: `connectedglass_<glass_type>_<color>[_pane]` (matching `lang/en_us.json`, `compat_packs/connectedglass/`, and `fusion` modifiers).
2. **Create & Cooking for Blockheads rules (`rules.rs`, `lib.rs`):**
   - Verified via `javap`: `CreateCompat.playerRightClick` consumes 1 dye when recoloring parent `create:*_sail` (`consume = true`), whereas `DyenamicsSailBlock.useItemOn` does NOT consume dye on `dyenamicsandfriends:create_*_sail` (`consume = false`).
   - Updated `create_<color>_sail` sound block ID to `minecraft:scaffolding` (`SoundType.SCAFFOLDING`).
   - Excluded `kitchen_floor` from `kitchen_dye_target` (`CookingForBlockheadsCompat.recolorBlock` only covers `BaseKitchenBlock` appliances).
   - Fixed pre-existing inverted `forbidden_sound_groups` test in `mod/src/lib.rs` (SDK `BlockProperties::sounds` requires vanilla block IDs, never sound-group names).
   - Confirmed via `javap` that `CreateCompat` does NOT register `valve_handle` (leftover jar assets) and registers `sail` without an item; total active blocks remain **936** + **18** items.
3. **Clean-room assets & template property parity (`tools/build_content.py`):**
   - Pruned all 864 stale `items/*.json` (mostly excluded mods like `another_furniture`, `furnish`, `quark`, `supplementaries`) and regenerated **exactly 954** MC 26.4.1 `items/*.json` (936 blocks + 18 items).
   - Added clean-room procedural 16×16 RGBA PNG textures (**540 PNGs**, 0 ARR leaks) + clean-room blockstates (**846**) & models (**1,440**) covering:
     - All 4 `compat_packs/`-only modules (`botanypots`, `connectedglass`, `cookingforblockheads`, `luminax`) plus `productivemetalworks` (`foundry_capacitor` & textures live in `compat_packs/`).
     - Top-level modules whose jar models inherit missing foreign parents/textures or mismatch Horizon template properties (`comforts`, `create`, `handcrafted`).
   - Top-level self-contained assets (`elevatorid`, `productivebees`, `regions_unexplored`, `handcrafted` sheets, `comforts`/`handcrafted` item icons, `create`/`handcrafted` block textures, and `lang/en_us.json` covering all 954 items) layer directly from `[[jar]]`.
   - Added clean-room `assets/minecraft/atlases/blocks.json` listing `entity/comforts/{hammock,sleeping_bag}` and all 5 top-level nested block texture directories (`block/{create,elevatorid,handcrafted,productivebees,regions_unexplored}`).
4. **MC 26.4.1 data parity (`tools/build_content.py`):**
   - **451** active self-contained MC 26.4.1 recipes (up from 1): `green_dye.json` + `botanypots` (108) + `connectedglass` (126) + `luminax` (180) + `regions_unexplored` (36). Flat string format, zero `#c:` tags, zero foreign ingredients/outputs.
   - **936** MC 26.4.1 block loot tables (up from 0): pool-level singular `condition: {"type": "minecraft:survives_explosion"}`, int `rolls: 1`, zero `bonus_rolls`/`functions`.
   - **19** clean-room `data/minecraft/tags/` files (up from 8): added `impermeable`, `planks`, `wooden_stairs`, `wooden_slabs`, `buttons`, `pressure_plates` (all `required: false`).

## Verification Executed

1. **Pure-Rust Logic Tests (`tests/logic`):** **10/10 passed** (0 warnings)
   - Added `connected_glass_ids_match_upstream_registry_order` and expanded `dye_interactions_cover_create_sails_seats_and_cfb_appliances` for Create sail consume vs non-consume and `kitchen_floor` exclusion.
2. **FakeHost SDK Tests (`mod`):** **4/4 passed** (0 warnings)
   - Fixed `declares_all_936_blocks_and_18_items_with_valid_sound_ids` and added checks for `connectedglass` IDs, `tinted_borderless_glass` light/occlusion, `minecraft:scaffolding` sound on sails, and Create/CFB dye rules.
3. **Clean-room Content Build (`tools/build_content.py`):** Passed
   - `data`: 451 recipes, 936 loot tables, 19 minecraft tags.
   - `assets`: 540 procedural PNGs, 846 blockstates, 1,440 models, 954 `items/*.json`.
4. **Pack & Build (`cargo-horizon-mod build`):** Passed (`Nightly compatibility: portable`, native `.so` built cleanly).
   - `cargo-horizon-mod check` stops at `error: jar dyenamicsandfriends 1.21.1-2.2.2 (0b215893d669): not found by SHA-512` (CurseForge-only jar, staged locally at `~/.local/share/horizon/jars/0b215893...jar`).
5. **Static Texture & Full VFS Audit:**
   - `texture_audit.py dyenamicsandfriends`: `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` (Rust-declared).
   - Full VFS audit across merged `mod/` + `[[jar]]`:
     - **0** ARR byte-identical leaks
     - **540/540** valid 16×16 RGBA PNGs
     - **936/936** blockstates present, **0** template property mismatches
     - **1,771/1,771** referenced models present, **0** bad vanilla parents, **0** custom loaders, **0** missing textures
     - **954/954** `items/*.json` valid (exact match to 936 blocks + 18 items)
     - **954/954** lang keys present via `[[jar]]` (`handcrafted_*_cushion` uses `item.dyenamicsandfriends.*` matching upstream)
     - **451/451** recipes valid, **936/936** loot tables valid, **19/19** minecraft tags valid (`required: false`)
     - **0** bad atlas dirs, **0** foreign namespaces in `.hmod`, `testing` in `[dev-dependencies]` only.

## Headless Spec (`tests/headless_spec.json`)

Updated for `@verifier` live run & visual check:
- Commands: `dyenamicsandfriends info` (`936 blocks`), `color cherenkov` (`light=8`), `blend amber navy` (`Blend(amber + navy) = #`).
- Gives `luminax_amber_luminax_block` (asserts inventory `min_count: 1`, since server-side `give` prints raw translation key `[block.dyenamicsandfriends.luminax_amber_luminax_block]` for `[[jar]]`-layered lang), `connectedglass_borderless_glass_amber_pane`, `handcrafted_amber_sheet`.
- Places 7 representative blocks at open-air `y=100` (`elevatorid`, `botanypots`, `connectedglass`, `cookingforblockheads`, `create_amber_sail`, `luminax_amber_luminax_stairs`, `productivemetalworks_amber_foundry_capacitor`).
- Forbidden log patterns: load failures, panics, `Part is attached twice`, `unowned namespace`, `recipes: invalid ingredient`, `invalid data file`, `missing block model dyenamicsandfriends:`, and `using the missing texture for dyenamicsandfriends:` narrowed to exclude the verified benign pre-pack subdirs (`create/sail/canvas_*`, `create/seat/{top,side}_*`, `handcrafted/cushion/*_cushion`, `productivemetalworks/*_fire_bricks`).

## Documented Gaps

- CurseForge-only jar is not indexed on Modrinth by SHA-512 (staged locally for `[[jar]]`); server-side `give` prints raw translation keys for `[[jar]]`-layered lang entries.
- 72 benign pre-pack early-pass missing-texture warnings in headless (`create/sail/canvas_*`, `create/seat/{top,side}_*`, `handcrafted/cushion/*_cushion`) + 18 in GUI (`productivemetalworks/*_fire_bricks`), and 8 unused foreign-parent `missing block model {productivemetalworks,handcrafted,create}:...` lines from top-level jar models. Visual check `dyenamicsandfriends_blocks.png` **PASS 12/12** with real textures and 0 checkerboards.
- Clean-room procedural 16×16 PNGs are used for `compat_packs/`-only modules (and `comforts` wool pads) because Horizon `[[jar]]` cannot strip `compat_packs/<mod>/` prefixes.
- Parent-mod BE/renderer/CTM/contraption hooks and dynamic backpack dye crafting serializer depend on parent mods' Horizon ports.
- ~810 cross-mod recipes referencing foreign mods/`#c:dyes/*` are omitted to keep active recipes error-free.
- Foreign compat tag namespaces (`botanypots`, `cookingforblockheads`, `luminax`, `productivemetalworks`) omitted to avoid namespace ownership collisions.
- 6 non-ATM10A compat modules absent from ATM10 Aeronautics are excluded.
