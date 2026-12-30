# Testing — moogs_end_structures

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust manifest, ARR guardrail & worldgen conversion tests (`tests/logic`) | Unit | PASS (6/6 passed) |
| 2 | Content build & `ARR_USE_JAR` staging (`tools/build_content.py`) | Content | PASS (`use-jar` verified `mes 2.1.1` SHA-512 with `take = ["data/mes/structure", "data/mes/loot_table", "data/mes/tags", "assets/mes"]`; converted 25 structures, 25 structure sets, 60 template pools / 70 elements; 0 assets / 0 `.nbt` copied) |
| 3 | `cargo-horizon-mod build` + `check` | Package | PASS (`47,256` bytes, `API 0.2`, `side = "both"`, `jar mes 2.1.1 (5732c98bf3d1): verified`, content-only) |
| 4 | Static texture/policy audit (`scaffold/texture_audit.py moogs_end_structures`) | Audit | PASS (`tex=100% ok=True blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`, `lang.sources: ["jar:assets/mes/lang/en_us.json"]`) |
| 5 | Prior headless `headless_test_runner.py` (`--test-terrain`) | Live | PASS (13/13 steps, 0 log errors: 3 `/place template` + 3 `/loot give`) |
| 6 | Expanded `tests/headless_spec.json` (32 steps: 7 `/place template` + all 9/9 `/loot give` tables) | Live | PENDING `@verifier` `wave_verify.py` |
| 7 | Prior live `minecraft:the_end` worldgen check (no `--test-terrain`, seed 42) | Live | PASS (`25/25` `/locate structure mes:*`, `4/4` `/place structure` generated live: `astral_hideaway`, `ruined_pillar`, `mega_ship`, `enderkeep_courtyard`) |

## Details

### External `[[jar]]` Layer (`ARR_USE_JAR`)
- Source jar: `MoogsEndStructures-universal-1.21-2.1.1.jar` (`mes` `2.1.1`, SHA-512 `5732c98bf3d1e6aa3c76cf23db77301065dd96f060fb9bf85e8af00769bc6a93e213aad7ff79a3116b3cfd5015fe98437bdadf9fdc0dd829eae1759e3c1fee96`, cached in `~/.local/share/horizon/jars/` and verified exact match)
- `take = ["data/mes/structure", "data/mes/loot_table", "data/mes/tags", "assets/mes"]` (synced between `tools/build_content.py` and `mod/horizon-mod.toml`)
- Zero files in `mod/assets/` and zero `.nbt` files in `mod/data/` or `dist/moogs_end_structures.hmod`.
- `assets/mes` contains only `icon.png` and `lang/en_us.json` (7 modmenu metadata keys), layered passively from the player's local jar.

### Deep Upstream Audit Results (MC 1.21.1 → Horizon 26.4.1)
- **Structures (25/25):** `moogs_structures:moogs_structures_generic_jigsaw_structure` → `minecraft:jigsaw` with `horizon:start_checks`, `horizon:piece_limited` (`library: "moogs"`), and `horizon:enhanced_terrain_adaptation`. Zero dropped upstream keys; `burying_type: "AVERAGE_LAND"` preserved on all 3 `mega_ship_crashed*` structures; exact `min_y` preserved (`60` on `mega_ship_basic`/`mega_ship_deepslate`, `50` on `mega_ship_deepslate_2`, `45` on all others).
- **Structure Sets (25/25):** `moogs_structures:advanced_random_spread` → `minecraft:random_spread` with `1.65x` rounded spacing/separation (0 mismatches across all 25 vs upstream) and `horizon:min_distance_from_world_origin: 1000`. All 25 structures covered; 0 missing refs.
- **Template Pools (60/60, 70 elements):** `moogs_structures:versioned_single_pool_element` → `minecraft:single_pool_element` selecting MC 26.x-compatible locations (`1.21-26.3`: 37, `1.21.5-26.3`: 25, `1.21.9-26.3`: 8; 0 missing `26.*`). All 60/60 template pools reachable from the 25 structures; 0 missing jigsaw pool refs.
- **NBT Template Scan (70/70 selected, 45 superseded older-version variants unused):** 185 unique palette blocks — 0 non-vanilla, 0 missing from 26.4.1 `command-registries.json`, 0 `minecraft:chain`, 9 `minecraft:iron_chain`. Entities (`shulker`, `item_frame`, `glow_item_frame`, `stray`, `wither_skeleton`), `spawn_overrides` (`shulker`, `enderman`), and `mob_spawner` mobs (`enderman`, `phantom`) — 0 missing from 26.4.1.
- **Loot Tables (9/9):** All 7 NBT-referenced tables (`archaeology/end_sand`, `end_common`, `end_uncommon`, `end_rare`, `mega_ship_barrel`, `mega_ship_crate`, `mega_ship_treasure`) plus 2 unused upstream tables (`mega_ship_barrel_empty`, `mega_ship_barrel_empty_rare`). All item IDs exist in 26.4.1; all `enchant_randomly` / `enchant_with_levels` functions use valid `#minecraft:on_random_loot` syntax.
- **Biome Tag (1/1):** `data/mes/tags/worldgen/biome/has_structure/end_biomes.json` includes `#minecraft:is_end` plus optional `#c:is_end` and `#c:is_outer_end_island` (`required: false`).

### Remaining Gaps (Honest Parity: 98%)
- `data/mes/moogs_structures/replace_vanilla.json` (mod-lib Java config UI metadata) unused by Horizon.
- `moogs_structures` Java runtime config toggles are not replicated in this content-only pack.
- Upstream jar declares `LGPL-3.0-only` inside `fabric.mod.json` / `neoforge.mods.toml`, while port enforces assigned `ARR_USE_JAR` policy.
- `headless_spec.json` runs on `--test-terrain` (no End dimension); live End `/locate` and `/place structure` checks require a run without `--test-terrain`.
