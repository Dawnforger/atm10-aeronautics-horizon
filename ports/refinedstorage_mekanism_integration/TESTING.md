# Testing — Refined Storage - Mekanism Integration (`refinedstorage_mekanism_integration`)

- **Mode:** `native` | **Asset policy:** `PERMISSIVE_EXTRACT` (MIT — `NOTICE` bundled in `mod/NOTICE` and `.hmod`)
- **Target:** Horizon Nightly `nightly-2026-12-25-0342a42` (MC 26.4.1)
- **Upstream jar:** `refinedstorage-mekanism-integration-1.2.0.jar` (57 classes, 5 blockstates, 14 item models, 37 upstream `en_us` keys)
- **Declared blocks:** **5** (`64b`, `256b`, `1024b`, `8192b`, `creative_chemical_storage_block`); **14** total items (5 blocks, 5 disks, 4 parts)

## Verification Results

Run `bash ports/refinedstorage_mekanism_integration/check.sh`:

1. **Pure-Rust logic tests (`tests/logic`):** **14 passed, 0 failed**
   - `exact_upstream_constants` (verified via `javap`: `BUCKET_AMOUNT=1000`, `PROCESSING_PATTERN_LIMIT=16000`, `DEFAULT_TRANSFER_RATE=1000`, `STACK_UPGRADE_TRANSFER_RATE=64000`)
   - `exact_capacities_and_energy_usage` (verified via `javap` on `ChemicalStorageVariant` + `Config$ChemicalStorageBlockEntry`: `64b=64,000 mB/2 FE/t`, `256b=256,000 mB/4 FE/t`, `1024b=1,024,000 mB/6 FE/t`, `8192b=8,192,000 mB/8 FE/t`, `creative=Infinite/16 FE/t`)
   - `ids_and_parsing_round_trip`
   - `from_block_id_and_block_upgrade_paths`
   - `finite_storage_insert_extract_simulate`
   - `creative_storage_is_infinite_and_non_depleting`
   - `creative_codec_and_summary_format`
   - `invalid_ids_and_zero_amounts_rejected`
   - `disassembly_rules_match_upstream`
   - `upgrade_paths_and_craft_matching_preserve_contents`
   - `codec_round_trip_and_clamping`
   - `transfer_quota_rules`
   - `formatting_outputs_contain_key_fields`
   - `smoke_mod_id_valid`
2. **FakeHost SDK tests (`mod`):** **8 passed, 0 failed**
   - `registers_cleanly_on_fake_host`
   - `state_tracks_and_removes_block_storage`
   - `info_and_status_commands_respond`
   - `tier_and_quota_commands_handle_arguments`
   - `compat_recipes_gate_on_parent_mods` (0 recipes emitted standalone; 4 with `mekanism` only; 16 with `refinedstorage` + `mekanism`)
   - `block_entity_storage_persists_and_clears_via_replace_data` (verifies `replace_data` clears `chemicals` to `""`)
   - `collect_components_returns_storage_only_when_non_empty`
   - `craft_upgrade_and_loot_drops_preserve_chemicals`
3. **Texture Audit (`scaffold/texture_audit.py refinedstorage_mekanism_integration`):**
   - **`tex=100% ok=True blk=5/5 itm=14/14 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`** (up from **93% `ok=False`**)
   - Fixed 14 bare vanilla model parents (`block/cube_all` -> `minecraft:block/cube_all`, `item/generated` -> `minecraft:item/generated`).
   - Added explicit `assets/minecraft/atlases/blocks.json` (15 `minecraft:single` sources covering all referenced block/item textures).
4. **Content build (`tools/build_content.py`):**
   - `data`: 29 extracted, 0 invalid JSON (`minecraft` pickaxe tag + `refinedstorage_mekanism_integration` namespace only)
   - `assets`: 59 extracted + 14 item defs + `assets/minecraft/atlases/blocks.json` (74 mod asset files total)
   - `loot_table`: 5 converted to MC 26.4.1 (`modifier` `minecraft:copy_components` + `include` incl. `refinedstorage_mekanism_integration:chemical_storage` + `random_sequence`)
   - `advancement`: 1 converted (absent parent `refinedstorage:drives` removed; MC 26.4.1 `"background": "minecraft:gui/advancements/backgrounds/stone"` added)
   - `recipe`: 12 standalone upgrade recipes kept in `mod/data/`; 16 cross-mod recipes moved to generated `mod/src/compat_recipes.rs` and gated dynamically via `Hooks::data_pack_files` on `ctx.mods()`
   - `NOTICE` bundled into `mod/NOTICE` (inside `.hmod`)
5. **Package & check (`cargo-horizon-mod build` & `check`):**
   - Output: `dist/refinedstorage_mekanism_integration.hmod` (106,724 bytes, 118 entries, SHA-256 `8f73fe9de0469022ba3b20127085f6bcf01b81d8c272990efaf9818c5a87e9d0`)
   - Native library: `librefinedstorage_mekanism_integration.so` (nightly compatibility: **portable**)
   - `data_ns=['minecraft', 'refinedstorage_mekanism_integration']`, `asset_ns=['minecraft', 'refinedstorage_mekanism_integration']`
   - `features = ["testing"]` is strictly in `[dev-dependencies]` only.

## Headless Live Spec

`tests/headless_spec.json` exercises:
- `/rs_mek info`, `/rs_mek tier refinedstorage_mekanism_integration:8192b`, `/rs_mek quota 5000`
- Held disk flow: `give` -> `insert mekanism:oxygen 4000` -> `inspect` -> `extract 1500` -> `clear` (`Cleared 2500 mB`)
- Open-air `y=100` block flow: `setblock 2 100 0 refinedstorage_mekanism_integration:256b_chemical_storage_block` + `assert_block` -> `rs_mek block insert 2 100 0 mekanism:hydrogen 8000` -> `block inspect` (`8000 / 256000 mB`) -> `block extract 3000` -> `block clear` (`Cleared 5000 mB`) -> `block inspect` (`empty (disassemblable)`) -> `rs_mek status` (`Tracked chemical storage blocks: 0`)
- Loot table check: `loot give @s mine 2 100 0` + `assert_inventory` (`min: 1`)
- Strict `forbidden_log_patterns` covering mod load errors, panics, `invalid data file.*refinedstorage_mekanism_integration`, `Visible advancement roots must have background`, and `invalid ingredient.*#c:(ingots/osmium|silicon)`.

Live headless re-verification (`wave_verify.py` + `visual_block_check.py`) is pending `@verifier`.
