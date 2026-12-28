# Testing: PotionsMaster (`potionsmaster`)

- **Mode:** `native` | **Asset policy:** `ARR_USE_JAR` (100% clean-room Rust + procedural assets; zero files copied from upstream jar)
- **Status:** `check_passed` | **Parity:** ~92%
- **Pinned Horizon:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC 26.4.1)
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/potionsmaster.hmod` (129,732 bytes, SHA-256 `4001420a859e23854f5c808bb0e186a9310811789e63f3f7a15af477de9f6f72`, `portable`)

## What Was Ported
- **Block:** `potionsmaster:tile_mortar` (hardness 2.0, resistance 2.0, `minecraft:stone` sounds, shape `[3,0,3] -> [13,5,13]`, max stack 1, loot table, pickaxe tag).
- **Core items:** `pestle` (stacks to 1, reusable crafting remainder), `ender_powder` (stacks to 16), and cure foods (`bezoar` -> Poison, `gallbladder` -> Mining Fatigue, `activated_charcoal` -> Wither; nutrition 1, saturation 1.0, always edible, 0.8s fast consume, native `minecraft:remove_effects` + belt-and-suspenders `living_entity_use_item_finish` hook).
- **22 ATM10 Aeronautics OreSight entries:** `coal`, `copper`, `iron`, `gold`, `redstone`, `lapis`, `emerald`, `diamond`, `quartz`, `netherite_scrap`, `allthemodium`, `aluminum`, `lead`, `nickel`, `osmium`, `platinum`, `silver`, `tin`, `unobtainium`, `uranium`, `vibranium`, `zinc` — each with:
  - exact ATM10A RGB color (`config/potionsmaster/*.json`),
  - base powder (`<ore>_oresight_powder`) and calcinated powder (`calcinated_<ore>_oresight_powder`),
  - beneficial mob effect (`<ore>_sight`) with clean-room 18x18 eye icon,
  - potion (`<ore>_sight_potion`, 2500 ticks / 125s, amp 0),
  - shapeless crafting recipe, blasting recipe (xp=0.1, 100 ticks), and `minecraft:brewing` recipe (from `minecraft:mundane`).
- **OreSight through-walls X-ray rendering:** `client_tick_post` scans loaded chunks within radius 24 with `BlockKey` tag caching + vanilla ore fallback, throttled by movement (`>= 2m`) or interval (`20 ticks`); `render_level_stage(AfterLevel)` draws `WorldDepth::ThroughWalls` wireframe cubes honoring `WorldDrawContext::usage()` line limits. Clears cache on effect expiry/removal/disconnect.
- **Reusable crafting tools:** `CraftingToolPart` (`ItemPart::crafting_remainder`) attached to `potionsmaster:pestle` and `potionsmaster:tile_mortar` (plus `crafting_remainder` field on `pestle.json`).
- **Commands:** `/potionsmaster list`, `/potionsmaster info <ore:id>`, `/potionsmaster scan <ore:id>`.
- **Procedural clean-room assets:** 74 PNG textures (3 mortar block textures, 5 core items, 44 ore powders, 22 18x18 mob effect icons), blockstate, stepped mortar block model, MC 26.4.1 item definitions, creative tab, and `en_us.json` (zero upstream ARR bytes).

## Verification Results (`check.sh`)
- `tests/logic`: **7/7 passed** (0 warnings)
  - `mod_id_and_all_ore_ids_are_valid_and_unique`
  - `lookup_helpers_match_aliases_and_effect_ids`
  - `brewing_and_curing_rules_match_upstream`
  - `scan_bounds_clamp_to_world_height`
  - `rescan_hysteresis_and_effect_changes`
  - `sort_cap_and_line_budget`
  - `vanilla_ore_fallback_and_info_formatting`
- `mod` (`FakeHost` + `testing::with_mods`): **6/6 passed** (0 warnings)
  - `registers_cleanly_on_fake_host`
  - `registers_expected_commands_and_parts`
  - `client_disconnect_clears_ore_sight_cache`
  - `handle_command_list_and_info`
  - `wireframe_lines_are_through_walls_and_exact_count`
  - `client_scan_state_marks_dirty_and_clears`
- Content build: `{'blocks': 1, 'items': 49, 'mob_effects': 22, 'potions': 22, 'recipes': 69, 'textures': 74, 'loot_tables': 1}`
- `cargo-horizon-mod build` + `check`: **PASS** (`Nightly compatibility: portable`, native `.so` compiled cleanly)
- Headless spec written at `tests/headless_spec.json` (awaits orchestrator wave-level `horizon-launcher native-build`).

## Known Gaps
- Arbitrary user-added `config/potionsmaster/*.json` files are not dynamically loaded at runtime; all 22 ATM10A ores are compiled in.
- Through-walls OreSight outlines respect Horizon's per-view `WorldDrawContext` line capacity (nearest-first prioritization).
- Splash/lingering brewing follow-up recipes (gunpowder / dragon's breath) are not yet emitted.
- Live headless run pending wave-level native build.
