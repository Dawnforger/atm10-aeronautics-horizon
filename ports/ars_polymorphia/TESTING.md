# Testing — Ars Polymorphia

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (12/12, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (9/9, 0 warnings) |
| 3 | Content extraction (`tools/build_content.py`) | Content | PASS (6 GUI sprites + logo, 0 data files, 0 foreign namespaces) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/ars_polymorphia.hmod`, 28,248 bytes, `libars_polymorphia.so`, portable) |
| 5 | Headless `horizon-client --headless --control` smoke | Live | pending (deferred to orchestrator wave `native-build`) |

## Verified Mechanics & Fixes
- `ars_polymorphia select <recipe:id>` uses Horizon's typed `id` argument parser (`minecraft:resource_location`) and handles both `CommandArgumentValue::String` and `CommandArgumentValue::Id`.
- Added `tab_complete` hook suggesting the player's active conflicting recipes for `ars_polymorphia select <recipe:id>`.
- `draw_sprite_or_box` tries Horizon's stitched GUI atlas key (`ars_polymorphia:gui/sprites/<name>`) first, then the short id (`ars_polymorphia:<name>`), then a solid framed fallback box.
- Verified `crafting_recipe_choice` on both server and client sides using `MockLoop` and `FakeHost`.
- Verified upstream PNG sizes directly from `ars_polymorphia-1.0.3.jar` (`16x16` selector, `25x25` output/current_output, `512x512` logo) and exact `getYPos() - 2` offset from `CraftingTerminalWidget` bytecode.
- Verified zero compiler warnings (`game::tell` removed) and `features = ["testing"]` strictly in `[dev-dependencies]`.
- Verified `dist/ars_polymorphia.hmod` claims no foreign namespaces (`ars_nouveau`, `polymorph`, etc.).

## Check SHA-256
- `ars_polymorphia.hmod`: `375446df46110fc3c7b93fc881d8587be700e3d9f4ee02c1ea40eee2a6d4c47d`
