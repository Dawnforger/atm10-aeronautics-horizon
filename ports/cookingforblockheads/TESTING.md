# Testing — Cooking for Blockheads

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (14/14 passed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (5/5 passed) |
| 3 | Content build (`tools/build_content.py`) | Data | PASS (140 blocks, 6 items, 154 recipes, 140 loot tables, 32 tags, 146 item defs; 0 ARR assets bundled) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (247,991 bytes, native `0342a42bd827`, portable, `[[jar]]` `bec8bb71b954` verified) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending (awaiting wave-level `horizon-launcher native-build`) |

## Test Coverage

### Pure-Rust Logic (`tests/logic`, 14 tests)
- `mod_id_and_block_catalog_counts`: verifies all 140 blocks map to a `KitchenRole` and unrelated blocks return `None`.
- `dyeing_and_cleaning_roundtrip`: verifies dyeing, re-dyeing, no-op same-color dyeing, non-dyeable rejection, and sink cleaning.
- `upgrade_compatibility`: verifies `heating_unit` (oven), `ice_unit` (fridge), and `preservation_chamber` (storage).
- `kitchen_config_defaults_and_scaling`: verifies ATM10A 21.1.24 config defaults (`0.33x` oven fuel, `1 mB/t` cow jar, `9x` compressed multiplier, `27`/`54` slots).
- `kitchen_multiblock_bfs_discovers_connected_appliances`: verifies 6-neighbor BFS, double fridge detection, provider/processor counts, and disconnected island exclusion.
- `toaster_inserts_ticks_and_pops_at_1200_ticks`: verifies 2-slot capacity, invalid item rejection, and exact 1200-tick pop.
- `milk_jar_and_cow_jar_mechanics`: verifies 32,000 mB tank, bucket fill/drain, normal/compressed cow jar rates, and anvil conversion trigger.
- `sink_infinite_vs_finite_water`: verifies infinite default mode and 16,000 mB finite mode.
- `oven_parallel_smelting_and_fuel_scaling`: verifies 9 parallel cooking slots and `0.33x` coal scaling (528 ticks).
- `oven_heating_unit_powered_smelting`: verifies energy cap (10,000), rejection without upgrade, and exact energy consumption (`200 * 10 = 2000`).
- `oven_stops_when_power_runs_out`: verifies oven halts cleanly when energy reaches 0 mid-cook.
- `recipe_matching_virtual_providers_and_sorting`: verifies virtual milk consumption, No Filter vs Recipe edition, hunger sorting, and atomic crafting.
- `favorites_sorting_puts_favorited_recipes_first`: verifies favorites comparator ordering.
- `command_parser`: verifies all `/cfb` subcommands including `favorite` and `favorites`.

### Horizon SDK (`mod/`, 5 tests)
- `registers_cleanly_on_fake_host`: verifies mod init under `testing::with_mods` and `Hooks::register_commands` registering all 14 commands.
- `no_block_receives_both_be_and_plain_part`: verifies exact disjoint partition between 19 `BlockEntityPart` blocks (`toaster`, `cow_jar`, `milk_jar`, 16 `*_oven`) and 121 plain `BlockPart` blocks.
- `state_upgrades_and_favorites_work`: verifies upgrade installation dedup and favorite toggling.
- `commands_list_uses_valid_horizon_syntax`: verifies no invalid `:int>` or `:word>` argument specs.
- `decode_and_run_console_commands_on_fake_host`: verifies `cfb status`, `cfb recipes all`, `cfb milk`, and `cfb oven` via `CommandInvocation` on `FakeHost`.

## ARR / Namespace Compliance Audit
- `.hmod` contains **0** upstream `.png`/`.ogg`/`.wav`, `models/`, `blockstates/`, or `lang/` files.
- Data namespaces: `['cookingforblockheads', 'minecraft']` only (no foreign compat namespaces).
- Asset namespaces: `['cookingforblockheads']` (26.4.1 item-definition JSON pointers only).
- Block sound IDs: real block IDs only (`minecraft:glass`, `minecraft:iron_block`, `minecraft:oak_planks`, `minecraft:stone`).
- `features = ["testing"]` is strictly in `[dev-dependencies]` of `mod/Cargo.toml`.
- `horizon-mod.toml` pins the official Modrinth `cookingforblockheads-neoforge-1.21.1-21.1.24.jar` SHA-512 (`bec8bb71b954...`), verified to have 100% byte-for-byte identical contents (all 1,045 asset files, 0 diffs) to the ATM10A jar (`53ff42b01199...`).

## Known Gaps
See `STATUS.json["gaps"]` for the full honest list (custom GUIs/renderers, dynamic RecipeManager enumeration, Croptopia/Pam's toast items, foreign compat layers, advancements, and full item-array BE NBT persistence).
