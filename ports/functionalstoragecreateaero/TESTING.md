# Testing — Functional Storage Create & Aero

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (12/12) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (6/6) |
| 3 | Content extraction (`tools/build_content.py`) | Content | PASS (1 data file: `data/c/tags/block/relocation_not_supported.json`, 0 assets) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`portable`, 21,297 bytes, SHA-256 `047a1dd9faf0241a505268c7d5add398ab27f14973694e4641f2d15ff73fe352`) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending_native_build (spec in `tests/headless_spec.json` tests `fsca status`, `list`, `check`, `sim_slot`, `hit`) |

## Verified Mechanics
- Exact 44-block `c:relocation_not_supported` removal list extracted verbatim (Horizon 0342a42 `tag_layers.rs` natively supports NeoForge `"remove"` entries and ignores missing removal targets).
- `MountedDrawerStorage` (Big & Compacting modes): `big_slot_limit`, `compacting_total_capacity` (`576 * mult` for 2-tier, `5184 * mult` for 3-tier), `compacting_needed` clamping, creative extract semantics (matching upstream `extractBig` clamp by `amounts[slot]` with no decrement or dirty mark), virtual void slot & overflow voiding, locked filters, component-sensitive matching, denylist rejection, unlocked clear-on-zero, `set_stack_in_slot`, dirty sync flag.
- `MountedFluidDrawerStorage`: multi-tank fill/drain, locked filter matching, denylist rejection, voiding (filled or locked), creative tank amount=1 on initial fill with non-depleting drain, unlocked clear-on-zero, `drain_amount`, dirty sync flag.
- `DrawerHitResolver`: block-local subtraction, `0.01` AABB inflation, 4-quadrant mapping, mismatched pos / miss fallback.
- `closest_highlight_shape`: `1e-8` camera-distance guard, `2.0` ray extension, closest box selection.
- `SableAssemblyTracker`: deterministic insertion-ordered `begin` / `capture` / `finish` coordinate transform restoration.
- `should_apply_sable_compat`: exact conditional gating matching `FunctionalStorageCreateAeroMixinPlugin`.
- Horizon `Hooks`: `register_commands`, `run_mod_command` (`/fsca status|list|check|sim_slot|hit`), `left_click_block`, `block_highlight`.

## Known API / Ecosystem Gaps
- Create `MountedItemStorageType` / `MountedFluidStorageType` registries are absent in Horizon 0342a42.
- Sable `SubLevel` / `SubLevelAssemblyHelper` / `BlockSubLevelAssemblyListener` APIs and Titanium `BasicBlock` / `RayTraceUtils` Mixin targets are absent in Horizon 0342a42.
- Cross-mod wiring into live `functionalstorage` block entities awaits Horizon ports of `functionalstorage`, `create`, and `sable`.
