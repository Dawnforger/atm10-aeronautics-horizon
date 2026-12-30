# Testing — Shiny!

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (15/15) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (15/15) |
| 3 | Clean-room content build (`tools/build_content.py`) | Content | PASS (1 data map, 5 item declarations, 5 procedural PNGs, 5 item defs/models, 6 `en_us` keys matching upstream `"Bucket of Shiny <Mob>"`; 0 upstream ARR files copied) |
| 4 | Texture audit (`scaffold/texture_audit.py shiny`) | Assets | PASS (`tex=100% ok=True blk=0/0 itm=5/5 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + project `check` | Package | PASS (`dist/shiny.hmod`, 34,459 bytes, 30 entries incl. `NOTICE`, SHA-256 `b509b3f2afc70fcf78e3fb5f8c868a534f0aba75047778282a86f18fbaa337d9`, `libshiny.so` built cleanly, 416 API items, portable). Note: `cargo-horizon-mod check <file>` offline fails to locate the ARR jar by SHA-512 in its cache; project-level check passed. |
| 6 | Headless `horizon-client --headless --control` smoke | Live | Pending `@verifier` re-run (`tests/headless_spec.json` expanded to 27 steps + 5 forbidden log patterns) |

## Audit Fixes Applied (Wave 4 Deep Audit)

1. **`<kind:id>` command arg fix (`mod/src/game.rs`, `mod/src/lib.rs`):** `shiny spawn <kind:id>` now accepts both `CommandArgumentValue::Id` and `CommandArgumentValue::String` (previously only `String`).
2. **Ender Dragon double-roll fix (`mod/src/rules.rs`, `mod/src/lib.rs`):** `finalize_spawn` now skips `minecraft:ender_dragon` (`should_skip_finalize_spawn`), because `UnspawnedMobEdits` answers `Unsupported` for ender dragon and `entity_join_level` already performs the single 5% roll matching upstream `onDragonSpawn`.
3. **Armor Stand join roll (`mod/src/rules.rs`, `mod/src/lib.rs`):** `entity_join_level` now rolls `minecraft:armor_stand` via `should_roll_on_join`, matching upstream `EventHandler.onEntitySpawn` where non-`Mob` `LivingEntity` bypasses `Mob.getSpawnType()`.
4. **Breeding base chance (`mod/src/rules.rs`, `mod/src/lib.rs`):** Added `effective_breeding_shiny_chance` so two normal parents also roll at `effective_chance(&kind)` (matching upstream `onEntitySpawn` allowing `BREEDING` when Horizon skips `finalize_spawn` for breeding), while 1 shiny parent = 50% and 2 shiny parents = 100%.
5. **Conversion rename fix (`mod/src/rules.rs`, `mod/src/game.rs`):** `mark_shiny` now updates auto-generated `"Shiny <OldMob>"` names (e.g. `Shiny Zombie` → `Shiny Drowned`) on conversion while preserving player-given custom names.
6. **Creative tab parity (`mod/src/lib.rs`):** Implemented `Hooks::build_creative_mode_tab_contents` adding all 5 shiny bucket items to `minecraft:tools_and_utilities` (matching upstream `ClientEvents.buildContents`).
7. **Lang key parity (`tools/build_content.py`):** Corrected the 5 bucket names from `"Shiny Bucket of <Mob>"` to exact upstream `"Bucket of Shiny <Mob>"`.
8. **O(1) item lookup (`mod/src/game.rs`):** `item_key` now calls `host.item_key(&ident)` directly instead of scanning `host.item_keys()`.
9. **Command feedback & `NOTICE`:** Added explicit `"Missing <target:entity>."` replies for `shiny mark/clear/check`, guarded `shiny_seen` increment on `mark_shiny`, and bundled `mod/NOTICE` at the `.hmod` root.

## Verified Upstream Parity

- **82 eligible entities:** Verified via `javap` on `ModEntities` that all 81 registered entities + `minecraft:ender_dragon` match `rules::SHINY_ENTITY_IDS` exactly.
- **75 loot tables & 25 entity_type tags:** All 75 `data/shiny/loot_tables/entities/shiny_*.json` contain only `minecraft:` items/tags (56 unique refs, 0 shiny/custom refs); all 25 `data/minecraft/tags/entity_type(s)/*.json` contain only `shiny:*` refs.
- **5 bucket items & 5 conversions:** Exact match with `ModItems` and the `Shiny*` entity subclasses.

## What Is Tested

- **Logic (`tests/logic/src/lib.rs`, 15 tests):** All constants, 82-entity sorted roster & round-trips, 5 buckets, 5 conversions, spawn reason gating, data-map precedence & clamping, basis points, breeding inheritance + base roll, `should_skip_finalize_spawn`/`should_roll_on_join`, `should_update_shiny_name`, canonicalization edge cases, deterministic RNG, and animated shimmer tint.
- **SDK / `FakeHost` (`mod/src/lib.rs`, 15 tests):** Registration, `SpawnChanceMap` decoding, command registration & usages, `data_map_types`, console commands (`status`, `list`, `chance` query/set/invalid), `command_id_arg` (`Id`/`String`/other), `shiny spawn` with `Id` arg and ineligible rejection, missing-target replies for `mark/clear/check`, `entity_join_level` `loaded_from_disk`, `living_conversion_post` missing source, `build_creative_mode_tab_contents` tab filtering, `entity_interact` empty/non-bucketable ignore, spawn reason mapping, and `adjacent_spawn_pos`.
- **Headless spec (`tests/headless_spec.json`, 27 steps):** Exercises `shiny status`, `shiny list`, `shiny chance` query/set(10000)/invalid(99999)/restore(20), all 5 `give @p shiny:shiny_*_bucket 1` asserting exact `"Bucket of Shiny <Mob>"` names, `shiny spawn minecraft:pig` (`Shiny Pig`), `shiny spawn minecraft:boat` (`not shiny-eligible`), and forbids `failed to load mod.*shiny`, `panicked at.*shiny`, `recipes: invalid ingredient.*shiny`, `invalid data file.*shiny`, and `using the missing texture for shiny:`.
