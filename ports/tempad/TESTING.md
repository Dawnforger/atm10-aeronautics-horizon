# Testing: Tempad (`tempad`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR` (client-only `[[jar]]` referencing `tempad-1.21.1-3.0.4-all.jar`, `take = ["assets/tempad", "assets/tempad_static"]`; zero ARR assets copied into `mod/assets/` or `.hmod`)
- **Horizon target:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC `26.4.1`)

## Verification Run (`bash ports/tempad/check.sh`)

- **1/4 Pure-Rust logic tests (`tests/logic`):** **10/10 passed** (0 warnings)
  - `ids_and_capacities_match_upstream`
  - `auto_charge_blacklist`
  - `chronon_store_bounds_transfer_and_infinite`
  - `generator_rates_and_metronome_boot_and_jump_start`
  - `location_book_and_travel_history`
  - `travel_policy_validation`
  - `workstation_upgrade_download_cycle`
  - `wallet_and_projector_reject_dynamic_locations`
  - `screening_modes_and_door_placement_and_expiry`
  - `marker_and_dim_helpers`
- **2/4 `FakeHost` SDK tests (`mod`):** **5/5 passed** (0 warnings)
  - `registers_cleanly_on_fake_host`
  - `command_syntax_uses_typed_args`
  - `world_state_save_open_and_close_door`
  - `fake_host_command_status_and_save`
  - `workstation_and_metronome_tick_through_world_state`
- **3/4 Content build (`tools/build_content.py`):**
  - Clean-room: `blocks=6`, `items=16`, `item_defs=21`, `loot=5`, `recipes=24`, `tags=5`
  - All block declarations use `"sounds": "minecraft:iron_block"` and matching `state_properties` (`up`, `facing`, `has_card`, `triggered`, `has_tape`)
- **4/4 Pack & check (`cargo-horizon-mod build` + `check`):**
  - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/tempad.hmod` (56,882 bytes, SHA-256 `235569bcc8c86ff8b327f7982917412bae1c18dc4f7d7cf6766e33650bbc4714`)
  - `jar tempad 3.0.4 (8f577c902ed0): verified`
  - `Nightly compatibility: portable`
  - Audit verified: `Data namespaces: ['minecraft', 'tempad']`, `Asset dirs: ['assets/tempad/items']`, `Any ARR asset files: []`, `features = ["testing"]` only in `[dev-dependencies]`.

## Headless Live Spec

- `tests/headless_spec.json` updated with live probes:
  - `give @p tempad:tempad 1`
  - `give @p tempad:location_card 1`
  - `setblock 0 65 0 tempad:metronome`, `setblock 1 65 0 tempad:workstation`, `setblock 2 65 0 tempad:timedoor_marker`
  - `tempad status`, `tempad save home`, `tempad list`, `tempad open home`, `tempad close`
- Status: **pending** orchestrator wave-level `horizon-launcher native-build`.
