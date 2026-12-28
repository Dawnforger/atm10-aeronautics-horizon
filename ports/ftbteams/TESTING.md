# Testing Summary: FTB Teams (`ftbteams`)

- **Source jar inspected:** `/home/dawn/Desktop/atm10A server files/mods/ftb-teams-neoforge-2101.1.10.jar`
- **Asset policy:** `ARR_USE_JAR` — 0 files extracted into `mod/assets/` or `mod/data/`; 100% clean-room Rust behavior.
- **Mode:** `native` (`portable` compatibility for Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC 26.4.1)

## Automated Checks (`bash ports/ftbteams/check.sh`)

1. **Pure-Rust Logic Tests (`tests/logic/`):** **12 passed, 0 failed**
   - `mod_id_and_uuid_formatting`
   - `color_parsing_and_hsb_conversion`
   - `team_rank_powers_and_is_at_least_exact_semantics` (`ENEMY=-100`, `NONE=0`, `ALLY=50`, `INVITED=75`, `MEMBER=100`, `OFFICER=500`, `OWNER=1000`)
   - `privacy_mode_and_team_type_roundtrip`
   - `short_name_sanitizes_and_truncates_at_50_plus_hash_uuid8`
   - `property_validation_and_editability` (min length 3 for `display_name`, hex RGB `color`, `free_to_join`, `max_msg_history_size`, non-player-editable `team_stages` & `lives_remaining`)
   - `party_full_lifecycle_invite_join_decline_kick_leave_transfer`
   - `free_to_join_allows_uninvited_join`
   - `allies_and_server_teams_and_team_stages`
   - `message_history_enforces_cap_and_chat_redirect`
   - `limited_lives_decrements_blocks_invite_promotes_officer_and_disbands`
   - `json_persistence_roundtrip_preserves_all_state`

2. **FakeHost SDK Integration Tests (`mod/src/lib.rs`):** **4 passed, 0 failed**
   - `registers_all_ftbteams_commands_cleanly` (verifies all 32 command usages & valid argument kinds `<key:id>`, `<value:integer>`)
   - `player_login_party_create_msg_and_redirect_chat` (tests `player_logged_in`, `party create`, `redirect_chat`, and `server_chat` cancellation + history capture)
   - `server_team_and_list_commands_and_persistence_roundtrip` (tests `server create`, `list server_teams`, `info <team>`, `info server_id`, `config limited_lives`, atomic save to `world_dir/ftbteams/state.json`, and reload into a new `Ftbteams` instance)
   - `player_died_consumes_party_lives_and_kicks_at_zero` (tests `player_died` consuming limited lives and kicking at 0)

3. **Content Build (`tools/build_content.py`):** **PASS** (ARR skipped extraction cleanly)

4. **Pack & Check `.hmod`:** **PASS**
   - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/ftbteams.hmod`
   - Size: `36000` bytes
   - SHA-256: `b61fcb01adfe8e2bb47e84c4eecc95f246179a0568ebefe841df2226f6f384d8`
   - Nightly compatibility: `portable`

## Headless Live Spec (`tests/headless_spec.json`)

Ready for wave-level `horizon-launcher native-build` (not executed here per instructions):
- `ftbteams list` -> asserts `"FTB Teams (all):"`
- `ftbteams server create HeadlessTestTeam` -> asserts `"Created new server team 'HeadlessTestTeam'"`
- `ftbteams list server_teams` -> asserts `"HeadlessTestTeam"`
- `ftbteams info server_id` -> asserts `"00000000-0000-0000-0000-000000000000"`
- `ftbteams server delete HeadlessTestTeam` -> asserts `"Deleted server team 'HeadlessTestTeam'"`

## Known Gaps

- Client GUI screens (34 classes, depends on FTB Library) and sidebar buttons are not ported.
- Client-server sync network packets (15 classes) are not implemented without the client GUI.
- No cross-mod `FTBTeamsAPI` / `TeamEvent` bus bridge yet.
- `nbtedit` and `ftbteams_add_fake_player` debug commands are omitted.
- `FakeHost` in Horizon `0342a42` does not implement `player_tell`, `profile_by_uuid`, or `console_log`; `#[cfg(test)]` routes `game::tell` to `action_bar` and skips `console_log`. Production `.hmod` calls real `ServerHost` APIs directly.
