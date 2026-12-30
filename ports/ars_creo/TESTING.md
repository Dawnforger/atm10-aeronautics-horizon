# Testing — Ars Creo

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS — 13/13 passed (0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS — 9/9 passed (0 warnings) |
| 3 | Content extraction & 26.4.1 normalization (`tools/build_content.py`) | Content | PASS — MC 26.4.1 loot table (`rolls: 1`, no `bonus_rolls`, singular `condition: {"type": "minecraft:survives_explosion"}`, `random_sequence`), inline `mod/src/optional_data.rs` cross-mod recipe gated on `ars_nouveau` + `create`, `assets/minecraft/atlases/blocks.json`, `mod/NOTICE`, 9 extracted assets, Horizon block def, 27-element static block model, 6-way blockstate, 26.4.1 item def |
| 4 | `texture_audit.py ars_creo` | Audit | PASS — `tex=100% ok=True blk=1/1 itm=1/1 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS — `dist/ars_creo.hmod` (36,060 bytes, 24 entries, `portable`, `NOTICE` + `assets/minecraft/atlases/blocks.json` present, SHA-256 `ef42b183d496fe7cd2dc181b71facdd37af9684a219c9176e1b987de71a8c8b5`) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending Wave 4 `@verifier` re-run (`tests/headless_spec.json` updated to open-air `y=100`, verifies `source`/`display turret`, base 16 RPM vs gold-boosted 24 RPM, vertical wheel ignores gold boost, `give` + `assert_inventory`, `loot give @p mine` drop test, forbids `recipes: invalid ingredient` and `invalid data file.*ars_creo`) |

## Audit Fixes Applied (Wave 4 #8)
1. **Bundled `NOTICE` inside `.hmod`** (`PERMISSIVE_EXTRACT`): `tools/build_content.py` syncs `NOTICE` -> `mod/NOTICE`; verified `NOTICE` at root of `dist/ars_creo.hmod`.
2. **Fixed MC 1.21.1 -> 26.4.1 loot table schema** (`data/ars_creo/loot_table/blocks/starbuncle_wheel.json`): replaced `"rolls": 1.0`, `"bonus_rolls": 0.0`, and plural `"conditions": [{"condition": ...}]` with integer `"rolls": 1`, singular pool-level `"condition": {"type": "minecraft:survives_explosion"}`, and `"random_sequence": "ars_creo:blocks/starbuncle_wheel"`.
3. **Gated cross-mod recipe cleanly** (`mod/src/optional_data.rs`): moved `starbuncle_wheel.json` (which references `ars_nouveau:starbuncle_charm` and `create:water_wheel`) out of static `mod/data/` into inline `mod/src/optional_data.rs` (zero `include_bytes!`), emitted via `Hooks::data_pack_files` only when both `ars_nouveau` and `create` are loaded in `ctx.mods()`.
4. **Registered block atlas** (`assets/minecraft/atlases/blocks.json`): added `{"type": "single", "resource": "ars_creo:block/starbuncle_wheel"}`.
5. **Bytecode-verified rules (`javap -c -p` on `ars_creo-1.21.1-5.4.0.jar`)**: confirmed `CreoConfig` (16/24 RPM, 16.0 SU/RPM), `StarbuncleWheelBlock` (placement copy/sneak-flip, shaft axis, radii 1.0/1.125), `StarbuncleWheelTile` (clockwise gold block check, vertical ignore), `PotionTank` (2.5 mB / 0.4 ceil), `SourceJarInfo` (10,000 max, `min(11, max(0, source/1000+1))`), `CreativeSourceJarInfo` (1,000,000), `TurretDisplaySource`, `SourceJarDisplaySource`, and `Basic/Timer/Enhanced` turret behaviors.
6. **Runtime polish & commands (`mod/src/lib.rs`, `mod/src/game.rs`)**: added `nbt_double` stress capacity change check in `block_entity_tick`, extracted `initial_wheel_nbt`, replaced dead `format_source_display` call with `ars_creo source <amount:integer>` and `ars_creo display turret <spell:text>` (all `<name:kind>` typed placeholders; `CommandArgumentValue::Id` and `String` accepted for `spell`).

## Test Coverage Breakdown

### `tests/logic` (13 unit tests, pure Rust / zero Horizon types)
- Original 10 tests + `wheel_config_negative_guards_and_all_facings`, `potion_tank_edge_cases`, `contraption_source_pool_zero_and_empty`.

### `mod/` (9 `FakeHost` SDK integration tests)
- `registers_wheel_parts_cleanly_on_fake_host`
- `all_commands_use_typed_placeholders`
- `data_pack_files_gated_on_deps_presence`
- `commands_report_real_ars_creo_values`
- `wheel_command_handles_missing_pos`
- `block_entity_initial_nbt_keys_match_schema`
- `foreign_command_returns_none`
- `block_entity_ticks_only_for_starbuncle_wheel`
- `wheel_status_format_includes_speed_and_boost`

## Known Horizon 0342a42 & Cross-Mod Gaps
1. Cross-mod recipe gated via `mod/src/optional_data.rs` until `ars_nouveau` + `create` load.
2. `data/create/tags/block/brittle.json` omitted due to Horizon namespace fence.
3. Live Create kinetic network attachment awaits `create` port capability.
4. Live Ars Nouveau contraption behaviors, display sources, and `PotionTank` capability await `ars_nouveau` + `create` ports exposing cross-mod APIs.
5. `SourceUtilMixin` and `GeoEntityRendererMixin` bytecode mixins have no Horizon 0342a42 mod-API hook equivalents.
6. GeckoLib skeletal animation (`starbuncle_wheel_animation.json`) replaced by a static 27-element converted block/item model using the extracted texture.
