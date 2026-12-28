# Testing — Simple Magnets (`simplemagnets`)

- **Mode:** `native` | **Asset policy:** `ARR_USE_JAR`
- **Target Horizon:** `nightly-2026-12-25-0342a42` (MC `26.4.1`, `api = "0.2"`)
- **Output artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/simplemagnets.hmod` (38,554 bytes, `SHA-256 b5f8d7f24c1309e276ec25987b03f00e749289efa1ea5569f5ca77abacbde393`)
- **Verified `[[jar]]` layer:** `simplemagnets 1.1.12+c` (`sha512: 8bf6f1928aef...`) — ZERO upstream textures, models, sounds, or lang files copied into `mod/` or `.hmod`.

## Verification Commands & Results

### 1. Pure-Rust Logic Tests (`tests/logic/`)
- **Command:** `cargo test --offline` (run via `bash ports/simplemagnets/check.sh`)
- **Result:** `12 passed; 0 failed; 0 ignored`
- **Coverage:**
  - `config_defaults_match_upstream_smconfig`
  - `ids_and_kinds_valid`
  - `magnet_range_clamping_respects_bounds`
  - `filter_blacklist_and_whitelist_semantics`
  - `filter_durability_matching`
  - `coil_defaults_area_and_filter_match_upstream`
  - `should_pull_item_and_xp_rules`
  - `magnet_cube_bounds_and_toggle_feedback`
  - `coil_facing_and_shape_boxes_valid`
  - `filter_entry_encode_decode_round_trip`
  - `command_parser_handles_all_subcommands`
  - `coil_registry_dimension_isolation_and_nearest`

### 2. Horizon SDK `FakeHost` Tests (`mod/`)
- **Command:** `cargo test --offline` (run via `bash ports/simplemagnets/check.sh`)
- **Result:** `6 passed; 0 failed; 0 ignored`
- **Coverage:**
  - `registers_cleanly_on_fake_host`
  - `magnet_active_and_settings_round_trip_on_item_stack`
  - `coil_settings_nbt_round_trip_matches_upstream_keys`
  - `command_toggle_status_and_range_update_player_magnet` (verified under `PhaseOwner::scope(ModPhase::World)`)
  - `basic_magnet_rejects_config_commands_and_toggles_cleanly`
  - `non_player_command_source_rejected_cleanly`

### 3. Content Build & `[[jar]]` Staging (`tools/build_content.py`)
- Emits clean-room Horizon 26.4.1 declarations:
  - 2 items: `simplemagnets:basicmagnet`, `simplemagnets:advancedmagnet` (`max_stack_size: 1`)
  - 2 blocks (+ block items): `simplemagnets:basic_demagnetization_coil`, `simplemagnets:advanced_demagnetization_coil` (hardness `3.0`, explosion resistance `5.0`, `minecraft:metal`, `requires_tool: true`, `facing` enum default `down`)
  - 1 creative tab: `simplemagnets:simplemagnets`
  - 4 Horizon 26.4.1 item model definition pointers (`assets/simplemagnets/items/*.json`)
- Wires `[[jar]]` with verified `take` prefixes (`assets/simplemagnets`, `assets/minecraft/atlases`, `data/simplemagnets/{recipe,loot_table,advancement}`, `data/minecraft/tags/block/mineable/pickaxe.json`, `data/curios/tags/item/charm.json`).
- Idempotent across repeated runs.

### 4. `.hmod` Pack, Native Library Build & Check
- `cargo-horizon-mod horizon-mod build` → `simplemagnets.hmod` + `libsimplemagnets.so`
- `cargo-horizon-mod horizon-mod check` → `OK`, `Nightly compatibility: portable`, `jar simplemagnets 1.1.12+c: verified`.
- `.hmod` entry audit confirmed **zero** upstream textures, models, sounds, or lang files inside the archive.

### 5. Live Headless Spec (`tests/headless_spec.json`)
- Pending wave-level `horizon-launcher native-build` (not run directly per swarm rules).
- Spec covers: teleport to `(0, 64, 0)`, give + assert `basicmagnet` & `advancedmagnet`, `/simplemagnets toggle`, `/simplemagnets status`, `setblock 2 64 0 simplemagnets:basic_demagnetization_coil`, assert block state, `/simplemagnets coil info`, and forbidden log checks.

## Known Gaps
1. No Curios `charm` slot API in Horizon `0342a42` — magnets work from main hand, offhand, or regular inventory slots (`0..35`).
2. Custom GUI screens replaced with complete `/simplemagnets` command suite.
3. Demagnetization Coil wireframe range highlight renderer and custom 12-box `VoxelShape` not yet drawn on client (`show_range` state and rotation math are implemented).
4. `SMConfig` values use exact upstream defaults in Rust without TOML file reload yet.
5. `ItemPhysic` soft-dependency compatibility omitted.
