# Testing — AlmostUnified

Clean-room Horizon 26.4.1 (`0342a42`) native port of AlmostUnified `1.21.1-1.4.2` (`ARR_USE_JAR` — zero upstream textures, models, sounds, lang, or data files copied into `mod/` or `.hmod`).

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS** — 23/23 passed (0.00s, 0 warnings) |
| 2 | Horizon SDK `FakeHost` / hook tests (`tests/sdk`) | Integration | **PASS** — 8/8 passed (0.00s, 0 warnings) |
| 3 | Content build (`tools/build_content.py`) | ARR Gate | **PASS** — `[ARR]` skipped extraction; `mod/assets/` & `mod/data/` empty |
| 4 | Texture audit (`scaffold/texture_audit.py`) | Asset/ARR | **PASS** — `tex=100% ok=True blk=0/0 itm=0/0 mtex=0 arr=0` |
| 5 | `cargo-horizon-mod build` + `check` | Package | **PASS** — `dist/almostunified.hmod` (37,979 bytes, `portable`, SHA-256 `dcb7b1dfd7d2164c2f56feb8f62c59923ae4dc54689309b1225480826129a984`, `[[jar]]` SHA-512 verified) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | **pending_verification** — updated `tests/headless_spec.json` ready for `@verifier` serialized `wave_verify.py` |

## Deep Audit Fixes vs `almostunified-neoforge-1.21.1-1.4.2.jar`
1. **`duplicates.json` `CompareSettings` schema:** Renamed `ignore_fields` to upstream `ignored_fields` (keeping `ignore_fields` serde alias) and added `handle_implicit_counts` (`JsonCompare.sanitize` for `item`/`tag`/`id` + `count == 1`).
2. **`JsonCompare.compareShaped` parity:** Replaced blind `pattern`/`key` stripping for `minecraft:crafting_shaped` with canonical resolved ingredient matrix comparison (`canonicalize_recipe_for_type`), so renamed key symbols match while different ingredients, shapes, or missing keys stay distinct.
3. **`tags.json` EMI nested schema:** Serializes `"emi": { "emi_strict_hiding": ... }` matching upstream `TagConfig$TagSerializer` (and accepts flat `emi_strict_hiding` alias on read).
4. **`TagInheritancePolicy` direction:** Fixed lookup direction to match upstream `TagInheritance$Options.shouldInherit(otherTag, unifiedTags)` (rule key = inherited `other_tag`, patterns match `unified_tag`) and added `should_inherit_any`.
5. **WorldStripper & `/almostunified strip` validation:** Matches upstream `c:ores` tag prefix (`is_ore_block_tag_name`) and rejects out-of-range radii with `"Enter a numeric radius within range. (0..128)"`.
6. **Additional live Horizon hooks:** Wired `prepare_item_craft_result` (single-recipe crafting/inventory output unification), `prepare_block_craft` (furnace/blast furnace/smoker/campfire/crafter output unification, skipping campfire `recipe = None`), `container_loot_filled` (component-preserving `ItemKey` remap without `&dyn Host`), and advanced F3+H `item_tooltip`.
7. **DebugHandler dumps & commands:** Added `/almostunified duplicates` (level 0), `/almostunified dump` (op level 2), and auto-dump on `server_started`/`reload` when `debug.json` flags are enabled (`config/almostunified/dumps/{overview,tags,duplicates,unification}.txt`).

## What Is Tested

### `tests/logic` (23 tests, zero Horizon types)
- Identifier normalization, validation, and ore tag classification (`c:ores/.+`, `(minecraft|c):.+_ores`)
- Upstream config roundtrip & defaults (`unify.json`, `duplicates.json`, `tags.json`, `placeholders.json`, `startup.json`, `debug.json`)
- Zero-dependency regex-subset matcher for ignored patterns
- `{material}` placeholder expansion (44 materials) & stone variant detection
- Stone variant tag resolution via `c:ores_in_ground/<variant>` item + block tags (`build_with_block_tags`)
- Mod priority ordering, per-tag `priority_overrides`, ignored tags/items
- Tag substitutions merging and canonical lookup redirection
- Tag inheritance (`ALLOW` / `DENY` modes, upstream `other_tag -> [unified_tag patterns]` direction, `should_inherit_any`)
- Recursive loot table JSON unification (`pools` -> `entries` -> `children`) and ignored loot tables
- Duplicate recipe detection (`HigherRule`/`LowerRule`, `ignored_fields` + `ignore_fields` alias, `handle_implicit_counts`, `canonicalize_recipe_json`, mod priority tie-breaking)
- Shaped crafting canonical matrix comparison (renamed key symbols match; different ingredients, shapes, and missing keys do not)
- Nested `emi.emi_strict_hiding` serialization and flat alias deserialization
- Ignored recipe helpers (`is_ignored_recipe_type`/`_id`/`is_ignored_recipe`), `block_kind_to_recipe_type`, and `is_ore_block_tag_name`
- Crafting recipe choice (output item priority + identical-output recipe namespace tie-breaking)
- WorldStripper bounds, radius clamping (`0..=128`), and block removal predicate
- Command, debug dump (`overview`/`tags`/`duplicates`/`unification`), duplicate summary, extended status, and tooltip formatters
- Custom tag overlay generation (`tags/<ns>:item/<path>`, `replace: false`, `required: false`)

### `tests/sdk` (8 tests, Horizon SDK `features = ["testing"]`)
- `registers_commands_on_fake_host`: verifies all 10 command usages and op level 2 enforcement on `dump`, `strip`, `strip <radius>`, and `reload`
- `command_formatting_and_arg_parsers_cover_all_subcommands`: verifies `arg_id`, `arg_int`, and lookup/tag/status/help formatting
- `run_mod_command_handles_subcommands_and_strip_validation`: executes `handle_command` across `help`, `status`, `duplicates`, `lookup` (string id), `tag` (`Identifier`), console `strip` refusal, out-of-range `strip 999` refusal, and unknown subcommand `Flow::Continue`, asserting exact feedback text
- `new_hooks_respect_guards_and_empty_inputs`: exercises `handle_prepare_block_craft` (campfire `recipe = None`) and `handle_prepare_item_craft_result` (empty result)
- `format_tooltip_respects_unified_tags`: verifies unified vs non-target vs unrelated tooltip formatting
- `crafting_recipe_choice_picks_unified_winner_and_breaks_ties`: exercises `Hooks::crafting_recipe_choice` with `LoopContext` and verifies priority rules
- `loot_table_load_respects_config_toggle`: exercises `Hooks::loot_table_load` with `DataLoadContext` for both `loot_unification = false` (default) and `true`
- `data_pack_files_emits_custom_tags_from_config`: verifies `tags.json` `custom_tags` -> `tags/c:item/...` overlay emission

### `tests/headless_spec.json` (ready for `@verifier` `wave_verify.py`)
- Runs `almostunified help`, `almostunified status`, `almostunified lookup minecraft:iron_ingot`, `almostunified tag c:ingots/iron`, `almostunified duplicates`, and `almostunified reload`, asserting real mod feedback messages.
- Forbids `failed to load mod.*almostunified`, `panicked at.*almostunified`, `recipes: invalid ingredient`, and `invalid data file`.
