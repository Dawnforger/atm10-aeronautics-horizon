# Testing: `sophisticatedstoragecreateintegration`

## Automated Verification (`check.sh`)

Run:
```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/sophisticatedstoragecreateintegration/check.sh
```

Latest result (**exit 0, 0 warnings**):
- **1/4 Pure-Rust logic tests (`tests/logic`):** `16 passed; 0 failed`
  - `mod_id_and_constants_valid`
  - `enum_parsers_and_display_round_trip`
  - `movement_allowed_check_matches_storage_blocks` (all 42 exact `StorageBlockBase` IDs from `sophisticatedstorage-1.21.1-1.6.10.2206.jar`, incl. `limited_<tier>_barrel_<1..=4>`, rejects reversed order and non-storage blocks `controller`/`storage_io`/`storage_link`/`decoration_table`/`*_storage_connector`)
  - `chest_transformer_blocks_exact`
  - `chest_transformer_mirror_and_y_rotation`
  - `double_chest_left_redirects_to_right_half` (incl. `double_chest_partner_pos` for both `LEFT` and `RIGHT`)
  - `transform_mirror_none_option_vs_some_none_matches_upstream_bytecode`
  - `nbt_component_mappers_round_trip_and_scope_filter`
  - `apply_components_to_nbt_removes_absent_keys`
  - `unknown_wood_type_falls_back_to_acacia`
  - `safe_schematic_nbt_writer_strips_contents_and_handles_wooden`
  - `linked_compatibility_matches_adapter_logic`
  - `interaction_priority_tree_exact`
  - `holder_lifecycle_and_registry`
  - `auxiliary_double_chest_half_and_contraption_destroyed_lifecycle`
  - `payload_wire_codecs_round_trip_and_reject_bad_bytes`
- **2/4 Horizon SDK / FakeHost tests (`mod`):** `5 passed; 0 failed`
  - `registers_cleanly_on_fake_host`
  - `commands_lifecycle_end_to_end` (all 11 `/ssci` subcommands: `status`, `list`, `check`, `transform`, `interact`, `mount`, `openness`, `link`, `destroy`, `safenbt`, `unmount`, unrelated command `None`)
  - `register_commands_no_duplicate_literals_and_server_stop_clears`
  - `payload_handlers_round_trip_and_validate`
  - `packed_and_missing_storage_payloads_handled_safely`
- **3/4 Content build (`tools/build_content.py`):** clean ARR check — source jar contains 0 upstream assets, 0 blockstates, 0 item models, 0 recipes, 0 loot tables, 0 lang keys; nothing extracted.
- **4/4 Pack & check `.hmod`:** `sophisticatedstoragecreateintegration 0.1.0-alpha.1` (26,805 bytes, SHA-256 `340aae6d629e847883952296a6211518abc9f48f28b7de782489f1bfc6b5446a`, portable nightly compatibility) copied to `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/sophisticatedstoragecreateintegration.hmod`.
- **Texture audit (`scaffold/texture_audit.py`):** `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`.

## Bytecode Audit Fixes

- Fixed reversed tiered limited barrel ID pattern (`<tier>_limited_barrel_<n>` -> real `limited_<tier>_barrel_<1..=4>` verified against `sophisticatedstorage-1.21.1-1.6.10.2206.jar`) and expanded `KNOWN_STORAGE_BLOCKS` to all 42 exact `StorageBlockBase` IDs.
- Fixed `StorageKind::from_block_id` classification for tiered limited barrels (now uses `limited_barrel_slots`) and exact `1..=4` slot counts in `MountedStorageState::new`.
- Added `apply_components_to_nbt` matching `MountedSophisticatedStorage.setNbtValueFromComponent` (absent components remove stale NBT keys).
- Added `double_chest_partner_pos`, `MountedStorageState::has_external_item_handler`, `is_linked_link_candidate`, `on_contraption_destroyed`, and `MountedStorageRegistry::mount_with_options`.
- Expanded `/ssci` command suite from 7 to 11 subcommands (`list`, `interact`, `link`, `destroy`).

## Headless Spec

`tests/headless_spec.json` exercises all 11 live `/ssci` commands (`status`, `check` for chest/tiered limited barrel/controller, `transform`, `interact` for linked packing tape + packed denial, `mount`, `list`, `openness`, `safenbt`, `link`, `destroy`, `unmount`) and forbids `failed to load mod.*sophisticatedstoragecreateintegration`, `panicked at.*sophisticatedstoragecreateintegration`, `Part is attached twice`, `recipes: invalid ingredient`, and `invalid data file.*sophisticatedstoragecreateintegration`.

Headless re-verification is pending `@verifier` wave run.

## Known Horizon 0342a42 API Gaps

1. No Create contraption APIs (`MountedItemStorageType`, `MovementBehaviour`, `BlockMovementChecks`, `MovedBlockTransformerRegistries`, `SafeNbtWriterRegistry`, `AbstractContraptionEntity`).
2. No `sophisticatedstorage` / `sophisticatedcore` host registries or block entities to bind live interactions automatically.
3. Upstream `sophisticatedcore:open_mounted_storage_inventory` is declared under owned namespace `sophisticatedstoragecreateintegration:` to avoid claiming a foreign namespace.
4. Custom client container screens and JEI/EMI/REI/InventoryTweaksRefoxed compat plugins have no upstream targets in Horizon 0342a42.
