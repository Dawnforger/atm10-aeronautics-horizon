# Testing — Explorer's Compass

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (16/16) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (7/7) |
| 3 | Content extraction & 26.4.1 conversion (`tools/build_content.py`) | Content | PASS (75 assets, 11 lang, 2 recipes, 4 advancements, 32 frames) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`portable`, 123,304 bytes, SHA-256 `b57dc222f5abca1cbdf69c17c779625386d66d620b8ec7e3876dbcb1cf1deadd`) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending (awaits orchestrator wave `native-build`) |

## Key Fixes Applied During Verification
- Fixed `PlayerRef` calls to route through `EntityRef` (`player.entity().block_position`, `player.entity().teleport_to`, `player.entity().is_crouching`).
- Fixed `GlobalPos` field access (`gp.pos().x`, `gp.pos().z`).
- Fixed `mod_screen_open` / `mod_screen_close` / `mod_screen()` to pass `MOD_ID` (`"explorerscompass"`) instead of `SCREEN_ID` (`"explorerscompass:search"`), per Horizon's `ScreensClientHost` contract.
- Fixed `mod_screen_close` borrow conflict by deferring close via `ScreenState::pending_close` flushed in `client_tick_pre` (`&mut dyn ClientHost`).
- Fixed `screen_key_pressed_pre` to match vanilla key names (`key.keyboard.escape`, `key.keyboard.backspace`, `key.keyboard.enter`, `key.keyboard.keypad.enter`, `key.keyboard.up`, `key.keyboard.down`, `key.keyboard.tab`).
- Fixed `render_gui_post` to read held compass on client via `ClientHost::local_equipment(EquipmentSlot::MainHand / OffHand)` instead of server-only `player.inventory_slots`.
- Removed duplicate client-side `OpenCatalog` send in `CompassPart::use_item` (server already pushes `SyncCatalog`).
- Enforced `cfg.max_samples` cap on search origins in `perform_search`.
- Fixed `horizon-mod.toml` duplicate implicit namespace (`namespaces = []`) and `horizon/item/explorerscompass.json` (`max_stack_size: 1` top-level field).
- Silenced `must_use` warnings on `ItemStack::set` in `game.rs`.
- Rebuilt and updated `FakeHost` SDK tests (`registers_components_models_commands_and_parts_on_fake_host`, `item_components_roundtrip_and_tooltip_on_fake_host`, `item_model_update_returns_valid_frame_index`, `item_model_update_tracks_owner_and_wobbles`, `catalog_helpers_and_structure_metadata`, `config_update_clamps_values_and_state_catalog_filters`, `screen_state_typing_navigation_sort_and_deferred_close`).

## Known Horizon `0342a42` API Gaps
See `STATUS.json["gaps"]` for the full list (custom durability bar rendering, TOML config UI, synchronous structure search vs async workers, cross-dimension structure metadata, item-frame orientation, and `FakeHost` inventory/block resolution coverage).
