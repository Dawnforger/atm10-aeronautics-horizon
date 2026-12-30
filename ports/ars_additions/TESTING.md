# Testing: Ars Additions (`ars_additions`)

- **Mode:** `native` (`PERMISSIVE_EXTRACT`, LGPLv3)
- **Status:** `pending_reverify` (rebuilt and ready for `@verifier` + `@verifier-static`)
- **Parity:** ~58%
- **Textures:** **`tex=100% ok=True`** (`blk=35/35`, `itm=67/67`, `furn=0`, `fb=0`, `ldr=0(up:0)`, `mtex=0`, `arr=0`) — fixed from baseline `tex=74% ok=False mtex=38`
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/ars_additions.hmod` (`313,738` bytes, `623` entries, SHA-256 `0c4708d86c8dc168ff96f8343962aee5e2895b9d704b096b63ab52a559c0589c`, `NOTICE` bundled at `NOTICE` and embedded via `src/notice.rs`)

## Verification Results

Run `bash ports/ars_additions/check.sh`:

| Stage | Result | Details |
| --- | --- | --- |
| `1/4 logic tests` | PASS | **17/17** pure-Rust unit + schema tests (`charms.rs`, `rules.rs`, `commands.rs`, MC 26.4.1 loot/model/atlas/`NOTICE` checks) |
| `2/4 FakeHost SDK tests` | PASS | **8/8** Horizon SDK / `FakeHost` tests (incl. `optional_data` gating, `NOTICE`, `data_pack_files` flag check, `fill_level`, command placeholder checks) |
| `3/4 content build` | PASS | `35` blocks, `32` standalone items, `67` 26.4.1 item definitions, `35` blockstates, `117` entries in `assets/minecraft/atlases/blocks.json`, `45` active recipes, `132` inline gated entries in `mod/src/optional_data.rs`, `35` MC 26.4.1 loot tables, `24` tags |
| `4/4 pack & check .hmod` | PASS | Built `libars_additions.so` & `ars_additions.hmod` (`Nightly compatibility: portable`, zero compiler warnings) |
| `texture_audit.py ars_additions` | PASS | **`tex=100% ok=True blk=35/35 itm=67/67 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`** |

## Key Fixes Applied

1. **Textures & models (`tex=74% -> 100%`, `mtex=38 -> 0`):**
   - Generated 6 clean-room 16×16 procedural textures under `ars_additions:block/` (`sourcestone`, `sourcestone_large_bricks`, `smooth_sourcestone`, `smooth_sourcestone_large_bricks`, `mana_still`, `enchanting_wixie_cauldron`) and rewrote all foreign `ars_nouveau:*` asset refs to local `ars_additions:*`.
   - Replaced `enchanting_wixie_cauldron` foreign model/blockstate refs with clean local assets (and fixed its loot table to drop `ars_additions:enchanting_wixie_cauldron`).
   - Converted `warp_nexus.geo.json` (51 cubes, 64×64 UV) into a static Java block model `models/block/warp_nexus.json` and replaced `builtin/entity` in `models/item/warp_nexus.json`.
   - Removed unused `parent: block/cube_all` from all 12 `source_jar*.json` models.
   - Fixed legacy `overrides`-only item models (`handy_haversack`, `wayfinder`) to point `items/*.json` and `models/item/*.json` to real models.
   - Fixed all 4 chain block models (`archwood_chain`, `golden_chain`, `polished_sourcestone_chain`, `sourcestone_chain`) from MC 1.21.1 `minecraft:block/chain` to MC 26.4.1 `minecraft:block/template_chain` with `"texture": "ars_additions:block/<name>"` (verified `parents_missing=0` across all models vs Horizon `26.4.1` assets).
   - Added `assets/minecraft/atlases/blocks.json` listing all `117` block/item textures.
   - Added missing lang keys (`itemGroup.ars_additions.general`, `glyph_mark`, `glyph_recall`, `glyph_retaliate`).
2. **Blockstate & gameplay parity:**
   - Declared `state_properties.fill` (`enum`, `"0".."11"`) on `ender_source_jar` to match its 12 jar blockstate variants.
   - Added `EnderSourcePool::fill_level` and synced `ender_source_jar`'s `fill` property on right-click via `host.set_block_property`.
   - Fixed `set_loot_tables` command usage from `<loot:word>` to `<loot:id>` (accepting both `Id` and `String`) so namespaced loot IDs don't truncate at `:`.
3. **MC 26.4.1 data schemas & cross-mod gating:**
   - Normalized all 35 active loot tables (`condition: {type}`, int `rolls`, no `bonus_rolls`, `match_block` using `blocks`+`state`, stripped unsupported `copy_name`/`copy_custom_data`, dropped `half: lower` on single-block `warp_nexus`).
   - Flattened active crafting recipes to string ingredients; normalized advancements to plural `recipes`; dropped 2 custom NeoForge trigger advancements.
   - Gated 132 cross-mod recipes/advancements/loot tables inline in `mod/src/optional_data.rs` (zero external file embeds), checked against `ctx.mods().get("ars_nouveau")` in `register()` (avoiding `Packages`-phase `host.mods()` panic).
   - Marked all foreign tag entries (and omitted structure IDs) `"required": false`.
   - Omitted `worldgen/` and `structure/` standalone (they contain `ars_nouveau` blocks/mobs and Horizon `data_pack_files` does not support `worldgen/` keys).
4. **Licensing:**
   - Bundled `NOTICE` inside `mod/NOTICE` (verified in `.hmod` root) and embedded `mod/src/notice.rs`.

## Headless Spec (`tests/headless_spec.json`)

- Open-air `y=100` commands & checks: `ars_additions status`, `give` + `assert_inventory` (`fire_resistance_charm`, `xp_jar`, `handy_haversack`, `wayfinder`), `ars_additions charms`, `ars_additions source add/take/show`, `ars_additions warp list`, `ars-chunks`, `ars-chunks all`, `set_loot_tables 0 100 0 1 100 1 minecraft:chests/simple_dungeon`.
- Places and asserts **12 diverse blocks** covering every template (`ender_source_jar[fill=6]`, `warp_nexus`, `enchanting_wixie_cauldron`, `source_spawner`, `cracked_sourcestone`, `golden_chain`, `magelight_lantern`, `sourcestone_wall`, `sourcestone_button`, `sourcestone_trapdoor`, `sourcestone_door[half=lower]`, `magebloom_carpet`) with `loot give @p mine` + `assert_inventory` after every block.
- Forbids `failed to load mod.*ars_additions`, `panicked at.*ars_additions`, `recipes: invalid ingredient`, `invalid data file`, and `using the missing texture for ars_additions:`.
