# Testing: Shrink (`shrink`)

- **Mode:** `native`
- **Asset policy:** `PERMISSIVE_EXTRACT` (LGPL-3.0 upstream, Gigabit101)
- **Target Horizon:** `nightly-2026-12-25-0342a42` (MC 26.4.1)
- **Package output:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/shrink.hmod` (38,417 bytes, SHA-256 `02c6da5890659bb237b09861d818d26ecfd6937415e71067ae635c77da43f457`)

## Automated Checks (`bash ports/shrink/check.sh`)

| Stage | Result | Details |
| --- | --- | --- |
| 1/4 Logic unit tests (`tests/logic`) | PASS | 11 passed, 0 failed (IDs, config defaults, scale clamping/stepping without float drift, MC scale bounds, energy/bar math, self-use state machine, entity device & capture eligibility, ignored entity NBT tags, bottle tooltip formatting, GUI button hit-test/apply, menu extra roundtrip) |
| 2/4 FakeHost SDK tests (`mod`) | PASS | 7 passed, 0 failed (component declarations, command registrations, bottle NBT/tag-stripping/tooltip roundtrip, menu click/tooltip optimistic view update, device NBT roundtrip & clamping, device tooltip & item_bar hook, `shrink:has_power` item_model_property hook) |
| 3/4 Content build (`tools/build_content.py`) | PASS | Extracted 8 assets (3 textures, 4 item models, 1 en_us lang), converted `data/shrink/recipe/shrinking_device.json` to 26.4.1 flat syntax, generated 26.4.1 `assets/shrink/items/*.json`, `data/shrink/horizon/item/*.json`, creative tab, blockless menu, and additive `#c:ender_pearls` / `#c:capturing_not_supported` tags |
| 4/4 Pack & check (`cargo-horizon-mod`) | PASS | Built `libshrink.so` and packed `shrink.hmod` (`Nightly compatibility: portable`) |

## Headless Live Spec (`tests/headless_spec.json`)

Status: `pending_native_build` (ready for orchestrator wave-level `horizon-launcher native-build` + `headless_test_runner.py`).

Assertions prepared:
- `give @p shrink:shrinking_device` + `assert_inventory`
- `shrink status` -> `assert_message` (`shrink: scale=`)
- `shrink charge` -> `assert_message` (`100000 / 100000 RF`)
- `shrink device -0.5` -> `assert_message` (`-0.50`)
- `shrink toggle` -> `assert_message` (`applied modifier -0.50`)
- `shrink status` -> `assert_message` (`shrunk=true`)
- `shrink toggle` -> `assert_message` (`restored normal scale`)
- `give @p shrink:shrink_bottle` + `assert_inventory`

## Honest Parity Notes / Gaps

- Parity: **~92%** (both items, exact `minecraft:scale` modifier UUID/operation, energy bar/tooltip/model predicate, entity shrink toggle, glass bottle & shrink bottle capture/release with tag stripping & glint, recipe, creative tab, and GUI controls ported).
- Gaps documented in `STATUS.json`:
  - `shrink.json5` PolyLib config file not read from disk (defaults match upstream).
  - External FE item charger capability not yet wired; OP `/shrink charge` provided for charging in survival.
  - Blockless menu uses 1 locked placeholder slot (`may_place=false`) due to Horizon 0342a42's `slots: 1..=256` menu constraint.
  - Legacy 1.20.x NBT migration (`verifyComponentsAfterLoad`) omitted for 26.4.1.
