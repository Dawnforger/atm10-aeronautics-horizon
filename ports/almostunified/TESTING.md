# Testing — AlmostUnified

Clean-room Horizon 26.4.1 (`0342a42`) native port of AlmostUnified `1.21.1-1.4.2` (`ARR_USE_JAR` — zero upstream textures, models, sounds, lang, or data files copied into `mod/` or `.hmod`).

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS** — 18/18 passed (0.00s) |
| 2 | Horizon SDK `FakeHost` / hook tests (`tests/sdk`) | Integration | **PASS** — 5/5 passed (0.00s) |
| 3 | Content build (`tools/build_content.py`) | ARR Gate | **PASS** — `[ARR]` skipped extraction; `mod/assets/` & `mod/data/` empty |
| 4 | `cargo-horizon-mod build` + `check` | Package | **PASS** — `dist/almostunified.hmod` (31,937 bytes, `portable`, SHA-256 `89195f882e7dd29ea311b76b36e1a222cb17f2b01bfcd44d5479f85cb4816f81`) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | **pending_native_build** — wave-level `horizon-launcher native-build` required; mod-specific command spec written in `tests/headless_spec.json` |

## What Is Tested

### `tests/logic` (18 tests, zero Horizon types)
- Identifier normalization, validation, and ore tag classification (`c:ores/.+`, `(minecraft|c):.+_ores`)
- Upstream config roundtrip & defaults (`unify.json`, `duplicates.json`, `tags.json`, `placeholders.json`, `startup.json`, `debug.json`)
- Zero-dependency regex-subset matcher for ignored patterns
- `{material}` placeholder expansion (44 materials) & stone variant detection
- Stone variant tag resolution via `c:ores_in_ground/<variant>` item + block tags (`build_with_block_tags`)
- Mod priority ordering, per-tag `priority_overrides`, ignored tags/items
- Tag substitutions merging and canonical lookup redirection
- Tag inheritance (`ALLOW` / `DENY` modes)
- Recursive loot table JSON unification (`pools` -> `entries` -> `children`) and ignored loot tables
- Duplicate recipe detection (`HigherRule`/`LowerRule`, ignored fields, `crafting_shaped` `pattern`/`key` override, mod priority tie-breaking)
- Crafting recipe choice (output item priority + identical-output recipe namespace tie-breaking)
- WorldStripper bounds, radius clamping (`0..=128`), and block removal predicate
- Command response formatting (`help`, `status`, `lookup`, `tag`)
- Custom tag overlay generation (`tags/<ns>:item/<path>`, `replace: false`, `required: false`)

### `tests/sdk` (5 tests, Horizon SDK `features = ["testing"]`)
- `registers_commands_on_fake_host`: verifies all 8 command usages and op level 2 enforcement on `strip` and `reload`
- `command_formatting_and_arg_parsers_cover_all_subcommands`: verifies `arg_id`, `arg_int`, and lookup/tag/status/help formatting
- `crafting_recipe_choice_picks_unified_winner_and_breaks_ties`: exercises `Hooks::crafting_recipe_choice` with `LoopContext` and verifies priority rules
- `loot_table_load_respects_config_toggle`: exercises `Hooks::loot_table_load` with `DataLoadContext` for both `loot_unification = false` (default) and `true`
- `data_pack_files_emits_custom_tags_from_config`: verifies `tags.json` `custom_tags` -> `tags/c:item/...` overlay emission

### `tests/headless_spec.json` (ready for post-native-build verification)
- Runs `almostunified help`, `almostunified status`, `almostunified lookup minecraft:iron_ingot`, `almostunified tag c:ingots/iron`, and `almostunified reload`, asserting real mod feedback messages and forbidding load/panic log lines.
