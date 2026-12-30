# Testing — Functional Storage Create & Aero

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (14/14, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (7/7, 0 warnings) |
| 3 | Content extraction (`tools/build_content.py`) | Content | PASS (1 data file: `data/c/tags/block/relocation_not_supported.json` verbatim 1,639 B with all 44 NeoForge `"remove"` entries; 0 assets; `mod/NOTICE` synced) |
| 4 | Texture audit (`scaffold/texture_audit.py`) | Assets | PASS (`tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (`portable`, 22,568 bytes, SHA-256 `d5ad494a52c9d2276b7cfc8516e642b7f3ecfe19a38ecadf0708216ac74601bf`, `NOTICE` + 44-entry remove tag verified in zip) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending_reverify (expanded 18-step spec in `tests/headless_spec.json` covers `fsca status`, `list`, `check` [oak_4, fluid_2, ender_drawer, chest], `sim_slot`, `sim_fluid`, `hit` [hit+miss]) |

## Deep Bytecode Audit Fixes (all 17 classes via `javap -c -p`)
- **Restored `data/c/tags/block/relocation_not_supported.json`:** Was truncated to 39 B (`{"replace": false, "values": []}`); re-extracted verbatim from upstream jar (1,639 B, exact 44-block NeoForge `"remove"` list; Horizon `tag_layers.rs` natively folds `"remove"` and never fails on missing removal targets). Added regression test asserting all 44 entries are present on disk.
- **Bundled `NOTICE` inside `.hmod`:** Added `mod/NOTICE` and updated `tools/build_content.py` to sync `NOTICE` -> `mod/NOTICE` (verified in zip: `249 NOTICE`).
- **`MountedDrawerStorage::stack_in_slot`:** Fixed creative mode to return `i32::MAX` regardless of internal stored amount (matching upstream `getStackInSlot`).
- **`MountedDrawerStorage::insert`:** Fixed exact upstream control flow — empty/denylist reject, void-slot or creative `is_void_valid` discard (returning empty without dirtying), physical/`matches_slot` guard, then `insert_compacting` / `insert_big` (including creative empty-slot insert delegating to `insert_big`).
- **`MountedDrawerStorage::set_stack_in_slot`:** Fixed to guard non-empty writes with `matches_slot`, clamp big mode with `big_slot_limit` (even in creative), and always mark `dirty = true` on physical slots.
- **`MountedFluidDrawerStorage::fluid_in_tank`:** Fixed creative mode to return `i32::MAX` for non-empty tanks regardless of internal `amounts[tank]` (e.g. `1`).
- **`MountedFluidDrawerStorage::fill`:** Fixed to match upstream two-pass single-tank fill (pass 1: first matching non-empty tank; pass 2: first valid empty tank; returns immediately from that single tank instead of spilling across tanks).
- **`MountedFluidDrawerStorage::drain_matching` & `drain_amount`:** Fixed to return `drain_tank` on the first matching / non-empty tank immediately (including locked amount=0 tanks).
- **Added read-only inspection getters:** `MountedDrawerStorage::stored_amount`, `MountedFluidDrawerStorage::{is_voided, is_locked, is_creative, capacity, stored_amount, filter_in_tank}`.
- **Added `fsca sim_fluid <capacity:integer> <fill:integer>`:** Exercises two-pass single-tank fluid drawer fill live via command.

## Verified Mechanics
- Exact 44-block `c:relocation_not_supported` NeoForge `"remove"` list verified on disk and inside `.hmod`.
- `MountedDrawerStorage` (Big & Compacting modes): `big_slot_limit`, `compacting_total_capacity` (`576 * mult` for 2-tier, `5184 * mult` for 3-tier), `compacting_needed` clamping, creative `i32::MAX` view / void-on-existing / `extractBig` clamp, virtual void slot & overflow voiding, locked filters, component-sensitive matching, denylist rejection, unlocked clear-on-zero, `set_stack_in_slot` `matches_slot` guard, dirty sync flag.
- `MountedFluidDrawerStorage`: two-pass single-tank `fill`, `fill_tank`, `drain_tank`, first-match `drain_matching`, first-non-empty `drain_amount`, locked filter matching, denylist rejection, voiding (filled or locked), creative tank `amounts[tank] = 1` internal / `i32::MAX` reported / non-depleting drain, unlocked clear-on-zero, dirty sync flag.
- `DrawerHitResolver`: block-local subtraction, `0.01` AABB inflation, 4-quadrant mapping, mismatched pos / miss fallback.
- `closest_highlight_shape`: `1e-8` camera-distance guard, `2.0` ray extension, closest box selection.
- `SableAssemblyTracker`: deterministic insertion-ordered `begin` / `capture` / `finish` coordinate transform restoration.
- `should_apply_sable_compat`: exact conditional gating matching `FunctionalStorageCreateAeroMixinPlugin`.
- Horizon `Hooks`: `register_commands`, `run_mod_command` (`/fsca status|list|check|sim_slot|sim_fluid|hit`), `left_click_block`, `block_highlight`.

## Known API / Ecosystem Gaps
- Create `MountedItemStorageType` / `MountedFluidStorageType` registries are absent in Horizon 0342a42.
- Sable `SubLevel` / `SubLevelAssemblyHelper` / `BlockSubLevelAssemblyListener` APIs and Titanium `BasicBlock` / `RayTraceUtils` Mixin targets are absent in Horizon 0342a42.
- Cross-mod wiring into live `functionalstorage` block entities awaits Horizon ports of `functionalstorage`, `create`, and `sable`.
