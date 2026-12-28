# Testing — Ars Creo

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS — 10/10 passed (0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS — 5/5 passed (0 warnings) |
| 3 | Content extraction & 26.4.1 normalization (`tools/build_content.py`) | Content | PASS — 4 data files + 9 extracted assets + Horizon block def + 27-element static block model + directional blockstate + 26.4.1 item def & recipe |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS — `ars_creo.hmod` (33,541 bytes, `portable`, SHA-256 `506e0d07a6f096da901184910442253ae9a8779c27006e181d05e47a14e3a152`) |
| 5 | Package audit (namespace fence, recipe format, model bounds/UVs, sounds block ID) | Static Audit | PASS — no `data/create/` leak, `sounds: "minecraft:stone"`, flat string shapeless ingredients, 27 elements all valid |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending wave-level `horizon-launcher native-build` (`tests/headless_spec.json` updated with real `ars_creo` commands, wheel placement + gold block boost check, and item give check) |

## Test Coverage Breakdown

### `tests/logic` (10 unit tests, pure Rust / zero Horizon types)
- `mod_and_block_ids_valid` — verifies `ars_creo` and `ars_creo:starbuncle_wheel` ID validation.
- `facing_geometry_and_roundtrip` — 6-way `Facing` parse/serialize round-trip, opposites, axes, clockwise Y.
- `facing_from_yaw_matches_minecraft` — Minecraft yaw-to-horizontal facing conversion including negative and wraparound angles.
- `starbuncle_wheel_placement_rules` — adjacent Starbuncle Wheel facing copy (even while sneaking), sneak-to-flip, normal horizontal facing.
- `starbuncle_wheel_kinetics_and_gold_boost` — exact `CreoConfig` constants (16 base RPM, 24 gold bonus RPM, 16.0 SU/RPM -> 256/384 SU), vertical wheels ignore gold bonus, clockwise offset, block constants (light 10, hardness 2.0, resistance 6.0, particle radii 1.0/1.125).
- `shaft_connection_matches_axis` — `hasShaftTowards` axis matching.
- `potion_tank_conversions_and_operations` — exact `PotionTank` 2.5 mB/unit & 0.4 ceil inverse, simulate vs execute, empty/matching/mismatching/overflow fill & drain.
- `source_jar_fill_states_match_java_formula` — `min(11, max(0, source / 1000 + 1))`.
- `contraption_source_pool_deduction_and_creative` — multi-jar all-or-nothing deduction, overflow clamp, transfer rate max, creative jar infinite short-circuit.
- `turret_behaviors_and_display_sources` — timer modulo firing, enhanced position change firing, turret source consumption, `SourceJarDisplaySource` & `TurretDisplaySource` formatting (including `max_rows < 2` and lectern mode).

### `mod/` (5 `FakeHost` SDK integration tests)
- `registers_wheel_parts_cleanly_on_fake_host` — installs `ArsCreo` via `testing::with_mods` on `FakeHost`.
- `commands_report_real_ars_creo_values` — tests `ars_creo info`, `ars_creo convert potion_to_mb 100`, `ars_creo convert mb_to_potion 251`.
- `foreign_command_returns_none` — confirms non-`ars_creo` commands pass through untouched.
- `block_entity_ticks_only_for_starbuncle_wheel` — verifies `BlockEntityPart::block_entity_ticks` enables ticking only for `ars_creo:starbuncle_wheel`.
- `wheel_status_format_includes_speed_and_boost` — verifies base (16 RPM / 256 SU) and gold-boosted (24 RPM / 384 SU) status readouts.

## Known Horizon 0342a42 & Cross-Mod Gaps
1. `data/create/tags/block/brittle.json` (`ars_nouveau:portal`) omitted — Horizon forbids adding tags to foreign `create:` namespace without owning `create`, which collides with the `create` mod itself.
2. Live Create kinetic network attachment awaits `create` mod port capability.
3. Live Ars Nouveau contraption behaviors, display sources, and `PotionTank` capability await `ars_nouveau` + `create` ports exposing cross-mod APIs.
4. `SourceUtilMixin` and `GeoEntityRendererMixin` bytecode mixins have no Horizon 0342a42 mod-API hook equivalents.
5. GeckoLib skeletal animation (`starbuncle_wheel_animation.json`) replaced by a static 27-element converted block/item model using the extracted texture.
