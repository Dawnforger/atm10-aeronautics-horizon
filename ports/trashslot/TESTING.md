# Testing Report: TrashSlot (`trashslot`)

- **Source jar:** `trashslot-neoforge-1.21.1-21.1.11.jar` (All Rights Reserved -> `ARR_USE_JAR`)
- **Target:** Horizon Nightly `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC 26.4.1)
- **Mode:** `native` (`portable` nightly compatibility)
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/trashslot.hmod` (35,510 bytes, SHA-256 `2cc1457bbd04a7a1dc1ef7b0fbc3589889f7bd35104f812e32676c2924003f4a`)

## Checks Run (`bash ports/trashslot/check.sh`)

1. **Pure-Rust Logic Tests (`tests/logic/`)**: **13 passed, 0 failed**
   - `default_config_matches_upstream`
   - `item_id_normalization_and_validation`
   - `deny_list_and_cannot_delete_tag_rules`
   - `container_id_separates_double_chests`
   - `default_visibility_matches_trashslot_client`
   - `edge_snapping_covers_all_four_edges_and_corners`
   - `detached_collision_pushes_outside_panel`
   - `resolve_layout_clamps_to_viewport_and_computes_inner_slot`
   - `trash_click_left_right_untrash_and_instant_modes`
   - `delete_key_gating`
   - `wire_codec_round_trip_and_malformed_inputs`
   - `hint_lifecycle_and_once_only_tracking`
   - `procedural_icons_stay_within_bounds`
2. **Horizon SDK / FakeHost Tests (`mod/`)**: **5 passed, 0 failed**
   - `registers_keys_settings_and_payloads_on_fake_host`
   - `command_denies_and_lists_items_on_fake_host`
   - `command_toggles_instant_deletion_mode`
   - `content_payload_handler_updates_client_state`
   - `ignores_foreign_commands`
3. **Content Build (`tools/build_content.py`)**: **OK** (`ARR_USE_JAR` respected — zero upstream textures/models/sounds/lang files extracted or bundled; clean-room procedural UI used).
4. **Pack & Check (`cargo-horizon-mod build` + `check`)**: **OK** — 0 warnings, native `.so` built for `0342a42bd827`, `.hmod` verified portable.

## ARR Audit

Verified `dist/trashslot.hmod` contains only:
- `horizon-mod.toml`
- `Cargo.toml`
- `Cargo.lock`
- `src/lib.rs`
- `src/game.rs`
- `src/rules.rs`
- `uses.json`

`mod/assets/` and `mod/data/` contain 0 files. `features = ["testing"]` is present only in `[dev-dependencies]`.

## Headless Live Verification

Prepared mod-specific spec at `tests/headless_spec.json` exercising:
- `/trashslot` status output
- `/trashslot trash 0` (trashing 16x cobblestone from inventory slot 0)
- `/trashslot restore` (restoring 16x cobblestone from undo slot)
- `/trashslot deny add minecraft:cobblestone` + verifying trash refusal
- `/trashslot deny remove minecraft:cobblestone`
- `/trashslot instant true` / `false`

Live execution waits on the orchestrator's wave-level `horizon-launcher native-build` (per swarm instructions).

## Documented Gaps

- `ClientHost::screen_menu()` returns `None` on the creative screen in Horizon `0342a42`, so `Delete`/`Shift+Delete` keybinds do not target individual creative slots.
- `PlayerRef::player_container_menu()` excludes crafting tables, merchants, workstations, lecterns, and mounts in Horizon `0342a42`.
- Per-container saved slot layout/visibility/lock state is session-scoped in memory; boolean config toggles persist via `register_setting` and the player's trash slot stack persists via `player_persistent_data`.
- Server `deletion_deny_list` is enforced authoritatively server-side; client hover preview checks `#trashslot:cannot_delete` only.
- Upstream Java API events (`ItemTrashedEvent`, `ItemUntrashedEvent`, `TrashSlotEmptiedEvent`) and `TrashSlotSaveState.default.json` presets are not exposed.
