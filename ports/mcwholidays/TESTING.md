# Testing: Macaw's Holidays (`mcwholidays`)

## Verification Status

- **Asset policy:** `ARR_USE_JAR` — zero upstream textures, models, sounds, blockstates, or lang files are copied into `mod/assets/` or `dist/mcwholidays.hmod`.
  - Client assets are wired via `[[jar]]` in `mod/horizon-mod.toml` (`take = ["assets/mcwholidays"]`, verified SHA-512 `439c93fe0a8ca363898b3d3d85e0413d7988927ae0a2716e2c4deed9a4097607087abc09a7dc60ac726d7cab9491d444e296ee57e5f0708ddb8951df2ac911a2`).
  - `mod/assets/` contains 335 clean-room 26.4.1 item model pointers (`assets/mcwholidays/items/*.json`) plus 1 clean-room synthesized 16×16 RGBA placeholder (`assets/mcwholidays/textures/block/ornaments.png`, generated from scratch via `struct`/`zlib` in `tools/build_content.py` — this file does not exist in the upstream jar). It satisfies the dead default key in upstream's 4 `block/parent/ornament_*garland*` parent models; all 32 child ornament garland models override keys `1` and `particle` with their actual jar textures (`blue_ornaments`, `golden_ornaments`, `red_ornaments`, `silver_ornaments`, `spruce_leaves`, `snowy_spruce_leaves`).
- **Static Texture Audit (`scaffold/texture_audit.py mcwholidays`):** **PASS**
  - `tex=100% ok=True blk=334/334 itm=335/335 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`
- **Check script:** `bash ports/mcwholidays/check.sh` -> **PASS** (exit 0)
  1. Pure-Rust logic tests (`tests/logic`): **15 passed, 0 failed** (0 warnings)
     - Constants & catalog integrity (334 blocks, 335 items, 327 recipes, 334 loot tables, 83 advancements, 2 tabs)
     - Disjointness & strict sorting across all 285 Part-wired blocks
     - Ghost 3-cycle, bat 2-cycle, all 5 stocking color pairs symmetric toggle + `BlockToggleInfo` coverage + closed-cycle termination
     - String lights `twinkle` toggle (21 blocks)
     - `Facing` rotation, opposite, axis, step, and Minecraft yaw conversion
     - Placement orientation rules matching Java classes (`Clockwise`, `Horizontal`, `Opposite`, `FaceAttached`)
     - `Garland` stair-corner shape solver (`straight`, `inner_left`, `inner_right`, `outer_left`, `outer_right`) — exhaustive across all 4 facings and front/back neighbor precedence
     - `SlimCane` vertical segment stacking (`bottom` / `top`)
     - ID validation and facing state selector formatting edge cases
  2. Horizon FakeHost SDK tests (`mod`): **11 passed, 0 failed** (0 warnings)
     - Registration counts & part catalog sanity on `FakeHost`
     - `/mcwholidays info`, `/mcwholidays lookup <id:id>` (both `String` and `Id` argument variants), unknown subcommand & missing arg usage responses, `/mcwholidays toggle <x:integer> <y:integer> <z:integer>`
     - Lookup descriptions across all special families (15 toggle-swap, 21 string lights, 48 garlands, 4 slim canes, 14 flammable leaves, cobweb, unmeltable snow, candy cane, decorative default)
     - `UnmeltableSnowPart::random_tick` returns `Flow::Cancel`
     - `FlammableLeavesPart` & `FaceAttachedPart { flammable: true }` return `(60, 30)` (`ignite`, `burn`)
     - `SixDirectionalWebPart::entity_inside` queues `EntityWrite::StuckIn([0.25, 0.05000000074505806, 0.25])`
     - `ToggleInfoItemPart::tooltip` appends gray (`0xFFAAAAAA`) translatable `mcwholidays.toggle.desc` with upstream fallback `"Use the block to cycle decorative variants"`
     - `PlacementOrient` rules verification
  3. Content build (`tools/build_content.py`): **PASS**
     - 334 clean-room block declarations (`data/mcwholidays/horizon/block/*.json`), verified 0 blockstate property mismatches across all 334 blocks
     - 1 standalone food item (`data/mcwholidays/horizon/item/candy_cane.json`: nutrition 2, saturation 0.8, consume 0.8s)
     - 2 creative tabs (`mcwholidays` = 79 Halloween items, `christmas` = 248 Christmas items; 8 alternate toggle-variant items intentionally omitted matching upstream `TabInit`)
     - 335 clean-room item model pointers (`assets/mcwholidays/items/*.json`) + 1 clean-room synthesized `textures/block/ornaments.png` placeholder
     - 327 recipes normalized to Horizon 26.4.1 plain string ingredients (`#minecraft:planks` only tag ref, 0 missing refs)
     - 334 loot tables normalized to Horizon 26.4.1 schema (`unmeltable_snow.json` converted to int `rolls: 1`, no `bonus_rolls`, pool/entry singular `condition`, `term: "minecraft:tool/can_silk_touch"`, entry singular `modifier` with int `count`)
     - 83 advancements normalized to Horizon 26.4.1 schema (`items` flat string instead of single-element array, plural `recipes` instead of singular `recipe`)
     - 10 vanilla tags (`data/minecraft/tags/`)
  4. Pack & check `.hmod`: **PASS**
     - `dist/mcwholidays.hmod` (498,145 bytes, SHA-256 `a31df73d66c8abcb123bb9e3abce17ea9ec8339eba458abcbd93f3de13b34193`)
     - `Nightly compatibility: portable`
     - `jar mcwholidays 1.1.2 (439c93fe0a8c): verified`

## Package Hygiene Audit

- Assets in `.hmod`: **336** (`335` clean-room `assets/mcwholidays/items/*.json` + `1` clean-room synthesized `assets/mcwholidays/textures/block/ornaments.png` placeholder)
- ARR leaks (`arr_leaks.count`): **0**
- Data namespaces in `.hmod`: `mcwholidays`, `minecraft` (`data/minecraft/tags` only)
- Invalid sound-group names / blockstate mismatches in `horizon/block/*.json`: **0**
- 1.21.1 remnants in loot tables (`bonus_rolls`, `conditions`, `functions`, `block_state_property`, `function:`, `add: false`): **0**
- 1.21.1 remnants in recipes (`"item":`, `"tag":`, `neoforge:conditions`): **0**
- 1.21.1 remnants in advancements (singular `recipe`, list `items`): **0**
- `features = ["testing"]` in `mod/Cargo.toml`: **only in `[dev-dependencies]`**

## Deep Upstream Java Audit (`javap` across all 107 classes)

- Scanned all non-getter/shape/placement methods across all 107 classes in `mcw-holidays-1.1.2-mc1.21.1neoforge.jar`.
- Confirmed all 49 non-Part-wired blocks are pure vanilla-template blocks (candy cane blocks/slabs/stairs, carved/lit pumpkins, cobwebs, icicles, mistletoe, pines, snowy grass/ferns, snowy grass block).
- Verified `Garland.isBlockStairs` checks `instanceof Garland`, matching our `rules::is_garland`.
- Verified `SixDirectionalLeaves` and all `BlockInit$1..$7` return `getFlammability = 30`, `getFireSpreadSpeed = 60`, matching `rules.rs`.
- Aligned `ToggleInfoItemPart::tooltip` fallback text verbatim with `en_us.json` (`"Use the block to cycle decorative variants"`).

## Headless Live Spec (`tests/headless_spec.json`)

- Status: **pending** (expanded to 42 steps at open-air `y=100` with stone support under `unmeltable_snow`; awaits `@verifier` `wave_verify.py` re-run)
- Live checks configured:
  - `mcwholidays info` -> asserts `334 blocks`
  - `mcwholidays lookup` on `ghost`, `blue_string_lights`, `garland`, `candy_cane`
  - `give @p mcwholidays:candy_cane 4`
  - Open-air `y=100` placement of 12 diverse blocks (`ghost`, `bat_sleeping`, `red_stocking`, `blue_string_lights`, `orn_red_garland`, `white_orn_blue_wavy_garland`, `blue_candy_cane_slim`, `lit_friendly_pumpkin`, `unmeltable_snow[layers=3]`, `pyramid_cobweb`, `snowy_oak_leaves_carpet`, `big_red_present`)
  - Full `ghost` 3-cycle (`ghost -> happy_ghost -> haunting_ghost -> ghost`), `bat_sleeping -> bat_awake`, `red_stocking -> couple_red_stockings`, `blue_string_lights` `twinkle=true`
  - `loot give @p mine` on `orn_red_garland` (`4 100 0`), `unmeltable_snow` (`8 100 0`), and `big_red_present` (`11 100 0`) with immediate assertions
  - Forbidden log patterns: load failure, panic, `Part is attached twice`, `unknown sound block`, `recipes: invalid ingredient`, `invalid data file`, `using the missing texture for mcwholidays:`

## Known Gaps

1. Custom per-block Java `VoxelShape` hitboxes/selection outlines are not transcribed; non-colliding blocks declare empty `collision_shapes` and decorative blocks set `occludes: false`.
2. Upstream `FuelItemBlock` (`getBurnTime = 120`) is unused in `ItemInit` and preserved only as a documented constant in `rules.rs`.
3. Expanded live headless run & visual block check await `@verifier`.
