# Testing — Create Gadgets & Gizmos Bundled

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (17/17 passed) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (4/4 passed) |
| 3 | Content build (`tools/build_content.py`, ARR clean-room) | Content | PASS (51 blocks, 37 standalone items, 88 MC 26.4.1 item defs, 51 MC 26.4.1 loot tables, 86 recipes, 132 procedural 16×16 RGBA PNG textures, 1 creative tab, 3 mining tags) |
| 4 | `cargo-horizon-mod build` + `check` | Package | PASS (`dist/createthrusters_bundled.hmod`, 287,191 bytes, portable, SHA-256 `2e750cacee38990dc865ca6ada896b70175c1295a8d39b199aa4f6aecb9bf69d`) |
| 5 | `scaffold/texture_audit.py createthrusters_bundled` | Static Asset | PASS (`tex=100% ok=True blk=51/51 itm=88/88 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`) |
| 6 | Deep ARR & split-license audit (`.hmod` vs outer + both nested jars) | Compliance | PASS (663 entries, 426 `assets/`, `has_NOTICE=True`, namespaces strictly `['createthrusters_bundled', 'minecraft']`, 0 SHA-256 matches vs outer + `createthrusters` + `gadgetsngizmos`) |
| 7 | Headless `horizon-client --headless --control` spec | Live | READY (`tests/headless_spec.json`, 103 idempotent steps: `y=100` over `y=99` stone floor, all 51 blocks placed, 7 `loot give @p mine` + `assert_inventory`, 4 `give` + `assert_inventory`, all 10 commands + `assert_message`, strict forbidden log patterns) — awaiting verifier |

## Deep Audit Fixes Applied
- **All 51 blockstates/models & 88 item defs added** (`blk=0/51 -> 51/51`, `itm=0/88 -> 88/88`) with 132 clean-room procedurally generated 16×16 PNG textures registered in `assets/minecraft/atlases/blocks.json` (`mtex=0`, `arr=0`).
- **Removed all furnace & GUI-stealing machine templates** (`furn=2 -> 0`, `machine_templates_count=17 -> 0`, `fb=51 -> 0`): `thruster` -> `minecraft:iron_block`, `fuel_oxidizer` -> `minecraft:copper_block`, `bi_directional_gearshift` -> `minecraft:iron_block` (also fixed `occludes: true` X-ray hole on thin repeater!).
- **Exact MC 26.4.1 blockstate property matching**: `iron_chain` (`axis=x|y|z`, `template_chain`), `iron_bars` (10-rule multipart w/ string `"when"` values), `lever` (24 variants), `stone_button` (24 variants), `daylight_detector` (`inverted=false|true`, `template_daylight_detector`), all verified against vanilla `26.4.1.jar`. All non-full-cube/transparent blocks have `occludes: false`.
- **Fixed all 51 loot tables to MC 26.4.1 schema**: migrated `"conditions": [{"condition": ...}]` -> singular `"condition": {"type": "minecraft:survives_explosion"}`, int `"rolls": 1`, `"random_sequence"`.
- **Added clean-room creative tab & lang**: `data/createthrusters_bundled/horizon/creative_tab/main.json` (`icon: createthrusters_bundled:thruster`, title resolved in `assets/createthrusters_bundled/lang/en_us.json`, 0 missing block/item keys).
- **Expanded clean-room crafting recipes**: 35 -> 86 recipes (0 invalid refs vs `26.4.1.jar`; fixed `minecraft:chain` -> `minecraft:iron_chain`), plus `minecraft:tags/block/mineable/axe.json` matching upstream.
- **Rust bug fixes (`mod/src/lib.rs`)**:
  - `NetworkLinkerPart::use_on`: verify target block is actually `createthrusters_bundled:gyroscope_link` via `is_block_at()` before mutating block entity NBT (previously overwrote any block entity NBT within 128 blocks!).
  - `ThrusterPart::use_item_on`: switched to `with_be_nbt_if_some()` so unhandled item clicks no longer call `replace_data`.
  - Removed obsolete `ThrusterCompat` trait helper on `processing_upgrade_smelting_t2` and added test coverage in `thruster_item_interaction_rules`.
- **Split-license compliance**: added `mod/NOTICE` (bundled inside `.hmod`) and updated `NOTICE` documenting outer wrapper + `createthrusters` = All Rights Reserved, `gadgetsngizmos` = MIT.
