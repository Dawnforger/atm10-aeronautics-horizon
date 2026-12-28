# Testing Summary: Macaw's Windows (`mcwwindows`)

- **Port ID:** `mcwwindows`
- **Mode:** `native` (`api = "0.2"`, pinned Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)
- **Asset Policy:** `ARR_USE_JAR`
- **Status:** `check_passed` (`parity_pct`: `92`)
- **Output `.hmod`:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/mcwwindows.hmod`
  - Size: `388,622` bytes
  - SHA-256: `cc8f2b19bd45cafc2e76a972b94ac9fa2a9e8426d11ebd9f785afc3a8a2e42fc`
  - External jar layer: `mcwwindows 2.4.2` (`7628aa390a68…`, verified)
  - Nightly compatibility: `portable`

## Verification Results

### 1. Pure-Rust Logic Tests (`tests/logic/`)
- Command: `cargo test --offline`
- Result: **9 passed, 0 failed** (0 warnings)
- Covers:
  - `mod_id_and_sounds_valid`
  - `interaction_pitch_range`
  - `facing_yaw_and_rotations`
  - `vertical_part_rules_match_bytecode`
  - `window_state_hinge_and_lock`
  - `connected_window_all_16_states_and_cycle`
  - `blinds_shutter_curtain_parapet_rules`
  - `neighbor_propagation_shapes`
  - `catalog_counts_and_kinds_match_jar` (310 blocks, 315 items, 170 fuel blocks, exact counts per all 14 Java block families)

### 2. FakeHost SDK Tests (`mod/`)
- Command: `cargo test --offline`
- Result: **2 passed, 0 failed** (0 warnings)
- Covers:
  - `registers_all_blocks_items_and_command_on_fake_host` (`with_mods`, `RegisterCommandsEvent`, command matcher & output message, catalog lookups)
  - `tooltip_parts_define_upstream_keys_and_fallbacks` (Hammer, Key, crafting ingredient keys/fallbacks)

### 3. Content Build (`tools/build_content.py`)
- Extracted exact metadata from `mcw-mcwwindows-2.4.2-mc1.21.1neoforge.jar` via `javap -v`.
- Generated:
  - `310` Horizon 26.4.1 block declarations (`mod/data/mcwwindows/horizon/block/*.json`)
  - `5` standalone item declarations (`mod/data/mcwwindows/horizon/item/*.json`)
  - `1` creative tab (`mod/data/mcwwindows/horizon/creative_tab/mcwwindows.json`) listing all 315 items
  - `317` recipes converted from 1.21.1 `{"item": ...}`/`{"tag": ...}` format to Horizon 26.4.1 flat string ingredients (`mod/data/mcwwindows/recipe/*.json`)
  - `315` minimal 1-line `minecraft:model` pointer JSONs (`mod/assets/mcwwindows/items/*.json`)
  - `mod/src/catalog.rs` pure-Rust registry table
  - `[[jar]]` entry with `take = ["assets/mcwwindows", "data/mcwwindows/loot_table", "data/mcwwindows/tags", "data/mcwwindows/advancement", "data/minecraft/tags"]`
- Verified `dist/mcwwindows.hmod` ARR compliance:
  - `956` entries, `0` `.png`/`.ogg`/`.wav`/`.lang` files, `0` files under `textures/`, `models/`, `blockstates/`, `lang/`, or `sounds`.
  - `0` invalid sound-group names (`sounds` uses real vanilla block IDs on all 310 blocks).
  - `310/310` blockstate property names and value sets verified against the source jar.
  - `170/170` `FuelItemBlock` items carry `minecraft:cooking_fuel` (`burn_time: 300`, `speed_multiplier: 1.0`).

### 4. Pack & Check (`cargo-horizon-mod`)
- `cargo-horizon-mod horizon-mod build`: **OK** (native library built with 0 warnings)
- `cargo-horizon-mod horizon-mod check`: **OK** (`jar mcwwindows 2.4.2: verified`, `Nightly compatibility: portable`)

### 5. Live Headless Verification
- Status: `pending_native_build` (per orchestrator rules, `horizon-launcher native-build` is run at wave level).
- Spec ready: `tests/headless_spec.json` checks `/mcwwindows info`, `give @p mcwwindows:hammer 1`, `give @p mcwwindows:key 1`, and `setblock` / `assert_block` for `oak_pane_window`, `oak_blinds`, and `iron_shutter`.

## Known Gaps (Horizon `0342a42` API / Scope)
1. **Blinds dynamic light blocking:** `Blinds.getLightBlock()` returns `15` when closed and `0` when open/raised; Horizon 0.2 block properties/occlusion are static per block.
2. **One-way glass asymmetric face culling:** `OneWayGlass` / `OneWayPane` use symmetric Horizon `occludes`/`skip_same_block_faces` flags.
3. **Parapet modded flower-pot tags:** checks vanilla `minecraft:flower_pot` / `minecraft:potted_*` IDs because `LevelHost` lacks a `&str -> BlockKey` lookup for `block_in_tag` in `0342a42`.
4. **Interaction sound pitch jitter:** fixed midpoint `0.85` instead of per-click random `0.8..0.9`.
5. **Creative tabs:** consolidated into one tab (`mcwwindows:mcwwindows`, all 315 items).
6. **External jar dependency (`ARR_USE_JAR`):** players must have `mcw-mcwwindows-2.4.2-mc1.21.1neoforge.jar` staged in `<game home>/jars/`.
