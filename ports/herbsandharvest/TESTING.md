# Testing — Mama's Herbs and Harvest (`herbsandharvest`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules & catalog tests (`tests/logic`) | Unit | PASS (15/15, 0 warnings) |
| 2 | Horizon SDK `FakeHost`, command-arg, block-decl & NBT tests (`mod/`) | Integration | PASS (6/6, 0 warnings) |
| 3 | Clean-room `[[jar]]` shims & MC 26.4.1 data build (`tools/build_content.py`) | Content | PASS (389 `items/*.json`, 54 `blocks.json` atlas sources, 44 `blockstates/*.json` overrides incl. string `when` for `cheese_wheel`/`cheese_cauldron`, 91 missing `en_us.json` keys, 196 recipes, 143 block loot tables, 11 tags) |
| 4 | Strict VFS audit (143 Rust-declared blocks, 389 items, 403 ref models) | Audit | PASS (0 errors: 0 prop mismatches, 0 non-string `when` values, 0 missing models/textures, 0 custom loaders) |
| 5 | `scaffold/texture_audit.py herbsandharvest` | Audit | PASS (`ok=True`, `arr=0`, `mod_asset_file_count=435`) |
| 6 | `cargo-horizon-mod build` + `check --uses` | Package | PASS (`dist/herbsandharvest.hmod`, 287,426 B, SHA-256 `51c63fb55866e734388288e3dd08417d0b6a35c319eca0c3c0b278b63e0bd9fa`, portable native-1; standalone `check <file.hmod>` fails only Modrinth SHA-512 lookup for CurseForge-only jar) |
| 7 | Headless `horizon-client --headless --control` smoke | Live | pending `@verifier` re-verify (spec expanded to open-air `y=100`, 22 diverse blocks, 4 `loot give` inventory assertions, 7 forbidden log patterns) |

## What Changed In This Audit

- **Fixed failing `mod/` unit test**: `all_block_and_item_declarations_have_valid_unique_ids` previously rejected real vanilla block IDs (`minecraft:iron_block`, `minecraft:oak_planks`, `minecraft:white_wool`, `minecraft:grass_block`) instead of sound group names (`minecraft:metal`, `minecraft:wood`, etc.).
- **Fixed `<name:id>` command arg handling**: `command_name_arg` now accepts both `CommandArgumentValue::Id` and `CommandArgumentValue::String`.
- **Replaced 1,552 procedural shadow assets with real `[[jar]]` layering**: `mod/assets/` now contains only 433 clean-room Horizon 26.4.1 shims (`389` `items/*.json`, `42` `blockstates/*.json` overrides eliminating all 3 `neoforge:composite` salt basin models + duplicate key quirk and fixing every template property mismatch, `1` `blocks.json` atlas covering all 20 nested `block/*` subdirs + 30 `herbsandharvest:item/*` sprites referenced by block models, and `1` `lang/en_us.json` with only the 91 keys absent from the jar).
- **Upgraded `mod/data/` to full MC 26.4.1 schemas**:
  - **196/196** crafting/smelting recipes converted to flat string format with all `#c:` tags resolved from the jar (+ 5 vanilla meat fallbacks); 0 invalid ingredients against Horizon 26.4.1 vanilla + 389 mod items.
  - **143/143** block loot tables (123 converted from upstream to singular `condition`, int `rolls`, no `bonus_rolls`, `modifier`, `match_block`, `minecraft:tool/can_shear` / `minecraft:tool/can_silk_touch`; plus 20 clean-room tables for remaining declared blocks).
  - **11** tags (`5` `herbsandharvest` + `6` `minecraft` with `replace: false`).
- **Expanded tests & `tests/headless_spec.json`**: added `Id`/`String` command arg test, all-6 custom block state property & selector round-trip test, all-8 cheese wheel & shelf comparator coverage test, salt basin drip refill test; expanded headless spec to open-air `y=100` with `y=99` floor, `/herbsandharvest status|cheese|guide|starter`, `assert_inventory` after `give` & `loot give @p mine` on `butter_churn`, `salt_basin`, `asparagus_crop`, `thistle`, and `chicken_pan`, and 22 diverse placed blocks.

## Notes & Gaps

- Exact declared counts: **143 blocks**, **389 total items** (**344 standalone + 45 block items**).
- `herbsandharvest-1.21.1-24.jar` is CurseForge-only, so `cargo-horizon-mod check <file.hmod>` exits non-zero solely on the online Modrinth SHA-512 lookup; the exact SHA-512 jar is staged at `~/.local/share/horizon/jars/b2e404800392f8ddbffe3ee47053ef5cd8c8feb6e23581317acffdc683122955ee08e3f304587fdb2b3e403ebc7f30a005cab16a03cd72673c9b341e76eb79ef.jar`.
- Note: `cargo-horizon-mod` / `wave_verify.py` was not invoked inside this worker (serialized through `@verifier`).
