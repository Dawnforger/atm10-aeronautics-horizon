# Testing: Rechiseled: Chipped (`rechiseled_chipped`)

- **Mode:** `native` (`api = "0.2"`, `capabilities = ["registries"]`, portable nightly build)
- **Asset policy:** `ARR_USE_JAR` (All Rights Reserved — zero upstream files copied into `mod/` or `.hmod`)
- **External jar layer:** `[[jar]]` in [horizon-mod.toml](mod/horizon-mod.toml) pointing to `rechiseled_chipped-2.0-1.21.1.jar` (`v1.3`, SHA-512 `4cd04802d016...`), `take = ["data/rechiseled_chipped/chiseling_recipes"]` (275 `rechiseled:chiseling` JSON files, 273 unique `minecraft:` bases, 6,865 unique `chipped:` items; upstream `assets/rechiseled_chipped/lang/en_us.json` is empty `{}`).
- **Output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/rechiseled_chipped.hmod` (22,952 bytes, 7 clean-room entries, SHA-256 `81c3f4b2d51f9142fb0ba6a8c4cc91bbb5135ad1af6c78ff228dfe533ce53f00`)

## Automated Checks (`bash check.sh`)

All 4 stages passed with 0 errors and 0 warnings:

1. **Pure-Rust logic tests (`tests/logic/`):** **10/10 passed**
   - Resource id validation, normalization, `rechiseled_location`, and `parse_jar_recipe_id`
   - `ChippedDataRegistry` deduplication + standing/wall torch pair handling (`from_chipped_data`, `group`, `clear`)
   - Zero-dependency `parse_chiseling_recipe_json` (legacy `item` and modern `block`/`connecting_block`/`slab`/`stairs` formats + round-trip serialization + error rejection)
   - `ChiselingIndex` merging (`overwrite: false`), replacement (`overwrite: true`), `can_chisel`, 1:1 `convert`, `filter_available`, and deterministic pagination
   - `ScrollState` thumb metrics and offset clamping on the largest upstream palette (`mud`/`mud_bricks`/`packed_mud`, 79 entries)
   - Upstream jar metric constants
2. **Horizon `FakeHost` SDK tests (`mod/src/lib.rs`):** **4/4 passed**
   - `registers_cleanly_and_pushes_all_commands` (`status`, `lookup <item:item>`, `check <from:item> <to:item>`, `list <page:integer(1,1000)>`)
   - `status_command_reports_feedback_on_fake_host`
   - `lookup_check_and_list_commands_use_indexed_recipes`
   - `unrelated_command_returns_continue`
3. **Content build (`tools/build_content.py`):**
   - Verifies `mod/assets/` and `mod/data/` stay empty (ARR compliance).
   - Idempotently wires the `[[jar]]` layer via `content_converter.stage_use_jar`.
4. **Pack & check (`cargo-horizon-mod horizon-mod build` / `check`):**
   - Built `.hmod` and `librechiseled_chipped.so` for Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` / mixins `4b21053b491513f3991272cca1898e39889de06c`.
   - Verified `jar rechiseled_chipped 1.3 (4cd04802d016): verified`.
   - Nightly compatibility: **portable**.

## ARR Audit

Inspected `dist/rechiseled_chipped.hmod` ZIP contents — contains only:
`Cargo.lock`, `Cargo.toml`, `horizon-mod.toml`, `src/game.rs`, `src/lib.rs`, `src/rules.rs`, `uses.json`.
`mod/assets/` and `mod/data/` are empty. `features = ["testing"]` is present only in `[dev-dependencies]` of `mod/Cargo.toml`.

## Headless Live Verification

- Spec prepared in [tests/headless_spec.json](tests/headless_spec.json): runs `rechiseled_chipped status` and `rechiseled_chipped list 1`, asserts feedback messages, and checks forbidden log patterns (`failed to load mod`, `panicked at`).
- Status: **pending wave-level native build** (not run by worker per swarm protocol).

## Known Gaps

1. Horizon's `host.recipes_of_type` reads `data/<ns>/recipe/*.json` and requires the `rechiseled` namespace owner to register `rechiseled:chiseling`. The 275 upstream JSON files under `data/rechiseled_chipped/chiseling_recipes/` are layered cleanly via `[[jar]]` and parsed dynamically once `rechiseled` publishes them.
2. NeoForge Mixins (`MixinChipped`, `MixinChippedModBlocks`) have no Horizon equivalent; clean-room Rust mirrors their registry and torch-pair semantics in `rules::ChippedDataRegistry`.
3. Upstream `neoforge.mods.toml` mentions adding a scrollbar to Rechiseled, but the 1.21.1 jar (`rechiseled_chipped-2.0-1.21.1.jar`) contains no scrollbar or client screen class/mixin. Clean-room `ScrollState` math is implemented in `rules.rs`, and `screen_mouse_scrolled_pre` only tracks wheel offset without intercepting other screens.
4. Full in-game chiseling between vanilla and `chipped:` blocks requires peer Horizon ports of `chipped` and `rechiseled`.
