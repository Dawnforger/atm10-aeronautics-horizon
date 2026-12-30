# Testing — Cooking for Blockheads

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (19/19 passed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (7/7 passed) |
| 3 | Content build (`tools/build_content.py`) | Data | PASS (140 blocks, 6 items, 154 recipes, 140 loot tables, 32 tags, 146 item defs, 10 clean-room placeholder PNGs, 16 oven blockstate overrides; 0 ARR assets bundled) |
| 4 | Texture audit (`scaffold/texture_audit.py`) | Static | PASS (`tex=100% ok=True blk=140/140 itm=146/146 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + pack | Package | PASS (`257,438` bytes, native `0342a42bd827`, portable, synced to `dist/cookingforblockheads.hmod`, SHA-256 `d99410b0739b5107f89257d35bc5834840cb4f357af9cce52d4923b59c4fe5c3`) |
| 6 | `cargo-horizon-mod check` (online Modrinth SHA) | Package | NOTE: `[[jar]]` pins staged ATM10A SHA-512 `53ff42b01199...` (matches `~/.local/share/horizon/jars/`); online check reports `not found by SHA-512` because Modrinth serves zip-header-different build `bec8bb71b954...` |
| 7 | Headless `horizon-client --headless --control` smoke | Live | pending (re-verification via `@verifier` with expanded 57-step open-air `y=100` spec) |

## Deep Audit Fixes (Wave 5 #38)
- **Texture audit `mtex=27 -> 0` (`tex=96% ok=False -> 100% ok=True`):** Upstream abstract parent models (`block/fridge`, `block/fridge_large_lower`, `block/fridge_large_upper`, `block/kitchen_floor`, `item/fridge`, `item/oven`) declare 10 unprefixed placeholder texture paths (`fridge_side`, `fridge_top`, `fridge_back`, `fridge_inside`, `kitchen_floor`, `oven_side`, `oven_front`, `oven_front_active`, `oven_top`, `oven_bottom`) that do not exist in the jar (all concrete dyed child models override them with `<color>_*`). Synthesized 10 clean-room 16×16 RGBA placeholder PNGs in `tools/build_content.py` (0 ARR leaks).
- **Removed stale `items/{fridge,oven}.json`:** Re-running `build_content.py` cleaned out 2 stale item definitions, restoring exact count `146` (`140` block items + `6` standalone items).
- **Fixed 16/16 inverted oven blockstates:** All 16 upstream `<color>_oven.json` blockstates swapped `active=false` (`<color>_oven_active`, warm glowing texture) and `active=true` (`<color>_oven`, cold texture). Emitted clean-room blockstate overrides restoring expected cold/lit states.
- **Sink water bottle component patch:** Right-clicking a Sink with `minecraft:glass_bottle` now attaches `minecraft:potion_contents: {potion: "minecraft:water"}` via `game::water_bottle()` instead of spawning an empty uncraftable potion.
- **Command handling fixes:** `decode_command` now accepts both `CommandArgumentValue::Id` and `CommandArgumentValue::String` for `cfb craft <recipe:id>` and `cfb favorite <recipe:id>`, and `COMMANDS` now registers `cfb recipes all name|hunger|saturation|favorites`.

## Test Coverage

### Pure-Rust Logic (`tests/logic`, 19 tests)
- `mod_id_and_block_catalog_counts`: verifies all 140 blocks map to a `KitchenRole` and unrelated blocks return `None`.
- `dyeing_and_cleaning_roundtrip`: verifies dyeing, re-dyeing, no-op same-color dyeing, non-dyeable rejection, and sink cleaning.
- `all_dye_families_recolor_across_all_16_colors`: verifies all 8 dyeable families across all 16 dye colors.
- `upgrade_compatibility`: verifies `heating_unit` (oven), `ice_unit` (fridge), and `preservation_chamber` (storage).
- `kitchen_config_defaults_and_scaling`: verifies ATM10A 21.1.24 config defaults (`0.33x` oven fuel, `1 mB/t` cow jar, `9x` compressed multiplier, `27`/`54` slots).
- `kitchen_multiblock_bfs_discovers_connected_appliances`: verifies 6-neighbor BFS, double fridge detection, provider/processor counts, and disconnected island exclusion.
- `discover_kitchen_respects_max_multiblock_cap`: verifies BFS caps at `MAX_MULTIBLOCK_BLOCKS` (256).
- `toaster_inserts_ticks_and_pops_at_1200_ticks`: verifies 2-slot capacity, invalid item rejection, and exact 1200-tick pop.
- `toaster_very_toasted_toggle_and_pop_all`: verifies `cookingforblockheads:toast` toggle and cancel/pop-all reset.
- `milk_jar_and_cow_jar_mechanics`: verifies 32,000 mB tank, bucket fill/drain, normal/compressed cow jar rates, and anvil conversion trigger.
- `sink_infinite_vs_finite_water`: verifies infinite default mode and 16,000 mB finite mode.
- `oven_parallel_smelting_and_fuel_scaling`: verifies 9 parallel cooking slots and `0.33x` coal scaling (528 ticks).
- `oven_heating_unit_powered_smelting`: verifies energy cap (10,000), rejection without upgrade, and exact energy consumption (`200 * 10 = 2000`).
- `oven_stops_when_power_runs_out`: verifies oven halts cleanly when energy reaches 0 mid-cook.
- `oven_lava_bucket_returns_empty_bucket_and_respects_full_output`: verifies empty bucket remainder and output-slot-full backpressure.
- `recipe_matching_virtual_providers_and_sorting`: verifies virtual milk consumption, No Filter vs Recipe edition, hunger sorting, and atomic crafting.
- `saturation_sort_and_physical_milk_bucket_remainder`: verifies saturation/name sorting and physical milk bucket remainder.
- `favorites_sorting_puts_favorited_recipes_first`: verifies favorites comparator ordering.
- `command_parser`: verifies all `/cfb` subcommands including `favorite` and `favorites`.

### Horizon SDK (`mod/`, 7 tests)
- `registers_cleanly_on_fake_host`: verifies mod init under `testing::with_mods` and `Hooks::register_commands` registering all 18 commands.
- `no_block_receives_both_be_and_plain_part`: verifies exact disjoint partition between 19 `BlockEntityPart` blocks (`toaster`, `cow_jar`, `milk_jar`, 16 `*_oven`) and 121 plain `BlockPart` blocks.
- `state_upgrades_and_favorites_work`: verifies upgrade installation dedup and favorite toggling.
- `commands_list_uses_valid_horizon_syntax`: verifies no invalid `:int>` or `:word>` argument specs.
- `decode_and_run_console_commands_on_fake_host`: verifies `cfb status`, `cfb recipes all`, `cfb milk`, and `cfb oven` via `CommandInvocation` on `FakeHost`.
- `decode_command_accepts_both_id_and_string_recipe_args`: verifies both `CommandArgumentValue::Id` and `String` for `craft`/`favorite` plus `recipes all hunger`.
- `water_bottle_components_sets_minecraft_water_potion`: verifies `minecraft:potion_contents: {potion: "minecraft:water"}` patch.

## ARR / Namespace Compliance Audit
- `.hmod` (`652` entries) contains **0** upstream byte-identical `.png`/`.ogg`/`.wav`, `models/`, `blockstates/`, or `lang/` files (`arr_leaks=0`).
- Data namespaces: `['cookingforblockheads', 'minecraft']` only (no foreign compat namespaces).
- Asset namespaces: `['cookingforblockheads']` (`146` clean-room 26.4.1 `items/*.json`, `10` clean-room placeholder PNGs, `16` clean-room `*_oven.json` blockstate fixes).
- Block sound IDs: real block IDs only (`minecraft:glass`, `minecraft:iron_block`, `minecraft:oak_planks`, `minecraft:stone`).
- `features = ["testing"]` is strictly in `[dev-dependencies]` of `mod/Cargo.toml`.
- `horizon-mod.toml` pins the staged ATM10A `cookingforblockheads-neoforge-1.21.1-21.1.24.jar` SHA-512 (`53ff42b01199...`), matching `~/.local/share/horizon/jars/`.

## Known Gaps
See `STATUS.json["gaps"]` for the full honest list (custom GUIs/renderers, dynamic RecipeManager enumeration, Croptopia/Pam's toast items, foreign compat layers, 154 recipe-unlock advancements, full item-array BE NBT persistence, and Modrinth vs staged ATM10A SHA-512 note).
