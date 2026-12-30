# Testing: Applied Mekanistics (`appmek`)

- **Mode:** `native`
- **Declared blocks:** `0` (upstream `Applied-Mekanistics-1.6.3.jar` declares 0 blocks and 0 blockstates)
- **Declared items:** `12` (`chemical_cell_housing`, `chemical_storage_cell_{1k..256k}`, `portable_chemical_cell_{1k..256k}`, `chemical_p2p_tunnel`)
- **Asset policy:** `ARR_USE_JAR` (zero upstream textures, models, sounds, or lang files in `mod/assets/` or `dist/appmek.hmod`; client-only `[[jar]]` layer wired via `cargo-horizon-mod horizon-mod use-jar` taking `assets/appmek` and `assets/ae2/screens/terminals/portable_chemical_cell.json`).
- **Horizon target:** `nightly-2026-12-25-0342a42` (`0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC 26.4.1).

## Audit Fixes Applied

1. **Texture audit `89% (ok=False)` -> `100% (ok=True, arr=0)`:**
   - Generated 11 clean-room standalone item models under `mod/assets/appmek/models/item/standalone_*.json` replacing missing `ae2:item/p2p_tunnel_base` parent and missing `ae2:item/{storage_cell_led,portable_cell_led,portable_cell_screen}` texture layers while keeping the real `appmek:*` textures from the verified `[[jar]]` layer.
   - Added `mod/assets/minecraft/atlases/blocks.json` (`minecraft:single` for `appmek:part/p2p_tunnel_chemical`) so the P2P tunnel sprite is stitched into the blocks atlas.
2. **Cross-mod recipe & advancement gating:**
   - Removed unconditional `mod/data/appmek/recipe/*.json` files (Horizon does not evaluate `neoforge:conditions`).
   - Generated `mod/src/gated_data.rs` containing all 11 normalized MC 26.4.1 crafting recipes and all 11 recipe-unlock advancements, injected in `Hooks::data_pack_files` strictly gated on `host.mods().get("ae2")` (and `mekanism` for `chemical_cell_housing`).
3. **Upstream parity & bug fixes:**
   - Fixed creative tab icon to match upstream `AMItems.lambda$static$0()`: `appmek:chemical_storage_cell_64k` (was `1k`).
   - Fixed `ChemicalCellState::available_space_for` to normalize unnamespaced/uppercase chemical IDs before checking `entries.contains_key`.
   - Fixed `is_chemical_allowed` / `condenser_accepts` / `can_void_overflow` to normalize unnamespaced chemical IDs (e.g. `"polonium"` -> `"mekanism:polonium"`).
   - Added `UpgradeCard`, `STORAGE_CELL_UPGRADES`, `PORTABLE_CELL_UPGRADES`, `CellSpec::supported_upgrades()`, `CellSpec::equal_distribution_per_type_limit()` matching `AppliedMekanistics.initializeUpgrades()`, and surfaced supported upgrades in `ChemicalCellPart::tooltip`.
   - Added `format_qio_frequency` matching `text.appmek.qio_frequency` (`"QIO Frequency (%s)"`).
   - Avoided redundant `set_main_hand` writes when `/appmek fill` inserts `0 mB` or `/appmek drain` extracts `0 mB`.
   - Fixed `chemical_arg` to remap Brigadier's default `minecraft:` namespace to `mekanism:` for **both** `CommandArgumentValue::Id` and `CommandArgumentValue::String` (Horizon `0342a42` delivers `<chemical:id>` as `CommandArgumentValue::String("minecraft:...")`).

## Results

Running `bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/appmek/check.sh` and `python3 /home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold/texture_audit.py appmek`:

1. **Pure-Rust logic tests (`tests/logic`):** **14 passed, 0 failed, 0 warnings**
   - `mod_and_item_ids_are_valid`
   - `key_type_constants_match_upstream` (`appmek:chemical`, `125`/`8000`/`1000` mB, `0x80CAFF`, `5`/`18` types, `20000.0` AE)
   - `tier_specs_match_ae2_storage_tier_and_appmek` (1k–256k storage + portable cell specs)
   - `cell_insert_extract_and_byte_math`
   - `cell_enforces_type_limit_and_byte_capacity`
   - `radioactive_chemicals_blacklisted_everywhere` (cells, condenser, overflow void)
   - `available_space_and_blacklist_normalize_unnamespaced_ids`
   - `upgrade_cards_and_equal_distribution_match_upstream`
   - `upgrade_preserves_contents_and_disassemble_guards_non_empty`
   - `encode_decode_roundtrip_is_deterministic`
   - `decode_skips_invalid_and_zero_entries`
   - `p2p_tunnel_distribution_matches_upstream_algorithm`
   - `qio_adapter_enforces_security_and_capacity`
   - `formatting_and_helpers`
2. **Horizon SDK `FakeHost` tests (`mod`):** **8 passed, 0 failed, 0 warnings**
   - `registers_all_twelve_items_and_commands`
   - `info_and_p2p_commands_work_from_console`
   - `held_cell_fill_blacklist_upgrade_drain_disassemble_lifecycle`
   - `custom_data_roundtrip_and_portable_cell_item_bar`
   - `gated_data_pack_files_gate_on_ae2_and_mekanism`
   - `noop_fill_drain_and_downgrade_do_not_mutate_hand`
   - `p2p_command_rejects_invalid_inputs_and_console_cell_warns`
   - `chemical_id_argument_handles_namespaced_and_bare_ids`
3. **Content generation (`tools/build_content.py`):**
   - `[ARR_USE_JAR] items=12 standalone_models=11 creative_tabs=1 tags=1 gated_recipes=11 gated_advancements=11 jar_wired=True source=Applied-Mekanistics-1.6.3.jar`
4. **Texture audit (`scaffold/texture_audit.py appmek`):**
   - `appmek tex=100% ok=True blk=0/0 itm=12/12 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`
5. **Package & check (`cargo-horizon-mod build` + `check`):**
   - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/appmek.hmod` (37,164 bytes, 46 entries, SHA-256 `3d587e5c8e522c25f36cb6006083fbf8570d32d434a4e72e4ed37afc904023fc`)
   - `jar appmek 1.6.3 (1a693c3c0586): verified`
   - `Nightly compatibility: portable`

## Headless Spec

`tests/headless_spec.json` is expanded and ready for `@verifier`'s `wave_verify.py` run:
- `/appmek info` -> asserts `appmek:chemical`
- `/appmek p2p 1000 100,1000,1000` -> asserts `567 mB`
- Equip `appmek:chemical_storage_cell_1k`, fill oxygen `16000` -> `Inserted 16 B`, reject `polonium` -> `Rejected mekanism:polonium`, block non-empty disassemble, upgrade `16k`, drain `16000`, disassemble -> `ae2:cell_component_16k`
- Equip `appmek:portable_chemical_cell_1k`, `/appmek cell` -> `0 / 512 bytes`, fill hydrogen `8000` -> `9 / 512 bytes`, reject `mekanism:nuclear_waste` -> `Rejected mekanism:nuclear_waste`, upgrade `4k`, reject downgrade `1k` -> `target tier must be higher`
- Give `appmek:chemical_cell_housing` and `appmek:chemical_p2p_tunnel`, verify inventory
- Strict `forbidden_log_patterns`: `failed to load mod.*appmek`, `panicked at.*appmek`, `invalid data file`, `skipped: recipe.*appmek`

## Known Horizon 0342a42 API / Test Notes

- `mod_api::testing::FakeHost` runs with `current_phase() == ModPhase::Packages` in external mod test crates, which refuses `living_hand_item` and `host.mods()`; both paths execute live in `ModPhase::Reloading` / `ModPhase::World`.
- Full inter-mod AE2/Mekanism runtime hooks (MEStorage grid attachment, P2P cable host, QIO block capability, custom recipe serializers, terminal GUI) are documented in `STATUS.json["gaps"]`.
