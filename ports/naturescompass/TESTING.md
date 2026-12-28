# Testing — Nature's Compass

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (19/19 passed, 0 failed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (6/6 passed, 0 failed) |
| 3 | Content conversion (`tools/build_content.py`) | Data/Assets | PASS (6 data files, 85 assets, 2 recipes, 32 frames, 0 invalid JSON) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`naturescompass.hmod`, 178,258 bytes, SHA-256 `92737b6ab9284a0933acbaf3f4191bc59644cef4ea77974547e87971eb4a4aaa`, portable) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending (awaiting orchestrator wave-level `native-build`) |

## Changes Verified
- Removed duplicate `namespaces = ["naturescompass"]` from `mod/horizon-mod.toml` (Horizon 0342a42 rejects repeating `id` in `namespaces`).
- Fixed all Horizon 0342a42 SDK mismatches in `mod/src/game.rs` and `mod/src/lib.rs` (`JavaString::from(&str)`, `host.living(player.entity())`, `host.block_state_string`, `CommandArgument`, `CommandInvocation::new`, `CommandSource::Player`, `DimensionKey::OVERWORLD`, `PlayerExperience::level`, `GuiLayer` struct literal, `BiomePrecipitation` non-exhaustive match, `ItemStack::count`).
- Added `ItemPart::item_bar` durability bar matching `NaturesCompassItem.getBarWidth`/`getBarColor` (width `0..=13`, green-to-red HSV gradient).
- Added `Hooks::register_configs`, `config_loading`, and `config_reloading` for `naturescompass-common.toml` and `naturescompass-client.toml` with pure-Rust TOML parsing and hot-reload support.
- Added `Hooks::prepare_item_craft_result` so crafting a Nature's Compass + vanilla compass repairs damage and resets state.
- Upgraded HUD overlay (`gui_layer_draw`) to match upstream `NaturesCompassOverlay` white (`0xFFFFFF`) label + light-gray (`0xAAAAAA`) value styling, `Searching`/`Not Found` radius & samples rows, and `fixBiomeNames` CamelCase spacing.
- Confirmed `features = ["testing"]` is present only in `[dev-dependencies]` of `mod/Cargo.toml`.

## Re-run Command
```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/naturescompass/check.sh
```
