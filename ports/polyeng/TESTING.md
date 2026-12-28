# Testing — Polymorphic Energistics

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (10 passed, 0 failed, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (6 passed, 0 failed, 0 warnings) |
| 3 | Content extraction (`tools/build_content.py`) | Assets | PASS (6 LGPLv3.0 GUI sprites extracted under `polyeng`, 0 foreign namespaces) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`polyeng.hmod`, 26,287 bytes, SHA-256 `d9c49cb5d334b08b83b36b9a519b8587137644a49a51a50f146e366865426153`, Nightly compatibility: portable) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending (native mod — awaiting orchestrator wave `native-build`; spec ready at `tests/headless_spec.json`) |

## Verified Pure-Rust Logic (`tests/logic/src/lib.rs`)
- Upstream constants match `polyeng-0.4.1.jar` (`polyeng$selectRecipe`, `AE2WTLIB_Y_OFFSET = -19`, sprite names and dimensions 25×25 / 16×16).
- Resource ID validation (`is_valid_id`, `is_valid_resource_id`).
- AE2 / AE2WTLib menu classification (`classify_terminal_menu`).
- `AE2WTLibIntegration.getWidgetYPos` exact bytecode formula (`outputSlotY - (-19) = outputSlotY + 19` when `ae2wtlib` loaded on `WCTMenu`).
- `PatternTerminalWidget` render/click gating to `EncodingMode::Crafting`.
- `CraftingTermMenuMixin`, `PatternEncodingTermMenuMixin`, and `MEStorageScreenMixin` state transitions (`currentRecipe` reset on `setItem`, `onServerDataSync`, `toggleTerminalStyle` offset dirty flag).
- Widget layout computation and hit-testing (selector button + popup row).
- Bounded binary wire codec round-trip & malformed-input rejection for `polyeng:select_recipe`.
- `SelectionStore` coexistence with `polymorph` (returns `None` when no explicit `polyeng` override is set), conflict validation, deterministic sorted refresh draining, and clear behavior.
- `/polyeng status` and `/polyeng list` formatters.

## Verified Horizon SDK Integration (`mod/src/lib.rs`)
- `registers_cleanly_on_fake_host`
- `commands_register_and_execute_status_select_clear` (`polyeng status`, `polyeng select minecraft:oak_planks`, `polyeng clear`)
- `command_mode_updates_pattern_terminal_state` (`polyeng mode processing`)
- `command_pick_and_list_use_recorded_conflicts` (`polyeng list`, `polyeng pick 1`, invalid recipe id rejection)
- `menu_closed_clears_transient_conflicts`
- `client_disconnecting_resets_overlay`
