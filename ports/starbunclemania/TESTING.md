# Testing: Starbunclemania (`starbunclemania`)

- **Mode:** `native` | **Asset policy:** `ARR_USE_JAR`
- **Horizon:** `nightly-2026-12-25-0342a42` (MC 26.4.1)
- **Source jar:** `starbunclemania-1.21.1-1.5.9.jar` (SHA-512 `271648189405...`, staged locally in `~/.local/share/horizon/jars/`)

## Verification Results

| Stage | Command | Result |
|---|---|---|
| 1/4 Pure logic tests | `tests/logic` `cargo test --offline` | **10/10 passed** (0 warnings, 0.00s) |
| 2/4 `FakeHost` SDK tests | `mod` `cargo test --offline` | **4/4 passed** (0 warnings, 0.00s) |
| 3/4 Clean-room content build | `python3 tools/build_content.py` | **OK** (`[[jar]]` wired via `use-jar --take assets/starbunclemania`; 9 blocks, 23 items, 16 crafting + 3 `fluid_sourcelink` recipes, 9 loot tables, pickaxe tag) |
| 4a Pack `.hmod` & native `.so` | `cargo-horizon-mod horizon-mod build` | **OK** (portable Nightly compatibility; `dist/starbunclemania.hmod` 44 KB, 68 entries, **0** `assets/` entries, **0** foreign `data/` namespaces) |
| 4b Project API check | `cargo-horizon-mod horizon-mod check --uses` | **OK** (exit 0; 284 items used, portable) |
| 4c Archive check | `cargo-horizon-mod horizon-mod check dist/starbunclemania.hmod` | **FAIL (remote lookup only):** `jar starbunclemania 1.5.9 (271648189405): not found by SHA-512` (CurseForge-only jar has no pinned `url` and is not on Modrinth) |
| Headless live run | orchestrator wave-level `native-build` | **pending** (`tests/headless_spec.json` updated with mod-specific commands/item/block checks) |

## What Was Unit-Tested

- `tests/logic/src/lib.rs`:
  - `ids_and_normalization`
  - `direction_scroll_look_angles_and_roundtrip` (`pitch > 60` => DOWN, `pitch < -60` => UP, yaw cardinals, opposite/next/step)
  - `fluid_scroll_allow_and_deny_filters` (allow/deny modes, dedupe, clear, max 32 cap)
  - `fluid_tank_fill_drain_transfer_and_potion_threshold` (16,000 mB, simulate vs execute, mismatch reject, 250 mB potion threshold)
  - `mixer_dual_fluid_tank_consumes_water_and_milk` (10,000 mB each, 1,000 mB per craft, atomic failure)
  - `fluid_source_rates_and_overrides` (exact defaults: lava 1.6, milk 0.05, source_fluid 0.9, create chocolate/honey, pnc ethanol, `ns:fluid=val` parsing)
  - `sourcelink_pulls_below_and_converts_exact_ratios` (2,000 mB transfer, 5,000 max source, 500×ratio headroom)
  - `source_condenser_cycle_and_disabled_flag` (1,000 source → 1,000 mB, disabled toggle, push below)
  - `machine_world_end_to_end_lava_to_source_fluid_chain` (tick intervals 20/40, jar → sourcelink → condenser → output jar)
  - `jobs_wixie_stations_and_round_robin_math` (11 job items, 7 cosmetic items, 9 blocks, round-robin quotas, exact config ratios/thresholds)
- `mod/src/lib.rs`:
  - `registers_cleanly_on_fake_host`
  - `commands_status_rate_direction_and_scroll_work`
  - `machine_commands_drive_lava_to_source_pipeline`
  - `non_matching_command_returns_continue`

## Known Gaps (Honest Inventory)

1. `horizon-mod check <hmod>` cannot verify the unpinned `[[jar]]` remotely (not on Modrinth by SHA-512).
2. `ars_nouveau` / `sauce` parent runtime is not yet ported (Dominion Wand links, Starbuncle/Wixie entity AI, spellbook glyph casting, enchanting apparatus/dye recipes).
3. `curios` head cosmetic slots are unavailable in Horizon 0342a42.
4. Optional compat mods (`mekanism`, `farmersdelight`, `eidolon_repraised`, `create`, `pneumaticcraft`) are absent in standalone Horizon.
5. GeckoLib renderers and NeoForge Mixins cannot run directly in Horizon 0342a42.
