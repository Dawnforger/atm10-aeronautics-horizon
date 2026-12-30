# Testing: Polymorph (`polymorph`)

- **Horizon target:** `nightly-2026-12-25-0342a42` (`0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC 26.4.1)
- **Mixins rev:** `4b21053b491513f3991272cca1898e39889de06c`
- **Source jar:** `polymorph-neoforge-1.1.0+1.21.1.jar` (LGPL-3.0-or-later, `PERMISSIVE_EXTRACT`)
- **Declared blocks:** `0` (`0` declared items, `0` data files, `22` assets)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/polymorph.hmod` (48,730 bytes, 30 entries, SHA-256 `4923b29dc78d1d5915afde5dc6120e417aedcb03db1e2f4ff8f4a0607a9913f6`)
- **Nightly compatibility:** `portable`

## Deep Audit Fixes vs Upstream `polymorph-neoforge-1.1.0+1.21.1.jar`

1. **`NOTICE` attribution bundled in `.hmod`:** Copied `NOTICE` into `mod/NOTICE` so `cargo-horizon-mod horizon-mod build` packages `NOTICE` at the root of `dist/polymorph.hmod` (`PERMISSIVE_EXTRACT` / LGPL-3.0-or-later compliance).
2. **`SmithingTransform` component preservation & deterministic ordering (`game.rs`):** Added `apply_smithing_template_components` copying `damage_component()` + `base_stack.components()` and applying `RecipeTemplate::components` patches (`!component` removals included). Sorted `server_matching_smithing` matches via `RecipePair::cmp_upstream` so server default ordering matches client display order.
3. **Full deterministic component summaries (`game.rs`, `rules.rs`):** Upgraded `format_stack_components` (used by `stack_key_cached`, `stack_key_with_host`, and `client_matching_pairs`) from damage-only to `damage_component()` + sorted `BTreeMap` `components().as_nbt()`, and extended `smithing_signature` to include component summaries.
4. **Crafter priority aligned with upstream `CrafterRecipeData` (`rules.rs`):** Persistent crafter block choices now take precedence over a player's personal crafting-table choice in `resolve_crafting_choice`.
5. **Server-only sync queuing in `crafting_recipe_choice` (`lib.rs`):** `event.choice` is still computed identically on both sides, while `player_active` updates and `queue_sync` run only on `LoopSide::Server` to prevent client prediction threads from mutating/queuing server state.
6. **Menu-scoped client highlight isolation (`lib.rs`):** Added `ClientOverlayState::{block_selected, smithing_selected, active_kind}` with `apply_highlight` / `selected_for` so selections never leak across crafting, furnace/crafter, and smithing screens; `screen_closing` clears `active_kind` and `last_menu_key`.
7. **Command `<recipe:id>` parsing & payload validation (`lib.rs`, `rules.rs`):** Shared `recipe_id_from_arg` accepts both `CommandArgumentValue::Id` and `CommandArgumentValue::String` (Horizon 0342a42) and validates `is_valid_id` for both `/polymorph select` and `/polymorph block select`. `SelectPlayerPayload::decode` now rejects empty signatures.

## Verification Run (`bash ports/polymorph/check.sh`)

1. **Logic unit tests (`tests/logic`):** **16/16 passed** (0 warnings)
   - `validates_ids_and_splits_namespaces`
   - `recipe_pair_sorting_puts_modded_before_minecraft_and_dedups`
   - `recipe_pair_sorting_distinguishes_components`
   - `grid_signature_ignores_stack_counts_for_sticky_selection`
   - `recipe_cache_lru_move_to_front_eviction_and_generation_reset`
   - `selection_store_priority_and_block_persistence_roundtrip`
   - `conflict_scanner_detects_crafting_smelting_smithing_and_skips_special`
   - `conflict_scanner_covers_blasting_smoking_shapeless_vs_shaped_and_empty`
   - `widget_layout_matches_upstream_offsets_and_clamps_to_screen`
   - `widget_layout_right_edge_clamping_and_sync_bounds`
   - `menu_kind_classification`
   - `menu_kind_covers_all_supported_menus_and_recipe_types`
   - `payload_codecs_roundtrip_and_reject_malformed`
   - `smithing_signature_distinguishes_components_and_empty_slots`
   - `recipe_set_signature_is_order_independent_and_deduplicated`
   - `block_choices_tsv_handles_comments_blanks_and_negative_coords`
2. **FakeHost SDK tests (`mod/`):** **11/11 passed** (0 warnings)
   - `registers_cleanly_on_fake_host`
   - `command_status_and_block_select_roundtrip`
   - `command_select_list_and_clear_via_player`
   - `recipe_id_arg_accepts_id_and_string_and_rejects_invalid`
   - `crafting_recipe_choice_selects_stored_recipe`
   - `client_crafting_recipe_choice_does_not_queue_server_sync`
   - `crafter_block_choice_overrides_player_choice_in_hook`
   - `client_overlay_isolates_selections_across_menu_kinds`
   - `prepare_item_craft_result_clear_removes_active_and_queues_empty_sync`
   - `list_command_reports_active_conflicts_and_player_clear_resets`
   - `payload_handlers_and_client_overlay_state_update`
3. **Content build (`tools/build_content.py`):** **OK**
   - `data={'copied': 0, 'skipped_cond': 0, 'skipped_recipe_type': 0, 'invalid_json': 0}`
   - `assets=22` (`16` lang files + `6` GUI sprite PNGs under `assets/polymorph/`, `en_us.json` has all 3 upstream keys)
4. **Texture audit (`scaffold/texture_audit.py polymorph`):** **OK**
   - `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`
5. **Pack & check (`.hmod` + native `.so`):** **OK**
   - `cargo-horizon-mod horizon-mod build` built `polymorph.hmod` and `libpolymorph.so`
   - `cargo-horizon-mod horizon-mod check` passed (`portable`)
   - Verified `NOTICE` present inside `dist/polymorph.hmod`, `features = ["testing"]` in `[dev-dependencies]` only, zero foreign namespaces.

## Headless Live Verification

- `tests/headless_spec.json` expanded to cover all 7 `/polymorph` commands:
  - `polymorph status` (initial, after `block select`, after `select`, after `clear`)
  - `polymorph conflicts`
  - `polymorph block select 0 64 0 minecraft:iron_ingot_from_smelting_iron_ore`
  - `polymorph block clear 0 64 0` (set + absent)
  - `polymorph list`
  - `polymorph select minecraft:oak_planks`
  - `polymorph clear`
- Forbidden log patterns cover `failed to load mod.*polymorph`, `panicked at.*polymorph`, `mod polymorph:.*invalid data file`, `mod polymorph:.*recipes: invalid ingredient`, and `using the missing texture for polymorph:`.
- Prior wave run (`tests/headless_result.json`) passed (`ok: true`, `Found 3 potential conflicts`); updated spec awaits `@verifier` re-verification.

## Known API / Parity Gaps

- No Java Mixin integrations for third-party recipe viewers/benches (JEI/EMI/REI/FastBench) or Java `PolymorphApi` plugin registry. Horizon's native `crafting_recipe_choice` hook handles vanilla and Horizon mod crafting menus.
- `CraftingRecipeChoiceEvent` and `ClientHost::screen_pos()` do not expose a dimension id, so persistent block keys originating from those hooks default to `minecraft:overworld`.
- Furnace/blast furnace/smoker live preview slot before cook finish has no dedicated Horizon hook; persisted choices apply on completion via `prepare_block_craft`.
- `SmithingTrim` substitution is not performed on the server (no trim-application helper exposed in SDK 0342a42), so `server_matching_smithing` handles `SmithingTransform` only and leaves trimmed results intact; client trim preview uses the base stack icon.
- `/polymorph conflicts` executes synchronously inside the command handler instead of Java's `CompletableFuture.runAsync`.
