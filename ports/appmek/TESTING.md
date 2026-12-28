# Testing: Applied Mekanistics (`appmek`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR` (zero upstream textures, models, sounds, or lang files in `mod/assets/` or `dist/appmek.hmod`; client-only `[[jar]]` layer wired via `cargo-horizon-mod horizon-mod use-jar` taking `assets/appmek` and `assets/ae2/screens/terminals/portable_chemical_cell.json`).
- **Horizon target:** `nightly-2026-12-25-0342a42` (`0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC 26.4.1).

## Results

Running `bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/appmek/check.sh`:

1. **Pure-Rust logic tests (`tests/logic`):** **11 passed, 0 failed, 0 warnings**
   - `mod_and_item_ids_are_valid`
   - `key_type_constants_match_upstream` (`appmek:chemical`, `125`/`8000`/`1000` mB, `0x80CAFF`, `5`/`18` types, `20000.0` AE)
   - `tier_specs_match_ae2_storage_tier_and_appmek` (1k–256k storage + portable cell specs)
   - `cell_insert_extract_and_byte_math`
   - `cell_enforces_type_limit_and_byte_capacity`
   - `radioactive_chemicals_blacklisted_everywhere` (cells, condenser, overflow void)
   - `upgrade_preserves_contents_and_disassemble_guards_non_empty`
   - `encode_decode_roundtrip_is_deterministic`
   - `p2p_tunnel_distribution_matches_upstream_algorithm` (empty, exact split, spillover, amount < outputs, insufficient capacity)
   - `qio_adapter_enforces_security_and_capacity` (private owner UUID + public)
   - `formatting_and_helpers`
2. **Horizon SDK `FakeHost` tests (`mod`):** **4 passed, 0 failed, 0 warnings**
   - `registers_all_twelve_items_and_commands`
   - `info_and_p2p_commands_work_from_console`
   - `held_cell_fill_blacklist_upgrade_drain_disassemble_lifecycle`
   - `custom_data_roundtrip_and_portable_cell_item_bar`
3. **Content generation (`tools/build_content.py`):**
   - `[ARR_USE_JAR] items=12 creative_tabs=1 tags=1 recipes=11 jar_wired=True source=Applied-Mekanistics-1.6.3.jar`
4. **Package & check (`cargo-horizon-mod build` + `check`):**
   - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/appmek.hmod` (33,244 bytes, SHA-256 `225b0c4ff580b32aa366a54e25688a277e6e515b5656f2a100e389753f6f0b96`)
   - `jar appmek 1.6.3 (1a693c3c0586): verified`
   - `Nightly compatibility: portable`
   - Audited `.hmod` entries: contains only clean-room Rust source, Horizon 26.4.1 JSON declarations, 11 `neoforge:mod_loaded`-gated recipes, optional item tag, and 12 ~100-byte 26.4.1 `assets/appmek/items/*.json` model-definition bridges.

## Headless Spec

`tests/headless_spec.json` is ready for wave-level native-build verification (do not run `horizon-launcher native-build` from worker):
- `/appmek info` -> asserts `appmek:chemical`
- `/appmek p2p 1000 100,1000,1000` -> asserts `567 mB`
- Equip `appmek:chemical_storage_cell_1k`, verify inventory
- `/appmek fill oxygen 16000` -> asserts `Inserted 16 B`
- `/appmek fill polonium 1000` -> asserts `Rejected`
- `/appmek disassemble` (non-empty) -> asserts `non-empty`
- `/appmek upgrade 16k` -> asserts `from 1k to 16k`
- `/appmek drain oxygen 16000` -> asserts `Extracted 16 B`
- `/appmek disassemble` (empty) -> asserts `ae2:cell_component_16k`
- Give `appmek:chemical_p2p_tunnel`, verify inventory

## Known Horizon 0342a42 API / Test Notes

- `mod_api::testing::FakeHost` runs with `current_phase() == ModPhase::Packages` in external mod test crates, which refuses `living_hand_item`; cell command mutations are tested directly via `run_cell_command` on `FakeHost`, while the live player-hand dispatch runs under `ModPhase::World`.
- Full inter-mod AE2/Mekanism runtime hooks (MEStorage grid attachment, P2P cable host, QIO block capability, custom recipe serializers, terminal GUI) are documented in `STATUS.json["gaps"]`.
