# Testing — Railcraft Reborn

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (13/13 passed, 0 failed, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (5/5 passed, 0 failed, 0 warnings) |
| 3 | Clean-room registry build (`tools/build_content.py`) | Content | PASS (97 blocks, 71 items, 1 creative tab; all IDs verified against upstream jar; 0 upstream assets copied; `cooking_fuel` & `crafting_remainder` applied) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/railcraft.hmod`, 79,879 bytes, SHA-256 `bf4af199547f50f720711c552ac05c5ad93613f8d4d2a48d144df6f7da80ed9c`, `[[jar]]` SHA-512 verified, portable nightly) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending wave-level `native-build` (`tests/headless_spec.json` updated with 30 tracks, `railcraft recipes`, `crusher`, `steam_oven`) |

## Key Fixes Applied
- Removed nonexistent `railcraft:iron_track` (vanilla `minecraft:rail` is the base iron track in Railcraft Reborn 1.21.1) and replaced with 11 real upstream tracks (`iron_activator_track`, `iron_coupler_track`, `iron_disembarking_track`, `iron_embarking_track`, `iron_dumping_track`, `iron_gated_track`, `iron_locomotive_track`, `iron_routing_track`, `elevator_track`, `force_track`, `high_speed_electric_track`) — total 30 `TRACK_SPECS`.
- Added automated ID verification in `tools/build_content.py` against `assets/railcraft/blockstates/*.json` and `assets/railcraft/models/item/*.json` in the source jar.
- Fixed Horizon 0342a42 API bindings: `BlockEntityPart: BlockPart` dual-trait impls (registered ONLY via `r.block_entity_part`), `LevelSide::Server|Client`, `BlockKey::id(host)`, `CommandInvocation::new` / `CommandArgument::new`, and `ServerTickPhase::ServerTickEnd { world_running }`.
- Wired real adjacent redstone source detection (`minecraft:redstone_block`, lit torches, powered levers/buttons/rails, non-zero redstone wire, plus active Railcraft detectors/signals) into `TrackPart::rail_direction`.
- Added `CrusherPart` and `SteamOvenPart` (`javap`-verified `STEAM_PER_STEP=500`, `TOTAL_COOK_TIME=256`, `ITEMS_SMELTED=9`), expanded `BLAST_RECIPES` to 25 upstream entries, and added 7 core `CRUSHER_RECIPES` plus `railcraft recipes` command.
- Added exact Horizon 26.4.1 `minecraft:cooking_fuel` components for `coal_coke` (3200), `coal_coke_block` (32000), and `creosote_bucket` (800 + `crafting_remainder: "minecraft:bucket"`), plus `max_damage: 500` on steel tools.

## ARR Compliance Audit
- `mod/assets/`: empty (0 files)
- `dist/railcraft.hmod` `assets/` entries: **0**
- `dist/railcraft.hmod` `data/` namespaces: **`["railcraft"]`** only
- `horizon-mod.toml` `[[jar]]` layer: `railcraft 1.2.16` (`take = ["assets/railcraft"]`), SHA-512 verified
- `features = ["testing"]`: `[dev-dependencies]` only
- Sound block IDs in `data/railcraft/horizon/block/*.json`: all valid vanilla block IDs (0 sound-group names)
