# Testing Log: Entangled (`entangled`)

- **Port Mode:** `native` (`horizon-mod-api` 0.2, Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC 26.4.1)
- **Asset Policy:** `ARR_USE_JAR` (clean-room Rust code + clean-room Horizon 26.4.1 declarations, models, lang keys, loot table, advancements, and recipes; upstream textures, `unbound.json` & item models, atlas sources, and compatible tags layered via `[[jar]]` referencing `entangled-1.3.21-neoforge-mc1.21.jar`)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/entangled.hmod` (40,152 bytes, SHA-256 `1cb83c544420e5c206006eca0cc2aba3db9e1e6f4af87234e4a755352e3b94ad`, `Nightly compatibility: portable`)
- **Declared Blocks:** 1 (`entangled:block`) | **Declared Items:** 2 (`entangled:block`, `entangled:item`)
- **Texture Audit:** `tex=100% ok=True blk=1/1 itm=2/2 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` (improved from baseline `65% / ok=False`)

## Fixes Applied in Wave 3 Audit

1. **Fixed `bound.json` / `bound_invalid.json` model parent (65% -> 100%):** Replaced upstream's un-namespaced `"parent": "block/cube_all"` with clean-room `mod/assets/entangled/models/block/{bound,bound_invalid}.json` (`"parent": "minecraft:block/block"`, hollow 3px frame + inset warning overlay `[0.01..15.99]`) referencing `entangled:blocks/side` and `entangled:blocks/warning` from `[[jar]]`.
2. **Fixed missing vanilla lang keys:** Added clean-room `mod/assets/entangled/lang/en_us.json` defining `block.entangled.block` ("Entangled Block") and `item.entangled.item` ("Entangled Binder") so items no longer render as raw translation keys (`[block.entangled.block]`, `[item.entangled.item]`).
3. **Normalized loot table to MC 26.4.1:** Removed `data/entangled/loot_table` from `[[jar]]` `take` and emitted clean-room `mod/data/entangled/loot_table/blocks/block.json` with integer `"rolls": 1`, singular `"condition": {"type": "minecraft:survives_explosion"}`, and `"random_sequence"`.
4. **Fixed unresolvable `#c:*` recipe tags & added recipe advancements:** Switched clean-room MC 26.4.1 recipes (`block.json`, `item.json`) from absent NeoForge `#c:*` tags to vanilla item IDs (`minecraft:ender_pearl`, `minecraft:obsidian`, `minecraft:chest`, `minecraft:diamond`) and emitted matching MC 26.4.1 recipe unlock advancements (`advancement/recipes/misc/{block,item}.json`).
5. **Fixed reversed directional redstone signal lookup:** `BlockPart::block_signal` now indexes cached signals with `face.opposite()` to match `LevelRef::signal` / `LevelRef::direct_signal` vanilla direction convention.
6. **Added neighbor updates without state changes:** Called `level.update_neighbors(..., NeighbourUpdate::OutputSignal | Neighbours)` when binding/redstone/analog refreshes without changing the visual `state` property (matching upstream `updateStateAndNeighbors`).
7. **Guarded non-entangled block entities:** `read_binding_at` and `write_binding_at` now verify `is_entangled_block_at` so `/entangled bind`, `/entangled unbind`, and `/entangled inspect` cannot read or overwrite unrelated block entities (e.g. chests).
8. **Added 32-bit `ENERGY` comparator fallback:** `compute_target_analog` now checks `ENERGY` after `ITEMS`, `FLUIDS`, and `ENERGY_LONG`.
9. **Fixed creative tab placement:** Placed `entangled:block` in `minecraft:functional_blocks` and `entangled:item` in `minecraft:tools_and_utilities` to match upstream.
10. **Allowed shift-right-click chaining & skipped self-analog recursion:** `EntangledBinderPart::use_on` allows selecting an `entangled:block` while sneaking (matching vanilla bypass of `Block.use`, bounded by `MAX_CALL_DEPTH = 10`); `block_entity_tick` skips analog recursion on direct self-reference.

## Verification Run (`bash ports/entangled/check.sh` + `texture_audit.py`)

1. **Pure-Rust Logic Tests (`tests/logic/`):** **16 passed, 0 failed** (0 warnings)
   - Added `nbt_key_helpers_and_direction_names_match_upstream`, `config_summary_and_zero_max_distance_edge_cases`, `comparator_handles_zero_capacity_and_overflow_slots`, and `bind_error_messages_and_inspect_invalid_state`.
2. **Horizon SDK / `FakeHost` Tests (`mod/`):** **15 passed, 0 failed** (0 warnings)
   - Fixed `component_types_hook_registers_both_components` to test component registration directly; added `register_commands_exposes_all_seven_commands`, `creative_tabs_match_upstream_placement`, `depth_guard_isolates_distinct_positions_and_dimensions`, `item_binding_and_legacy_binder_keys_behave_safely`, and `command_validation_rejects_self_bind_and_negative_distance`; updated `block_part_reports_signal_with_opposite_face_mapping_and_analog` to assert `face.opposite()`.
3. **Content Build (`tools/build_content.py`):** **PASS**
   - Emits 20 clean entries into `.hmod` with zero ARR leaks and zero foreign namespaces.
4. **Pack & Check (`cargo-horizon-mod build` + `check`):** **PASS**
   - `jar entangled 1.3.21 (23c003f4c964): verified`, `Nightly compatibility: portable`, `features = ["testing"]` in `[dev-dependencies]` only.
5. **Texture Audit (`scaffold/texture_audit.py entangled`):** **PASS**
   - `tex=100% ok=True blk=1/1 itm=2/2 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`.

## Headless Live Verification

- Expanded `tests/headless_spec.json` at open-air `y=100` (with air fill clearance) covering: `/entangled info`, translated `Entangled Block` / `Entangled Binder` item names, unbound inspect, chest-protection guards on `inspect`/`bind`, self-bind rejection, valid bind + inspect, `max_distance 3` too-far rejection, config updates, unbind, `loot give @p mine 4 100 0`, and `"invalid data file.*entangled"` forbidden log pattern.
- Queued for `@verifier` (`wave_verify.py` + `visual_block_check.py`, `declared_blocks = 1`).

## Known Horizon 0342a42 API Gaps (~86% Parity)

- Client-side `EntangledBlockEntityRenderer` (rotating bound block inside frame), `EntangledBlockItemRenderer`, and target highlight overlay are not ported.
- Arbitrary third-party custom `BlockCapability` types cannot be dynamically proxied; all 4 built-in capabilities (`ITEMS`, `FLUIDS`, `ENERGY`, `ENERGY_LONG`) are proxied with recursion depth guard (`10`).
- `LevelHost` has no `level_analog_output(pos)` query, so analog comparator output is computed from `ITEMS`/`FLUIDS`/`ENERGY_LONG`/`ENERGY` capabilities rather than arbitrary non-storage vanilla blocks.
- Invalid carried-binding placement leaves the block placed unbound with an error message rather than cancelling placement.
- Runtime config is in-memory only (not persisted to TOML).
- Optional Jade/WAILA/TheOneProbe plugins are omitted (replaced by `/entangled inspect` and tooltips).
- Upstream NeoForge mixins are unnecessary in Horizon.
