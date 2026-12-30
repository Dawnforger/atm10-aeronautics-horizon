# Testing — Wireless Chargers (`wirelesschargers`)

## Port Metadata
- **Port ID:** `wirelesschargers`
- **Mode:** `native` (`native-1`, Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)
- **Asset Policy:** `ARR_USE_JAR` — 100% clean-room Rust behavior and clean-room procedural 16×16 PNG textures, models, blockstates, item definitions, and `en_us.json` (zero byte-identical files copied from the upstream jar). `[[jar]]` verified (`wirelesschargers 1.0.9+a`, SHA-512 `00d14ed0e63c...`).
- **Declared Blocks:** `4` (`basic_wireless_block_charger`, `advanced_wireless_block_charger`, `basic_wireless_player_charger`, `advanced_wireless_player_charger`)
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/wirelesschargers.hmod` (50,953 bytes, SHA-256 `fc25edb381a8969bddd3f3b7e4042c68331fb4ebd87f7aa2e5df9388bc909fc5`, portable)
- **Estimated Parity:** **86%** (honest estimate reflecting remaining visual/GUI/Curios/config gaps)

## Wave 3 Deep-Audit Fixes
1. **Item NBT energy & redstoneMode persistence wired end-to-end**
   - Implemented `BlockEntityPart::block_entity_collect_components` emitting `minecraft:custom_data` (`energy`, `redstoneMode`) only when non-default (`energy > 0 || redstone_mode != Disabled`), matching upstream `writeItemStackData()`.
   - Implemented `BlockPart::set_placed_by` restoring `energy` (clamped) and `redstoneMode` from `minecraft:custom_data`.
   - Upgraded all 4 block loot tables to MC 26.4.1 `modifier: {"type": "minecraft:copy_components", "include": ["minecraft:custom_data"], "source": "block_entity"}` (verified against vanilla 26.4.1 `shulker_box.json`).
2. **Item hover tooltips (`ItemPart::tooltip`)**
   - Added `ChargerItemPart` implementing `ItemPart::tooltip` matching upstream `ChargerBlock.appendItemInformation` (area size, transfer rate per block/player, stored energy when `> 0`, redstone mode when non-default).
3. **Horizontal redstone wire connectivity (`BlockPart::should_redstone_wire_connect_to`)**
   - Matches upstream `ChargerBlock.canConnectRedstone(dir != Direction.UP)` on horizontal faces (N/S/E/W).
4. **Eliminated 20 Hz idle `block_entity_sync` spam**
   - `block_entity_tick` now calls `host.block_entity_sync(pos)` only when client-visible fields (`energy`, `redstone_mode`, `is_redstone_powered`, `highlight_area`) change, while still returning `BlockEntityTickReply::Changed` when the search cursor/targets advance.
5. **Added all 4 missing recipe unlock advancements (7/7 = 100%)**
   - Emitted `data/wirelesschargers/advancement/recipes/misc/*.json` in MC 26.4.1 format (`conditions: {"recipes": "..."}`, verified against vanilla 26.4.1 `dispenser.json`), matching upstream unlock triggers.
6. **Verified upstream `ModEnergyBuffer` & NBT parity**
   - Confirmed Horizon `ModEnergyBuffer` persists under NBT key `"energy"`, matching `rules::nbt::ENERGY`.
   - Confirmed clean-room `write_state` fixes upstream `writeData()` bug (upstream accidentally wrote `blockSearchX` into `blockSearchY` and `blockSearchZ`).
   - Confirmed `COMMANDS` uses typed `<name:integer>` placeholders with no leading `/`.

## Verification Pipeline (`bash ports/wirelesschargers/check.sh`)
Passed with exit code `0` and zero compiler warnings:

1. **Pure-Rust logic tests (`tests/logic`):** `16 passed; 0 failed`
   - Original 12 tests + `search_cursor_visits_advanced_cube_once_without_origin`, `search_cursor_clamps_out_of_bounds_state`, `comparator_and_fill_pct_handle_zero_capacity_and_clamping`, `client_tick_respects_empty_charger_and_caps_at_fill_pct`.
2. **Horizon `FakeHost` SDK tests (`mod/`):** `12 passed; 0 failed`
   - Original 7 tests + `should_sync_to_client_ignores_cursor_only_updates`, `read_item_custom_data_and_tooltip_reflect_saved_state`, `collect_components_returns_custom_data_only_when_non_default`, `redstone_wire_connects_on_horizontal_sides_only`, `commands_reject_wrong_namespace_and_missing_pos`.
3. **Clean-room content build (`tools/build_content.py`):**
   - Generated 4 Horizon block declarations (`sounds: "minecraft:iron_block"`), 4 shaped crafting recipes (26.4.1 format), 4 loot tables (26.4.1 `condition.type` + `modifier: copy_components`), 7 advancements (3 progression + 4 recipe unlock), 2 vanilla block tags (`mineable/pickaxe`, `needs_stone_tool`), 12 procedural 16×16 PNG textures, 4 blockstates, 8 models, 4 item definitions, and `en_us.json`.
   - Zero foreign/compat namespaces emitted.
4. **Pack & check (`cargo-horizon-mod build` + `check`):**
   - Built portable native mod `wirelesschargers.hmod` (50,953 bytes) and `libwirelesschargers.so`.
   - `cargo-horizon-mod check` passed (`jar wirelesschargers 1.0.9+a: verified`).
   - `features = ["testing"]` is strictly in `[dev-dependencies]` only.
5. **Texture audit (`scaffold/texture_audit.py wirelesschargers`):**
   - `tex=100% ok=True blk=4/4 itm=4/4 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`

## Headless Live Spec (`tests/headless_spec.json`)
Pending re-verification by `@verifier` (moved to open-air `y=100` with air clearance). Exercises:
- `fill -2 99 -2 6 103 2 minecraft:air`
- `/give` + `assert_inventory` for all 4 charger items
- `/setblock` + `assert_block` for all 4 charger blocks at `y=100`
- `loot give @s mine 2 100 0` + `assert_inventory` (drop count >= 2)
- `/wirelesschargers info`, `charge 0 100 0 5000`, `status 0 100 0`, full `mode` cycle (`High -> Low -> Disabled`), `highlight` toggle (`ON -> OFF`), `status 6 100 0`
- Forbidden log patterns include `failed to load mod.*wirelesschargers`, `panicked at.*wirelesschargers`, `invalid data file.*wirelesschargers`, and `Couldn't parse data file 'wirelesschargers`.

## Known Gaps
See `STATUS.json["gaps"]` for the full honest list.
