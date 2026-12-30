# Testing Summary: Macaw's Windows (`mcwwindows`)

- **Port ID:** `mcwwindows`
- **Mode:** `native` (`api = "0.2"`, pinned Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)
- **Asset Policy:** `ARR_USE_JAR`
- **Status:** `check_passed` (`parity_pct`: `95`)
- **Declared Blocks / Items:** `310` blocks, `315` items (`5` standalone, `170` wooden fuel blocks at `300` ticks)
- **Output `.hmod`:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/mcwwindows.hmod`
  - Size: `516,557` bytes (`1,298` entries)
  - SHA-256: `8327a9b18ffd033cbb5b43b361cb9e7659e36b0c9729ffff2509a0fdcb6c1c03`
  - External jar layer: `mcwwindows 2.4.2` (`7628aa390a68…`, verified, `take = ["assets/mcwwindows", "data/mcwwindows/tags", "data/minecraft/tags"]`)
  - Nightly compatibility: `portable`

## Deep Audit Fixes Applied (vs `mcw-mcwwindows-2.4.2-mc1.21.1neoforge.jar` bytecode)
1. **MC 26.4.1 Loot Tables (310/310, fixing 34 silk-touch tables):** Converted all 34 silk-touch tables (`16 *_mosaic_glass`, `16 *_mosaic_glass_pane`, `one_way_glass`, `one_way_glass_pane`) from 1.21.1 (`bonus_rolls: 0.0`, float `rolls: 1.0`, plural `conditions: [match_tool]`) to MC 26.4.1 (`condition: "minecraft:tool/can_silk_touch"`, int `rolls: 1`, no `bonus_rolls`). Emitted all 310 tables under `mod/data/mcwwindows/loot_table/blocks/` and removed `data/mcwwindows/loot_table` from `[[jar]].take`.
2. **MC 26.4.1 Advancements (32/32):** Converted all 32 recipe advancements from 1.21.1 (`items: ["minecraft:..."]`, singular `"recipe"`) to MC 26.4.1 (`items: "minecraft:..."`, plural `"recipes"`). Emitted under `mod/data/mcwwindows/advancement/` and removed `data/mcwwindows/advancement` from `[[jar]].take`.
3. **Placement Facing Parity (7 block families fixed):** Verified every `getStateForPlacement` via `javap`:
   - `BlindsPart`, `GothicWindowPart`, `CurtainRod` (`OppositeFacingPart`): `.opposite()`
   - `ShutterPart`, `CurtainPart`, `ParapetPart`: `.clockwise()`
   - `ArrowSillPart` (inherits `WindowBase`), `OneWayGlass` (`CounterClockwiseFacingPart`): `.counter_clockwise()`
   - `WindowBarredPart`, `WindowPanePart`, `ConnectedWindowPart`, `OneWayPane` (`HorizontalFacingPart`): `player_look`
4. **`WindowBarred` & `Window` Open Collision Shapes (129 blocks):** Added `collision_shapes` keyed by `["facing", "windowstate"]` so `open_left` / `open_right` windows have empty `[]` collision (walk/shoot through), while `closed` / `locked` match their pane hitbox.
5. **`ShutterHinge::compute`:** Removed fabricated `solid_ccw`/`solid_cw` branch not present in `Shutter.getHinge()` bytecode; matches player look `step_xz` + click `(dx, dz)` exactly.
6. **`Parapet` Shapes:** Fixed swapped `north` (`[0, 12, 0, 7, 16, 16]`) and `east` (`[0, 12, 0, 16, 16, 7]`) boxes to match `Parapet.class`.
7. **`GothicWindow` Shapes:** Updated from thin 2px window pane to Gothic's 10px thick frame (`[0, 0, 3, 16, 16, 13]` / `[3, 0, 0, 13, 16, 16]`, clamped to `[0..16]`).
8. **`Blinds` Default State:** Updated `default_state.part` from `"top"` to `"bottom"` matching `Blinds.<init>`.

## Verification Results

### 1. Pure-Rust Logic Tests (`tests/logic/`)
- Command: `cargo test --offline`
- Result: **10 passed, 0 failed** (0 warnings)
- Covers: `mod_id_and_sounds_valid`, `interaction_pitch_range`, `facing_yaw_and_rotations`, `vertical_part_rules_match_bytecode`, `window_state_hinge_and_lock`, `connected_window_all_16_states_and_cycle`, `placement_facing_rules_match_bytecode`, `blinds_shutter_curtain_parapet_rules` (incl. 4-facing `ShutterHinge` & bidirectional 13-state `TiedEnum`), `neighbor_propagation_shapes`, `catalog_counts_and_kinds_match_jar` (310 unique blocks, 5 unique standalone items, 170 fuel blocks, all 14 `BlockKind` counts, exhaustive 16-state `ConnectionStatus` bijection).

### 2. FakeHost SDK Tests (`mod/`)
- Command: `cargo test --offline`
- Result: **3 passed, 0 failed** (0 warnings; `features = ["testing"]` in `[dev-dependencies]` only)
- Covers: `registers_all_blocks_items_and_command_on_fake_host`, `run_mod_command_handles_info_and_ignores_others`, `tooltip_parts_define_upstream_keys_and_fallbacks`.

### 3. Static Texture & `.hmod` Integrity Audit
- `python3 scaffold/texture_audit.py mcwwindows`:
  `tex=100% ok=True blk=310/310 itm=315/315 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`
- `.hmod` zipfile audit: `1,298` entries, `0` `.png`/`.ogg`/`.wav`/`.lang`/`.mcmeta` leaks, `0` `textures/`/`models/`/`blockstates/`/`lang/`/`sounds/` dirs, `1` `[[jar]]` entry, `0` foreign namespaces, `317/317` recipes valid 26.4.1 (0 `{"item":`, 0 `#c:`), `310/310` loot tables valid 26.4.1 (`34` `minecraft:tool/can_silk_touch`), `32/32` advancements valid 26.4.1, `129/129` openable windows with empty open collision, `0` blockstate property mismatches across all 310 blocks.

### 4. Pack & Check (`cargo-horizon-mod`)
- `bash ports/mcwwindows/check.sh`: **EXIT 0** (`jar mcwwindows 2.4.2 (7628aa390a68): verified`, `Nightly compatibility: portable`, `dist/mcwwindows.hmod` synced).

### 5. Live Headless Verification
- Status: `pending_reverify` (previous baseline spec passed; expanded 44-step `tests/headless_spec.json` ready for `@verifier` `wave_verify.py` + `visual_block_check.py`).
- Spec covers: `/mcwwindows info` exact count message, `give` for all 5 standalone items (`hammer`, `key`, `window_base`, `window_half_bar_base`, `window_centre_bar_base`), open-air `y=100` `setblock` + `assert_block` across all 13 non-identical families (`oak_window`, `oak_pane_window`, `oak_four_window`, `oak_blinds`, `iron_shutter`, `white_curtain`, `oak_curtain_rod`, `stone_brick_arrow_slit`, `stone_brick_gothic`, `white_mosaic_glass`, `white_mosaic_glass_pane`, `one_way_glass`, `oak_plank_parapet`), `loot give @p mine` on `oak_blinds`, `iron_shutter`, and silk-touch `white_mosaic_glass`, plus forbidden log patterns (`failed to load mod.*mcwwindows`, `panicked at.*mcwwindows`, `rejected.*mcwwindows`, `mcwwindows.*recipes: invalid ingredient`, `mod mcwwindows: invalid data file`, `using the missing texture for mcwwindows:`).

## Known Gaps (Horizon `0342a42` API / Scope)
1. **Blinds dynamic light blocking:** `Blinds.getLightBlock()` returns `15` when closed and `0` when open/raised; Horizon 0.2 occlusion is static per block.
2. **One-way glass asymmetric face culling:** symmetric Horizon 0.2 flags.
3. **Parapet modded flower-pot tags:** checks vanilla `minecraft:flower_pot` / `minecraft:potted_*` IDs (no `&str -> BlockKey` lookup for `block_in_tag` in `0342a42`).
4. **Interaction sound pitch jitter:** fixed midpoint `0.85` instead of per-click random `0.8..0.9`.
5. **Creative tabs:** single combined tab (`mcwwindows:mcwwindows`, all 315 items).
6. **GothicWindow hitbox clamp:** clamped from upstream `[-1..17]` px to `[0..16]` px.
7. **External jar dependency (`ARR_USE_JAR`):** requires `mcw-mcwwindows-2.4.2-mc1.21.1neoforge.jar` in `<game home>/jars/`.
