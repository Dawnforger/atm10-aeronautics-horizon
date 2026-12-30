# Testing — Create: Coasters Simulated (`simulatedcoasters`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **10 passed, 0 failed** (0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **7 passed, 0 failed** (0 warnings) |
| 3 | Content build (`tools/build_content.py`) | Assets/Data | **OK** — 5 blocks, 6 items, 4 MC 26.4.1 loot tables, 5 recipes (vanilla fallback + flattened `red_balloon`), 87 clean assets, `NOTICE` synced to `mod/NOTICE` |
| 4 | `cargo-horizon-mod build` + `check` | Package | **OK** — `dist/simulatedcoasters.hmod` (128,962 bytes, 118 entries, `NOTICE` bundled, portable nightly, SHA-256 `e12fd2c51d0c90126cc5352705c69368a35e2e12aa701b5fda23f9686973aacd`) |
| 5 | `texture_audit.py` | Static | **OK** — `tex=100% ok=True blk=5/5 itm=6/6 furn=0 fb=0 ldr=0(up:8) mtex=0 arr=0` |
| 6 | Headless `horizon-client --headless --control` smoke | Live | `pending_reverification` (`tests/headless_spec.json` expanded to open-air `y=100` over `y=99` stone floor, all 5 declared blocks, 4× `loot give @p mine` + `assert_inventory`, full command suite, idempotent `clear` start/end) |

## Deep Audit Fixes Applied
- **License & `NOTICE`**: Confirmed `MIT` in `META-INF/neoforge.mods.toml` (no standalone upstream `LICENSE` in jar); synced `NOTICE` into `mod/NOTICE` so it is bundled at `.hmod` root (`530` B).
- **MC 26.4.1 loot table schema**: Converted all 4 block loot tables (`coaster_anchorpoint`, `coaster_cart`, `red_balloon`, `rivet`) from 1.21.1 (`bonus_rolls: 0.0`, float `rolls: 1.0`, plural `conditions`) to MC 26.4.1 (int `rolls: 1`, no `bonus_rolls`, singular `condition: {"type": "minecraft:survives_explosion"}`, `random_sequence`).
- **Model & asset hygiene**: Patched upstream Blockbench `#missing` faces in `coaster_anchorpoint_shaft.json` (`-> "#3"`) and `coaster_cart_bottom.json` (`-> "#4"`); skipped 2 stray PNGs inside `models/block/track/coaster_track/`.
- **Block property & default-state parity**: Verified against `javap -c -p`: removed `requires_tool: true` from `coaster_anchorpoint` (only `rivet` calls `requiresCorrectToolForDrops()`), added explicit string-valued `default_state` matching `registerDefaultState` on all 4 stateful blocks.
- **Runtime bugfixes & parity (`mod/src/{rules,lib}.rs`)**:
  - Removed duplicate `"minecraft:iron_chain"` match arm in `CoasterCartPart::use_item_on`.
  - Fixed self-deadlocking double `state.net.lock()` in `cart link` command (caught by new FakeHost test).
  - Upgraded balloon cascade queue to per-dimension `DimensionCascadeQueue`, matching upstream `BalloonCascadePop$Pending`.
  - Added `on_destroyed_by_player` cleanup on all 4 interactive blocks (`coaster_anchorpoint`, `rivet`, `red_balloon`, `coaster_cart`) + stale player selection pruning.
  - Added `build_creative_mode_tab_contents` adding the 5 craftable items to `minecraft:functional_blocks`.
  - Added commands: `clear`, `anchor link/unlink/dye`, `cart link/unlink`, `chainlift step`, `rivet get` (`run_command_with_dim` respects `/execute in <dim>`).
