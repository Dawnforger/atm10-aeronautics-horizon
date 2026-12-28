# Testing: FTB Chunks (`ftbchunks`)

- **Mode:** `native` (`ftbchunks.hmod` + `libftbchunks.so`, Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)
- **Asset policy:** `ARR_USE_JAR` — clean-room Rust implementation; zero upstream textures, lang files, or foreign-namespace data extracted or bundled.

## Verification Command

```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/ftbchunks/check.sh
```

## Results

1. **Pure-Rust logic tests (`tests/logic`):** **17 passed, 0 failed**
   - `mod_id_and_identifier_validation`
   - `chunk_pos_math_negative_coords_and_regions`
   - `chunks_in_radius_zero_and_positive`
   - `dimension_filter_whitelist_blacklist_and_wildcards`
   - `default_world_config_matches_ftbchunks`
   - `claim_unclaim_and_ownership_rules`
   - `claim_limit_and_dimension_forbidden`
   - `party_limit_modes_and_hard_caps`
   - `force_load_modes_and_limits`
   - `unclaim_all_dimension_and_everything`
   - `protection_policies_for_owner_ally_stranger_and_bypass`
   - `whitelists_blacklists_and_no_wilderness`
   - `explosion_piston_spread_fire_and_pvp_protection`
   - `idle_claim_and_forceload_expiration`
   - `waypoints_death_replacement_and_sharing`
   - `zone_change_notifications`
   - `encode_decode_round_trip_preserves_full_state`

2. **`FakeHost` SDK integration tests (`mod/`):** **6 passed, 0 failed**
   - `registers_commands_and_ticket_controller` (verifies full typed command tree, op levels, and argument kinds)
   - `claim_load_info_waypoint_unclaim_flow`
   - `protection_hooks_cancel_stranger_and_allow_owner` (`hanging_break`, `bucket_empty`, `explosion_detonate`)
   - `piston_and_fire_spread_respect_claims` (`piston_pre`, `block_spread`, `block_burn`)
   - `admin_extra_chunks_and_bypass_protection_work`
   - `config_files_persistence_round_trip` (in-memory `ConfigFiles` save/load round-trip)

3. **Content build (`tools/build_content.py`):** **PASS**
   - Confirmed `ARR_USE_JAR` compliance (0 upstream files extracted, 0 foreign namespace dirs).

4. **Pack & check (`cargo-horizon-mod build` + `check`):** **PASS**
   - Built `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/ftbchunks.hmod` (41,901 bytes, SHA-256 `c1217c9fa24d8cf35ffacd6b343a69569aeda1801c1c74723eaaf8c65364e370`, unsigned, portable)
   - Built native library `mod/target/horizon-mod/native/0342a42bd827/libftbchunks.so`

## Headless Live Spec

`tests/headless_spec.json` is prepared for the orchestrator's wave-level native build & headless run:
- `ftbchunks claim` → expects `Claimed`
- `ftbchunks info` → expects `Force-loaded`
- `ftbchunks load` → expects `Force-loaded`
- `ftbchunks waypoint add Home` → expects `Home`
- `ftbchunks waypoint list` → expects `Home`
- `ftbchunks unload` → expects `Unloaded`
- `ftbchunks unclaim` → expects `Unclaimed`

## Known Gaps (vs. upstream FTB Chunks 2101.1.22)

- Client minimap, large world-map screen, region tile renderer, and waypoint/entity map icons are out of scope (54 GUI classes + 28 map classes + 31 ARR textures).
- FTB Teams / FTB Library dependency replaced by built-in per-player team state and `/ftbchunks ally` + `/ftbchunks team property`.
- Custom map-sync packets, long-range player tracker packets, game stages, and FTB Backups 3 integration are not ported.
- `FakeHost` in SDK `0342a42` omits `Host::data_files`, `Host::dimension`, `Backend::entity_position`, and `Backend::dimension_key_id`; unit tests use `#[cfg(test)]` shims while production builds invoke the real Horizon host APIs.
