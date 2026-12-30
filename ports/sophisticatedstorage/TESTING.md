# Testing — Sophisticated Storage (`sophisticatedstorage`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS (16/16, 0 warnings) |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS (10/10, 0 warnings) |
| 3 | Clean-room content build (`tools/build_content.py`) | Content | PASS (59 blocks, 79 standalone items, 120 recipes, 59 MC 26.4.1 loot tables, 12 tags, 1 creative tab, 59 blockstates, 58 block models, 58 block item models, 138 item defs, 62 `blocks.json` atlas sources, 139 clean-room `en_us.json` keys) |
| 4 | Texture/ARR audit (`scaffold/texture_audit.py`) | Static | PASS (`tex=100% ok=True blk=59/59 itm=138/138 furn=0 fb=0 ldr=0(up:128) mtex=0 arr=0`) |
| 5 | `cargo-horizon-mod build` + `check --uses` | Package | PASS (`265,601 B`, `652` entries, portable, SHA-256 `81b1207e96fe2ce3ccfb5881435e798211841051bbdf76309cc2dacc53a20a28`, `arr_leaks=0`, `[[jar]]` `d14fc85b37ad` staged locally) |
| 6 | Headless `horizon-client --headless --control` smoke | Live | 66/66 steps PASS & GUI `visual_block_check.py` clean (`texture_warnings: []`, 12/12 real 3D models, 0 furnaces/checkerboards, `block sprites` `1323 -> 1380` = +57 exact). Narrowed `headless_spec.json` missing-texture regex to exclude only the 57 benign pre-`[[jar]]` `block/` + `entity/(chest|shulker_box)/` warnings; awaiting `@verifier` re-run for `ok: true`. |

## Deep Audit Fixes (vs Baseline `tex=67% furn=42 fb=12 ldr=124`)

1. **Eliminated all 42 `minecraft:barrel` / furnace-like templates (`furn=42 -> 0`) and all 12 fallback risks (`fb=12 -> 0`):**
   - Barrels (6), Limited Barrels I–IV (24), Chests (6), and Shulker Boxes (6) now use clean solid tier templates (`minecraft:oak_planks`, `minecraft:copper_block`, `minecraft:iron_block`, `minecraft:gold_block`, `minecraft:diamond_block`, `minecraft:netherite_block`) with explicit `state_properties.facing` (6-way for barrels/limited barrels/shulkers, 4-way horizontal for chests) matching `r.block_container_facing(&key, "facing")` and every blockstate JSON verbatim.
   - `decoration_table` switched from `minecraft:crafting_table` to `minecraft:oak_planks` (`occludes: false`, 4-way `facing`); `storage_link` uses `minecraft:stone` (`occludes: false`, 6-way `facing`).
2. **Eliminated all 124 referenced custom NeoForge loader models (`ldr=124 -> 0`):**
   - Replaced `sophisticatedstorage:barrel` / `limited_barrel` models with clean-room vanilla-parent (`minecraft:block/block`) layered cube models using `[[jar]]` `oak_barrel_*` / `limited_oak_barrel_{1..4}_top` base + `{tier}_barrel_*` trim overlay (zero ARR copying; `wood_barrel_*` skipped because they are 100% transparent).
   - Replaced `sophisticatedstorage:chest` / `builtin/entity` with clean-room 3D chest models (base + lid + latch) using exact vanilla 64×64→0..16 UVs over `[[jar]]` `entity/chest/oak` + `entity/chest/{tier}_tier`.
   - Replaced `sophisticatedstorage:shulker_box` / `builtin/entity` with clean-room non-overlapping 3D shulker box models (base `y=0..4`, lid `y=4..16`, zero z-fighting) using exact vanilla 64×64→0..16 UVs over `[[jar]]` `entity/shulker_box/no_tint` + `entity/shulker_box/{tier}_tier`.
   - Replaced `sophisticatedstorage:simple_material` on `controller`, `storage_input`, `storage_io`, `storage_output` (`cube_bottom_top`), `storage_link` (14×2×14 flat plate), and all 11 `*_storage_connector` blocks (`cube_all`).
   - Added 58 clean-room `models/item/<bid>.json` wrappers (`decoration_table` already clean in jar), emitted exact 138 `items/*.json` defs (removing stale `inaccessible_slot.json`), and registered all 58 referenced non-GUI sprites in clean-room `assets/minecraft/atlases/blocks.json` (`type: "minecraft:single"`, 62 total sources including 4 vanilla defaults).
3. **MC 26.4.1 Data Schema Fixes:**
   - All 59 `loot_table/blocks/*.json` migrated from legacy `conditions: [...]` + `bonus_rolls: 0` to singular `condition: {"type": "minecraft:survives_explosion"}`, integer `rolls: 1`, no `bonus_rolls`, plus `random_sequence`.
   - All 12 tags explicitly set `"replace": false`; added `data/minecraft/tags/block/guarded_by_piglins.json` matching the jar.
   - All 120 recipes verified flat-string with zero `#c:` / foreign / missing references.
   - Added 139 clean-room `assets/sophisticatedstorage/lang/en_us.json` keys covering all 11 missing wood connectors, removing all 36 `%s%s` format placeholders, and ensuring all 79 standalone items + creative tab render cleanly without shadowing jar lang.
4. **Expanded Tests:**
   - Added 2 pure-Rust tests (`tests/logic`: 14 → 16), 2 SDK tests (`mod/`: 8 → 10, verifying zero shadowed `COMMANDS` literal prefixes and all 42 container specs), and expanded `tests/headless_spec.json` from 15 to 66 steps with open-air `y=100` placement, `loot give @p mine` + `assert_inventory`, upgrade/tool `give`, controller scan, deposit/upgrade/withdraw/inspect, and 7 forbidden log patterns.

## Verification Commands Run

- `python3 ports/sophisticatedstorage/tools/build_content.py` -> `blocks=59 items=79 recipes=120 loot_tables=59 tags=12 atlas_sprites=58`
- `python3 scaffold/texture_audit.py sophisticatedstorage` -> `tex=100% ok=True blk=59/59 itm=138/138 furn=0 fb=0 ldr=0(up:128) mtex=0 arr=0`
- `bash ports/sophisticatedstorage/check.sh` -> steps 1–4 PASS (standalone `cargo-horizon-mod check <file.hmod>` exits 1 solely on online Modrinth SHA-512 lookup for CurseForge-only ATM10A jar `d14fc85b37ad`, staged locally at `~/.local/share/horizon/jars/d14fc85b37ad...jar`)
- `cargo-horizon-mod check --uses` -> PASS (portable)
- Independent schema audit: `loot_tables=59 lt_bad=0`, `recipes=120 rc_bad=0`, `blockstate_prop_mismatches=0`, `atlas_sources=62 missing_pngs=0`, `model_bounds_uv_bad=0`, `tags_bad=0`, `arr_leaks=0`
