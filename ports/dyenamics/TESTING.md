# Testing — Dyenamics

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (10/10) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (6/6) |
| 3 | Content generator (`tools/build_content.py`) | Content | PASS (270 blocks, 18 dye items, 255 recipes, 270 loot tables, 122 tags, 0 bundled assets) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dyenamics.hmod` 315,179 bytes, SHA-256 `f7d02cf3b1459059b0de35e5bf7638730e3c6adc646e560bd1c38a25c3b868ae`, portable native build, `[[jar]]` verified via `mediafilez.forgecdn.net` SHA-512) |
| 5 | ARR & manifest hygiene audit | Policy | PASS (`assets/*`: 0 entries, `data/` namespaces: `c`, `dyenamics`, `minecraft`, no bad sound groups, `testing` feature dev-only) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending wave-level `horizon-launcher native-build` (`tests/headless_spec.json` updated) |

## Verification Details

- **Logic tests (`tests/logic`):**
  - Color table counts (16 vanilla, 18 custom, 15 block suffixes = 270 blocks, 14 item suffixes = 252 items)
  - Contiguous IDs 16..=33, `dyenamics:` and `minecraft:` prefix stripping (command `<color:id>` canonicalization), banner/stained glass/pane lookups
  - Candle & candle cake light emission matching `BlockInit` lambdas 18 & 20 (`fluorescent`=15, `cherenkov`=max(8, lit?3*candles:0))
  - Exact `ColorUtil.dyeArmor` RGB mixing formula, firework star shape/modifier/dye matching, shulker box coloring validation
  - Concrete powder solidification, candle-cake placement, water cauldron level lowering, analogue entity dyeing, and command formatting
- **FakeHost SDK tests (`mod/`):**
  - `registers_cleanly_on_fake_host`
  - `beacon_glass_part_returns_exact_argb_color` (all 18 colors verified, including peach `0xFFBF9873` and cherenkov `0xFF0198CF`)
  - `item_components_and_banner_wash_roundtrip_on_fake_host` (`dyed_color`, `firework_explosion`, `banner_patterns` pop & removal)
  - `banner_pattern_pop_and_cauldron_levels`, `concrete_candle_beacon_and_banner_targets`, `mod_commands_format_expected_output`
- **Live headless spec (`tests/headless_spec.json`):**
  - `dyenamics colors`, `dyenamics count`, `dyenamics info cherenkov` (`light=8`)
  - `give @p dyenamics:peach_dye 4`
  - `setblock` + `assert_block` for `dyenamics:fluorescent_wool` and `dyenamics:cherenkov_stained_glass`
