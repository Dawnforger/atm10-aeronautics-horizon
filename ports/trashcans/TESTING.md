# Testing Report: Trash Cans (`trashcans`)

- **Mode:** `native` (`api = "0.2"`, `side = "both"`, Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)
- **Asset policy:** `ARR_USE_JAR` (zero upstream textures, models, or sounds in `mod/` or `.hmod`; client-only `[[jar]]` layer wired via `cargo-horizon-mod use-jar` taking `assets/trashcans` and `assets/minecraft/atlases`; clean-room `mod/assets/trashcans/lang/en_us.json` provides missing MC 26.4.1 `block.trashcans.*`, `itemGroup.trashcans`, and advancement keys)
- **Declared blocks:** `4` (`item_trash_can`, `liquid_trash_can`, `energy_trash_can`, `ultimate_trash_can`)
- **Expected items:** `4` (block items)
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/trashcans.hmod` (40,970 bytes, 39 entries, SHA-256 `8370165a3742a33b21c109250c541223410ed226b3b28dd41cb62dc4c59bf50c`)
- **Compatibility:** `portable`

## Deep Audit Fixes (vs `trashcans-1.1.2-neoforge-mc1.21.jar`)

1. **Missing MC 26.4.1 lang keys (`tex=90% -> 100%`):** Upstream jar only defines SuperMartijn642 corelib keys (`trashcans.block.*`), causing raw `[block.trashcans.liquid_trash_can]` in chat and 4 missing block keys in `texture_audit.py`. Added clean-room `mod/assets/trashcans/lang/en_us.json` defining `block.trashcans.*`, `itemGroup.trashcans`, `trashcans.block.*`, and clean-room advancement strings.
2. **Creative tab:** Added `data/trashcans/horizon/creative_tab/trashcans.json` listing all 4 trash cans under `itemGroup.trashcans`.
3. **MC 26.4.1 advancements (all 6):** Added `data/trashcans/advancement/trash_can.json` (updated background to `minecraft:gui/advancements/backgrounds/stone`), `ultimate_trash_can.json`, and 4 recipe unlock advancements under `advancement/recipes/misc/` using vanilla 26.4.1 schema (plural `"recipes"` on `minecraft:recipe_unlocked`, no dummy display blocks).
4. **Relative energy step command (`PacketChangeEnergyLimit` parity):** Exposed `trashcans energy_step <pos:block_pos> <delta:integer>` reusing `EnergyLimitState::adjust_limit` (`1..=100_000` step magnitude, clamped `1..=10_000_000` FE/t, preserves `limited` toggle state).
5. **Restore bug fixes:** Switched `game::give_item` from `ItemStack::new(item_key, count)` to `ItemStack::of(item_key)` template + `items.insert_any(..., count)` so restoring >64-item history entries cannot fail stack creation; preserved original history index when returning un-given remainders on full/partial inventory.
6. **Avoided wasted no-op server ticks:** Left `block_entity_ticks` unset since `block_entity_tick` is a documented no-op without custom container GUI slots (domain rule `TrashCanKind::ticks_server()` remains tested against upstream).

## Automated Verification (`bash ports/trashcans/check.sh`)

1. **Pure-Rust logic tests (`tests/logic/`):** `20 passed; 0 failed` (0 warnings)
2. **FakeHost SDK tests (`mod/`):** `14 passed; 0 failed` (0 warnings)
   - Covers `ITEMS`/`FLUIDS`/`ENERGY` voiding handlers, capability isolation, blacklist/whitelist filtering, radioactive waste guard (`mekanism:nuclear_waste`), NBT round-trip, `status`, `filter_item*`, `filter_fluid*`, `energy_limit`, `energy_step`, `energy_toggle`, `deleted`, `restore` validation, and `ultimate_trash_can` multi-capability independence.
3. **Content build (`tools/build_content.py`):**
   - 4 blocks (`minecraft:heavy_core` template, exact 3-box shape, hardness `1.5`, blast resistance `6.0`, `minecraft:iron_block` sounds, `requires_tool: true`, `occludes: false`), 1 creative tab, 4 loot tables (26.4.1 schema), 4 recipes (26.4.1 string ingredients), 6 advancements, `minecraft:mineable/pickaxe` tag, 5 `c:` item tags (`replace: false`), clean-room `en_us.json`, 4 `assets/trashcans/items/*.json` pointers, and idempotent client-only `[[jar]]` layer.
4. **Pack & check (`cargo-horizon-mod build` + `check`):**
   - Passed with 0 warnings; `jar trashcans 1.1.2 (77596fa36ed0): verified`; `portable`.
5. **Texture audit (`scaffold/texture_audit.py trashcans`):**
   - `tex=100% ok=True blk=4/4 itm=4/4 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` (`missing_block_keys: 0`, `raw_creative_tab_titles: []`).

## Headless Live Verification

- `tests/headless_spec.json` updated (44 steps): open-air `y=100`, places all 4 trash cans (`item`, `liquid`, `energy`, `ultimate`), tests `status`, `info` on all 4, `filter_item`/`filter_item_mode`/`filter_item_clear`, `filter_fluid`/`filter_fluid_mode`/`filter_fluid_clear`, `energy_limit`/`energy_step`/`energy_toggle`, `deleted`, `loot give @p mine` on all 4 blocks, and `give @s trashcans:liquid_trash_can 1` (asserting translated `"Fluid Trash Can"`).
- Forbidden log patterns include `failed to load mod.*trashcans`, `panicked at.*trashcans`, `Part is attached twice`, `refused`, `recipes: invalid ingredient`, `invalid data file.*trashcans`, `using the missing texture for trashcans:`, `unknown block.*trashcans`.
- Status: `pending_wave_verify` (serialized through `@verifier`).

## Known Gaps

- Custom GUI screens (`Item/Liquid/Energy/UltimateTrashCanScreen`) replaced by `/trashcans` commands and right-click status/bucket interaction.
- Held fluid/energy container draining GUI slots during `block_entity_tick` are inactive without the custom container menu.
- Optional Mekanism chemical/gas voiding and JEI ghost-ingredient compat are not ported.
- `supermartijn642configlib` TOML file loading is omitted (upstream defaults used).
