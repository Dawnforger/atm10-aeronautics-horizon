# Testing — Create Aeronautics (`aeronautics_bundled`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (9/9 passed, 0 failed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (4/4 passed, 0 failed) |
| 3 | Content generator (`tools/build_content.py`) | Content | PASS (`blocks=141 items=17 textures=158 loot_tables=137 recipes_kept=37 recipes_skipped=87 tags=25`) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`aeronautics_bundled.hmod`, 363,129 bytes, SHA-256 `60aa9edf7053b45efb99d9460cb216a986e377740930a70ea9226db0614f12c3`) |
| 5 | ARR / data hygiene audit on `.hmod` | Audit | PASS (0 upstream asset byte collisions, 0 invalid block sounds, 0 `neoforge:conditions`/`create:`/`sable:` recipe leaks, 0 unconverted `block_state_property` loot tables, namespaces `aeronautics`, `offroad`, `simulated`) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending wave-level `horizon-launcher native-build` (spec ready in `tests/headless_spec.json`) |

## Key Fixes Applied
- `mod/src/game.rs`: replaced nonexistent `host.block_id`/`host.item_id` with cached `OnceLock<Names>` table populated from `host.block_keys()`/`block.id(host)` and `host.item_keys()`/`item.id(host)`.
- `mod/src/lib.rs`:
  - `SignalPart::block_signal` uses `event.dimension.key().id()` (instead of nonexistent `level.dimension_id()`).
  - `right_click_block` uses `p.entity().is_shift_key_down(&*host)`.
  - `right_click_item` (`PHYSICS_STAFF`) uses `game::block_name`.
  - Added interactive right-click telemetry/tuning for remaining 6 signal blocks (`velocity_sensor`, `gimbal_sensor`, `optical_sensor`, `laser_sensor`, `redstone_accumulator`, `redstone_inductor`).
  - Updated `aero catalog` count to match actual upstream `SimItems` (17 standalone items: removed sub-model entries `plunger_tether` and `tether_spool`).
  - Fixed unit tests for Horizon 0342a42 `CommandSource::Console { permission }`, `CommandInvocation::new`, `CommandArgument::new`, and `Identifier::parse`; added `sensor_blocks_and_virtual_contraption_tick_cleanly`.
- `tools/build_content.py`:
  - Fixed Horizon 26.4.1 block property key `"light_level"` → `"light"`.
  - Removed non-item OBJ sub-model entries `plunger_tether` and `tether_spool` from `EXTRA_ITEMS["simulated"]` (verified via `javap` on `SimItems.class`).
- `mod/src/rules.rs`: updated `TOTAL_STANDALONE_ITEMS` from `19` to `17`.
- `tests/logic/src/lib.rs`: added `#![allow(dead_code)]` with comment explaining direct module sharing with `mod/src/`.

## Verified Upstream Audit
- `UPSTREAM-LICENSE.md`: `assets/` is All Rights Reserved (zero bytes copied); code and `data/` are MIT.
- Exact bundled block counts verified against nested jar `blockstates/`: `aeronautics` (43), `offroad` (3), `simulated` (95) = 141 blocks.
- Exact standalone items verified via `javap` on `AeroItems`, `OffroadItems`, `SimItems` (plus `levitite_blend_bucket`; `simulated:spring` is block-backed): `aeronautics` (4), `offroad` (4), `simulated` (9) = 17 standalone items.
- Every `"sounds"` field in `data/*/horizon/block/*.json` is a valid vanilla block ID (`iron_block`, `white_wool`, `amethyst_block`, `oak_planks`, `honey_block`, `copper_block`).
- `features = ["testing"]` is present ONLY in `[dev-dependencies]` of `mod/Cargo.toml`.
- All 9 `/aero` commands use `<name:integer>` / `<name:id>` typed parameter syntax.

## Commands
```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/aeronautics_bundled/check.sh
```
