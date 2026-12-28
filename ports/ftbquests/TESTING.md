# Testing — FTB Quests (`ftbquests`)

- **Mode:** `native` (Horizon Nightly `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)
- **Asset policy:** `ARR_USE_JAR` (client-only `[[jar]]` layer with `take = ["assets/ftbquests", "assets/minecraft/atlases"]`; zero upstream textures/models/sounds/lang copied into `.hmod`)
- **Parity estimate:** ~42%
- **Verified `.hmod`:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/ftbquests.hmod` (56,556 bytes, SHA-256 `e8aa0e6d97122154348e7c3db87a3d91e32fb9f3889f0131bcc7e65ed73d4869`, portable)
- **External jar check:** `ftbquests 2101.1.30 (4e38fe516700)` verified via `cargo-horizon-mod horizon-mod check` against CurseForge CDN (`https://mediafilez.forgecdn.net/files/8589/821/ftb-quests-neoforge-2101.1.30.jar`)

## Latest Check Run (`bash ports/ftbquests/check.sh`)

1. **Pure-Rust logic tests (`tests/logic`):** `9 passed; 0 failed` (0 warnings)
   - `mod_id_and_hex_code_strings`
   - `block_and_item_registry_counts_match_jar`
   - `default_starter_structure_and_progression`
   - `dependency_requirements_and_min_required`
   - `repeatable_cooldown_and_auto_claim_rewards`
   - `locked_flag_blocks_progress_and_reset_clears_state`
   - `reward_table_deterministic_rolling_and_empty_cleanup`
   - `barriers_detector_opener_and_task_screen_geometry`
   - `snbt_parser_and_chapter_table_loader`
2. **FakeHost SDK tests (`mod`):** `6 passed; 0 failed` (0 warnings)
   - `registers_all_blocks_items_and_commands_on_fake_host`
   - `command_status_check_and_claim_all`
   - `mob_kill_advancement_dimension_and_stat_hooks_advance_quests`
   - `stages_flags_reset_and_empty_table_commands`
   - `non_ftbquests_command_returns_continue`
   - `component_types_registered`
3. **Content build (`tools/build_content.py`):** Clean-room generation of 9 blocks, 5 standalone items, 1 creative tab, 7 MC 26.4.1 recipes, 5 self-drop loot tables, 5 tags (singular `block/`), and 13 MC 26.4.1 `assets/ftbquests/items/*.json` pointers.
4. **Pack & check (`cargo-horizon-mod build` + `check`):** Built `libftbquests.so` and `.hmod`; verified external `[[jar]]` hash; audited zip contents (zero upstream ARR assets inside `.hmod`).

## Headless Live Test (`tests/headless_spec.json`)

Status: `pending_native_build` (awaiting orchestrator wave-level `horizon-launcher native-build` for native mods).

Checks defined in `tests/headless_spec.json`:
- `give @p ftbquests:book 1` + inventory assertion
- `give @p ftbquests:screen_1 1` + inventory assertion
- `setblock 0 100 0 ftbquests:detector` + block assertion
- `ftbquests status` -> `"Horizon Quests"`
- `ftbquests check 0000000000004001` -> `"Checked task 0000000000004001"`
- `ftbquests claim_all` -> `"Claimed 1 reward"`
- `ftbquests stage add horizon_alpha` -> `"Added stage 'horizon_alpha'"`
- `ftbquests crate starter` + inventory assertion for `ftbquests:lootcrate`
- Forbidden log patterns: `failed to load mod.*ftbquests`, `panicked at.*ftbquests`, `Part is attached twice`

## Known Gaps

- Full client GUI editor/viewer, themes, toasts, images, and edit history (126+ Java `client.gui` classes) replaced by chat/command quest book interface.
- Per-player team state only; multi-player shared teams require `ftbteams` port and custom networking payloads (69 `net` classes).
- Per-player barrier/stage_barrier collision, camo rendering, teleport data, Task Screen 3D HUD rendering & aux multiblock placement/break propagation not yet wired.
- `LootCrateOpener` hopper/container I/O and `copy_components` loot functions for `ftbquests:loot_crate_items` / `ftbquests:task_screen_saved` omitted (self-drop loot tables used).
- External integrations pending: `EnergyTask`, `FluidTask`, `CurrencyReward`, `CustomTask`/`CustomReward`, `ObservationTask`, `BiomeTask`, `StructureTask`, `LocationTask` live polling.
- Team progress persistence across server restarts (`world_save_start` disk serialization) and `export/import_reward_table_to_chest` / `generate_chapter` commands pending.
- Horizon `0342a42`'s `FakeHost` leaves `BackendMut::player_tell` unimplemented (`game::tell` routes to `FakeCommands::feedback` under `#[cfg(test)]`).
- `KeyMappingMixin` and `ServerGamePacketListenerImplMixin` skipped (Horizon uses typed hooks, no Mixin bytecode).
