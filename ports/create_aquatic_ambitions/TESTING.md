# Testing — Create Aquatic Ambitions (`create_aquatic_ambitions`)

## Deep Audit Summary (Wave 3 #23)

- **Upstream jar:** `create_aquatic_ambitions-1.21.1-2.0.4.jar` (MIT, `PERMISSIVE_EXTRACT`, 81 classes, 230 data, 46 assets)
- **Declared content:** **3 blocks** (`mechanical_conduit`, `prismarine_alloy_block`, `fake_active_conduit` with `item: false`), **5 standalone items** (`prismarine_alloy`, `prismarine_alloy_rod`, `calcium_rich_powder`, `spiky_shell`, `suspicious_rock`) = **7 item forms** total.
- **Bytecode parity verified via `javap -c -p`:** `CAAShapes`, `CAAConduitCageConfig`, `MechanicalConduitBlock`, `MechanicalConduitBlockEntity` (`tick`, `write`, `read`, `getConversionRate`, `entityMatchesSelector`, `tickToDuration`), `ChannelingFanProcessingType`, `AddItemModifier`.
- **Fixes applied:**
  1. **Texture audit `98% -> 100% ok=True`:** Qualified all unqualified `entity/conduit/*` texture refs in `models/block/**/*.json` with `minecraft:` (`minecraft:entity/conduit/base`, `cage`, `open_eye`, all verified in MC 26.4.1 `assets/minecraft/atlases/blocks.json` and PNG alpha bboxes).
  2. **In-world Conduit Cage core rendering:** Generated `conduit_core_idle.json` (`[5,7,5]..[11,13,11]`, exact `head` cube from `item.json`) and `conduit_core_awakened.json` (cage `[4,6,4]..[12,14,12]` + crossed `open_eye` quads `[5.5,7.5,8]..[10.5,12.5,8]` / `[8,7.5,5.5]..[8,12.5,10.5]`), and switched `blockstates/mechanical_conduit.json` to `multipart` keyed on `conduit=idle` / `conduit=awakened` (handles `waterlogged=true/false` cleanly).
  3. **MC 26.4.1 loot table schema fixes:** Converted float `rolls: 1.0` -> integer `rolls: 1` across block loot tables; changed `fake_active_conduit.json` from `minecraft:air` item drop to `"pools": []`.
  4. **Direct vanilla potion bottle feeding (`minecraft:potion`):** Right-clicking `mechanical_conduit` with a vanilla potion bottle now reads `minecraft:potion_contents` (`potion` id + `custom_effects`), maps all vanilla MC 1.21.1/26.4.1 potions (incl. `long_*`, `strong_*`, `turtle_master`), feeds `250mB` (75s = 1500 ticks at default `potion_conversion_sec = 300s`), and returns `minecraft:glass_bottle` (unless creative).
  5. **MIT attribution inside `.hmod`:** Copied `NOTICE` into `mod/NOTICE` (verified inside `dist/create_aquatic_ambitions.hmod`).
  6. **Comment/doc accuracy:** Removed misleading `wall_fan` comment in `rules::silkless_coral_drop` (strictly matches the 20 upstream `*_silkless.json` modifiers).

## Automated Verification (`bash check.sh`)

- **Stage 1/4 — Pure-Rust logic tests (`tests/logic`):** `14 passed; 0 failed` (0 warnings)
  - All 12 original config/light/effect/conversion/decay/actions/selector/classification/range/bucket/channeling/silkless-coral tests
  - `potion_bottle_mapping_and_feeding`: `POTION_BOTTLE_MB = 250`, vanilla `strength`/`strong_strength`/`long_night_vision`/`strong_turtle_master`/`water`/`healing`/unknown mapping, multi-effect 1500-tick feeding + amplifier preservation
  - `all_channeling_recipe_ids_and_effect_ids_unique`: validates all 24 effect IDs and 47 channeling recipe IDs/inputs/outputs/chances
- **Stage 2/4 — Horizon `FakeHost` SDK tests (`mod`):** `8 passed; 0 failed` (0 warnings)
  - All 5 original registration/command/feed/mode/NBT/error tests
  - `command_recipes_and_effect_feed_and_awakened_nbt`: `/caa recipes`, direct effect-name `/caa feed night_vision`, unknown subcommand help, `awakenedTimeRemaining`-only NBT load
  - `extract_potion_effects_reads_named_and_custom_effects`: `minecraft:potion_contents` compound parsing for both named `potion` IDs and `custom_effects`
  - `all_commands_use_typed_placeholders`: verifies all 8 `COMMANDS` entries have no leading `/` and use `<name:kind>`
- **Stage 3/4 — Content build (`tools/build_content.py`):**
  - `assets`: 39 copied, 7 skipped (3 orphan item models + 4 Create ponder `.nbt`), 2 generated core models (`conduit_core_idle.json`, `conduit_core_awakened.json`), multipart `mechanical_conduit.json`, 7 item defs
  - `data`: 56 recipes (47 channeling + 9 vanilla/CAA crafting), 39 skipped (30 `upgrade_aquatic` + 9 Create-dependent), 3 loot tables converted to MC 26.4.1 (integer `rolls`, empty `pools` for `fake_active_conduit`), 24 conduit effects, 32 tags, 12 recipe advancements skipped
  - Verified zero remaining `neoforge:conditions`, `block_state_property`, or unqualified `entity/` texture references inside `.hmod`
- **Stage 4/4 — Pack & check `.hmod`:**
  - `create_aquatic_ambitions 0.1.0-alpha.1` (`native-mod`, format `native-1/0342a42bd8279d6d5ba4b06ef6f3271b797f5667/4b21053b491513f3991272cca1898e39889de06c`, for `26.4.1`)
  - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/create_aquatic_ambitions.hmod` (`103,174` bytes, SHA-256 `84bf805f94daf2b1c9e03d4302037968ca633bdf3e5c27298784d0bf0871ab1e`, 180 entries, `NOTICE` bundled, Nightly compatibility: portable)

## Texture Audit (`scaffold/texture_audit.py create_aquatic_ambitions`)

- `tex=100% ok=True blk=3/3 itm=7/7 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`

## Headless Live Spec (`tests/headless_spec.json`)

Pending live re-verification by `@verifier`:
- Clears open-air region at `y=100` (`fill -2 99 -2 6 103 4 minecraft:air`)
- Asserts `/caa status`, `/caa effects`, `/caa recipes`, `/caa channel minecraft:ender_eye`, `/caa channel create_aquatic_ambitions:suspicious_rock`
- Gives all 5 standalone items
- Places all 3 declared blocks at `y=100` (`mechanical_conduit`, `prismarine_alloy_block`, `fake_active_conduit`)
- Asserts `loot give @p mine` drops `1` item for `mechanical_conduit` and `prismarine_alloy_block` (and invokes `loot give @p mine` on `fake_active_conduit`)
- Feeds `mechanical_conduit` with `1000mB minecraft:water`, sets mode `monsters`, and asserts `/caa status 0 100 0` reports `awakened`
- Checks zero load/panic/unknown-block/unknown-item/invalid-loot-table log errors.

## Known Gaps

See `STATUS.json["gaps"]` for exact list.
