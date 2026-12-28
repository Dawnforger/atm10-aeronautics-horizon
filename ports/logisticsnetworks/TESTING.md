# Testing: LogisticsNetworks (`logisticsnetworks`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR` (100% clean-room Rust behavior + clean-room procedural assets; zero upstream ARR files copied into `mod/` or `.hmod`)
- **Horizon target:** `nightly-2026-12-25-0342a42` (`0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/logisticsnetworks.hmod` (61,731 bytes, SHA-256 `f675ad3bb3f498ece0230f7418ec76479106602882c6698dca47a51fc50b51e8`)

## Verification Run (`bash ports/logisticsnetworks/check.sh`)

1. **Pure-Rust Logic Tests (`tests/logic/`):** `10 passed; 0 failed` (0 warnings)
   - `ids_and_counts_match_source_jar` (2 blocks, 23 items, 10 filters, 8 upgrades, 9 channels, 4 upgrade slots, 6 filter slots, 3 rack rows, 45 base filter slots)
   - `upgrade_limits_match_json_table` (`none`, `iron`, `gold`, `diamond`, `netherite` exact `minTicks` & batch limits)
   - `upgrade_loadout_upgrades_tier_in_place_and_rejects_downgrade`
   - `redstone_mode_gates_signals` (`Ignored`, `High`, `Low`)
   - `filter_rules_cover_all_predicates` (`ItemList`, `Mod`, `Tag`, `Name`, `Durability`, `Slot`, `Nbt`, `MatchAny`/`MatchAll`)
   - `stock_limit_and_amount_cap`
   - `backoff_ramps_on_failure_and_decays_on_success` (incl. `ENERGY` cap at `5.0`)
   - `distribution_modes_order_targets_deterministically` (`Priority`, `NearestFirst`, `FarthestFirst`, `RoundRobin`, `PriorityRobin`)
   - `world_bridges_racks_and_checks_dimensional_upgrade` (plus redstone gating)
   - `wrench_modes_clipboard_colors_and_access_mode`
2. **FakeHost SDK Tests (`mod/`):** `3 passed; 0 failed` (0 warnings)
   - `registers_cleanly_and_declares_commands_on_fake_host`
   - `command_lifecycle_create_attach_configure_upgrade_cull`
   - `tick_transfers_moves_real_items_between_chests` (executes real `ITEMS` capability move inside `host.transaction` with `ItemList` filter excluding `minecraft:dirt`, moving 8 of 12 `minecraft:stone` across a `server_rack` bridge linking two distinct networks `alpha` ↔ `beta`)
3. **Content Build (`tools/build_content.py`):** OK
   - 2 blocks (`computer`, `server_rack`, `"sounds": "minecraft:iron_block"`, `facing` + `main` state properties)
   - 21 standalone items + 2 auto block items = 23 items
   - 23 Horizon 26.4.1 item definitions (`assets/logisticsnetworks/items/*.json`)
   - 24 original clean-room 16x16 procedural PNG textures + blockstates + block/item models + `en_us.json`
   - 9 self-contained shaped recipes, 5 tags (`logisticsnetworks` namespace only — no `sable`/`mekanism`), 2 block loot tables, `upgrade-limits.json`
4. **Pack & Check (`.hmod`):** OK
   - Nightly compatibility: `portable`
   - Zero foreign namespaces, zero upstream ARR assets, `features = ["testing"]` only in `[dev-dependencies]`

## Headless Live Verification

- Spec prepared in [`tests/headless_spec.json`](tests/headless_spec.json) covering:
  - `logisticsnetworks status`
  - `logisticsnetworks create logisticsnetworks:smoke_net`
  - `logisticsnetworks attach logisticsnetworks:smoke_net 0 64 0`
  - `logisticsnetworks info logisticsnetworks:smoke_net` (`nodes=1`)
  - `give @s logisticsnetworks:wrench 1`
  - `setblock 2 64 2 logisticsnetworks:computer` + `assert_block`
  - `ln cullNetwork logisticsnetworks:smoke_net`
- Status: `pending_native_build` (awaiting orchestrator wave-level `horizon-launcher native-build`).
