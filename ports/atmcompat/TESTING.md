# Testing — ATM: Compat (`atmcompat`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (11 passed, 0 failed, 0 warnings) |
| 2 | Horizon SDK `FakeHost` / unit tests (`mod/`) | Integration | PASS (9 passed, 0 failed, 0 warnings) |
| 3 | Clean-room content build (`tools/build_content.py`) | Content | PASS (`blocks=1 items=6 creative_tabs=1 loot_tables=1 tags=1 textures=8 models=18 blockstates=1 items_defs=7 lang=1`) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`atmcompat.hmod`, 38,392 bytes, SHA-256 `7ab1d0b8e73153d7990e0f1ba56daacf66e25f4898854e44523abaf4484d4dc4`, portable native-1/0342a42) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | Pending wave-level `horizon-launcher native-build` (`tests/headless_spec.json` ready) |

## Verification Command

```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/atmcompat/check.sh
```

## Notes

- **Asset policy (`ARR_USE_JAR`)**: Verified packaged `.hmod` contains zero upstream jar assets, zero foreign namespaces (`allthemodium`, `enderio`, `ars_nouveau`), and only `atmcompat:*` resources plus the optional vanilla `minecraft:mineable/pickaxe` tag append.
- **SDK fixes applied against Horizon 0342a42**:
  - Updated command argument syntax from `<amount:int>` to `<amount:integer>` and matched `CommandArgumentValue::Integer`.
  - Updated `ItemKey::id(host)` / `BlockKey::id(host)` / `BlockState::with(&host.block_states(), ...)` / `host.level(dim_id)` / `&event.entity.nbt` / `Event.pos` (`BlockPos`) / 1-arg `host.commands().feedback(...)`.
  - Wired `BlockPart::has_analog_output` and `BlockPart::analog_output` (0..=15 comparator signal), `ItemPart::on_block_placed_by` (restores `atmcompat:source_contents` on placement and syncs `fill`), and `minecraft:copy_name` + `minecraft:copy_components` in `data/atmcompat/loot_table/blocks/allthemodium_source_jar.json`.
  - Fixed Horizon content JSON schema: item rarity uses top-level `"rarity"` instead of `"components": {"minecraft:rarity": ...}`; block `"sounds"` uses real block ID `"minecraft:glass"`.
- **FakeHost note**: Horizon 0342a42's `FakeHost` leaves `Backend::dimension_key_id` unimplemented and starts external test crates in `ModPhase::Packages`, so unit tests cover `read_pos_arg`/`read_int_arg`, `command_status_and_specs_output_expected_values`, `unrelated_command_is_ignored`, `commands_use_valid_horizon_argument_types`, `source_be_compound_round_trips_and_clamps`, `stack_source_component_round_trips`, and comparator/NBT logic via `MockLevel`. Full in-world `source`/`setsource`/`addsource` execution is covered in `tests/headless_spec.json` once the wave-level native build runs.
