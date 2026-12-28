# Testing — The Aether (`aether`)

- **Horizon Pin:** `nightly-2026-12-25-0342a42` (`0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)
- **Mode:** `native` | **Asset Policy:** `ARR_USE_JAR`
- **Package:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/aether.hmod` (347 entries, 0 files under `assets/`, 0 foreign data namespaces)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS (15/15)** — catalog (131 blocks, 165 items, real block sound IDs), Zanite scaling formula, tool tiers & armor materials, Life Shards, block conversions & ultracold bans, weapon effects, 4×5 portal frame validation & destinations, Altar/Freezer/Incubator exact burn/process timing, deterministic Skylands worldgen, Aether time & Sun Altar whitelist, dungeon specs |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **PASS (6/6)** — `testing::with_mods` registration, `Hooks::blocks` (131 blocks, `frosted_ice` itemless) & `Hooks::items` (165 items), command registration & typed placeholders, time/eternal_day/whitelist command handlers, `tick_world` eternal day gating, machine ticking + portal cooldown |
| 3 | Data normalization (`tools/build_content.py`) | Content | **PASS** — 194 vanilla recipes normalized (174 custom/conditional skipped), 11 `aether` item tags, 130 block loot tables converted (`0` `neoforge:conditions`, `0` `block_state_property` including nested `functions[].conditions[]`, `0` dangling `#c:` tags, `0` custom `aether:*` loot functions) |
| 4 | `cargo-horizon-mod build` + `check` | Package | **PASS** — `aether.hmod` + `libaether.so` (`Nightly compatibility: portable`), `jar aether 1.5.10 (4b004daed6d0): verified` |
| 5 | Headless `horizon-client --headless --control` smoke | Live | **pending** — awaiting orchestrator wave-level `horizon-launcher native-build` (`tests/headless_spec.json` updated with 12 live commands/assertions) |

## Key Fixes Applied This Session
1. Fixed fuel off-by-one bug in `mod/src/machines.rs` (`!was_lit` check so a 500-tick fuel burns for exactly 500 ticks, fixing Incubator hatching with 2 Ambrosium Torches).
2. Marked `frosted_ice` as `blk_no_item` in `mod/src/catalog.rs` (matching upstream jar where `frosted_ice` has no item model).
3. Ported `mod/src/game.rs` and `mod/src/lib.rs` to exact Horizon `0342a42` SDK APIs (`BlockKey`/`ItemKey::id(host)`, `LevelDimension::key().id()`, `CommandSource` enum, `CommandArgumentValue`, `host.commands().feedback(...)`, `ENTITY_ITEMS` transaction handler, `ServerTickPhase::ServerTickEnd`, `host.entity(...)`, `SkylandsBlocks`).
4. Implemented live Horizon hooks beyond stubs:
   - `AercloudPart::entity_inside`: `EntityWrite::ResetFallDistance` on all clouds + upward launch (`2.0` Blue, `0.65` Golden).
   - `WeaponPart::hurt_enemy` + `living_incoming_damage`: Flaming Sword burn, Lightning Sword strike, Candy Cane Sword gold nugget drop, Holy Sword (+15 vs undead), Pig Slayer (+10 vs pigs/phygs).
   - `player_tick_post`: Aether portal stepping with cooldown, sky-fall return to Overworld (`y < 0` → `y = 256`), trapped dungeon block spawning.
   - `sky_environment`: eternal day sky time lock & clear weather in `aether:the_aether`.
5. Deep-converted slab loot tables (`functions[].conditions[]`: `block_state_property` → `match_block`), mapped `#c:tools/shear` → `minecraft:shears` and `#c:dusts/glowstone` → `minecraft:glowstone_dust`, and stripped custom `aether:double_drops`/`aether:spawn_tnt`/`aether:spawn_xp` loot functions.
6. Updated `mod/horizon-mod.toml` `[[jar]]` to the official Modrinth `aether` `1.5.10` SHA-512 (`4b004daed6d0...`, matching `ported_from.url` and byte-size `40,223,909`), enabling `cargo-horizon-mod check` to verify cleanly.

## Note on Local Jar Hash
The local ATM10A jar (`aether-1.21.1-1.5.10-neoforge.jar`, 40,223,909 bytes) is the CurseForge build (`6265af9d4bb6...`), while Modrinth hosts the same-size `1.21.1-1.5.10-neoforge` build (`4b004daed6d0...`). Both are 40,223,909 bytes. `horizon-mod.toml` pins the Modrinth hash so `cargo-horizon-mod check` verifies upstream automatically.
