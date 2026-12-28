# Testing: AEInfinityBooster (`aeinfinitybooster`)

Port target: Horizon Nightly `nightly-2026-12-25-0342a42` (`0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC 26.4.1)  
Source jar inspected: `aeinfinitybooster-neoforge-1.21.1-1.0.0.58.jar` (15 classes, 2 items, 2 recipes, 2 advancements, 5 AE2 mixins, 1 config class)  
Asset policy: `ARR_USE_JAR` (zero bytes extracted or copied from upstream jar; clean-room procedural assets only)

## Automated Verification (`check.sh`)

Command:
```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/aeinfinitybooster/check.sh
```

Results (exit code `0`, zero compiler warnings):

1. **Pure-Rust logic tests (`tests/logic`) — 8/8 passed**
   - `ids_and_constants_match_upstream` (IDs, `50`/`100` defaults, `i64::MAX`, scale `100`, signal `256.0`/`1024.0`)
   - `card_classification_and_foil` (`infinity_card`, `dimension_card`, `ae2:wireless_booster`, `is_foil`)
   - `wap_filter_and_restricted_slot_match_mixins` (`allow_extract`, `allow_insert`, `may_place_override`)
   - `config_default_toml_round_trips` (`config/aeinfinitybooster-common.toml` default generation + parse)
   - `config_toml_handles_comments_clamping_and_invalid_values` (section isolation, inline comments, clamping to `[0, i32::MAX]`, invalid/unknown warnings)
   - `menu_stats_and_formatting_match_mixins` (`i64::MAX` -> `"∞"`, `5000` -> `"50 AE/t"`, `10000` -> `"100 AE/t"`, decimal formatting, `i32::MAX * 100` safety)
   - `wap_signal_same_and_cross_dimension` (same-dim Infinity Card `256.0`, cross-dim Dimension Card `1024.0`, deterministic priority vs documented upstream `forEach` order)
   - `command_formatters_produce_expected_output`

2. **FakeHost SDK tests (`mod/`) — 5/5 passed**
   - `declared_items_match_upstream_properties` (both items declared on `minecraft:paper`, stack size 64, `minecraft:enchantment_glint_override = Byte(1)` only on `dimension_card`)
   - `registers_cleanly_on_fake_host`
   - `config_registration_loading_and_hot_reload` (`ConfigKind::Common`, `aeinfinitybooster-common.toml`, ignores foreign mod IDs, clamps negatives)
   - `command_registration_and_dispatch_on_fake_host` (all 5 usages, `Flow::Continue` on unrelated command, `status`, `check`, `signal`, unknown subcommand failure)
   - `dimension_card_tooltip_is_dark_gray_italic_translatable` (translatable key + fallback, `dark_gray` / `0xFF555555`, `italic = true`)

3. **Clean-room content build (`tools/build_content.py`) — passed**
   - Generated 2 procedural 16×16 RGBA PNG textures (`infinity_card.png` 154 bytes, `dimension_card.png` 152 bytes)
   - Generated 2 item models, 2 Horizon 26.4.1 item definitions (`assets/aeinfinitybooster/items/*.json`)
   - Generated clean-room `assets/aeinfinitybooster/lang/en_us.json`
   - Generated `data/aeinfinitybooster/horizon/creative_tab/aebooster.json`
   - Generated self-contained `data/aeinfinitybooster/recipe/dimension_card.json` + unlock advancement
   - Verified zero files copied from upstream jar

4. **Package & check (`cargo-horizon-mod build` + `check`) — passed**
   - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/aeinfinitybooster.hmod`
   - Size: `22562 bytes`, SHA-256: `de1b8eafbfc91acb70a3a640e50cd744190325cce2d20ae75b38205df48d1282`
   - Format: `native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/4b21053b491513f3991272cca1898e39889de06c` (26.4.1, `portable` Nightly compatibility)
   - Native library compiled cleanly: `libaeinfinitybooster.so`
   - `features = ["testing"]` confirmed ONLY in `[dev-dependencies]` of `mod/Cargo.toml`
   - Note: `cargo-horizon-mod check` inside `mod/` passed native `cargo check`, then failed only at its optional `wasm32-unknown-unknown` std check because the pinned portable Rust toolchain does not install wasm std (this mod is `native`, not `wasm`).

## Live Headless Spec

Updated [headless_spec.json](file:///home/dawn/Documents/Claude/atm10a-horizon-ports/ports/aeinfinitybooster/tests/headless_spec.json) to test:
- `aeinfinitybooster status` -> `infinityCardDrain=50 (50 AE/t)`
- `aeinfinitybooster check aeinfinitybooster:dimension_card` -> `foil=true`
- `aeinfinitybooster signal other aeinfinitybooster:dimension_card` -> `result=connected distance=1024`
- `give @p aeinfinitybooster:infinity_card 1` -> `Infinity Range Booster`
- `give @p aeinfinitybooster:dimension_card 1` -> `Dimension Card`
- Forbidden log patterns for mod load failure, panics, or refusal.

Wave-level `horizon-launcher native-build` and live headless run are deferred to the orchestrator per swarm rules.

## Parity & Known Gaps

Estimated parity: **45%** (items, glint, tooltip, creative tab, common TOML config + hot-reload, self-contained `dimension_card` recipe + advancement, clean-room procedural assets, exact pure-Rust wireless rules/math/formatters, and diagnostic commands are complete; runtime AE2 mixin attachment and `infinity_card` recipe await an `ae2` Horizon port).

See `STATUS.json["gaps"]` for the exact itemized list of gaps.
