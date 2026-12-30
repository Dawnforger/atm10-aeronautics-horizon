# Testing — Create Stock Bridge

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (14/14, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (6/6, 0 warnings) |
| 3 | Content build (`tools/build_content.py`) | Assets/Data | PASS (`data=3`, `mc_tags=2`, `extracted_assets=12`, `cleanroom_textures=5`, `notice=yes`) |
| 4 | Texture audit (`scaffold/texture_audit.py createstockbridge`) | Assets | PASS (`tex=100%`, `ok=True`, `blk=1/1`, `itm=2/2`, `furn=0`, `fb=0`, `ldr=0(up:2)`, `mtex=0`, `arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (`42444` bytes, portable native `.hmod`, SHA-256 `8417859d9d62339474824329b85814a01496d0940457525c0ec5c9c68975bc62`, 0 warnings, `NOTICE` bundled) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending `@verifier` wave run (`tests/headless_spec.json` expanded to `y=100`, `loot give mine` drop check, `patterns`, `info`, `priority`, `links`, strict forbidden log patterns) |

## Deep-Audit Fixes Applied
1. **Texture audit `85% -> 100%` (`ok=True`):** Replaced mismatched `minecraft:barrel` template (which triggered `furnace_templates` / `template_fallback_risk` for missing `lit`/`facing` variants) with `minecraft:iron_block` (`hardness: 2.0`, `explosion_resistance: 6.0`, `sounds: minecraft:iron_block`, `requires_tool: true`, `occludes: false`) and updated `blockstates/ae_bridge.json` to `{"variants": {"": {"model": "createstockbridge:block/ae_bridge"}}}`. Added explicit `assets/minecraft/atlases/blocks.json` listing all 4 `createstockbridge:block/*` textures.
2. **MC 26.4.1 loot table schema:** Converted `data/createstockbridge/loot_table/blocks/ae_bridge.json` to integer `rolls: 1`, nested `condition: {"type": "minecraft:survives_explosion"}`, no `bonus_rolls`.
3. **Cross-mod recipe/advancement gating:** Removed static `data/createstockbridge/recipe/ae_bridge.json` and `data/createstockbridge/advancement/recipes/misc/ae_bridge.json` (referencing unported `ae2:`/`create:` items). Emitted dynamically via `Hooks::data_pack_files` only when both `ae2` and `create` are detected in `ctx.mods()`, using MC 26.4.1 flattened recipe keys and plural `conditions.recipes`.
4. **Namespace fence & MIT attribution:** Removed `ae2` from `NAMESPACES` in `tools/build_content.py` (drops `assets/ae2/screens/csb_bridge.json` & `assets/ae2/textures/guis/csb_bridge.png` which violated Horizon's namespace fence). Bundled `NOTICE` into `mod/NOTICE` so it ships inside `.hmod`.
5. **Runtime parity fixes (`mod/src/lib.rs`, `game.rs`, `rules.rs`):**
   - Only drain insert slots `0..9` into `local_stock` when `state.online` (matches upstream `grid != null`).
   - Always upsert `BridgeNetwork` when `remote_summary` changes on sync ticks, even with no pending requests.
   - Merge fulfilled items into existing partial stacks in extract slots `9..18` before occupying empty slots.
   - Added `BlockEntityPart::can_place_item` enforcing insert-only slots `0..9`.
   - Added `pre_remove_side_effects`, `on_chunk_unloaded`, and `BlockPart::on_destroyed_by_player` cleanup to unregister broken/unloaded bridges and drop pending ops/redstone.
   - Added `/stockbridge patterns <pos:block_pos>` and `patterns=` readout in `info`/right-click summary.

## Test Coverage

### `tests/logic` (14 tests, zero Horizon deps)
- `constants_match_upstream_bytecode`
- `id_validation_and_address_sanitization`
- `sync_tick_staggers_by_block_pos_hash`
- `clamp_request_amount_enforces_nine_stack_cap_and_stock`
- `redstone_power_controls_powered_flag_and_packager_cutoff`
- `inventory_insert_extract_and_slot_ranges`
- `push_pattern_and_sync_tick_dispatch_and_remove_zeros`
- `prepare_packages_batches_matching_address_and_order_only`
- `create_request_respects_online_redstone_and_stock`
- `network_aggregates_peers_skips_self_and_fulfills_by_priority`
- `disabled_or_different_freq_bridge_excluded_from_summary`
- `conditional_data_pack_files_require_both_ae2_and_create`
- `remove_at_pos_matching_prefers_exact_freq_and_handles_unique_pos`
- `extract_buffer_merges_partial_stacks_and_returns_overflow`

### `mod/` FakeHost SDK tests (6 tests)
- `registers_cleanly_on_fake_host`
- `nbt_round_trip_preserves_bridge_state`
- `commands_register_and_execute_on_fake_host`
- `data_pack_files_gated_on_ae2_and_create`
- `commands_cover_patterns_priority_bind_stock_request_and_links`
- `commands_validate_placeholders_and_text_last`
