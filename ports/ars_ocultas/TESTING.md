# Testing — Ars Ocultas (`ars_ocultas`)

Asset policy: **`ARR_USE_JAR`** (zero upstream textures, models, sounds, or lang files copied into `mod/` or `.hmod`; local jar `ars_ocultas-1.21.1-2.6.2.jar` wired via `[[jar]]` taking only `assets/ars_ocultas`).

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS — 13 passed, 0 failed, 0 warnings |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS — 6 passed, 0 failed, 0 warnings |
| 3 | Content build (`tools/build_content.py`) | Content | PASS — `block=1, menu=1, item_def=1, loot=1, tag=2, recipe=5` + clean-room `assets/minecraft/atlases/blocks.json`, `[[jar]]` verified |
| 4 | Texture audit (`scaffold/texture_audit.py ars_ocultas`) | Audit | PASS — `tex=100% ok=True blk=1/1 itm=1/1 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS — `ars_ocultas.hmod` (35,141 bytes, 20 entries, SHA-256 `92ea0734ddcaa5b3bc6147460420917126d0f027c8615b21cbb3332814c7687e`, `jar ars_ocultas 2.6.2 (4a673096a2d0): verified`, portable) |
| 6 | Headless `horizon-client --headless --control` smoke (`tests/headless_spec.json`) | Live | pending visual re-check via `@verifier` (prior run passed 29/29 in 7.29s, 0 `log_errors`) |

## Verified Fixes During Wave 4 Audit
- Added clean-room block model override `mod/assets/ars_ocultas/models/block/altar.json` (in `tools/build_content.py`) using `"parent": "minecraft:block/cube_bottom_top"` (verified present in Horizon `0342a42` 26.4.1 resources) with `top: ars_ocultas:block/altar_top`, `bottom`/`side: ars_ocultas:block/altar_side` because the jar's `minecraft:block/cube_top` parent is absent from Horizon `0342a42`.
- Fixed MC 1.21.1 -> Horizon 26.4.1 loot table schema bug in `data/ars_ocultas/loot_table/blocks/altar.json` (in `tools/build_content.py`): integer `"rolls": 1`, removed `"bonus_rolls"`, pool-level singular `"condition": {"type": "minecraft:survives_explosion"}`.
- Added clean-room `assets/minecraft/atlases/blocks.json` registering `ars_ocultas:block/altar_side` and `ars_ocultas:block/altar_top` referenced by the jar's `block/altar.json` model.
- Fixed premature fragile soul gem glass-break sound in `mod/src/lib.rs`: do not play `minecraft:block.glass.break` when `PlaceIntoJar` is rejected with `InteractionResult::Fail` awaiting Ars Nouveau's `MobJarTile` API.
- Made `/ars_ocultas altar` output deterministic by sorting recorded altar snapshots by block position.
- Verified upstream bytecode (`javap -p -c`) across `AltarBlock`, `AltarBlockEntity`, `AltarMenu`, `AltarScreen`, `EventHandler`, `SpiritJarBehaviour`, `MessageSpiritSetFilter`, `BlockRegistrar`, `IntegrationRegistrar`, `FamiliarLibrary`, `FamiliarDragonHolder`, `BlockTagsProvider`, and `ItemTagsProvider`:
  - Confirmed 1 block, 1 item, 1 block entity, 1 menu (27 single-stack slots), 0 glyphs, 0 registered familiars (`FamiliarDragon` is dead code), 0 custom sounds, 5 cross-mod recipes, 2 block tags, 1 loot table, 0 advancements, 4 spirit jar behaviours, 1 custom payload.
  - Confirmed all constants match upstream bytecode (`COST=5000`, `CONTAINER_SIZE=27`, `SLOT_SIZE=1`, `interval=300t`, `above(3)` + `withinManhattan(10,6,10)`, `source_radius=10`, spirit pickup `40t` + `inflate(3.0)`, fragile shatter pitch `1.0 + 0.5 * rand`).
- Expanded `tests/logic/` (11 -> 13 tests) for `SpiritFilterPacket` trailing bytes / negative coords, `jar_release_blacklist` + `jar_whitelist` interaction, `Fragile` deny-list bypass, `Standard` vs `trinity_gem_deny_list`, invalid boolean command args, and recipe catalog ID validity.
- Expanded `FakeHost` SDK tests (4 -> 6 tests) for deterministic altar sorting & dimension isolation, cross-dimension spirit filter isolation, and `Hooks::run_mod_command` coverage for `config place`, `recipes`, and foreign command passthrough (`Flow::Continue`).
- Upgraded `tests/headless_spec.json` to open-air `y=100`, added `config` round-trip, `assert_block`, `assert_inventory`, `loot give @s mine 0 100 0 minecraft:iron_pickaxe`, and strict `forbidden_log_patterns` (`recipes: invalid ingredient`, `invalid data file.*ars_ocultas`, `using the missing texture for ars_ocultas:`, `both use the namespace`).

## Re-run Verification
```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/ars_ocultas/check.sh
```
