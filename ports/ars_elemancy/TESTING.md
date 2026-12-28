# Testing — Ars Elemancy (`ars_elemancy`)

- **Mode:** `native` (`portable`, API `0.2`, Horizon `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`)
- **Asset policy:** `ARR_USE_JAR` — zero upstream textures, models, sounds, or lang files in `mod/assets/` or `.hmod`. Client-only `[[jar]]` layer references `ars_elemancy 1.18.3` (`take = ["assets/ars_elemancy"]`) with verified SHA-512 and pinned CurseForge `mediafilez.forgecdn.net` URL.
- **Artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/ars_elemancy.hmod` (76,819 bytes, SHA-256 `76d7c22a97f6d8b50816c8e45afdd7f4bef9ad173a83337af83591c8b8ecfd75`)

## Automated Checks (`bash ports/ars_elemancy/check.sh`)

| Stage | Result | Details |
| --- | --- | --- |
| 1/4 Pure logic tests (`tests/logic`) | **9 passed / 0 failed** | All 105 item IDs & round-trips, `AAMaterials` durability/enchantability/protection/toughness/KB-res, `weaknessMap` & `Vapor` overlap, damage classification & mitigation bounds, focus environmental effects & discounts, bangle modifiers, mana pool refresh/tick/spend, command parser & perk slots, clean-room tooltips. |
| 2/4 FakeHost SDK tests (`mod`) | **7 passed / 0 failed** | 105-item registration & command tree, `/ars_elemancy info`/`schools`/`item`, Earth focus & Tempest bangle attribute modifiers, Heavy Elemancer damage mitigation (`20 -> 5`), Light Cinder weakness amplification (`10 -> 15`), 20-tick mana/stats/focus-effect update, clean-room `item_tooltip`. |
| 3/4 Content generation (`tools/build_content.py`) | **PASS** | 105 clean-room `data/ars_elemancy/horizon/item/*.json`, 11 `data/minecraft/tags/item/` armor/enchantable tags, 1 creative tab (`ars_elemancy:ars_elemancy`). `mod/assets/` empty. |
| 4/4 Pack & check `.hmod` | **PASS** | Portable native `.hmod` + `libars_elemancy.so` built cleanly; `cargo-horizon-mod check` verified external jar SHA-512 (`e2c545433d6f...`). |

## ARR & Namespace Audit

- `assets/` entries in `.hmod`: **0**
- Foreign/shared compat namespace files (`data/curios/`, `data/ars_nouveau/`): **0**
- `horizon-mod.toml` `namespaces`: `[]` (primary namespace `ars_elemancy` only)
- `features = ["testing"]`: in `[dev-dependencies]` only

## Headless Live Verification

- Spec prepared in `tests/headless_spec.json` (commands `ars_elemancy info`, `ars_elemancy schools`, `ars_elemancy item ars_elemancy:elemancer_chestplate`, `give @p ars_elemancy:tempest_focus 1`).
- **Status:** `pending_native_build` (orchestrator runs wave-level `horizon-launcher native-build` and headless suite across native ports).

## Known Gaps

See `STATUS.json["gaps"]` for the full list of honest Horizon `0342a42` and unported dependency (`ars_nouveau`, `ars_elemental`, `sauce`, `curios`, GeckoLib) gaps.
