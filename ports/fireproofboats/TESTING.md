# Testing: Fireproof Boats (`fireproofboats`)

- **Port ID:** `fireproofboats`
- **Mode:** `native` (`native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/4b21053b491513f3991272cca1898e39889de06c`, `portable`)
- **Asset Policy:** `ARR_USE_JAR` (zero upstream textures, models, sounds, or lang files in `mod/assets/` or `.hmod`; client-only `[[jar]]` verified by SHA-512)
- **Source Jar:** `fireproofboats-1.21.1-1.0.4.jar` (`9222f8abe4da9372e84f14be96f1f68991da93d07ce2552f9d0c197803d0ba86783ec42eed4b31328330c4baa8ea20cd35d40007b7a125f8582fed3c134deff8`)
- **Pinned `[[jar]]` URL:** `https://mediafilez.forgecdn.net/files/6426/55/fireproofboats-1.21.1-1.0.4.jar` (`take`: `assets/fireproofboats`, `assets/minecraft/textures/entity/boat`, `assets/minecraft/textures/entity/chest_boat`)

## Deep Audit Fixes Applied

1. **Registered real client TOML config (`config/fireproofboats-client.toml`):** Wired `register_configs`, `config_loading`, and `config_reloading` (`ConfigKind::Client`, `[Client] changeLavaRenderType = true`) with clean-room TOML parser/formatter accepting both `changeLavaRenderType` and `change_lava_render_type`.
2. **Eliminated `[0.0, 0.0, 0.0]` bogus drop-replacement bug:** Replaced `boats: HashMap<u32, BoatVariant>` with `TrackedBoat { variant, last_pos }` updated on `spawn_boat`, `entity_join_level`, and `entity_tick_post`. `entity_leave_level(LeaveReason::Killed)` no longer fabricates `[0, 0, 0]` when `host.entity(id)` is unavailable, and `vehicle_destroy` falls back to `last_pos`.
3. **Normalized bare boat entity kind checks:** `rules::is_boat_entity_kind` now matches bare `"boat"`, `"chest_boat"`, `"raft"`, `"chest_raft"` in addition to `*_boat` / `*_chest_boat` / `*_raft` / `*_chest_raft`, ensuring consistent behavior across `entity_invulnerability_check` and `vehicle_destroy`.
4. **Simplified `BoatVariant::matches_backing_drop`** and accepted `boat`/`chest_boat` aliases in `/fireproofboats spawn <wood> [option]`.
5. **Fixed stale-message false positive in `tests/headless_spec.json`:** Previous spec passed step 13 (`tracked_boats=1`) by matching step 0's cached message even though step 12 actually printed `tracked_boats=2`. Replaced with non-stale, unique assertions covering all 4 items (`give` + `assert_inventory`), `list`, `check` (crimson/warped/oak/bamboo/boat item), `config` (camelCase + snake_case + status cross-check), all 4 `spawn` variants, and invalid `spawn oak` rejection.

## Verification Run (`bash ports/fireproofboats/check.sh`)

- **Logic unit tests (`tests/logic`):** **14 passed, 0 failed** (`0.00s`)
  - Validated mod/item IDs and exact `FireBlock.getBurnOdds` table (nether woods = 0, overworld + bamboo + unknown = 20)
  - `BoatVariant` item/entity/tag round-trips & non-fireproof wood rejection
  - `WoodKind::parse` prefixes & `_planks` suffixes
  - `#minecraft:is_fire` damage types & `can_boat_in_fluid` rules
  - MC fluid surface height formula (source, flowing 1..7, falling 8+)
  - Lava buoyancy single-tick step + 200-tick gravity-coupled convergence (deep source + flowing `level=5`)
  - `boat_spawn_pos` (fluid vs solid) and `DropReplacementMatcher` nearest-match, exact radius/TTL boundaries, and pruning
  - `/fireproofboats` command parser (all subcommands, `boat`/`chest_boat` aliases, camelCase/snake_case config keys, and error cases)
  - `ClientConfig` defaults and TOML round-trip/comments/section filtering/malformed fallback
  - `format_check_result` (planks + boat item) and bare/namespaced boat entity ID detection
- **FakeHost SDK tests (`mod`):** **10 passed, 0 failed** (`0.00s`)
  - `registers_cleanly_on_fake_host`
  - `blocks_fire_and_lava_damage_only_for_tracked_boats`
  - `creative_tab_adds_all_four_boats_to_tools_and_utilities`
  - `commands_register_and_dispatch_on_fake_host`
  - `pending_drop_replacement_lifecycle`
  - `entity_invulnerability_hook_respects_boat_tracking` (incl. bare `"boat"` and `"chest_boat"`)
  - `client_config_registers_loads_and_reloads`
  - `leave_and_destroy_use_last_pos_without_fabricating_origin`
  - `command_dispatch_ignores_foreign_roots_and_handles_list_check_config`
  - `boat_nbt_and_lava_level_helpers`
- **Content generation (`tools/build_content.py`):** clean-room `items=4 recipes=4 item_defs=4 jar_layer=already wired`
- **Package & check (`.hmod`):**
  - `dist/fireproofboats.hmod` — `34708 bytes`, SHA-256 `c43452728ec4bfd8cfdb05808b2763e6f2022eb91db9c0b8a69a0fd0fd6c8e27`
  - `jar fireproofboats 1.21.1-1.0.4 (9222f8abe4da): verified`
  - `Nightly compatibility: portable`
  - Native library built: `mod/target/horizon-mod/native/0342a42bd827/libfireproofboats.so`
- **Texture audit (`python3 scaffold/texture_audit.py fireproofboats`):**
  - `tex=100% ok=True blk=0/0 itm=4/4 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` (`visual: n/a`, 0 declared blocks)

## Headless Live Verification

Pending `@verifier` serialized `scaffold/wave_verify.py` run with the updated `tests/headless_spec.json` (43 steps).

## ARR Compliance Audit

Verified `dist/fireproofboats.hmod` contains only:
- `horizon-mod.toml`, `Cargo.toml`, `Cargo.lock`, `uses.json`
- Clean-room Rust sources (`src/rules.rs`, `src/game.rs`, `src/lib.rs`)
- Clean-room Horizon 26.4.1 JSONs (`data/fireproofboats/horizon/item/*.json`, `data/fireproofboats/recipe/*.json`, `assets/fireproofboats/items/*.json`)
- Zero upstream PNG textures, item models, sounds, or lang files.
- `features = ["testing"]` is present only in `[dev-dependencies]`.

## Known Horizon 0342a42 API Gaps

1. **Custom `Boat$Type` enum:** Spawned boats use tagged `minecraft:oak_boat` / `minecraft:oak_chest_boat` backing entities (render with oak wood hull textures despite crimson/warped textures being wired via `[[jar]]`).
2. **Client lava render layer (`changeLavaRenderType`):** `config/fireproofboats-client.toml` is registered, loaded, and live-reloaded, but no client fluid render-layer override hook exists in Horizon 0342a42.
3. **Native boat fluid physics (`canBoatInFluid`):** Lava buoyancy runs authoritatively via `entity_tick_post` rather than native client-predicted boat buoyancy.
4. **Common tag `#c:chests/wooden`:** Chest boat recipes use `minecraft:chest` so they load cleanly without a separate common-tag mod.
5. **Server-side lang keys:** Headless chat feedback displays `[item.fireproofboats.crimson_boat]` because `[[jar]]` `lang/en_us.json` is client-side (and upstream `en_us.json` contains `"Crimsom Boat with Chest"`).
