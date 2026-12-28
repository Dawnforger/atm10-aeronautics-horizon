# Testing — Productive Metalworks (`productivemetalworks`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR` (0 upstream assets in `mod/assets/` or `.hmod`; `[[jar]]` takes `assets/productivemetalworks` from the player's local verified jar)
- **Target Horizon build:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC 26.4.1)

## Automated Checks Run

1. **Pure-Rust logic tests (`tests/logic`):** `9 passed; 0 failed`
   - Mod ID & catalog counts (16 colors, 44 fluids, 11 simple items, 14 base alloys)
   - Valid 3×3 liquid-coil and high-powered energy-coil foundry multiblock detection (optional corners, tank/drain/window/capacitor discovery, capacity calculation)
   - Rejection of mixed heating coils and duplicate controllers
   - Lava (1500 C, speed 0.5, 0.2 mB/tick) melting iron ingot, temperature gating blocking heavy core, and high-powered coil (3000 C, speed 1.0, 40 FE/tick) melting heavy core
   - Fluid alloying for brass, steel, and netherite
   - Casting Table / Basin cooling (`ceil(amount / 4.0)` ticks), reusable ingot cast, consumed cast creation, obsidian basin casting, and empty bucket fill rule
   - Foundry Tank gravity transfer (4000 mB cap), Capacitor storage (40000 FE cap), and Tap 10-tick redstone polling
   - Unit map formatting (`molten_iron 920` -> `1 block, 1 ingot, 2 nugget (920 mB)`) and `/pmw` command parsing
   - Bucket↔fluid lookup, entity melting (`minecraft:player` -> 10 mB `meat`), `move_first`/`drain_first`, and compact fluid/slot encode/decode roundtrips

2. **FakeHost & SDK unit tests (`mod`):** `6 passed; 0 failed`
   - `registers_cleanly_on_fake_host`
   - `commands_respond_with_real_data`
   - `command_handlers_cover_all_subcommands`
   - `fluid_models_build_for_all_44_fluids`
   - `nbt_roundtrips_preserve_state` (FoundryState, CastingState)
   - `fake_host_exercises_state_and_registration` (TankState, CapacitorState, TapState NBT roundtrips + status formatting)

3. **Content generation (`tools/build_content.py`):**
   - `blocks=104`, `items=11`, `fluids=44` (plus 44 flowing + 44 buckets), `recipes=131`, `loot_table=104`, `tags=15`, `assets_copied=0`
   - Zero foreign namespaces (`mod/data/productivemetalworks/` only)
   - All `"sounds"` values are real vanilla block IDs (`minecraft:bricks`, `minecraft:glass`, `minecraft:stone`, `minecraft:copper_block`, `minecraft:iron_block`, `minecraft:clay`, `minecraft:slime_block`)

4. **Horizon pack & check:**
   - Project-dir `cargo-horizon-mod horizon-mod check`: **PASS** (`384` API items, **Nightly compatibility: portable**)
   - `cargo-horizon-mod horizon-mod build`: **PASS** (built `productivemetalworks.hmod` and `native/0342a42bd827/libproductivemetalworks.so`)
   - Archive ARR audit on `dist/productivemetalworks.hmod`: **PASS** (`TOTAL=417 assets=0 blocks=104 items=11 fluids=44 recipes=131 loot=104 tags=15 rs=4`)
   - `cargo-horizon-mod horizon-mod check dist/productivemetalworks.hmod`: **Fails with `not found by SHA-512`** because `productivemetalworks-1.21.1-1.15.1.jar` is CurseForge-only (not indexed on Modrinth) and no `edge.forgecdn.net` `url` is pinned in `[[jar]]`.

## Headless Verification

- Spec prepared in `tests/headless_spec.json` (checks `pmw info`, `pmw unit productivemetalworks:molten_iron 920`, `pmw alloys`, giving `black_foundry_controller` and `molten_iron_bucket`, and placing `casting_table`).
- Pending orchestrator wave-level `horizon-launcher native-build` (workers do not run `native-build`).
