# Testing — Mekanistic Routers (`mekanisticrouters`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (17/17 passed, 0 failed, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (6/6 passed, 0 failed, 0 warnings) |
| 3 | Content build (`tools/build_content.py`) | Content | PASS (10 data files extracted, 5/5 advancements migrated `recipe_unlocked` `recipe`->`recipes`, 2 cross-mod recipes + 5 upstream advancements staged in `optional_data/modularrouters/`, 3 clean recipes + 3 rewritten 26.4.1 advancements active with 0 foreign refs, `mod/NOTICE` synced, 9 upstream assets extracted, 4 items declared, 4 composited icons, 4 item models, 4 26.4.1 item defs) |
| 4 | Texture audit (`scaffold/texture_audit.py`) | Assets | PASS (`tex=100% ok=True blk=0/0 itm=4/4 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (`mekanisticrouters.hmod`, 37,178 bytes, 35 entries, `NOTICE` included, SHA-256 `f11dc9dc49dc3a4d2eca9185a98a1d4af89479379fa510f34380278feb8c2e6a`, portable) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending `@verifier` `wave_verify.py` (expanded spec in `tests/headless_spec.json`) |

## Verified Fixes & Details (Deep Bytecode Audit of all 23 Classes)

- **Advancement 26.4.1 schema fix (`tools/build_content.py`):** Migrated all 5 `data/mekanisticrouters/advancement/recipes/misc/*.json` files from MC 1.21.1 `minecraft:recipe_unlocked.conditions.recipe` to Horizon 26.4.1 `conditions.recipes`.
- **Parity fixes in `mod/src/rules.rs`:**
  - `RefillSection::cycle()`: aligned to upstream `ChemicalRefillModule$Section` enum ordinal order (`Main -> MainNoHotbar -> Armor -> Offhand -> Main`).
  - `ChemicalFilter::match_chemical()`: guarded against empty filter matching empty `ChemicalStack`.
  - Added `ChemicalHandler::get_stored_chemical()` (mirrors `MekRouters.getStoredChemical`: reads tank `0` if `tanks > 0`).
  - Added `ChemicalFilter::from_handler()` and `ChemicalFilter::match_item()`.
  - Added `is_item_valid_for_filter()` (mirrors `ChemicalModule1.isItemValidForFilter`).
  - Added `RefillValidation` and `validate_refill_dimension()` (mirrors `ChemicalRefillModule.doModuleValidation`, without unverified foreign translation keys).
  - Documented intentional fix for upstream 1.2.0 `ChemicalRefillModule$Compiled` budget bug (upstream subtracted `sim - transferred` and always returned `false`; port subtracts `moved.amount` and reports exact `RefillOutcome`).
- **UX / command additions (`mod/src/lib.rs`):**
  - Added `/mekrouters refill <buffer:integer> <slot_cap:integer> <slots:integer> <upgrades:integer>` exercising `execute_refill_module` live in-game.
  - Added Mk2 usage hint line (`Sneak+Use block: toggle direction | Use block: bind target`) in `format_chemical_module_tooltip`.
  - Updated `NOTICE` to include version `1.2.0` and drop empty `https://github.com/` placeholder.
- **Pure rules (`tests/logic`, 17/17):** `MRConfig` defaults & sanitization, exact upstream tint RGBs, `get_router_max_transfer`, `ChemicalSettings::effective_max_transfer` & preset cycling, regulator translation keys, `TransferDirection` & `RefillSection` parsing/toggling/ordinal cycling/slot ranges, `check_chemical_in_tank`, `try_chemical_transfer` (sim/exec/partial/mismatch), `ChemicalHandler` multi-tank extract/spillover insert & `get_stored_chemical`, `ChemicalFilter` (exact/tag/whitelist/blacklist/empty-guard/handler), `is_item_valid_for_filter`, `validate_refill_dimension`, `execute_chemical_module` (regulation, radiation, filter, empty), `execute_refill_module` (shared budget, sections, router/player dim blacklist, radiation flag), and `effective_mk2_range` / cross-dimension target distance.
- **FakeHost SDK (`mod/`, 6/6):** item/command registration, `/mekrouters info|help|rate|range|simulate|refill` (incl. caps, empty sim, refill budget split), `run_mod_command` (`Flow::Cancel` vs `Flow::Continue`), `player_toggle_sneak` hook + `ItemPart::use_item` offhand ignore & non-sneak pass, `minecraft:custom_data` round-trip, tooltips, and `SneakTracker`.
- **Cross-mod staging & license packaging (`tools/build_content.py`, `mod/NOTICE`):**
  - Staged `chemical_module_mk1.json` and `chemical_upgrade.json` recipes (referencing `modularrouters:`/`c:`) plus all 5 migrated upstream advancements into `optional_data/modularrouters/`.
  - Active `mod/data/mekanisticrouters/` now contains only the 3 clean recipes (`mk2`, `mk2_x4`, `refill`) and 3 rewritten 26.4.1 advancements using active `mekanisticrouters:*` inputs — **0** foreign namespace references anywhere in `.hmod` `data/`.
  - Synced `NOTICE` into `mod/NOTICE` so `cargo-horizon-mod` bundles MIT attribution at the `.hmod` root.
- **Headless spec (`tests/headless_spec.json`):** covers giving all 4 items, `mekrouters help|info|rate 5|rate 99|range 4|range 99|range -20|simulate 1500 1000 2|simulate 0 1000 0|refill 1500 600 3 0`, plus forbidden log patterns for load errors, panics, missing textures, advancement parse errors, and `invalid data file.*mekanisticrouters`.
- **Package hygiene:** 0 declared blocks, 4 declared items, 0 foreign namespaces, `features = ["testing"]` only in `[dev-dependencies]`, self-contained composited icons (exact upstream tint RGBs + MIT overlays, alpha preserved cleanly), 0 broken `modularrouters:` model refs.

## Known Horizon 0342a42 / Ecosystem Gaps

1. **`modularrouters` absent:** No `ModularRouterBlockEntity`, `ModuleMenu` GUI screens (6 client classes), dimension blacklist config, or `FilterAccess` mixin.
2. **`mekanism` absent:** No `mekanism:chemical_handler` block/item capabilities (ready for `#[mod_api::extension]` once `mekanism` lands) or chemical registry/tags; Mk2 target binding cannot validate block capability.
3. **Recipe ingredients:** 2/5 upstream recipes (`chemical_module_mk1`, `chemical_upgrade`) and all 5 original upstream advancements referencing `modularrouters:`/`c:` are staged under `optional_data/modularrouters/` so active `mod/data/` has 0 foreign refs and 0 load errors. The other 3 recipes and their rewritten 26.4.1 advancements load cleanly.
4. **JEI / ModConfigSpec:** `MRJeiPlugin` and NeoForge server config UI are omitted.
5. **Upstream refill budget bug:** Port intentionally deducts `moved.amount` rather than upstream 1.2.0's `(sim - transferred)` and returns accurate `RefillOutcome`.
