# Testing: Fireproof Boats (`fireproofboats`)

- **Port ID:** `fireproofboats`
- **Mode:** `native` (`native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/4b21053b491513f3991272cca1898e39889de06c`, `portable`)
- **Asset Policy:** `ARR_USE_JAR` (zero upstream textures, models, sounds, or lang files in `mod/assets/` or `.hmod`; client-only `[[jar]]` verified by SHA-512)
- **Source Jar:** `fireproofboats-1.21.1-1.0.4.jar` (`9222f8abe4da9372e84f14be96f1f68991da93d07ce2552f9d0c197803d0ba86783ec42eed4b31328330c4baa8ea20cd35d40007b7a125f8582fed3c134deff8`)
- **Pinned `[[jar]]` URL:** `https://mediafilez.forgecdn.net/files/6426/55/fireproofboats-1.21.1-1.0.4.jar` (`take`: `assets/fireproofboats`, `assets/minecraft/textures/entity/boat`, `assets/minecraft/textures/entity/chest_boat`)

## Verification Run (`bash ports/fireproofboats/check.sh`)

- **Logic unit tests (`tests/logic`):** **11 passed, 0 failed** (`0.00s`)
  - Validated all mod & item IDs
  - Exact `FireBlock.getBurnOdds` table (nether woods = 0, overworld + bamboo woods = 20)
  - `BoatVariant` item/entity/tag round-trips & non-fireproof wood rejection
  - `WoodKind::parse` prefixes & `_planks` suffixes
  - `#minecraft:is_fire` damage types & `can_boat_in_fluid` rules
  - MC fluid surface height formula (source, flowing 1..7, falling 8+)
  - Lava buoyancy solver (submerged lift, surface stabilization, piloted drag, above-surface gravity)
  - `DropReplacementMatcher` nearest-match, item-type filtering, and TTL pruning
  - `/fireproofboats` command parser (all subcommands + error cases)
  - `ClientConfig` default (`change_lava_render_type = true`)
  - `format_check_result` and boat entity ID detection
- **FakeHost SDK tests (`mod`):** **6 passed, 0 failed** (`0.00s`)
  - `registers_cleanly_on_fake_host`
  - `blocks_fire_and_lava_damage_only_for_tracked_boats`
  - `creative_tab_adds_all_four_boats_to_tools_and_utilities`
  - `commands_register_and_dispatch_on_fake_host`
  - `pending_drop_replacement_lifecycle`
  - `entity_invulnerability_hook_respects_boat_tracking`
- **Content generation (`tools/build_content.py`):** clean-room `items=4 recipes=4 item_defs=4 jar_layer=already wired`
- **Package & check (`.hmod`):**
  - `dist/fireproofboats.hmod` — `31261 bytes`, SHA-256 `02fd9a12206cc967314053affee6613d64e23e5199e7e4954bb680459af4a9df`
  - `jar fireproofboats 1.21.1-1.0.4 (9222f8abe4da): verified`
  - `Nightly compatibility: portable`
  - Native library built: `mod/target/horizon-mod/native/0342a42bd827/libfireproofboats.so`

## Headless Live Verification

Pending orchestrator wave-level `horizon-launcher native-build` (per swarm instructions, native builds are not run by individual workers).

`tests/headless_spec.json` is prepared with live checks for:
- `/fireproofboats status` (`items=4`)
- `/fireproofboats list` (`fireproofboats:crimson_boat`)
- `/fireproofboats check minecraft:crimson_planks` (`fireproof=true`)
- `/fireproofboats check minecraft:oak_planks` (`fireproof=false`)
- `/give @p fireproofboats:crimson_boat 1` and `fireproofboats:warped_chest_boat 1`
- `/fireproofboats spawn crimson` (`Spawned Crimson Boat`)
- `/fireproofboats status` (`tracked_boats=1`)

## ARR Compliance Audit

Verified `.hmod` zip contents contain **only**:
- `horizon-mod.toml`, `Cargo.toml`, `Cargo.lock`, `uses.json`
- Clean-room Rust sources (`src/rules.rs`, `src/game.rs`, `src/lib.rs`)
- Clean-room Horizon 26.4.1 JSONs (`data/fireproofboats/horizon/item/*.json`, `data/fireproofboats/recipe/*.json`, `assets/fireproofboats/items/*.json`)
- Zero upstream PNG textures, item models, sounds, or lang files.
- `features = ["testing"]` is present only in `[dev-dependencies]`.

## Known Horizon 0342a42 API Gaps

1. **Custom `Boat$Type` enum:** Spawned boats use tagged `minecraft:oak_boat` / `minecraft:oak_chest_boat` backing entities (render with oak wood hull textures despite crimson/warped textures being wired via `[[jar]]`).
2. **Client lava render layer (`changeLavaRenderType`):** No client fluid render-layer hook exists in Horizon 0342a42; the config flag is tracked and toggleable via `/fireproofboats config`.
3. **Native boat fluid physics (`canBoatInFluid`):** Horizon's `boats/mod.rs::fluid_height()` checks `Fluid::Water` only, so lava buoyancy runs server-side via `entity_tick_post` rather than native client-predicted boat buoyancy.
4. **Common tag `#c:chests/wooden`:** Chest boat recipes use `minecraft:chest` so they load cleanly without a separate common-tag mod.
