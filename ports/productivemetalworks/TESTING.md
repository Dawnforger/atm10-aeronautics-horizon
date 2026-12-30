# Testing — Productive Metalworks (`productivemetalworks`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR` (0 upstream textures/models/sounds/lang in `mod/assets/` or `.hmod`; `[[jar]]` takes `assets/productivemetalworks` from the player's local verified jar)
- **Target Horizon build:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC 26.4.1)
- **Declared blocks:** `104` (`0` `minecraft:furnace` templates — down from `16`!)

## Fixes Applied in Wave 3 Audit

1. **Eliminated all 16 `minecraft:furnace` templates & aligned all 104 blockstate schemas to upstream jar:**
   - All 16 `*_foundry_controller`: switched from `"template": "minecraft:furnace"` to `"template": "minecraft:stone"` with explicit `state_properties: { facing: [north,south,east,west], attached: boolean }`, default `{ facing: north, attached: false }`.
   - All 83 other facing blocks (16 `*_fire_bricks`, 16 `*_foundry_tank`, 16 `*_foundry_drain`, 16 `*_foundry_window`, 16 `*_foundry_capacitor`, `casting_table`, `casting_basin`, `foundry_tap`): added `state_properties: { facing: [north,south,east,west] }`, default `{ facing: north }`.
   - All 3 heating coils (`liquid_heating_coil`, `powered_heating_coil`, `high_powered_heating_coil`): added `state_properties: { attached: boolean }`, default `{ attached: false }`.
   - `meat_block`: added `state_properties: { axis: [x,y,z], meat_bites: [0..7] }`, default `{ axis: y, meat_bites: "0" }`.
   - `fire_clay`: kept property-less (`{}` matches upstream).
2. **Generated reproducible clean-room MC 26.4.1 assets in `tools/build_content.py` (previously wiped on every run!):**
   - All **159** `assets/productivemetalworks/items/*.json` (104 block items + 11 standalone items + 44 fluid buckets using `minecraft:item/lava_bucket` / `minecraft:item/bucket`).
   - 2 clean-room bare-parent alias models (`models/block/block.json`, `models/item/generated.json`) resolving upstream `"parent": "block/block"` and `"parent": "item/generated"`.
   - `assets/minecraft/atlases/blocks.json` listing all **106** non-GUI jar textures (`block/`, `block/fluid/`, `item/`) as `minecraft:single` entries.
3. **Runtime placement & formation blockstate sync (`mod/src/game.rs`, `mod/src/lib.rs`):**
   - Added `game::placement_facing`, `game::state_with_horizontal_facing`, and `game::set_block_prop`.
   - Implemented `state_for_placement` on `ControllerPart`, `TankPart`, `CapacitorPart`, `TapPart`, `CastingPart`, plus a `FacingPart` (`r.block_part`, non-BE blocks only) for the 48 `fire_bricks` / `foundry_drain` / `foundry_window` blocks.
   - `ControllerPart::block_entity_tick` now updates live `attached` blockstate property (`true`/`false`) on the controller and floor heating coils when multiblock formation state changes.

## Automated Checks Run

1. **Pure-Rust logic tests (`tests/logic`):** `9 passed; 0 failed`
2. **FakeHost & SDK unit tests (`mod`):** `7 passed; 0 failed` (added `placement_facing_maps_yaw_toward_player`)
3. **Content generation (`tools/build_content.py`):** `blocks=104, items=11, fluids=44, recipes=131, tags=15, item_defs=159, atlas_sources=106, assets_copied=0`
   - Zero foreign namespaces, zero required foreign tag entries, zero bad MC 26.4.1 loot entries, zero foreign recipe refs.
4. **Texture audit (`scaffold/texture_audit.py productivemetalworks`):**
   - `tex=100% ok=True blk=104/104 itm=115/115 furn=0 fb=0 ldr=0(up:44) mtex=0 arr=0`
5. **Horizon pack & check:**
   - Project-dir `cargo-horizon-mod horizon-mod check`: **PASS** (`429` API items, **Nightly compatibility: portable**)
   - `cargo-horizon-mod horizon-mod build`: **PASS** (`dist/productivemetalworks.hmod`: `241,407` B, `579` entries, SHA-256 `05f2e92106117ef6a64a4b849218ebbf0165070a377c596bb0f6fbe1724ee034`)
   - Archive audit: `blocks=104 furn=0 items=11 fluids=44 item_defs=159 atlas=106 pngs=0 langs=0`
   - `cargo-horizon-mod horizon-mod check dist/productivemetalworks.hmod`: fails only on expected Modrinth SHA-512 lookup for CurseForge-only jar `4057f946fe94`.

## Headless Verification

- Updated `tests/headless_spec.json` (open-air `y=100` clearance, stone floor at `y=99`):
  - Tests all `/pmw` commands (`info`, `unit`, `alloys`, `cooling`, `recipe`, `help`).
  - Gives `black_foundry_controller`, `molten_iron_bucket`, `meat_bucket`.
  - Places 15 representative blocks including **formerly-furnace-template** `black_foundry_controller[facing=south,attached=false]` and `red_foundry_controller[facing=south,attached=true]`, plus tank/drain/window/capacitor/fire_bricks/casting_table/casting_basin/foundry_tap/3 heating coils/fire_clay/meat_block.
  - Asserts `loot give @p mine` drops (`Dropped 1 [`) on 6 blocks.
  - Forbidden log patterns include `recipes: invalid ingredient` and `invalid data file` (removed `using the missing texture for productivemetalworks:` per `@verifier` #328 because Horizon logs 2 benign pre-pack early-pass warnings for `molten_metal`/`molten_metal_flow` before loading `[[jar]]` sprites; visual check PASSED 13/13 with 0 magenta pixels and 0 `texture_warnings`).
- Ready for `@verifier` `wave_verify.py` re-run & approval (no rebuild needed).
