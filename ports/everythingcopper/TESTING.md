# Testing: Everything is Copper (`everythingcopper`)

- **Mode:** `native` (Horizon Nightly `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC 26.4.1)
- **Asset policy:** `ARR_USE_JAR`
- **Source jar:** `everythingcopper-1.21.1-2.4.5.jar` (SHA-512 `1ee693866bfd...4fa201e`)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/everythingcopper.hmod`

## Test Results

Ran `bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/everythingcopper/check.sh` — **exit code 0**:

1. **Pure-Rust logic tests (`tests/logic`):** **11 passed, 0 failed** (0 warnings)
   - `mod_id_and_catalog_counts_match_jar` (97 unique blocks, 12 unique items, 8 hoppers, valid block sound IDs)
   - `block_id_roundtrip_and_weather_chain` (all 97 block IDs parse/roundtrip; oxidation chain incl. chipped/damaged anvils)
   - `block_wax_scrape_interactions` (honeycomb wax, axe scrape wax first, then scrape oxidation)
   - `block_properties_light_and_random_ticks` (lantern=15, soul_lantern=10, chain=`minecraft:iron_chain`, random tick eligibility)
   - `weathering_state_modifiers_match_jar` (button press ticks 30/35/40/45, golem speed 1.1/1.0/0.9/0.8)
   - `block_weathering_chance_formula` (vanilla `ChangeOverTimeBlock` 4-block Manhattan radius formula)
   - `item_weathering_and_slots` (armor slots 36..=39, tools selected or slot 0, `1.8962963e-4` roll, wax/scrape)
   - `weathering_station_full_cycle` (10,000 mB tank cap, 1,000 mB bucket fill, 200-tick work, 100 mB water cost, block & item weathering)
   - `copper_poisoning_and_golem_rules` (`2 << amp` damage, damage types, 4-block T-pattern waxed check, 369-tick golem step)
   - `inspect_id_reports_valid_and_unknown`
   - `jar_spec_constants_match_decompiled_values` (all decompiled constants from `ModItems`, `ModArmorMaterials`, `ICopperItem`, `ModEntities`, `ModEffects`, `WeatheringStationBlockEntity`)
2. **FakeHost SDK tests (`mod`):** **5 passed, 0 failed**
   - `registers_cleanly_on_fake_host`
   - `declares_all_97_blocks_and_12_items`
   - `registers_commands_with_valid_syntax`
   - `status_and_inspect_commands_work_on_fake_host`
   - `weathering_station_nbt_roundtrip_and_ticks`
3. **Content build (`tools/build_content.py`):**
   - `[[jar]]` wired with `--take assets/everythingcopper` (client-only passive layer; jar staged locally at `~/.local/share/horizon/jars/1ee693866bfd...jar`)
   - Clean-room Horizon 26.4.1 data generated: 4 damage types, 23 tags (`5 c`, `1 everythingcopper`, `17 minecraft`), 97 block loot tables, 73 recipes
4. **Pack & check `.hmod`:**
   - `cargo-horizon-mod build` succeeded (`Nightly compatibility: portable.`, native library `libeverythingcopper.so` compiled)
   - `.hmod` audit: **0 entries** under `assets/` (100% `ARR_USE_JAR` compliant), 0 foreign namespaces (`neoforge`/`productivebees` omitted)
   - Project-level `cargo-horizon-mod check` (run without overriding `PATH` to avoid portable rustc lacking `wasm32-unknown-unknown`): passed (`Everything is Copper uses 476 items of the API ... Made for 0342a42 ... Nightly compatibility: portable.`)
   - Registry check `cargo-horizon-mod check <file.hmod>`: reports `not found by SHA-512` solely because `everythingcopper-1.21.1-2.4.5.jar` is CurseForge-only and absent from Modrinth; `check.sh` verifies the locally staged jar's SHA-512 matches `horizon-mod.toml`

## Headless Live Verification

- Spec updated at [tests/headless_spec.json](file:///home/dawn/Documents/Claude/atm10a-horizon-ports/ports/everythingcopper/tests/headless_spec.json) (tests `everythingcopper status`, `everythingcopper inspect everythingcopper:copper_lantern`, `give` `copper_pickaxe`, `setblock` `copper_lantern`, `everythingcopper weather`, `everythingcopper wax`, and `setblock` `weathering_station`).
- Execution deferred to orchestrator's wave-level `horizon-launcher native-build` (per instructions).

## Known Gaps

See `STATUS.json["gaps"]` for the full honest list.
