# Testing — Create Stock Bridge

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (11/11, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (3/3, 0 warnings) |
| 3 | Content build (`tools/build_content.py`) | Assets/Data | PASS (`data=3`, `mc_tags=2`, `extracted_assets=14`, `cleanroom_textures=5`) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`41044` bytes, portable native `.hmod`, SHA-256 `e57d7107baf27bedc4a2786314a92183981104838b80a29cb026903c772de1be`) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending wave-level `native-build` (`tests/headless_spec.json` updated) |

## Test Coverage

### `tests/logic` (11 tests, zero Horizon deps)
- `constants_match_upstream_bytecode` — verifies `priority=100`, `idle_power=4.0`, `lazy_tick=10`, `sync_interval=20`, `9+9=18` slots, `redstone=15` cutoff
- `id_validation_and_address_sanitization` — validates namespaced IDs and 64-char package address sanitization
- `sync_tick_staggers_by_block_pos_hash` — verifies exact `gameTime % 20 == abs(pos.hashCode()) % 20` stagger
- `clamp_request_amount_enforces_nine_stack_cap_and_stock` — verifies `min(clamp(req, 0, max_stack*9), stock)`
- `redstone_power_controls_powered_flag_and_packager_cutoff` — verifies `>0` powered and `==15` packager cutoff
- `inventory_insert_extract_and_slot_ranges` — verifies `0..9` insert / `9..18` extract buffers, merging, draining, full handling
- `push_pattern_and_sync_tick_dispatch_and_remove_zeros` — verifies `pushPattern` summation, pulse flag, zero-entry cleanup, available patterns
- `prepare_packages_batches_matching_address_and_order_only` — verifies exact address/orderId/free-slot batching
- `create_request_respects_online_redstone_and_stock` — verifies `processRequest` gating and idle AE power usage
- `network_aggregates_peers_skips_self_and_fulfills_by_priority` — verifies self-exclusion and priority-ordered fulfillment
- `disabled_or_different_freq_bridge_excluded_from_summary` — verifies redstone-disabled and foreign-frequency filtering

### `mod/` FakeHost SDK tests (3 tests)
- `registers_cleanly_on_fake_host` — verifies `testing::with_mods` registration and 18-slot `ModContainer` routing
- `nbt_round_trip_preserves_bridge_state` — verifies NBT encode/decode for freq UUID, address, priority, redstone, requests, stock
- `commands_register_and_execute_on_fake_host` — verifies `/stockbridge` command registration and `status`/`address` execution
