# Testing — Immersive Engineering (`immersiveengineering`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS** — 10 passed, 0 failed (`smoke_ids_and_helpers`, `wire_types_match_ie_server_config_defaults`, `wire_loss_and_shock_and_sag`, `wire_network_validation_and_relay_distribution`, `capacitor_tiers_and_side_modes`, `coke_oven_and_blast_furnace_and_alloy_kiln_cycles`, `thermoelectric_diesel_cloche_and_core_drill_formulas`, `multiblock_validation_forms_coke_oven_blast_furnace_and_alloy_kiln`, `minerals_deterministic_override_and_depletion`, `tools_damage_types_and_faraday_count`) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **PASS** — 7 passed, 0 failed, 0 compiler warnings (`registers_cleanly_on_fake_host`, `capacitor_energy_state_and_network_pump_work`, `ie_energy_handler_enforces_capacitor_tier_limits`, `ie_commands_return_honest_diagnostics`, `ie_mineral_command_handles_minecraft_prefix`, `ie_tab_complete_suggests_minerals`, `faraday_damage_attenuation_scales_with_pieces`) |
| 3 | Clean-room content build (`tools/build_content.py`) | Content | **PASS** — 118 blocks, 166 items, 28 damage types, 1 creative tab; 118/118 blocks and 166/166 items verified present in `ImmersiveEngineering-1.21.1-12.4.2-194.jar`; `mod/assets/` strictly empty (`ARR_USE_JAR`) |
| 4 | `cargo-horizon-mod build` + `check` | Package | **PASS** — `immersiveengineering.hmod` (134,880 bytes, SHA-256 `e7a4e88307de15482145a5f46908c77664f89aa19deae6f79a4eba0a2ec85e9a`), `jar immersiveengineering 12.4.2-194 (862523e84747): verified`, `Nightly compatibility: portable`, native library built cleanly |
| 5 | Headless `horizon-client --headless --control` smoke | Live | **pending_native_build** — `tests/headless_spec.json` updated (uses real `immersiveengineering:laterite` vein + `hammer` + `capacitor_lv` + `razor_wire`); awaiting orchestrator wave-level `native-build` |

## Notable Bugs Caught & Fixed During Porting
- Fixed 14 compile errors in `mod/src/game.rs` and `mod/src/lib.rs` (Rust 2024 reserved `gen` keyword, `BlockKey::id`/`ItemKey::id`, `host.dimension()`, `JavaString` NBT keys, `Registrar` double-borrow, `WireCoilPart` borrow scope, `CommandInvocation::new`, `PermissionLevel::Owners`, `host.transaction`).
- Fixed real `WireNetwork::distribute` bug where a partially filled source capacitor also acted as a sink and bounced half its output back through wire loss into itself (`115` remaining instead of `0`).
- Synced `minerals.rs` to **all 23 exact mineral veins** from `ImmersiveEngineering-1.21.1-12.4.2-194.jar` (replaced stale 16-entry list missing `laterite`, `lazulitic_intrusion`, `wolframite`, `chalcopyrite`, `igneous_rock`, etc.) and handled Horizon's `minecraft:` prefix canonicalization on `<mineral:id>`.
- Fixed 4 steel armor item IDs in `tools/build_content.py` (`armor_steel_head/chest/legs/feet` → `armor_steel_helmet/chestplate/leggings/boots`) and added `armor_faraday_*` + 5 remaining multiblock controller blocks (`excavator`, `bottling_machine`, `sawmill`, `silo`, `tank`) + 28 clean-room `damage_type/*.json` declarations.
- Wired live Horizon hooks: `RazorWirePart` (`BlockPart::entity_inside`), `GliderPart` (`ItemPart::item_can_glide`), `tab_complete` (23 mineral vein suggestions), and Faraday shock attenuation (`player_inventory_changed` + `player_logged_out` + `living_incoming_damage`).

## ARR_USE_JAR Compliance Audit
- `mod/assets/` file count: **0** (assets wired strictly via client-only `[[jar]]` with `take = ["assets/immersiveengineering"]`).
- `mod/data/` namespaces: `["immersiveengineering"]` only (no foreign compat namespaces).
- `mod/Cargo.toml`: `features = ["testing"]` strictly in `[dev-dependencies]`.
