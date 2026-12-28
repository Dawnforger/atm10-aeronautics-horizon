# Testing — Fuel Goes Here

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS** — 16/16 passed (`0.00s`, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **PASS** — 5/5 passed (`0.00s`, 0 warnings) |
| 3 | Clean-room content build (`tools/build_content.py`) | Content | **PASS** — generated `mod/data/fuelgoeshere/tags/item/forced_fuels.json` (0 ARR assets copied) |
| 4 | `cargo-horizon-mod build` + `check` | Package | **PASS** — `dist/fuelgoeshere.hmod` (18,004 bytes, SHA-256 `4072df98cdcb858d40d2ab4600f113b984ac4569f478c906a01631aa8c2c6eae`, `portable`) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending (awaits orchestrator wave-level `native-build`) |

## What Was Verified

### 1. Pure-Rust rules (`tests/logic/src/lib.rs` → `mod/src/rules.rs`)
- Mod id, command name, and `#fuelgoeshere:forced_fuels` identifier validation.
- Supported menu kinds (`minecraft:furnace`, `minecraft:blast_furnace`, `minecraft:smoker`) vs non-furnace menus.
- Default forced fuels (`minecraft:coal`, `minecraft:charcoal`) vs other fuels and non-fuels.
- Fuel slot routing: empty slot, partial matching stack (exact fit and with remainder), full fuel slot, different/non-stackable stack in slot 1, zero-count existing stack, empty source, zero max stack size, non-fuel, non-forced fuel.
- Iron Furnaces `@Pseudo` guard (`!is_factory && !is_generator`).
- Client `container_mouse_input_pre` interception (shift left/right press, release ignored, middle click ignored, furnace slots 0–2 ignored, occupied cursor deferred to server, non-furnace menus ignored).
- Server `container_click` interception (`window != 0`, `mode == 1`, left/right button, `slot >= 3`).
- Client predicted `PickupLeft` click batch sizing (2 clicks for exact/full fit, 3 clicks when leftover must return to source slot).
- Status command formatting for bound vs fallback tags.

### 2. Horizon SDK `FakeHost` (`mod/src/lib.rs`)
- Clean registration & `/fuelgoeshere` command registration via `register_commands`.
- `/fuelgoeshere` command feedback reports active status and fallback forced fuels (`minecraft:coal`, `minecraft:charcoal`).
- Unrelated commands return `Flow::Continue` without emitting feedback.
- Server `container_click` ignores window 0, non-quick-move clicks, and furnace slots `< 3`.
- Tag resolution falls back to default forced fuels when `#fuelgoeshere:forced_fuels` is unbound (`item_tag_names()` check distinguishes unbound tags from intentionally empty datapack-cleared tags).

### 3. Package Check & ARR Compliance
- `dist/fuelgoeshere.hmod` contains only: `Cargo.lock`, `Cargo.toml`, `data/fuelgoeshere/tags/item/forced_fuels.json`, `horizon-mod.toml`, `src/game.rs`, `src/lib.rs`, `src/rules.rs`, `uses.json`.
- Zero upstream textures, models, sounds, or lang files copied from the ARR jar.
- `features = ["testing"]` is strictly in `[dev-dependencies]` of `mod/Cargo.toml`.
- `Nightly compatibility: portable`.
- Native library built: `mod/target/horizon-mod/native/0342a42bd827/libfuelgoeshere.so`.

## Notes & Known Gaps
- Optional Iron Furnaces compatibility (`MixinBlockIronFurnaceContainerBase`, `@Pseudo`) is modeled in `rules.rs` (`FurnaceContext`), but Iron Furnaces is not ported to Horizon 0342a42 yet.
- `/fuelgoeshere` is a small read-only diagnostic command added by this port (not present in upstream `fuelgoeshere-1.21.1-1.2.0.jar`) so `tests/headless_spec.json` can assert mod loading and live `#fuelgoeshere:forced_fuels` tag binding.
- End-to-end shift-click testing inside a live furnace menu awaits the orchestrator's wave-level `native-build`.
