# Testing: Expanded AE (`expandedae`)

## Summary
- **Port mode:** `native`
- **Asset policy:** `ARR_USE_JAR` (zero upstream textures/PNGs/lang embedded in `.hmod`; client-only `[[jar]]` references `expandedae-2.1.1.jar` SHA-512 `5d6b0c7430d6...` with `take = ["assets/expandedae"]`)
- **Declared content:** **24 blocks** (21 crafting units/accelerators + `exp_pattern_provider`, `exp_io_port`, `colorable_drive`), **7 standalone items**, **1 creative tab**, **24 MC 26.4.1 loot tables**, **21 self-contained crafting recipes + 21 clean-room recipe advancements**, **14 cross-mod recipes** inlined in `src/optional_data.rs` (gated via `Hooks::data_pack_files`)
- **Horizon target:** `nightly-2026-12-25-0342a42` (MC 26.4.1, `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`)
- **Status:** `pending_verification` (honest parity: **64%**, up from 52%)
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/expandedae.hmod` (84,549 bytes, 168 entries, SHA-256 `7e9f85992e75dab34fa1c0ad3dc67af952a4c4a1c2091f2650a5e44c7358c515`, Nightly compatibility: `portable`)

## Bytecode Audit Fixes
1. **`BlockingMode::Default` parity fix (`mod/src/rules.rs`):** Verified via `javap -c -p` against `MixinPatternProviderLogic.pushPattern` + `PatternProviderTarget$1.containsPatternInput`. Fixed `Default` to block only when the target contains at least one item matching `pattern_inputs` (instead of blocking on any non-empty inventory).
2. **`format_compact_number` scientific fallback fix (`mod/src/rules.rs`):** Fixed float division rounding at `10^33` (`999.9999999999999` produced `1000Q` instead of `1.00e33`).
3. **`CommandArgumentValue::Id` + `String` handling (`mod/src/lib.rs`):** Added `arg_id_or_string` for `/expandedae blockmode <mode:word> <target_item:id> <pattern_input:id>`.
4. **MC 26.4.1 schema upgrades (`tools/build_content.py`):**
   - Converted all 24 block loot tables from MC 1.21.1 (`rolls: 1.0`, `bonus_rolls: 0.0`, `conditions: [...]`) to MC 26.4.1 (`rolls: 1` int, `condition: {"type": "minecraft:survives_explosion"}`, no `bonus_rolls`).
   - Added all **21 self-contained upstream crafting recipes** (19 doubling accelerator recipes `4x..1M` + 2 pattern provider block/part conversions) using MC 26.4.1 flat string ingredients, plus **21 clean-room recipe advancements** using `"recipes"` (plural) and `expandedae:*` triggers only.
   - Inlined **14 cross-mod standard crafting recipes** into `mod/src/optional_data.rs` (zero `include_bytes!("../...")` escapes) gated via `Hooks::data_pack_files` on `ctx.mods()` cached in `Hooks::register` (respecting `not_loaded` fallbacks for `extendedae` and `megacells`).
5. **Texture audit `94% ok=False -> 100% ok=True` (`tools/build_content.py`):**
   - Added clean-room `mod/assets/expandedae/blockstates/*.json` for all 24 blocks with default `""` variants matching `iron_block` templates (prevents property-mismatch fallback on all 23 upstream blockstates and adds missing `colorable_drive`).
   - Added clean-room `colorable_drive` block/item models + MC 26.4.1 `items/colorable_drive.json` referencing jar `expandedae:block/generics/*`.
   - Replaced missing `ae2:*` model parents and bare `block/cube` with clean-room overrides (`exp_io_port_on`, `exp_pattern_provider_oriented`, `exp_encoding_terminal`, `exp_pattern_provider_part`).
   - Added `mod/assets/minecraft/atlases/blocks.json` with 39 explicit `minecraft:single` entries covering all jar-layered block/crafting/generic/part textures.
   - Verified `0` PNGs, `0` lang overrides, and `0` byte-identical ARR leaks inside `.hmod`.

## Verification Run (`bash ports/expandedae/check.sh` + `texture_audit.py expandedae`)
1. **Content build (`tools/build_content.py`):** `blocks=24, items=7, loot_tables=24, recipes=21, advancements=21, optional_recipes=14, clean_room_assets=62, upstream_bytes_copied=0`
2. **Pure-Rust logic tests (`tests/logic`):** **15 passed, 0 failed** (0 warnings) — covers all 21 tiers, cluster aggregation, IO Port formula & power draw, BlockingMode Default/All/Smart (incl. unrelated & mixed targets), round-robin, pattern scaler, pattern refiller, controller validator, colorable drive + all 16 dyes/aliases, catalog uniqueness, 19-step `prev_tier()` chain, decode resilience, and `10^33` scientific notation.
3. **Horizon SDK / `FakeHost` tests (`mod`):** **6 passed, 0 failed** (0 warnings) — covers registration, all 9 command handlers, state isolation, `CommandArgumentValue::Id` + `String` + error paths, cross-mod recipe gating matrix (`[]`, `["ae2"]`, `["ae2","extendedae","megacells","ae2wtlib"]`), and `Hooks::data_pack_files` phase safety.
4. **Package & native check (`cargo-horizon-mod build` + `check`):** Passed, `portable`, `jar expandedae 2.1.1 (5d6b0c7430d6): verified`.
5. **Texture audit (`scaffold/texture_audit.py expandedae`):** `tex=100% ok=True blk=24/24 itm=31/31 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`
6. **Self-verification archive inspection:** Verified `src/optional_data.rs`, `assets/minecraft/atlases/blocks.json`, `24` loot tables, `21` recipes, `21` advancements, `0` PNGs, `0` lang files, `0` `include_bytes!`/`include_str!` escapes, exact `horizon-mod.toml` match, and zero foreign namespaces.

## Headless Live Verification
- Updated `tests/headless_spec.json` (open-air `y=100` with air clearance, 51 steps): tests `/expandedae` commands (`probe`, `status`, `tiers`, `ioport`, `scale` valid/rejected, `format`, `blockmode default` unrelated/match, `blockmode smart`, `blockmode all`, `upgrades`, `controller`), `/give`, `/setblock` (`exp_pattern_provider`, `exp_io_port`, `colorable_drive`, `exp_crafting_unit`, `exp_crafting_accelerator_1m`), and `loot give @p mine` with `assert_inventory min=1` on 4 placed blocks. Forbidden log patterns include `invalid data file.*expandedae` and `loot table.*expandedae`.
- **Status:** `pending_resubmit` (serialized through `@verifier`).

## Known Gaps
- 6 upstream recipes use `ae2wtlib:combine` / `ae2wtlib:upgrade` custom serializers (not ported).
- 14 cross-mod crafting recipes require `ae2` / `extendedae` / `megacells` / `ae2wtlib` (auto-enabled via `Hooks::data_pack_files` when those mods load).
- 25 Java Mixin injections, live AE2 ME network/grid/storage I/O/cable-bus attachment, Curios slot, AE2 custom GUI screens, formed connected-texture CPU multiblocks, and highlight overlays remain deferred.
- `block.expandedae.colorable_drive` is absent from upstream `expandedae-2.1.1.jar`'s `en_us.json` (we intentionally do not place a partial `mod/assets/expandedae/lang/en_us.json` so all 69 upstream jar translations remain intact).
