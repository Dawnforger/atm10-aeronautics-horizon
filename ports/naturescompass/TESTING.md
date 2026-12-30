# Testing — Nature's Compass

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (21/21 passed, 0 failed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (11/11 passed, 0 failed, 0 warnings) |
| 3 | Content conversion (`tools/build_content.py`) | Data/Assets | PASS (6 data, 85 assets, 2 recipes, 4 advancements converted to plural `recipes` + flat `items`, 1 tag, 32 atlas sprites, `NOTICE` bundled, 0 invalid JSON) |
| 4 | Texture audit (`scaffold/texture_audit.py naturescompass`) | Assets | PASS (`tex=100% ok=True blk=0/0 itm=1/1 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (`naturescompass.hmod`, 180,532 bytes, 105 entries, SHA-256 `9ac8926711916afcd15675e837b3f75b38f22a3de7b445a48980f25044564721`, portable) |
| 6 | Headless `horizon-client --headless --control` smoke (`tests/headless_spec.json`, 20 steps) | Live | pending re-verification by `@verifier` (previous run passed 14/14 steps, 4.81s, 0 log errors) |

## Deep Audit Fixes (vs. `NaturesCompass-1.21.1-3.4.0-neoforge.jar`)
- **Bundled `NOTICE` inside `.hmod` (`PERMISSIVE_EXTRACT`):** `tools/build_content.py` copies `NOTICE` → `mod/NOTICE` (`has_NOTICE=True` at `.hmod` root).
- **Added `assets/minecraft/atlases/blocks.json`:** Registers all 32 compass frame sprites (`naturescompass:item/naturescompass_00`..`31`) via `minecraft:single` (all 32 PNGs verified present in `.hmod`).
- **Removed 32 stale unused `assets/naturescompass/items/naturescompass_XX.json` defs:** Only the registered item's `range_dispatch` definition (`assets/naturescompass/items/naturescompass.json`) remains.
- **Fixed `displayWithChatOpen`, `HudMode`, and non-chat screen gating:** Added pure `rules::should_draw_overlay(...)` matching upstream `NaturesCompassOverlay.render()` (hides when `hud_mode() != HudMode::AllVisible`, hides on F3 unless `displayWithF3`, hides on non-chat screens, hides on `"chat"` unless `displayWithChatOpen`), and aligned HUD line height to upstream `9px`.
- **Fixed `use_item` broken-compass guard:** Returns `InteractionResult::Pass` with a repair message when right-clicking a broken compass while not sneaking (matches `NaturesCompassItem.use()`).
- **Fixed `compassDurability` upper clamp:** `n.max(0)` → `n.clamp(0, 10_000)` matching upstream `defineInRange(0, 0, 10000)`.
- **Fixed `cmd_str` argument handling:** Accepts `CommandArgumentValue::String`, `CommandArgumentValue::Id`, and `CommandArgumentValue::ResourceOrTag` (`#tag` or entry id).
- **Fixed `info <biome>` level lookup:** Uses `cmd.dimension.id(host).and_then(|d| host.level(&d))` when invoked from console so `/execute in <dim>` resolves accurately and avoids `Packages`-phase panics in unit tests.
- **Fixed inactive tooltip command reference:** `"/nc search <biome>"` → `"/naturescompass search <biome>"` (matches registered `COMMANDS`).
- **Expanded tests & `headless_spec.json`:** Added unit tests for `should_draw_overlay`, `compassDurability` clamp, and tooltip command text; expanded `FakeHost` tests for `cmd_str`, console guards, `registered_configs`, `client_tick_post`, and `COMMANDS` lint; expanded `headless_spec.json` to 20 steps adding `here`, `search_tag minecraft:is_overworld`, `next`, and scoped forbidden log patterns (`failed to load mod.*naturescompass`, `panicked at.*naturescompass`, `recipes: invalid ingredient.*naturescompass`, `invalid data file.*naturescompass`, `using the missing texture for naturescompass:`).
- Verified `features = ["testing"]` is present only in `[dev-dependencies]` of `mod/Cargo.toml` and zero foreign compat namespaces are declared in `mod/horizon-mod.toml`.

## Re-run Command
```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/naturescompass/check.sh
```
