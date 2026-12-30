# Testing — Camol (`camol`)

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | PASS — 13/13 passed, 0 failed, 0 warnings |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | PASS — 10/10 passed, 0 failed, 0 warnings |
| 3 | Content build (`tools/build_content.py`, `ARR_USE_JAR` clean-room) | Content | PASS — clean-room assets & data under `camol` (0 schema issues, 0 `#c:` tags, 0 ARR leaks) |
| 4 | Texture audit (`scaffold/texture_audit.py camol`) | Assets | PASS — `tex=100% ok=True blk=1/1 itm=3/3 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0` |
| 5 | `cargo-horizon-mod build` + `check` | Package | PASS build (portable native-1, `NOTICE` bundled) — `check` prints `not found by SHA-512` only because the upstream jar is outside `check`'s default lookup path; SHA-512 verified directly against `camol-1.21.1-0.4.0.jar` |
| 6 | Headless `horizon-client --headless --control` smoke | Live | Pending `@verifier` re-run (`tests/headless_spec.json` updated to open-air `y=100`, un-namespaced `stone`, `clear_all`, and forbids `recipes: invalid ingredient` + `invalid data file`) |

## Wave 4 Deep Audit Fixes

- **Closed `#camol:disallowed_camo_blocks` crafting blacklist gap:** `game::warm_caches` now resolves and caches the `TagKey` via `host.tags().key(&id)` once available (`OnceLock`), and `recipes::is_item_blacklisted` enforces it via `context.is_in_tag(key, tag_key)` inside `CraftingRecipeKindV2` (previously hardcoded `false`).
- **Wired tuned item model predicates (26.4.1 schema):** `assets/camol/items/camo_item.json` and `solid_camo_item.json` now use `minecraft:condition` (`property: "minecraft:has_component"`, `component: "camol:block"`) selecting `camol:item/camo_item_tuned` and the new clean-room `camol:item/solid_camo_item_tuned` when tuned.
- **Expanded `rules::camo_block_sprite` from 130 → 287 blocks:** Added 157 full-cube vanilla blocks (terracotta, concrete powder, stained glass, woods/stripped logs, tuff, oxidized/cut copper, ores, deepslate ores, froglights, pale oak, resin bricks, nether stems/hyphae), every single one verified directly against 26.4.1 `assets/minecraft/textures/block/*.png`.
- **Fixed `/camol clear_all` client desync:** Now calls `game::broadcast_clear(host, "clear_all")` when `removed > 0` so clients drop stale overlays immediately.
- **Command argument robustness:** Added `block_arg` accepting both `CommandArgumentValue::Id` and `CommandArgumentValue::String` (normalized via `rules::normalize_id`) in `camol set`, `camol give`, and `camol tune`.
- **Advancement trigger fix:** `advancement/recipes/misc/camo_item_from_solid.json` now triggers on `camol:solid_camo_item` instead of `camol:camo_item`.
- **Bundled `NOTICE`** inside `mod/NOTICE` so it ships inside `camol.hmod`.
- **Verified zero redundant `minecraft/atlases/blocks.json` needed:** 26.4.1 `assets/minecraft/atlases/blocks.json` already uses `minecraft:directory` on `block/` across all namespaces.
- **Headless spec hardened (`tests/headless_spec.json`):** moved all placement/camo commands to open-air `y=100`, tests un-namespaced block normalization (`stone`), `active=2` → `clear` → `clear_all` → `active=0`, and forbids `recipes: invalid ingredient` and `invalid data file`.

## Declared Counts

- **Declared blocks:** 1 (`camol:camo_configurator`)
- **Declared items:** 3 (`camol:camo_item`, `camol:solid_camo_item`, plus block item `camol:camo_configurator`)
- **Asset policy:** `ARR_USE_JAR` (zero upstream assets copied into `mod/assets/`; `[[jar]]` SHA-512 verified `99bb194ff121b456ed278f4b8cc614fadee7f001298cac844fb1121e93a8b6222d3cd77e729ead7cd0e409e8763528373c72675c43eab3c77a47fcb90bf801c0`).
