# Testing — FTB Essentials (`ftbessentials`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS — 17/17 passed (0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS — 9/9 passed (0 warnings) |
| 3 | Content build (`tools/build_content.py`, `ARR_USE_JAR`) | Policy | PASS — 0 files in `mod/assets/`, 0 ARR leaks |
| 4 | Texture audit (`scaffold/texture_audit.py ftbessentials`) | Asset | PASS — `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` |
| 5 | `cargo-horizon-mod build` (portable native `.so`) | Package | PASS — `dist/ftbessentials.hmod` (46,974 bytes, 7 entries, SHA-256 `456c8dc5517e3857895149c4257becdf7a315bd82bec59d2327c8758bf00a657`) |
| 6 | `cargo-horizon-mod check` | Registry | CurseForge-only jar lookup (`not found by SHA-512`); jar staged locally at `~/.local/share/horizon/jars/430dfff9...jar` (217,288 B) |
| 7 | Headless `horizon-client --headless --control` smoke | Live | pending `@verifier` rerun (`tests/headless_spec.json` expanded to 54 steps / 27 commands + 6 forbidden log patterns) |

## Wave 5 Deep Audit Fixes

- **Back history safety**: `/back` now peeks `teleport_history.last()` and only pops once the teleport actually succeeds (both immediate and post-warmup). Failed or cancelled teleports no longer destroy history or trigger cooldowns.
- **Warmup interruptions**: Added health-drop damage detection (`start_health` in `server_tick`), `player_changed_dimension`, and `player_died` cancellation (`"Teleportation interrupted!"`).
- **Leaderboard full 9/9 upstream parity**: Added missing `deaths_per_hour`, `time_since_death`, and `damage_dealt`, `km` formatting for distances ≥1000m, and float-safe descending sort.
- **Block container kits**: Implemented `/kit create_from_block_inv <name:word> [cooldown:word]` and `/kit put_in_block_inv <name:word>` using Horizon `ITEMS` / `STORAGE` capabilities and `run_transaction`.
- **Virtual station & near parity**: Added op-2 `/open {anvil,crafting,smithing,stonecutter}` (`VirtualInventoryCommand`) and `/near <player:player> [radius:integer]` (`NearCommand`).
- **Runtime config**: Added clean-room `config.toml` encode/decode (`world_data_files()`), auto-creation of defaults on startup, and `/ftbessentials reload` (op 2).
- **TPA expiry & feedback**: Pruned expired requests immediately inside `TpaStore::create` and `take_for_target_at`; notified requester on `tpaccept` failure.
- **Kit claim safety**: `/give_me_kit` no longer consumes a one-time/cooldown claim if `give_kit_items` fails to grant any item from a non-empty kit.
- **Ability persistence**: Periodic 20-tick enforcement re-applies `fly`/`god` if cleared (matching upstream `FTBEEventHandler.playerTickPost`); login updates `last_seen`.

## Test Coverage Summary

- **Pure rules (`tests/logic/src/lib.rs`, 17/17)**:
  - `mod_id_validation`, `teleport_pos_math_and_format`, `wildcard_dimension_filter`
  - `duration_parsing_and_formatting`, `cooldown_calculations`, `homes_and_history_rules`
  - `mute_expiry_and_indefinite`, `warmup_queue_complete_and_move_cancel`, `warmup_cancel_on_damage_and_dimension_change`
  - `tpa_lifecycle_and_expiration`, `tpa_expiry_prune_on_create_and_take`, `kit_claim_rules`
  - `kit_name_validation_and_custom_near_radius`, `speed_nick_near_rtp_and_leaderboard_helpers`
  - `leaderboard_all_nine_kinds_and_derived_formatting`, `world_data_encode_decode_roundtrip`, `config_encode_decode_roundtrip_and_overrides`
- **Horizon SDK (`mod/src/lib.rs`, 9/9)**:
  - `registers_all_commands_on_fake_host`, `command_names_have_valid_horizon_argument_kinds`
  - `command_usages_have_unique_argument_prefixes`, `status_command_and_mute_state_roundtrip`
  - `mute_blocks_server_chat_and_expires`, `kit_admin_commands_manage_lifecycle`
  - `leaderboard_lists_and_accepts_all_nine_upstream_kinds`, `warmup_cancelled_by_dimension_change_and_death`, `open_command_and_block_kit_guards`
- **Headless spec (`tests/headless_spec.json`, 54 steps)**:
  - Exercises `/ftbessentials`, `/ftbessentials reload`, `/sethome`, `/listhomes`, `/home`, `/back`, `/delhome`, `/setwarp`, `/listwarps`, `/delwarp`, `/heal`, `/feed`, `/extinguish`, `/fly` (on/off), `/god` (on/off), `/speed 50` & `0`, `/nick` (set/reset), `/recording` (on/off), `/near`, `/leaderboard`, `/leaderboard damage_dealt`, `/kit list`.
  - Forbids `failed to load mod.*ftbessentials`, `panicked at.*ftbessentials`, `recipes: invalid ingredient`, `invalid data file`, `command was left out`, `a client command was left out`.
