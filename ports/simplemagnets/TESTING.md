# Testing — Simple Magnets (`simplemagnets`)

- **Mode:** `native` | **Asset policy:** `ARR_USE_JAR`
- **Target Horizon:** `nightly-2026-12-25-0342a42` (MC `26.4.1`, `api = "0.2"`)
- **Output artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/simplemagnets.hmod` (45,459 bytes, `SHA-256 583af1186a97542a447fa73eae21483a5674588ad49c415594a68247f1cafd8f`, 23 entries)
- **Verified `[[jar]]` layer:** `simplemagnets 1.1.12+c` (`sha512: 8bf6f1928aef...`) — ZERO upstream textures, models, sounds, or lang files copied into `mod/` or `.hmod`.

## Deep Audit Fixes (Wave 2)
1. **Command registration syntax (`mod/src/lib.rs`):** Fixed all 16 parameterized `/simplemagnets` command usages from `<integer>`/`<word>`/`<item>` to Horizon's required `<name:kind>` syntax (previously all 16 were dropped at load time). Added `all_registered_command_placeholders_use_name_kind_syntax` regression test and added `/simplemagnets coil filter [list]`.
2. **Horizon 26.4.1 shaped recipes (`tools/build_content.py`, `mod/horizon-mod.toml`):** Removed `data/simplemagnets/recipe` from `[[jar]]` `take` (all 4 upstream 1.21 ingredient-object recipes were skipped by Horizon) and emitted 4 clean-room 26.4.1 flat-string crafting recipes matching upstream patterns.
3. **Standard Horizon/Minecraft lang keys (`tools/build_content.py`):** Emitted clean-room 7-key `mod/assets/simplemagnets/lang/en_us.json` covering `itemGroup.simplemagnets`, `item.simplemagnets.{basicmagnet,advancedmagnet}`, `block.simplemagnets.{basic,advanced}_demagnetization_coil`, and `simplemagnets.keys.{category,toggle}` (fixes raw `item.simplemagnets.*` names in-game and lifts `texture_audit.py` from `92%` to `100%`).
4. **Coil lifecycle & world fallback scan (`mod/src/lib.rs`, `mod/src/rules.rs`):** Added `rules::normalize_dimension` across all hooks/handlers so short names (`overworld`) and canonical IDs (`minecraft:overworld`) never mismatch in `CoilRegistry`. Added a direct world-block fallback scan (`[-8..=8] × [-4..=4] × [-8..=8]`) in `find_nearby_coil` via `host.block_key` + `level.block` to discover coils placed via `/setblock` or structure gen before any tick (and prune stale cached entries). Added diagnostic `dim`/`origin`/`tracked` context to the not-found message. Kept `on_place`, `remove_block`, `on_block_exploded`, and `player_destroyed_block`.
5. **Tooltips (`mod/src/lib.rs`, `mod/src/rules.rs`):** Added upstream-matching info tooltip lines for Basic/Advanced Magnets and Basic/Advanced Demagnetization Coils (`format_magnet_tooltip`, `format_coil_tooltip`).
6. **Clean-room MC 26.4.1 loot tables & `[[jar]]` hygiene (`tools/build_content.py`, `mod/horizon-mod.toml`):** Removed `data/curios/tags/item/charm.json` (foreign compat namespace), `data/simplemagnets/loot_table` (1.21.1 schema drops 0 items in 26.4.1), and `data/simplemagnets/advancement` (1.21.1 schema) from `[[jar]]` `take`. Emitted clean-room 26.4.1 block loot tables matching vanilla `iron_block.json` (`rolls: 1`, `condition: {"type": "minecraft:survives_explosion"}`, `random_sequence`).

## Verification Commands & Results

### 1. Pure-Rust Logic Tests (`tests/logic/`)
- **Command:** `cargo test --offline` (via `bash ports/simplemagnets/check.sh`)
- **Result:** `15 passed; 0 failed; 0 ignored`
- **Added coverage:** `coil_registry_honors_advanced_filter_and_durability`, `tooltips_and_coil_filter_commands_formatted_cleanly`, `normalize_dimension_canonicalizes_short_and_empty_ids` (plus all 12 prior tests).

### 2. Horizon SDK `FakeHost` Tests (`mod/`)
- **Command:** `cargo test --offline` (via `bash ports/simplemagnets/check.sh`)
- **Result:** `9 passed; 0 failed; 0 ignored`
- **Added coverage:** `all_registered_command_placeholders_use_name_kind_syntax`, `magnet_filter_and_toggle_commands_round_trip`, `coil_commands_and_registry_cleanup_on_destroy` (plus all 6 prior tests).

### 3. Texture & ARR Audit (`scaffold/texture_audit.py simplemagnets`)
- **Result:** `tex=100% ok=True blk=2/2 itm=4/4 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`
- `missing_block_keys: 0`, `missing_item_keys: 0`, `raw_creative_tab_titles: []`, `jar_errors: []`.

### 4. `.hmod` Pack, Native Library Build & Check
- `cargo-horizon-mod horizon-mod build` → `simplemagnets.hmod` + `libsimplemagnets.so`
- `cargo-horizon-mod horizon-mod check` → `OK`, `Nightly compatibility: portable`, `jar simplemagnets 1.1.12+c: verified`.
- `.hmod` entry audit (21 entries): clean-room `Cargo.toml`, `Cargo.lock`, `horizon-mod.toml`, `uses.json`, `src/{game,lib,rules}.rs`, `data/simplemagnets/horizon/{block,item,creative_tab}/*.json`, 4 clean-room `data/simplemagnets/recipe/*.json`, 4 `assets/simplemagnets/items/*.json`, and 7-key clean-room `assets/simplemagnets/lang/en_us.json`. Zero upstream binary/texture/model/sound files.

### 5. Live Headless Spec (`tests/headless_spec.json`)
- Pending serialized verifier re-run (`wave_verify.py`; `visual_block_check.py` already PASSED for both coils).
- Uses open-air `y=100` with `fill -6 98 -6 6 106 6 minecraft:air` and stone stand block at `(0, 99, 0)`.
- Covers: basic/advanced magnet give + inventory assert, `/simplemagnets toggle`/`status`/`range items 15` (clamped to `11`)/`mode whitelist`/`filter add`/`filter list`/`filter clear`, `setblock` + `assert_block` + `loot give @s mine ... minecraft:iron_pickaxe` (`Dropped` + `assert_inventory`) for both `basic_demagnetization_coil` `(2,100,0)` and `advanced_demagnetization_coil` `(-1,100,0)`, `/simplemagnets coil info`/`range 4 3 4` (clamped to `(3,3,3)`)/`show_range on`/`filter set 0 minecraft:emerald`/`filter list` (`0:minecraft:emerald`).
- Forbidden log patterns also catch `mod simplemagnets: invalid data file` and `command was left out: \`simplemagnets`.

## Known Gaps
1. No Curios `charm` slot API in Horizon `0342a42` — magnets work from main hand, offhand, or regular inventory slots (`0..35`).
2. Custom GUI screens replaced with complete `/simplemagnets` command suite.
3. Demagnetization Coil wireframe range highlight renderer and custom 12-box `VoxelShape` not yet drawn on client (`show_range` state and rotation math are implemented in `rules.rs`).
4. `SMConfig` values use exact upstream defaults in Rust without TOML file reload yet.
5. `ItemPhysic` soft-dependency compatibility omitted.
