# Testing Report: Productive Bees (`productivebees`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR` (zero upstream textures, models, sounds, or lang files copied)
- **Target:** Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC `26.4.1`, Mixins `4b21053b491513f3991272cca1898e39889de06c`)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/productivebees.hmod` (41,009 bytes, SHA-256 `f843278778a7860a8c91712c46d5ca4c09dbc5cf72f4440761408ba94ec695e9`, portable)

## Automated Checks (`bash ports/productivebees/check.sh`)

1. **Pure-Rust Logic Tests (`tests/logic/`)**: **11 passed, 0 failed** (0 warnings)
   - `mod_id_and_declared_catalogs_valid`
   - `bee_catalog_lookup_and_nests`
   - `genetics_work_conditions_and_breeding`
   - `gene_sample_combine_and_apply`
   - `hive_upgrade_math_matches_productive_bees`
   - `hive_cycle_and_dragon_egg_hive`
   - `centrifuge_and_upgrades`
   - `incubator_breeding_chamber_and_generator`
   - `bee_bomb_and_catcher_radius`
   - `centrifuge_and_breeding_recipe_lookups`
   - `command_formatters_and_classifiers`
2. **Horizon SDK / FakeHost Tests (`mod/`)**: **5 passed, 0 failed** (0 warnings)
   - `registers_cleanly_on_fake_host`
   - `commands_registered_with_typed_placeholders`
   - `command_info_and_bee_lookup_execute`
   - `world_state_hive_and_machine_lifecycle`
   - `declared_blocks_and_items_unique_and_valid`
3. **Content Verification (`tools/build_content.py`)**:
   - Verified 0 upstream files in `mod/assets/` (`ARR_USE_JAR` compliant).
   - Verified `namespaces = []` in `mod/horizon-mod.toml` (mod id owns `productivebees`; zero foreign compat namespaces declared).
4. **Package Build & Check (`cargo-horizon-mod build` + `check`)**:
   - Passed with exit code 0; native library `libproductivebees.so` compiled cleanly against pinned SDK `0342a42`.

## Headless Live Verification

- Spec prepared in [`tests/headless_spec.json`](tests/headless_spec.json) covering:
  - `/productivebees info`
  - `/productivebees bee info productivebees:diamond`
  - `/productivebees hive calc 2 4`
  - `/productivebees recipe centrifuge productivebees:honeycomb_iron`
  - `/productivebees recipe breed productivebees:ender productivebees:lapis`
  - `give @p productivebees:bee_cage 1`
  - `setblock 0 64 0 productivebees:advanced_oak_beehive`
  - `/productivebees stats`
- Wave-level `horizon-launcher native-build` & headless run are **pending** (delegated to orchestrator per swarm rules).

## Optional Local Jar Layer (`ARR_USE_JAR`)

Because `productivebees-1.21.1-13.14.0.jar` (SHA-512 `5fe344537e3c145dc422ed720027c2f3e70dfcbdf2e692f739a71af712c1339912b18851a291ad0ea81b54d5749138370d855c275027ee8ee31906b1158135f3`) is not indexed on Modrinth, `[[jar]]` is omitted from `mod/horizon-mod.toml` so `cargo-horizon-mod check` passes cleanly without a network lookup error. Players who own the jar locally can wire client-only assets with:

```sh
cargo-horizon-mod horizon-mod use-jar /path/to/productivebees-1.21.1-13.14.0.jar --take assets/productivebees
```
