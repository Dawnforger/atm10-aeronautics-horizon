# Testing Summary: FTB Teams (`ftbteams`)

- **Source jar inspected:** `/home/dawn/Desktop/atm10A server files/mods/ftb-teams-neoforge-2101.1.10.jar` (`SHA-512`: `203269a3ef53b47f497ab621527c78e7ff1912c488cab9247d68df5fb01f6212530f9929599befca302889257bf3cd6dba9b9ee9070f1ef51785f1e44774639f`)
- **Asset policy:** `ARR_USE_JAR` — 0 files extracted into `mod/assets/` or `mod/data/`; layered via `[[jar]]` (`take = ["assets/ftbteams"]`); 100% clean-room Rust behavior.
- **Mode:** `native` (`portable` compatibility for Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC 26.4.1)
- **Declared blocks:** `0` | **Items:** `0` | **Data files:** `0`

## Wave 5 Deep Audit Fixes (vs `ftb-teams-neoforge-2101.1.10.jar` bytecode)

1. Added `promote_members` / `demote_members` in `rules.rs` plus `/ftbteams party promote <players:players>` and `/ftbteams party demote <players:players>` commands (Owner-only; exact upstream `PartyTeam.promote`/`demote` semantics rejecting non-`Member` / non-`Officer` targets).
2. Fixed `leave_party` to match `PartyTeam.leave(UUID)`: an owner with `> 1` party members now receives `TeamError::OwnerCantLeave` (`"You must transfer ownership of the team before you can leave!"`); leaving as the sole remaining member still disbands the party.
3. Fixed `/ftbteams info server_id` to return a persistent non-nil `server_id` UUID stored in `state.json` (matching `TeamManagerImpl.getId()`), with backward-compatible generation when loading legacy state files lacking `server_id`.
4. Fixed `/ftbteams party allies list` to reject non-party (personal) teams with `NotInParty`.
5. Added upstream-matching team/target notifications on `party kick`, `party allies add`, and `party allies remove`, and updated `force-disband` feedback to print the party's display name and UUID.
6. Added `game::find_online_player_by_name` wrapper so `#[cfg(test)]` avoids panicking on `FakeHost`'s unimplemented `Players::player_by_name` while production builds call `host.players().player_by_name`.

## Automated Checks

1. **Pure-Rust Logic Tests (`tests/logic/`):** **14 passed, 0 failed**
   - `mod_id_and_uuid_formatting`
   - `color_parsing_and_hsb_conversion`
   - `team_rank_powers_and_is_at_least_exact_semantics`
   - `privacy_mode_and_team_type_roundtrip`
   - `short_name_sanitizes_and_truncates_at_50_plus_hash_uuid8`
   - `property_validation_and_editability`
   - `party_full_lifecycle_invite_join_decline_kick_leave_transfer` (now also asserts `OwnerCantLeave`)
   - `free_to_join_allows_uninvited_join`
   - `allies_and_server_teams_and_team_stages`
   - `message_history_enforces_cap_and_chat_redirect`
   - `limited_lives_decrements_blocks_invite_promotes_officer_and_disbands` (uses `promote_members` API)
   - `json_persistence_roundtrip_preserves_all_state` (verifies `server_id` roundtrip)
   - `promote_and_demote_enforce_owner_and_exact_rank_semantics`
   - `server_id_backward_compat_without_field_generates_non_nil`

2. **FakeHost SDK Integration Tests (`mod/src/lib.rs`):** **5 passed, 0 failed**
   - `registers_all_ftbteams_commands_cleanly` (verifies all 34 commands incl. `promote`/`demote`, valid arg kinds)
   - `player_login_party_create_msg_and_redirect_chat`
   - `server_team_and_list_commands_and_persistence_roundtrip` (asserts non-nil `server_id` persistence)
   - `party_promote_demote_owner_cant_leave_and_allies_checks`
   - `player_died_consumes_party_lives_and_kicks_at_zero`

3. **Content Build (`tools/build_content.py`):** **PASS** (ARR skipped extraction cleanly)

4. **Texture Audit (`scaffold/texture_audit.py ftbteams`):** **PASS**
   - `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`

5. **Pack `.hmod` (`cargo-horizon-mod horizon-mod build`):** **PASS**
   - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/ftbteams.hmod`
   - Size: `38111` bytes
   - SHA-256: `b49cd7664a7bc989b582e0cea3568715ad1d7041e59d62e9346fd15b2be2159a`
   - Nightly compatibility: `portable`
   - Archive contents: `horizon-mod.toml`, `Cargo.lock`, `Cargo.toml`, `src/game.rs`, `src/lib.rs`, `src/rules.rs`, `uses.json` (0 assets, 0 data)
   - Note: `cargo-horizon-mod horizon-mod check "$HMOD"` returned `jar ftbteams 2101.1.10 (203269a3ef53): not found by SHA-512` (the jar is present at `~/.local/share/horizon/jars/203269a3ef53...jar`; verifier environment runs with jar lookup).

## Headless Live Spec (`tests/headless_spec.json`)

Expanded to 37 steps covering:
- `list`, `list players`, `list server_teams`, `list parties`
- `server create` / `info <team>` / `server settings` (write + read) / `server delete`
- `info server_id` (asserts `"Server ID: "`)
- `party create` / `party settings ftbteams:free_to_join true` / `party allies list` / `msg` / `redirect_chat` (ON & OFF) / `party leave`
- `config limited_lives 3` / `config limited_lives 0`
- Forbidden log patterns include `failed to load mod.*ftbteams`, `panicked at.*ftbteams`, `recipes: invalid ingredient`, `invalid data file`.

## Known Gaps

- Client GUI screens (34 classes, depends on FTB Library) and sidebar buttons are not ported.
- Client-server sync network packets (15 classes) are not implemented without the client GUI.
- No cross-mod `FTBTeamsAPI` / `TeamEvent` bus bridge yet.
- `nbtedit` and `ftbteams_add_fake_player` debug commands are omitted.
- `FakeHost` in Horizon `0342a42` does not implement `player_tell`, `profile_by_uuid`, `console_log`, or `player_by_name`; `#[cfg(test)]` routes `game::tell` to `action_bar`, skips `console_log`, and falls back to `TeamManager::resolve_player`. Production `.hmod` calls real `ServerHost` APIs directly.
