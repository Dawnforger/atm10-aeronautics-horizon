# Testing: Everything is Copper (`everythingcopper`)

- **Mode:** `native` (Horizon Nightly `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC 26.4.1)
- **Asset policy:** `ARR_USE_JAR`
- **Source jar:** `everythingcopper-1.21.1-2.4.5.jar` (SHA-512 `1ee693866bfd4e059340ff6d609b23bc8e28bd0054c4a980a46d1e7beb90ff361d1201647c1482d2d45be150ba37fbea8861c8d307f3b63b5996ac4804fa201e`)
- **Declared content:** **97 blocks**, **12 standalone items** (109 total items)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/everythingcopper.hmod` (`140,877` B, `317` entries, SHA-256 `0f4101a360bae5c51f231048e786cb754be1ef54836ad3ddb7bb8ba33c175c6f`)

## Changes in Deep Audit Pass

1. **Fixed `InventoryTickEvent` armor slots & mutation (`rules.rs`, `lib.rs`):**
   - Corrected armor slot range from `36..=39` to Horizon/vanilla `Inventory` numbering `100..=103` (100 feet, 101 legs, 102 chest, 103 head).
   - Replaced main-hand-only mutation with `ItemPlace::PlayerSlot { player, slot }.edit(host, tx, ...)` so armor slots `100..=103`, slot `0`, and selected hotbar slot all age in place.
2. **Preserved blockstate properties on weather/wax/scrape (`rules.rs`, `game.rs`, `lib.rs`):**
   - `handle_copper_block_use` and `/everythingcopper weather|wax|scrape` now use `block_state_nbt` + `block_state_from_nbt`.
   - `try_weather_block` uses `LevelHost::state_string` + `rules::replace_block_state_name`.
   - `anvil_damaged` restores the matching copper anvil variant via `rules::damage_copper_anvil` (all 24 variants) if the vanilla template swaps to `minecraft:chipped_anvil` / `minecraft:damaged_anvil`.
3. **Aligned `copper_poisoning` with decompiled jar (`ModEffects`, `CopperPoisoning`):**
   - Generated `data/everythingcopper/horizon/mob_effect/copper_poisoning.json` in `tools/build_content.py` with exact jar color `12741452` (was stale `3116890` and previously wiped by `build_content.py`).
   - Added `on_consume_effects` (`everythingcopper:copper_poisoning`, `amplifier: 1`, `duration: 1`) on `copper_nugget`'s `minecraft:consumable` component and wired `Hooks::consume_effect` to apply `ActiveEffect` via `living.add_effect`.
   - Updated `copper_poisoning_damage_type` to select one of the 4 damage types by `roll % 4` matching `CopperPoisoning.applyEffectTick`.
4. **Fixed MC 26.4.1 data schemas & recipes (`tools/build_content.py`):**
   - Converted all 97 block loot tables from MC 1.21 (`bonus_rolls`, `conditions[]`) to MC 26.4.1 (`rolls: 1`, singular `condition: {type}`, `random_sequence`).
   - Fixed `weathering_station` recipe (`["WCW", "WWW"]`, `minecraft:honeycomb` + `minecraft:composter`), `copper_button` recipe (`["nnn", "nnn"]`, 6 copper nuggets), `copper_ladder` output count (`16`, was `3`), `copper_shears` pattern, `copper_ingot_from_nugget`, and added `category`/`count` to smelting/blasting recipes.
5. **Clean-room MC 26.4.1 assets (`tools/build_content.py`, `ARR_USE_JAR`):**
   - Generated 109 clean-room `assets/everythingcopper/items/*.json` (for the 97 blocks + 12 standalone items; removed 247 unused legacy item defs for undeclared blocks/trims).
   - Generated clean-room `assets/everythingcopper/blockstates/weathering_station.json` (`""` variant matching `minecraft:cauldron` template) and `assets/everythingcopper/models/block/weathering_station_dry.json` (`{"parent": "minecraft:block/composter"}`) to eliminate the `block models incomplete` warning from the upstream jar model.
   - Generated clean-room `assets/minecraft/atlases/blocks.json` listing all 117 unique `everythingcopper:*` sprites referenced by declared block/item models (0 missing in jar).

## Test Results

Ran `bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/everythingcopper/check.sh` — **exit code 0** (0 warnings):

1. **Pure-Rust logic tests (`tests/logic`):** **12 passed, 0 failed**
   - Includes new `anvil_damage_chain_and_state_name_replace` and updated `item_weathering_and_slots` (`100..=103`) + `copper_poisoning_and_golem_rules` (`roll % 4`).
2. **FakeHost SDK tests (`mod`):** **8 passed, 0 failed**
   - Includes new `copper_nugget_declares_consume_effect`, `all_blocks_use_valid_horizon_templates_and_unique_ids`, and `anvil_damage_and_command_arg_helpers_work_on_fake_host`.
3. **Content build (`tools/build_content.py`):**
   - `damage_types=4 mob_effects=1 tags=23 loot_tables=97 recipes=73 item_defs=109 blockstate_overrides=1 atlas_sprites=117`
4. **Static audits:**
   - `python3 scaffold/texture_audit.py everythingcopper`: `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` (note: `blk=0/0 itm=0/0` because blocks/items are Rust-declared).
   - Built `.hmod` check: `0` PNGs, `0` byte-identical ARR leaks, `97` loot tables (`0` bad), `73` recipes (`0` bad), `117` atlas sprites (`0` missing in jar), `0` blockstate property mismatches across all 97 blocks vs Horizon 26.4.1 templates, `0` required foreign tags, `0` `include_` escapes, `toml_match=True`.
   - `cargo-horizon-mod build`: `Nightly compatibility: portable.`, `libeverythingcopper.so` compiled; locally staged jar SHA-512 verified (`1ee693866bfd...`).

## Headless Live Verification

- Expanded [tests/headless_spec.json](file:///home/dawn/Documents/Claude/atm10a-horizon-ports/ports/everythingcopper/tests/headless_spec.json) to **53 steps** (open-air `y=100`, spaced 2 blocks apart, solid stone at `8 99 0` under `copper_anvil`): `status`, `inspect` block + item, `give` + `assert_inventory` for 6 tools/armor/items, `setblock` for all 11 block families (incl. `copper_lantern[hanging=true]`, `copper_chain[axis=x]`, `copper_anvil[facing=east]`, `weathering_station`), `loot give @p mine 0 100 0` + immediate `assert_inventory`, full `weather -> wax -> scrape -> scrape` cycle, and 8 forbidden log patterns incl. `recipes: invalid ingredient`, `invalid data file`, `using the missing texture for everythingcopper:`, and `missing block model everythingcopper:`.
- Execution pending `@verifier` live run + visual block check.

## Known Gaps

See `STATUS.json["gaps"]` for the full honest list.
