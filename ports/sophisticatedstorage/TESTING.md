# Testing — Sophisticated Storage (`sophisticatedstorage`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (14/14) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (8/8) |
| 3 | Clean-room content build (`tools/build_content.py`) | Content | PASS (59 blocks, 79 standalone items, 120 recipes, 59 loot tables, 1 creative tab, 11 tags) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`150048 bytes`, portable nightly compat, `jar sophisticatedstorage 1.6.10 (ece1736fea39): verified`, 0 ARR assets in `.hmod`) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | Deferred to orchestrator wave-level `native-build` (`tests/headless_spec.json` ready with 15 real mod assertions) |

## Verification Commands Run

- `bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/sophisticatedstorage/check.sh` -> exit 0
- `.hmod` ARR audit: `assets/` / media entries count = `0`
- Block `sounds` audit: no invalid sound-group names (`minecraft:wood`/`metal`/`wool`/`grass`)
- Source jar reconciliation: `blocks diff = []`, `standalone items diff = []` (59/59 blocks, 79/79 standalone items)

## Notes & Known Gaps

- Asset policy is **`ARR_USE_JAR`**: zero upstream textures, models, sounds, or lang files are copied into `mod/assets/` or `.hmod`. Client-side assets layer through `[[jar]]` (`take = ["assets/sophisticatedstorage", "assets/minecraft/atlases"]`) pinned to Modrinth `1.21.1-1.6.10.2206` (`ece1736fea39`, 1,933,124 bytes; ATM10A's CurseForge jar `d14fc85b37ad` is 1,933,125 bytes and not indexed by Modrinth SHA-512 lookup).
- Exact config constants pulled from `sophisticatedstorage-1.21.1-1.6.10.2206.jar` bytecode:
  - Inventory slots: Wood `27` (1u), Copper `45` (1u), Iron `54` (2u), Gold `81` (3u), Diamond `108` (4u), Netherite `132` (5u, fireproof).
  - Limited Barrels I–IV base multipliers across tiers: `32/53/64/96/128/160`, `16/27/32/48/64/80`, `10/17/20/30/40/50`, `8/13/16/24/32/40`.
  - `controllerRange = 15` (bounds `4..=64`).
  - `hopperUpgrade`: `8` ticks, `1` item, `2` filter slots; `advancedHopperUpgrade`: `2` ticks, `4` items, `4` filter slots.
  - `packing_tape`: `8` uses; `super_packing_tape`: `32` uses.
  - Stack upgrades: `×2, ×3, ×4, ×8, ×16, ×32, ×33,554,431 (Omega)`; downgrades: `÷8, ÷16, ÷32`.
  - `StorageToolItem$Mode`: all 7 modes (`LINK`, `LOCK`, `COUNT_DISPLAY`, `LOCK_DISPLAY`, `TIER_DISPLAY`, `UPGRADES_DISPLAY`, `FILL_LEVEL_DISPLAY`).
- Hard Horizon 0342a42 API gaps are listed honestly in `STATUS.json["gaps"]` (no `sophisticatedcore` GUI upgrades, no custom BER/tinted wood models, paged 9×6 menus for >54 slots, virtual NBT bulk storage for limited barrels, BFS controller scan instead of multi-block `IItemHandler` proxy).
