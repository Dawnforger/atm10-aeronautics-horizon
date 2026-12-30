# Testing: Ars Elemental (`ars_elemental`)

- **Mode:** `native`
- **Asset policy:** `ARR_USE_JAR` (zero byte-identical upstream assets copied into `mod/assets/` or `.hmod`; `arr_leaks=0`)
- **Horizon target:** `nightly-2026-12-25-0342a42` (MC 26.4.1, commit `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`)
- **Source jar inspected:** `ars_elemental-1.21.1-0.7.10.4.jar` (353 classes, 31 blockstates, 172 item models, 15 mob effects, 6 damage types)
- **Declared content:** **31 blocks** (26 block-items + 5 no-item blocks), **101 standalone items** (**127 total items**), 15 mob effects, 6 damage types, 1 creative tab (all 127 items), 31 MC 26.4.1 block loot tables, 5 standalone MC 26.4.1 crafting recipes, 7 vanilla block tags.

## Texture & Asset Fix (`tex=84% ok=False mtex=32` -> `tex=100% ok=True mtex=0 arr=0`)

Root causes resolved in `tools/build_content.py` (100% reproducible, clean-room):
- **`horizon-mod.toml`:** fixed `[[jar]]` `version = "${file.jarVersion}"` -> `"0.7.10.4"` (exact SHA-512, `take = ["assets/ars_elemental"]`, `namespaces = []`).
- **Missing model `ars_nouveau:block/empty`:** added clean-room `blockstates/advanced_prism.json` and `models/block/advanced_prism.json` (`minecraft:block/cube_all` referencing jar's `ars_elemental:block/spell_prism_base`).
- **4 relay blocks (`air`, `earth`, `fire`, `water_relay`):** upstream models pointed to missing `ars_nouveau:block/source_deposit` and item models used `builtin/entity`; overridden with clean-room `minecraft:block/cube_all` models pointing to the jar's own `ars_elemental:block/<name>` PNGs.
- **8 `stripped_yellow_archwood_log*` models:** overridden with clean-room `cube_column` / `cube_column_horizontal` pointing `"end"` to the jar's own `ars_elemental:block/stripped_archwood_log_top`.
- **5 turret blocks (`air`, `earth`, `fire`, `manipulation`, `water_turret`):** upstream models used `builtin/entity` + `ars_nouveau:block/<name>`; added 5 clean-room procedural 16×16 RGBA PNGs and `minecraft:block/cube_all` models.
- **`anima_essence` + 8 ritual tablets:** upstream models referenced `sauce:item/anima_essence` and `ars_nouveau:item/ritual_*`; added 9 clean-room procedural 16×16 RGBA PNGs and `minecraft:item/generated` models.
- **`spell_horn`:** overridden `builtin/entity` item model with `minecraft:item/generated` referencing jar's `ars_elemental:item/spell_horn`.
- **Blockstate/template alignment:** added clean-room `""` blockstate overrides for `arc_prism`, `homing_prism`, `everfull_urn`, `spell_mirror`, and `mermaid_rock` to match their non-`facing` / non-`converted` templates (zero silent fallback cubes).
- **127 MC 26.4.1 `items/*.json` defs:** regenerated cleanly (block-model refs for `source_vines`, `advanced_prism`, 4 relays, 5 turrets; `item/*` for all others).
- **Lang shadowing check:** intentionally kept `mod/assets/ars_elemental/lang/en_us.json` absent so Horizon does not whole-file shadow the jar's 668 lang keys (`missing_item_keys=0`, `missing_block_keys=1` for `block.ars_elemental.source_vines`, absent upstream).

## Automated Checks Run

| Stage | Result | Notes |
| --- | --- | --- |
| `scaffold/texture_audit.py ars_elemental` | **`tex=100% ok=True`** | `blk=31/31 itm=127/127 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0 jar_errors=[]` |
| 1/4 Logic tests (`tests/logic`) | **12 passed, 0 failed** | Pure-Rust domain rules incl. all 48 armor items, 9 foci, 6 bangles, 7 prism lenses, 15 effects, 8 rituals, NaN/neg mana, shield clamp, mirror shield >max, invalid commands. |
| 2/4 FakeHost SDK tests (`mod`) | **5 passed, 0 failed** | Registration, command metrics, incoming/invuln/pre damage hooks, all command branches + console + 20t regen, hellfire armor bypass + mana shield depletion. |
| 3/4 Content build (`tools/build_content.py`) | **OK** | 31 blocks, 101 standalone items (127 total), 15 mob effects, 6 damage types, 1 creative tab (127 items), 31 MC 26.4.1 loot tables, 5 standalone flat-string recipes, 7 vanilla block tags, 14 procedural PNGs, 175 mod asset files. |
| 4/4 Pack & check `.hmod` | **OK** | `dist/ars_elemental.hmod` (126,391 bytes, SHA-256 `fdaa82bec47f261af1cfd436f8262a0f89b9f0962b318d60783be54d8ffdc7f7`), `fits 0342a42` OK. Only Modrinth SHA-512 lookup fails for CurseForge-only jar `ars_elemental-1.21.1-0.7.10.4.jar` (staged locally). Data namespaces: `['ars_elemental', 'minecraft']`. Asset namespaces: `['ars_elemental']`. |

## Headless Live Spec (`tests/headless_spec.json`)

Status: `pending_reverify` (ready for `@verifier`).
Covers:
- All 9 `/ars_elemental` command forms (`status`, `effects`, `mana`, `mana add 25`, `focus fire`, `focus fire greater`, `shield 3 120`, `siren 50`, `lens piercing`).
- `/give @p` for `fire_focus`, `anima_essence`, `ritual_attraction`, `spell_horn`, `air_turret`, `air_relay`, `advanced_prism`, `fire_hat`.
- Open-air `y=100` `setblock` for 20 diverse blocks (with `grass_block` floor at `16 99 0` under `sparkflower`).
- Immediate `loot give @p mine` assertions matching exact loot table IDs (`everfull_urn`, `mermaid_rock`, `yellow_archwood_log`, `arc_prism`).
- `/effect give @p ars_elemental:hellfire 5 0` + `say headless_probe_ars_elemental_ok`.
- Forbidden log patterns covering mod load failures, panics, left-out commands, missing textures for `ars_elemental:`, invalid recipe ingredients for `ars_elemental`, and invalid data files for `ars_elemental`.

## Honest Parity Notes

- **Estimated parity:** `58%` (up from `45%` — texture/model/blockstate/loot/recipe/tag/creative-tab/test coverage complete; major upstream Ars Nouveau glyphs/recipes, Curios, entities/GeckoLib, Mixins, worldgen, and block-entity ticks remain unported — see `STATUS.json["gaps"]`).
