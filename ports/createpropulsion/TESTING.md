# Testing — Create Propulsion: Simulated

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS — 15/15 passed (0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS — 4/4 passed (0 warnings) |
| 3 | Content build (`tools/build_content.py`) | Content | PASS — 30 blocks, 14 items (44 total), 416 extracted assets normalized (1 BOM stripped, 17 texture refs remapped incl. 4 `"block/cable"` -> `"createpropulsion:block/cable"`, 1 non-plain removed, 6 obsolete item models removed, 1 clean-room `cable_spool.png` added), 17 recipes, 30 MC 26.4.1 loot tables (2 generated), 8 MC 26.4.1 worldgen files (`feature/` + `placed_feature/`), 38 fuel defs, `NOTICE` synced |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS — `dist/createpropulsion.hmod` (736,394 bytes, 608 entries, SHA-256 `306b34abd3be9fc007ca44fb6ade609129fbbbd09b0bfaf1807dac1bca98cfea`, portable native library, **0 warnings**, `NOTICE` bundled at root) |
| 5 | Static texture audit (`scaffold/texture_audit.py`) | Static | PASS — `tex=100% ok=True blk=30/30 itm=44/44 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` |
| 6 | Headless `horizon-client --headless --control` smoke | Live | pending verification (`tests/headless_spec.json` upgraded to idempotent open-air suite placing & asserting all 30 declared blocks, 4 `loot give @p mine` + `assert_inventory` checks, all 8 `/propulsion` commands, and strict schema/load/panic/missing-texture forbidden patterns) |

## Deep Parity & Texture Audit Fixes

- **MC 26.4.1 Loot Tables (30/30)**: Converted all extracted loot tables from 1.21.1 schema (`rolls: 1.0`, `bonus_rolls`, plural `conditions`, `functions`, nested silk touch `match_tool` predicate) to exact MC 26.4.1 format (`rolls: 1`, no `bonus_rolls`, singular `condition: {"type": ...}`, `minecraft:tool/can_silk_touch`, `modifier: [{"type": ...}]`).
- **MC 26.4.1 Worldgen Features (4/4)**: Converted `worldgen/configured_feature/ore_platinum*.json` to `worldgen/feature/ore_platinum*.json` with flattened top-level config keys and string `"state"` IDs, eliminating the `cargo-horizon-mod check` warning.
- **Un-namespaced Cable Textures**: Remapped 4 `"block/cable"` refs in `models/block/cable.json` and `models/block/cable/cable.json` to `"createpropulsion:block/cable"`.
- **Assembly Blacklist Parity**: Added `"minecraft:spawner"`, `"minecraft:barrier"`, and `"minecraft:end_gateway"` from `data/createpropulsion/assembly_blacklist/minecraft.json` to `rules::is_blacklisted_block` with unit assertions.
- **`NOTICE` Bundling**: Synced `NOTICE` into `mod/NOTICE` inside `tools/build_content.py` and verified it ships at the root of `dist/createpropulsion.hmod`.
- **License Verification**: Inspected `createpropulsion-1.1.5.jar` — `META-INF/neoforge.mods.toml` declares `license = "MIT License"`, zero split-license/ARR notices found in data or metadata.
- **Upstream BE Constants Verified (`javap -v`)**: `CoralGeneratorBlockEntity` (`1_000_000` FE, `8_000` mB, `10` mB/t, `16` FE/mB), `SolidBurnerBlockEntity` (`MAX_HEAT = 400.0`), `LiquidBurnerBlockEntity` (`MAX_HEAT = 600.0`, `FUEL_CONSUMPTION_MB = 2`, `BASE_BURN_DURATION = 20`), `RedstoneTransmissionBlockEntity` (`MAX_VALUE = 256`, `FLICKER_THRESHOLD = 100`).
