# Testing — MEGA Cells (`megacells`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (13 passed, 0 failed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (5 passed, 0 failed) |
| 3 | Content build (`tools/build_content.py`) | Content | PASS (15 blocks, 95 items, 265 assets, 15 loot tables, 15 tags, 27 recipes kept / 182 foreign skipped, `UPSTREAM-LICENSE_megacells` kept) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/megacells.hmod`, 216,782 bytes, SHA-256 `3d7da81339bc43c2bf65388a0b14dacc59f3d4cf67917e876cd7823e8d826b2c`, native `libmegacells.so`, portable) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | Pending wave-level `horizon-launcher native-build` (spec ready at `tests/headless_spec.json`) |

## Pure-Rust Rules Coverage (`tests/logic/src/lib.rs`)
- `mod_id_validation`
- `storage_tiers_match_megaitems_bytecode` (1M–256M indices 6..=10, KB, bytes, bytes/type, idle drain, portable slots)
- `tier_parsing_from_item_and_block_ids`
- `energy_cell_exact_limits_and_fullness` (`12,800,000 AE`, `3,200 AE/t`, `25,600,000 FE`, `6,400 FE/t`, fullness 0..=4)
- `crafting_unit_specs_and_threads` (4 co-processing threads/accelerator, 1M..256M crafting storage bytes)
- `compression_registry_and_overrides` (vanilla chains + exact `compression_overrides.json` overrides + `#c:seeds -> NONE`)
- `compression_decompose_and_trace_units`
- `bulk_cell_insert_extract_filter_and_codec` (`u128` arithmetic beyond `u64::MAX`, filter compatibility, encode/decode round-trip)
- `radioactive_cell_config_gating_and_capacity` (`256,000 mB`, `spentNuclearWasteAllowed = false` default)
- `standard_cell_byte_and_type_accounting` (63 types, `bytes_per_type + ceil(count / 8)`, overflow refusal, codec round-trip)
- `push_direction_cycles_all_seven_states`
- `lava_transforms_and_commands`
- `formatting_helper`

## Horizon SDK `FakeHost` Coverage (`mod/src/lib.rs`)
- `registers_all_blocks_and_parts_on_fake_host`
- `commands_report_real_specs` (`/megacells info`, `energy`, `cells`, `compress`, unknown command passthrough)
- `bulk_and_standard_cell_nbt_round_trip` (real `megacells:bulk_item_cell` & `megacells:item_storage_cell_1m` `ItemStack` `minecraft:custom_data` round-trip)
- `energy_buffer_and_push_direction_rules`
- `container_layout_has_18_slots_all_faces`

## Artifact Audit
- Total `.hmod` entries: 566
- Foreign `data/` namespaces: none (`megacells`, `c`, `minecraft` only; `namespaces = []` in `horizon-mod.toml`)
- Foreign `assets/` namespaces: none (`megacells` only)
- Residual `neoforge:conditions` / `block_state_property` / `ae2:` refs in JSON: 0
- `features = ["testing"]` strictly in `[dev-dependencies]`
- All `data/megacells/horizon/block/*.json` use `"sounds": "minecraft:iron_block"`
- Command placeholders use typed `<item:id>`, `<step:integer>`, `<amount:integer>`
