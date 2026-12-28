# Testing — Crafting On A Stick

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (15/15) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (11/11) |
| 3 | `tools/build_content.py` (clean-room `ARR_USE_JAR`) | Content | PASS (9 items, 18 recipes, 1 creative tab, 9 procedural icons/models/selectors, clean-room `en_us.json`, 0 upstream assets copied) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`portable`, 46,413 bytes, SHA-256 `5bde894c08f7095ddc8bfb726cf8e0d2af95be7a456def87c4b78e64c23d5b49`) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending wave-level `native-build` (`tests/headless_spec.json` updated) |

## Verification Details

- Command run: `bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/crafting_on_a_stick/check.sh` (exit code `0`, zero warnings).
- Key fixes applied against Horizon `0342a42`:
  - `mod/src/lib.rs`: replaced `#[mod_api::item_part]` with `#[mod_api::horizon_part]`.
  - `mod/horizon-mod.toml`: removed duplicate `namespaces = ["crafting_on_a_stick"]` (already implied by `id`).
  - `tools/build_content.py`: moved `max_stack_size` out of `components` to top-level in `horizon/item/*.json`, added `horizon/creative_tab/crafting_on_a_stick.json`, and generated clean-room procedural 16×16 RGBA PNG textures, handheld models, item selectors, and `en_us.json`.
  - `mod/src/lib.rs` & `mod/src/game.rs`: removed duplicate `tell()` after `host.commands().feedback(...)` in `run_mod_command`; added `host.current_screen().is_some()` guard in `client_tick_pre`.
  - `mod/src/wheel_ui.rs`: added `pending_close` so `client_tick_post` invokes `host.mod_screen_close(SCREEN_ID)` when closing the wheel, and added `last_selected` memory/highlight matching upstream `COASWheelScreen.lastSelection`.
  - `mod/src/rules.rs`: blocked `minecraft:bundle` and `*_bundle` alongside shulker boxes and self in `should_store_item_id`.
- `tests/headless_spec.json` checks: `/coas status`, `/give` crafting table & anvil sticks, `/coas list` (`[owned]`), `/coas open crafting_on_a_stick:crafting_table`, `/coas open crafting_on_a_stick:loom` (unowned refusal), and `/coas open crafting_on_a_stick:anvil`.
