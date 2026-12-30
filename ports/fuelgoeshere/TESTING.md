# Testing — Fuel Goes Here

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS** — 22/22 passed (`0.00s`, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **PASS** — 5/5 passed (`0.00s`, 0 warnings) |
| 3 | Clean-room content build (`tools/build_content.py`) | Content | **PASS** — generated `mod/data/fuelgoeshere/tags/item/forced_fuels.json` (0 ARR assets copied) |
| 4 | `cargo-horizon-mod build` + `check` | Package | **PASS** — `dist/fuelgoeshere.hmod` (18,526 bytes, SHA-256 `1c8bc3ca05f65f46b04211d1acd7c3ed7ed53669a5a869f5e9990ca92685d796`, `portable`) |
| 5 | `scaffold/texture_audit.py fuelgoeshere` | Audit | **PASS** — `tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` (`visual: n/a`, 0 declared blocks) |
| 6 | Headless `horizon-client --headless --control` | Live | pending `@verifier` `wave_verify.py` re-run on open-air `y=100` `tests/headless_spec.json` (prior run verified `/fuelgoeshere` sorted tag binding, all 3 furnace block placements, and `coal` inventory with 0 log errors; `y=65` terrain occlusion + `click-slot` `"no renderer yet"` fixed/documented) |

## Upstream Bytecode Audit (`fuelgoeshere-1.21.1-1.2.0.jar`)
- SHA-512 verified: `bbd0906d1314e6536b880e5097dca5c22258002d09aa47a06a070bfb37841b612733188e3ceded26ba9f90f88df60d04e854e357d60eef7d326c1f881a2dc7e2`.
- 4 Java classes inspected via `javap -c -p -v`:
  1. `FuelGoesHere`: `@Mod("fuelgoeshere")`, `MODID`, `LOGGER` only.
  2. `ModTags`: `FORCED_FUELS = ItemTags.create("fuelgoeshere:forced_fuels")`.
  3. `MixinAbstractFurnaceMenu`: `@WrapOperation` on `quickMoveStack` wrapping `canSmelt(ItemStack)` (applies to `furnace`, `blast_furnace`, `smoker`).
  4. `MixinBlockIronFurnaceContainerBase`: `@Pseudo` `@WrapOperation` on `quickMoveStack` wrapping `BlockIronFurnaceTileBase.hasRecipe(ItemStack)` with `!isFactory() && !isGenerator()` guard.
- 1 data file: `data/fuelgoeshere/tags/item/forced_fuels.json` (`replace: false`, values `["minecraft:coal", "minecraft:charcoal"]`).
- Upstream has **0** assets, **0** hopper insertion rules, **0** config files, and **0** commands.

## Parity Fixes Applied This Audit
- `mod/src/game.rs`:
  - Check `event.cancelled` at entry of `handle_server_container_click` so already-cancelled clicks are not mutated.
  - Use `checked_sub` for `src_count - inserted` inside the server transaction so an over-reporting capability rolls back cleanly instead of underflowing.
  - Sort `names` in `forced_fuel_members` so `/fuelgoeshere` output is deterministic regardless of tag iteration order.
- `tests/headless_spec.json`:
  - Asserts exact `/fuelgoeshere` output including sorted live tag binding: `#fuelgoeshere:forced_fuels (tag)=[minecraft:charcoal, minecraft:coal]` and `menus=minecraft:furnace,minecraft:blast_furnace,minecraft:smoker`.
  - Places all 3 vanilla furnace blocks in open air at `y=100` (`fill -1 99 -1 3 103 3 minecraft:air`, stone support at `y=99`, `facing=south`), asserts each block state (`assert_block`), and verifies each block entity exposes 3 slots (`container` → `"slots":[null,null,null]`).
  - Clears inventory, gives 16 `minecraft:coal` and 16 `minecraft:charcoal` with `assert_inventory` for both, teleports to `[0, 100, 2]`, and runs `look-at block 0 100 0` in clear air.
  - Dropped `click-slot` after live `wave_verify.py` step 24 proved `horizon-ctl click-slot` returns `{"error":"no renderer yet"}` under `--headless` (also noting menu slot `0` in a furnace is input, not hotbar slot 0 which is slot `30`).

## What Was Verified

### 1. Pure-Rust rules (`tests/logic/src/lib.rs` → `mod/src/rules.rs`) — 22/22 PASS
- Mod id, command name, and `#fuelgoeshere:forced_fuels` identifier validation.
- Supported menu kinds (`minecraft:furnace`, `minecraft:blast_furnace`, `minecraft:smoker`) vs non-furnace menus.
- Default forced fuels (`minecraft:coal`, `minecraft:charcoal`) and direct verification of `mod/data/fuelgoeshere/tags/item/forced_fuels.json` (`replace: false`, values match `DEFAULT_FORCED_FUELS`).
- Fuel slot routing: empty slot, partial matching stack (exact fit and with remainder), full fuel slot, different/non-stackable stack in slot 1, zero-count existing stack, empty source, zero max stack size, non-fuel, non-forced fuel, non-stackable `1`-cap fuel, modded `16`-cap fuel slot, and overstacked source (`80/64`).
- Sequential shift-click scenario across all 3 vanilla furnace menus (40 → 64 with 8 remainder → full fallback).
- Iron Furnaces `@Pseudo` guard (`is_factory`, `is_generator`, and combined `is_factory && is_generator`).
- Client `container_mouse_input_pre` interception (shift left/right press, release ignored, middle click ignored, furnace slots 0–2 ignored, occupied cursor deferred to server, non-furnace menus ignored, `None` menu/hovered slot, non-shift modifiers).
- Server `container_click` interception (`window != 0`, `window = 100`, `mode == 1`, left/right button, `slot >= 3`, invalid modes `0/2/3/4/5/6`, `i32::MIN`, negative button).
- Client predicted `PickupLeft` click batch sizing (2 clicks for exact/full fit, 3 clicks when leftover must return to source slot).
- Status command formatting for bound, bound-empty, and fallback-empty tags.

### 2. Horizon SDK `FakeHost` (`mod/src/lib.rs`) — 5/5 PASS
- Clean registration & `/fuelgoeshere` command registration via `register_commands`.
- `/fuelgoeshere` command feedback reports active status, all 3 furnace menus, and fallback forced fuels (`minecraft:coal`, `minecraft:charcoal`).
- Unrelated commands return `Flow::Continue` without emitting feedback.
- `Fuelgoeshere::container_click` hook ignores `event.cancelled == true`, window 0, click modes `0/2/3/4/6`, middle/outside clicks (`button=2`, `slot=-999/-1`), furnace own slots `0/1/2`, and gracefully continues for valid candidate slots (`30`, buttons `0/1`) without a live player/menu.
- Tag resolution falls back to default forced fuels when `#fuelgoeshere:forced_fuels` is unbound across `coal`, `charcoal`, `coal_block`, `oak_planks`, and `iron_ore` (`item_tag_names()` distinguishes unbound tags from intentionally empty datapack-cleared tags).

### 3. Package Check & ARR Compliance
- `dist/fuelgoeshere.hmod` contains only 8 files: `Cargo.lock`, `Cargo.toml`, `data/fuelgoeshere/tags/item/forced_fuels.json`, `horizon-mod.toml`, `src/game.rs`, `src/lib.rs`, `src/rules.rs`, `uses.json`.
- Zero upstream textures, models, sounds, or lang files copied from the ARR jar.
- `features = ["testing"]` is strictly in `[dev-dependencies]` of `mod/Cargo.toml`.
- `Nightly compatibility: portable`.

## Notes & Known Gaps
- Optional Iron Furnaces compatibility (`MixinBlockIronFurnaceContainerBase`, `@Pseudo`) is modeled and tested in `rules.rs` (`FurnaceContext`), but Iron Furnaces is not ported to Horizon `0342a42` yet.
- `/fuelgoeshere` is a read-only diagnostic command added by this port (not present in upstream `fuelgoeshere-1.21.1-1.2.0.jar`) so `tests/headless_spec.json` can assert mod loading and live `#fuelgoeshere:forced_fuels` tag binding.
- Interactive furnace shift-click UI automation cannot run under `--headless`: `wave_verify.py` proved `horizon-ctl click-slot` returns `{"error":"no renderer yet"}` in Horizon `0342a42` headless mode. `FakeHost` also runs in `ModPhase::Packages` (where `host.item_burn_time` is unavailable) and cannot simulate live client `container_mouse_input_pre` or server `MenuSlotBacking`/`ITEMS` furnace shift-click. End-to-end interactive shift-click requires a rendered client session.
