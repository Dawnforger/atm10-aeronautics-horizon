# Testing Log: Entangled (`entangled`)

- **Port Mode:** `native` (`horizon-mod-api` 0.2, Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC 26.4.1)
- **Asset Policy:** `ARR_USE_JAR` (clean-room Rust code + clean-room Horizon 26.4.1 declarations/recipes; upstream assets & compatible tags/loot layered via `[[jar]]` referencing `entangled-1.3.21-neoforge-mc1.21.jar`)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/entangled.hmod` (35,221 bytes, SHA-256 `f629ef3ee44a817ef6d1a634ddfd94debb3c3763b0e6a433db34a3cb8360a73c`, `Nightly compatibility: portable`)

## Verification Run (`bash ports/entangled/check.sh`)

1. **Pure-Rust Logic Tests (`tests/logic/`):** **12 passed, 0 failed** (0 warnings)
   - `constants_match_upstream_entangled`
   - `config_defaults_and_range_validation`
   - `config_tooltips_cover_all_four_modes`
   - `block_visual_state_transitions`
   - `can_bind_to_checks_dimension_self_and_distance`
   - `blacklist_and_whitelist_validity_semantics`
   - `api_namespace_filter_excludes_ae2_and_refinedstorage`
   - `redstone_cache_tracks_deltas_and_clamps`
   - `comparator_formulas_match_vanilla`
   - `binding_state_lifecycle_and_tooltips`
   - `binder_target_match_and_tooltip`
   - `call_depth_tracker_caps_at_ten`
2. **Horizon SDK / `FakeHost` Tests (`mod/`):** **10 passed, 0 failed** (0 warnings)
   - `registers_cleanly_on_fake_host`
   - `binding_nbt_round_trips_through_game_helpers`
   - `unbound_nbt_round_trips`
   - `depth_guard_enforces_max_call_depth`
   - `direction_index_mapping_is_bijective`
   - `binder_component_round_trips_on_fake_host`
   - `component_types_hook_registers_both_components`
   - `creative_tab_and_config_command_constants_valid`
   - `block_part_reports_signal_and_analog_from_cached_nbt`
   - `config_commands_mutate_shared_state_on_fake_host`
3. **Content Build (`tools/build_content.py`):** **PASS**
   - Generated clean-room `data/entangled/horizon/block/block.json`, `data/entangled/horizon/item/item.json`, `assets/entangled/items/{block,item}.json`, and 26.4.1 string-ingredient recipes (`block.json`, `item.json`, `entangled_clear_nbt.json`).
   - Wired `[[jar]]` in `mod/horizon-mod.toml` via `cargo-horizon-mod use-jar` with 5 `--take` prefixes (`assets/entangled`, `assets/minecraft/atlases`, `data/entangled/tags`, `data/entangled/loot_table`, `data/minecraft/tags/block/mineable/pickaxe.json`).
4. **Pack & Check (`cargo-horizon-mod build` + `check`):** **PASS**
   - Built native library `libentangled.so` against pinned SDK `0342a42bd827`.
   - `jar entangled 1.3.21 (23c003f4c964): verified`.
   - Audited `.hmod` archive: contains ONLY clean-room Rust sources, declarations, 26.4.1 recipes, item definitions, manifest, and `uses.json` (zero upstream textures/models/sounds/lang files).
   - Verified `features = ["testing"]` is ONLY in `[dev-dependencies]` of `mod/Cargo.toml`.

## Headless Live Verification

- Spec prepared at `tests/headless_spec.json` covering `/entangled info`, giving `entangled:block` and `entangled:item`, placing `minecraft:chest` and `entangled:block`, `/entangled inspect`, `/entangled bind`, `/entangled config max_distance 32`, and `/entangled unbind`.
- Execution deferred to the orchestrator's wave-level `horizon-launcher native-build` (`headless`: `pending_wave_native_build`).

## Known Horizon 0342a42 API Gaps (~80% Parity)

- Client-side `EntangledBlockEntityRenderer` (rotating bound block inside frame), `EntangledBlockItemRenderer`, and target highlight overlay are not ported.
- Arbitrary third-party custom `BlockCapability` types cannot be dynamically proxied without an untyped capability hook; all 4 built-in capabilities (`ITEMS`, `FLUIDS`, `ENERGY`, `ENERGY_LONG`) are proxied with full transactional fidelity and recursion depth guard (`10`).
- `LevelHost` has no `level_analog_output(pos)` query in Horizon 0342a42, so analog comparator output is computed from `ITEMS`/`FLUIDS`/`ENERGY_LONG` capabilities rather than arbitrary non-storage vanilla blocks.
- Runtime config is in-memory only (not persisted to TOML).
- Optional Jade/WAILA/TheOneProbe plugins are omitted (replaced by `/entangled inspect` and tooltips).
- Upstream NeoForge mixins (`BlockCapabilityMixin`, `CapabilityHooksMixin`, `RegisterCapabilitiesEventMixin`) are unnecessary in Horizon.
