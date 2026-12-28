# Testing — Silent Gear Metalworks (`sgearmetalworks`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS** — 13/13 passed (0.00s, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **PASS** — 7/7 passed (0.00s, 0 warnings) |
| 3 | Clean-room content build (`tools/build_content.py`) | Content | **PASS** — 1 block, 28 fluids/buckets, 34 casts, 2 Uru Metal items, 4 crafting recipes, 1 loot table, tags (`sgearmetalworks`/`c`/`minecraft`), procedural PNGs + 26.4.1 `items/*.json` |
| 4 | `cargo-horizon-mod build` + `check` | Package | **PASS** — `dist/sgearmetalworks.hmod` (98,845 bytes, SHA-256 `68ac56ef63e4d4dd66545f560c1107ad2ffa8ebf2c8ef9dc532630a7064f7786`, portable) |
| 5 | Headless `horizon-client --headless --control` | Live | **pending** — native mod; run during wave-level `native-build` using `tests/headless_spec.json` (20 steps: give items, setblock, `/sgmw info/fluid/cast/alloy/recipe/material`) |

## Audit Summary

- **Asset policy (`ARR_USE_JAR`):** Zero upstream textures, models, sounds, lang files, or data JSON copied into `mod/` or `.hmod`. All 265 entries in `sgearmetalworks.hmod` are clean-room Rust, generated data, or procedurally synthesized PNGs.
- **Namespaces in `.hmod`:** `data/` contains only `['c', 'minecraft', 'sgearmetalworks']`; `assets/` contains only `['sgearmetalworks']`. Zero foreign mod namespaces declared in `horizon-mod.toml`.
- **`mod/Cargo.toml`:** `features = ["testing"]` is strictly confined to `[dev-dependencies]`.
- **Sound IDs:** `data/sgearmetalworks/horizon/block/uru_metal_block.json` uses `"sounds": "minecraft:netherite_block"`.
- **Command arg types:** `/sgmw` commands use `<name:id>` for namespaced IDs and `<amount:integer>` for integers.
