# Testing — Allthemodium

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **9/9 passed** (0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **3/3 passed** (0 warnings) |
| 3 | Content generator (`tools/build_content.py`) | Data / ARR | **OK** — 99 blocks, 4 fluids, 94 items, 195 creative tab entries, 0 bundled assets |
| 4 | `cargo-horizon-mod build` + `check` | Package | **OK** — `dist/allthemodium.hmod` (152,542 B, SHA-256 `74e4b33b...`, portable native, `jar allthemodium 3.2.1 (836967c2e535): verified`) |
| 5 | Headless `horizon-client --headless --control` | Live | **pending** — `tests/headless_spec.json` updated; deferred to orchestrator wave-level `native-build` |

## Test Coverage Highlights
- `tests/logic`:
  - `mod_id_and_identifier_validation`
  - `tier_stats_match_upstream_atm_tier` (speed, 9001 uses, attack bonus, enchantability, blast resistance)
  - `armor_stats_match_upstream_armor_registries` (ATM 4/9/7/4 t=5 kb=0.5, VIB 6/11/9/6 t=9 kb=0.8, UNOB 8/13/11/8 t=15 kb=1.0)
  - `damage_immunities_and_magic_scaling` (fall, fire/lava/hot_floor, fly_into_wall, drown, void[unob], magic 0.5x/0.25x/0.1x)
  - `armor_inventory_tick_perks` (air refill, darkness/wither removal, clear fire, dolphin's grace, lava lift +0.2 Y, slot guard)
  - `food_specs_match_mod_foods_and_item_classes` (apple, carrot, ancient soulberries)
  - `ore_mining_and_teleport_pad_rules` (destroy progress formula, fake player/empty hand, spawned pad, dimension pairs)
  - `log_stripping_and_item_classification` (ancient/demonic/soul logs, 12 armor, 30 tools, 5 ores)
  - `piglich_stats_and_commands` (9999 HP, 12 dmg, 24 armor/toughness, `/allthemodium` subcommands)
- `mod/` (`FakeHost` + `testing::with_mods`):
  - `registers_cleanly_and_exposes_commands_on_fake_host`
  - `armor_cache_drives_damage_and_fall_hooks`
  - `command_formatter_covers_all_subcommands`

## ARR Compliance Audit
- `mod/assets/`: **0 files**
- `assets/` inside `dist/allthemodium.hmod`: **0 files**
- `data/` namespaces inside `dist/allthemodium.hmod`: `allthemodium`, `minecraft` only (no shared compat or foreign mod namespaces)
- External `[[jar]]` layer: `allthemodium 3.2.1` SHA-512 `836967c2e535...`, `url = https://mediafilez.forgecdn.net/files/9143/638/allthemodium-3.2.1_mc_1.21.1.jar`, `take = ["assets/allthemodium"]` (client-only; verified by `cargo-horizon-mod check`)
