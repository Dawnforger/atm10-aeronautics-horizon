# Testing — Create Aeronautics (`aeronautics_bundled`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (9/9 passed, 0 failed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (4/4 passed, 0 failed) |
| 3 | Content generator (`tools/build_content.py`) | Content | PASS (`blocks=141 items=17 textures=158 loot_tables=137 advancements=40 recipes_kept=39 recipes_skipped=85 tags=33`) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`aeronautics_bundled.hmod`, 386,492 bytes, SHA-256 `b9752c15a1daf6cb7710ab240468f4f4fabca2c887499777ead114c8662acbca`) |
| 5 | `scaffold/texture_audit.py aeronautics_bundled` | Texture/ARR | PASS (`tex=100% ok=True blk=141/141 itm=156/156 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 6 | Deep `.hmod` schema & nested-jar ARR audit | Audit | PASS (`has_NOTICE=True`, 0 ARR byte collisions across outer+nested jars, 0 bad blocks/loot/recipes/advancements/tags, 0 missing advancement lang keys, `occludes=false` on 75/141 blocks) |
| 7 | Headless `horizon-client --headless --control` smoke | Live | `pending_verification` (idempotent open-air `y=100` over `y=99` stone floor spec updated in `tests/headless_spec.json` with `loot give @p mine` + `assert_inventory` + bare `/aero tire monstrous_tire` check) |

## Key Fixes Applied (Wave 6 Parity & Texture Audit)
- **Split-license compliance**: added `mod/NOTICE` (packaged inside `.hmod` as `NOTICE`) and updated root `NOTICE` with full MIT license text for upstream code & `data/` (Copyright The Simulated Team / The Creators of Aeronautics) while preserving `ARR_USE_JAR` zero-asset-copy policy (`assets/` is All Rights Reserved; outer jar wraps nested `META-INF/jarjar/*.jar`).
- **Command bug fix (`mod/src/offroad.rs`)**: `tire_spec` now strips optional `minecraft:` prefix so bare `/aero tire monstrous_tire` resolves cleanly after Horizon's `<tire:id>` parser prepends `minecraft:`.
- **In-world dyeing & newly wired gameplay (`mod/src/rules.rs`, `mod/src/lib.rs`)**:
  - Added `rules::dye_variant` + `game::set_block` in-world dye swapping for colored envelopes, encased shafts, symmetric sails, nameplates, and portable engines.
  - Wired existing pure-Rust math to live right-click handlers for `simulated:directional_gearshift`, `simulated:analog_transmission`, `simulated:torsion_spring`, `simulated:rope_connector`, `offroad:rockcutting_wheel`, `aeronautics:levitite` / `pearlescent_levitite`, `simulated:*_portable_engine`, and `aeronautics:*_envelope` (live 3D `balloons::flood_fill_cavity` check below clicked block).
  - Removed unused `INTERACTIVE_BLOCKS` / `EXTRA_INTERACTIVE_BLOCKS` constants; updated `/aero catalog` to use `rules::TOTAL_RECIPES` (`39`).
- **MC 26.4.1 data & schema fixes (`tools/build_content.py`)**:
  - Set `occludes: false` on all non-full-cube/transparent blocks (75/141 total: sails, handles, nameplates, propellers, wheel mount, borehead/rockcutting wheel, swivel bearings, spring, auger parts, steering wheel, throttle lever, docking connectors, rope connector, laser pointer/sensor, linked receivers, levitite blend, merging glue).
  - Fixed 33 block loot tables to match exact upstream primary drops (`*_envelope_encased_shaft` → `aeronautics:<color>_envelope`, colored `*_symmetric_sail` → `simulated:white_symmetric_sail`, `simulated:swivel_bearing_link_block` → `simulated:swivel_bearing`, `simulated:merging_glue` → `minecraft:air`), keeping strict MC 26.4.1 schema (singular `"condition"`, integer `"rolls"`, no `"bonus_rolls"`, no entry `"functions"`).
  - Inlined verified 26.4.1 common tags (`c:nuggets/copper`, `c:nuggets/iron`, `c:strings`, `c:dusts/redstone`, `c:gems/amethyst`, `c:leathers`, `c:slime_balls`, `c:stones`, `c:storage_blocks/coal`), recovering 2 vanilla-clean recipes (`simulated:copper_handle`, `simulated:rope_coupling`; 37 → 39 kept).
  - Merged and emitted all 6 `data/minecraft/tags/` files across the 3 nested jars (`mineable/axe`: 88, `mineable/pickaxe`: 56, `dampens_vibrations`: 1, `freeze_immune_wearables`: 1, `head_armor`: 1, `enchantable/durability`: 2; skipped unported `worldgen/world_preset`).
  - Converted all 40 non-recipe advancements (10 `aeronautics`, 30 `simulated`) to MC 26.4.1 schema (`placed_block` → `minecraft:match_block`, 27 custom triggers → `minecraft:impossible`, root background → `minecraft:gui/advancements/backgrounds/stone`, clean-room `en_us` titles/descriptions).
- **Tests (`tests/logic/src/lib.rs`, `mod/src/lib.rs`, `tests/headless_spec.json`)**:
  - Added assertions for `minecraft:monstrous_tire`, `offroad:rockcutting_wheel`, `rules::dye_variant`, and all 8 newly wired block interactions.
  - Rebuilt `tests/headless_spec.json` to be idempotent on a persistent world (open-air `y=100` over `fill ... y=99 minecraft:stone`), testing all 9 `/aero` commands (including bare `aero tire monstrous_tire`), 18 representative placed blocks across all 3 namespaces, 4 `loot give @p mine` + `assert_inventory` checks (including special drops), and strict forbidden schema/missing-texture log patterns.

## Commands
```bash
bash /home/dawn/Documents/Claude/atm10a-horizon-ports/ports/aeronautics_bundled/check.sh
python3 /home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold/texture_audit.py aeronautics_bundled
```
