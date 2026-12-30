# Testing — SolarGeneration (`solargeneration`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **15/15 passed** (0 warnings, 0.00s) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **11/11 passed** (0 warnings, 0.00s) |
| 3 | `cargo-horizon-mod build` + `check` | Package | **OK** (`solargeneration.hmod`, 144,299 B, 217 entries, SHA-256 `6c32e7ac0ed4ed9cf876bac312782ffecf32f70cca169a7237aeb9d1870a2f17`, portable native `.so`, `NOTICE` bundled) |
| 4 | `scaffold/texture_audit.py solargeneration` | Asset audit | `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` (dynamic Rust declarations manually audited: 7/7 blockstates, 7/7 block models, 23/23 `items/*.json`, 23/23 item models, 7/7 equipment defs + humanoid PNGs, 61/61 lang keys, 0 `ct=3` PNGs, 0 missing refs) |
| 5 | Headless `horizon-client --headless --control` + visual check | Live | pending `@verifier` (`wave_verify.py` + `visual_block_check.py`, 7 declared blocks) |

## Audit Fixes Applied (Wave 3 Deep Audit)
- **Bytecode audit across all 38 classes** (including `javap -c -p` review of all 15 gameplay/datagen/network/GUI classes): confirmed exact match for tier ordinals (`8^ordinal`, `2x` transfer, `1000x` capacity, `Iron`/`Diamond`/`Netherite` armor tiers), 7-box `VoxelShape`, `SoundType.METAL` / `requiresCorrectToolForDrops` / `strength(1.5, 6.0)`, `computeSunIntensity` (incl. Leadstone daytime clamp, `0.4` rain, `0.2` thunder, `6.283184f` mirror), `SolarHelmet.getBarWidth`, and helmet charge slot order (`[100, 101, 102]` skipping same helmet, then `0..36`).
- **MC 1.21.1 -> 26.4.1 loot table schema fixes (`tools/build_content.py`):**
  - Converted float `rolls: 1.0` -> integer `rolls: 1` (0 float rolls in vanilla 26.4.1).
  - Replaced removed `minecraft:copy_name` modifier (0 hits in vanilla 26.4.1) by including `minecraft:custom_name` alongside `minecraft:custom_data` in `minecraft:copy_components`.
  - Emitted single-element `modifier` lists as a single JSON object matching vanilla 26.4.1 `furnace.json` / `shulker_box.json`.
- **MC 1.21.1 -> 26.4.1 advancement schema fixes (`tools/build_content.py`):**
  - Re-enabled and converted all 31 recipe unlock advancements (`15/46` -> **`46/46`**), rewriting `minecraft:recipe_unlocked` `"recipe"` -> `"recipes"`.
  - Rewrote `root.json` `display.background` from `"solargeneration:textures/gui/advancements.png"` -> `"solargeneration:gui/advancements"`.
- **Helmet charging loop & atomicity fix (`mod/src/lib.rs`):**
  - Matched Java `SolarHelmet.chargeItem` multi-step `while` loop (capped at 1024 iterations per slot per tick, each step up to `max_transfer`).
  - Returned `Err(())` in `host.transaction` when `helmet_place.exchange(...) != 1` to roll back atomically and prevent energy duplication.
- **Command dimension handling (`mod/src/lib.rs`):**
  - Resolved `command.dimension` explicitly via `dimension_name_for_command` for `/solargen sun` and `/solargen panel`.
  - Extracted `tick_panel_with_generation` helper for headless `FakeHost` testing of panel generation, neighbor push, NBT updates, and `Changed`/`Unchanged` dirty tracking.
- **License packaging (`tools/build_content.py`):**
  - Bundled `NOTICE` inside `mod/NOTICE` so `dist/solargeneration.hmod` includes `PERMISSIVE_EXTRACT` (GNU AGPLv3) attribution directly.

## What Was Tested
- **Pure-Rust logic (`tests/logic`, 15/15):**
  - Original 10 tests plus: `sun_angle_symmetry_and_dawn_dusk`, `item_bar_color_gradient_and_clamping`, `format_panel_status_full_shows_zero_generation`, `all_display_names_and_armor_templates_match_tiers`, `helmet_transfer_step_edge_cases`, and extended negative/short `command_parser` cases.
- **Horizon `FakeHost` integration (`mod/`, 11/11):**
  - Original 7 tests plus: `helmet_energy_handler_round_trip_and_rate_limit`, `solargen_panel_command_usage_and_unloaded_handling` (incl. `Flow::Cancel`), `block_entity_tick_pushes_to_adjacent_and_updates_nbt` (generate, push `DOWN`, drain, `Unchanged`), and `item_bar_and_write_item_energy_preserve_other_custom_data`.
- **Headless spec (`tests/headless_spec.json`):**
  - Tests `/solargen info`, `/solargen stats`, `/solargen sun` at noon (`time set 6000`, `weather clear` -> `ultimate=262144 FE/t`) and midnight (`time set 18000` -> `ultimate=0 FE/t`), `/give` for components/core/panel/helmet, `/setblock` for all 7 solar panels in open air at `y=100`, `assert_block`, `/solargen panel` for Leadstone/Hardened/Ultimate/non-panel, and `loot give @s mine <x> 100 0 minecraft:iron_pickaxe` asserting distinct `"Dropped 1 [Leadstone/Hardened/Ultimate Solar Panel]"` messages.
  - Forbidden log patterns include `failed to load mod`, `panicked at`, `refused`, `invalid data file`, and `using the missing texture` for `solargeneration`.

## Known Gaps
- Slotless `SolarPanelScreen` visual GUI and `UpdateSolarPanel` S2C sync packet omitted (live chat status on right-click instead).
- Custom `DataComponentType` registration not exposed in Horizon 0342a42 `Hooks`; item energy stored in `minecraft:custom_data["solargeneration:energy"]`.
- Metal nugget/ingot tags (`#c:nuggets/{iron,lead,steel,invar,electrum,signalum,enderium,lumium,platinum}`, `#c:ingots/iron`) require companion mods for survival crafting.
- Upstream `edivadlib` `UpdateChecker` omitted.
- Note: 7 block textures are `128x128 ct=6` RGBA (0 `ct=3` indexed PNGs); visual check by `@verifier` will confirm live rendering.
