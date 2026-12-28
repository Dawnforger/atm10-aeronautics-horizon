# Testing — Refined Storage - Mekanism Integration (`refinedstorage_mekanism_integration`)

- **Mode:** `native` | **Asset policy:** `PERMISSIVE_EXTRACT` (MIT)
- **Target:** Horizon Nightly `nightly-2026-12-25-0342a42` (MC 26.4.1)
- **Upstream jar:** `refinedstorage-mekanism-integration-1.2.0.jar`

## Verification Results

Run `bash ports/refinedstorage_mekanism_integration/check.sh`:

1. **Pure-Rust logic tests (`tests/logic`):** **12 passed, 0 failed**
   - `exact_upstream_constants` (`BUCKET_AMOUNT=1000`, `PROCESSING_PATTERN_LIMIT=16000`, `DEFAULT_TRANSFER_RATE=1000`, `STACK_UPGRADE_TRANSFER_RATE=64000`)
   - `exact_capacities_and_energy_usage` (`64b=64,000 mB/2 FE/t`, `256b=256,000 mB/4 FE/t`, `1024b=1,024,000 mB/6 FE/t`, `8192b=8,192,000 mB/8 FE/t`, `creative=Infinite/16 FE/t`)
   - `ids_and_parsing_round_trip`
   - `finite_storage_insert_extract_simulate`
   - `creative_storage_is_infinite_and_non_depleting`
   - `invalid_ids_and_zero_amounts_rejected`
   - `disassembly_rules_match_upstream`
   - `upgrade_paths_and_craft_matching_preserve_contents`
   - `codec_round_trip_and_clamping`
   - `transfer_quota_rules`
   - `formatting_outputs_contain_key_fields`
   - `smoke_mod_id_valid`
2. **FakeHost SDK tests (`mod`):** **4 passed, 0 failed**
   - `registers_cleanly_on_fake_host`
   - `state_tracks_and_removes_block_storage`
   - `info_and_status_commands_respond`
   - `tier_and_quota_commands_handle_arguments`
3. **Content build (`tools/build_content.py`):**
   - `data`: 29 copied, 0 invalid JSON (`minecraft` pickaxe tag + `refinedstorage_mekanism_integration` namespace only)
   - `assets`: 59 extracted (5 blockstates, 20 models, 16 textures, 18 lang files) + `en_us.json` patched
   - `horizon`: 5 blocks, 9 non-block items, 14 Horizon 26.4.1 item model definitions, 1 creative tab
   - `loot_table`: 5 converted (`refinedstorage:storage_block` replaced with `minecraft:copy_components` for `custom_name` & `custom_data`)
   - `advancement`: 1 converted (absent parent `refinedstorage:drives` removed)
   - `recipe`: 28 normalized to MC 26.4.1 flat ingredient syntax (16 upstream shaped/shapeless + 12 expanded lower-tier upgrade recipes)
4. **Package & check (`cargo-horizon-mod build` & `check`):**
   - Output: `dist/refinedstorage_mekanism_integration.hmod` (105,059 bytes, 131 entries, SHA-256 `705d62ddb2d50043e6b138037a6163bdf011a23a2012bb11c28f986f219b7370`)
   - Native library: `librefinedstorage_mekanism_integration.so` (nightly compatibility: **portable**)
   - Data namespaces: `['minecraft', 'refinedstorage_mekanism_integration']`
   - Asset namespaces: `['refinedstorage_mekanism_integration']`
   - `features = ["testing"]` is strictly in `[dev-dependencies]` only.

## Headless Live Spec

`tests/headless_spec.json` exercises:
- `/rs_mek info` (verifies exact tiers/capacities/FE/t)
- `/rs_mek tier refinedstorage_mekanism_integration:8192b`
- `/rs_mek quota 5000`
- Giving `refinedstorage_mekanism_integration:64b_chemical_storage_disk`, inserting `mekanism:oxygen 4000`, inspecting (`4000 / 64000 mB`), extracting `1500`, clearing `2500`
- Placing `refinedstorage_mekanism_integration:256b_chemical_storage_block` and checking `/rs_mek status`

Live headless execution is pending the orchestrator's wave-level `horizon-launcher native-build`.
