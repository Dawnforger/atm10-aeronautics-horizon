# Testing Report: Trash Cans (`trashcans`)

- **Mode:** `native` (`api = "0.2"`, `side = "both"`, Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)
- **Asset policy:** `ARR_USE_JAR` (zero upstream textures/models/sounds/lang files in `mod/` or `.hmod`; client-only `[[jar]]` layer wired via `cargo-horizon-mod use-jar` taking `assets/trashcans` and `assets/minecraft/atlases`)
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/trashcans.hmod` (36,665 bytes, SHA-256 `dbd0f702817ef95cfa9e2a8c178e809ad7ec14ca790bc8eebabbfa789a1d15bd`)
- **Compatibility:** `portable`

## Automated Verification (`bash ports/trashcans/check.sh`)

1. **Pure-Rust logic tests (`tests/logic/`):** `15 passed; 0 failed` (0 warnings)
   - ID validity, `TrashCanKind` capability matrix & round-trip parsing
   - 9-slot `FilterList` blacklist/whitelist defaults, matching, slot bounds, ID validation, encode/decode round-trip, `clear_all`
   - `DeletedEntry` head-stack merging up to `max_stack`, components-key isolation, 6-entry FIFO cap, tab/newline/backslash escape round-trip
   - `EnergyLimitState` defaults (`10,000` FE/t, unlimited), clamping (`1..=10,000,000` FE/t), step delta validation (`1..=100,000` FE/t), capped insertion
   - Radioactive fluid guard config, deleted-item retrieval config/kind guards, 3-box voxel shape unit bounds, status/deleted formatting, constants
2. **FakeHost SDK tests (`mod/`):** `9 passed; 0 failed` (0 warnings)
   - Clean mod registration on `FakeHost`
   - `ITEMS` capability voiding & deleted-item history recording on `trashcans:item_trash_can`
   - Blacklist vs whitelist filtering via `ITEMS` capability
   - `FLUIDS` capability voiding & filtering on `trashcans:liquid_trash_can`
   - `ENERGY` capability unlimited & limited (`1,200 FE/t`) caps on `trashcans:energy_trash_can`
   - `trashcans:ultimate_trash_can` exposing all 3 capabilities (`ITEMS`, `FLUIDS`, `ENERGY`)
   - `trashcans:item_trash_can` NOT exposing our `FLUIDS` or `ENERGY` voiding providers
   - Full NBT round-trip (`itemFilter`, `itemFilterWhitelist`, `deletedItems`, `liquidFilter`, `liquidFilterWhitelist`, `energyLimit`, `useEnergyLimit`, counters)
   - Command execution (`trashcans status`, `trashcans energy_limit <pos> <limit>`) persisting to block entity NBT
3. **Content build (`tools/build_content.py`):**
   - Generated clean-room Horizon 26.4.1 data: 4 blocks (`minecraft:heavy_core` template, exact 3-box shape, hardness `1.5`, blast resistance `6.0`, `minecraft:iron_block` sounds, `requires_tool: true`, `occludes: false`), 4 loot tables, 4 recipes (26.4.1 string ingredients), `minecraft:mineable/pickaxe` tag, 5 minimal `c:` item tags (`replace: false`), 4 minimal `assets/trashcans/items/*.json` item model pointers
   - Wired client-only `[[jar]]` layer idempotently via `use-jar`
4. **Pack & check (`cargo-horizon-mod build` + `check`):**
   - Passed with 0 warnings; `jar trashcans 1.1.2 (77596fa36ed0): verified`
   - Audited `.hmod` zip contents: zero upstream textures/models/sounds/lang files present

## Headless Live Verification

- `tests/headless_spec.json` updated with real mod-specific assertions: `trashcans status`, placing `item_trash_can`, `energy_trash_can`, `ultimate_trash_can`, inspecting via `trashcans info`, setting item filter (`minecraft:diamond`), toggling Whitelist mode, setting energy limit (`2500 FE/t`), and `/give @s trashcans:liquid_trash_can 1`.
- Status: `pending_wave_native_build` (per swarm instructions, `horizon-launcher native-build` is run at wave level by the orchestrator).

## Known Gaps

- Custom GUI screens (`Item/Liquid/Energy/UltimateTrashCanScreen`) replaced by `/trashcans` commands and right-click status/bucket interaction.
- Held fluid/energy container draining GUI slots during `block_entity_tick` are inactive without the custom container menu.
- Optional Mekanism chemical/gas voiding and JEI ghost-ingredient compat are not ported.
- Advancements and `supermartijn642configlib` TOML file loading are omitted (upstream defaults used).
