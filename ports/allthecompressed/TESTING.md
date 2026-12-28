# Testing — AllTheCompressed

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (8/8, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (6/6, 0 warnings) |
| 3 | `tools/build_content.py` content generation | Build | PASS (5,405 assets, 1,794 item defs, 1,794 blocks, 3,588 recipes, 1,794 loot tables, 20 tags, 3,588 advancements, 1 creative tab; 16 `powah:energizing` skipped) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`6,800,004` bytes, `portable` Nightly compat, SHA-256 `d7602637b8f1256c1745804b0650a2dde1e5d13aebc24d342b5787575f7cad25`) |
| 5 | Temporary content-only headless probe on stock Horizon `0342a42` | Live (content) | PASS (`39,634` block states = `+1,794`, `3,480` items = `+1,794`, `8,990` pack files, 0 log errors; `/give` and `/setblock` succeeded across vanilla, special single-state, base, and modded families) |
| 6 | Full native headless spec (`tests/headless_spec.json`, incl. `/atc info`) | Live (native) | Pending orchestrator wave-level `horizon-launcher native-build` |

## Cross-check Summary
- `1,794` block declarations == `1,794` blockstates == `1,794` item definitions == `1,794` loot tables == `1,794` creative tab items
- `0` legacy `{"item": ...}` ingredient objects remaining in `3,588` recipes
- `0` invalid sound-group names in `data/allthecompressed/horizon/block/*.json`
- `0` redundant `mod_loaded: allthecompressed` conditions remaining; all foreign `mod_loaded` conditions preserved
- `11` furnace fuel entries mapped to MC 26.4.1 `minecraft:cooking_fuel` (`blaze_rod_block`..`5x`: 24,000..1,417,176,000 ticks; `coal_block_1x`..`5x`: 144,000..944,784,000 ticks)
- `features = ["testing"]` present only in `[dev-dependencies]` of `mod/Cargo.toml`
- No compat namespaces declared in `horizon-mod.toml` or emitted under `data/`
