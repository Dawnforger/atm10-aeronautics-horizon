# Testing: Waystones (`waystones`)

## Verification Summary

- **Mode:** `native` (`ARR_USE_JAR`, clean-room Rust rewrite + client-only `[[jar]]` asset layer)
- **Status:** `check_passed` (awaiting orchestrator wave-level `native-build` for live headless run)
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/waystones.hmod` (110,936 bytes, 231 entries, SHA-256 `4d4bf83c999320f4d5db31f994775396d90a934166151e572a209d5a160425ea`)
- **Upstream jar layer:** `[[jar]]` `waystones` `21.1.46` (`ca90b58d884d4bc2...`), `take = ["assets/waystones"]` (verified by `cargo-horizon-mod check`, zero upstream textures/models/sounds/lang copied into `.hmod`)

## Automated Checks Run (`bash ports/waystones/check.sh`)

1. **Pure-Rust Logic Tests (`tests/logic`):** **10 passed, 0 failed** (0.00s)
   - `catalog_counts_match_upstream_jar` (10 waystones, 15 sharestones, 16 portstones, 13 standalone items; no `white_sharestone`)
   - `config_constants_match_waystones_21_1_46` (use times, warp plate dwell/cooldown, warp stone durability 128, crumbling shard 4 uses, 300s cooldown, 27 XP cap, hardness/resistance)
   - `teleport_cost_same_dimension_and_clamp` (0.01/block, max 27, creative 0)
   - `teleport_cost_interdimensional_and_free_rules` (27 interdim, 0 for scroll/warp_plate/global, 300s inventory button cooldown)
   - `activation_global_and_validate_teleport` (unactivated error, same-pos error, insufficient XP error, global free access, owner/op visibility toggle permissions)
   - `sharestone_colors_and_portstone_one_way` (same-color linking, cross-color rejection, portstone one-way sender rule)
   - `fleeting_memorial_spawn_return_scroll_and_single_use_consume` (return scroll prioritizes memorial, owner-only, 0 XP, removed on use, falls back to home)
   - `memorial_placement_finder_and_warp_plate_dwell` (nearest-open search radius 3 / height 2; 15-tick dwell + 20-tick cooldown)
   - `cooldown_portal_expiry_crumbling_shard_and_twinbound` (inventory button cooldown enforcement, 600-tick warp portal expiry, 4-use crumbling shard shatter, twinbound self-link rejection)
   - `name_generation_roman_disambiguation_and_save_roundtrip` (Roman numerals, duplicate disambiguation, TSV save/load round-trip with escaped fields, cooldowns, warp plate links, twinbound partners)

2. **FakeHost SDK Tests (`mod/src/lib.rs`):** **3 passed, 0 failed** (0.00s)
   - `registers_all_blocks_and_items_on_fake_host`
   - `registers_expected_commands_and_handles_console_queries` (verifies all 12 command usages, no `:int`, console `count` / `list all` / `status`)
   - `non_waystones_command_continues`

3. **Content Build (`tools/build_content.py`):**
   - Generated clean-room Horizon 26.4.1 content: 44 blocks, 13 standalone items, 54 recipes, 42 block loot tables (`minecraft:match_block` format), 55 `assets/waystones/items/*.json` model-definition pointers, tags (`waystones`, `minecraft:mineable/pickaxe`, `c:relocation_not_supported`).
   - Wired client-only `[[jar]]` layer via `HORIZON_HOME=ports/waystones/.work/horizon-home`.

4. **Pack & Check (`cargo-horizon-mod build` & `check`):**
   - Passed with zero warnings and zero errors.
   - `Nightly compatibility: portable`.
   - Audit confirmed: 0 non-pointer files under `assets/`, only `['c', 'minecraft', 'waystones']` under `data/`, all block `"sounds"` are real vanilla block IDs, `features = ["testing"]` only in `[dev-dependencies]`.

## Live Headless Spec (`tests/headless_spec.json`)

Prepared (pending orchestrator wave-level `horizon-launcher native-build`):
- Gives `waystones:waystone` (x2) and `waystones:warp_stone` (x1) and asserts inventory counts
- Runs `/waystones help`, `/waystones place waystones:waystone Home`, `/waystones count`, `/waystones list`, `/waystones status` and asserts expected responses
- Places and verifies `waystones:red_sharestone` and `waystones:warp_plate` blocks via `setblock` + `assert_block`
- Forbids load failure, panic, unknown block, and unknown item log patterns
