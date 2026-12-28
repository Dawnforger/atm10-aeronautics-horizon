# Testing — Create Aeronautics: Delivery Required

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (9/9 passed, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (7/7 passed, 0 warnings) |
| 3 | Content build (`tools/build_content.py`, `ARR_USE_JAR`) | Content | PASS (5 blocks, 2 items, 5 loot tables, 6 recipes, `[[jar]]` client-only `assets/createdeliveryrequired` wired via `use-jar`) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`43074 bytes`, `native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, portable, `jar createdeliveryrequired 1.0.2 (2a19b78b3f6f): verified`, ARR audit clean) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | Deferred to orchestrator wave-level `native-build` (`tests/headless_spec.json` updated with all 5 blocks, `delivery_marker`, and `/cadr` command assertions) |

## Key Fixes Made During Port Verification
- Removed duplicate `namespaces = ["createdeliveryrequired"]` from `mod/horizon-mod.toml` (Horizon implicitly owns `id` and refuses duplicates, which blocked `use-jar`).
- Updated `mod/src/game.rs` to Horizon `0342a42` APIs (`ItemKey::id(host)`, `PermissionLevel::Gamemasters`), and fixed `source_is_admin` so console permission levels below `Gamemasters` are properly enforced.
- Replaced global `right_click_block` lookup in `mod/src/lib.rs` with scoped `BlockPart`s for all 5 blocks using `rules::facing_toward_yaw(event.context.yaw)` (matching upstream `HorizontalDirectionalBlock.getStateForPlacement`), `P2PLinkBlockPart::set_placed_by` auto-binding, `player_destroyed_block` cleanup, `DeliveryMarkerPart` mark/unmark zone toggle, `MonoclePart` tooltip tuple `(Text, u32::MAX)`, and `Command::op(..., 2)` for operator-only mutating `/cadr admin` commands.
- Added `/cadr admin fluids list`, `/cadr admin potions list`, and two-step `/cadr admin prices reset` -> `confirm` matching upstream `DeliveryZoneCommands`.
- Fixed `run_cadr_command` tests via `run_cadr_command_in_dim` (avoiding `Packages`-phase panic on `host.dimension()`) and expanded logic/FakeHost tests to cover all public rules functions with zero compiler warnings.
