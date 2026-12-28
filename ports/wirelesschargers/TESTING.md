# Testing — Wireless Chargers (`wirelesschargers`)

## Port Metadata
- **Port ID:** `wirelesschargers`
- **Mode:** `native` (`native-1`, Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)
- **Asset Policy:** `ARR_USE_JAR` — 100% clean-room Rust behavior and clean-room procedural 16×16 PNG textures, models, blockstates, item definitions, and `en_us.json` (zero files extracted or copied from the upstream jar).
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/wirelesschargers.hmod` (44,008 bytes, SHA-256 `56e47c9238f2ae42ca414d13d750338de1495bbc3db2809902ee89a938f1a91f`, portable)
- **Estimated Parity:** **80%**

## Verification Pipeline (`bash ports/wirelesschargers/check.sh`)
Passed with exit code `0` and zero compiler warnings:

1. **Pure-Rust logic tests (`tests/logic`):** `12 passed; 0 failed`
   - `mod_id_and_all_charger_ids_are_valid`
   - `upstream_default_stats_match_1_0_9a`
   - `config_clamping_respects_upstream_bounds`
   - `redstone_mode_transitions_and_operation`
   - `search_cursor_visits_entire_cube_once_without_origin`
   - `cached_target_codec_round_trips_and_skips_origin`
   - `receive_and_consume_energy_enforce_caps_and_simulate`
   - `offers_and_budgets_respect_kind_energy_and_redstone`
   - `player_range_matches_aabb_inflate`
   - `client_tick_ramps_rotation_speed_up_and_down`
   - `item_persistence_and_comparator_signal`
   - `particle_position_and_energy_formatting`
2. **Horizon `FakeHost` SDK tests (`mod/`):** `7 passed; 0 failed`
   - `registers_cleanly_on_fake_host`
   - `nbt_round_trip_preserves_charger_state`
   - `item_stack_data_omits_default_empty_charger`
   - `player_inventory_slot_order_covers_main_armor_offhand`
   - `info_command_runs_on_fake_host`
   - `status_formatting_includes_key_fields`
   - `det_unit_is_bounded_and_deterministic`
3. **Clean-room content build (`tools/build_content.py`):**
   - Generated 4 Horizon block declarations (`sounds: "minecraft:iron_block"`), 4 shaped crafting recipes (26.4.1 format), 4 loot tables (26.4.1 `condition.type` format), 3 advancements, 2 vanilla block tags (`mineable/pickaxe`, `needs_stone_tool`), 12 procedural 16×16 PNG textures, 4 blockstates, 8 models, 4 item definitions, and `en_us.json`.
   - Zero foreign/compat namespaces emitted.
4. **Pack & check (`cargo-horizon-mod build` + `check`):**
   - Built portable native mod `wirelesschargers.hmod` and `libwirelesschargers.so`.
   - `cargo-horizon-mod check` passed.
   - `features = ["testing"]` is strictly in `[dev-dependencies]` only.

## Headless Live Spec (`tests/headless_spec.json`)
Not yet executed against a wave-level native build (per orchestrator instructions, workers do not run `horizon-launcher native-build`). The spec exercises:
- `/give` for `wirelesschargers:basic_wireless_block_charger` and `wirelesschargers:advanced_wireless_player_charger`
- `/setblock` + block state verification
- `/wirelesschargers info`
- `/wirelesschargers charge 0 64 0 5000`
- `/wirelesschargers status 0 64 0`
- `/wirelesschargers mode 0 64 0`
- `/wirelesschargers highlight 0 64 0`

## Known Gaps
See `STATUS.json["gaps"]` for the full honest list (Curios slots, 3D ring renderer & highlight wireframe overlay, custom client GUI screen, TOML config reload, mined-block NBT drop copy hook, waterlogging / custom VoxelShape, vanilla-item recipe substitution for `c:` tags).
