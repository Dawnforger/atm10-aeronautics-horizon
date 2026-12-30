# Testing: Shrink (`shrink`)

- **Mode:** `native`
- **Asset policy:** `PERMISSIVE_EXTRACT` (LGPL-3.0 upstream, Gigabit101)
- **Target Horizon:** `nightly-2026-12-25-0342a42` (MC 26.4.1)
- **Declared blocks:** `0` (`2` items: `shrink:shrinking_device`, `shrink:shrink_bottle`)
- **Package output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/shrink.hmod` (40,998 bytes, 26 entries, `NOTICE` bundled at root, SHA-256 `49d49de44ddfb4d318174da1ee0ad682af0a62724ae79f7656843c362db71c2f`)

## Deep Audit Fixes Applied (vs. `shrink-2.0.1.47-neoforge.jar` bytecode)

1. **Fixed `COMPONENT_SCALE` ID mismatch:** changed `"shrink:shrinking_device"` -> `"shrink:scale"` to match upstream `ShrinkComponentTypes.java` (`COMPONENTS.register("scale", ...)`).
2. **Fixed reversed `item.mob_bottle.tooltip_with_name` argument order:** upstream `ItemShrinkBottle.appendHoverText` passes `(customName, entityName)` to `"Contains : %s (%s)"`. Fixed both `BottlePart::tooltip` and `rules::format_bottle_tooltip` (`"Contains : Wilbur (Pig)"`).
3. **Bundled `NOTICE` inside `.hmod`:** `tools/build_content.py` now copies `NOTICE` -> `mod/NOTICE` so `.hmod` root includes `NOTICE` (required for `PERMISSIVE_EXTRACT`).
4. **Added `assets/minecraft/atlases/blocks.json`:** registers `shrink:item/shrinking_device` and `shrink:item/shrinking_device_no_power` (`minecraft:single`), and rebuilding cleaned 2 stale unused `assets/shrink/items/shrinking_device_{powered,unpowered}.json` defs.
5. **Hardened `toggle_device_on_living` (`ToggleOutcome`):** checks `apply_scale_modifier` / `remove_scale_modifier` return values so a non-owned `minecraft:scale` modifier is not falsely reported as restored or billed energy; sends `shrink.message.power` when right-clicking a shrinkable mob with an unpowered device (still suppressing villager trade/riding).
6. **Added `/shrink help` command** (distinct literal token, zero shadowing).

## Automated Checks (`bash ports/shrink/check.sh`, EXIT=0)

| Stage | Result | Details |
| --- | --- | --- |
| 1/4 Logic unit tests (`tests/logic`) | PASS | 13 passed, 0 failed (IDs incl. exact `shrink:scale` / `shrink:entity_name` / modifier UUID, config defaults, scale clamping/stepping/NaN/infinity, MC scale bounds, energy/bar math incl. 25% boundary, self-use state machine, entity device & capture eligibility, ignored entity NBT tags, bottle tooltip formatting & arg order, GUI button hit-test/apply, 16-byte menu extra roundtrip) |
| 2/4 FakeHost SDK tests (`mod`) | PASS | 10 passed, 0 failed (component declarations, 5 command registrations incl. `shrink help`, bottle NBT/tag-stripping/tooltip arg-order roundtrip, menu click/tooltip optimistic view update, menu slot rules `may_place=false`/`max_stack=0` & extra data sync, empty bottle `use_on` & missing `"id"` ignored, device NBT roundtrip & clamping, device tooltip & `item_bar` hook, `shrink:has_power` item_model_property hook, `COMPONENT_SCALE` & `shrink help` command dispatch) |
| 3/4 Content build (`tools/build_content.py`) | PASS | Extracted 8 assets (3 textures, 4 item models, 1 en_us lang), converted `data/shrink/recipe/shrinking_device.json` to 26.4.1 flat syntax (`#c:ender_pearls` built-in convention tag + additive `data/c/tags/item/ender_pearls.json`), generated `assets/shrink/items/*.json`, `assets/minecraft/atlases/blocks.json`, `data/shrink/horizon/item/*.json`, creative tab, blockless menu, additive `#c:capturing_not_supported` tag, and copied `NOTICE` into `mod/NOTICE` |
| 4/4 Pack & check (`cargo-horizon-mod`) | PASS | Built `libshrink.so` (0 warnings) and packed `dist/shrink.hmod` (`Nightly compatibility: portable`, `features = ["testing"]` in `[dev-dependencies]` only) |

## Texture Audit (`python3 scaffold/texture_audit.py shrink`)

`shrink  tex=100% ok=True  blk=0/0 itm=2/2 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`

## Headless Live Spec (`tests/headless_spec.json`)

Status: `pending_reverify` (updated to 26 steps; ready for `@verifier-static` + `@verifier` live run).

Assertions:
- `shrink help` -> `shrink commands: help | status | device`
- `shrink status` (empty hand) -> `shrink: scale=1.0000 shrunk=false`
- `give @p shrink:shrinking_device` + `assert_inventory`
- `shrink status` -> `device=0.00 (0 / 100000 RF)`
- `shrink charge` -> `100000 / 100000 RF`
- `shrink device 99` -> `10.00` (max clamp)
- `shrink device -99` -> `-1.00` (min clamp)
- `shrink device -0.5` -> `-0.50`
- `shrink toggle` -> `applied modifier -0.50`
- `shrink status` -> `scale=0.5000 shrunk=true`
- `shrink toggle` -> `restored normal scale`
- `shrink status` -> `scale=1.0000 shrunk=false`
- `give @p shrink:shrink_bottle` + `assert_inventory`
- Forbidden log patterns: `failed to load mod.*shrink`, `panicked at.*shrink`, `recipes: invalid ingredient.*shrink`, `invalid data file.*shrink`, `using the missing texture for shrink:`

## Honest Parity Notes / Gaps

- Parity: **~94%** (both items, exact `shrink:scale` / `shrink:entity_name` component IDs, exact `minecraft:scale` modifier ID/operation, energy bar/tooltip/model predicate, entity shrink toggle with `ToggleOutcome` safety, glass bottle & shrink bottle capture/release with tag stripping & glint & exact tooltip arg order, recipe, creative tab, atlas, `NOTICE`, and GUI controls ported).
- Remaining gaps documented in `STATUS.json`:
  - `shrink.json5` PolyLib config file not read from disk (defaults match upstream).
  - External FE item charger capability not yet wired; OP `/shrink charge` provided for charging in survival.
  - Blockless menu uses 1 locked placeholder slot (`may_place=false`, `max_stack=0`) due to Horizon 0342a42's `slots: 1..=256` menu constraint.
  - Legacy 1.20.x NBT migration (`shrink:entity` -> `minecraft:entity_data`) omitted for 26.4.1.
