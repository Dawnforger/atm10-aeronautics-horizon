# Testing: Tempad (`tempad`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR` (client-only `[[jar]]` referencing `tempad-1.21.1-3.0.4-all.jar`, `take = ["assets/tempad", "assets/tempad_static"]`; zero binary ARR assets copied into `mod/assets/` or `.hmod`)
- **Horizon target:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC `26.4.1`)

## Deep Audit Fixes Applied (vs `tempad-1.21.1-3.0.4-all.jar`)

1. **MC 26.4.1 loot tables (`tools/build_content.py`):** fixed all 5 block loot tables from legacy 1.21.1 format (`rolls: 1.0`, `bonus_rolls: 0.0`, `conditions: [{condition}]`) to exact Horizon 26.4.1 format (`rolls: 1` int, no `bonus_rolls`, singular `condition: {type: "minecraft:survives_explosion"}`).
2. **Upstream block properties (bytecode-verified via `javap`):**
   - `timedoor_projector`: `hardness 3.5 -> 3.0`, `resistance 6.0`
   - `workstation` & `workstation_child`: `hardness 3.5 -> 3.0`, `resistance 6.0 -> 1200.0`
   - `metronome`: `hardness 4.0 -> 3.0`, `resistance 6.0 -> 1200.0`, `light 6 -> 0` (no `lightLevel` in upstream `MetronomeBlock`)
3. **Recipes:** fixed `card_cheap` and `card_expensive` to use `"#minecraft:dyes"` (exists in Horizon 26.4.1) instead of `"minecraft:paper"`, matching upstream `c:dyes`. Verified 24/24 recipes use flat string ingredients and zero `#c:`/`neoforge:` tokens.
4. **Entity tag:** added `data/tempad/tags/entity_type/teleporting_not_supported.json` with `required: false` on `#c:bosses` and `#c:teleporting_not_supported`, plus `minecraft:end_crystal`.
5. **Advancements (25 clean-room MC 26.4.1):** added `data/tempad/advancement/tempad.json` (parent `minecraft:nether/summon_wither`, icon `id: "tempad:tempad"`, literal title/description since upstream jar lacks `advancements.tempad.*` lang keys) and 24 recipe unlock advancements using plural `"recipes"` in `minecraft:recipe_unlocked`.
6. **Block atlas:** added clean-room `assets/minecraft/atlases/blocks.json` listing all 61 non-GUI `tempad:block/*` and `tempad:item/*` textures from the jar (including `tempad:item/time_steel`, used as `chronomark` particle texture).
7. **Rust fixes (`rules.rs`, `game.rs`, `lib.rs`):**
   - Fixed `WalletState::insert` returning `TravelError::AlreadyOpen` when full -> added `TravelError::WalletFull` (`"Error: Card Wallet is full (18/18)"`).
   - Removed global `OnceLock` cache in `game.rs` (`item_name`/`block_name` now call `key.id(host)` directly).
   - Implemented `state_for_placement` on `MarkerPart` (`up` from pitch), `ProjectorPart` (`facing` opposite yaw), and `WorkstationPart` (`facing` opposite yaw).
   - Added projector charging via `use_item_on` with `chronon_cell`, `chronon_battery`, `creative_chronometer`, or `tempad` (previously started at `0/4000 Ch` with no charging path).
   - Fixed projector `triggered` state reset via `pending_block_props` when doors expire in `tick_all`, close via `/tempad close`, or toggle redstone in `neighbor_changed`.
   - Linked `workstation_child` clicks back to parent `workstation` using upstream counter-clockwise `workstation_child_offset(facing)`.
   - Skipped metronome draining for owners with `has_infinite_source` active.
   - Added `/tempad favorite <name:id>` command exposing `LocationBook::toggle_favorite`.

## Verification Run (`bash ports/tempad/check.sh`, EXIT=0)

- **1/4 Pure-Rust logic tests (`tests/logic`):** **12/12 passed** (0 warnings)
  - `ids_and_capacities_match_upstream`
  - `auto_charge_blacklist`
  - `chronon_store_bounds_transfer_and_infinite`
  - `generator_rates_and_metronome_boot_and_jump_start`
  - `location_book_and_travel_history`
  - `travel_policy_validation`
  - `workstation_upgrade_download_cycle`
  - `wallet_and_projector_reject_dynamic_locations` (now asserts `TravelError::WalletFull`)
  - `screening_modes_and_door_placement_and_expiry`
  - `marker_and_dim_helpers`
  - `placement_orientation_and_workstation_child_offset` (new)
  - `projector_capacity_and_error_messages` (new)
- **2/4 `FakeHost` SDK tests (`mod`):** **9/9 passed** (0 warnings)
  - `registers_cleanly_on_fake_host`
  - `command_syntax_uses_typed_args`
  - `world_state_save_open_and_close_door`
  - `fake_host_command_status_and_save`
  - `workstation_and_metronome_tick_through_world_state`
  - `world_state_door_expiry_and_close_clear_projector` (new)
  - `world_state_infinite_source_skips_metronome_drain` (new)
  - `world_state_workstation_child_resolves_parent` (new)
  - `fake_host_command_favorite_offset_screening_broadcast_charge` (new)
- **3/4 Content build (`tools/build_content.py`):**
  - Clean-room: `blocks=6 items=16 item_defs=21 atlas=61 loot=5 recipes=24 advancements=25 tags=6`
- **4/4 Pack & check (`cargo-horizon-mod build` + `check`):**
  - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/tempad.hmod` (`70,595` bytes, `111` entries, SHA-256 `33bf4af518aa1cb7b9026500b5a7a0ad5a1cc120293927c20ed3e0db22692533`)
  - `jar tempad 3.0.4 (8f577c902ed0): verified`
  - `Nightly compatibility: portable`
  - Static check on `.hmod`: `0` binary assets, `0` bad loot tables, `0` bad advancements, `0` bad recipes, `0` missing atlas entries, `0` blockstate mismatches, `0` bare foreign tags, `0` `cube_top` refs, `21` item defs, `features = ["testing"]` in `[dev-dependencies]` only.
- **Texture audit (`scaffold/texture_audit.py tempad`):**
  - `tex=100% ok=True  blk=6/6 itm=21/21 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`

## Headless Live Spec (`tests/headless_spec.json`)

- **44 steps**, open-air `y=100`:
  - Gives `tempad:tempad`, `location_card`, `chronon_battery`, `time_twister`, `card_wallet`, `screening_device`.
  - Places all **6** declared blocks (`chronomark`, `timedoor_marker`, `timedoor_projector`, `workstation`, `workstation_child`, `metronome`).
  - Immediate `loot give @p mine` assertions after each of the 5 loot-table blocks.
  - Exercises `status`, `save home`, `favorite home`, `list`, `offset 1 0 2`, `screening whitelist`, `broadcast`, `charge 500`, `open home`, `close`, `delete home`.
  - `forbidden_log_patterns`: `failed to load mod.*tempad`, `panicked at.*tempad`, `mod tempad: invalid data file`, `recipes: invalid ingredient.*tempad`, `using the missing texture for tempad:` (scoped to `tempad` for `invalid data file` / `recipes: invalid ingredient` because other mods in the shared wave build emit those strings).
- Status: **pending** `@verifier` live `wave_verify.py` + visual check.
