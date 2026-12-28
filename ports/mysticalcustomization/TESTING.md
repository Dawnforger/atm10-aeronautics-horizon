# Testing — Mystical Customization

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (14/14, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (3/3, 0 warnings) |
| 3 | `cargo-horizon-mod build` + `check` | Package | PASS (`27,011 bytes`, `portable`, SHA-256 `db9e2fb9e2f98bb8bf059c56fb4a456f44487149c688e2dfdc550529cb7acfce`) |
| 4 | Headless `horizon-client --headless --control` smoke | Live | pending wave `native-build` (`tests/headless_spec.json` updated with real `/mysticalcustomization status|tiers|types|errors` assertions) |

## What Was Tested

### Pure-Rust Logic (`tests/logic/src/lib.rs`, 14 tests)
- `mod_id_and_resource_id_validation`: `ResourceId` parsing, default `minecraft:` namespace, `mysticalcustomization:` helper, invalid character rejection.
- `parse_hex_and_argb_color`: optional `#` hex color parsing (`ParsingHelper.parseHex`) and `MobSoulType` ARGB packing (`alpha = 204`).
- `garbage_seed_names_match_upstream`: exact 7 names from `CropCreator.isGarbageSeed`.
- `json_parser_handles_escapes_unicode_numbers_and_errors`: RFC 8259 parser coverage including `\uXXXX`, surrogate pairs, exponents, syntax errors, and trailing garbage.
- `gson_boolean_coercion_accepts_strings_like_atm10a`: `"enabled": "true"` / `"false"` string coercion matching real ATM10A `configure-crops.json`.
- `crop_filename_stripping`: `.json` filename stripping (case-insensitive).
- `atm10a_tier_and_crops_load_cleanly_with_deferred_resolution`: parses real ATM10A `magical.json`, `allthemodium.json`, and `unexplored_wood.json` configs end-to-end with deferred `farmland`, `essence`, `tier`, `type`, and `crux` resolution.
- `crop_colors_components_recipes_biomes_and_garbage_seeds`: per-channel `colors`, item `components`, `recipes`, `biomes`, `glint`, `baseSecondaryChance`, `respectsEffectiveFarmland`, and `insanium`/`prudentium` essence wiring with/without `mysticalagradditions`.
- `crop_modifier_clears_crux_with_null_and_checks_tier_type`: `crux: null` clearing and partial `recipes` overrides in `configure-crops.json`.
- `crop_type_creator_modifier_and_crafting_seed_resolution`: `CropTypeCreator` + deferred `CRAFTING_SEED_MAP` resolution (preserving upstream `ResourceLocation.parse(stem)` behavior).
- `mob_soul_type_uniqueness_remove_add_and_errors`: `entity` vs `entities` vs missing property error, `entities.remove` before `entities.add`, duplicate entity rejection, and login error formatting.
- `augment_modifier_and_invalid_setup_references_report_errors`: `AugmentModifier`, invalid farmland/essence/tier/type/crux/augment errors, and fatal malformed JSON error reporting (`See log for more details.`).
- `command_formatters_output_sorted_ids_and_status`: deterministic output of `tiers`, `types`, `crops`, `mobsoultypes`, `errors`, and `status`.
- `config_paths_match_upstream_layout`: exact file/directory constants under `config/mysticalcustomization/`.

### Horizon SDK `FakeHost` (`mod/src/lib.rs`, 3 tests)
- `registers_all_op4_commands_on_fake_host`: verifies all 7 `/mysticalcustomization` commands register at OP level 4.
- `command_execution_and_feedback_on_fake_host`: verifies `run_mod_command` dispatches `tiers`, `types`, and `crops` with expected feedback and leaves non-owned commands (`Flow::Continue`) untouched.
- `login_formats_errors_and_handles_clean_login_on_fake_host`: verifies exact `ErrorManager.onPlayerLoggedIn` lines and clean `dispatch_player_logged_in` execution on `FakeHost`.

## Known Gaps (Horizon 0342a42)
- No `mysticalagriculture` / `cucumber` Horizon port exists yet (`IMysticalAgriculturePlugin` cross-mod mutable registry absent); the engine seeds Mystical Agriculture 8.0.29's 6 built-in tiers and 2 built-in types for validation and command parity.
- `Host::config_files()` is `WorldOnly`, so config loading runs in `server_started` rather than pre-freeze `register()`, preventing dynamic block/item registration for config-created crops.
- No Java `instanceof FarmBlock` check; `HostProbe::is_farmland` checks non-air block existence plus `farmland` / `*_farmland` path matching.
- `LazyIngredient` item `components` are preserved as raw `JsonValue` rather than typed `DataComponentMap.CODEC` validation.
