# Testing — Tree Tap (`treetap`)

Clean-room Rust port of `treetap-1.21.1-0.4.6.jar` (`ARR_USE_JAR`: zero upstream textures, models, sounds, or lang files copied).

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS (10/10)** — ID validation, facing/placement/opposite/drip offsets & rotated basin bounds, bucket-to-collector tag mapping, upstream `recipeTickrate` formula, `TreeUtil.adjustTapModifier` (`base / max(1, count - 1)`), fluid mB & progress clamping, harvest item & variant result selection, trunk base descent + bounded 26-neighbor log flood fill + 6-face attached tap counting, zero-dep `tap_extract` JSON recipe parser (active + `neoforge:conditions` gating + tag matching), hex colors & formatting |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **PASS (4/4)** — registry ID constants, `RegisterCommandsEvent` registration (4 commands including `<x:integer> <y:integer> <z:integer>`), foreign command passthrough & `tags_updated` cache invalidation, `inspect` command feedback & default recipe validation, `BlockEntityTicksEvent` opt-in & initial Tap/Collector NBT schemas |
| 3 | Content build (`tools/build_content.py`) | Content | **PASS** — 21 clean-room procedural assets (16×16 RGBA PNG textures, blockstates with all 8 `tap` `attached×facing` variants, clean-room hollow collector & spout models, Horizon 26.4.1 `items/tap.json`, `en_us.json`) + 16 Horizon 26.4.1 data files (4 `horizon/block/*.json` with real block sound IDs, 2 loot tables, shaped `tap` recipe + `water_from_crying_obsidian`, `treetap`/`minecraft`/`c` tags) |
| 4 | `cargo-horizon-mod build` + `check` | Package | **PASS** — `dist/treetap.hmod` (52,403 bytes, SHA-256 `8a533d8c90dc207df8a4d08e8640e8549d82221a446220ab2305cf7519b90077`, Nightly compatibility: `portable`, 0 warnings) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | **pending** — `tests/headless_spec.json` updated with real mod assertions (`treetap info`, `treetap recipes`, `give treetap:tap`, `setblock` `crying_obsidian` + `tap` + `sap_collector`, `treetap inspect`); awaiting orchestrator wave-level `horizon-launcher native-build` |

## Known Gaps (Honest Parity: ~88%)
- Drip particles spawn vanilla `minecraft:falling_water` at exact upstream spout offsets (70% chance when `attached=true`); per-recipe RGB particle tinting via custom `ParticleProvider` is not yet wired.
- `SapCollectorBlockEntity` stores `progress`, `processing_time`, `recipe`, and `fluid_color` in NBT and renders the rising fluid quad inside all 4 collector orientations, but does not yet expose Horizon `FLUIDS`/`ITEMS` block capabilities for external pipe/hopper automation.
- Optional mod-gated recipes/compat (`tfc`, `integrateddynamics`, `pamhc2trees`, `woodenbucket`, `ceramicbucket`, JEI, Jade) are excluded when those mods are absent; `rules.rs` dynamically parses any unconditional `treetap:tap_extract` recipes from `host.recipes_of_type("treetap:tap_extract")`.
- Live headless run pending wave-level `native-build`.
