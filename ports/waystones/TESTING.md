# Testing: Waystones (`waystones`)

## Verification Summary

- **Mode:** `native` (`ARR_USE_JAR`, clean-room Rust rewrite + client-only `[[jar]]` asset layer)
- **Status:** `ready_for_verify` (re-audited & upgraded for Wave 4 verification; awaiting `@verifier` live run)
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/waystones.hmod` (138,781 bytes, 290 entries, `NOTICE` bundled, SHA-256 `0016518bcef500a139dcfda5251ddf25558fd69fa92ead985d13443159c4a194`)
- **Upstream jar layer:** `[[jar]]` `waystones` `21.1.46` (`ca90b58d884d4bc2...`), `take = ["assets/waystones"]` (verified by `cargo-horizon-mod check`, zero upstream textures/models/sounds/lang copied into `.hmod`)

## Wave 4 Deep Audit Fixes

1. **`tools/build_content.py` recipe drift fixed:** `warp_stone` recipe previously had `minecraft:emerald_block` instead of `minecraft:emerald` (`c:gems/emerald`).
2. **Missing upstream tags added (3):** `data/minecraft/tags/item/enchantable/durability.json` (`waystones:warp_stone`), `data/waystones/tags/item/warp_modifiers.json` (12 modifier items), `data/waystones/tags/item/warp_modifiers/redstone_sensitive.json` (`minecraft:redstone_torch`).
3. **54 clean-room MC 26.4.1 recipe-unlock advancements added:** generated from our recipes using plural `"recipes": [rec_id]` in both `criteria.has_the_recipe.conditions` and `rewards`.
4. **Block atlas added:** clean-room `assets/minecraft/atlases/blocks.json` listing all 35 `waystones:block/*` and `waystones:item/*` texture resource IDs (no image bytes copied).
5. **Two-block `half=upper` lifecycle:** `set_placed_by` and `/waystones place` place `half=upper` (preserving `facing`), interactions normalize `half=upper` clicks to the `half=lower` base, `on_destroyed_by_player` and `player_destroyed_block` remove the paired half and reset linked warp plates back to `status=empty`.
6. **Warp plate & portal fixes:** linking a warp plate updates its blockstate `status` to `idle`; `server_tick` checks warp plates in Overworld, Nether, and End; `portal_scroll` uses `find_portal_placement` requiring two vertical air blocks and expires both halves cleanly.
7. **Command fixes & additions (12 -> 16):** `arg_id_or_string` accepts both `CommandArgumentValue::Id` and `String` for `<style:id>` / `<id:id>`; `list`/`gui` return destination text directly in command feedback; added `visibility <target:word>`, `rename <target:word> <name:text>`, `forget <target:word>`, and `twinbound <first:player> <second:player>` (resolving dangling twinbound hint).
8. **Extended TSV persistence:** persists `bound_scroll_target`, `attuned_shard_target`, and `groups` via optional `B`/`G` lines (backward compatible with legacy saves).
9. **`NOTICE` bundled** at `.hmod` root via `mod/NOTICE`.

## Automated Checks Run (`bash ports/waystones/check.sh`)

1. **Pure-Rust Logic Tests (`tests/logic`):** **11 passed, 0 failed** (0.00s)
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
   - `two_block_portal_placement_plates_and_extended_save` (two-block classification, dual-height portal placement, linked warp plate tracking/cleanup, extended `B`/`G` save/load + legacy compat)

2. **FakeHost SDK Tests (`mod/src/lib.rs`):** **3 passed, 0 failed** (0.00s)
   - `registers_all_blocks_and_items_on_fake_host`
   - `registers_expected_commands_and_handles_console_queries` (verifies all 16 command usages, unique literal prefixes / no shadowing, no `:int` or `:greedy`, `visibility`, `rename`, `arg_id_or_string` for both `Id` and `String`, console `count` / `list all` / `status`)
   - `non_waystones_command_continues`

3. **Content Build (`tools/build_content.py`):**
   - Generated clean-room Horizon 26.4.1 content: 44 blocks, 13 standalone items, 54 recipes, 54 recipe-unlock advancements (plural `recipes`), 35 block atlas sources, 42 block loot tables (`minecraft:match_block` format), 55 `assets/waystones/items/*.json` model-definition pointers, tags (`waystones`, `minecraft:mineable/pickaxe`, `minecraft:enchantable/durability`, `c:relocation_not_supported`, `waystones:warp_modifiers`, `waystones:warp_modifiers/redstone_sensitive`).

4. **Pack, Check & Texture Audit (`cargo-horizon-mod build` & `check`, `texture_audit.py`):**
   - Passed with zero warnings and zero errors.
   - `Nightly compatibility: portable`.
   - `texture_audit.py waystones`: `tex=100% ok=True blk=44/44 itm=55/55 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`.
   - Zip audit: 0 binary assets in `.hmod`, `NOTICE` present, `data` namespaces `['c', 'minecraft', 'waystones']`, `asset` namespaces `['minecraft', 'waystones']`, 0 bad advancements/recipes/loot tables, `features = ["testing"]` only in `[dev-dependencies]`.

## Live Headless Spec (`tests/headless_spec.json`)

Updated for open-air `y=100`:
- Gives `waystones:waystone` (x2), `waystones:warp_stone` (x1), `waystones:return_scroll` (x1) and asserts inventory counts
- Places & asserts diverse blocks across all categories at `y=100`: `waystone` (`half=lower` + `half=upper`), `blackstone_waystone`, `red_sharestone`, `white_portstone`, `warp_plate`, `fleeting_memorial`
- Asserts `loot give @p mine 0 100 0` (`waystones.waystone`) and `loot give @p mine 8 100 0` (`warp_plate`) immediately after each command
- Tests `/waystones help`, `place waystones:waystone Home`, `count`, `visibility Home` (`global`), `rename Home Citadel`, `list` (`Citadel`), `status`, `forget Citadel`
- Forbids load failure, panic, unknown block/item, `recipes: invalid ingredient.*waystones`, `mod waystones: invalid data file`, and `using the missing texture for waystones:`
