# Testing: AEInfinityBooster (`aeinfinitybooster`)

Port target: Horizon Nightly `nightly-2026-12-25-0342a42` (`0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC 26.4.1)  
Source jar inspected: `aeinfinitybooster-neoforge-1.21.1-1.0.0.58.jar` (all 15 classes disassembled via `javap -c -p -s`, 2 items, 2 recipes, 2 advancements, 5 AE2 mixins, 1 config class, 11 lang files, 2 textures, 2 item models)  
Asset policy: `ARR_USE_JAR` (zero upstream assets copied into `mod/assets/`; authentic upstream textures, models, and all 11 locales layered via `[[jar]]` with exact SHA-512 `3e09e02562d4764829f9bd106367e550b847407e1edadb9f88cb7f1bf62c3cb2c19ded43aaf3f67a8dfd833b44eb80e34ca06c0d7871e9a9ad1d67ea608057ce`)

## Deep Audit Fixes Applied

1. **Authentic `[[jar]]` asset layering (`tools/build_content.py`):** Removed shadowing procedural 16×16 placeholder PNGs, duplicate item models, and English-only `en_us.json` (which also had the wrong creative tab key `itemGroup.aeinfinitybooster.aebooster` instead of `item_group.aeinfinitybooster.tab`). Only clean-room MC 26.4.1 `assets/aeinfinitybooster/items/{infinity_card,dimension_card}.json` pointers remain in `mod/assets/`, letting `[[jar]]` serve the authentic upstream textures (437/439 B), item models, and all 11 locales (`en_us`, `es_ar`, `es_es`, `es_mx`, `fr_fr`, `ja_jp`, `ko_kr`, `pt_br`, `ru_ru`, `tr_tr`, `zh_cn`).
2. **Upstream `max_stack_size = 1` parity (`mod/src/rules.rs`, `mod/src/lib.rs`):** Both `InfinityCard` and `DimensionCard` call `new Item.Properties().durability(0)`, which unconditionally sets `MAX_STACK_SIZE = 1` in MC 1.16–1.21.1. Changed `max_stack_size` from `Some(64)` to `Some(rules::CARD_MAX_STACK_SIZE)` (`Some(1)`) without emitting `minecraft:max_damage = 0` in MC 26.4.1.
3. **`MixinWirelessTerminalMenuHost.lambda$testWap$0` dimension semantics (`mod/src/rules.rs`):** Disassembly showed the upstream mixin checks `player.level == tested_wap.level` (NOT `card_holder_machine.level`). Added `evaluate_grid_machine_signal`, `evaluate_wap_signal_for_tested_wap`, and `evaluate_wap_signal_for_tested_wap_upstream_order`, plus `/aeinfinitybooster signal remote_card <card>`.
4. **Conditional `infinity_card` recipe & advancement (`mod/src/rules.rs`, `mod/src/lib.rs`):** Implemented `Hooks::data_pack_files` reading `self.state.ae2_loaded()` (set in `items()`/`register()` from `ctx.mods()`, avoiding `WorldOnly`/`Packages` phase panics) to emit `recipe/aeinfinitybooster:infinity_card` (`ERE`/`RSR`/`NNN`, MC 26.4.1 flattened syntax) and `advancement/aeinfinitybooster:recipes/misc/infinity_card` only when `ae2` is loaded.
5. **Config warning tracking & license consistency (`mod/src/lib.rs`, `mod/Cargo.toml`):** Stored parse warnings from the latest config load/reload and surfaced `warnings=<n>` and `stack=1` in `/aeinfinitybooster status` and `reload`. Updated `mod/Cargo.toml` `license` from `"MIT"` to `"LGPL-2.1-or-later"` to match `horizon-mod.toml` and upstream.

## Automated Verification (`check.sh` & `texture_audit.py`)

Commands:
```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/aeinfinitybooster/check.sh
python3 /home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold/texture_audit.py aeinfinitybooster
```

Results (exit code `0`, zero compiler warnings):

1. **Pure-Rust logic tests (`tests/logic`) — 10/10 passed**
   - `ids_and_constants_match_upstream` (incl. `CARD_MAX_STACK_SIZE == 1`, `CREATIVE_TAB_TRANSLATION_KEY`)
   - `card_classification_and_foil`
   - `wap_filter_and_restricted_slot_match_mixins`
   - `config_default_toml_round_trips`
   - `config_toml_handles_comments_clamping_and_invalid_values` (incl. quoted `#` strings)
   - `menu_stats_and_formatting_match_mixins`
   - `wap_signal_same_and_cross_dimension` (incl. empty slice)
   - `test_wap_checks_tested_wap_dimension_not_card_holder_dimension`
   - `conditional_data_pack_files_match_upstream_infinity_card_recipe`
   - `command_formatters_produce_expected_output`

2. **FakeHost SDK tests (`mod/`) — 7/7 passed**
   - `declared_items_match_upstream_properties` (`max_stack_size = Some(1)` on both, glint override on `dimension_card`)
   - `registers_cleanly_on_fake_host`
   - `config_registration_loading_and_hot_reload_tracks_warnings` (incl. `status` surfacing `warnings=2` and `stack=1`)
   - `data_pack_files_emits_infinity_card_recipe_only_when_ae2_present` (empty when `ae2_loaded = false`, exact recipe + advancement when `true`)
   - `command_registration_and_dispatch_on_fake_host` (bare/`status`, `reload`, `check`, missing arg failure, `signal` `other`/`remote_card`, unknown subcommand)
   - `dimension_card_tooltip_is_dark_gray_italic_translatable`
   - `packaged_dimension_card_recipe_and_tab_are_valid_json`

3. **Content build & package (`cargo-horizon-mod build` + `check`) — passed**
   - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/aeinfinitybooster.hmod`
   - Size: `23654 bytes`, SHA-256: `2b59a3c96bd3d44dbd28d7f765c8ad737d78a5577f61c5e50b21793135d2c600`
   - Entries: `12` (only `items/{infinity_card,dimension_card}.json` under `assets/`)
   - `[[jar]]` verified: `aeinfinitybooster 1.21.1-1.0.0.58 (3e09e02562d4): verified`
   - Format: `native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/4b21053b491513f3991272cca1898e39889de06c` (26.4.1, `portable`)
   - `features = ["testing"]` confirmed ONLY in `[dev-dependencies]` of `mod/Cargo.toml`

4. **Texture audit (`scaffold/texture_audit.py`) — passed**
   - `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`
   - `jar_errors: []`, `arr_leaks.count: 0`, `mod_asset_file_count: 2`
   - `visual`: n/a (0 declared blocks)

## Live Headless Spec

Expanded [headless_spec.json](file:///home/dawn/Documents/Claude/atm10a-horizon-ports/ports/aeinfinitybooster/tests/headless_spec.json) to **33 steps**:
- Bare `aeinfinitybooster` (`stack=1`), `status` (defaults + `warnings=0`), `reload`
- `check` on `infinity_card`, `dimension_card`, `ae2:wireless_booster`, and `minecraft:stick`
- `signal` on `same`, `remote_card` (grid semantics), `other` (`infinity_card` -> `none`, `dimension_card` -> `1024`)
- `recipe give @p aeinfinitybooster:dimension_card` (placed ahead of `give infinity_card` because acquiring `infinity_card` triggers `advancement/recipes/misc/dimension_card.json` and auto-unlocks the recipe, which caused the previous run's `No new recipes were learned`)
- `give @p aeinfinitybooster:infinity_card 1` + `assert_message` (`item.aeinfinitybooster.infinity_card` — headless server does not load client `[[jar]]` resource-pack lang files, so chat shows the raw translation key while the GUI client displays all 11 upstream locales) + `assert_inventory`
- `give @p aeinfinitybooster:dimension_card 1` + `assert_message` (`item.aeinfinitybooster.dimension_card`) + `assert_inventory`
- Forbidden log patterns covering load failures, panics, refusals, invalid data files, and unresolved `ae2:wireless_booster`

Live `wave_verify.py` execution is serialized through `@verifier`.

## Parity & Known Gaps

Estimated honest parity: **48%** (up from 45% after fixing `max_stack_size = 1`, `[[jar]]` authentic asset/locale layering, `testWap` dimension semantics, conditional `data_pack_files` `infinity_card` recipe/advancement, and config warning surfacing; all 5 runtime AE2 mixins remain blocked until `ae2` is installed/linked in this Horizon wave).

See `STATUS.json["gaps"]` for the exact itemized list of gaps.
