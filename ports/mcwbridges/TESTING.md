# Testing Report: Macaw's Bridges (`mcwbridges`)

- **Port Mode:** `native` (`native-mod`, Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)
- **Asset Policy:** `ARR_USE_JAR` (zero upstream textures/models/sounds/lang/recipes copied into `mod/` or `.hmod`; passive `[[jar]]` layer wired via `cargo-horizon-mod horizon-mod use-jar`)
- **Output Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/mcwbridges.hmod` (150,661 bytes, SHA-256 `b907fc168e70dcf8851f125a3914f8e073d2dfd4ace952f5226792f8003fa0b5`)
- **Jar Verification:** `jar mcwbridges 3.1.2 (e98e47632422): verified`

## Automated Verification (`check.sh`)

Command: `bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/mcwbridges/check.sh` — **exit 0**

1. **Pure-Rust logic tests (`tests/logic`):** **11 passed, 0 failed**
   - `mod_id_and_constants`
   - `direction_math_and_yaw`
   - `bridge_connection_full_truth_table` (all 16 `(n, e, s, w)` patterns)
   - `bridge_connection_cycle_and_roundtrip` (all 11 variants)
   - `rope_connection_full_truth_table` (all 16 `(n, e, s, w)` patterns incl. `middle_end_*`)
   - `rope_pliers_toggle_and_locked_states` (all 24-arm `tableswitch` transitions + locked states)
   - `stair_connections_and_extensions` (4 facings + diagonal upward extension)
   - `rail_bridge_redstone_rules` (signal 10 powered / 0 unpowered, torch attach/detach)
   - `pier_stacking_rules`
   - `light_placement_rules` (exact `Bridge_Torch$1` switch-map table for bridge, rope, and stair)
   - `tool_and_sound_helpers`
2. **Horizon SDK / `FakeHost` tests (`mod`):** **4 passed, 0 failed**
   - `registers_all_145_blocks_cleanly_on_fake_host`
   - `parse_prop_handles_horizon_state_strings`
   - `mod_commands_register_and_execute_on_fake_host` (`/mcwbridges status`, `/mcwbridges count`, unknown passthrough)
   - `fake_host_verifies_catalog_kinds_and_counts` (34 Bridge, 12 LogBridge, 1 IronBridge, 10 RopeBridge, 2 BambooBridge, 42 Stair, 10 Rail, 32 Pier, 2 Light; 145 unique valid IDs; 69 fuel entries)
3. **Content generation (`tools/build_content.py`):** **OK**
   - Generated 145 `data/mcwbridges/horizon/block/*.json` (cross-checked 145/145 exact IDs, templates, and 69/69 fuel items against `BlockInit`/`ItemInit`)
   - Generated 1 `data/mcwbridges/horizon/item/pliers.json`
   - Generated 1 `data/mcwbridges/horizon/creative_tab/mcwbridges.json` (146 items)
   - Generated 146 clean-room MC 26.4.1 pointer shims `assets/mcwbridges/items/*.json`
   - Generated `mod/src/catalog.rs`
4. **Pack & check (`cargo-horizon-mod build` + `check`):** **OK**
   - `Built native library ./target/horizon-mod/native/0342a42bd827/libmcwbridges.so`
   - `Nightly compatibility: portable.`
   - ARR audit confirmed **0** forbidden upstream files inside `.hmod` (`/textures/`, `/models/`, `/sounds/`, `/lang/`, `/blockstates/`, `/recipe/`, `/loot_table/`, `/advancement/`).

## Headless Live Test

- Status: `pending_native_build` (orchestrator runs wave-level `horizon-launcher native-build` and `headless_test_runner.py`).
- Spec prepared in `tests/headless_spec.json`: runs `mcwbridges status`, `mcwbridges count`, gives `mcwbridges:pliers` & `mcwbridges:oak_log_bridge_middle`, and places `iron_bridge[connection=middle_ns]`, `oak_rail_bridge[facing=east,powered=true]`, and `bridge_lantern[facing=east,lightstate=bridge]`.

## Known Gaps

- `cargo-horizon-mod`'s `recipe_compat` only rewrites 1.21.1 `{"item": "..."}` ingredient objects inside packaged `.hmod` recipes, not inside a passive `[[jar]]` layer. Verify recipe loading during the wave headless run.
- `Bridge_Torch`/`Bridge_Lantern` `neighborChanged` auto-break when support below is removed is not yet implemented.
- Custom `rotate`/`mirror` overrides for structure placement fall back to template defaults.
