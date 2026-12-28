# Testing: Polymorph (`polymorph`)

- **Horizon target:** `nightly-2026-12-25-0342a42` (`0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC 26.4.1)
- **Mixins rev:** `4b21053b491513f3991272cca1898e39889de06c`
- **Source jar:** `polymorph-neoforge-1.1.0+1.21.1.jar` (LGPL-3.0-or-later, `PERMISSIVE_EXTRACT`)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/polymorph.hmod` (45,714 bytes, SHA-256 `65f31fec2d8ba1aec9a56983087a420319a770c2957f113054ef3c946a27262e`)
- **Nightly compatibility:** `portable`

## Verification Run (`bash ports/polymorph/check.sh`)

1. **Logic unit tests (`tests/logic`):** **10/10 passed** (0 warnings)
   - `validates_ids_and_splits_namespaces`
   - `recipe_pair_sorting_puts_modded_before_minecraft_and_dedups`
   - `recipe_pair_sorting_distinguishes_components`
   - `grid_signature_ignores_stack_counts_for_sticky_selection`
   - `recipe_cache_lru_move_to_front_eviction_and_generation_reset`
   - `selection_store_priority_and_block_persistence_roundtrip`
   - `conflict_scanner_detects_crafting_smelting_smithing_and_skips_special`
   - `widget_layout_matches_upstream_offsets_and_clamps_to_screen`
   - `menu_kind_classification`
   - `payload_codecs_roundtrip_and_reject_malformed`
2. **FakeHost SDK tests (`mod/`):** **4/4 passed** (0 warnings)
   - `registers_cleanly_on_fake_host` (verifies all 7 `/polymorph` command usages registered)
   - `command_status_and_block_select_roundtrip` (tests `status`, `block select`, `block clear`)
   - `crafting_recipe_choice_selects_stored_recipe` (verifies `dispatch_crafting_recipe_choice` picks stored recipe and `player_logged_out` resets to default `0`)
   - `payload_handlers_and_client_overlay_state_update` (verifies `SyncRecipesPayload` codec and overlay state transitions)
3. **Content build (`tools/build_content.py`):** **OK**
   - Extracted 22 upstream assets (`16` lang files + `6` GUI sprite PNGs under `assets/polymorph/`)
   - Copied `UPSTREAM-LICENSE`, `UPSTREAM-COPYING`, `UPSTREAM-COPYING.LESSER`
   - `data={'copied': 0, 'skipped_cond': 0, 'skipped_recipe_type': 0, 'invalid_json': 0}` (source jar has no `data/` files)
4. **Pack & check (`.hmod` + native `.so`):** **OK**
   - `cargo-horizon-mod horizon-mod build` built `polymorph.hmod` and `libpolymorph.so`
   - `cargo-horizon-mod horizon-mod check` passed (`portable`)

## Headless Live Verification

- `tests/headless_spec.json` checks live execution of:
  - `polymorph status`
  - `polymorph conflicts`
  - `polymorph block select 0 64 0 minecraft:iron_ingot_from_smelting_iron_ore`
  - `polymorph block clear 0 64 0`
- Status: **pending orchestrator wave-level `horizon-launcher native-build`** (not run inside worker per instructions).

## Known API / Parity Gaps

- No Java Mixin integrations for third-party recipe viewers/benches (JEI/EMI/REI/FastBench) or Java `PolymorphApi` plugin registry. Horizon's native `crafting_recipe_choice` hook handles vanilla and Horizon mod crafting menus.
- `CraftingRecipeChoiceEvent` and `ClientHost::screen_pos()` do not expose a dimension id, so persistent block keys originating from those hooks default to `minecraft:overworld`.
- Furnace/blast furnace/smoker live preview slot before cook finish has no dedicated Horizon hook; persisted choices apply on completion via `prepare_block_craft`.
- `SmithingTransform` replacement in `prepare_smithing_result` builds a fresh `ItemStack` without copying base components/enchantments; `SmithingTrim` conflict preview uses the base stack icon.
- `/polymorph conflicts` executes synchronously inside the command handler instead of Java's `CompletableFuture.runAsync`.
