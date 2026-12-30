# Testing Report: Apotheosis (`apotheosis`)

- **Mode:** `native` (`api = "0.2"`, Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)
- **Asset policy:** `ARR_USE_JAR` (0 binary/copied upstream assets inside `mod/assets/` or `.hmod`; client-only `[[jar]]` referencing `Apotheosis-1.21.1-8.9.0.jar` with `take = ["assets/apotheosis"]` verified by `cargo-horizon-mod`)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/apotheosis.hmod` (80,919 bytes, 150 entries, `NOTICE` bundled, SHA-256 `db518d17773e5e0ce967e0a8452daf23f193190dc187d96b023bd471bf0b01fa`, portable)

## Deep Audit Fixes Applied

1. **All 14 custom loader refs fixed (`ldr=14 -> 0`, `tex=91% -> 100% ok=True`):**
   - Clean-room vanilla-format `minecraft:block/block` overrides for `gem_case` and `ender_gem_case` (replacing `neoforge:composite`, zero `neoforge_data`).
   - Clean-room `minecraft:item/generated` overrides for all 10 `neoforge:item_layers` items (`gem_dust`, `god_fused_pearl`, `godforged_pearl`, and all 7 `sigil_of_*`).
   - Fixed `items/boss_spawner.json` (and all 8 block-items) to reference `apotheosis:block/<id>` directly (eliminated `missing_models: ["apotheosis:item/boss_spawner"]`).
   - Moved all 50 MC 26.4.1 `assets/apotheosis/items/*.json` generation into `tools/build_content.py` so `check.sh` reproduces them deterministically.
   - Added clean-room `assets/minecraft/atlases/blocks.json` registering all 89 valid `apotheosis:blocks/*` and `apotheosis:items/*` jar sprites as `minecraft:single` (0 missing in jar).
2. **Block template & blockstate alignment (all 8 blocks):**
   - `gem_case`: `minecraft:chest` -> `minecraft:oak_planks` (`occludes: false`); `ender_gem_case`: `minecraft:ender_chest` -> `minecraft:obsidian` (`occludes: false`) so no mismatched `facing`/`type`/`waterlogged` properties or chest BERs hide the 3D gem case models.
   - Clean-room `variants: {"": ...}` blockstate overrides for `gem_cutting_table`, `gem_case`, and `ender_gem_case` (`bs_bad=0`).
   - `apotheosis:gem`: `template: "minecraft:emerald_block"` -> `"minecraft:emerald"`.
3. **Critical gameplay & schema bug fixes:**
   - **Salvaging bug (`mod/src/rules.rs`):** Fixed bulk-replace regression where diamond armor/tools/horse armor salvaged into `minecraft:diamond_block` instead of `minecraft:diamond` (was failing `tests::sigils_supremacy_enhancement_and_salvaging`).
   - **Recipe tag fallbacks (`tools/build_content.py`):** Fixed `c:gems/diamond` (`minecraft:diamond`) and `c:gems/emerald` (`minecraft:emerald`); added `c:ingots/copper` (`minecraft:copper_ingot`) and `c:ender_pearls` (`minecraft:ender_pearl`), restoring `salvaging_table` and `sigil_of_withdrawal` (`13 -> 15` valid crafting recipes, 0 `#c:` tags, 0 `neoforge:` keys).
   - **Loot tables (7 block tables):** Converted from MC 1.21.1 (`rolls: 1.0`, `bonus_rolls: 0.0`, `conditions: [...]`) to MC 26.4.1 (`rolls: 1`, singular `condition: {"type": "minecraft:survives_explosion"}`, no `bonus_rolls`, `lt_bad=0`).
   - **Tags (4):** Added `minecraft:block/mineable/pickaxe`, `minecraft:block/mineable/axe`, `apotheosis:item/boss_music_discs`, and `apotheosis:item/rarity_materials` (plain strings, `"replace": false`).
   - **Commands (`mod/src/lib.rs`):** Registered missing `apoth help`, `apoth affix apply <id:string> <level:number>`, `apoth gem give <id:string>`, `apoth socket insert <id:string>`, and `apoth socket insert <id:string> <purity:word>`; handled `CommandArgumentValue::Number` in `run_mod_command`; fixed `SocketInsert` reply to report clamped purity.
   - **Packaging:** Copied `NOTICE` into `mod/NOTICE` so it bundles at the root of `dist/apotheosis.hmod`.

## Verification Results

### 1. Pure-Rust Logic Tests (`tests/logic/`)
- **14 passed, 0 failed** (fixed `sigils_supremacy_enhancement_and_salvaging`; added `all_affixes_and_gems_valid_and_monotonic` and `parse_command_extended_subcommands`).

### 2. Horizon SDK / FakeHost Tests (`mod/`)
- **7 passed, 0 failed**, 0 warnings (`features = ["testing"]` strictly in `[dev-dependencies]`; added `register_commands_includes_all_subcommands` and `player_command_help_affix_list_and_errors_on_fake_host`).

### 3. Texture & Static Audits
- `python3 scaffold/texture_audit.py apotheosis`: **`tex=100% ok=True blk=8/8 itm=50/50 furn=0 fb=0 ldr=0(up:12) mtex=0 arr=0`**
- `dist/apotheosis.hmod`: `80,919` B, `150` entries, `has_NOTICE=True`, `binary_assets=0`, `cube_top=[]`, `loot_tables=7 lt_bad=0`, `recipes=15 rec_bad=0`, `atlas=89 atlas_missing=0`, `tags=4`, `bs_bad=0`, `hmod_model_loaders=0`, `roots=['assets/apotheosis', 'assets/minecraft', 'data/apotheosis', 'data/minecraft']`.

### 4. Pack & Check (`cargo-horizon-mod`)
- `cargo-horizon-mod horizon-mod check`: **PASS**, `portable`, `jar apotheosis 8.9.0 (b3022bc31f4e): verified`.

### 5. Headless Live Test (`tests/headless_spec.json`)
- Updated for open-air `y=100`, all **8 declared blocks** placed, `loot give @p mine` assertions (`reforging_table`, `gem_case`), `apoth help`, `apoth affix list`, `apoth info`, `apoth tier frontier`, `apoth gem list`, `apoth gem give "core/ballast" flawless`, and strict `forbidden_log_patterns` (`failed to load mod.*apotheosis`, `panicked at.*apotheosis`, `recipes: invalid ingredient`, `invalid data file`, `using the missing texture for apotheosis:`).
- Status: **`pending_reverify`** (awaiting `@verifier` serialized `wave_verify.py` + `visual_block_check.py`).
