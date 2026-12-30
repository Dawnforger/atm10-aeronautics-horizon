# Testing Report: AE2WTLib (`ae2wtlib`)

- **Source jar:** `ae2wtlib-19.5.1.jar` (MIT, bundled `ae2wtlib_api-19.5.1.jar`, 85 + 40 classes)
- **Target:** Horizon Nightly `nightly-2026-12-25-0342a42` (MC `26.4.1`)
- **Asset policy:** `PERMISSIVE_EXTRACT` (`NOTICE` bundled inside `.hmod`)
- **Declared content:** **0 declared blocks**, **5 items**, **1 component type**, **2 custom recipe serializers** (`ae2wtlib:combine`, `ae2wtlib:upgrade`), **0 foreign namespaces** in `horizon-mod.toml`
- **Build status:** `check_passed` (0 warnings, portable native `.hmod`)
- **Output artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/ae2wtlib.hmod` (62,087 bytes, 53 files, SHA-256 `40e065415313b625c476c5b520a712625201216dc9a895deec06a74cd7af4619`)
- **Parity estimate:** `66%`

## Deep Audit Fixes Applied

1. **Upgrade card stack size (`mod/src/lib.rs`, `mod/src/rules.rs`):** Bytecode inspection of `AE2wtlibItems.<clinit>` showed both `magnet_card` and `quantum_bridge_card` use `stacksTo(1)`. Fixed from `64` to `1`.
2. **Energy charge rate & WUT scaling (`mod/src/rules.rs`):** Bytecode inspection of `ItemWUT.getChargeRate` showed base rate `800.0 * (1 + installed + energyCards)` (previously `8_000.0`, 10x too high). Fixed constant and added `upgrade_slot_count()`, `charge_rate()`, and `max_energy_for_cards()`.
3. **Energy merge parity (`mod/src/rules.rs`, `mod/src/recipes.rs`):** Bytecode inspection of `Common.mergeTerminal` showed merging injects incoming terminal energy into the scaled WUT buffer (`1_600_000 * installed.count()`). Fixed `merge_terminal` to sum/clamp instead of averaging, and zeroed `CombineKind::assemble`'s initial WUT buffer so merging two empty terminals yields `0 / 3_200_000 AE` instead of conjuring `1_600_000 AE`.
4. **AE2 recipe/advancement gating & MC 26.4.1 schema (`tools/build_content.py`, `mod/src/optional_data.rs`, `mod/src/lib.rs`):**
   - Kept only the 3 pure-`ae2wtlib` custom recipes (`ae`, `upgrade_pattern_acces`, `upgrade_pattern_encoding`), their 3 matching advancements, and `tags/item/no_restock.json` in `mod/data/`.
   - Moved the 8 `ae2:*`-dependent recipes and 7 matching advancements to `mod/src/optional_data.rs`, emitted via `Hooks::data_pack_files` only when `ctx.mods().get("ae2").is_some()`.
   - Converted all 10 advancements from legacy `{"item": "..."}` predicates to MC 26.4.1 `{"items": "..."}` and renamed `criteria.has_the_recipe.conditions.recipe` -> `conditions.recipes`.
   - Fixed upstream mismatched advancement recipe IDs (`ip` -> `ae`, `ci` -> `ca`, `cp` -> `ce`, `upgrade_interface` -> `upgrade_pattern_acces`, `upgrade_pattern` -> `upgrade_pattern_encoding`, and added `pattern_access/` + `pattern_encoding/` prefixes).
   - Removed unused foreign `ae2`/`curios` extraction from `tools/build_content.py`.
5. **Command syntax & handlers (`mod/src/lib.rs`):**
   - Fixed `ae2wtlib filter <kind:word> add/remove <item:word>` -> `<item:id>` (Brigadier `word` rejected `:`).
   - Handled both `CommandArgumentValue::Id` and `CommandArgumentValue::String` for `<item:id>`, and both `Long` and `Integer` for `<singularity:long>`.
   - Added `ae2wtlib filter <kind:word> list`, `ae2wtlib config`, and `ae2wtlib config selector <enabled:boolean>`.
6. **Atlas, attribution, creative tab, and empty-WUT feedback:**
   - Generated `mod/assets/minecraft/atlases/blocks.json` listing all 5 `ae2wtlib:item/*` sprites.
   - Copied `NOTICE` into `mod/NOTICE` so attribution ships inside `.hmod`.
   - Added `Hooks::build_creative_mode_tab_contents` populating `minecraft:tools_and_utilities`.
   - Added empty-WUT action bar message (`"This terminal does not contain any other terminals"`) matching `ItemWUT.use`.
   - Removed `OnceLock` + `Box::leak` item-id cache in `mod/src/game.rs` to eliminate leaking and cross-test `FakeHost` registry pollution.
   - Enabled `ae2:wireless_crafting_terminal` lookup in `CombineKind`/`UpgradeKind` when `ae2` is loaded.

## Verification Runs

### `bash ports/ae2wtlib/check.sh` — PASS (exit 0, 0 warnings)

1. **Pure-Rust logic tests (`tests/logic`):** **14 passed, 0 failed**
   - All 12 original tests plus `charge_rate_upgrade_slots_and_merge_energy_match_upstream` and `filter_formatting_validation_and_non_quantum_link_status`.
2. **Horizon SDK / `FakeHost` tests (`mod`):** **10 passed, 0 failed**
   - All 6 original tests (with `decodes_all_extracted_and_optional_wut_recipes` covering both `mod/data/` and `optional_data`) plus `commands_use_id_kind_and_config_selector_works`, `arg_id_string_handles_both_id_and_string_variants`, `data_pack_files_gate_on_ae2_presence`, and `decode_combine_accepts_object_ingredient_form`.
3. **Content build (`tools/build_content.py`):**
   - `data={'copied': 22, 'skipped_cond': 0, 'skipped_recipe_type': 0, 'invalid_json': 0}`
   - `assets=30`, `item_defs=5`, `atlas_sprites=5`, `api_lang_merged=25`
   - `recipes={'shaped': 4, 'shapeless': 1, 'combine': 3, 'upgrade': 3, 'other': 0}`
   - `gated={recipes:8, advancements:7}`
4. **Texture audit (`scaffold/texture_audit.py ae2wtlib`):**
   - `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`
5. **Archive checks:**
   - Verified `NOTICE`, `assets/minecraft/atlases/blocks.json`, all 5 `items/*.json`, `models/item/*.json`, and `textures/item/*.png` are present inside `dist/ae2wtlib.hmod`, zero foreign namespaces leaked, and all static + optional advancements validate cleanly with MC 26.4.1 schema and matching recipe IDs.

## Live Headless Spec (`tests/headless_spec.json`)

Pending wave-level verification by `@verifier`. Spec exercises:
- `/give @p ae2wtlib:wireless_universal_terminal`, `ae2wtlib:quantum_bridge_card`, `ae2wtlib:magnet_card`
- `/ae2wtlib status`
- `/ae2wtlib upgrade quantum`
- `/ae2wtlib link 123456`
- `/ae2wtlib filter pickup add minecraft:diamond` + `/ae2wtlib filter pickup list`
- `/ae2wtlib restock`, `/ae2wtlib pickblock`
- `/ae2wtlib config range 24`, `/ae2wtlib config selector true`, `/ae2wtlib config`
- `forbidden_log_patterns`: `failed to load mod.*ae2wtlib`, `panicked at.*ae2wtlib`, `a native mod's command was left out.*ae2wtlib`, `invalid data file.*ae2wtlib`

## Known Gaps (Horizon `0342a42` / Ecosystem)

- **Upstream `ae2` not yet ported:** Live `MEStorage`/`IGrid` insertion (`PICKUP_ME`), `Locatables.quantumNetworkBridges()`, `ae2:wireless_crafting_terminal`, the 8 AE2-dependent recipes/7 advancements (gated in `optional_data.rs`), and AE2-backed terminal GUIs (`WCTScreen`, `WETScreen`, `WATScreen`, `MagnetScreen`, `TrashScreen`, `WirelessTerminalSettingsScreen`).
- **Curios API:** Not available in Horizon `0342a42`; terminals are discovered from hotbar (priority), offhand, and main inventory.
- **Mixins / Client HUD:** `AEItemsMixin`, `ServerPlayerGameModeMixin`, `ServerPlayerMixin`, `GuiMixin`, `MinecraftMixin` cannot be injected directly; pick-block, restock, cycling, filter editing, and magnet toggling are exposed via `/ae2wtlib` commands and sneak+right-click item actions.
- **Creative tab:** Items are placed into `minecraft:tools_and_utilities` rather than a dedicated `ae2wtlib` creative tab.
