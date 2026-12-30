# Testing — Mystical Customization

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (20/20, 0 warnings) |
| 2 | Horizon SDK `FakeHost` & walker tests (`mod/`) | Integration | PASS (5/5, 0 warnings) |
| 3 | `cargo-horizon-mod build` + `check` | Package | PASS (`28,787 bytes`, `portable`, SHA-256 `5d166fef44fb64314c8353fe4ec6054af6dc9e05eddbd3ef6f1401e5b4f5d4e1`) |
| 4 | `texture_audit.py mysticalcustomization` | Assets | PASS (`tex=100% ok=True blk=0/0 itm=0/0 arr=0`) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending `@verifier` (`tests/headless_spec.json` asserts all 7 commands: `status`, `tiers`, `types`, `crops`, `mobsoultypes`, `errors`, `reload`) |

## Audit Fixes (Wave 3 #2)
All 18 upstream classes in `MysticalCustomization-1.21.1-6.0.2.jar` plus MA 8.0.29 `CropTier`, `CropType`, `Crop`, `MobSoulType`, and Cucumber 8.0.16 `ParsingHelper.parseHex` were disassembled via `javap -c -p` and verified:
1. **Recursive config directory walking (`mod/src/game.rs`):** Matched upstream `Files.walk(...)` by descending into `ConfigEntryKind::Folder` subdirectories (bounded `MAX_WALK_DEPTH = 16`), sorting deterministically by full relative path while keeping leaf filenames as IDs.
2. **Transactional creator deferred maps (`mod/src/rules.rs`):** `create_crop_tier`, `create_crop`, and `create_mob_soul_type` now validate all fields before inserting into `farmland_map`, `essence_map`, `crop_tier_map`, `crop_type_map`, `crux_map`, or `entity_additions_map`, preventing phantom secondary errors for failed definitions.
3. **Atomic `modify_crop` (`mod/src/rules.rs`):** Validates `name`, `tier`, `type`, `ingredient`, `baseSecondaryChance`, `respectsEffectiveFarmland`, `enabled`, `crux`, `glint`, `biomes`, `essence`, and `recipes` before mutating the crop or `crux_map`.
4. **`LazyIngredient.item.components` validation (`mod/src/rules.rs`):** Requires a JSON object whose keys (stripping optional `!` negation prefix) are valid `ResourceId`s.
5. **Biome set deduplication (`mod/src/rules.rs`):** Switched `Crop::required_biomes` from `Vec<ResourceId>` to `BTreeSet<ResourceId>` to match upstream `HashSet<ResourceLocation>` deterministically.
6. **Empty filename stem guard (`mod/src/rules.rs`):** `crop_id_from_filename` now returns `None` for bare `.json` / `.JSON`.

## What Was Tested

### Pure-Rust Logic (`tests/logic/src/lib.rs`, 20 tests)
- `mod_id_and_resource_id_validation`: `ResourceId` parsing, default `minecraft:` namespace, `mysticalcustomization:` helper, invalid character rejection.
- `parse_hex_and_argb_color`: optional `#` hex color parsing (`ParsingHelper.parseHex`) and `MobSoulType` ARGB packing (`alpha = 204`).
- `garbage_seed_names_match_upstream`: exact 7 names from `CropCreator.isGarbageSeed`.
- `json_parser_handles_escapes_unicode_numbers_and_errors`: RFC 8259 parser coverage including `\uXXXX`, surrogate pairs, exponents, syntax errors, and trailing garbage.
- `gson_boolean_coercion_accepts_strings_like_atm10a`: `"enabled": "true"` / `"false"` string coercion matching real ATM10A `configure-crops.json`.
- `crop_filename_stripping`: `.json` filename stripping (case-insensitive) plus bare `.json`/`.JSON` rejection.
- `atm10a_tier_and_crops_load_cleanly_with_deferred_resolution`: parses ATM10A `magical.json`, `allthemodium.json`, and `unexplored_wood.json` end-to-end with deferred resolution.
- `all_atm10a_config_files_parse_cleanly`: parses all 15 real ATM10A config files (`tiers/magical.json`, all 12 `crops/*.json`, `configure-crops.json`, and `configure-mobsoultypes.json` with all 28 `aquaculture:*` fish).
- `crop_colors_components_recipes_biomes_and_garbage_seeds`: per-channel `colors`, item `components`, `recipes`, `biomes`, `glint`, `baseSecondaryChance`, `respectsEffectiveFarmland`, and `insanium`/`prudentium` essence wiring with/without `mysticalagradditions`.
- `ingredient_components_validate_object_and_resource_keys`: accepts valid component object + `!` negation key; rejects non-object `components` and invalid keys.
- `failed_creators_do_not_leak_dangling_deferred_entries`: verifies failing tier/crop/mob-soul creators leave all deferred maps empty and emit zero phantom secondary errors.
- `crop_modifier_clears_crux_with_null_and_checks_tier_type`: `crux: null` clearing and partial `recipes` overrides in `configure-crops.json`.
- `crop_modifier_is_atomic_and_biomes_deduplicate`: verifies `BTreeSet` biome deduplication and zero partial mutation on failing `modify_crop`.
- `crop_type_creator_modifier_and_crafting_seed_resolution`: `CropTypeCreator` + deferred `CRAFTING_SEED_MAP` resolution (preserving upstream `ResourceLocation.parse(stem)` behavior).
- `mob_soul_type_uniqueness_remove_add_and_errors`: `entity` vs `entities` vs missing property error, `entities.remove` before `entities.add`, duplicate entity rejection, and login error formatting.
- `mob_soul_type_entity_can_move_across_types_in_configure_file`: verifies entity reassignment (`remove` from `alpha`, `add` to `beta`) works even when `beta` sorts before `alpha`.
- `augment_modifier_and_invalid_setup_references_report_errors`: `AugmentModifier`, invalid farmland/essence/tier/type/crux/augment errors, and fatal malformed JSON error reporting (`See log for more details.`).
- `configure_tiers_and_types_report_non_object_and_unknown_id_errors`: non-object entries and unknown IDs in `configure-tiers.json` / `configure-types.json`.
- `command_formatters_output_sorted_ids_and_status`: deterministic output of `tiers`, `types`, `crops`, `mobsoultypes`, `errors`, and `status`.
- `config_paths_match_upstream_layout`: exact file/directory constants under `config/mysticalcustomization/`.

### Horizon SDK `FakeHost` & Walker (`mod/src/lib.rs`, 5 tests)
- `registers_all_op4_commands_on_fake_host`: verifies all 7 `/mysticalcustomization` commands register at OP level 4.
- `command_execution_and_feedback_on_fake_host`: verifies `run_mod_command` dispatches `tiers`, `types`, `crops`, `mobsoultypes`, `errors`, and `status`, and leaves non-owned/unknown commands (`Flow::Continue`) untouched.
- `login_formats_errors_and_handles_clean_login_on_fake_host`: verifies exact `ErrorManager.onPlayerLoggedIn` lines and non-panicking `dispatch_player_logged_in` on `FakeHost` both with active errors and cleanly (`FakeHost` does not record `Player::tell` chat lines).
- `recursive_json_walker_reads_nested_dirs_and_paginates`: verifies nested subfolder recursion, multi-page cursor pagination (`limit=1`), non-`.json` skipping, deterministic path ordering, and clean ingestion into `State`.
- `reload_clears_previous_errors_after_fix`: verifies `/mysticalcustomization reload` replaces engine state and clears prior errors.

## Known Gaps (Horizon 0342a42)
- No `mysticalagriculture` / `cucumber` Horizon port exists yet (`IMysticalAgriculturePlugin` cross-mod mutable registry absent); the engine seeds Mystical Agriculture 8.0.29's 6 built-in tiers and 2 built-in types for validation and command parity.
- `Host::config_files()` is `WorldOnly`, so config loading runs in `server_started` rather than pre-freeze `register()`, preventing dynamic block/item registration for config-created crops.
- No Java `instanceof FarmBlock` check; `HostProbe::is_farmland` checks non-air block existence plus `farmland` / `*_farmland` path matching.
- `LazyIngredient` item `components` are validated as JSON objects with valid `ResourceId` keys rather than full typed `DataComponentMap.CODEC` validation.
- `CropTier.textColor` (`ChatFormatting`) is omitted (cosmetic only; no MA tooltip consumer yet).
