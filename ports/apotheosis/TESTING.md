# Testing Report: Apotheosis (`apotheosis`)

- **Mode:** `native` (`api = "0.2"`, Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)
- **Asset policy:** `ARR_USE_JAR` (0 upstream assets inside `mod/assets/` or `.hmod`; client-only `[[jar]]` referencing `Apotheosis-1.21.1-8.9.0.jar` with `take = ["assets/apotheosis"]` verified by `cargo-horizon-mod`)
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/apotheosis.hmod` (57,721 bytes, SHA-256 `de5544525a2f0a3fed320c2d5add5259eedbfc2e4c39c74eb0821662ee6003fa`, portable)

## Verification Results

### 1. Pure-Rust Logic Tests (`tests/logic/`)
- Command: `cargo test --offline` via `check.sh`
- Result: **12 passed, 0 failed**
  - `mod_id_and_catalog_ids_valid` (8 blocks, 42 non-block items)
  - `world_tier_ordering_parsing_and_progression`
  - `tier_augments_match_apotheosis_8_9_0`
  - `rarity_weights_colors_and_costs_match_data`
  - `rarity_roll_respects_tier_gating`
  - `purity_weights_and_gem_cutting_costs_exact`
  - `loot_category_classification`
  - `roll_affix_item_is_deterministic_and_unique_affixes`
  - `gem_catalog_contains_all_23_and_unique_socketing_enforced`
  - `sigils_supremacy_enhancement_and_salvaging`
  - `combat_math_and_invaders`
  - `spawner_runes_and_commands_parse`

### 2. Horizon SDK / FakeHost Tests (`mod/`)
- Command: `cargo test --offline` via `check.sh` (`features = ["testing"]` strictly in `[dev-dependencies]`)
- Result: **5 passed, 0 failed**
  - `registers_cleanly_on_fake_host`
  - `player_command_tier_info_and_help_on_fake_host`
  - `affix_and_gem_component_round_trip` (using `FakeRegistries::resolve_items`)
  - `living_damage_pre_reduces_invader_damage`
  - `server_tick_increments_counter`

### 3. Content Build (`tools/build_content.py`)
- Blocks: 8 (`data/apotheosis/horizon/block/*.json`, all `"sounds"` are real vanilla block IDs)
- Items: 42 (`data/apotheosis/horizon/item/*.json`)
- Block loot tables: 7 (`data/apotheosis/loot_table/blocks/*.json`)
- Normalized 26.4.1 crafting recipes: 13 (131 cross-mod/conditional/custom-type recipes skipped cleanly; 12 custom recipe types registered as raw serializers)
- Copied upstream assets: **0**
- Namespaces in `.hmod`: `["apotheosis"]` only (no shared compat namespaces)

### 4. Pack & Check (`cargo-horizon-mod`)
- `cargo-horizon-mod horizon-mod build` -> `libapotheosis.so` + `apotheosis.hmod` (portable)
- `cargo-horizon-mod horizon-mod check` -> PASS, `jar apotheosis 8.9.0 (b3022bc31f4e): verified`

### 5. Headless Live Test (`tests/headless_spec.json`)
- Spec updated with real live assertions: `/apoth info`, `/apoth tier frontier`, `/apoth gem list`, `give @p apotheosis:godforged_pearl 1`, `/apoth gem give core/ballast flawless`, `setblock 0 65 0 apotheosis:reforging_table`.
- Status: **`pending_wave_native_build`** (orchestrator executes wave-level `horizon-launcher native-build` to avoid colliding on `atm10a-test`).
