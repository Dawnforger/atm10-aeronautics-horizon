# Testing: Expanded AE (`expandedae`)

## Summary
- **Port mode:** `native`
- **Asset policy:** `ARR_USE_JAR` (zero upstream textures/models/sounds/lang embedded in `.hmod`; client-only `[[jar]]` references `expandedae-2.1.1.jar` with `take = ["assets/expandedae"]`)
- **Horizon target:** `nightly-2026-12-25-0342a42` (MC 26.4.1, `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`)
- **Status:** `check_passed` (honest parity: **52%**)
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/expandedae.hmod` (46,890 bytes, SHA-256 `5a00751b8bfd941306e3fa6209d33b69fc8393bf7a1ace7f075969566508f517`, Nightly compatibility: `portable`)

## Verification Run (`bash ports/expandedae/check.sh`)
1. **Pure-Rust logic tests (`tests/logic`):** **13 passed, 0 failed** (0 warnings)
   - `mod_id_and_catalog_ids_valid` — validates all 24 block IDs & 7 item IDs
   - `all_21_tiers_match_exact_powers_of_two` — verifies `ExpTier::Unit` (0) and `Tier2`..`Tier1M` (`2^1`..`2^20` = `1,048,576` threads)
   - `cluster_threads_and_parallel_ops` — verifies CPU cluster thread aggregation and `1 + total_threads`
   - `io_port_transfer_rate_matches_bytecode_formula` — verifies `4_194_303 * 2^(2s-1) * 2^(3g-1)` clamped to 5 cards each
   - `io_port_power_draw_scales_steeply_with_greater_cards` — verifies AE/t power draw curve
   - `io_port_state_upgrades_transfer_and_roundtrip` — 5 shared upgrade slots, 6 input/output slots, fullness modes, NBT encode/decode round-trip
   - `blocking_mode_and_smart_blocking` — `Default` / `All` / `Smart` blocking predicates and cycling
   - `pattern_provider_round_robin_and_roundtrip` — 72-slot provider, `auto_complete_card` cap (1), round-robin target selection, NBT round-trip
   - `pattern_scaler_multiply_and_divide_exact_rules` — `ExpEncodingTerminalMenu.isValid` rules (overflow > `i32::MAX`, non-divisible rejection, zero/`i32::MIN` rejection, Shift 2x / Ctrl 8x / Shift+Ctrl 16x)
   - `pattern_refiller_caps_at_64` — blank pattern refill transfer math
   - `controller_validation_size_and_cross_rule` — `maxControllerSize` (default 7) and cross-rule toggle
   - `colorable_drive_recolor_and_roundtrip` — 16 dye colors + `Transparent`, NBT round-trip
   - `maths_number_format_and_upgrades` — `Maths` taxicab distance/clamp, `NumberUtil` compact formatting (`K`/`M`/`G`/.../`Q`), and `ExpUpgrades` table (9 rules)
2. **Horizon SDK / `FakeHost` tests (`mod`):** **3 passed, 0 failed** (0 warnings)
   - `registers_cleanly_on_fake_host` — verifies `with_mods` + `register_commands` registers all 9 `/expandedae` command usages
   - `command_handlers_produce_expected_outputs` — exercises `probe`, `status`, `tiers`, `ioport`, `scale` (valid & rejected), `format`, `blockmode`, `upgrades`, `controller`, and ignores foreign commands
   - `pattern_provider_and_io_port_state_isolated_in_mod_state` — verifies per-coordinate `State` isolation for providers, IO ports, and colorable drives
3. **Content generation (`tools/build_content.py`):**
   - Clean-room Horizon data generated: 24 blocks (`data/expandedae/horizon/block/*.json`), 7 items (`data/expandedae/horizon/item/*.json`), 1 creative tab (`data/expandedae/horizon/creative_tab/expandedae.json`), 24 clean-room 26.4.1 self-drop block loot tables (`data/expandedae/loot_table/blocks/*.json`)
   - `assets_copied=0` — verified 0 entries under `assets/` inside `dist/expandedae.hmod`
   - `use-jar` configured in `mod/horizon-mod.toml`: `[[jar]] id="expandedae" version="2.1.1" take=["assets/expandedae"]` (client-only; verified by `cargo-horizon-mod check`)
4. **Package & native build (`cargo-horizon-mod build` + `check`):**
   - Built `libexpandedae.so` and `expandedae.hmod` cleanly with `features = ["testing"]` strictly in `[dev-dependencies]`
   - `cargo-horizon-mod check` passed with `jar expandedae 2.1.1 (5d6b0c7430d6): verified`

## Headless Live Verification
- `tests/headless_spec.json` updated with 28 steps covering `/expandedae` commands (`probe`, `tiers`, `ioport`, `scale`, `format`, `blockmode`, `upgrades`, `controller`), `/give` (`exp_pattern_provider`, `greater_accel_card`), and `/setblock` (`exp_pattern_provider`, `exp_crafting_accelerator_1m`).
- **Status:** `pending_wave_native_build` (per instructions, `horizon-launcher native-build` is run at wave level by the orchestrator rather than inside individual workers).

## Known Gaps (Horizon 0342a42 & External Dependencies)
- External mod dependencies not yet ported: `ae2`, `extendedae`, `megacells`, `ae2wtlib_api`/`ae2wtlib`, `curios`, `appflux`, `advancedae`, `jei`, `emi`. All 41 jar recipes reference items from these mods and are omitted until they exist on Horizon.
- 25 Java Mixin classes cannot bytecode-inject into Horizon; their rules are cleanly re-implemented in Rust (`mod/src/rules.rs`).
- Live AE2 ME network/grid integration, cable-bus part attachment, Curios slots, AE2 custom GUI screens, formed connected-texture models, and highlight overlays are deferred.
