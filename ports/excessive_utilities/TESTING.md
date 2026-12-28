# Testing: `excessive_utilities` (Excessive Utilities)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR` (upstream `neoforge.mods.toml` lists `LGPL-3.0-only`; policy strictly enforced — **0** upstream `assets/` files inside `.hmod`)
- **Upstream jar:** `excessive-utilities-1.21.1-1.11.0-build.69.jar` (SHA-512 `4f3811588428...`)
- **Pinned Horizon:** `nightly-2026-12-25-0342a42` (`0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)

## Verification Run (`bash ports/excessive_utilities/check.sh`)

- **Logic unit tests (`tests/logic`):** **13 passed, 0 failed** (0.00s)
  - `mod_id_validation`
  - `speed_upgrade_gp_cost_matches_bytecode_formula` (`count * (122 + 4 * count) / 126.0`)
  - `wind_mill_gp_requires_open_north_and_south` (`0.5 + sin(t * TAU / 6000) + weather`)
  - `all_mills_compute_exact_gp_defaults` (all 9 mills day/night/env)
  - `grid_network_groups_and_overload` (invite/accept/leave/overload/efficiency)
  - `rainbow_generator_requires_all_16_types` (`25_000_000 FE/t`)
  - `spike_tiers_match_bytecode_rules` (wooden non-lethal, stone..creative exact dmg/xp/player-kill flags)
  - `unstable_ingot_countdown_expires_at_200_ticks`
  - `redstone_clock_pulses_every_20_ticks_and_toggles`
  - `suppressor_radii_and_hostile_check` (Chandelier 16m, Magnum Torch 64m, Sound Muffler 8m)
  - `drum_capacities_and_quarry_upgrades` (16k .. 1,048,576k mB, Speed/Fortune/Silk multipliers)
  - `rings_soul_registry_machine_job_and_red_coal`
  - `command_parser`
- **FakeHost SDK tests (`mod`):** **4 passed, 0 failed** (0.00s)
  - `registers_cleanly_on_fake_host`
  - `state_grid_rainbow_and_suppressor_integration`
  - `redstone_clock_state_toggles_cleanly`
  - `commands_registered_are_valid_syntax`
- **Content build (`tools/build_content.py`):**
  - Clean-room Horizon 26.4.1 descriptors generated: **125 blocks**, **81 items**
  - Client-only `[[jar]]` asset layer wired via `cargo-horizon-mod horizon-mod use-jar --take assets/excessive_utilities`
  - All block `"sounds"` verified as real Minecraft block IDs (never sound-group names)
- **Pack & check (`cargo-horizon-mod build` + `check`):**
  - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/excessive_utilities.hmod`
  - Size: `94369` bytes, SHA-256 `5dc8c135d2ed7deb866af0a058014e0daa09700aa1c2d6b9e59840f792042af6`
  - `assets/` files inside `.hmod`: **0**
  - Foreign `data/` namespace files inside `.hmod`: **0**
  - `[[jar]] excessive_utilities 1.11.0 (4f3811588428): verified`
  - Native library built: `libexcessive_utilities.so`
  - Compatibility: `portable`

## Headless Live Verification

- Spec prepared at `tests/headless_spec.json` (commands `/excessive-utilities info`, `/excessive-utilities grid`, `/excessive-utilities set-cursed true`, `give` `power_manager`/`unstable_ingot`, `setblock` `redstone_clock`/`solar_panel`/`diamond_spike`/`magnum_torch`).
- Pending orchestrator wave-level `horizon-launcher native-build`.

## Known Gaps (Honest Inventory)

1. Horizon 0342a42 lacks a `PlayerAbilities.mayfly` setter — Angel Ring tracks 64.0 GP draw, while Chicken Wing Ring (1.0 GP) and Ring of the Flying Squid (16.0 GP) clamp/apply velocity via `EntityRef::set_velocity`.
2. No Curios/Trinkets slot API — rings tick from player inventory/hotbar.
3. Container GUIs, FE/fluid capability networks, Transfer Node routing, Quarry block mining, and Filing Cabinets / Bag of Holding are not yet wired.
4. Custom entities (`MagicalBoomerangEntity`, `FlatTransferNodeEntity`) and dimensions (`depths`, `last_millennium`) are not yet ported.
5. ~340 colored/decorative block variants and upstream data packs (719 recipes, 475 loot tables, 738 advancements) are not yet emitted.
6. Client item rendering in MC 26.4.1 may need clean-room `assets/excessive_utilities/items/*.json` pointer files because the 1.21.1 jar predates MC 1.21.4 item model definitions.
