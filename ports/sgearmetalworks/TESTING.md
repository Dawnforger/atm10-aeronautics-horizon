# Testing — Silent Gear Metalworks (`sgearmetalworks`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | **PASS** — 13/13 passed (0.00s, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | **PASS** — 8/8 passed (0.00s, 0 warnings) |
| 3 | Clean-room content build (`tools/build_content.py`) | Content | **PASS** — 1 block, 28 fluids/buckets, 34 casts, 2 Uru Metal items, 4 crafting recipes, 1 MC 26.4.1 loot table, tags (`sgearmetalworks`/`c`/`minecraft` incl. `needs_diamond_tool`), 65 `items/*.json`, 28 `models/block/molten_*.json`, animated molten sprites |
| 4 | Texture audit (`scaffold/texture_audit.py`) | Static | **PASS** — `tex=100% ok=True blk=1/1 itm=37/37 furn=0 fb=0 ldr=0(up:28) mtex=0 arr=0` (`mod_asset_file_count=98`) |
| 5 | `cargo-horizon-mod build` + local staged jar SHA-512 check | Package | **PASS** — `dist/sgearmetalworks.hmod` (85,895 bytes, 218 entries, SHA-256 `3615973f77f478bb793b860578d1bf1df978233c0551698c5e372a9b0bc6490c`, portable). CurseForge-only jar not indexed on Modrinth; staged copy verified locally at `~/.local/share/horizon/jars/1762936cdbcb928b...jar` (638,209 B). |
| 6 | Headless `horizon-client --headless --control` | Live | **pending** — queued for `@verifier` (`tests/headless_spec.json`, 31 steps: `fill` clearance + `setblock` + `loot give @p mine ... minecraft:netherite_pickaxe` at `y=100`, items, `/sgmw info/fluid/cast/alloy/recipe/material`, strict `forbidden_log_patterns`) |

## Audit Summary

- **Asset policy (`ARR_USE_JAR`):** Zero upstream textures, models, sounds, lang files, or data JSON copied into `mod/` or `.hmod` (`arr_leaks=0`). Removed redundant procedural overrides of `uru_metal_block.png`, `uru_metal_ingot.png`, `uru_metal_nugget.png`, and the 34 `*_cast.png`/models so `[[jar]]` (`take = ["assets/sgearmetalworks"]`) serves the authentic upstream assets directly — including the 139-frame animated `uru_metal_block.png` (16×2224) and all 34 `textures/item/silentgear/*_cast.png`.
- **Fallback assets in `.hmod`:** Keeps only clean-room `items/*.json` (65 MC 26.4.1 definitions), `textures/block/molten_metal_{still,flow}.png` + `.mcmeta`, `models/block/molten_*.json` (28 overrides eliminating missing `productivemetalworks:block/fluid/molten_metal` refs), and clean-room `lang/en_us.json` (adding `itemGroup.sgearmetalworks.sgearmetalworks`, tooltip, material, group, and trait keys).
- **Namespaces in `.hmod`:** `data/` contains only `['c', 'minecraft', 'sgearmetalworks']`; `assets/` contains only `['sgearmetalworks']`. Zero foreign mod namespaces declared in `horizon-mod.toml`.
- **MC 26.4.1 schema fixes:** Converted `data/sgearmetalworks/loot_table/blocks/uru_metal_block.json` to singular `condition: {"type": "minecraft:survives_explosion"}` + int `rolls: 1` (dropped `bonus_rolls: 0.0`). Added `data/minecraft/tags/block/needs_diamond_tool.json`. Marked `silentgear:*` entries in `data/c/tags/item/blueprint_override.json` as `required: false`.
- **Bytecode/data parity fixes (`rules.rs` / `game.rs` / `lib.rs`):**
  - Fixed `has_uru_override: false -> true` on `ring_cast`, `bracelet_cast`, and `necklace_cast` (33/35 casts have Uru Metal Tyrian-Steel casting override recipes in `data/sgearmetalworks/recipe/casting/uru/`; only `tool_rod_cast` and `tip_cast` do not).
  - Added `minecraft:fireball` and `minecraft:unattributed_fireball` to `rules::is_fire_damage`.
  - Added `rules::match_alloy_inputs` pure helper.
  - Added `Hooks::fluid_tooltip` reusing `game::append_fluid_tooltip` (shared with bucket item tooltips).
- **`mod/Cargo.toml`:** `features = ["testing"]` is strictly confined to `[dev-dependencies]`.
- **Sound IDs:** `data/sgearmetalworks/horizon/block/uru_metal_block.json` uses `"sounds": "minecraft:netherite_block"`.
- **Command arg types:** All 8 `/sgmw` commands use `<name:id>` for namespaced IDs and `<amount:integer>` for integers (no `<word>` on IDs, no leading `/`).
