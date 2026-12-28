# Testing: Macaw's Lights and Lamps (`mcwlights`)

- **Mode:** `native` (`ARR_USE_JAR`)
- **Target Horizon:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC `26.4.1`)
- **Output Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/mcwlights.hmod` (119,537 bytes, SHA-256 `3a5195204d143080cdf1722d04682d908c6513c87b9c198893e223adeee43954`)
- **Upstream Jar Layer:** `mcw-lights-1.1.5-mc1.21.1neoforge.jar` (SHA-512 `a6e1c4419b70...`, verified via `[[jar]]`)

## Automated Verification (`bash ports/mcwlights/check.sh`)

| Stage | Result | Notes |
| --- | --- | --- |
| 1/4 Logic unit tests (`tests/logic`) | **14 passed, 0 failed** | Covers all 140 unique block IDs & exact category counts, standing (`LightBaseTall`) and hanging (`CeilingLight`) stacking state machines, toggle eligibility & held-same-item passthrough, toggle sounds & pitch jitter, redstone `neighborChanged` transitions, normal vs soul light emission (15/10/0), all 16 `DyeColor` parses, 38 fuel items (300t), tooltip assignments, tiki survival, torch face/facing placement, and wall facing. |
| 2/4 `FakeHost` SDK tests (`mod`) | **4 passed, 0 failed** | Verifies clean registration of all 140 blocks under `testing::with_mods`, `/mcwlights stats` + `/mcwlights info <block:id>` command registration & formatting, yaw-to-facing quadrants, and `Direction` name mapping. |
| 3/4 Clean-room content build (`tools/build_content.py`) | **OK** | Generates 140 `data/mcwlights/horizon/block/*.json`, 140 clean-room `assets/mcwlights/items/*.json` item model definition pointers, 4 clean-room MC 26.4.1 slab loot tables (`minecraft:match_block`), and 1 creative tab (`lights_tab.json`). Verifies zero upstream textures/models/sounds/lang/blockstates exist in `mod/assets/`. |
| 4/4 Pack & check (`cargo-horizon-mod`) | **OK (portable)** | Compiles `libmcwlights.so` against pinned Horizon `0342a42` SDK with zero compiler warnings in `mod`, verifies `[[jar]]` hash, and passes `horizon-mod check`. |

## Archive Audit

- 292 total entries in `dist/mcwlights.hmod`
- **0 ARR leaks** (no `/textures/`, `/models/`, `/sounds/`, `/lang/`, or `/blockstates/` files)
- **0 foreign namespaces** (all `data/` files live under `data/mcwlights/`)
- All `properties.sounds` values are real MC 26.4.1 block IDs: `minecraft:bamboo_planks`, `minecraft:glass`, `minecraft:iron_block`, `minecraft:iron_chain`, `minecraft:oak_planks`, `minecraft:shroomlight`.

## Headless Live Spec (`tests/headless_spec.json`)

Prepared for wave-level `horizon-launcher native-build` + `headless_test_runner.py`:
- Runs `mcwlights stats` and asserts `"140 blocks"`
- Runs `mcwlights info mcwlights:soul_oak_tiki_torch` and asserts `"max_light=10"`
- Gives `mcwlights:white_lamp` and `mcwlights:glowstone_slab`
- Places `mcwlights:white_lamp[part=base,lit=true,powered=false]` and `mcwlights:wall_lamp[facing=north,dye_color=cyan,lit=true,powered=false]` and asserts block placement
- Guards against `failed to load mod`, `panicked at`, `unknown field`, and `unknown block` log patterns.
