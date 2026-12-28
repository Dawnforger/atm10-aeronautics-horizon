# Testing — moogs_end_structures

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules & ARR guardrail tests (`tests/logic`) | Unit | PASS (3/3 passed) |
| 2 | Content build & `ARR_USE_JAR` staging (`tools/build_content.py`) | Content | PASS (`use-jar` verified `mes 2.1.1` SHA-512; converted 25 structures, 25 structure sets, 60 template pools; 0 assets / 0 `.nbt` copied) |
| 3 | `cargo-horizon-mod build` + `check` | Package | PASS (`47,250` bytes, `API 0.2`, `side = "both"`, `jar mes 2.1.1 (5732c98bf3d1): verified`, content-only) |
| 4 | Headless `headless_test_runner.py` (`--test-terrain`) | Live | PASS (13/13 steps in `6.21s`, 0 log errors: 3 `/place template` across `1_21_0`/`1_21_5`/`1_21_9`, 3 `/loot give` tables from `[[jar]]`) |
| 5 | Live `minecraft:the_end` worldgen check (no `--test-terrain`, seed 42) | Live | PASS (`25/25` `/locate structure mes:*`, `4/4` `/place structure` generated live: `astral_hideaway`, `ruined_pillar`, `mega_ship`, `enderkeep_courtyard`, `7/7` loot tables dropped items) |

## Details

### External `[[jar]]` Layer (`ARR_USE_JAR`)
- Source jar: `MoogsEndStructures-universal-1.21-2.1.1.jar` (`mes` `2.1.1`, SHA-512 `5732c98bf3d1e6aa3c76cf23db77301065dd96f060fb9bf85e8af00769bc6a93e213aad7ff79a3116b3cfd5015fe98437bdadf9fdc0dd829eae1759e3c1fee96`)
- `take = ["data/mes/structure", "data/mes/loot_table", "data/mes/tags"]`
- Zero files in `mod/assets/` and zero `.nbt` files in `mod/data/` or `dist/moogs_end_structures.hmod`.

### Worldgen Conversions (`tools/build_content.py`, matching `horizon-port-pack/src/worldgen.rs`)
- `moogs_structures:moogs_structures_generic_jigsaw_structure` → `minecraft:jigsaw` with `horizon:start_checks`, `horizon:piece_limited` (`library: "moogs"`), and `horizon:enhanced_terrain_adaptation` (`25` files)
- `moogs_structures:advanced_random_spread` → `minecraft:random_spread` with `1.65x` rounded spacing/separation and `horizon:min_distance_from_world_origin` (`25` files)
- `moogs_structures:versioned_single_pool_element` → `minecraft:single_pool_element` resolving MC 26.x-compatible `location` (e.g. `1_21_9` with `minecraft:iron_chain`) (`60` files)
- Verified `70/70` referenced `.nbt` files exist in jar, `0` non-vanilla blocks, `0` missing jigsaw pools, `0` missing loot tables.

### Live End `/locate` & `/place structure` Verification (seed 42, no `--test-terrain`)
- `Located: 25/25; failed=[]`
- `Generated structure "mes:astral_hideaway" at 224, 80, 2384`
- `Generated structure "mes:ruined_pillar" at 1600, 80, 416`
- `Generated structure "mes:mega_ship" at -480, 90, 1440`
- `Generated structure "mes:enderkeep_courtyard" at 1664, 80, 2768`
- Loot tables rolled & dropped live: `mes:archaeology/end_sand`, `mes:end_common`, `mes:end_rare`, `mes:end_uncommon`, `mes:mega_ship_barrel`, `mes:mega_ship_crate`, `mes:mega_ship_treasure`

### Gaps
- `assets/mes/icon.png` and `assets/mes/lang/en_us.json` (7 modmenu-only strings, no gameplay text) omitted under `ARR_USE_JAR`.
- `data/mes/moogs_structures/replace_vanilla.json` (mod-lib Java config metadata) unused by Horizon.
- Upstream jar declares `LGPL-3.0-only` inside inline `neoforge.mods.toml`, while port enforces assigned `ARR_USE_JAR` policy.
