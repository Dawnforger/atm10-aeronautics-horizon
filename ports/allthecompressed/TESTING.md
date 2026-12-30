# Testing — AllTheCompressed

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (10/10, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (8/8, 0 warnings) |
| 3 | `tools/build_content.py` content generation | Build | PASS (5,405 assets, 108 procedural compat PNGs, 936 models rewritten, 122/122 atlas entries, 1,794 item defs, 1,794 blocks, 1,714 active + 1,874 gated recipes, 1,794 loot tables, 20 tags, 1,714 active + 1,874 gated advancements, 1 creative tab; 16 `powah:energizing` skipped) |
| 4 | `scaffold/texture_audit.py allthecompressed` | Texture | PASS (`tex=100% ok=True blk=1794/1794 itm=1794/1794 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (portable `.hmod`, root `NOTICE` bundled, `assets/minecraft/atlases/blocks.json` bundled, synced to `dist/allthecompressed.hmod`) |
| 6 | Live native headless spec (`tests/headless_spec.json`, `y=100`, `loot give @p mine`, `/atc info`) | Live (native) | Pending `@verifier` run |

## Cross-check Summary
- `1,794` block declarations == `1,794` blockstates == `1,794` item definitions == `1,794` loot tables == `1,794` creative tab items
- `1,794` loot tables normalized to MC 26.4.1 (`0` float `rolls`, `0` `bonus_rolls: 0.0`, `0` plural `"conditions"` arrays — all pool-level singular `"condition": {"type": "minecraft:survives_explosion"}`)
- `1,714` active recipes + `1,874` inline gated recipes (`mod/src/optional_data.rs`, 105 `(modid, family)` entries across 16 parent mods): `0` legacy `{"item": ...}` objects, `0` unresolved `#c:` tags, `0` `neoforge:conditions` remaining
- `1,714` active advancements + `1,874` inline gated advancements: `0` singular `"recipe":` keys in `minecraft:recipe_unlocked` (all plural `"recipes": [...]`)
- `122/122` PNGs in `assets/allthecompressed/textures/` registered in `assets/minecraft/atlases/blocks.json` (`14` upstream + `108` original procedural `compat/` fallback PNGs)
- `11` furnace fuel entries mapped to MC 26.4.1 `minecraft:cooking_fuel` (`blaze_rod_block`..`5x`: 24,000..1,417,176,000 ticks; `coal_block_1x`..`5x`: 144,000..944,784,000 ticks)
- `/atc info <target:id>` accepts both `CommandArgumentValue::Id` (including Horizon bare-id `minecraft:` re-scoping) and `CommandArgumentValue::String`
- `loaded_mods` captured in `Hooks::register` via `ctx.mods()` (avoids panicking on `host.mods()` outside registration)
- `NOTICE` bundled at root of `dist/allthecompressed.hmod`
- `features = ["testing"]` present only in `[dev-dependencies]` of `mod/Cargo.toml`
- No compat namespaces declared in `horizon-mod.toml` or emitted under `data/`
