# Testing: FTB Filter System (`ftbfiltersystem`)

- **Asset Policy:** `ARR_USE_JAR`
  - Zero upstream textures, models, sounds, or lang files are copied into `mod/assets/` or `dist/ftbfiltersystem.hmod`.
  - Client assets are wired through a verified CurseForge `[[jar]]` layer (`take = ["assets/ftbfiltersystem"]`, SHA-512 `7c0228b58f70...`, `url = "https://mediafilez.forgecdn.net/files/7429/11/ftb-filter-system-neoforge-21.1.4.jar"`).
  - Clean-room files included in `.hmod`: `data/ftbfiltersystem/horizon/item/smart_filter.json`, `data/ftbfiltersystem/recipe/smart_filter.json` (26.4.1 flat-string recipe format), and `assets/ftbfiltersystem/items/smart_filter.json` (26.4.1 item model definition).

## Verification Results

Run `bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/ftbfiltersystem/check.sh`:

1. **Pure-Rust logic tests (`tests/logic`):** **9 / 9 passed**
   - `id_and_resource_location_validation`
   - `numeric_comparison_all_ops_and_errors` (all 6 ops, `%` allow/reject, error cases)
   - `item_mod_block_and_tag_filters`
   - `stack_max_stack_food_and_durability_filters` (absolute + `%`)
   - `compound_filters_and_or_not_only_one` (implicit root AND, explicit AND/OR, NOT empty=false & max-1 enforcement, ONLY_ONE short-circuit XOR)
   - `snbt_component_filter_fuzzy_and_strict` (auto-wrapping bare key:value, boolean/typed values, fuzzy vs strict, unpatched items)
   - `expression_custom_escaping_and_roundtrip` (nested expressions with custom name, raw roundtrip, empty expression, custom filter extra data, backslash-escaped parens, `ftbfiltersystem:` prefix stripping)
   - `parse_errors_rejected`
   - `lru_filter_cache_eviction_and_clear` (eviction order, negative caching, clear)

2. **FakeHost SDK tests (`mod`):** **8 / 8 passed**
   - `registers_cleanly_on_fake_host`
   - `custom_data_filter_round_trip_preserves_other_keys`
   - `reads_legacy_ftb_filter_component_fallback`
   - `nbt_to_snbt_converts_nested_structures`
   - `command_parse_and_cache_clear_via_fake_host`
   - `command_usages_follow_horizon_syntax`
   - `test_filter_stack_matches_on_fake_host`
   - `custom_matcher_callback_works`

3. **Content build (`tools/build_content.py`):** passed (clean-room item declaration, 26.4.1 recipe, item model def, `[[jar]]` client layer).

4. **Package & check `.hmod`:** passed
   - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/ftbfiltersystem.hmod` (29,563 bytes, SHA-256 `21777bdb339b4c014b67ab1e219b376889e46bdc69306e8c3a4f48ef8253614f`)
   - Nightly compatibility: **portable**
   - Native library compiled cleanly: `libftbfiltersystem.so`
   - External jar check: `jar ftbfiltersystem 21.1.4 (7c0228b58f70): verified`
   - Archive audit verified zero ARR textures/models/sounds/lang files in `.hmod`.

## Headless Live Test Spec

`tests/headless_spec.json` is prepared for the wave-level native build runner and checks:
- `/give @p ftbfiltersystem:smart_filter 1`
- `/ftbfiltersystem parse or(item(minecraft:apple)and(block()stack_size(>=4)))`
- `/ftbfiltersystem parse item(minecraft:stone)`
- `/ftbfiltersystem cache clear`
- Forbidden log patterns for load errors, panics, or missing `ftbfiltersystem:smart_filter`.

## Known Gaps (Horizon 0342a42)

- **Client GUI screens & JEI:** `FilterScreen` + 12 config screens and JEI ghost-drop integration cannot be ported without an arbitrary client GUI widget API in Horizon 0342a42. Standing right-click displays the current filter and `/ftbfiltersystem set_filter` usage hint; crouch right-click tests the offhand item.
- **Custom `DataComponentType`:** Persisted inside `minecraft:custom_data["ftbfiltersystem:filter"]` instead of registering `ftbfiltersystem:filter` as a top-level component type (with read fallback for raw `ftbfiltersystem:filter`).
- **Strict component default-map equality:** `fuzzy:` evaluates effective `ItemResource::value` per requested key; `strict:` compares the stack's component patch map because full default prototype iteration is not exposed on `ItemStack`. `dump_components all` enumerates core known default components.
- **Cross-mod Java event bus:** Replaced with Rust `register_custom_matcher()` callback registry.
