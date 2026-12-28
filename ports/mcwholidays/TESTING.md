# Testing: Macaw's Holidays (`mcwholidays`)

## Verification Status

- **Asset policy:** `ARR_USE_JAR` — zero upstream textures, models, sounds, blockstates, or lang files are copied into `mod/assets/` or `dist/mcwholidays.hmod`.
  - Client assets are wired via `[[jar]]` in `mod/horizon-mod.toml` (`take = ["assets/mcwholidays"]`, verified SHA-512 `439c93fe0a8ca363898b3d3d85e0413d7988927ae0a2716e2c4deed9a4097607087abc09a7dc60ac726d7cab9491d444e296ee57e5f0708ddb8951df2ac911a2`).
  - Only clean-room 26.4.1 item model pointer files (`assets/mcwholidays/items/*.json`, 335 files) exist inside `mod/assets/`.
- **Check script:** `bash ports/mcwholidays/check.sh` -> **PASS** (exit 0)
  1. Pure-Rust logic tests (`tests/logic`): **12 passed, 0 failed** (0 warnings)
     - Constants & catalog integrity (334 blocks, 335 items, 327 recipes, 334 loot tables, 83 advancements, 2 tabs)
     - Disjointness & strict sorting across all 285 Part-wired blocks
     - Ghost 3-cycle (`ghost -> happy_ghost -> haunting_ghost -> ghost`)
     - Bat 2-cycle (`bat_sleeping <-> bat_awake`)
     - All 5 stocking color pairs symmetric toggle + `BlockToggleInfo` coverage
     - String lights `twinkle` toggle (21 blocks)
     - `Facing` rotation, opposite, axis, step, and Minecraft yaw conversion
     - Placement orientation rules matching Java classes (`Clockwise`, `Horizontal`, `Opposite`, `FaceAttached`)
     - `Garland` stair-corner shape solver (`straight`, `inner_left`, `inner_right`, `outer_left`, `outer_right`)
     - `SlimCane` vertical segment stacking (`bottom` / `top`)
  2. Horizon FakeHost SDK tests (`mod`): **8 passed, 0 failed** (0 warnings)
     - Registration counts & part catalog sanity on `FakeHost`
     - `/mcwholidays info`, `/mcwholidays lookup <id:id>`, `/mcwholidays toggle <x:integer> <y:integer> <z:integer>`
     - `UnmeltableSnowPart::random_tick` returns `Flow::Cancel`
     - `FlammableLeavesPart` & `FaceAttachedPart { flammable: true }` return `(60, 30)` (`ignite`, `burn`)
     - `SixDirectionalWebPart::entity_inside` queues `EntityWrite::StuckIn([0.25, 0.05000000074505806, 0.25])`
     - `ToggleInfoItemPart::tooltip` appends gray (`0xFFAAAAAA`) translatable `mcwholidays.toggle.desc` with fallback
     - `PlacementOrient` rules verification
  3. Content build (`tools/build_content.py`): **PASS**
     - 334 clean-room block declarations (`data/mcwholidays/horizon/block/*.json`)
     - 1 standalone food item (`data/mcwholidays/horizon/item/candy_cane.json`: nutrition 2, saturation 0.8, consume 0.8s)
     - 2 creative tabs (`mcwholidays` = 79 Halloween items, `christmas` = 248 Christmas items)
     - 335 clean-room item model pointers (`assets/mcwholidays/items/*.json`)
     - 327 recipes normalized to Horizon 26.4.1 plain string ingredients
     - 334 loot tables normalized (`unmeltable_snow.json` `block_state_property` -> `match_block`, `block` -> `blocks`, `properties` -> `state`)
     - 83 advancements and 10 vanilla tags (`data/minecraft/tags/`)
  4. Pack & check `.hmod`: **PASS**
     - `dist/mcwholidays.hmod` (498,019 bytes, SHA-256 `f8b06fc8770b518405fe249c17d49efa335a4cfe0f3e9586ef30857402b82e17`)
     - `Nightly compatibility: portable`
     - `jar mcwholidays 1.1.2 (439c93fe0a8c): verified`

## Package Hygiene Audit

- Non-pointer files under `assets/` in `.hmod`: **0**
- Data namespaces in `.hmod`: `mcwholidays`, `minecraft` (`data/minecraft/tags` only)
- Invalid sound-group names in `horizon/block/*.json`: **0** (all use real vanilla block IDs)
- `block_state_property` remaining in loot tables: **0**
- 1.21.1 `{"item": ...}` / `{"tag": ...}` dict ingredients remaining in recipes: **0**
- `neoforge:conditions` remaining in `data/`: **0**
- `features = ["testing"]` in `mod/Cargo.toml`: **only in `[dev-dependencies]`**

## Headless Live Spec (`tests/headless_spec.json`)

- Status: **pending** (native mod requires orchestrator wave-level `horizon-launcher native-build`)
- Live checks configured:
  - `mcwholidays info` -> asserts `334 blocks`
  - `mcwholidays lookup mcwholidays:ghost` -> asserts `toggle->mcwholidays:happy_ghost`
  - `give @p mcwholidays:candy_cane 4`
  - `setblock 0 64 0 mcwholidays:ghost[facing=east]`
  - `mcwholidays toggle 0 64 0` -> asserts `mcwholidays:happy_ghost`
  - Forbidden log patterns: load failure, panic, `Part is attached twice`, `unknown sound block`

## Known Gaps

1. Custom per-block Java `VoxelShape` hitboxes/selection outlines are not transcribed; non-colliding blocks declare empty `collision_shapes` and decorative blocks set `occludes: false`.
2. Headless live run awaits the orchestrator's wave-level `native-build`.
3. Upstream `FuelItemBlock` (`getBurnTime = 120`) is unused in `ItemInit` and preserved only as a documented constant in `rules.rs`.
