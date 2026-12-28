# Testing: `sophisticatedstoragecreateintegration`

## Automated Verification (`check.sh`)

Run:
```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/sophisticatedstoragecreateintegration/check.sh
```

Latest result (**exit 0, 0 warnings**):
- **1/4 Pure-Rust logic tests (`tests/logic`):** `13 passed; 0 failed`
  - `mod_id_and_constants_valid`
  - `enum_parsers_and_display_round_trip`
  - `movement_allowed_check_matches_storage_blocks`
  - `chest_transformer_blocks_exact`
  - `chest_transformer_mirror_and_y_rotation`
  - `double_chest_left_redirects_to_right_half`
  - `nbt_component_mappers_round_trip_and_scope_filter`
  - `unknown_wood_type_falls_back_to_acacia`
  - `safe_schematic_nbt_writer_strips_contents_and_handles_wooden`
  - `linked_compatibility_matches_adapter_logic`
  - `interaction_priority_tree_exact`
  - `holder_lifecycle_and_registry`
  - `payload_wire_codecs_round_trip_and_reject_bad_bytes`
- **2/4 Horizon SDK / FakeHost tests (`mod`):** `3 passed; 0 failed`
  - `registers_cleanly_on_fake_host`
  - `commands_lifecycle_end_to_end` (`ssci status`, `check`, `transform`, `mount`, `openness`, `safenbt`, `unmount`, unrelated command `None`)
  - `payload_handlers_round_trip_and_validate` (C2S decode validation, openness update, S2C reply, client mirror, cleanup)
- **3/4 Content build (`tools/build_content.py`):** clean ARR check — source jar contains 0 upstream assets, 0 blockstates, 0 item models, 0 recipes, 0 loot tables, 0 lang keys; nothing extracted.
- **4/4 Pack & check `.hmod`:** `sophisticatedstoragecreateintegration 0.1.0-alpha.1` (23,024 bytes, SHA-256 `78e36c522c8d8824dc64c2daef2d95ac63d5d4d29cd9e5e8f036d6bca02b21b6`, portable nightly compatibility) copied to `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/sophisticatedstoragecreateintegration.hmod`.

## Headless Spec

`tests/headless_spec.json` exercises live `/ssci` commands (`status`, `check`, `transform`, `mount`, `openness`, `safenbt`, `unmount`) and checks for clean load/no panics/`Part is attached twice`.

Headless run is **pending** the orchestrator's wave-level `horizon-launcher native-build` (workers do not invoke `native-build` directly).

## Known Horizon 0342a42 API Gaps

1. No Create contraption APIs (`MountedItemStorageType`, `MovementBehaviour`, `BlockMovementChecks`, `MovedBlockTransformerRegistries`, `SafeNbtWriterRegistry`, `AbstractContraptionEntity`).
2. No `sophisticatedstorage` / `sophisticatedcore` host registries or block entities to bind live interactions automatically.
3. Upstream `sophisticatedcore:open_mounted_storage_inventory` is declared under owned namespace `sophisticatedstoragecreateintegration:` to avoid claiming a foreign namespace.
4. Custom client container screens and JEI/EMI/REI/InventoryTweaksRefoxed compat plugins have no upstream targets in Horizon 0342a42.
