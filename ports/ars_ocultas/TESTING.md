# Testing — Ars Ocultas (`ars_ocultas`)

Asset policy: **`ARR_USE_JAR`** (zero upstream textures, models, sounds, or lang files copied into `mod/` or `.hmod`; local jar `ars_ocultas-1.21.1-2.6.2.jar` wired via `[[jar]]` taking only `assets/ars_ocultas`).

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS — 11 passed, 0 failed, 0 warnings |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS — 4 passed, 0 failed, 0 warnings |
| 3 | Content build (`tools/build_content.py`) | Content | PASS — `block=1, menu=1, item_def=1, loot=1, tag=2, recipe=5`, `[[jar]]` verified |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS — `ars_ocultas.hmod` (34,448 bytes, SHA-256 `f493310703f87ae3ddf92b6ccb2eff7286f8ef5fc3e5fad2e3d61958cc703c17`, `jar ars_ocultas 2.6.2 (4a673096a2d0): verified`, portable) |
| 5 | Headless `horizon-client --headless --control` smoke (`tests/headless_spec.json`) | Live | pending (awaiting orchestrator wave-level `native-build`) |

## Verified Fixes During Port
- Fixed all Horizon `0342a42` SDK API mismatches in `mod/src/game.rs` and `mod/src/lib.rs`:
  - `BlockKey::id(host)` / `ItemKey::id(host)` instead of `host.block_key_id` / `host.item_key_id`.
  - `level.game_time(host)` instead of `host.level_game_time(level)`.
  - `host.block_entity(level, pos)?.data(host)` instead of `level.block_entity_nbt`.
  - `event.click.dimension.key().id()` instead of `event.click.dimension.name()`.
  - `JavaString::to_string_lossy()` and `stack.components()?.as_nbt().get(...)`.
  - `MenuSlotRulesEvent::max_stack` cast to `u32`.
  - `RunModCommandEvent::command` parsed via `CommandInvocation` (`literals` + `CommandArgumentValue::Boolean`) and feedback sent with `Text::literal`.
- Removed leading `/` from `COMMANDS` (so players type `/ars_ocultas ...` instead of `//ars_ocultas ...`) and used typed `<enabled:boolean>`.
- Switched `estimate_nearby_source` and `find_nearby_mob_jar` from scanning 5,733 positions to `level.block_entities(host, min, max)` sorted by Manhattan distance.
- Fixed `SpiritFilterHandler` to resolve the player's actual dimension instead of storing `player.uuid()` as the dimension key.
- Wired live entity-type tag lookup (`ars_nouveau:jar_release_blacklist`, `ars_nouveau:jar_blacklist`, `ars_nouveau:jar_whitelist`, `occultism:soul_gem_deny_list` / `occultism:deny_list_soul_gem`, `occultism:trinity_gem_deny_list` / `occultism:deny_list_trinity_gem`) into `use_item_on_block`.
- Preserved clean-room fix for upstream `EventHandler.playerRightClick` missing `return;` on blacklisted entity placement.

## Re-run Verification
```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/ars_ocultas/check.sh
```
