# Testing: FTB Filter System (`ftbfiltersystem`)

- **Asset Policy:** `ARR_USE_JAR`
  - Zero upstream textures, models, sounds, or lang files are copied into `mod/assets/` or `dist/ftbfiltersystem.hmod`.
  - Client assets are wired through a verified CurseForge `[[jar]]` layer (`take = ["assets/ftbfiltersystem"]`, SHA-512 `7c0228b58f70...`, `url = "https://mediafilez.forgecdn.net/files/7429/11/ftb-filter-system-neoforge-21.1.4.jar"`).
  - Clean-room files included in `.hmod`: `data/ftbfiltersystem/horizon/item/smart_filter.json`, `data/ftbfiltersystem/recipe/smart_filter.json` (26.4.1 flat-string recipe format), `assets/ftbfiltersystem/items/smart_filter.json` (26.4.1 item model definition), and `assets/minecraft/atlases/blocks.json` (`minecraft:single` sprite entry for `ftbfiltersystem:item/smart_filter`).

## Deep Audit Fixes vs `ftb-filter-system-neoforge-21.1.4.jar`

Inspected upstream bytecode (`FilterSystemCommands`, `SmartFilterItem`, `ModItems`, `FilterParser`, `FilterCache`, `NumericComparison`, `PlatformUtilImpl`, and all 16 filter classes) via `javap`:
- **Component key normalization & validation (`rules.rs`):** Normalized `component(...)` keys via `normalize_minecraft_id` (matching upstream `DataComponentMap.CODEC`), fixing shorthand `component(strict:{damage:5})` silently failing to match `minecraft:damage`, and rejecting invalid resource locations.
- **Registry validation on `parse`/`set_filter` (`game.rs`):** Added recursive `validate_filter_items` using `Host::item_key` so unregistered `item(...)` IDs fail cleanly (matching upstream `ItemFilter.fromString` `getOrThrow`).
- **Command literal ordering (`rules.rs`):** Placed `get_filter pretty` before `get_filter` and `dump_components all` before `dump_components` so no shorter literal prefix can shadow a longer subcommand.
- **`dump_components` fixes (`game.rs`):** Fixed prefix-collision bug (`BTreeSet` instead of `starts_with` on `minecraft:damage` vs `minecraft:damage_resistant`), emitted `"Displaying only modified data components"` when `all == false` (matching upstream), and expanded the `all` default-component probe list to 18 core MC 26.4.1 components.
- **Standing offhand right-click (`game.rs`):** Standing right-click with `smart_filter` in offhand now displays the configured filter and CLI hint (matching upstream allowing standing right-click in either hand; crouch-match remains main-hand only matching upstream `tryMatch`).
- **Dump formatting (`rules.rs`):** Removed trailing space after `Block` in `format_dump_lines`.
- **Atlas entry (`tools/build_content.py`):** Emitted clean-room `assets/minecraft/atlases/blocks.json` listing `ftbfiltersystem:item/smart_filter`.
- **Structured command evaluation (`game.rs`):** Extracted `eval_command` so `FakeHost` tests assert exact success/error messages without hitting `FakeHost`'s unimplemented `ServerHost::mod_command_fail`.

## Verification Results

Run `bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/ftbfiltersystem/check.sh`:

1. **Pure-Rust logic tests (`tests/logic`):** **14 / 14 passed**
   - `id_and_resource_location_validation`
   - `numeric_comparison_all_ops_and_errors` (all 6 ops, `%` allow/reject, error cases)
   - `item_mod_block_and_tag_filters`
   - `stack_max_stack_food_and_durability_filters` (absolute + `%`)
   - `compound_filters_and_or_not_only_one` (implicit root AND, explicit AND/OR, NOT empty=false & max-1 enforcement, ONLY_ONE short-circuit XOR)
   - `snbt_component_filter_fuzzy_and_strict` (auto-wrapping bare key:value, boolean/typed values, fuzzy vs strict, unpatched items)
   - `expression_custom_escaping_and_roundtrip` (nested expressions with custom name, raw roundtrip, empty expression, custom filter extra data, backslash-escaped parens, `ftbfiltersystem:` prefix stripping)
   - `parse_errors_rejected`
   - `lru_filter_cache_eviction_and_clear` (eviction order, negative caching, clear)
   - `command_usages_no_prefix_shadowing_and_permissions`
   - `component_key_normalization_and_validation`
   - `snbt_typed_arrays_negatives_and_float_edge_cases`
   - `compound_empty_and_edge_cases` (empty compounds, over-damaged clamp, `/` in expression custom name, `Block` dump with no trailing space, extra `/` dropped in `custom`, `#` rejected in `item_tag`)
   - `cache_evicts_oldest_and_keeps_negative_entries`

2. **FakeHost SDK tests (`mod`):** **11 / 11 passed**
   - `registers_cleanly_on_fake_host`
   - `custom_data_filter_round_trip_preserves_other_keys`
   - `reads_legacy_ftb_filter_component_fallback`
   - `nbt_to_snbt_converts_nested_structures`
   - `nbt_to_snbt_covers_all_tag_variants`
   - `command_parse_and_cache_clear_via_fake_host` (includes unknown-item rejection and unrelated-mod `Flow::Continue`)
   - `command_usages_follow_horizon_syntax`
   - `test_filter_stack_matches_on_fake_host`
   - `custom_matcher_callback_works`
   - `register_commands_emits_all_usages_and_player_cmds_reject_console` (all 8 commands + shorthand component parse + unknown item reject + console rejections on all player-only commands)
   - `shorthand_component_keys_and_overwrite_on_fake_host`

3. **Content build (`tools/build_content.py`):** passed (clean-room item declaration, 26.4.1 recipe, item model def, `assets/minecraft/atlases/blocks.json`, `[[jar]]` client layer).

4. **Package & check `.hmod`:** passed
   - Output: `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/ftbfiltersystem.hmod` (31,770 bytes, 11 entries, SHA-256 `a9a3404b36d7b040c86e2a302eb5a9fe797d825cfeb3a09a2490603d4509bf66`)
   - Nightly compatibility: **portable**
   - Native library compiled cleanly: `libftbfiltersystem.so`
   - External jar check: `jar ftbfiltersystem 21.1.4 (7c0228b58f70): verified`
   - Static audit: `toml_match=True`, `testing` in `[dev-dependencies]` only, `pngs=0`, `arr_leaks=[]`, `recipe_flat_string=True`, `atlas_sprite_ok=ftbfiltersystem:item/smart_filter`, `no_include_escapes=True`, `data_ns=['ftbfiltersystem']`, `asset_ns=['ftbfiltersystem', 'minecraft']`.

5. **Texture audit (`scaffold/texture_audit.py ftbfiltersystem`):** `tex=100% ok=True blk=0/0 itm=1/1 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`.

## Headless Live Test Spec

`tests/headless_spec.json` is ready for `@verifier` to re-run and checks:
- `/give @p ftbfiltersystem:smart_filter 1` + `assert_inventory` (`min: 1`)
- `/ftbfiltersystem parse or(item(minecraft:apple)and(block()stack_size(>=4)))`
- `/ftbfiltersystem parse item(minecraft:stone)`
- `/ftbfiltersystem parse component(strict:{damage:5})` (verifies shorthand normalization live)
- `/ftbfiltersystem parse not(only_one(durability(>=50%)food_value(>0)))`
- `/ftbfiltersystem cache clear`
- Forbidden log patterns: `failed to load mod.*ftbfiltersystem`, `panicked at.*ftbfiltersystem`, `Unknown item.*ftbfiltersystem:smart_filter`, `recipes: invalid ingredient`, `invalid data file`, `using the missing texture for ftbfiltersystem:`.

## Known Gaps (Horizon 0342a42)

- **Client GUI screens & JEI:** `FilterScreen` + 12 config screens and JEI ghost-drop integration cannot be ported without an arbitrary client GUI widget API in Horizon 0342a42. Standing right-click (main hand or offhand) displays the current filter and `/ftbfiltersystem set_filter` usage hint; crouch right-click (main hand) tests the offhand item.
- **Custom `DataComponentType`:** Persisted inside `minecraft:custom_data["ftbfiltersystem:filter"]` instead of registering `ftbfiltersystem:filter` as a top-level component type (with read fallback for raw `ftbfiltersystem:filter`).
- **Strict component default-map equality:** `fuzzy:` evaluates effective `ItemResource::value` per requested key; `strict:` compares the stack's component patch map because full default prototype iteration is not exposed on `ItemStack`. `dump_components all` probes 18 core MC 26.4.1 default components.
- **Cross-mod Java event bus:** Replaced with Rust `register_custom_matcher()` callback registry.
- **Item validation scope:** `/ftbfiltersystem parse` and `set_filter` validate `item(...)` IDs against `Host::item_key`; `try_match` and pure-Rust `test_raw_stack` remain syntactic so saved filters containing removed-mod items in `or(...)` branches keep working.
