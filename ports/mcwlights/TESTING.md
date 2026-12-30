# Testing: Macaw's Lights and Lamps (`mcwlights`)

- **Mode:** `native` (`ARR_USE_JAR`)
- **Declared Blocks:** `140` (`expected_items = 140`)
- **Target Horizon:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC `26.4.1`)
- **Output Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/mcwlights.hmod` (225,336 bytes, SHA-256 `30a253df55654fa70a591c20c3689d82a273987da824679df060249bb61ff816`)
- **Upstream Jar Layer:** `mcw-lights-1.1.5-mc1.21.1neoforge.jar` (SHA-512 `a6e1c4419b70...`, verified via `[[jar]]`, `take = ["assets/mcwlights", "data/mcwlights/tags", "data/minecraft/tags"]`)

## Deep Audit Fixes Applied (MC 26.4.1 + `javap`-verified)

1. **Recipes (140/140):** Dropped `data/mcwlights` from `[[jar]]` `take` and converted all 140 upstream 1.21.1 recipes (319 `{"item": ...}`, 48 `{"tag": ...}`, 5 list-of-dict OR ingredients) to MC 26.4.1 flat strings / `#tag` strings / string arrays (0 dict ingredients, 0 `#c:` tags).
2. **Advancements (14/14):** Converted `conditions.recipe` -> plural `conditions.recipes`, flattened `inventory_changed` single-element `items` arrays, fixed all 16 `*_ceiling_lamp` -> `*_ceiling_light` reward typos in `lamps_ceilings.json`, and fixed invalid `has_the_recipe` targets (`minecraft:copper_ingot`, `gold_ingot`, `iron_ingot`, `redstone_lamp`, `torch`) so all 140 recipes are cleanly covered.
3. **Loot tables (140/140):** Emitted all 140 clean-room MC 26.4.1 block loot tables (136 simple with int `rolls: 1`, `condition: {type: "minecraft:survives_explosion"}`, `random_sequence`; 4 slab tables matching vanilla `26.4.1.jar` `oak_slab.json` verbatim with entry `modifier: [{type: "minecraft:set_count", condition: {type: "minecraft:match_block", blocks, state: {type: "double"}}, count: 2}, {type: "minecraft:explosion_decay"}]`, no `bonus_rolls`).
4. **Model compat overrides (10/10):** Fixed removed MC 26.4.1 `chain` model & texture: `copper_chain.json` and `golden_chain.json` inherit `minecraft:block/template_chain` with `textures.texture`; all 8 `*_wall_lantern.json` models use `minecraft:block/iron_chain` instead of missing `minecraft:block/chain`.
5. **Atlas (`assets/minecraft/atlases/blocks.json`):** Listed all 66 `mcwlights` block/item textures (`minecraft:single`).
6. **Java bytecode parity fixes (`rules.rs` + `lib.rs`):**
   - `DoubleStreet.getStateForPlacement`: `getHorizontalDirection().getCounterClockWise()` (was `opposite()`).
   - `WallLamp`, `WallLantern`, `WallCandle`, `DoubleCandle`, `TripleCandle`: `getHorizontalDirection().getOpposite()` (was `clicked_face`).
   - `LowCandleHolder.useItemOn` (all 21 candle blocks): pass through when holding the same block item (`if held_same_item { return false; }`).
   - `WallLamp.useItemOn` dyeing: removed spurious `LEVER_CLICK` sound on dye (Java plays no sound).
   - `TorchObject.canSurvive`: explicitly reject `AttachFace::Ceiling`.

## Automated Verification (`bash ports/mcwlights/check.sh`)

| Stage | Result | Notes |
| --- | --- | --- |
| 1/4 Logic unit tests (`tests/logic`) | **17 passed, 0 failed** | 0 warnings. Adds `Facing::counter_clockwise`, candle same-item passthrough, `torch_can_survive`, `wall_facing` opposite, all-140 structural invariants, and sound/dye round trips. |
| 2/4 `FakeHost` SDK tests (`mod`) | **7 passed, 0 failed** | 0 warnings. Adds `run_mod_command` with `CommandArgumentValue::Id` & `String`, `CommandSource::Console`, `DoubleStreet`/`Wall*` facing, and torch/tiki survival rules. |
| 3/4 Content build (`tools/build_content.py`) | **OK** | 140 blocks, 140 item defs, 140 MC 26.4.1 loot tables, 140 flat recipes, 14 advancements (140/140 coverage), 10 model compat overrides, 66 atlas entries, 1 creative tab. Self-verifies zero ARR leaks. |
| 4/4 Pack & check (`cargo-horizon-mod`) | **OK (portable)** | 0 warnings in `build.log`, `jar mcwlights 1.1.5 (a6e1c4419b70): verified`, `horizon-mod check` pass. |
| `texture_audit.py mcwlights` | **tex=100% ok=True** | `blk=140/140 itm=140/140 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`. |

## Archive Audit (`dist/mcwlights.hmod`)

- 593 total entries, 225,336 bytes
- **0 forbidden asset dirs** (`/textures/`, `/sounds/`, `/lang/`, `/blockstates/`)
- **0 byte-identical jar asset leaks**
- **0 foreign data namespaces**
- **140/140 recipes:** 0 dict ingredients, 0 `#c:` tags
- **140/140 loot tables:** 0 non-26.4.1 schema
- **14/14 advancements:** 0 singular `recipe` keys, 140/140 reward coverage
- **66/66 atlas entries** in `assets/minecraft/atlases/blocks.json`
- **0 hard blockstate mismatches** across all 140 jar blockstates vs declared Horizon `state_properties`/templates

## Headless Live Spec (`tests/headless_spec.json`)

Updated for open-air `y=100`:
- Verifies `mcwlights stats` (`"140 blocks"`) and `mcwlights info` across soul tiki (`max_light=10`), double street lamp (`tall=true`), wall lamp (`dyeable=true`), copper chain (`max_light=0`), and unknown ID.
- Places 14 diverse blocks across categories at `y=100` (lamp, wall lamp, lantern, wall lantern, copper chain, golden chain, tiki torch, framed torch, candle holder, paper lamp, double street lamp, ceiling light, double glowstone slab, lava lamp) with full state-property `assert_block`.
- Exercises `give` + `loot give @s mine` + `assert_inventory` on `white_lamp`, `glowstone_slab[type=double]` (`min: 2`), and `lava_lamp`.
- Forbids `failed to load mod.*mcwlights`, `panicked at.*mcwlights`, `unknown field`, `unknown block.*mcwlights`, `recipes: invalid ingredient`, `invalid data file`, and `using the missing texture for mcwlights:`.
