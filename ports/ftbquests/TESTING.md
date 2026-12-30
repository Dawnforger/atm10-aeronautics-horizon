# Testing — FTB Quests (`ftbquests`)

- **Mode:** `native` (Horizon Nightly `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)
- **Asset policy:** `ARR_USE_JAR` (client-only `[[jar]]` layer with `take = ["assets/ftbquests", "assets/minecraft/atlases"]`; zero byte-identical upstream assets in `.hmod`, 57 zip entries audited)
- **Parity estimate:** ~54%
- **Built `.hmod`:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/ftbquests.hmod` (62,591 bytes, SHA-256 `39f492fbc4e14261109892cf643d30700da13d87a1a4ead8cb173b2c1f04b88b`, portable)
- **External jar check:** `ftbquests 2101.1.30 (4e38fe516700)` verified via `cargo-horizon-mod horizon-mod check` against CurseForge CDN (`https://mediafilez.forgecdn.net/files/8589/821/ftb-quests-neoforge-2101.1.30.jar`)

## Deep Audit Fixes Applied

1. **Block template & blockstate alignment (fixes silent fallback cubes on 8/9 blocks):**
   - `screen_1`, `screen_3`, `screen_5`, `screen_7`, `aux_task_screen`: switched template from `minecraft:iron_block` (empty schema) to `minecraft:white_glazed_terracotta` (exact `facing=north|east|south|west` match with upstream `[[jar]]` blockstates) with `push_reaction: "IMMOVEABLE"`.
   - `barrier`, `stage_barrier`: kept `minecraft:glass` (`IMMOVEABLE`, `occludes: false`, `hardness: -1.0`) and added clean-room `mod/assets/ftbquests/blockstates/{barrier,stage_barrier}.json` (`"" -> ftbquests:block/barrier`).
   - `detector`: kept `minecraft:stone` and added clean-room `mod/assets/ftbquests/blockstates/detector.json` (`"" -> ftbquests:block/detector`).
   - `loot_crate_opener`: `minecraft:oak_planks` already matches jar `"" -> ftbquests:block/loot_crate_opener`.
2. **Clean-room `assets/minecraft/atlases/blocks.json`:** Lists all 16 non-GUI block/item sprites referenced by FTB Quests models plus the upstream `tasks/` directory source.
3. **Stale asset cleanup:** Re-running `tools/build_content.py` removed leftover `mod/assets/ftbquests/items/banner.json` (not in upstream `ModBlocks`/`ModItems`).
4. **MC 26.4.1 data schemas:**
   - Fixed `recipe/book.json`: replaced unresolved `#c:stones` with vanilla `#minecraft:stone_crafting_materials`.
   - Fixed all 5 block loot tables (`loot_crate_opener`, `screen_1`, `screen_3`, `screen_5`, `screen_7`): integer `"rolls": 1`, removed `"bonus_rolls"`, singular pool-level `"condition": {"type": "minecraft:survives_explosion"}`, added `"random_sequence"`.
5. **All 8 upstream `ModDataComponents` registered:** Added `ftbquests:icon`, `ftbquests:entity_face`, `ftbquests:screen_pos`, `ftbquests:missing_item` alongside the existing 4.
6. **Interactive block parts & configuration commands:**
   - Added `use_item_on` / `use_without_item` to `LootCrateOpenerBePart` (buffers rolled crate drops up to 64 item types; empty-hand click retrieves/reports stored items), `TaskScreenBePart` / `AuxTaskScreenBePart` (binds tasks with `ftbquests:task_screen_configurator` only on actual task screens; empty-hand reports progress), `BarrierBePart`, `StageBarrierBePart`, and `DetectorBePart`.
   - Removed buggy `ConfiguratorItemPart::use_on` that bound arbitrary non-screen blocks.
   - Added `/ftbquests detector <x> <y> <z> <quest_object> <radius>`, `/ftbquests barrier <x> <y> <z> <quest_object>`, and `/ftbquests stage_barrier <x> <y> <z> <stage>` commands.
   - Fixed `server_tick` detector firing to notify players on quest completion.
7. **SNBT & progression logic fixes (`rules.rs`, `lib.rs`):**
   - Support MC 1.21+/26.4.1 `item: { id, count }` compound forms in item tasks, item rewards, and reward tables.
   - Parse `[I; x, y, z]` / list `position` and `size` for `LocationTask`, optional `stat_type` for `StatTask`, `custom_id`/`custom` for `CustomTask`/`CustomReward`, float `weight` in reward tables, and integer `table_id` fallback.
   - Wired `TeamData::check_game_stage` into `/ftbquests stage add` and `RewardKind::GameStage` claims.
   - Fixed `force_complete` to mark completed chapters and avoid prematurely completing multi-task quests when completing a single task; fixed `reset_progress` to unmark parent chapters.
   - Fixed `try_load_snbt_dir` to sort `.snbt` paths deterministically and replace (not merge into) the default starter book, reading `data.snbt` title if present.

## Latest Check Run (`bash ports/ftbquests/check.sh`)

1. **Pure-Rust logic tests (`tests/logic`):** `11 passed; 0 failed` (0 warnings)
   - `mod_id_and_hex_code_strings`
   - `block_and_item_registry_counts_match_jar`
   - `default_starter_structure_and_progression`
   - `dependency_requirements_and_min_required`
   - `repeatable_cooldown_and_auto_claim_rewards`
   - `locked_flag_blocks_progress_and_reset_clears_state`
   - `reward_table_deterministic_rolling_and_empty_cleanup`
   - `barriers_detector_opener_and_task_screen_geometry`
   - `snbt_parser_and_chapter_table_loader`
   - `snbt_modern_item_compounds_location_triples_stat_and_custom`
   - `single_task_force_complete_respects_other_required_tasks_and_gamestage_advances`
2. **FakeHost SDK tests (`mod`):** `9 passed; 0 failed` (0 warnings)
   - `registers_all_blocks_items_and_commands_on_fake_host`
   - `command_status_check_and_claim_all`
   - `mob_kill_advancement_dimension_and_stat_hooks_advance_quests`
   - `stages_flags_reset_and_empty_table_commands`
   - `non_ftbquests_command_returns_continue`
   - `component_types_registered`
   - `block_config_commands_and_stage_task_advancement`
   - `snbt_dir_replaces_default_starter_deterministically`
   - `reload_quests_missing_dir_keeps_starter`
3. **Content build (`tools/build_content.py`):** 9 blocks, 5 standalone items, 1 creative tab, 7 MC 26.4.1 recipes, 5 MC 26.4.1 loot tables, 5 tags (singular `block/`), 13 MC 26.4.1 `assets/ftbquests/items/*.json` pointers, 3 clean-room blockstate overrides, 1 `blocks.json` atlas (16 sprites + `tasks/`).
4. **Texture audit (`scaffold/texture_audit.py ftbquests`):** `tex=100% ok=True blk=9/9 itm=13/13 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`
5. **Pack & check (`cargo-horizon-mod build` + `check`):** Built portable `ftbquests.hmod` (62,591 B), verified external `[[jar]]` hash, zero ARR byte-identical leaks across all 57 zip entries.

## Headless Live Test (`tests/headless_spec.json`)

Status: `pending_verification` (submitted to `@verifier` for `wave_verify.py` + `visual_block_check.py`).

Covers (idempotent, open-air `y=100`):
- `give` + `assert_inventory` for `book`, `task_screen_configurator`, `missing_item`, `custom_icon`.
- `setblock` + `assert_block` for all **9** blocks (`barrier`, `stage_barrier`, `detector`, `loot_crate_opener`, `screen_1`, `screen_3`, `screen_5`, `screen_7`, `aux_task_screen`).
- `loot give @p mine` + `assert_inventory` for all **5** loot-table blocks (`loot_crate_opener`, `screen_1`, `screen_3`, `screen_5`, `screen_7`).
- Commands: `status`, `open_book 0000000000003001`, `check 0000000000004001`, `claim_all`, `stage add/list/remove`, `detector`, `barrier`, `stage_barrier`, `crate starter` + `assert_inventory` for `ftbquests:lootcrate`.
- Forbidden log patterns: `failed to load mod.*ftbquests`, `panicked at.*ftbquests`, `Part is attached twice`, `recipes: invalid ingredient`, `invalid data file`, `using the missing texture for ftbquests:`.

## Known Gaps

- Full client GUI editor/viewer, themes, toasts, images, and edit history (126+ Java `client.gui` classes) replaced by chat/command quest book interface.
- Per-player team state only; multi-player shared teams require `ftbteams` cross-mod bridge and custom networking payloads (69 `net` classes).
- Per-player barrier/stage_barrier collision, camo rendering, teleport data, Task Screen 3D HUD rendering & aux multiblock placement/break propagation not yet wired.
- `LootCrateOpener` hopper/container I/O and `copy_components` loot functions for `ftbquests:loot_crate_items` / `ftbquests:task_screen_saved` omitted (MC 26.4.1 self-drop loot tables used).
- External/polling integrations pending: `EnergyTask`, `FluidTask`, `CurrencyReward`, `CustomTask`/`CustomReward`, `ObservationTask`, `BiomeTask`, `StructureTask`, `LocationTask` live polling.
- Team progress persistence across server restarts (`world_save_start` disk serialization) and `export/import_reward_table_to_chest` / `generate_chapter` / `cleanup_stale_translations` commands pending.
- Horizon `0342a42`'s `FakeHost` leaves `BackendMut::player_tell` unimplemented (`game::tell` routes to `FakeCommands::feedback` under `#[cfg(test)]`).
- `KeyMappingMixin` and `ServerGamePacketListenerImplMixin` skipped (Horizon uses typed hooks, no Mixin bytecode).
