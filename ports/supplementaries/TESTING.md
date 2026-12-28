# Testing — Supplementaries

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (12/12 passed, 0 failed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (6/6 passed, 0 failed) |
| 3 | Content generator (`tools/build_content.py`) | Content | PASS (60 blocks, 18 items, 66 recipes, 59 loot tables, 78 item stubs; ARR_USE_JAR clean-room verified) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/supplementaries.hmod`, 119,075 bytes, SHA-256 `4f07f77a2167041ca3988080af728109bc7b4b46953744f082f020828956948f`, `[[jar]]` verified, `libsupplementaries.so` built) |
| 5 | ARR / namespace / sound / dev-dep audit | Policy | PASS (0 upstream assets in `.hmod`, only `supplementaries` data namespace, all block sounds are valid vanilla block IDs, `features = ["testing"]` only in `[dev-dependencies]`) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending wave-level `native-build` (`tests/headless_spec.json` updated with `info`, `hourglass`, `globe newseed`, `flute`, `clock`, `give`, and `setblock` checks for `hourglass`, `spring_launcher`, `sconce`, `rope`, `crank`, `redstone_illuminator`) |

## Key Verification Details
- Exact constants checked against `supplementaries-1.21.1-4.0.2-neoforge.jar` bytecode (`javap`) and JSON entries:
  - Fixed `read_clock` comparator formula to `clamp(day_ticks / 1500, 0, 15)` matching `ClockBlockTile.java` (previously `/ 1600`).
  - Replaced placeholder flute song list with all **36 real** songs from `data/supplementaries/flute_songs/*.json`.
  - Verified all 12 `data/supplementaries/hourglass_dusts/*.json` entries and durations/light levels.
  - Verified `RedstoneIlluminatorBlock`, `CrankBlock`, `WindVaneBlock`, `BambooSpikesBlockTile`, `SpeakerBlockTile`, `CommonConfigs$Redstone`, and `CommonConfigs$Tools`.
- Fixed scaffold compilation errors: added `#[mod_api::horizon_part]` to all `BlockPart`, `BlockEntityPart`, and `ItemPart` impls; updated `game.rs` to Horizon `0342a42` APIs (`item.id(host)`, `host.messages().broadcast`, `host.block_state_string`, `level.day_time(host)`, `level.best_neighbor_signal`, `level.is_raining`/`is_thundering`, `entity.position`/`is_crouching`); fixed duplicate `next_globe_seed` call in `globe newseed`; removed free 8-rope spool shortcut in `PulleyPart`; made `HourglassPart`/`ClockPart`/`LockPart`/`CrankPart`/`SconceLeverPart`/`EndermanHeadPart` dimension-safe.
