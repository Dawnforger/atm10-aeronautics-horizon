# Testing — Easy Villagers (`easy_villagers`)

- **Mode:** `native` | **Asset policy:** `ARR_USE_JAR`
- **Status:** `check_passed` (awaiting `@verifier-static`, `wave_verify.py`, and visual block check)
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/easy_villagers.hmod` (48,735 bytes, 43 entries, SHA-256 `3f43615a5892f671fc8f37cf9bbf74fcf74d45859f8ddb3f7a54035ffce0760e`)
- **External Jar Layer:** `[[jar]]` client-only passive layer (`take = ["assets/easy_villagers"]`, SHA-512 `8d74ed2130cc8b5b...` verified). Zero upstream ARR textures, models, sounds, or lang files copied into `mod/` or `.hmod`.

## Deep Audit Fixes Applied vs `easy-villagers-neoforge-1.21.1-1.1.49.jar`

1. **Trade catalog currency bug (`mod/src/rules.rs`):** Fixed all 22 occurrences of `"minecraft:emerald_block"` in `trades_for()` back to `"minecraft:emerald"` (which had broken `trader_workstation_cycling_and_auto_trader`).
2. **Block entity NBT persistence (`mod/src/game.rs`, `mod/src/lib.rs`):** Added `save_chamber_nbt_if_changed()` and called it in `block_entity_tick()` so in-memory mutations from interactions/commands (`InventoryViewer`, `Breeder` food, `Converter` catalysts, `Trader` workstation, `/easyvillagers cycle|next_trade|advance`) persist to NBT even when `tick_chamber` returns `ChamberEvent::None`.
3. **Lazy dimension resolution (`mod/src/lib.rs`):** Resolved `cmd.dimension.id(host)` only for subcommands that need a dimension (`status`, `cycle`, `next_trade`, `advance`), avoiding unnecessary host calls and allowing clean `FakeHost` testing via `run_command_in_dim`.
4. **Block template / blockstate parity (`tools/build_content.py`):** Switched all 8 blocks from `minecraft:glass` (no `facing` property) to `minecraft:white_glazed_terracotta` (`facing=north|south|east|west`, matching upstream `assets/easy_villagers/blockstates/*.json` 1:1, with `occludes: false`, `sounds: "minecraft:iron_block"`, `hardness: 2.5`).
5. **MC 26.4.1 loot tables (`tools/build_content.py`):** Normalized all 7 block loot tables (int `rolls: 1`, removed `bonus_rolls`, pool-level singular `condition: {"type": "minecraft:survives_explosion"}`, added `random_sequence`).
6. **Atlas & item models (`tools/build_content.py`):** Added clean-room `assets/minecraft/atlases/blocks.json` registering `easy_villagers:block/farm` so the jar's frame texture stitches cleanly. Pointed all 8 block `items/*.json` directly at `easy_villagers:block/<block>` and `villager.json` at `minecraft:item/villager_spawn_egg` (replacing upstream's empty `parent: "builtin/entity"` pointers).
7. **Creative tab regression fix (`tools/build_content.py`):** Fixed `"title"` from raw `"itemGroup.easy_villagers.easy_villagers"` to `"Easy Villagers"` (matching upstream `en_us.json` `"itemGroup.easy_villagers"`).

## Automated Checks Run

1. **Pure-Rust Logic Tests (`tests/logic`):** **19/19 passed** (0 warnings)
   - Added: `all_professions_trade_in_emeralds_never_emerald_blocks`, `all_vanilla_workstations_map_to_professions`, `auto_trader_exhausts_and_restocks`, `stack_helpers_respect_capacity_and_consume_atomically`, `farmer_supports_all_four_crops_and_breeder_caps_output`
2. **FakeHost SDK Tests (`mod`):** **9/9 passed** (0 warnings)
   - Added: `command_status_cycle_next_trade_and_advance`, `command_literals_do_not_shadow_each_other`, `insert_extract_and_catalysts_cover_all_chambers`, `id_arg_accepts_both_id_and_string`, `nbt_diff_detects_in_memory_chamber_updates`
3. **Content Build (`tools/build_content.py`):**
   - `blocks=8 items=1 recipes=7 loot=7 tags=2 atlases=1 item_defs=9 (zero upstream assets copied)`
4. **Pack & Check (`cargo-horizon-mod build` / `check`):**
   - `libeasy_villagers.so` built cleanly, `[[jar]]` SHA-512 verified, `Nightly compatibility: portable`
5. **Texture Audit (`scaffold/texture_audit.py easy_villagers`):**
   - `tex=100% ok=True blk=8/8 itm=9/9 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`
   - Lang source: `jar:assets/easy_villagers/lang/en_us.json` (`raw_creative_tab_titles=[]`, `missing_block_keys=0`, `missing_item_keys=0`)

## Headless Spec (`tests/headless_spec.json`)

Expanded for live open-air `y=100` verification:
- `/easyvillagers info` -> asserts `blocks=8/8`
- `/easyvillagers config` -> asserts `breed=1200t`
- `/easyvillagers give_villager librarian` -> asserts `Gave` + inventory `easy_villagers:villager >= 1`
- Places & asserts all 8 blocks at `0 100 0` .. `7 100 0`
- Runs `loot give @p mine` on all 7 craftable blocks (`trader`, `auto_trader`, `farmer`, `breeder`, `converter`, `iron_farm`, `incubator`) and asserts inventory counts `>= 1`
- Forbidden log patterns include `failed to load mod.*easy_villagers`, `panicked at.*easy_villagers`, `Part is attached twice`, `recipes: invalid ingredient`, `invalid data file`, `using the missing texture for easy_villagers:`, `missing block model easy_villagers:`
