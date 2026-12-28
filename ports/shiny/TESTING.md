# Testing — Shiny!

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (12/12) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (9/9) |
| 3 | Clean-room content build (`tools/build_content.py`) | Content | PASS (1 data map, 5 item declarations, 5 procedural PNGs, 5 item defs/models, 6 en_us keys; 0 upstream ARR files copied) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/shiny.hmod`, 31,969 bytes, SHA-256 `3c8a89189cb7d1ff4a4e8ca157b8313a6520d2c2cbb5c73acb6418d8964d6d26`, `libshiny.so` compiled cleanly, portable) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending wave-level `native-build` (`tests/headless_spec.json` ready) |

## What Is Tested

- **Logic (`tests/logic/src/lib.rs`, 12 tests):**
  - Constants matching `shiny-1.21.1-1.3.0.jar` (`0.002` global chance, `0.05` Ender Dragon data-map default, `0.5`/`1.0` breeding inheritance, `shiny:shiny` tag, `shiny:spawn_chance_map` id).
  - Exact sorted, unique 82-entity roster (81 `ModEntities` entries + `minecraft:ender_dragon`) and `shiny:shiny_<mob>` round-trips.
  - All 5 shiny mob buckets (`pufferfish`, `salmon`, `cod`, `tropical_fish`, `axolotl`).
  - All 5 canonical conversions (`zombie->drowned`, `husk->zombie`, `skeleton->stray`, `villager->zombie_villager`, `zombie_villager->villager`).
  - Spawn reason gating matching `EventHandler.isValidSpawnType`.
  - Data-map override precedence, NaN/Inf/range clamping, and basis-points conversion (`0..=10000`).
  - Deterministic `ShinyRng`, coordinate-based `deterministic_spawn_roll`, and animated ARGB shimmer tint.
- **SDK / `FakeHost` (`mod/src/lib.rs`, 9 tests):**
  - Clean registration with `testing::with_mods`.
  - `SpawnChanceMap` NBT decoder (compound `{spawnChance: ...}`, float/double/int scalars, clamping, rejecting invalid tags).
  - `register_commands` exact usages (using `<basis_points:integer>`, `<kind:id>`, `<target:entity>`).
  - `data_map_types` registers `shiny:spawn_chance_map`.
  - `run_mod_command` for `shiny status`, `shiny list`, `shiny chance <basis_points>`, out-of-range refusal, and `shiny spawn` ineligible rejection.
  - `entity_join_level` skips `loaded_from_disk = true`.
  - `map_spawn_reason` and `adjacent_spawn_pos` helpers.
- **Headless spec (`tests/headless_spec.json`):**
  - Runs `shiny status` (expects `eligible_mobs=82`), `shiny list` (expects `shiny_axolotl_bucket`), `shiny chance 10000` (expects `100.00%`), `give @p shiny:shiny_axolotl_bucket 1`, and `shiny spawn minecraft:pig` (expects `Shiny Pig`).
  - Note: run after orchestrator's wave-level `horizon-launcher native-build`.

## Known Gaps / Horizon 0342a42 Notes

- See `STATUS.json["gaps"]` for the full list. Key notes:
  - Horizon 26.4.1 `horizon/entity_type` does not yet provide passive/fish/horse/armor_stand templates, so Shiny! uses the `shiny:shiny` tag + custom name + glowing + `render_living_tint` across all 82 mobs (matching upstream's Ender Dragon approach).
  - `ARR_USE_JAR` strictly observed: zero upstream textures/models/sounds/lang files were copied into `mod/` or `.hmod`.
  - `FakeHost` does not implement entity tag/custom-name mutation or `Backend::data_map_value`, so those paths are verified at compile time and await live headless testing after `native-build`.
