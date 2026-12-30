# Testing — MEGA Cells (`megacells`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (18 passed, 0 failed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (8 passed, 0 failed) |
| 3 | Content build (`tools/build_content.py`) | Content | PASS (15 blocks, 95 standalone items, 110 item forms, 265 assets, 71 atlas textures, 15 loot tables, 15 tags, 27 active recipes / 101 gated via `data_pack_files` / 81 custom-serializer skipped, `LICENSE` + `NOTICE` bundled) |
| 4 | Texture audit (`scaffold/texture_audit.py megacells`) | Assets | PASS (`tex=100% ok=True blk=15/15 itm=110/110 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/megacells.hmod`, 225,492 bytes, SHA-256 `2e935daa94c9005749719eca02df35d4431bb7f38231753c17b0b203d2452204`, native `libmegacells.so`, portable) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | Pending `@verifier` `wave_verify.py` (spec ready at `tests/headless_spec.json`, open-air `y=100`, `loot give @p mine`, 9 block placements, 6 commands) |

## Audit Fixes Applied (Wave 3)
1. **Diamond & emerald compression chain bug (`mod/src/rules.rs`):** Fixed `diamond_block -> diamond_block` and `emerald_block -> emerald_block` typos to `minecraft:diamond -> minecraft:diamond_block` (9x) and `minecraft:emerald -> minecraft:emerald_block` (9x).
2. **Horizon 26.4.1 loot table schema (`tools/build_content.py`):** Converted all 15 block loot tables from 1.21.1 `rolls: 1.0` / `bonus_rolls: 0.0` / `conditions: [{"condition": ...}]` to integer `rolls: 1` and `condition: {"type": "minecraft:survives_explosion"}`.
3. **Block atlas registration (`assets/minecraft/atlases/blocks.json`):** Generated atlas registering all 71 unique referenced `megacells:*` textures including all 5 `megacells:part/*` textures (`cell_dock`, `decompression_module`, `mega_emc_interface`, `mega_interface`, `mega_pattern_provider`).
4. **Upstream LGPLv3.0 attribution inside `.hmod`:** Copied `UPSTREAM-LICENSE_megacells` -> `mod/LICENSE` and `NOTICE` -> `mod/NOTICE` so both are packaged inside `dist/megacells.hmod`.
5. **Conditional cross-mod recipes (`mod/src/optional_data.rs` + `Hooks::data_pack_files`):** Normalized 101 cross-mod vanilla crafting recipes (`minecraft:crafting_shaped` / `minecraft:crafting_shapeless`) to Horizon 26.4.1 flat string ingredients and gated them on `host.mods()` so standalone Horizon loads 0 invalid data file errors.
6. **Fluid cells, addon cells, and EMC Interface interactions (`mod/src/lib.rs`, `game.rs`, `rules.rs`):**
   - Wired `FLUID_STORAGE_CELLS` (5) and `PORTABLE_FLUID_CELLS` (5) to `StandardCellPart` with exact `18`-type fluid accounting (`StandardCell::new_fluid`).
   - Wired `ADDON_INFO_CELLS` (45 chemical/experience/mana/soul/source cells & portables) to `InfoItemPart` with honest tier/byte/idle-drain/required-addon messages.
   - Wired `EmcInterfacePart` to `megacells:mega_emc_interface`.
   - Aligned `mod/Cargo.toml` version to `0.2.0-alpha.1` matching `horizon-mod.toml` and `rules::MOD_VERSION`.
7. **Bytecode verification (`javap`):** Verified `MEGABlocks` hardness/resistance/tool/map_color/sound, `MEGAConfig.spentNuclearWasteAllowed = false`, `MEGACraftingUnitType` (`4` threads, `1048576 * storageMb`), and `stacksTo(1)` on `BulkCellItem`, `RadioactiveCellItem`, and `PortableCellWorkbenchItem`.

## Artifact Audit
- Total `.hmod` entries: 570
- License files inside `.hmod`: `LICENSE` (LGPLv3.0), `NOTICE`
- Atlases inside `.hmod`: `assets/minecraft/atlases/blocks.json` (71 sources, incl. 5 `megacells:part/*`)
- Data namespaces: `c`, `megacells`, `minecraft` (`namespaces = []` in `horizon-mod.toml`)
- Asset namespaces: `megacells`, `minecraft`
- Residual `neoforge:conditions` / `block_state_property` / `ae2:` / non-int `rolls` in active JSON: 0
- `features = ["testing"]` strictly in `[dev-dependencies]`
- All 15 `data/megacells/horizon/block/*.json` use `"sounds": "minecraft:iron_block"`
- Command placeholders use typed `<item:id>`, `<step:integer>`, `<amount:integer>`
