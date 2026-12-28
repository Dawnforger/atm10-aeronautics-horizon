# Testing — SolarGeneration (`solargeneration`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **10/10 passed** (0 warnings, 0.00s) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **7/7 passed** (0 warnings, 0.00s) |
| 3 | `cargo-horizon-mod build` + `check` | Package | **OK** (`solargeneration.hmod`, 128,460 B, SHA-256 `47127c38bf190b0ff314b3745c828ee98a5f42d3d3b1aea111375ccdd84094c1`, portable native `.so`) |
| 4 | Headless `horizon-client --headless --control` smoke | Live | pending wave-level `horizon-launcher native-build` |

## What Was Tested
- **Pure-Rust logic (`tests/logic`):**
  - `mod_id_and_all_identifiers_valid`: all 7 panel, helmet, core, and component IDs & reverse lookups.
  - `tier_progression_matches_java_exact`: `8^ordinal` generation, `2x` transfer, `1000x` capacity, armor tiers (`Iron`/`Diamond`/`Netherite`), `i32` NBT fit.
  - `sun_angle_noon_and_midnight`: exact MC `DimensionType.timeOfDay` + `getSunAngle(1.0)` at noon, midnight, and multi-day wrap.
  - `sun_intensity_rules_and_leadstone_quirk`: sky occlusion, Leadstone daytime `1.0` clamp, rain (`* 0.4`), thunder (`* 0.2`), combined storm (`* 0.08`).
  - `battery_state_machine`: extract-only semantics, rate clamping, capacity clamping, `displayed_production` returning `0` when full.
  - `item_bar_width_and_color_bounds`: exact `SolarHelmet.getBarWidth` (`0..=13`) and HSV red-yellow-green gradient.
  - `tooltip_and_status_formatting`: Shift/Ctrl collapsed & expanded lines, live panel status formatter.
  - `helmet_slot_order_and_transfer`: armor slots `[100, 101, 102]` before main inventory `0..36`, excluding head slot `103`.
  - `solar_panel_shapes_normalized`: exact 7-box `VoxelShape` normalized to `0.0..=1.0`.
  - `command_parser`: `/solargen` (`info`, `stats`, `sun`, `panel <x> <y> <z>`).
- **Horizon `FakeHost` integration (`mod/`):**
  - `registers_all_blocks_items_and_commands_cleanly`: verifies 7 blocks (hardness `1.5`, resistance `6.0`, `requires_tool`, `occludes: false`, `waterlogged`, 7-box shape), 16 standalone items (+7 block items = 23 total), armor templates, and 5 commands.
  - `battery_and_components_helpers_round_trip`: `minecraft:custom_data` energy round-trip & battery extraction.
  - `block_entity_collect_components_returns_energy_only_when_nonzero`: verifies `copy_components` source output.
  - `block_entity_ticks_enabled`: verifies `block_entity_ticks` sets `event.ticks = true`.
  - `panel_energy_handler_is_extract_only_and_rate_limited`: verifies `ENERGY` refuses insert and caps extract at `max_transfer`.
  - `push_panel_energy_transfers_to_adjacent_battery_and_skips_up`: verifies `UP` is skipped and `EAST` receives `128 FE/t` for Redstone tier.
  - `solargen_command_info_and_stats_return_expected_text`: verifies command dispatch and pass-through for unrelated commands.
- **Content conversion (`tools/build_content.py`):**
  - Extracted 82 assets, generated 23 MC 26.4.1 `items/*.json` defs and 7 `equipment/*.json` defs (+ mirrored humanoid armor textures), converted 31 recipes to 26.4.1 string ingredients, converted 7 loot tables via `loot_26` (rewriting `solargeneration:energy` -> `minecraft:custom_data`), extracted 6 tags and 15 advancements.
- **Headless spec (`tests/headless_spec.json`):**
  - Live checks prepared for `/solargen info`, `/solargen stats`, `/give` panel & ultimate helmet, `/setblock` hardened panel, `/solargen panel 0 100 0`, and `/solargen sun`.

## Known Gaps
- Slotless `SolarPanelScreen` visual GUI and `UpdateSolarPanel` S2C sync packet omitted (live chat status on right-click instead).
- Custom `DataComponentType` registration not exposed in Horizon 0342a42 `Hooks`; item energy stored in `minecraft:custom_data["solargeneration:energy"]`.
- Metal nugget tags (`#c:nuggets/lead`, `steel`, `invar`, `electrum`, `signalum`, `enderium`, `lumium`, `platinum`) require companion mods for survival crafting.
- Upstream `edivadlib` `UpdateChecker` omitted.
