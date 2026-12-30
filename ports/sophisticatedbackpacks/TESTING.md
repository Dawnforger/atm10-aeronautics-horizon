# Testing: Sophisticated Backpacks (`sophisticatedbackpacks`)

## Mode & Policy
- **Mode:** `native` (Rust + Horizon 26.4.1 `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`)
- **Asset policy:** `ARR_USE_JAR` — **zero** upstream textures, models, sounds, or lang files copied from the jar. All 6 backpack blocks, 65 upgrade/base items, procedural 16×16 RGBA textures, blockstates, block/item models, 26.4.1 `assets/sophisticatedbackpacks/items/*.json`, `assets/minecraft/atlases/blocks.json`, clean-room `en_us.json`, MC 26.4.1 loot tables, tags, creative tab, and 76 recipes are generated clean-room by [tools/build_content.py](tools/build_content.py).

## Deep Audit Fixes (Wave 5 #42)
1. **MC 26.4.1 Loot Table Schema (`tools/build_content.py`):** Fixed all 6 block loot tables from legacy 1.21.1 `"conditions": [{"condition": "minecraft:survives_explosion"}]` to MC 26.4.1 singular `"condition": {"type": "minecraft:survives_explosion"}` with integer `"rolls": 1` and no `"bonus_rolls"`.
2. **Compacting Upgrade Bugfix (`mod/src/rules.rs`):** Fixed self-looping rules where `minecraft:diamond_block` and `minecraft:emerald_block` mapped to themselves instead of `minecraft:diamond` and `minecraft:emerald`.
3. **Real Magnet Upgrade (`mod/src/lib.rs`, `mod/src/game.rs`):** Replaced dead `level.entities_in` call with real `level.item_entities(host)` extraction inside radius 3 (basic) / 5 (advanced), respecting filters, anti-nesting, and `PickupDelay >= 32767` never-pickup guard; discards absorbed entities or respawns exact leftover counts.
4. **Real Pickup Upgrade (`mod/src/lib.rs`, `mod/src/rules.rs`):** Added `Hooks::item_picked_up` routing picked-up ground items (`pickup_delay == 0`, matching target) straight into carried backpacks with an enabled Pickup Upgrade matching filters & anti-nesting.
5. **Placed Backpack Metadata Persistence & Tick Automation (`mod/src/lib.rs`, `mod/src/game.rs`):**
   - Implemented `BlockPart::set_placed_by` storing `sbp_meta` into both `state.block_meta` and block entity NBT via `host.block_entity` + `merge_data`.
   - Implemented `BlockEntityPart::block_entity_on_load` hydrating `state.block_meta` on chunk reload.
   - Replaced no-op `BlockEntityPart::block_entity_tick` stub with real placed-backpack **Void** (20t) and **Compacting** (40t) automation directly on `event.entity.items`, returning `Changed` only when modified.
   - Fixed `Hooks::block_drops` to prefer block entity NBT `sbp_meta` (falling back to `state.take_block_meta`) and removed the raw `Items` → `minecraft:container` overwrite that conflicted with `r.block_container_keeps_contents(&bkey)`.
6. **Everlasting Upgrade (`mod/src/lib.rs`, `mod/src/rules.rs`):** Added `Hooks::item_expire` extending `extra_life = 32_766` for dropped backpacks carrying `everlasting_upgrade`.
7. **XP Pump Upgrade (`mod/src/lib.rs`):** Extended mending check from main-hand only to both `Hand::Main` and `Hand::Off`.
8. **Filter Mode Command (`mod/src/lib.rs`, `mod/src/rules.rs`):** Added `/sbp mode` toggling allow-list / block-list on the first filterable upgrade.
9. **Recipes & Atlas (`tools/build_content.py`):**
   - Fixed `diamond_backpack` (`minecraft:diamond` instead of `diamond_block`), `iron_backpack_from_copper` (`+` pattern), `everlasting_upgrade`, `inception_upgrade` (`minecraft:diamond`), `battery_upgrade`, `pump_upgrade`, `xp_pump_upgrade`, `alchemy_upgrade`, `mob_catcher_upgrade`.
   - Added 17 missing upstream recipes: 10 `stack_upgrade_*_conversion`, `stack_upgrade_omega_tier`, `stack_upgrade_tier_1_from_starter`, `advanced_magnet_upgrade_from_basic`, and 4 smelting/smoking/blasting variant recipes (total **76** recipes, zero `#c:` tags).
   - Generated `assets/minecraft/atlases/blocks.json` declaring all 18 block sprites and 65 item sprites (`type: "single"`).

## Automated Checks Run
1. **Pure-Rust Logic Tests (`tests/logic/`):** **13 passed, 0 failed** (0 warnings)
   - Includes new `compact_rules_no_self_loops_and_diamond_emerald_fixed` and `pickup_filter_mode_everlasting_and_unique_upgrade_paths`.
2. **FakeHost SDK Tests (`mod/`):** **7 passed, 0 failed** (0 warnings)
   - Includes new `block_entity_meta_patch_round_trips_and_commands_do_not_shadow` and `item_expire_extends_only_everlasting_backpacks`.
3. **Content & Schema Audit:** **312/312 valid JSON, 0 legacy schema issues** (76 recipes, 6 MC 26.4.1 loot tables, 6 blocks, 65 upgrade/base items, `blocks.json` atlas).
4. **Package & Check (`cargo-horizon-mod build` + `check --uses`):** **OK**
   - `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/sophisticatedbackpacks.hmod`
   - Size: `176,031` bytes | Entries: `402` | Namespaces: `["sophisticatedbackpacks"]` only | Portable `native-1`
   - SHA-256: `f62aa887b80a36ad22a7873ef3c39098f194bb86f993b0f577127fc828c662bd`
   - Note: `cargo-horizon-mod check <hmod>` offline fails only with `jar sophisticatedbackpacks 3.26.17 (1f743fe07ea7): not found by SHA-512` (CurseForge `[[jar]]`, not on Modrinth/local check cache). Exact SHA-512 verified against `sophisticatedbackpacks-1.21.1-3.26.17.2232.jar`.
5. **Texture Audit (`scaffold/texture_audit.py sophisticatedbackpacks`):** **PASS**
   - `tex=100% ok=True blk=6/6 itm=71/71 furn=0 fb=0 ldr=0(up:1) mtex=0 arr=0`

## Live Headless Spec (`tests/headless_spec.json`)
- Expanded to **38 steps**: `/sbp list`, `/sbp give`, `assert_inventory`, `/sbp install`, `/sbp filter`, `/sbp mode`, `/sbp toggle 0`, `/sbp info`, `/sbp remove 0` + `assert_inventory`, `/sbp give stack_upgrade_omega_tier`, and open-air `y=100` `setblock` + immediate `loot give @p mine` + `assert_inventory` across all 6 backpack tiers.
- Forbids `failed to load mod.*sophisticatedbackpacks`, `panicked at.*sophisticatedbackpacks`, `Part is attached twice`, `recipes: invalid ingredient`, `invalid data file` (sophisticatedbackpacks), and `using the missing texture for sophisticatedbackpacks:`.
- Ready for serialized `wave_verify.py` + `visual_block_check.py` by `@verifier`.

## Known Gaps (Horizon 0342a42)
See `STATUS.json["gaps"]` for the complete honest list.
