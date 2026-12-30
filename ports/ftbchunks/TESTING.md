# Testing: FTB Chunks (`ftbchunks`)

- **Mode:** `native` (`ftbchunks.hmod` + `libftbchunks.so`, Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)
- **Declared blocks:** `0`
- **Asset policy:** `ARR_USE_JAR` — clean-room Rust implementation; zero upstream textures, lang files, or foreign-namespace data extracted or bundled. `[[jar]]` SHA-512 verified against `ftb-chunks-neoforge-2101.1.22.jar` (`6589c6f9efb86b0f50963143a9c3c5647aeded698825189494455013441bae7973c1b83f95fce35d3f0b5239a8afd153c8b55ce4a3a6b21fd5d44ae47cecb2d8`).

## Verification Commands

```bash
python3 /home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold/texture_audit.py ftbchunks
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/ftbchunks/check.sh
```

## Deep Audit Fixes (vs. upstream `ftb-chunks-neoforge-2101.1.22.jar` bytecode)

1. **`WorldConfig::default()` parity (`mod/src/rules.rs`):**
   - `protect_unknown_explosions`: `false` → `true` (upstream `FTBChunksWorldConfig` bytecode uses `iconst_1`).
   - `max_idle_days_before_unclaim`: `3650.0` → `0.0` (upstream default `0.0` disables idle loss).
   - `max_idle_days_before_unforce`: `3650.0` → `0.0` (upstream default `0.0` disables idle loss).
2. **Cross-claim piston rule (`mod/src/rules.rs`):** `can_piston_move` now allows pushing/destroying into a claimed chunk when its `block_edit_mode == PrivacyMode::Public` (matching `PistonHelper.prevent`).
3. **Mob griefing blacklist (`mod/src/rules.rs`):** `can_mob_grief` now checks `entity_mob_griefing_blacklist` (default `minecraft:enderman`) when `allow_mob_griefing == false` instead of blocking every mob (matching `FTBChunksProperties` tooltip & upstream tag).
4. **PvP parity (`mod/src/rules.rs`, `mod/src/lib.rs`):**
   - `PvPMode::Never` protects claimed chunks while leaving wilderness unprotected (matching `FTBChunks.isPvPProtectedChunk`).
   - Added `can_pvp_between` checking **both** attacker's and victim's chunks (matching `FTBChunks.onLivingHurt`), wired into `attack_entity`.
5. **Force-load ticket release fixes (`mod/src/rules.rs`, `mod/src/lib.rs`):**
   - `admin unclaim_dimension` now resolves `<dim:dimension>` via `LevelRef::dimension().id(host)` (and supports 0-arg current dimension), and releases force-load tickets for removed chunks.
   - `admin unclaim_everything` now captures `(team_id, pos)` pairs and releases force-load tickets instead of dropping them.
   - `server_tick` idle expiration now calls `expire_idle_claims_with_owners` and releases force-load tickets.
   - `player_logged_out` now calls `touch_team_login` so long online sessions do not expire immediately after logout.
6. **Team properties & new commands (`mod/src/rules.rs`, `mod/src/game.rs`, `mod/src/lib.rs`):**
   - Added `allow_fake_players_by_id` to `set_team_property`.
   - Added `/ftbchunks waypoint add <name:string> <pos:block_pos> <dim:dimension>`.
   - Added `/ftbchunks waypoint share <id:integer> <target:player>` (wired to existing `share_waypoint` logic).
   - Added `/ftbchunks team info`.
   - Added `/ftbchunks admin claim_as <target:player> [radius_in_blocks]`, `/ftbchunks admin unclaim_as <target:player> [radius_in_blocks]`, `/ftbchunks admin unclaim_dimension` (0-arg), and `/ftbchunks admin view_loaded_chunks`.
7. **Fixed `tests/headless_spec.json` accidental pass:** Previously `ftbchunks info` asserted `"Force-loaded"` which matched `"Force-loaded: No"` before `ftbchunks load` ran. Replaced with exact, re-run-idempotent assertions (`Force-loaded: No`, `Force-loaded: Yes`, `Claims: 1/500`, `'block_edit_mode' = 'private'`, `Added waypoint #`, `Home`, `#1`, `Unloaded 1 chunk(s)`, `Unclaimed 1 chunk(s)`, `Wilderness`, `claim 16`, `unclaim_all`), plus forbidden patterns `recipes: invalid ingredient` and `invalid data file`.

## Results

1. **Pure-Rust logic tests (`tests/logic`):** **22 passed, 0 failed**
   - Includes new tests: `mob_griefing_blacklist_matches_upstream`, `piston_public_claim_and_same_team_allowed`, `pvp_between_attacker_and_victim_chunks`, `expire_idle_claims_with_owners_and_touch_login`, `force_loaded_queries_and_team_property_fake_players_by_id`.
2. **`FakeHost` SDK integration tests (`mod/`):** **7 passed, 0 failed**
   - Includes new test: `waypoint_share_team_info_and_admin_commands_work`.
3. **Content build (`tools/build_content.py`):** **PASS**
   - Confirmed `ARR_USE_JAR` compliance (`mod/assets/` = 0 files, `mod/data/` = 0 files).
4. **Texture audit (`scaffold/texture_audit.py ftbchunks`):** **PASS**
   - `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`.
5. **Pack & check (`cargo-horizon-mod build` + `check`):**
   - Built `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/ftbchunks.hmod` (44,069 bytes, 7 entries, SHA-256 `6c609c0e7e8c5e4fe99dfd9773fbab31c13979655246c9955907e93cf83b3fb5`, portable).
   - Built native library `mod/target/horizon-mod/native/0342a42bd827/libftbchunks.so` (0 warnings in `build.log`).
   - Note on `cargo-horizon-mod check <file.hmod>`: returns `jar ftbchunks 2101.1.22 (6589c6f9efb8): not found by SHA-512` because `ftbchunks` is a CurseForge/FTB `[[jar]]` not hosted on Modrinth and not present in the tool's local jar cache. Its exact SHA-512 was verified locally via `sha512sum`.

## Known Gaps (vs. upstream FTB Chunks 2101.1.22)

- Client minimap, large world-map screen, region tile renderer, and waypoint/entity map icons are out of scope (54 GUI classes + 28 map classes + 31 ARR textures).
- FTB Teams / FTB Library dependency replaced by built-in per-player team state and `/ftbchunks ally` + `/ftbchunks team info|property`.
- Custom map-sync packets, long-range player tracker packets, game stages, and FTB Backups 3 integration are not ported.
- Horizon SDK `0342a42` does not expose dimension context on `FarmlandTrampleEvent`, `VehicleDamageEvent`, or `LivingIncomingDamageEvent` (`LevelRandomHost`).
- `FakeHost` in SDK `0342a42` omits `Host::data_files`, `Host::dimension`, `Backend::entity_position`, `Backend::dimension_key_id`, and `BackendMut::player_tell`; unit tests use `#[cfg(test)]` shims while production builds invoke the real Horizon host APIs.
